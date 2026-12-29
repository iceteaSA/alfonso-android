//! How far a summary is: on the card, in the line at the end of the chat, and for the page behind it.

use phone_commands::{Doing, Event, How, Millis, Notice, Order, PressId, Summary, SummaryStep};
use serde_json::{Value, json};

use crate::support::{MINUTE, Phone, SECOND, beds, chat, entry, params, said, subject};

fn wrapup() -> Value {
    let keep =
        json!([{"key": "messages_to_keep", "kind": "number", "label": "Keep", "default": 20}]);
    let mut wrapup = entry(
        "wrapup",
        "Summarize history",
        &["reversible", "context_change"],
        keep,
    );
    wrapup["module"] = "magic-context".into();
    wrapup
}

fn hears(phone: &mut Phone, asked: Millis, section: &Value) {
    let body = json!({"section": "summarizer", "row": {"summarizer": section}});
    phone.event(Event::Summary {
        chat: chat("ses_1"),
        asked,
        body: body.to_string().into_bytes(),
    });
}

fn done(started: Millis) -> Value {
    json!({"state": "idle", "wrapup": {"started_ms": started, "total_messages": 70, "done_messages": 70, "runs_done": 2,
        "ended": "finished", "ended_ms": started + 90}})
}

fn going(started: Millis, done: u64) -> Value {
    json!({"state": "running", "wrapup": {"started_ms": started, "total_messages": 70, "done_messages": done, "runs_done": 1}})
}

/// The card says that the wish was taken.
fn taken(before: Option<&Value>) -> Phone {
    let mut phone = Phone::with(&[wrapup()]);
    if let Some(before) = before {
        hears(&mut phone, 0, before);
    }
    phone.picks(&wrapup());
    phone.answers(&beds("v1", 1));
    phone.now += SECOND;
    phone.presses(5);
    phone.now += SECOND;
    phone.ends(5, said(&json!({"outcome": "scheduled"})));
    assert_eq!(phone.said, [Order::Unkeep(PressId(5))]);
    phone
}

fn progress(phone: &Phone) -> Option<Summary> {
    match phone.card().doing {
        Some(Doing::Summarizes(summary)) => summary,
        doing => panic!("{doing:?}"),
    }
}

#[test]
fn the_card_stays_and_counts() {
    let mut phone = taken(Some(&json!({"state": "idle"})));
    let card = phone.card();
    assert!(card.run.is_none() && card.can_be_dropped && !card.can_be_changed);
    assert_eq!(phone.page().end, None, "taken isn't done");
    assert_eq!(progress(&phone), None);
    let now = phone.now;
    hears(&mut phone, now, &going(9, 40));
    let its = progress(&phone).expect("it goes on");
    assert_eq!(
        (its.step, its.done, its.total),
        (SummaryStep::Runs, Some(40), Some(70))
    );
    assert_eq!(phone.page().summary, None, "the card says it already");
    hears(&mut phone, now, &done(9));
    let ended = SummaryStep::Finished { ended: Some(99) };
    assert_eq!(progress(&phone).expect("its end").step, ended);
    // Closing it doesn't stop anything, and with the end there's nothing for the line.
    phone.event(Event::Drop);
    assert_eq!((phone.page().card, phone.page().summary), (None, None));
    assert_eq!(
        phone
            .commands
            .summary()
            .expect("the page behind still shows it")
            .step,
        ended
    );
}

/// The end of a summary stays readable for a while. That of an earlier one isn't the end of this one.
#[test]
fn an_earlier_end_is_never_shown_as_this_one() {
    let mut phone = taken(Some(&done(9)));
    let now = phone.now;
    hears(&mut phone, now, &done(9));
    assert_eq!(progress(&phone), None);
    hears(&mut phone, now, &done(500));
    assert!(progress(&phone).is_some());

    // Nobody knew how it stood at the press. An end that is there then can't be told from an earlier one.
    let mut phone = taken(None);
    let now = phone.now;
    hears(&mut phone, now, &done(9));
    assert_eq!(progress(&phone), None);
    hears(&mut phone, now, &going(500, 1));
    assert!(progress(&phone).is_some());
    hears(&mut phone, now, &done(500));
    assert!(progress(&phone).is_some());

    // It runs by itself, with the old end still beside it, and then it's quiet again.
    let mut phone = taken(None);
    let now = phone.now;
    let mut by_itself = done(9);
    by_itself["state"] = "running".into();
    hears(&mut phone, now, &by_itself);
    assert!(progress(&phone).is_some_and(|its| its.total.is_none()));
    hears(&mut phone, now, &done(9));
    assert_eq!(progress(&phone), None);
}

#[test]
fn a_reading_from_before_does_not_count() {
    let mut phone = taken(Some(&json!({"state": "idle"})));
    let now = phone.now;
    let wish = phone.commands.wants_summary().expect("it wants one");
    assert_eq!(wish.since, Some(now), "so the caller reads it once more");
    hears(&mut phone, now - 1, &going(9, 40));
    assert_eq!(progress(&phone), None, "it was asked for before the wish");
    hears(&mut phone, now + 5, &going(9, 50));
    hears(&mut phone, now + 2, &going(9, 45));
    assert_eq!(progress(&phone).expect("the newest").done, Some(50));
}

#[test]
fn the_line_is_there_while_it_goes_on() {
    let mut phone = Phone::with(&[wrapup()]);
    let wish = phone.commands.wants_summary().expect("it wants one");
    assert_eq!((wish.chat, wish.since), (&chat("ses_1"), None));
    assert_eq!(params(wish.names.get()), subject("ses_1"));
    let step = |phone: &Phone| phone.page().summary.map(|summary| summary.step);
    for (section, wanted) in [
        (json!({"state": "running"}), Some(SummaryStep::Runs)),
        (
            json!({"state": "waiting", "on": "account", "until_ms": 7}),
            Some(SummaryStep::WaitsForAccount { until: Some(7) }),
        ),
        (
            json!({"state": "waiting", "on": "account"}),
            Some(SummaryStep::WaitsForAccount { until: None }),
        ),
        (
            json!({"state": "waiting", "on": "person"}),
            Some(SummaryStep::WaitsForPerson),
        ),
        (
            json!({"state": "waiting", "on": "capacity", "until_ms": 7}),
            Some(SummaryStep::WaitsForCapacity),
        ),
        (
            json!({"state": "waiting", "on": "the_moon"}),
            Some(SummaryStep::Waits),
        ),
        (
            json!({"state": "paused", "until_ms": 7}),
            Some(SummaryStep::FailedRun { again: 7 }),
        ),
        (json!({"state": "paused"}), Some(SummaryStep::Paused)),
        (json!({"state": "of_the_future"}), None),
        (json!({"state": "idle"}), None),
        (done(9), None),
        (json!(null), None),
    ] {
        hears(&mut phone, 0, &section);
        assert_eq!(step(&phone), wanted, "{section}");
    }
    hears(&mut phone, 0, &going(9, 1));
    // An answer that is about something else says nothing about it.
    phone.event(Event::Summary {
        chat: chat("ses_1"),
        asked: 1,
        body: b"nonsense".to_vec(),
    });
    assert!(step(&phone).is_some());
    phone.event(Event::Front(false));
    assert_eq!(phone.commands.wants_summary(), None, "nobody looks");
    phone.event(Event::Front(true));
    // Another command's card doesn't show it, so the line stays.
    phone.event(Event::Open(chat("ses_2")));
    assert_eq!(step(&phone), None, "of another chat");
}

#[test]
fn an_end_that_is_not_known_is_no_success() {
    let mut phone = Phone::with(&[wrapup()]);
    for (end, reason, changed) in [
        ("stopped", "history_changed", true),
        ("stopped", "summarizer_off", false),
        ("of_the_future", "history_changed", false),
    ] {
        let mut section = done(9);
        section["wrapup"]["ended"] = end.into();
        section["wrapup"]["reason"] = reason.into();
        hears(&mut phone, 0, &section);
        let stopped = SummaryStep::Stopped {
            ended: Some(99),
            history_changed: changed,
        };
        assert_eq!(phone.commands.summary().expect("it says it").step, stopped);
    }
}

#[test]
fn a_run_joins_what_magic_context_does_by_itself() {
    let mut phone = Phone::with(&[wrapup()]);
    phone.picks(&wrapup());
    phone.answers(&beds("v1", 1));
    let mut joins = |section: &Value| {
        hears(&mut phone, 0, section);
        phone.card().joins_summary
    };
    assert!(joins(&json!({"state": "running"})));
    let mut by_itself = done(9);
    by_itself["state"] = "running".into();
    assert!(joins(&by_itself));
    assert!(!joins(&going(9, 1)), "somebody has asked for that one");
    assert!(!joins(&json!({"state": "idle"})));
}

#[test]
fn a_command_that_cannot_run_joins_nothing() {
    let mut phone = Phone::with(&[wrapup()]);
    phone.picks(&wrapup());
    phone.answers(&json!({"version": "v1", "available": false, "reason": "summary_running"}));
    hears(&mut phone, 0, &json!({"state": "running"}));
    let card = phone.card();
    let shown = card.preview.shown.expect("the preview is there");
    assert!(!shown.is_possible);
    assert!(!card.joins_summary);
}

#[test]
fn only_a_wish_that_was_taken_is_followed() {
    for (word, how) in [("applied", Some(How::Applied)), ("not_ready", None)] {
        let mut phone = Phone::with_card(&wrapup(), &beds("v1", 1));
        phone.presses(5);
        phone.ends(5, said(&json!({ "outcome": word })));
        assert_eq!(phone.page().end.map(|end| end.how), how);
        if how.is_none() {
            let notice = phone.card().notice;
            assert!(matches!(notice, Some(Notice::NothingRan(_))));
        }
    }
    // The person has left meanwhile. The line and the page behind the chat go on with it.
    let mut phone = Phone::with_card(&wrapup(), &beds("v1", 1));
    phone.presses(5);
    phone.event(Event::Close);
    phone.ends(5, said(&json!({"outcome": "scheduled"})));
    phone.wait(MINUTE);
    phone.event(Event::Open(chat("ses_1")));
    assert_eq!(phone.page().end.expect("an end").how, How::Scheduled);
}
