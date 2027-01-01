//! A change from the tap to its end.

use crate::support::*;

fn send(setting: Option<&str>) -> Value {
    let in_force = setting.unwrap_or("ask_first");
    policies(&[policy("send", setting, in_force, &["email"])], &[])
}

fn opened() -> Bench {
    Bench::opened(&row("a"), &send(None))
}

const SAVING: ChangeState = ChangeState::Saving {
    asks_the_person: false,
};

/// The computer asks for the person's check whenever the Fonsos can do more afterwards, and the answer takes minutes then. The page says
/// it only where it's sure.
#[test]
fn whatever_lifts_a_setting_asks_the_person() {
    for (own, in_force, effect, says_so, waits) in [
        (Some("block"), "block", Effect::AskFirst, true, true),
        (None, "block", Effect::AskFirst, true, true),
        (None, "?", Effect::AskFirst, false, true),
        (Some("allow"), "allow", Effect::AskFirst, false, false),
        (None, "allow", Effect::AskFirst, false, false),
        (Some("block"), "block", Effect::Allow, true, true),
        (Some("ask_first"), "ask_first", Effect::Block, false, false),
    ] {
        let list = policies(&[policy("send", own, in_force, &["email"])], &[]);
        let mut bench = Bench::opened(&row("a"), &list);
        let case = format!("{own:?} {in_force} {effect:?}");
        let offered = bench.setting("send").choices;
        let choice = offered.iter().find(|choice| choice.effect == effect);
        assert_eq!(
            choice.map(|its| its.asks_the_person),
            Some(says_so),
            "{case}"
        );
        bench.sets("send", effect);
        let saving = ChangeState::Saving {
            asks_the_person: says_so,
        };
        assert_eq!(bench.state(), Some(saving), "{case}");
        let call = bench.goes_out(&row("a"));
        assert_eq!(call.may_ask_the_person, waits, "{case}");
    }
}

#[test]
fn a_setting_is_saved_when_the_list_shows_it() {
    let mut bench = opened();
    bench.sets("send", Effect::Allow);
    // The list is read first, and nothing has gone out.
    assert!(!bench.has_call());
    let waits = ChangeState::Saving {
        asks_the_person: true,
    };
    assert_eq!(bench.state(), Some(waits));
    assert!(!bench.page().can_change);
    assert!(bench.setting("send").changing);
    let call = bench.goes_out(&row("a"));
    assert_eq!(call.operation, Operation::SetPolicy);
    assert_eq!((&call.computer, &*call.connection), (&key(0), "a"));
    assert!(call.may_ask_the_person);
    assert_eq!(
        call.params,
        r#"{"connection_id":"a","action":"send","effect":"allow"}"#
    );

    bench.ends(&call, &json!({"outcome": "set"}));
    assert_eq!(bench.state(), Some(SAVING));
    // Until the list has come, the page shows what the computer said last, and not what was tapped.
    assert_eq!(bench.setting("send").now, SettingNow::Is(Effect::AskFirst));
    bench.hears("policies.list", &send(Some("allow")));
    assert_eq!(bench.state(), Some(ChangeState::Saved));
    assert_eq!(bench.setting("send").now, SettingNow::Is(Effect::Allow));
    assert!(bench.page().can_change);
}

/// No call says whose sign-in it means, so the phone looks before each one.
#[test]
fn nothing_goes_out_when_another_sign_in_is_there_by_then() {
    for (other, standing) in [
        (
            vec![with(row("a"), json!({"credential": "other"}))],
            Standing::Gone,
        ),
        (vec![], Standing::Gone),
        (vec![json!({"connection_id": "a"})], Standing::CantRead),
    ] {
        let mut bench = opened();
        bench.sets("send", Effect::Allow);
        bench.hears("connections.overview", &overview("d2", &other));
        assert!(!bench.has_call());
        assert_eq!(bench.page().standing, standing);
    }
}

#[test]
fn a_silent_computer_gets_nothing_and_the_page_says_so() {
    let mut bench = opened();
    bench.sets("send", Effect::Block);
    bench.is_silent("connections.overview");
    assert!(!bench.has_call());
    assert_eq!(bench.state(), Some(ChangeState::NotSent));
}

#[test]
fn a_tap_on_something_that_looks_different_by_now_does_nothing() {
    let mut bench = opened();
    let tapped = bench.setting("send").stamp;
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.hears("policies.list", &send(Some("block")));
    bench.orders.clear();
    let tap = |stamp| Event::Set {
        action: "send".into(),
        stamp,
        effect: Effect::Allow,
    };
    bench.does(tap(tapped));
    assert_eq!(bench.orders, []);
    let now = bench.setting("send").stamp;
    bench.does(tap(now));
    assert_eq!(bench.asked(), ["connections.overview"]);
}

#[test]
fn what_is_set_already_is_not_set_again() {
    let mut bench = Bench::opened(&row("a"), &send(Some("block")));
    bench.sets("send", Effect::Block);
    assert_eq!(bench.asked(), [""; 0]);
}

#[test]
fn changes_of_one_connection_go_one_after_the_other() {
    let mut bench = opened();
    bench.sets("send", Effect::Allow);
    let call = bench.goes_out(&row("a"));
    bench.sets("send", Effect::Block);
    bench.does(Event::StartRule);
    bench.does(Event::Draft(Edit::AnyFonso));
    assert!(!bench.draft().can_add);
    bench.adds();
    assert_eq!(bench.asked(), [""; 0]);
    bench.ends(&call, &json!({"outcome": "declined"}));
    assert_eq!(bench.state(), Some(ChangeState::NotVerified));
    assert!(bench.draft().can_add);
}

/// Whatever becomes of it, nothing goes a second time by itself, and "saved" needs a proof.
#[test]
fn after_a_doubt_the_list_decides() {
    for (list, state) in [
        (send(Some("allow")), ChangeState::Saved),
        (send(None), ChangeState::NotKnown),
        (send(Some("block")), ChangeState::NotKnown),
        (policies(&[], &[]), ChangeState::NotKnown),
    ] {
        let mut bench = opened();
        bench.sets("send", Effect::Allow);
        let call = bench.goes_out(&row("a"));
        bench.does(Event::Ended(call.id, End::NotKnown));
        assert_eq!(bench.state(), Some(ChangeState::Checking));
        assert!(!bench.page().can_change);
        bench.hears("policies.list", &list);
        assert_eq!(bench.state(), Some(state));
        assert!(!bench.has_call());
        assert!(
            bench.page().can_change,
            "the person can look and decide again"
        );
    }
}

#[test]
fn an_answer_that_nobody_can_read_is_a_doubt() {
    for body in [json!({"outcome": "a new word"}), json!([]), json!({})] {
        let mut bench = opened();
        bench.sets("send", Effect::Allow);
        let call = bench.goes_out(&row("a"));
        bench.ends(&call, &body);
        assert_eq!(bench.state(), Some(ChangeState::Checking), "{body}");
    }
}

/// A list that was asked for before the end of the change says nothing about it.
#[test]
fn an_older_list_does_not_settle_a_doubt() {
    let mut bench = opened();
    bench.sets("send", Effect::Allow);
    let call = bench.goes_out(&row("a"));
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    let old = bench.take("policies.list");
    bench.does(Event::Ended(call.id, End::NotKnown));
    bench.answers(&old, &send(None));
    assert_eq!(bench.state(), Some(ChangeState::Checking));
    bench.hears("policies.list", &send(Some("allow")));
    assert_eq!(bench.state(), Some(ChangeState::Saved));
}

#[test]
fn a_list_that_can_not_be_read_afterwards_changes_nothing_about_the_word_of_the_computer() {
    for (end, state) in [
        (
            End::Answer(br#"{"outcome":"set"}"#),
            ChangeState::SavedNotShown,
        ),
        (End::NotKnown, ChangeState::NotKnown),
    ] {
        let mut bench = opened();
        bench.sets("send", Effect::Allow);
        let call = bench.goes_out(&row("a"));
        bench.does(Event::Ended(call.id, end));
        bench.is_silent("policies.list");
        assert_eq!(bench.state(), Some(state));
        assert_eq!(bench.page().policies, Part::CantRead);
    }
}

/// The page is read once more after a refusal, because it says that something is other than on the screen.
#[test]
fn each_refusal_has_its_reason() {
    let detail: &[u8] = br#"{"field":"target.value","tool":"remove","rule_id":"r1"}"#;
    let tool = |text: &str| {
        let shown = Bench::with_tools(&[with(tool("x", 1, "active"), json!({ "title": text }))]);
        shown.tools().others[0].title.clone()
    };
    for (code, refused) in [
        ("caller_not_allowed", Refused::NotAllowedHere),
        ("unknown_action", Refused::ActionGone),
        ("action_unavailable", Refused::ActionOff),
        ("email_rule_required", Refused::NeedsMailRule),
        ("public_mail_domain", Refused::PublicMailDomain),
        ("invalid_target_value", Refused::BadTarget),
        ("invalid_request", Refused::BadTarget),
        ("target_kind_not_declared", Refused::WrongTargetKind),
        (
            "tool_revision_changed",
            Refused::ToolChanged {
                tool: Some(tool("remove")),
            },
        ),
        ("unknown_tool", Refused::ToolGone),
        ("tool_not_held", Refused::ToolNotApprovable),
        (
            "stopped_by_deny",
            Refused::StoppedByRule {
                message: Some(tool("Remove it first.")),
                rule: Some("r1".into()),
            },
        ),
        (
            "local_server_needs_this_computer",
            Refused::OnlyOnTheComputer,
        ),
        (
            "store_failure",
            Refused::Other {
                code: Some("store_failure".into()),
            },
        ),
        // This could be anything, so it goes into no record.
        ("Mila wrote this", Refused::Other { code: None }),
    ] {
        let mut bench = opened();
        bench.sets("send", Effect::Allow);
        let call = bench.goes_out(&row("a"));
        let detail = Some(detail);
        bench.does(Event::Ended(
            call.id,
            End::Refused {
                code,
                detail,
                message: Some("Remove it first."),
            },
        ));
        assert_eq!(bench.state(), Some(ChangeState::Refused(refused)), "{code}");
        assert_eq!(bench.asked(), ["policies.list"]);
    }
    let mut bench = opened();
    bench.sets("send", Effect::Allow);
    let call = bench.goes_out(&row("a"));
    bench.is_refused(&call, "operator_confirmation_unavailable");
    assert_eq!(bench.state(), Some(ChangeState::NotVerified));
    assert_eq!(bench.asked(), [""; 0]);

    let mut bench = opened();
    bench.sets("send", Effect::Allow);
    let call = bench.goes_out(&row("a"));
    bench.is_refused(&call, "unknown_connection");
    assert_eq!(bench.page().standing, Standing::Gone);
}

/// The row was only there because of its saved "Allow".
#[test]
fn a_row_that_goes_with_its_tighter_setting_was_saved() {
    let off = json!({"available": false});
    let saved = with(policy("send", Some("allow"), "allow", &["email"]), off);
    let read = policy("read", None, "ask_first", &[]);
    for (end, omitted, state) in [
        (
            End::Answer(br#"{"outcome":"set"}"#),
            None,
            ChangeState::Saved,
        ),
        (
            End::Answer(br#"{"outcome":"set"}"#),
            Some(1),
            ChangeState::SavedNotShown,
        ),
        // Without the word of the computer, the service can have lost the action all the same.
        (End::NotKnown, None, ChangeState::NotKnown),
    ] {
        let mut bench = Bench::opened(&row("a"), &policies(&[saved.clone(), read.clone()], &[]));
        bench.sets("send", Effect::AskFirst);
        let call = bench.goes_out(&row("a"));
        assert!(!call.may_ask_the_person);
        bench.does(Event::Ended(call.id, end));
        let mut list = policies(std::slice::from_ref(&read), &[]);
        if let Some(omitted) = omitted {
            list["rules_omitted"] = omitted.into();
        }
        bench.hears("policies.list", &list);
        assert_eq!(bench.state(), Some(state));
    }
}

/// The person leaves while the computer asks them who is there. The change goes on, and the next visit begins with its end.
#[test]
fn a_change_goes_on_when_the_page_is_left() {
    let mut bench = opened();
    bench.sets("send", Effect::Allow);
    let call = bench.goes_out(&row("a"));
    bench.does(Event::Close);
    bench.does(Event::Front(Some(Front::List)));
    bench.orders.clear();
    bench.does(Event::Ended(call.id, End::NotKnown));
    assert_eq!(bench.orders, [], "nobody looks at it");

    bench.opens(0, "a");
    assert_eq!(bench.asked(), ["connections.overview"]);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    assert_eq!(bench.state(), Some(ChangeState::Checking));
    bench.hears("policies.list", &send(Some("allow")));
    assert_eq!(bench.state(), Some(ChangeState::Saved));
    // Its end was for its reader.
    bench.does(Event::Close);
    bench.opens(0, "a");
    assert_eq!(bench.state(), None);
}

/// Its end is known, and nobody was there to read it.
#[test]
fn a_change_that_was_refused_after_the_page_was_left_is_forgotten() {
    let mut bench = opened();
    bench.sets("send", Effect::Allow);
    let call = bench.goes_out(&row("a"));
    bench.does(Event::Close);
    bench.is_refused(&call, "store_failure");
    bench.opens(0, "a");
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    assert_eq!(bench.state(), None);
    assert!(bench.page().can_change);
}

/// The old change can still be running there, so the new sign-in waits for its end, and never hears of it.
#[test]
fn another_sign_in_under_the_same_id_never_shows_the_change_of_the_first_one() {
    let mut bench = opened();
    bench.sets("send", Effect::Allow);
    let call = bench.goes_out(&row("a"));
    let other = with(row("a"), json!({"credential": "other"}));
    bench.does(Event::Pull);
    bench.hears(
        "connections.overview",
        &overview("d2", std::slice::from_ref(&other)),
    );
    assert_eq!(bench.page().standing, Standing::Gone);
    bench.opens(0, "a");
    bench.hears("connections.overview", &overview("d2", &[other]));
    bench.hears("policies.list", &send(None));
    assert_eq!(bench.state(), None);
    assert!(!bench.page().can_change);
    bench.does(Event::Ended(call.id, End::NotKnown));
    assert_eq!(bench.state(), None);
    bench.hears("policies.list", &send(Some("allow")));
    assert!(bench.page().can_change);
    assert_eq!(bench.state(), None);
}

#[test]
fn asking_for_access_is_switched_and_shown_as_the_computer_has_it() {
    let its = |on: bool| with(row("a"), json!({ "ask_for_access": on }));
    let mut bench = Bench::opened(&its(true), &send(None));
    bench.does(Event::AskForAccess(true));
    assert_eq!(bench.asked(), [""; 0], "it's on");
    bench.does(Event::AskForAccess(false));
    let call = bench.goes_out(&its(true));
    assert_eq!(call.operation, Operation::AskForAccess);
    assert_eq!(call.params, r#"{"connection_id":"a","on":false}"#);
    assert!(!call.may_ask_the_person);
    bench.ends(
        &call,
        &json!({"connection_id": "a", "ask_for_access": false}),
    );
    let shown = |bench: &Bench| bench.page().facts.unwrap().ask_for_access;
    assert_eq!(shown(&bench), Some(true));
    bench.hears("connections.overview", &overview("d2", &[its(false)]));
    assert_eq!(shown(&bench), Some(false));
    assert_eq!(bench.state(), Some(ChangeState::Saved));
    // A connection without it has no switch.
    let mut bench = opened();
    bench.does(Event::AskForAccess(true));
    assert_eq!(bench.asked(), [""; 0]);
}

#[test]
fn another_computers_reply_does_not_settle_ask_for_access() {
    let its = |on: bool| with(row("a"), json!({ "ask_for_access": on }));
    let mut bench = Bench::new(2);
    bench.opens(0, "a");
    bench.hears("connections.overview", &overview("d1", &[its(true)]));
    bench.does(Event::AskForAccess(false));
    let call = bench.goes_out(&its(true));
    bench.ends(
        &call,
        &json!({"connection_id": "a", "ask_for_access": false}),
    );
    let readback = bench.take("connections.overview");
    assert_eq!(readback.computer, key(0));

    bench.does(Event::Close);
    bench.does(Event::Front(Some(Front::List)));
    let _ = bench.take("connections.overview");
    let other = bench.take("connections.overview");
    assert_eq!(other.computer, key(1));
    let clicked = bench
        .all
        .list(phone_causes::Language::English)
        .rows
        .into_iter()
        .find(|row| row.key.computer == key(0))
        .unwrap();
    bench.does(Event::Open {
        key: clicked.key,
        seen: Some(clicked.seen),
    });
    bench.does(Event::Front(Some(Front::Connection)));

    bench.answers(&other, &overview("d2", &[row("b")]));
    assert_eq!(
        bench.state(),
        Some(SAVING),
        "the phone stops checking before the computer with the changed setting replies"
    );
    bench.answers(&readback, &overview("d2", &[its(false)]));
    assert_eq!(bench.state(), Some(ChangeState::Saved));
}

/// A Fonso has asked for more access, and the page leads to the approval that waits. While the person taps, another one can have come in its
/// place. Then nothing opens, because they meant the one that they saw.
#[test]
fn the_approval_for_more_access_opens_from_the_page() {
    let asks = |card: Value| {
        let needs = json!({"scopes": ["zones:read"], "asked_at_ms": 7, "card_id": card});
        with(
            row("a"),
            json!({"ask_for_access": true, "needs_access": needs}),
        )
    };
    let mut bench = Bench::opened(&asks(json!("el_1")), &send(None));
    let card = |bench: &Bench| bench.page().facts.unwrap().needs_access.unwrap().card;
    let seen = card(&bench).expect("the computer names it");
    bench.orders.clear();
    bench.does(Event::OpenCard(seen.clone()));
    let computer = bench.page().key.computer;
    let opens = Order::OpenCard {
        computer,
        card: "el_1".into(),
    };
    assert_eq!(bench.orders, [opens]);
    let mut bench = Bench::opened(&asks(json!("el_2")), &send(None));
    bench.orders.clear();
    bench.does(Event::OpenCard(seen));
    assert_eq!(bench.orders, []);
    // Without a name there's nothing to open, and what is missing stands there all the same.
    let bench = Bench::opened(&asks(json!(null)), &send(None));
    assert_eq!(card(&bench), None);
}

/// The permissions remove rules, and this page only asks for it.
#[test]
fn a_rule_is_removed_by_the_permissions() {
    let list = policies(&[], &[rule("r1", "deny", "a@x.test")]);
    let mut bench = Bench::opened(&row("a"), &list);
    let tap = |bench: &mut Bench| {
        let row = bench.policies().rules[0].clone();
        bench.does(Event::RemoveRule {
            rule: row.id,
            stamp: row.stamp,
        });
    };
    let says = |bench: &mut Bench, removal: Option<Removal>| {
        let rules = removal.map(|removal| ("r1".into(), removal));
        bench.does(Event::Removals(key(0), rules.into_iter().collect()));
    };
    bench.orders.clear();
    assert_eq!(bench.policies().rules[0].removal, Removal::NotOffered);
    tap(&mut bench);
    assert_eq!(bench.orders, []);
    let offered = Removal::Offered {
        asks_the_person: true,
    };
    says(&mut bench, Some(offered.clone()));
    assert_eq!(bench.policies().rules[0].removal, offered);
    tap(&mut bench);
    let removes = Order::Remove {
        computer: key(0),
        module: "plexus",
        rule: "r1".into(),
    };
    assert_eq!(bench.orders, [removes]);
    bench.orders.clear();
    says(&mut bench, Some(Removal::Underway));
    tap(&mut bench);
    assert_eq!(bench.orders, []);
    // The rule goes only when the list has it no more.
    says(&mut bench, Some(Removal::Removed));
    assert_eq!(bench.policies().rules.len(), 1);
    bench.hears("policies.list", &policies(&[], &[]));
    assert!(bench.policies().no_rules);
    // A list that says the same twice reads nothing.
    says(&mut bench, None);
    assert_eq!(bench.asked(), [""; 0]);
}

/// The answer that brings the computer back was asked for before the change has ended, so it can't say what became of it.
#[test]
fn a_change_that_ends_while_the_computer_is_silent_is_looked_for_when_it_is_back() {
    let asks = |on: bool| with(row("a"), json!({"ask_for_access": on}));
    let mut bench = Bench::opened(&asks(false), &send(None));
    bench.does(Event::AskForAccess(true));
    let call = bench.goes_out(&asks(false));
    bench.does(Event::Pull);
    bench.is_silent("connections.overview");
    bench.does(Event::Pull);
    bench.does(Event::Ended(call.id, End::NotKnown));
    let answer = overview("d2", &[asks(true)]);
    bench.hears("connections.overview", &answer);
    assert_eq!(bench.state(), Some(ChangeState::Checking));
    bench.hears("connections.overview", &answer);
    assert_eq!(bench.state(), Some(ChangeState::Saved));
    let lists = bench
        .asked()
        .into_iter()
        .filter(|its| *its == "connections.overview");
    assert_eq!(lists.count(), 0, "once is enough");
}
