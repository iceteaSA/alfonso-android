//! A yes that goes to a vault first and then to its card.

use phone_changes::{
    Action, Card, CardAnswer, ChangeId, Changes, CommandId, ComputerId, Done, End, Event, Found,
    Gone, Millis, NotGranted, Now, Order, Outcome, Owed, OwedLine, Refused, Said, StorageTrouble,
    VaultCall, VaultEnd, VaultLine, VaultState, VaultYes, Why, WhyNot,
};
use phone_wire::VaultCode;

use crate::support::{
    DID_NOT_RUN, HOUR, LOST, MAC, MAYBE, MINUTE, Phone, REAL, SECOND, orders, ran, refused, sends,
};

/// The computer whose vault it is. The card is on [`MAC`].
const HOME: ComputerId = ComputerId(2);
const YES: CommandId = CommandId(77);

/// With blanks and an order that nobody would write anew.
const PARAMS: &str =
    r#"{ "signature_b64url":"MEUC",  "envelope_b64url":"eyJk" , "card_ref":"card-1"}"#;
const ANSWER: &str = r#"{"elicitationId":"card-1", "envelope_b64url":"eyJk","choiceId":"allow" }"#;

fn card() -> Card {
    Card {
        computer: MAC,
        id: "card-1".into(),
        round: 1,
    }
}

fn yes_to(requests: &[&str]) -> VaultYes {
    VaultYes {
        card: card(),
        vault: HOME,
        call: VaultCall::Secret,
        params: PARAMS.into(),
        requests: requests.iter().map(|id| (*id).into()).collect(),
        all_or_nothing: false,
        answer: ANSWER.into(),
        tapped: 0,
        until: REAL + 10 * MINUTE,
    }
}

fn say(phone: &mut Phone, id: CommandId, yes: VaultYes) {
    phone.event(Event::VaultYes {
        id,
        again: false,
        yes,
    });
}

/// A phone with sessions to both computers, and a yes whose line is on the storage and that has just gone out.
fn asking(yes: VaultYes) -> (Phone, ChangeId) {
    let mut phone = Phone::connected();
    phone.event(Event::SessionUp(HOME));
    say(&mut phone, YES, yes);
    phone.event(Event::VaultStored(YES));
    let (change, ..) = phone.sent();
    (phone, change)
}

/// The same, and the first answer was lost.
fn unsure(yes: VaultYes) -> (Phone, ChangeId) {
    let (mut phone, change) = asking(yes);
    phone.ends(change, LOST);
    phone.wait(SECOND);
    let (change, ..) = phone.sent();
    (phone, change)
}

/// The same, and the window is over.
fn unsure_after_the_window(yes: VaultYes) -> (Phone, ChangeId) {
    let (mut phone, change) = unsure(yes);
    phone.now = 100 * SECOND;
    (phone, change)
}

fn states(said: &[Action]) -> Vec<VaultState> {
    let states = said.iter().filter_map(|action| match action {
        Action::Vault(its, state) => {
            assert_eq!(*its, card());
            Some(state.clone())
        }
        _ => None,
    });
    states.collect()
}

fn deletes(said: &[Action]) -> usize {
    let is_it = |action: &&Action| **action == Action::DeleteVault(card());
    said.iter().filter(is_it).count()
}

/// The storage has deleted the line, and nobody has waited for that.
#[track_caller]
fn is_deleted(phone: &mut Phone) {
    assert_eq!(deletes(&phone.said), 1);
    let said = std::mem::take(&mut phone.said);
    assert_eq!(phone.event(Event::VaultDeleted(card())), []);
    phone.said = said;
}

/// The end that the page hears, after the line is gone if it has to go first.
#[track_caller]
fn end_of(phone: &mut Phone) -> VaultEnd {
    let mut all = states(&phone.said);
    if deletes(&phone.said) == 1 && !matches!(all.last(), Some(VaultState::Over(_))) {
        phone.event(Event::VaultDeleted(card()));
        all = states(&phone.said);
    }
    match all.pop() {
        Some(VaultState::Over(end)) => end,
        state => panic!("{state:?}: {:?}", phone.said),
    }
}

const GRANTED: &str = r#"{"result":{"results":[{"request_id":"r1","outcome":"granted"}]}}"#;

fn error(code: &str, class: &str) -> Outcome {
    ran(&format!(
        r#"{{"result":{{"error":{{"code":"{code}","class":"{class}"}}}}}}"#
    ))
}

fn allowed(heard: bool) -> VaultEnd {
    VaultEnd::Allowed {
        left_out: Vec::new(),
        heard,
    }
}

fn may_be(code: &str) -> VaultEnd {
    let said = Some(Said::Code(VaultCode::from(code.to_owned())));
    VaultEnd::MayBeAllowed { said }
}

fn no(code: &str) -> VaultEnd {
    VaultEnd::Refused(VaultCode::from(code.to_owned()))
}

#[test]
fn a_yes_goes_to_the_vault_and_then_to_its_card() {
    let mut phone = Phone::connected();
    phone.event(Event::SessionUp(HOME));
    say(&mut phone, YES, yes_to(&["r1"]));
    let [Action::StoreVault(YES, line)] = &phone.said[..] else {
        panic!("its line comes first: {:?}", phone.said);
    };
    assert_eq!((&line.card, line.vault), (&card(), HOME));

    // The command ends as soon as nothing can get lost any more, and the bytes go.
    phone.event(Event::VaultStored(YES));
    assert_eq!(phone.replied(), End::Done(Done::Kept));
    assert_eq!(states(&phone.said), [VaultState::Asking]);
    let (change, call, time) = phone.sent();
    assert_eq!(
        (call.service, call.operation),
        ("claustrum", "secret.approve")
    );
    assert_eq!((call.params.as_str(), time), (PARAMS, 20 * SECOND));

    // It's written down for the card before the line goes that was there for the vault.
    phone.ends(change, ran(GRANTED));
    let said = &phone.said;
    let place = |it: fn(&Action) -> bool| said.iter().position(it).expect("it's there");
    let owed = place(|it| matches!(it, Action::StoreOwed(MAC, _)));
    assert!(owed < place(|it| matches!(it, Action::DeleteVault(_))));
    assert_eq!(states(said), [VaultState::Telling]);
    let (change, call, _) = phone.sent();
    assert_eq!(
        (call.service, call.operation, call.params.as_str()),
        ("cingulate", "consent.answer", ANSWER)
    );
    is_deleted(&mut phone);
    let owed = phone.changes.owed(MAC).count();
    assert_eq!(owed, 0, "the page of the card has its own news");

    phone.ends(change, ran(r#"{"ok":true,"alreadyAnswered":false}"#));
    assert_eq!(states(&phone.said), [VaultState::Over(allowed(true))]);
    phone.wait(HOUR);
    assert_eq!(phone.said, []);
    assert_eq!(phone.changes.wake_at(), Some(24 * HOUR + 10 * MINUTE));
}

#[test]
fn the_recorded_yes_goes_out_as_it_is_and_its_recorded_answer_is_understood() {
    let request = include_str!("../../fixtures/vault-wire-contract-v1/approve.request.json");
    let result = include_str!("../../fixtures/vault-wire-contract-v1/approve.result.json");
    let ids = ["01HF7YAT000000000000000001", "00000000000000000000000000"];
    let yes = VaultYes {
        params: request.into(),
        ..yes_to(&ids)
    };
    let (mut phone, change) = unsure(yes);
    phone.ends(change, DID_NOT_RUN);
    phone.wait(2 * SECOND);
    let (change, call, _) = phone.sent();
    assert_eq!(call.params, request);
    phone.ends(change, ran(result));
    assert_eq!(states(&phone.said), [VaultState::Telling]);
    let (change, ..) = phone.sent();
    phone.ends(change, ran(r#"{"ok":true,"alreadyAnswered":false}"#));
    let left_out = vec![NotGranted {
        request: ids[1].into(),
        code: VaultCode::ApprovalInvalid,
    }];
    let end = VaultEnd::Allowed {
        left_out,
        heard: true,
    };
    assert_eq!(states(&phone.said), [VaultState::Over(end)]);
}

#[test]
fn a_plugin_that_wants_into_the_vault_has_a_call_of_its_own() {
    let id = "ab".repeat(32);
    let yes = VaultYes {
        call: VaultCall::Access,
        ..yes_to(&[&id])
    };
    let answer = |id: &str| {
        ran(&format!(
            r#"{{"result":{{"state":"approved","request_id":"{id}","result":{{}}}}}}"#
        ))
    };
    let (mut phone, change) = asking(yes.clone());
    phone.ends(change, answer(&id));
    assert_eq!(states(&phone.said), [VaultState::Telling]);
    // The permission for another request says nothing about this one.
    let (mut phone, change) = asking(yes);
    phone.ends(change, answer("another"));
    let said = Some(Said::Unreadable);
    assert_eq!(end_of(&mut phone), VaultEnd::MayBeAllowed { said });
}

/// Section by section what an end of a call means: without a doubt and with one, in the first 100 seconds and after them.
#[test]
fn every_refusal_says_no_more_than_is_known() {
    // Those that come before the vault has looked for an earlier send with the same bytes.
    for code in [
        "phone_not_attested",
        "phone_key_conflict",
        "approval_key_unproven",
        "not_found",
        "phone_access_off",
        "secret_home_elsewhere",
        "remote_setup_incomplete",
        "secret_setup_incomplete",
        "secret_local_programs_disabled",
        "grant_conflict",
        "credential_replaced",
        "already_decided",
        "expired",
        "statement_changed",
        "limit_exceeded",
        "invalid_params",
        "unknown_method",
        "a_new_one",
    ] {
        for outcome in [error(code, "permanent"), refused(code)] {
            let (mut phone, change) = asking(yes_to(&["r1"]));
            phone.ends(change, outcome.clone());
            assert_eq!(end_of(&mut phone), no(code));
            for (mut phone, change) in [
                unsure(yes_to(&["r1"])),
                unsure_after_the_window(yes_to(&["r1"])),
            ] {
                phone.ends(change, outcome.clone());
                assert_eq!(end_of(&mut phone), may_be(code));
            }
        }
    }
}

#[test]
fn a_refusal_of_the_envelope_settles_a_doubt_only_while_the_vault_remembers() {
    let access = VaultYes {
        call: VaultCall::Access,
        ..yes_to(&["r1"])
    };
    for (yes, code) in [
        (yes_to(&["r1"]), "approval_invalid"),
        (access.clone(), "approval_invalid"),
        (access.clone(), "already_decided"),
        (access.clone(), "expired"),
        (access, "statement_changed"),
    ] {
        for (mut phone, change) in [asking(yes.clone()), unsure(yes.clone())] {
            phone.ends(change, error(code, "permanent"));
            assert_eq!(end_of(&mut phone), no(code));
        }
        let (mut phone, change) = unsure_after_the_window(yes.clone());
        phone.ends(change, error(code, "permanent"));
        assert_eq!(end_of(&mut phone), may_be(code));
        // Without a doubt it's always sure. The send had begun in time.
        let (mut phone, change) = asking(yes);
        phone.now = 101 * SECOND;
        phone.ends(change, error(code, "permanent"));
        assert_eq!(end_of(&mut phone), no(code));
    }
}

/// A vault that has forgotten its first answer handles the same envelope like a new one. It refuses each request then, also
/// those that it has granted.
#[test]
fn at_the_end_of_a_request_nobody_knows_what_the_vault_still_remembers() {
    let yes = VaultYes {
        until: REAL + 40 * SECOND,
        ..yes_to(&["r1"])
    };
    for (at, end) in [
        (19 * SECOND, no("approval_invalid")),
        (20 * SECOND, may_be("approval_invalid")),
    ] {
        let (mut phone, change) = unsure(yes.clone());
        phone.now = at;
        phone.ends(change, error("approval_invalid", "permanent"));
        assert_eq!(end_of(&mut phone), end);
    }
}

#[test]
fn results_without_a_permission_settle_a_doubt_only_while_the_vault_remembers() {
    let none = r#"{"results":[{"request_id":"r1","outcome":"refused","code":"approval_invalid"}]}"#;
    let refused = vec![NotGranted {
        request: "r1".into(),
        code: VaultCode::ApprovalInvalid,
    }];
    let not_allowed = VaultEnd::NotAllowed {
        granted: Vec::new(),
        refused,
    };
    for (mut phone, change) in [asking(yes_to(&["r1"])), unsure(yes_to(&["r1"]))] {
        phone.ends(change, ran(none));
        assert_eq!(end_of(&mut phone), not_allowed);
    }
    let (mut phone, change) = unsure_after_the_window(yes_to(&["r1"]));
    phone.ends(change, ran(none));
    assert_eq!(end_of(&mut phone), may_be("approval_invalid"));
    // A permission can only be the first answer, whenever it comes.
    let (mut phone, change) = unsure_after_the_window(yes_to(&["r1"]));
    phone.ends(change, ran(GRANTED));
    assert_eq!(states(&phone.said), [VaultState::Telling]);
}

#[test]
fn an_answer_that_is_not_one_result_for_each_request_leaves_a_doubt() {
    let one = r#"{"request_id":"r1","outcome":"granted"}"#;
    let two = r#"{"request_id":"r2","outcome":"granted"}"#;
    for results in [
        one.to_owned(),
        format!("{one},{one}"),
        format!("{one},{two},{two}"),
        format!("{one},{}", r#"{"request_id":"r3","outcome":"granted"}"#),
        format!("{one},{}", r#"{"request_id":"r2","outcome":"later"}"#),
        "7".to_owned(),
    ] {
        let (mut phone, change) = asking(yes_to(&["r1", "r2"]));
        phone.ends(change, ran(&format!(r#"{{"results":[{results}]}}"#)));
        let said = Some(Said::Unreadable);
        assert_eq!(end_of(&mut phone), VaultEnd::MayBeAllowed { said });
        assert_eq!(deletes(&phone.said), 0);
    }
    let (mut phone, change) = asking(yes_to(&["r1", "r2"]));
    phone.ends(change, ran(&format!(r#"{{"results":[{two},{one}]}}"#)));
    assert_eq!(states(&phone.said), [VaultState::Telling]);
}

#[test]
fn an_install_needs_everything_and_other_cards_need_something() {
    let some = r#"{"results":[{"request_id":"r1","outcome":"granted"},
        {"request_id":"r2","outcome":"refused","code":"secret_local_programs_disabled"}]}"#;
    let left_out = vec![NotGranted {
        request: "r2".into(),
        code: VaultCode::LocalProgramsDisabled,
    }];
    let (mut phone, change) = asking(yes_to(&["r1", "r2"]));
    phone.ends(change, ran(some));
    let (change, ..) = phone.sent();
    phone.ends(change, ran(r#"{"ok":true,"alreadyAnswered":true}"#));
    let end = VaultEnd::Allowed {
        left_out: left_out.clone(),
        heard: true,
    };
    assert_eq!(states(&phone.said), [VaultState::Over(end)]);

    let install = VaultYes {
        all_or_nothing: true,
        ..yes_to(&["r1", "r2"])
    };
    let (mut phone, change) = asking(install);
    phone.ends(change, ran(some));
    assert!(sends(&phone.said).is_empty(), "the card doesn't hear of it");
    let end = VaultEnd::NotAllowed {
        granted: vec!["r1".into()],
        refused: left_out,
    };
    assert_eq!(end_of(&mut phone), end);
    // What is missing can be asked for once more.
    say(&mut phone, CommandId(78), yes_to(&["r2"]));
    assert!(matches!(phone.said[..], [Action::StoreVault(..)]));
}

#[test]
fn the_same_bytes_go_again_and_the_pauses_grow() {
    for outcome in [
        DID_NOT_RUN,
        Outcome::DidNotRun(WhyNot::Updating),
        error("store_error", "transient"),
        error("pairing_unavailable", "transient"),
        error("grant_revocations_pending", "transient"),
        error("a_new_one", "transient"),
        refused("module_warming"),
        refused("provider_unavailable"),
    ] {
        let (mut phone, mut change) = asking(yes_to(&["r1"]));
        for pause in [1, 2, 4, 8, 15, 15, 15] {
            phone.ends(change, outcome.clone());
            assert_eq!(states(&phone.said), [], "there's no doubt");
            assert_eq!(phone.wait(pause * SECOND - 1), []);
            phone.wait(1);
            let (next, call, _) = phone.sent();
            assert_eq!(call.params, PARAMS);
            change = next;
        }
        // 60 seconds are over. The next session doesn't wait for the pause.
        phone.ends(change, outcome.clone());
        phone.event(Event::SessionDown(HOME));
        phone.event(Event::SessionUp(HOME));
        let (change, call, _) = phone.sent();
        assert_eq!(call.params, PARAMS);
        phone.now = 100 * SECOND;
        phone.ends(change, outcome.clone());
        assert_eq!(end_of(&mut phone), VaultEnd::NeedsAnotherYes);
    }
}

#[test]
fn a_doubt_stays_and_the_vault_is_asked_until_the_request_is_over() {
    for lost in [LOST, refused("module_timeout")] {
        let (mut phone, change) = asking(yes_to(&["r1"]));
        phone.ends(change, lost);
        assert_eq!(states(&phone.said), [VaultState::Unsure]);
        let mut count = 0;
        loop {
            let said = phone.wait(SECOND);
            if let Some((change, call, _)) = sends(&said).pop() {
                assert_eq!(call.params, PARAMS);
                count += 1;
                // Not even a sure "it didn't run" takes the doubt back.
                phone.ends(change, DID_NOT_RUN);
                assert_eq!(states(&phone.said), []);
            } else if !said.is_empty() {
                break;
            }
        }
        assert_eq!(phone.now, 10 * MINUTE);
        // Until 100 seconds are over after 1, 2, 4, 8 and 15 seconds, and then twice in a minute.
        assert_eq!(count, 4 + 6 + 16);
        let end = VaultEnd::MayBeAllowed { said: None };
        assert_eq!(states(&phone.said), [VaultState::Over(end)]);
        assert_eq!(deletes(&phone.said), 0, "the doubt goes on");
        assert_eq!(phone.changes.wake_at(), Some(24 * HOUR + 10 * MINUTE));
    }
}

#[test]
fn a_yes_that_could_not_go_needs_another_one_and_its_line_is_gone_before_that_is_said() {
    let mut phone = Phone::connected();
    say(&mut phone, YES, yes_to(&["r1"]));
    phone.event(Event::VaultStored(YES));
    assert_eq!(phone.wait(100 * SECOND - 1), []);
    phone.wait(1);
    assert_eq!(phone.said, [Action::DeleteVault(card())]);
    // Until it's gone, a start could still send it. So nobody may sign anew yet.
    let another = VaultYes {
        tapped: phone.now,
        ..yes_to(&["r1"])
    };
    say(&mut phone, CommandId(78), another);
    assert_eq!(phone.replied(), End::NotSent);
    phone.event(Event::VaultNotDeleted(card()));
    assert_eq!(phone.said, []);
    phone.wait(SECOND);
    assert_eq!(phone.said, [Action::DeleteVault(card())]);
    // And when the storage says nothing at all, it's asked once more.
    phone.wait(MINUTE);
    assert_eq!(phone.said, [Action::DeleteVault(card())]);
    phone.event(Event::VaultDeleted(card()));
    let end = VaultState::Over(VaultEnd::NeedsAnotherYes);
    assert_eq!(states(&phone.said), [end]);
    assert_eq!(phone.changes.wake_at(), None);
    phone.event(Event::SessionUp(HOME));
    assert_eq!(phone.said, [], "the old bytes never go");
    let tapped = phone.now;
    let another = VaultYes {
        tapped,
        ..yes_to(&["r1"])
    };
    say(&mut phone, CommandId(79), another);
    assert!(matches!(phone.said[..], [Action::StoreVault(..)]));
}

#[test]
fn a_request_that_ends_before_anything_could_go_is_too_late() {
    let short = |until| VaultYes {
        until: REAL + until,
        ..yes_to(&["r1"])
    };
    let mut phone = Phone::new();
    say(&mut phone, YES, short(MINUTE));
    phone.event(Event::VaultStored(YES));
    phone.wait(MINUTE);
    assert_eq!(end_of(&mut phone), VaultEnd::TooLate);
    is_deleted(&mut phone);
    assert_eq!(phone.changes.wake_at(), None);
    // A send that is out then still counts.
    let (mut phone, change) = asking(short(10 * SECOND));
    assert_eq!(phone.wait(11 * SECOND), []);
    phone.ends(change, ran(GRANTED));
    assert_eq!(states(&phone.said), [VaultState::Telling]);
    // One that is over already isn't even written down.
    let mut phone = Phone::connected();
    for yes in [
        short(0),
        VaultYes {
            tapped: -100 * SECOND,
            ..yes_to(&["r1"])
        },
    ] {
        say(&mut phone, YES, yes);
        assert_eq!(phone.said.len(), 1);
        assert_eq!(phone.replied(), End::NotSent);
    }
}

/// The time in the envelope is the one that the vault counts from, and the finger on the sensor may come later.
#[test]
fn the_window_begins_with_the_time_in_the_envelope() {
    let mut phone = Phone::new();
    phone.now = 30 * SECOND;
    say(&mut phone, YES, yes_to(&["r1"]));
    phone.event(Event::VaultStored(YES));
    assert_eq!(phone.wait(70 * SECOND - 1), []);
    phone.wait(1);
    assert_eq!(end_of(&mut phone), VaultEnd::NeedsAnotherYes);
}

#[test]
fn after_may_be_allowed_no_other_envelope_is_taken_for_a_day() {
    let (mut phone, change) = unsure(yes_to(&["r1", "r2"]));
    phone.ends(change, error("phone_not_attested", "permanent"));
    assert_eq!(end_of(&mut phone), may_be("phone_not_attested"));
    assert_eq!(deletes(&phone.said), 0, "a start asks once more");
    let another = VaultYes {
        card: Card { round: 2, ..card() },
        ..yes_to(&["r2"])
    };
    // Neither for the same card nor for the same request.
    for yes in [yes_to(&["r3"]), another] {
        say(&mut phone, CommandId(78), yes);
        assert_eq!(phone.replied(), End::NotSent);
    }
    phone.event(Event::SessionDown(HOME));
    phone.event(Event::SessionUp(HOME));
    assert_eq!(phone.said, [], "it's over, and nobody asks any more");

    // The card can wait longer than the first of its requests. The vault would say no to another yes, and then the page would
    // say that nothing was allowed.
    phone.wait(23 * HOUR);
    assert_eq!(phone.said, []);
    let later = VaultYes {
        tapped: phone.now,
        until: REAL + 24 * HOUR,
        ..yes_to(&["r2"])
    };
    say(&mut phone, CommandId(79), later);
    assert_eq!(phone.replied(), End::NotSent);

    // A quiet app forgets the line at the deadline, too.
    let forgets = 24 * HOUR + 10 * MINUTE;
    assert_eq!(phone.changes.wake_at(), Some(forgets));
    assert_eq!(
        phone.wait(forgets - phone.now),
        [Action::DeleteVault(card())]
    );
    is_deleted(&mut phone);
    assert_eq!(phone.changes.wake_at(), None);
}

#[test]
fn a_vault_that_does_not_know_the_phone_hears_of_it_once() {
    let unknown = || error("phone_not_registered", "permanent");
    let (mut phone, change) = asking(yes_to(&["r1"]));
    phone.ends(change, unknown());
    assert_eq!(phone.said, [Action::Register(HOME)]);
    phone.event(Event::Registered(HOME));
    let (change, call, _) = phone.sent();
    assert_eq!(call.params, PARAMS);
    phone.ends(change, unknown());
    assert_eq!(end_of(&mut phone), no("phone_not_registered"));

    // Without news it goes all the same. A registration that nobody has heard of doesn't count as one.
    let (mut phone, change) = asking(yes_to(&["r1"]));
    phone.ends(change, unknown());
    assert_eq!(phone.wait(30 * SECOND - 1), []);
    phone.wait(1);
    let (change, ..) = phone.sent();
    phone.ends(change, unknown());
    assert_eq!(phone.said, [Action::Register(HOME)]);

    // With a doubt the first one may have been granted: the vault asks for the keys before it looks for that.
    let (mut phone, change) = unsure(yes_to(&["r1"]));
    phone.ends(change, unknown());
    phone.event(Event::Registered(HOME));
    let (change, ..) = phone.sent();
    phone.ends(change, unknown());
    assert_eq!(end_of(&mut phone), may_be("phone_not_registered"));

    let (mut phone, change) = unsure_after_the_window(yes_to(&["r1"]));
    phone.ends(change, unknown());
    assert_eq!(end_of(&mut phone), may_be("phone_not_registered"));
}

// The lock

/// Whoever unlocks the phone may be somebody else. So a yes stays here if nothing of it has left, and its line goes first.
#[test]
fn nothing_of_a_yes_leaves_after_the_phone_was_locked() {
    // While its line is being written: the command hears it when the line is gone.
    let mut phone = Phone::connected();
    phone.event(Event::SessionUp(HOME));
    say(&mut phone, YES, yes_to(&["r1"]));
    assert_eq!(phone.event(Event::Locked), [Action::DeleteVault(card())]);
    assert_eq!(phone.event(Event::VaultStored(YES)), []);
    phone.event(Event::VaultDeleted(card()));
    assert_eq!(phone.replied(), End::NotSent);
    assert_eq!(phone.changes.wake_at(), None);

    // While it waits for the vault's computer.
    let mut phone = Phone::connected();
    say(&mut phone, YES, yes_to(&["r1"]));
    phone.event(Event::VaultStored(YES));
    phone.event(Event::Locked);
    assert_eq!(states(&phone.said), [], "its line is still there");
    assert_eq!(end_of(&mut phone), VaultEnd::NeedsAnotherYes);
    assert_eq!(phone.event(Event::SessionUp(HOME)), []);

    // While the phone registers.
    let (mut phone, change) = asking(yes_to(&["r1"]));
    phone.ends(change, error("phone_not_registered", "permanent"));
    phone.event(Event::Locked);
    assert_eq!(end_of(&mut phone), VaultEnd::NeedsAnotherYes);
    assert_eq!(phone.event(Event::Registered(HOME)), []);

    // One that waits for the lines from before the start.
    let (changes, _) = Changes::start(
        Found::default(),
        Now {
            steady: 0,
            real: REAL,
            lasting: REAL,
        },
    );
    let mut changes = changes;
    let now = Now {
        steady: 0,
        real: REAL,
        lasting: REAL,
    };
    let yes = yes_to(&["r1"]);
    let event = Event::VaultYes {
        id: YES,
        again: false,
        yes,
    };
    assert_eq!(changes.handle(event, now), []);
    let said = changes.handle(Event::Locked, now);
    let end = End::NotSent;
    assert_eq!(said, [Action::Reply(phone_changes::Reply { id: YES, end })]);
}

/// What is out can't be called back. If it surely hasn't arrived, it doesn't go once more. If it may have, the same bytes
/// find out what became of it.
#[test]
fn a_yes_that_is_out_when_the_phone_is_locked_goes_again_only_to_find_out() {
    let (mut phone, change) = asking(yes_to(&["r1"]));
    assert_eq!(phone.event(Event::Locked), []);
    phone.ends(change, DID_NOT_RUN);
    assert_eq!(end_of(&mut phone), VaultEnd::NeedsAnotherYes);

    let (mut phone, change) = asking(yes_to(&["r1"]));
    phone.event(Event::Locked);
    phone.ends(change, error("phone_not_registered", "permanent"));
    assert_eq!(end_of(&mut phone), VaultEnd::NeedsAnotherYes);

    let (mut phone, change) = asking(yes_to(&["r1"]));
    phone.event(Event::Locked);
    phone.ends(change, LOST);
    assert_eq!(states(&phone.said), [VaultState::Unsure]);
    phone.wait(SECOND);
    let (change, call, _) = phone.sent();
    assert_eq!(call.params, PARAMS);
    phone.event(Event::Locked);
    phone.ends(change, ran(GRANTED));
    assert_eq!(states(&phone.said), [VaultState::Telling]);
}

// The card

fn telling() -> (Phone, ChangeId) {
    let (mut phone, change) = asking(yes_to(&["r1"]));
    phone.ends(change, ran(GRANTED));
    is_deleted(&mut phone);
    let (change, ..) = phone.sent();
    (phone, change)
}

#[test]
fn the_card_is_told_until_it_has_heard() {
    for heard in [
        ran(r#"{"result":{"ok":true,"alreadyAnswered":false}}"#),
        ran(r#"{"ok":true,"alreadyAnswered":true}"#),
        ran(r#"{"ok":false,"code":"conflict"}"#),
        ran(r#"{"ok":false,"code":"not_found"}"#),
        refused("elicitation_expired"),
        refused("elicitation_not_found"),
    ] {
        let (mut phone, mut change) = telling();
        let vain = [
            LOST,
            DID_NOT_RUN,
            ran(r#"{"what":1}"#),
            refused("consent_unavailable"),
            refused("elicitation_store_error"),
            refused("cancelled"),
        ];
        for (outcome, pause) in vain.into_iter().zip([1, 2, 4, 8, 15, 15]) {
            phone.ends(change, outcome);
            assert_eq!(phone.said, []);
            assert_eq!(phone.wait(pause * SECOND - 1), []);
            phone.wait(1);
            let (next, call, _) = phone.sent();
            assert_eq!(call.params, ANSWER);
            change = next;
        }
        phone.ends(change, heard);
        assert_eq!(states(&phone.said), [VaultState::Over(allowed(true))]);
        assert_eq!(gone(&phone.said).len(), 1);
    }
}

fn gone(said: &[Action]) -> Vec<Gone> {
    let gone = said.iter().filter_map(|action| match action {
        Action::DeleteOwed { gone, .. } => Some(gone.clone()),
        _ => None,
    });
    gone.collect()
}

/// The vault has granted it, and the approvals don't take it. The person hears that the permission is there, and the code
/// goes into the record.
#[test]
fn a_card_that_does_not_take_the_yes_is_named() {
    for outcome in [
        refused("elicitation_invalid_choice"),
        ran(r#"{"ok":false,"code":"elicitation_invalid_choice"}"#),
    ] {
        let (mut phone, change) = telling();
        phone.ends(change, outcome);
        assert_eq!(states(&phone.said), [VaultState::Over(allowed(false))]);
        let [Gone::Refused(Owed::CardAllowed { card, .. }, code)] = &gone(&phone.said)[..] else {
            panic!("{:?}", phone.said);
        };
        assert_eq!(
            (card.as_str(), code.as_str()),
            ("card-1", "elicitation_invalid_choice")
        );
        // Another envelope would only be refused by the vault, and that would sound as if nothing were allowed.
        say(&mut phone, CommandId(78), yes_to(&["r1"]));
        assert_eq!(phone.replied(), End::NotSent);
    }
}

#[test]
fn a_fonso_that_waits_comes_before_small_things_and_their_rest() {
    let (mut phone, change) = asking(yes_to(&["r1"]));
    // Something small was lost, so the small things rest for a while.
    let read = |notice| Event::Owe(MAC, Owed::NoticeRead { notice });
    phone.event(read(1));
    let (small, ..) = phone.sent();
    phone.ends(small, LOST);
    phone.event(read(2));
    assert_eq!(sends(&phone.said), []);
    phone.ends(change, ran(GRANTED));
    let (change, call, _) = phone.sent();
    assert_eq!(call.operation, "consent.answer");
    assert_eq!(orders(&phone.said), [Order::Now]);
    // When it's lost, it rests alone, and for a second only.
    phone.ends(change, LOST);
    assert_eq!(phone.said, []);
    phone.wait(SECOND);
    let (_, call, _) = phone.sent();
    assert_eq!(call.operation, "consent.answer");
}

#[test]
fn the_card_is_told_for_an_hour_longer_than_the_request_lives() {
    let (mut phone, change) = asking(yes_to(&["r1"]));
    phone.event(Event::SessionDown(MAC));
    phone.ends(change, ran(GRANTED));
    is_deleted(&mut phone);
    assert_eq!(phone.wait(70 * MINUTE - 1), []);
    phone.wait(1);
    assert_eq!(states(&phone.said), [VaultState::Over(allowed(false))]);
    assert!(matches!(gone(&phone.said)[..], [Gone::TooOld(_)]));
}

// The start

/// What the store has kept when the app ends: the line of the yes, and the one for the card once the vault has granted it.
fn kept() -> (VaultLine, OwedLine) {
    let mut phone = Phone::connected();
    phone.event(Event::SessionUp(HOME));
    say(&mut phone, YES, yes_to(&["r1"]));
    let [Action::StoreVault(_, line)] = &phone.said[..] else {
        panic!("{:?}", phone.said);
    };
    let line = line.clone();
    phone.event(Event::VaultStored(YES));
    let (change, ..) = phone.sent();
    phone.ends(change, ran(GRANTED));
    let mut owed = phone.said.iter().filter_map(|action| match action {
        Action::StoreOwed(MAC, line) => Some(line.clone()),
        _ => None,
    });
    (line, owed.next().expect("it's owed"))
}

/// A start `after` the yes, with what the store has kept, and what is said about it.
fn started(after: Millis, line: VaultLine, owed: Option<OwedLine>) -> (Phone, Vec<Action>) {
    let mut phone = Phone::new();
    phone.now = after;
    let now = Now {
        steady: after,
        real: REAL + after,
        lasting: REAL + after,
    };
    let owed = owed.map(|line| (MAC, line)).into_iter().collect();
    let found = Found {
        owed,
        ..Found::default()
    };
    let (changes, mut said) = Changes::start(found, now);
    phone.changes = changes;
    phone.event(Event::VaultFound(vec![line]));
    said.append(&mut phone.said);
    (phone, said)
}

#[test]
fn a_yes_from_before_the_start_is_asked_about_with_the_same_bytes() {
    let (mut phone, said) = started(20 * SECOND, kept().0, None);
    assert_eq!(states(&said), [VaultState::Unsure]);
    phone.event(Event::SessionUp(HOME));
    let (change, call, _) = phone.sent();
    assert_eq!(call.params, PARAMS);
    let mut refused = phone;
    refused.ends(change, error("approval_invalid", "permanent"));
    // Nobody knows how long the app was away, so the vault may have forgotten it.
    assert_eq!(end_of(&mut refused), may_be("approval_invalid"));

    let (mut phone, _) = started(20 * SECOND, kept().0, None);
    phone.event(Event::SessionUp(MAC));
    phone.event(Event::SessionUp(HOME));
    let (change, ..) = phone.sent();
    phone.ends(change, ran(GRANTED));
    let (_, call, _) = phone.sent();
    assert_eq!(
        call.params, ANSWER,
        "the card's own bytes are the same, too"
    );

    // The request is over by now.
    let (mut phone, said) = started(10 * MINUTE, kept().0, None);
    let end = VaultEnd::MayBeAllowed { said: None };
    assert_eq!(states(&said), [VaultState::Unsure, VaultState::Over(end)]);
    assert_eq!(deletes(&said), 0, "the next start still has to know it");
    phone.event(Event::SessionUp(HOME));
    assert_eq!(phone.said, []);
}

#[test]
fn when_both_lines_are_there_the_vault_is_not_asked_again() {
    let (line, written) = kept();
    let old = OwedLine {
        key: "card:1:card-1".into(),
        content: r#"{"CardAllowed":{"card":"card-1","round":1,"command":77,"answer":"{\"elicitationId\":\"card-1\", \"envelope_b64url\":\"eyJk\",\"choiceId\":\"allow\" }","until":1800000600000,"left_out":[]}}"#.into(),
        since: REAL,
    };
    assert_eq!(written, old);
    assert_eq!(
        line.content,
        r#"{"command":77,"call":"Secret","params":"{ \"signature_b64url\":\"MEUC\",  \"envelope_b64url\":\"eyJk\" , \"card_ref\":\"card-1\"}","requests":["r1"],"all_or_nothing":false,"answer":"{\"elicitationId\":\"card-1\", \"envelope_b64url\":\"eyJk\",\"choiceId\":\"allow\" }","until":1800000600000,"since":1800000000000}"#
    );
    let (mut phone, said) = started(20 * SECOND, line, Some(old));
    assert_eq!(
        said,
        [
            Action::Vault(card(), VaultState::Telling),
            Action::DeleteVault(card())
        ]
    );
    phone.event(Event::SessionUp(HOME));
    assert_eq!(phone.said, []);
    phone.event(Event::SessionUp(MAC));
    let (change, call, _) = phone.sent();
    assert_eq!(call.params, ANSWER);
    phone.ends(change, ran(r#"{"ok":true,"alreadyAnswered":true}"#));
    assert_eq!(states(&phone.said), [VaultState::Over(allowed(true))]);
    assert!(matches!(
        gone(&phone.said).as_slice(),
        [Gone::Done(Owed::CardAllowed { .. })]
    ));
    phone.event(Event::SessionUp(MAC));
    assert_eq!(phone.said, []);
}

/// The lines for the vault are sealed and come later than what is owed. The card may have heard by then.
#[test]
fn a_card_that_has_heard_before_the_lines_are_known_is_not_asked_about() {
    let (line, owed) = kept();
    let now = Now {
        steady: 0,
        real: REAL + SECOND,
        lasting: REAL + SECOND,
    };
    let found = Found {
        owed: vec![(MAC, owed)],
        ..Found::default()
    };
    let mut phone = Phone::new();
    phone.changes = Changes::start(found, now).0;
    phone.event(Event::SessionUp(HOME));
    phone.event(Event::SessionUp(MAC));
    let (change, ..) = phone.sent();
    phone.ends(change, ran(r#"{"ok":true,"alreadyAnswered":false}"#));
    assert_eq!(states(&phone.said), [VaultState::Over(allowed(true))]);
    phone.event(Event::VaultFound(vec![line]));
    assert_eq!(phone.said, [Action::DeleteVault(card())]);
}

/// The person has unpaired one of the two computers before the storage's key was open.
#[test]
fn a_line_that_names_a_computer_that_has_gone_ends_as_if_it_had_been_known() {
    let found = |unpaired| {
        let mut phone = Phone::new();
        phone.now = 20 * SECOND;
        let now = Now {
            steady: phone.now,
            real: REAL + phone.now,
            lasting: REAL + phone.now,
        };
        phone.changes = Changes::start(Found::default(), now).0;
        phone.event(Event::Unpaired(unpaired));
        phone.event(Event::VaultFound(vec![kept().0]));
        phone
    };

    let phone = found(HOME);
    let end = VaultEnd::MayBeAllowed { said: None };
    assert_eq!(
        phone.said,
        [
            Action::Vault(card(), VaultState::Unsure),
            Action::DeleteVault(card()),
            Action::Vault(card(), VaultState::Over(end))
        ]
    );

    let mut phone = found(MAC);
    assert_eq!(states(&phone.said), [VaultState::Unsure]);
    phone.event(Event::SessionUp(HOME));
    let (change, ..) = phone.sent();
    phone.ends(change, ran(GRANTED));
    assert_eq!(
        phone.said,
        [
            Action::DeleteVault(card()),
            Action::Vault(card(), VaultState::Over(allowed(false)))
        ],
        "nothing is owed to the card's computer"
    );
}

/// Somebody has set the clock back by an hour. The request doesn't live longer for that.
#[test]
fn a_clock_that_was_set_back_makes_no_request_live_longer() {
    let (mut phone, _) = started(-HOUR, kept().0, None);
    phone.wait(10 * MINUTE - 1);
    assert_eq!(states(&phone.said), []);
    phone.wait(1);
    assert_eq!(states(&phone.said).len(), 1);
    assert_eq!(phone.changes.wake_at(), Some(23 * HOUR + 10 * MINUTE));

    // And it isn't remembered longer, either.
    assert_eq!(phone.wait(24 * HOUR), [Action::DeleteVault(card())]);
}

#[test]
fn a_line_whose_bytes_are_lost_leaves_a_doubt() {
    let line = VaultLine {
        content: String::new(),
        ..kept().0
    };
    let (mut phone, said) = started(0, line, None);
    let end = VaultEnd::MayBeAllowed {
        said: Some(Said::Unreadable),
    };
    assert_eq!(states(&said), [VaultState::Over(end)]);
    assert_eq!(deletes(&said), 1);
    say(&mut phone, CommandId(78), yes_to(&["r1"]));
    assert_eq!(phone.replied(), End::NotSent);
}

#[test]
fn a_yes_that_is_given_again_only_goes_when_its_line_is_there() {
    let again = |id| Event::VaultYes {
        id,
        again: true,
        yes: yes_to(&["r1"]),
    };
    let (mut phone, _) = started(20 * SECOND, kept().0, None);
    phone.event(again(YES));
    assert_eq!(phone.said.len(), 1);
    assert_eq!(phone.replied(), End::Done(Done::Kept));
    let mut phone = Phone::connected();
    phone.event(again(YES));
    assert_eq!(phone.said.len(), 1);
    assert_eq!(phone.replied(), End::NotSent, "the person decides again");
}

/// The lines are sealed, and the key may take a while.
#[test]
fn before_the_lines_are_known_a_yes_waits() {
    let start = || {
        let now = Now {
            steady: 0,
            real: REAL,
            lasting: REAL,
        };
        let mut phone = Phone::new();
        phone.changes = Changes::start(Found::default(), now).0;
        phone.event(Event::SessionUp(HOME));
        phone
    };
    let another = CommandId(78);
    let mut phone = start();
    say(&mut phone, another, yes_to(&["r1"]));
    assert_eq!(phone.said, []);
    phone.event(Event::VaultFound(vec![kept().0]));
    assert_eq!(phone.replied(), End::NotSent, "there's one already");
    assert_eq!(sends(&phone.said).len(), 1);

    let mut phone = start();
    say(&mut phone, another, yes_to(&["r1"]));
    phone.event(Event::VaultFound(Vec::new()));
    assert!(matches!(phone.said[..], [Action::StoreVault(..)]));

    let mut phone = start();
    say(&mut phone, another, yes_to(&["r1"]));
    phone.wait(30 * SECOND);
    assert_eq!(phone.replied(), End::NotSent);
    let mut phone = start();
    phone.event(Event::VaultYes {
        id: YES,
        again: true,
        yes: yes_to(&["r1"]),
    });
    phone.wait(30 * SECOND);
    assert_eq!(phone.replied(), MAYBE, "its line may still be there");
}

// The storage and the pairing

#[test]
fn without_its_line_nothing_goes() {
    for (trouble, why) in [
        (StorageTrouble::Full, Why::StorageFull),
        (StorageTrouble::Other, Why::Storage),
    ] {
        let mut phone = Phone::connected();
        phone.event(Event::SessionUp(HOME));
        say(&mut phone, YES, yes_to(&["r1"]));
        phone.event(Event::VaultNotStored(YES, trouble));
        assert_eq!(phone.said.len(), 1);
        assert_eq!(phone.replied(), End::Refused(Refused::from(why)));
        assert_eq!(phone.changes.wake_at(), None);
    }
    // A storage that says nothing may still have written it.
    let mut phone = Phone::connected();
    phone.event(Event::SessionUp(HOME));
    say(&mut phone, YES, yes_to(&["r1"]));
    phone.wait(MINUTE);
    assert_eq!(deletes(&phone.said), 1);
    assert_eq!(phone.replied(), MAYBE);
    phone.event(Event::VaultStored(YES));
    assert_eq!(phone.said, []);
}

#[test]
fn without_the_vaults_computer_nobody_knows_and_without_the_cards_nobody_is_told() {
    let (mut phone, change) = asking(yes_to(&["r1"]));
    phone.event(Event::Unpaired(HOME));
    let end = VaultEnd::MayBeAllowed { said: None };
    assert_eq!(
        phone.said,
        [
            Action::DeleteVault(card()),
            Action::Vault(card(), VaultState::Over(end))
        ]
    );
    phone.ends(change, ran(GRANTED));
    assert_eq!(phone.said, []);

    let (mut phone, change) = asking(yes_to(&["r1"]));
    phone.event(Event::Unpaired(MAC));
    assert_eq!(phone.said, []);
    phone.ends(change, ran(GRANTED));
    assert_eq!(
        phone.said,
        [
            Action::DeleteVault(card()),
            Action::Vault(card(), VaultState::Over(allowed(false)))
        ]
    );
}

#[test]
fn nothing_that_is_printed_shows_a_signature() {
    let (phone, _) = asking(yes_to(&["r1"]));
    let event = Event::VaultYes {
        id: YES,
        again: false,
        yes: yes_to(&["r1"]),
    };
    let found = Event::VaultFound(vec![kept().0]);
    let (telling, _) = telling();
    let (_, line) = kept();
    let owed = Owed::CardAllowed {
        card: "card-1".into(),
        round: 1,
        command: 77,
        answer: CardAnswer(ANSWER.into()),
        until: 0,
        left_out: Vec::new(),
    };
    let printed = format!(
        "{event:?} {found:?} {:?} {:?} {line:?} {owed:?}",
        phone.said, telling.said
    );
    for secret in ["MEUC", "eyJk"] {
        assert!(!printed.contains(secret), "{printed}");
    }
}
