//! The one end of each call, and what is left of it.

use phone_call::{Action, CallNumber, ComputerId, EndLine, Event, Outcome, Request, State, Why};
use serde_json::json;

use crate::support::{
    CALL, FONSO, MAC, MINUTE, Phone, SECOND, START, body, ended, params, refused,
};

const DAY: i64 = 24 * 60 * MINUTE;
const END: &str = "realtime.call_ended";

/// A phone whose call has just ended.
fn over() -> Phone {
    let mut phone = Phone::runs();
    phone.does(Event::HangUp(CALL));
    phone
}

fn line(content: &str) -> EndLine {
    EndLine {
        call: CALL,
        computer: MAC,
        content: content.to_owned(),
        since: START - MINUTE,
    }
}

#[test]
fn the_end_is_repeated_until_it_is_taken() {
    let mut phone = over();
    let first = phone.request(END);
    // The time is written down first, so a start repeats the same end.
    assert_eq!(phone.lines[&CALL].content, r#"{"video_ms":0}"#);
    for (outcome, pause) in [
        (Outcome::Unknown, 2),
        (Outcome::DidNotRun, 4),
        (refused("busy", &json!({ "class": "transient" })), 8),
        (refused("fed_target_unavailable", &json!(null)), 16),
        (
            body(&json!({ "call_id": "another", "status": "ended" })),
            32,
        ),
        (body(&json!({ "call_id": CALL.id(), "status": "open" })), 64),
        (
            refused(
                "busy",
                &json!({ "class": "transient", "retry_after_ms": 200_000 }),
            ),
            200,
        ),
    ] {
        phone.answers(END, outcome);
        phone.after(pause * SECOND - 1);
        assert_eq!(phone.asked(END), None, "{pause}");
        phone.after(1);
        assert_eq!(phone.request(END), first, "always the same");
    }
    phone.answers(END, ended(CALL));
    assert!(phone.lines.is_empty() && phone.calls.owes().is_empty());
    assert_eq!(phone.after(DAY), []);
}

/// Nothing else happens any more, so nobody else would ever look at it again.
#[test]
fn an_end_whose_answer_nobody_reports_goes_again_by_itself() {
    let mut phone = over();
    phone.after(2 * SECOND);
    assert_eq!(phone.calls.page(), None);
    phone.answers(END, Outcome::Unknown);
    phone.after(2 * SECOND);
    assert!(phone.asked(END).is_some(), "the second try");
    phone.out.clear();
    phone.after(MINUTE);
    assert!(phone.asked(END).is_some(), "the third one");
}

#[test]
fn a_new_session_is_a_reason_to_try_at_once() {
    let mut phone = Phone::runs();
    phone.does(Event::SessionDown(MAC));
    phone.does(Event::HangUp(CALL));
    assert_eq!(phone.asked(END), None);
    assert_eq!(phone.calls.owes().into_iter().collect::<Vec<_>>(), [MAC]);
    phone.after(60 * MINUTE);
    phone.does(Event::SessionUp(MAC));
    assert!(phone.asked(END).is_some());
    phone.answers(END, Outcome::Unknown);
    phone.does(Event::SessionUp(MAC));
    assert!(phone.asked(END).is_some());
    // One that is out isn't sent a second time beside itself.
    assert_eq!(phone.does(Event::SessionUp(MAC)), []);
}

#[test]
fn some_ends_are_never_taken() {
    let mut phone = over();
    phone.answers(END, refused("a_new_one", &json!({ "class": "permanent" })));
    assert!(phone.lines.is_empty());

    // It has run, and its answer was too long. That's an end, too.
    let mut phone = over();
    phone.answers(END, Outcome::LeftOut);
    assert!(phone.lines.is_empty());

    let mut phone = over();
    let actions = phone.does(Event::Unpaired(MAC));
    assert_eq!(actions, [Action::DeleteLine(CALL)]);
    assert!(phone.calls.owes().is_empty());

    // For seven days, also when they pass in several lives of the app.
    let old = EndLine {
        since: START - 6 * DAY,
        ..line("{}")
    };
    let mut phone = Phone::with(&[old]);
    phone.after(DAY - 1);
    assert_eq!(phone.lines.len(), 1);
    assert_eq!(phone.after(1), [Action::DeleteLine(CALL)]);
}

#[test]
fn a_call_with_an_unpaired_computer_ends() {
    let mut phone = Phone::runs();
    let actions = phone.does(Event::Unpaired(MAC));
    assert_eq!(phone.over(), (Why::Unpaired, true));
    assert_eq!(actions.last(), Some(&Action::DeleteLine(CALL)));
    assert_eq!(phone.asked(END), None);
}

/// Android has ended the app at any moment after the line was written.
#[test]
fn the_next_start_reports_what_the_last_one_could_not() {
    let known = |request: &Request| params(request).get("video_ms").cloned();
    for (content, video) in [
        ("{}", None),
        (r#"{"video_ms":1500}"#, Some(json!(1500))),
        (r#"{"video_ms":-1}"#, None),
        (r#"{"video_ms":99999999999}"#, None),
        // Nobody can read it, and the call is open all the same.
        ("not JSON", None),
        ("", None),
    ] {
        let mut phone = Phone::with(&[line(content)]);
        assert_eq!(phone.calls.page(), None);
        assert_eq!(phone.calls.owes().into_iter().collect::<Vec<_>>(), [MAC]);
        phone.does(Event::SessionUp(ComputerId(2)));
        assert_eq!(phone.asked(END), None);
        phone.does(Event::SessionUp(MAC));
        assert_eq!(known(&phone.request(END)), video, "{content}");
        phone.answers(END, ended(CALL));
        assert!(phone.lines.is_empty());
    }
}

/// The machine can end and begin anew while the rest of the app stays, and with it an open connection to a provider.
#[test]
fn a_start_closes_the_connection_of_an_old_call() {
    let now = phone_call::Now {
        steady: 0,
        real: START,
    };
    let (mut calls, actions) = phone_call::Calls::start(&[line("{}")], now);
    assert_eq!(actions, [Action::HangUp(CALL)]);
    // A screen that gives its last command again doesn't begin the same call a second time.
    let again = Event::Call {
        call: CALL,
        computer: MAC,
        fonso: FONSO.to_owned(),
    };
    assert_eq!(calls.handle(again, now), []);
}

#[test]
fn a_clock_set_ahead_does_not_forget_a_fresh_call_end() {
    let now = phone_call::Now {
        steady: SECOND,
        real: START + 8 * DAY,
    };
    let (mut calls, _) = phone_call::Calls::start(&[line("{}")], now);
    let actions = calls.handle(Event::SessionUp(MAC), now);
    assert!(
        actions.iter().any(
            |action| matches!(action, Action::Ask { request, .. } if request.operation == END)
        ),
        "the computer no longer receives the end of the call: {actions:?}"
    );
}

#[test]
fn the_answer_to_the_end_can_say_why() {
    let with_failure = body(&json!({
        "call_id": CALL.id(), "status": "ended",
        "failure": { "code": "spend_limit_reached", "class": "transient", "message": "m", "detail": { "scope": "overall" } },
    }));
    let mut phone = Phone::runs();
    phone.does(Event::Lost(CALL));
    assert_eq!(phone.over(), (Why::ProviderLost, true));
    phone.answers(END, with_failure.clone());
    assert_eq!(phone.over(), (Why::SpendLimit { card: None }, true));

    // What is about the last call doesn't get onto the page of the next one.
    let mut phone = Phone::runs();
    phone.does(Event::Lost(CALL));
    phone.does(Event::Call {
        call: CallNumber(2),
        computer: MAC,
        fonso: FONSO.to_owned(),
    });
    phone.answers(END, with_failure);
    assert_eq!(phone.page().state, State::Connecting);
}

#[test]
fn a_farewell_takes_two_seconds() {
    let mut phone = over();
    assert_eq!(phone.over(), (Why::HungUp, true));
    phone.after(2 * SECOND - 1);
    assert!(phone.calls.page().is_some());
    phone.after(1);
    assert_eq!(phone.calls.page(), None);

    // Who hangs up before it has begun doesn't read either that it couldn't start.
    let mut phone = Phone::prepares();
    phone.does(Event::HangUp(CALL));
    assert_eq!(phone.over(), (Why::HungUp, false));
    phone.after(2 * SECOND);
    assert_eq!(phone.calls.page(), None);

    // Nobody taps the wrong page away.
    let mut phone = Phone::joins();
    phone.does(Event::Lost(CALL));
    phone.does(Event::Close(CallNumber(2)));
    assert_eq!(phone.over(), (Why::CouldNotStart, false));
}

#[test]
fn a_permission_is_given_back_only_as_long_as_it_can_be_there() {
    let mut phone = Phone::prepares();
    phone.does(Event::HangUp(CALL));
    for _ in 0..200 {
        if phone.asked("head_reader.end").is_some() {
            phone.answers("head_reader.end", Outcome::DidNotRun);
        }
        phone.after(SECOND);
    }
    assert_eq!(phone.asked("head_reader.end"), None);
    assert!(phone.calls.owes().is_empty());
    assert_eq!(phone.calls.wake_at(), None);
}

/// The connection is there, and still nobody would be heard.
#[test]
fn a_microphone_that_cannot_be_used_ends_it() {
    let mut phone = Phone::runs();
    let actions = phone.does(Event::SoundFailed(CALL));
    assert_eq!(actions[0], Action::Gate(phone_call::Gate::SHUT));
    assert!(actions.contains(&Action::HangUp(CALL)));
    assert_eq!(phone.over(), (Why::SoundFailed, true));
    assert_eq!(params(&phone.request(END))["call_id"], json!(CALL.id()));
    phone.answers(END, ended(CALL));
    assert!(phone.lines.is_empty());

    // The page asks the person to look for the other app and to try again, so nobody takes it away.
    phone.after(DAY);
    assert_eq!(phone.over(), (Why::SoundFailed, true));
    assert!(Why::SoundFailed.can_try_again());
    phone.does(Event::Call {
        call: CallNumber(2),
        computer: MAC,
        fonso: FONSO.to_owned(),
    });
    assert_eq!(phone.page().state, State::Connecting);
    // A late word about the first call.
    phone.does(Event::SoundFailed(CALL));
    assert!(phone.goes_on());

    // A car can give the sound to a call that is still connecting.
    let mut phone = Phone::joins();
    phone.does(Event::SoundFailed(CALL));
    assert_eq!(phone.over(), (Why::SoundFailed, false));
    assert!(phone.asked(END).is_some());

    // The computer may have ended it at the same moment, for a reason that also stands in the way of the next call.
    let mut phone = Phone::runs();
    phone.does(Event::SoundFailed(CALL));
    let failure = json!({ "code": "spend_limit_reached", "class": "transient", "message": "m", "detail": { "scope": "overall" } });
    let answer = json!({ "call_id": CALL.id(), "status": "ended", "failure": failure });
    phone.answers(END, body(&answer));
    assert_eq!(phone.over(), (Why::SpendLimit { card: None }, true));
}

/// The old call's end and the new call's beginning don't get in each other's way.
#[test]
fn two_calls_right_after_each_other() {
    let mut phone = Phone::joins();
    phone.does(Event::HangUp(CALL));
    let next = CallNumber(2);
    phone.does(Event::Call {
        call: next,
        computer: MAC,
        fonso: FONSO.to_owned(),
    });
    let actions = phone.does(Event::Ready(next));
    let lanes: Vec<_> = (actions.iter())
        .filter_map(|action| match action {
            Action::Ask { request, how, .. } if request.operation == "head_reader.grant" => {
                Some((params(request)["call_id"].clone(), how.clone()))
            }
            _ => None,
        })
        .collect();
    let old = phone.request("head_reader.end");
    assert_eq!(params(&old)["call_id"], json!(CALL.id()));
    assert_eq!(lanes.len(), 1);
    assert_eq!(lanes[0].0, json!(next.id()));
    assert_eq!(params(&phone.request(END))["call_id"], json!(CALL.id()));
    phone.answers(END, ended(CALL));
    assert!(phone.goes_on());
    assert_eq!(phone.calls.talks_over(), Some(MAC));
}
