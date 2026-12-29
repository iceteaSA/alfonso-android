//! Running a command: when the same one goes again, for how long, and that nothing says more than the service has.

use phone_changes::{Answer, Done, End, Event, LastRun, Outcome, Refused, RunCommand, Tap, Whom};
use serde_json::json;

use crate::samples::raw;
use crate::support::{
    DID_NOT_RUN, LOST, MAC, MAYBE, MINUTE, Phone, SECOND, ran, refused, refused_for, sends,
};

/// The time in which it's found out what became of a command, from its first send.
const RUNNING: i64 = 330 * SECOND;

fn command() -> Tap {
    Tap::RunCommand(RunCommand {
        module: "magic-context".into(),
        command: "flush".into(),
        subject: raw(&json!({"kind": "session", "session": {"session": "ses_1"}})),
        args: raw(&json!({})),
        preview: "v1".into(),
    })
}

fn pressed() -> Phone {
    let mut phone = Phone::connected();
    phone.tap(command());
    phone
}

#[track_caller]
fn has_run(phone: &Phone) {
    let end = phone.replied();
    assert!(matches!(end, End::Done(Done::Ran { .. })), "{end:?}");
}

#[test]
fn it_may_take_the_five_minutes_of_an_approval() {
    let mut phone = pressed();
    let (change, _, time) = phone.sent();
    assert_eq!(time, RUNNING);
    assert_eq!(phone.wait(5 * MINUTE), []);
    assert!(!phone.progress.is_in_doubt, "it's only out");
    phone.ends(change, ran(r#"{"outcome":"applied"}"#));
    has_run(&phone);
    assert_eq!(phone.changes.wake_at(), None);
}

#[test]
fn what_surely_did_nothing_goes_three_times_more() {
    let codes = ["unavailable", "command_unavailable", "provider_unavailable"];
    let did_nothing = codes.map(refused).into_iter().chain([DID_NOT_RUN]);
    for outcome in did_nothing {
        let mut phone = pressed();
        let (mut change, first, _) = phone.sent();
        for pause in [1, 2, 4] {
            phone.ends(change, outcome.clone());
            assert_eq!(phone.wait(pause * SECOND - 1), []);
            phone.wait(1);
            let (next, call, _) = phone.sent();
            assert_eq!(call, first, "the very same request, with its id");
            change = next;
        }
        phone.ends(change, outcome);
        assert_eq!(phone.replied(), End::NotSent);
    }
}

#[test]
fn nothing_leaves_later_than_half_a_minute_after_the_press_as_long_as_nothing_has_arrived() {
    let mut phone = pressed();
    let (change, ..) = phone.sent();
    phone.ends(change, DID_NOT_RUN);
    phone.event(Event::SessionDown(MAC));
    assert_eq!(phone.wait(30 * SECOND - 1), []);
    phone.wait(1);
    assert_eq!(phone.replied(), End::NotSent);
    phone.event(Event::SessionUp(MAC));
    assert_eq!(phone.said, []);
}

#[test]
fn after_a_lost_answer_the_same_one_brings_the_answer_that_was_kept() {
    for lost in [LOST, refused("command_outcome_unknown")] {
        let mut phone = pressed();
        let (change, first, _) = phone.sent();
        phone.wait(MINUTE);
        phone.ends(change, lost);
        assert_eq!(phone.reply(), None);
        assert!(phone.progress.is_in_doubt);
        phone.wait(SECOND);
        let (change, call, time) = phone.sent();
        assert_eq!(call, first);
        assert_eq!(time, RUNNING - MINUTE - SECOND, "the time goes on");
        phone.ends(change, ran(r#"{"outcome":"scheduled"}"#));
        has_run(&phone);
    }
}

/// While the first one waits for its approval, the service says "unavailable" to every repeat.
#[test]
fn unavailable_after_a_lost_answer_is_no_end_before_five_and_a_half_minutes() {
    let mut phone = pressed();
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    let mut pauses = Vec::new();
    let end = loop {
        let before = phone.now;
        let at = phone.changes.wake_at().expect("it goes on");
        phone.wait(at - before);
        if let Some(end) = phone.reply() {
            break end;
        }
        let (change, ..) = phone.sent();
        pauses.push(phone.now - before);
        phone.ends(change, refused("unavailable"));
        if let Some(end) = phone.reply() {
            break end;
        }
    };
    assert_eq!(end, MAYBE, "one of them may have run");
    assert_eq!(pauses[..5], [1, 2, 4, 8, 15].map(|pause| pause * SECOND));
    assert!(pauses[5..].iter().all(|pause| *pause == 15 * SECOND));
    assert!(phone.now <= RUNNING && phone.now > RUNNING - 20 * SECOND);
}

#[test]
fn a_doubt_waits_for_its_computer_and_ends_with_the_time() {
    let mut phone = pressed();
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    phone.event(Event::SessionDown(MAC));
    assert_eq!(phone.wait(RUNNING - 1), []);
    phone.wait(1);
    assert_eq!(phone.replied(), MAYBE);

    // The library has asked until its time was over. There's none left for another one.
    let mut phone = pressed();
    let (change, ..) = phone.sent();
    phone.wait(RUNNING);
    phone.ends(change, LOST);
    assert_eq!(phone.replied(), MAYBE);
}

#[test]
fn what_a_repeat_hears_about_the_run_itself_settles_it() {
    let after_a_doubt = |outcome: Outcome| {
        let mut phone = pressed();
        let (change, ..) = phone.sent();
        phone.ends(change, LOST);
        phone.wait(SECOND);
        let (change, ..) = phone.sent();
        phone.ends(change, outcome);
        phone.replied()
    };
    for outcome in ["approval_declined", "preview_stale", "not_ready"] {
        let end = after_a_doubt(ran(&json!({ "outcome": outcome }).to_string()));
        assert_eq!(end, End::Refused(Refused::with_code(outcome)));
    }
    // This one says that the id is known, so the first has arrived.
    let maybe = |word: &str| End::MaybeArrived {
        looked: false,
        word: Some(word.into()),
    };
    let end = after_a_doubt(ran(r#"{"outcome":"request_conflict"}"#));
    assert_eq!(end, maybe("request_conflict"));
    // And this one only says that the repeat wasn't taken.
    assert_eq!(
        after_a_doubt(refused("name_unknown")),
        maybe("name_unknown")
    );
    assert_eq!(after_a_doubt(refused_for("busy", 5)), maybe("busy"));
}

const NOT_ENDED: &str = r#"{"outcome":"stop_all_turn_not_ended"}"#;
const NOT_KNOWN: &str = r#"{"outcome":"outcome_unknown"}"#;

/// Lets the phone ask once more, after exactly this pause and with the very same request, and says that nothing was heard of it before.
#[track_caller]
fn asks_again(
    phone: &mut Phone,
    pause: i64,
    first: &phone_changes::Call,
) -> phone_changes::ChangeId {
    assert_eq!(phone.reply(), None);
    assert_eq!(phone.wait(pause - 1), []);
    assert!(!phone.progress.is_in_doubt, "the page says nothing yet");
    phone.wait(1);
    let (change, call, _) = phone.sent();
    assert_eq!(&call, first, "with the same id, so that nothing runs twice");
    change
}

#[test]
fn a_service_that_can_know_more_in_a_moment_is_asked_three_times_in_seven_seconds() {
    let not_ended = End::Refused(Refused::with_code("stop_all_turn_not_ended"));
    let not_known = End::MaybeArrived {
        looked: false,
        word: Some("outcome_unknown".into()),
    };
    // The last answer counts, whatever the ones before have said.
    for (before, last, end) in [
        (NOT_ENDED, NOT_ENDED, not_ended.clone()),
        (NOT_KNOWN, NOT_KNOWN, not_known.clone()),
        (NOT_KNOWN, NOT_ENDED, not_ended.clone()),
        (NOT_ENDED, NOT_KNOWN, not_known),
    ] {
        let mut phone = pressed();
        let (mut change, first, _) = phone.sent();
        // The time counts from the first of these answers, however long that has taken.
        phone.wait(MINUTE);
        for pause in [1, 2, 4] {
            phone.ends(change, ran(before));
            change = asks_again(&mut phone, pause * SECOND, &first);
        }
        phone.ends(change, ran(last));
        assert_eq!(phone.replied(), end);
        assert_eq!(phone.wait(10 * MINUTE), []);
    }

    // With slow answers there are fewer, and none begins after the seven seconds.
    let mut phone = pressed();
    let (change, first, _) = phone.sent();
    phone.ends(change, ran(NOT_ENDED));
    let change = asks_again(&mut phone, SECOND, &first);
    phone.wait(3 * SECOND);
    phone.ends(change, ran(NOT_ENDED));
    let change = asks_again(&mut phone, 2 * SECOND, &first);
    phone.wait(SECOND / 2);
    phone.ends(change, ran(NOT_ENDED));
    let change = asks_again(&mut phone, SECOND / 2, &first);
    phone.ends(change, ran(NOT_ENDED));
    assert_eq!(phone.replied(), not_ended);
    let mut phone = pressed();
    let (change, first, _) = phone.sent();
    phone.ends(change, ran(NOT_ENDED));
    let change = asks_again(&mut phone, SECOND, &first);
    phone.wait(6 * SECOND);
    phone.ends(change, ran(NOT_ENDED));
    assert_eq!(phone.replied(), not_ended);
}

#[test]
fn what_is_asked_again_can_still_end_well() {
    for (before, after) in [(NOT_ENDED, "applied"), (NOT_KNOWN, "stop_incomplete")] {
        let mut phone = pressed();
        let (change, first, _) = phone.sent();
        phone.ends(change, ran(before));
        let change = asks_again(&mut phone, SECOND, &first);
        phone.ends(change, ran(&json!({ "outcome": after }).to_string()));
        has_run(&phone);
        assert_eq!(phone.changes.wake_at(), None);
    }
}

/// From then on it's a doubt like any other: it waits for the connection, and nobody says that it was never sent.
#[test]
fn a_connection_that_is_lost_while_it_is_asked_again_makes_a_doubt() {
    let mut phone = pressed();
    let (change, first, _) = phone.sent();
    phone.ends(change, ran(NOT_ENDED));
    phone.event(Event::SessionDown(MAC));
    assert!(phone.progress.is_in_doubt);
    assert_eq!(phone.wait(MINUTE), []);
    phone.event(Event::SessionUp(MAC));
    let (change, call, _) = phone.sent();
    assert_eq!(call, first);
    // The seven seconds are over, so this answer is the last one.
    phone.ends(change, ran(NOT_ENDED));
    assert_eq!(
        phone.replied(),
        End::Refused(Refused::with_code("stop_all_turn_not_ended"))
    );

    for lost in [LOST, DID_NOT_RUN] {
        let mut phone = pressed();
        let (change, first, _) = phone.sent();
        phone.ends(change, ran(NOT_ENDED));
        let change = asks_again(&mut phone, SECOND, &first);
        phone.ends(change, lost);
        assert_eq!(phone.reply(), None);
        assert!(phone.progress.is_in_doubt);
        phone.event(Event::SessionDown(MAC));
        phone.wait(RUNNING);
        assert_eq!(phone.replied(), MAYBE);
    }
}

#[test]
fn one_that_has_run_and_whose_answer_is_too_long_is_not_asked_for_again() {
    let mut phone = pressed();
    let (change, ..) = phone.sent();
    phone.ends(change, Outcome::LeftOut);
    assert_eq!(phone.replied(), MAYBE);
    assert_eq!(phone.wait(MINUTE), []);
}

#[test]
fn two_of_one_chat_go_one_after_the_other() {
    let mut phone = pressed();
    let (change, ..) = phone.sent();
    phone.tap(command());
    assert!(sends(&phone.said).is_empty());
    phone.ends(change, ran(r#"{"outcome":"applied"}"#));
    has_run(&phone);
    phone.sent();
}

#[test]
fn the_other_kinds_say_nothing_of_a_doubt() {
    let mut phone = Phone::connected();
    let clear = phone_changes::ClearDnd { whom: Whom::All };
    phone.tap(Tap::ClearDnd(clear));
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    assert!(!phone.progress.is_in_doubt);
}

/// The person closes the app right after the press, and reads on the next day what became of the run.
#[test]
fn after_a_start_the_sends_say_what_became_of_a_run() {
    let said = |word: &str| ran(&json!({ "outcome": word }).to_string());
    let last = |sends: &[&Outcome]| {
        let sends: Vec<_> = sends.iter().map(|send| Some((*send).clone())).collect();
        LastRun::of(&sends).expect("nothing is still to come")
    };
    let is = |outcome: &Outcome| match outcome {
        Outcome::Ran(answer) => LastRun::Answered(answer.clone()),
        other => panic!("{other:?} is no answer"),
    };
    let (none, lost, left_out) = (&DID_NOT_RUN, &LOST, &Outcome::LeftOut);
    let (applied, stale, conflict) = (
        &said("applied"),
        &said("preview_stale"),
        &said("request_conflict"),
    );
    let (unavailable, not_allowed) = (&refused("unavailable"), &refused("not_permitted"));

    assert_eq!(last(&[]), LastRun::NotSent);
    assert_eq!(last(&[none, none]), LastRun::NotSent);
    for answer in [applied, stale, conflict, unavailable, not_allowed] {
        assert_eq!(last(&[answer]), is(answer));
        assert_eq!(last(&[none, answer, none]), is(answer));
    }
    // The answer that the service has kept.
    assert_eq!(last(&[lost, applied]), is(applied));
    assert_eq!(last(&[lost, unavailable, stale]), is(stale));

    let open = LastRun::Open(None);
    for sends in [
        &[lost][..],
        &[left_out],
        &[&refused("command_outcome_unknown")],
        // The first one may still wait for its approval.
        &[lost, unavailable],
        &[lost, none],
        // The service knows the id, so the first has arrived.
        &[lost, conflict],
        &[lost, not_allowed],
        // Nobody knows about the last one.
        &[stale, lost],
        &[unavailable, lost],
    ] {
        assert_eq!(last(sends), open, "{sends:?}");
    }
    // It has run, whatever another send has heard, and whenever the library has found it out.
    for sends in [
        &[applied, unavailable][..],
        &[applied, lost],
        &[applied, stale],
        &[left_out, applied, conflict],
    ] {
        assert_eq!(last(sends), is(applied), "{sends:?}");
    }
    let odd = Answer::Body(br#"{"outcome":"of the future"}"#.to_vec());
    let sends = [Some(LOST), Some(Outcome::Ran(odd.clone()))];
    assert_eq!(LastRun::of(&sends), Some(LastRun::Open(Some(odd))));

    // The app has ended while the service was asked again, and nobody asks any more.
    let (not_ended, not_known) = (&ran(NOT_ENDED), &ran(NOT_KNOWN));
    for sends in [&[not_ended][..], &[not_known], &[not_ended, none]] {
        assert_eq!(last(sends), open, "{sends:?}");
    }
    assert_eq!(last(&[not_ended, applied]), is(applied));

    // As long as nobody knows one of them, only a run is certain.
    for send in [DID_NOT_RUN, LOST, stale.clone(), unavailable.clone()] {
        assert_eq!(LastRun::of(&[None, Some(send)]), None);
    }
    let sends = [None, Some(applied.clone())];
    assert_eq!(LastRun::of(&sends), Some(is(applied)));
}
