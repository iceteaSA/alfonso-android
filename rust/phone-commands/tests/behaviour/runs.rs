//! From the press to the end of a run.

use phone_commands::{
    Came, Chat, Checked, Doing, Event, How, Kept, Notice, Opens, OpensKind, Order, PressId,
    PreviewState, RunEnd, WhyNothing,
};
use serde_json::{Value, json};

use crate::support::{
    MINUTE, Phone, REAL, SECOND, STUDIO, asks, beds, came, chat, entry, key, params, runs, said,
    subject,
};

fn water() -> Value {
    let count = json!([{"key": "count", "kind": "number", "label": "Count", "default": 20}]);
    entry("water", "Water the garden", &["reversible"], count)
}

fn clear() -> Value {
    entry("clear", "Clear the garden", &["destroys"], json!([]))
}

fn ready() -> Phone {
    Phone::with_card(&water(), &beds("v1", 1))
}

fn outcome(word: &str) -> RunEnd {
    said(&json!({ "outcome": word }))
}

#[test]
fn a_run_is_the_preview_on_the_screen() {
    let mut phone = ready();
    phone.sets("count", "3");
    phone.wait(400);
    phone.answers(&beds("v7", 3));
    phone.now += 5 * SECOND;
    phone.presses(5);
    let kept = Kept {
        press: PressId(5),
        chat: chat("ses_1"),
        command: key("garden", "water"),
        title: "Water the garden".into(),
        pressed: REAL + phone.now,
    };
    // It's known to the storage before it goes.
    assert_eq!(phone.said[0], Order::Keep(kept));
    let run = phone.run();
    assert_eq!(
        (run.press, &run.computer[..], &run.preview[..]),
        (PressId(5), STUDIO, "v7")
    );
    assert_eq!(run.command, key("garden", "water"));
    assert_eq!(params(run.args.get()), json!({"count": 3}));
    let wanted = json!({"kind": "session", "session": subject("ses_1")});
    assert_eq!(params(run.subject.get()), wanted);
    let card = phone.card();
    assert_eq!(card.doing, Some(Doing::Runs));
    assert!(!card.can_be_changed && !card.can_be_dropped && !phone.is_on());
    // While it's out, nothing touches it.
    let set = Event::Set {
        key: "count".into(),
        given: phone_commands::Given::Text("9".into()),
    };
    for event in [set, Event::Drop, Event::Front(false), Event::Front(true)] {
        assert_eq!(phone.event(event), []);
    }
    assert_eq!(phone.card().doing, Some(Doing::Runs));
}

#[test]
fn one_press_makes_one_run() {
    let mut phone = ready();
    let seen = phone.shown().id;
    let press = |id| Event::Press {
        id: PressId(id),
        seen,
        held: false,
    };
    assert_eq!(runs(phone.event(press(5))).len(), 1);
    // The finger was faster than the screen, or Android has told it twice.
    for id in [5, 6] {
        assert_eq!(phone.event(press(id)), []);
    }
    // It couldn't be brought there. Now the same preview is there again, but an echo of the old press isn't a new one.
    phone.ends(5, RunEnd::NotSent);
    assert_eq!(
        phone.card().notice,
        Some(Notice::NothingRan(WhyNothing::NotReached))
    );
    assert!(phone.is_on());
    for id in [5, 7] {
        assert_eq!(phone.event(press(id)), []);
    }
    phone.presses(8);
    assert_eq!(phone.run().press, PressId(8));
    assert_eq!(phone.card().notice, None);
}

#[test]
fn a_press_on_a_preview_that_is_gone_does_nothing() {
    let mut phone = ready();
    let seen = phone.shown().id;
    let press = Event::Press {
        id: PressId(5),
        seen,
        held: true,
    };
    phone.sets("count", "3");
    assert_eq!(phone.event(press.clone()), [], "a newer one is on its way");
    phone.wait(400);
    let id = phone.asked().id;
    assert_eq!(phone.event(press.clone()), []);
    phone.hears(id, came(&beds("v2", 3)));
    assert_eq!(phone.event(press), [], "it was made on the old one");
    phone.presses(6);
    assert_eq!(phone.run().preview, "v2");
}

#[test]
fn a_button_that_has_to_be_held_says_so() {
    let end = entry("end", "End", &["ends"], json!([]));
    let mut phone = Phone::with_card(&end, &beds("v1", 1));
    let press = |phone: &mut Phone, held| {
        let seen = phone.shown().id;
        let id = PressId(5);
        phone.event(Event::Press { id, seen, held });
        phone.said.clone()
    };
    assert_eq!(press(&mut phone, false), []);
    assert_eq!(phone.card().notice, Some(Notice::Hold));
    assert_eq!(runs(&press(&mut phone, true)).len(), 1);
    assert_eq!(phone.card().notice, None);
}

#[test]
fn nothing_goes_out_before_the_person_was_checked() {
    for (checked, notice) in [
        (Checked::No, Notice::NotChecked),
        (Checked::NotPossible, Notice::CheckNotPossible),
    ] {
        let mut phone = Phone::with_card(&clear(), &beds("v1", 1));
        assert_eq!(phone.presses(5), [Order::Check(PressId(5))]);
        assert_eq!(phone.card().doing, Some(Doing::Checks));
        // Android's own window lies over the app meanwhile.
        for event in [Event::Front(false), Event::Front(true)] {
            assert_eq!(phone.event(event), []);
        }
        phone.event(Event::Checked(PressId(5), checked));
        assert_eq!(phone.said, []);
        assert_eq!(phone.card().notice, Some(notice));
        // A second word about it comes too late.
        assert_eq!(phone.event(Event::Checked(PressId(5), Checked::Yes)), []);
        assert_eq!(phone.presses(6), [Order::Check(PressId(6))]);
        assert_eq!(
            phone.event(Event::Checked(PressId(5), Checked::Yes)),
            [],
            "of the first press"
        );
        phone.event(Event::Checked(PressId(6), Checked::Yes));
        assert_eq!(phone.run().press, PressId(6));
        assert_eq!(phone.event(Event::Checked(PressId(6), Checked::Yes)), []);
    }
}

#[test]
fn a_check_for_a_card_that_is_gone_runs_nothing() {
    let moved = Event::Moved(chat("ses_2"));
    for leaves in [
        Event::Drop,
        Event::Close,
        moved,
        Event::Unpaired(STUDIO.into()),
    ] {
        let mut phone = Phone::with_card(&clear(), &beds("v1", 1));
        phone.presses(5);
        phone.event(leaves);
        assert_eq!(
            runs(phone.event(Event::Checked(PressId(5), Checked::Yes))),
            []
        );
        assert_eq!(phone.page().card, None);
    }
}

/// The Fonso may have gone on working, and its chat isn't what the facts say any more.
#[test]
fn an_old_preview_is_read_once_more_before_the_run() {
    let mut phone = ready();
    phone.wait(MINUTE);
    assert_eq!(
        runs(phone.presses(4)).len(),
        1,
        "a minute is still new enough"
    );

    let old = || {
        let mut phone = ready();
        phone.wait(MINUTE + 1);
        phone.presses(5);
        assert_eq!(phone.card().doing, Some(Doing::ReadsFirst));
        assert_eq!(params(&phone.asked().params)["args"], json!({}));
        phone
    };
    // To the person it's the same, so it runs by itself, with the version that the service has now.
    let mut phone = old();
    phone.answers(&beds("v2", 1));
    assert_eq!(phone.run().preview, "v2");

    // It says something else now. The person presses again.
    let mut phone = old();
    phone.answers(&beds("v2", 9));
    assert_eq!(phone.said, []);
    assert_eq!(phone.card().notice, Some(Notice::HasChanged));
    assert_eq!(phone.shown().facts[0].text.as_deref(), Some("9"));
    phone.presses(6);
    assert_eq!(phone.run().preview, "v2");

    // It can't be read, now or ever.
    for nothing in [true, false] {
        let mut phone = old();
        let id = phone.asked().id;
        if nothing {
            phone.hears(id, Came::Nothing);
        } else {
            phone.wait(30 * SECOND);
            assert_eq!(phone.said, [Order::Forget(id)]);
        }
        let card = phone.card();
        assert_eq!(
            card.notice,
            Some(Notice::NothingRan(WhyNothing::NotReached))
        );
        assert_eq!(
            (card.doing, card.preview.state),
            (None, PreviewState::Failed)
        );
        assert_eq!(runs(phone.hears(id, came(&beds("v2", 1)))), [], "too late");
    }
}

#[test]
fn a_check_that_takes_long_makes_the_preview_old_as_well() {
    let mut phone = Phone::with_card(&clear(), &beds("v1", 1));
    phone.presses(5);
    phone.wait(2 * MINUTE);
    phone.event(Event::Checked(PressId(5), Checked::Yes));
    assert!(runs(&phone.said).is_empty());
    phone.answers(&beds("v2", 1));
    assert_eq!(
        phone.run().preview,
        "v2",
        "and nobody is checked twice for one press"
    );
}

#[test]
fn each_word_of_a_service_is_told_as_what_it_is() {
    for (word, how) in [
        ("applied", How::Applied),
        ("scheduled", How::Scheduled),
        ("started", How::Started),
        ("stop_incomplete", How::StopIncomplete),
        // The rules for changes have asked for it again, and that has brought nothing better.
        ("outcome_unknown", How::Open),
        (
            "not_applied",
            How::NothingRan(WhyNothing::Said("not_applied".into())),
        ),
        ("of_the_future", How::OtherWord("of_the_future".into())),
        (
            "approval_declined",
            How::NothingRan(WhyNothing::Said("approval_declined".into())),
        ),
        (
            "approval_expired",
            How::NothingRan(WhyNothing::Said("approval_expired".into())),
        ),
        (
            "approval_unavailable",
            How::NothingRan(WhyNothing::Said("approval_unavailable".into())),
        ),
        (
            "approval_busy",
            How::NothingRan(WhyNothing::Said("approval_busy".into())),
        ),
        (
            "device_proof_required",
            How::NothingRan(WhyNothing::Said("device_proof_required".into())),
        ),
        (
            "request_conflict",
            How::NothingRan(WhyNothing::Said("request_conflict".into())),
        ),
        // Summarize history in a chat that is still too short, as Magic Context records it.
        (
            "no_safe_boundary",
            How::NothingRan(WhyNothing::Said("no_safe_boundary".into())),
        ),
    ] {
        let mut phone = ready();
        phone.presses(5);
        phone.ends(5, outcome(word));
        // The person sees it, so a new start needn't tell it.
        assert_eq!(phone.said, [Order::Unkeep(PressId(5))]);
        let page = phone.page();
        assert_eq!(page.card, None);
        assert_eq!(page.end.expect("an end").how, how, "{word}");
        phone.event(Event::Dismiss);
        assert_eq!(phone.page().end, None);
    }
}

#[test]
fn nobody_knows_is_said_when_nobody_knows() {
    let open = |body: Option<&str>| RunEnd::Open {
        body: body.map(|body| body.as_bytes().to_vec()),
    };
    for (end, how) in [
        (open(None), How::Open),
        (open(Some("nonsense")), How::Open),
        // The rules for changes haven't believed this word: it came to a repeat with another body.
        (open(Some(r#"{"outcome":"request_conflict"}"#)), How::Open),
        (
            open(Some(r#"{"outcome":"new"}"#)),
            How::OtherWord("new".into()),
        ),
        (open(Some(r#"{"outcome":"outcome_unknown"}"#)), How::Open),
        // The connection was lost while it was asked again, so the reply may have ended since.
        (
            open(Some(r#"{"outcome":"stop_all_turn_not_ended"}"#)),
            How::Open,
        ),
        (RunEnd::Answered(b"nonsense".to_vec()), How::Open),
        (RunEnd::Answered(b"{}".to_vec()), How::Open),
        (RunEnd::Answered(br#"{"outcome":""}"#.to_vec()), How::Open),
    ] {
        let mut phone = ready();
        phone.presses(5);
        phone.ends(5, end.clone());
        assert_eq!(phone.page().end.expect("an end").how, how, "{end:?}");
    }
}

#[test]
fn an_end_brings_its_facts_and_what_can_be_opened() {
    let after = |body: &Value| {
        let mut phone = ready();
        phone.presses(5);
        phone.ends(5, said(body));
        phone.page().end.expect("an end")
    };
    let end = after(
        &json!({"result": {"outcome": "applied", "facts": [{"label": "Beds", "value": 3}],
        "open": {"kind": "artifact", "id": "art_1"}}}),
    );
    assert_eq!(end.facts[0].text.as_deref(), Some("3"));
    let artifact = Opens {
        kind: OpensKind::Artifact,
        id: "art_1".into(),
    };
    assert_eq!(end.opens, Some(artifact));
    for open in [
        json!({"kind": "work_item", "id": "w1"}),
        json!({"kind": "ask", "id": ""}),
        json!(null),
    ] {
        assert_eq!(
            after(&json!({"outcome": "applied", "open": open})).opens,
            None
        );
    }
}

#[test]
fn after_a_word_that_passes_the_new_preview_stands_there_and_the_person_presses_again() {
    for (word, nothing) in [
        ("preview_stale", WhyNothing::Stale),
        ("not_ready", WhyNothing::NotReady),
    ] {
        let mut phone = ready();
        phone.presses(5);
        phone.ends(5, outcome(word));
        let card = phone.card();
        assert_eq!(card.notice, Some(Notice::NothingRan(nothing.clone())));
        assert_eq!(
            card.preview.shown, None,
            "the old one doesn't hold any more"
        );
        phone.answers(&beds("v2", 1));
        assert_eq!(phone.said, [], "it never runs by itself");
        assert_eq!(phone.card().notice, Some(Notice::NothingRan(nothing)));
        phone.presses(6);
        let run = phone.run();
        assert_eq!((run.press, &run.preview[..]), (PressId(6), "v2"));
    }
}

/// "Stop everything", and the reply goes on. The next try is a new run, with a new preview and a number of its own.
#[test]
fn when_the_reply_has_not_ended_the_card_stays_for_another_run() {
    let not_ended = || outcome("stop_all_turn_not_ended");
    let mut phone = ready();
    phone.presses(5);
    phone.ends(5, not_ended());
    let card = phone.card();
    assert_eq!(card.notice, Some(Notice::ReplyNotEnded));
    assert_eq!((card.preview.shown, phone.page().end), (None, None));
    phone.answers(&beds("v2", 1));
    assert_eq!(phone.said, [], "it never runs by itself");
    assert_eq!(phone.card().notice, Some(Notice::ReplyNotEnded));
    phone.presses(6);
    let run = phone.run();
    assert_eq!((run.press, &run.preview[..]), (PressId(6), "v2"));

    // It has ended by itself meanwhile. "Run it again" beside "Nothing is running" would only confuse.
    phone.ends(6, not_ended());
    phone.answers(&json!({"version": "v3", "available": false, "reason": "nothing_running"}));
    let card = phone.card();
    assert_eq!((card.notice, phone.is_on()), (None, false));

    // The person has left the chat, and the card with it.
    let mut phone = ready();
    phone.presses(5);
    phone.event(Event::Close);
    phone.ends(5, not_ended());
    phone.event(Event::Open(chat("ses_1")));
    let page = phone.page();
    assert_eq!(page.card, None);
    assert_eq!(page.end.expect("an end").how, How::ReplyNotEnded);
}

#[test]
fn a_refused_run_leaves_the_card() {
    let refused = |code: &str, field: Option<&str>| RunEnd::Refused {
        code: code.into(),
        detail: field.map(|field| format!(r#"{{"field":"{field}"}}"#).into_bytes()),
    };
    for (end, nothing) in [
        (
            refused("unknown_command", None),
            WhyNothing::Refused("unknown_command".into()),
        ),
        (refused("unknown_method", None), WhyNothing::NotAllowed),
        (refused("not_permitted", None), WhyNothing::NotAllowed),
        (
            refused("invalid_params", Some("args.other")),
            WhyNothing::ValueNotTaken,
        ),
        (RunEnd::NotStored, WhyNothing::NotStored),
        (RunEnd::NotSent, WhyNothing::NotReached),
    ] {
        let mut phone = ready();
        phone.presses(5);
        phone.ends(5, end);
        assert_eq!(phone.said, [Order::Unkeep(PressId(5))]);
        assert_eq!(phone.card().notice, Some(Notice::NothingRan(nothing)));
        assert!(phone.is_on());
    }
    // About one of the values its row says it.
    let mut phone = ready();
    phone.presses(5);
    phone.ends(5, refused("invalid_params", Some("args.count")));
    let card = phone.card();
    assert!(card.rows[0].is_not_taken && card.notice.is_none() && !phone.is_on());
}

/// "It waits for your approval" is only said when the contract says that the service asks for one, and never while nobody knows whether
/// the run has arrived at all.
#[test]
fn waiting_for_an_approval_is_another_thing_than_finding_out_what_happened() {
    let mut phone = Phone::with_card(&clear(), &beds("v1", 1));
    phone.presses(5);
    phone.event(Event::Checked(PressId(5), Checked::Yes));
    let doing = |phone: &Phone| phone.card().doing.expect("a run is out");
    assert_eq!(doing(&phone), Doing::Runs);
    phone.wait(2 * SECOND - 1);
    assert_eq!(doing(&phone), Doing::Runs);
    phone.wait(1);
    assert_eq!(doing(&phone), Doing::WaitsForApproval);
    phone.event(Event::InDoubt(PressId(5), true));
    assert_eq!(doing(&phone), Doing::LooksWhatHappened);
    phone.event(Event::InDoubt(PressId(4), false));
    assert_eq!(doing(&phone), Doing::LooksWhatHappened);
    phone.ends(5, outcome("applied"));
    assert_eq!(phone.page().end.expect("an end").how, How::Applied);

    let mut phone = ready();
    phone.presses(5);
    phone.wait(MINUTE);
    assert_eq!(doing(&phone), Doing::Runs, "nobody has to approve this one");
}

#[test]
fn a_run_goes_on_while_the_person_is_somewhere_else() {
    let mut phone = ready();
    phone.presses(5);
    assert_eq!(phone.event(Event::Close), []);
    phone.event(Event::Open(chat("ses_2")));
    assert_eq!(phone.page().card, None, "it's the other chat's");
    // Back in time: the same card.
    phone.event(Event::InDoubt(PressId(5), true));
    phone.event(Event::Open(chat("ses_1")));
    assert_eq!(phone.card().doing, Some(Doing::LooksWhatHappened));

    // Not back in time, and the end waits.
    phone.event(Event::Close);
    phone.ends(5, outcome("applied"));
    assert_eq!(phone.said, []);
    phone.wait(10 * MINUTE - 1);
    phone.event(Event::Open(chat("ses_1")));
    assert_eq!(phone.said, [Order::Unkeep(PressId(5))]);
    assert_eq!(phone.page().end.expect("an end").how, How::Applied);
    assert_eq!(phone.wait(MINUTE), [], "and stays until it was read");
    assert!(phone.page().end.is_some());
    phone.event(Event::Close);
    phone.event(Event::Open(chat("ses_1")));
    assert_eq!(phone.page().end, None);
}

#[test]
fn the_end_of_a_run_that_nobody_was_there_to_see_is_kept_for_ten_minutes() {
    let mut phone = ready();
    phone.presses(5);
    phone.event(Event::Front(false));
    phone.ends(5, outcome("applied"));
    assert_eq!(phone.said, []);
    assert_eq!(phone.wait(10 * MINUTE - 1), []);
    assert_eq!(phone.wait(1), [Order::Unkeep(PressId(5))]);
    phone.event(Event::Front(true));
    assert_eq!(phone.page().end, None);
    assert_eq!(phone.commands.wake_at(), None);
}

/// Its end came while the app wasn't in front. A new start mustn't look for it for ever.
#[test]
fn each_run_is_forgotten_once_its_end_was_seen() {
    let mut phone = ready();
    phone.presses(5);
    phone.event(Event::Front(false));
    phone.ends(5, RunEnd::NotSent);
    assert_eq!(phone.said, [], "nobody has seen it yet");
    phone.presses(6);
    assert_eq!(phone.said[0], Order::Unkeep(PressId(5)));
    assert_eq!(phone.run().press, PressId(6));
}

#[test]
fn a_new_command_takes_the_end_of_the_last_one_away() {
    let mut phone = ready();
    phone.presses(5);
    phone.ends(5, outcome("applied"));
    phone.types("/");
    assert!(phone.page().end.is_some());
    phone.picks(&water());
    assert_eq!(phone.page().end, None);
}

/// The run was made where the Fonso lived, and goes on there. The person hears of it in the chat that they're looking at.
#[test]
fn a_fonso_that_moves_while_a_run_is_out() {
    let there = Chat {
        computer: "attic".into(),
        harness: "pi".into(),
        session: "ses_9".into(),
    };
    let after = |end: RunEnd| {
        let mut phone = ready();
        phone.presses(5);
        phone.event(Event::Moved(there.clone()));
        let Order::Keep(kept) = &phone.said[0] else {
            panic!("a new start would look in the old chat: {:?}", phone.said);
        };
        assert_eq!((kept.press, &kept.chat), (PressId(5), &there));
        assert_eq!(phone.card().doing, Some(Doing::Runs));
        phone.ends(5, end);
        assert!(
            asks(&phone.said).is_empty(),
            "nobody asks the new place about the old preview"
        );
        let page = phone.page();
        assert_eq!(page.card, None);
        page.end.expect("an end").how
    };
    assert_eq!(after(outcome("applied")), How::Applied);
    assert_eq!(
        after(outcome("preview_stale")),
        How::NothingRan(WhyNothing::Stale)
    );
    assert_eq!(
        after(RunEnd::NotSent),
        How::NothingRan(WhyNothing::NotReached)
    );
}

#[test]
fn a_card_without_a_run_goes_when_its_fonso_moves() {
    let mut phone = ready();
    phone.event(Event::Moved(chat("ses_2")));
    assert_eq!(phone.page().card, None);
}

#[test]
fn a_computer_that_is_not_paired_any_more_takes_everything_along() {
    let mut phone = ready();
    phone.presses(5);
    assert_eq!(phone.event(Event::Unpaired("attic".into())), []);
    phone.event(Event::Unpaired(STUDIO.into()));
    assert_eq!(phone.said, [Order::Unkeep(PressId(5))]);
    phone.ends(5, outcome("applied"));
    assert_eq!(phone.said, []);
    assert_eq!(phone.page(), phone_commands::Page::default());
    assert_eq!(phone.commands.wake_at(), None);
}
