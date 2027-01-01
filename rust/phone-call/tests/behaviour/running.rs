//! While it runs: what may leave the phone, the permission, the watch, and when it's over by itself.

use phone_call::{Action, Doing, Event, Gate, Outcome, Side, State, WatchId, Why};
use serde_json::{Value, json};

use crate::support::{
    CALL, FONSO, MAC, MINUTE, Phone, SECOND, SECRET, granted, offer, refused, started, token,
    watch_says, words,
};

#[test]
fn sound_goes_out_only_when_everything_is_right() {
    let mut phone = Phone::joins();
    assert_eq!(phone.is_open(), (false, false));
    let actions = phone.does(Event::Provider(CALL, started()));
    assert_eq!(actions, [Action::Activate(CALL)]);
    assert_eq!(
        phone.is_open(),
        (false, false),
        "Android hasn't given the sound yet"
    );
    phone.does(Event::Active(CALL));
    assert_eq!(phone.is_open(), (true, false));

    let actions = phone.does(Event::Mute(CALL, true));
    assert_eq!(
        (actions, phone.page().is_muted),
        (vec![Action::Gate(Gate::SHUT)], true)
    );
    phone.does(Event::Mute(CALL, false));
    assert_eq!(phone.is_open(), (true, false));

    let actions = phone.does(Event::OnHold(CALL));
    assert_eq!(
        (actions, phone.page().is_on_hold),
        (vec![Action::Gate(Gate::SHUT)], true)
    );
    // Wanting it back isn't having it back.
    assert_eq!(phone.does(Event::Resume(CALL)), [Action::Activate(CALL)]);
    assert_eq!(phone.is_open(), (false, false));
    phone.does(Event::Active(CALL));
    assert_eq!(
        (phone.is_open(), phone.page().is_on_hold),
        ((true, false), false)
    );

    let actions = phone.does(Event::HangUp(CALL));
    assert_eq!(
        actions[..2],
        [Action::Gate(Gate::SHUT), Action::HangUp(CALL)]
    );
}

#[test]
fn mute_counts_from_the_first_sound_on() {
    for mut phone in [Phone::prepares(), Phone::asks(), Phone::joins()] {
        phone.does(Event::Mute(CALL, true));
        assert!(phone.page().is_muted);
        if phone.asked("realtime.token").is_none() && phone.watch.is_none() {
            phone.answers("head_reader.grant", granted(CALL, FONSO));
            phone.does(Event::Offer(CALL, Some(offer())));
            phone.does(Event::LineStored(CALL));
        }
        if phone.watch.is_none() {
            phone.answers("realtime.token", token());
        }
        phone.does(Event::Provider(CALL, started()));
        assert_eq!(
            phone.does(Event::Active(CALL)),
            [],
            "the gate has never opened"
        );
        phone.does(Event::Mute(CALL, false));
        assert_eq!(phone.is_open(), (true, false));
    }
}

/// While somebody is on an ordinary phone call, this one mustn't take the sound away from it.
#[test]
fn a_call_that_begins_on_hold_waits() {
    let mut phone = Phone::joins();
    phone.does(Event::OnHold(CALL));
    phone.after(10 * SECOND);
    assert_eq!(phone.does(Event::Provider(CALL, started())), []);
    assert!(phone.page().is_on_hold);
    phone.after(59 * SECOND);
    assert!(phone.goes_on(), "the minute began with the call");
    phone.does(Event::Active(CALL));
    assert_eq!(phone.is_open(), (true, false));
}

/// Android has stopped the app, and nobody takes back what was allowed.
#[test]
fn the_gate_ends_by_itself_with_the_permission() {
    let mut phone = Phone::runs();
    let began = phone.now.steady;
    phone.sleeps(109 * SECOND);
    assert_eq!(phone.is_open(), (true, false));
    phone.sleeps(SECOND);
    assert_eq!(phone.is_open(), (false, false));
    // Whatever comes first when the app goes on, it's told, too.
    let actions = phone.does(Event::Heard(CALL, Side::Person));
    assert_eq!(actions[0], Action::Gate(Gate::SHUT));
    assert_eq!(
        phone.asked("head_reader.grant"),
        None,
        "that one is over there, too"
    );
    assert_eq!(phone.calls.wake_at(), Some(began + 110 * SECOND));
    phone.does(Event::Tick);
    assert_eq!(phone.over(), (Why::PermissionOver, true));
}

/// The answer was there before the app was stopped, and it's in the queue before the tick.
#[test]
fn what_waits_in_the_queue_counts_before_the_time() {
    let mut phone = Phone::runs();
    phone.after(59 * SECOND);
    phone.does(Event::Heard(CALL, Side::Fonso));
    phone.after(SECOND);
    phone.sleeps(55 * SECOND);
    phone.does(Event::SessionUp(MAC));
    phone.answers("head_reader.grant", granted(CALL, FONSO));
    phone.does(Event::Provider(CALL, words(true, "still here")));
    phone.does(Event::Tick);
    assert!(phone.goes_on());
    assert_eq!(phone.is_open(), (true, false));
}

#[test]
fn the_permission_is_renewed_every_minute() {
    let mut phone = Phone::runs();
    let mut last = phone.calls.gate().until;
    for _ in 0..5 {
        phone.talks(MINUTE);
        let until = phone.calls.gate().until;
        assert_eq!(until - last, MINUTE);
        last = until;
    }
}

#[test]
fn without_a_new_permission_the_call_ends() {
    let mut phone = Phone::runs();
    let mut tries = 0;
    for _ in 0..109 {
        phone.after(SECOND);
        phone.does(Event::Heard(CALL, Side::Person));
        if phone.asked("head_reader.grant").is_some() {
            phone.answers("head_reader.grant", Outcome::Unknown);
            tries += 1;
        }
    }
    assert_eq!(tries, 5, "at 60, 70, 80, 90 and 100 seconds");
    assert!(phone.goes_on() && phone.is_open().0);
    phone.after(SECOND);
    assert_eq!(phone.over(), (Why::PermissionOver, true));
    assert_eq!(phone.is_open(), (false, false));
    assert_eq!(phone.asked("head_reader.end"), None, "the call has used it");
}

#[test]
fn a_refused_renewal_ends_the_call_unless_its_text_says_again() {
    for code in [
        "head_reader_store",
        "head_reader_catalog_unavailable",
        "head_reader_head_moving",
        "head_reader_head_changed",
    ] {
        let mut phone = Phone::runs();
        phone.after(59 * SECOND);
        phone.does(Event::Heard(CALL, Side::Fonso));
        phone.after(SECOND);
        phone.answers("head_reader.grant", refused(code, &json!(null)));
        assert!(phone.goes_on(), "{code}");
        phone.after(10 * SECOND);
        phone.answers("head_reader.grant", granted(CALL, FONSO));
        assert!(phone.is_open().0, "{code}");
    }
    for code in [
        "head_reader_call_ended",
        "head_reader_head_retired",
        "a_new_one",
    ] {
        let mut phone = Phone::runs();
        phone.after(59 * SECOND);
        phone.does(Event::Heard(CALL, Side::Fonso));
        phone.after(SECOND);
        phone.answers("head_reader.grant", refused(code, &json!(null)));
        assert_eq!(phone.over(), (Why::PermissionOver, true), "{code}");
    }
}

#[test]
fn a_minute_without_a_word_ends_it() {
    let words = |side: bool| Event::Provider(CALL, words(side, "well"));
    for (event, counts) in [
        (Event::Heard(CALL, Side::Fonso), true),
        (Event::Heard(CALL, Side::Person), true),
        (words(true), true),
        (words(false), true),
        (Event::Active(CALL), false),
        (Event::Provider(CALL, started()), false),
    ] {
        let mut phone = Phone::runs();
        phone.after(40 * SECOND);
        phone.does(event.clone());
        phone.after(59 * SECOND);
        assert_eq!(phone.goes_on(), counts, "{event:?}");
        if counts {
            phone.after(SECOND);
            assert_eq!(phone.over(), (Why::Silence, true), "{event:?}");
        }
    }
    // Who is muted isn't heard, whatever the microphone says.
    let mut phone = Phone::runs();
    phone.does(Event::Mute(CALL, true));
    phone.after(50 * SECOND);
    phone.does(Event::Heard(CALL, Side::Person));
    phone.after(10 * SECOND);
    assert_eq!(phone.over(), (Why::Silence, true));
}

#[test]
fn a_minute_on_hold_ends_it_whatever_is_said() {
    let mut phone = Phone::runs();
    phone.after(40 * SECOND);
    phone.does(Event::OnHold(CALL));
    for _ in 0..59 {
        phone.after(SECOND);
        phone.does(Event::Provider(CALL, words(false, "hello?")));
        phone.does(Event::Heard(CALL, Side::Fonso));
        phone.does(Event::OnHold(CALL));
    }
    assert!(phone.goes_on(), "the hold began later than the silence");
    phone.after(SECOND);
    assert_eq!(phone.over(), (Why::OnHoldTooLong, true));

    // Whoever comes back gets a whole minute.
    let mut phone = Phone::runs();
    phone.after(30 * SECOND);
    phone.does(Event::OnHold(CALL));
    phone.after(55 * SECOND);
    phone.does(Event::Active(CALL));
    phone.answers("head_reader.grant", granted(CALL, FONSO));
    phone.after(59 * SECOND);
    assert!(phone.goes_on());
    phone.after(SECOND);
    assert_eq!(phone.over(), (Why::Silence, true));
}

#[test]
fn no_call_is_longer_than_an_hour() {
    let mut phone = Phone::runs();
    phone.talks(59 * MINUTE + 50 * SECOND);
    assert!(phone.goes_on());
    phone.after(10 * SECOND);
    assert_eq!(phone.over(), (Why::TooLong, true));
}

/// The watch that is opened by these actions, and nothing else is done.
fn opened(actions: &[Action]) -> Option<WatchId> {
    match actions {
        [] => None,
        [Action::OpenWatch { watch, .. }] => Some(*watch),
        _ => panic!("{actions:?}"),
    }
}

#[test]
fn a_watch_that_ends_is_opened_again_and_the_call_goes_on() {
    let mut phone = Phone::runs();
    let mut watch = phone.watch.expect("it's open");
    for pause in [1, 2, 5, 10, 10] {
        assert_eq!(
            phone.does(Event::WatchEnded(watch, Some("not_ready".to_owned()))),
            []
        );
        assert_eq!(phone.after(pause * SECOND - 1), []);
        watch = opened(&phone.after(1)).expect("another one");
        assert!(phone.is_open().0);
        phone.does(Event::Heard(CALL, Side::Fonso));
    }
    // One that has said something begins with the short pause again, and a new session needs none.
    phone.does(Event::Watched(
        watch,
        watch_says(CALL, &json!({ "type": "started" })),
    ));
    phone.does(Event::WatchEnded(watch, None));
    watch = opened(&phone.after(SECOND)).expect("another one");
    assert_eq!(phone.does(Event::SessionDown(MAC)), []);
    assert_eq!(phone.after(20 * SECOND), []);
    assert!(
        phone.goes_on() && phone.is_open().0,
        "nothing goes through the computer"
    );
    let actions = phone.does(Event::SessionUp(MAC));
    assert!(opened(&actions).is_some_and(|new| new != watch));
    // The old one can say what it wants.
    let end = watch_says(CALL, &json!({ "type": "ended" }));
    phone.does(Event::Watched(watch, end));
    assert!(phone.goes_on());
}

#[test]
fn a_computer_that_does_not_know_the_call_is_asked_twice() {
    let unknown = || Some("unknown_call".to_owned());
    let mut phone = Phone::joins();
    phone.does(Event::WatchEnded(phone.watch.unwrap(), unknown()));
    assert!(
        phone.goes_on(),
        "the watch may have been faster than the token"
    );
    let watch = opened(&phone.after(2 * SECOND)).expect("once more");
    phone.does(Event::Watched(
        watch,
        watch_says(CALL, &json!({ "type": "started" })),
    ));
    phone.does(Event::Provider(CALL, started()));

    phone.does(Event::WatchEnded(watch, unknown()));
    phone.does(Event::SessionDown(MAC));
    // A new session is no reason to ask at once: that would be the same mistake again.
    assert_eq!(phone.does(Event::SessionUp(MAC)), []);
    let watch = opened(&phone.after(2 * SECOND)).expect("once more");
    phone.does(Event::WatchEnded(watch, unknown()));
    assert_eq!(phone.over(), (Why::ComputerForgot, true));
    assert!(phone.asked("realtime.call_ended").is_some());
}

#[test]
fn the_computer_ends_it_with_its_reason() {
    let failure = |code: &str, detail: Value| json!({ "type": "ended", "failure": { "code": code, "class": "x", "message": "m", "detail": detail } });
    for (ended, why) in [
        (json!({ "type": "ended" }), Why::ComputerEnded),
        (
            failure(
                "spend_limit_reached",
                json!({ "card_id": "c", "scope": "overall" }),
            ),
            Why::SpendLimit {
                card: Some("c".into()),
            },
        ),
        (
            failure(
                "engine_unavailable",
                json!({ "reason": "catalog_withdrawn" }),
            ),
            Why::ModelsWithdrawn,
        ),
        // That it can't be looked up just now ends no call.
        (
            failure(
                "engine_unavailable",
                json!({ "reason": "catalog_unchecked" }),
            ),
            Why::ComputerEnded,
        ),
        (
            json!({ "type": "ended", "failure": { "code": "admission_lapsed" } }),
            Why::ComputerEnded,
        ),
    ] {
        let mut phone = Phone::runs();
        let actions = phone.does(Event::Watched(
            phone.watch.unwrap(),
            watch_says(CALL, &ended),
        ));
        // The phone hangs up at the provider itself, and only it knows the time of the camera.
        assert_eq!(
            actions[..2],
            [Action::Gate(Gate::SHUT), Action::HangUp(CALL)]
        );
        assert!(phone.asked("realtime.call_ended").is_some());
        assert_eq!(phone.over(), (why, true), "{ended}");
    }
}

#[test]
fn a_spend_limit_names_its_card_or_has_none() {
    let longest = "a".repeat(256);
    let too_long = "a".repeat(257);
    for (detail, card) in [
        (json!({ "card_id": "card-1" }), Some("card-1".to_owned())),
        (json!({ "card_id": longest.clone() }), Some(longest)),
        // Non-ASCII text of a few letters is shorter in characters than in bytes.
        (json!({ "card_id": "é".repeat(100) }), Some("é".repeat(100))),
        // 130 of them are 260 bytes, past the 256-byte bound even though they are only 130 characters.
        (json!({ "card_id": "é".repeat(130) }), None),
        (json!({}), None),
        (json!({ "card_id": null }), None),
        (json!({ "card_id": "" }), None),
        (json!({ "card_id": "   " }), None),
        (json!({ "card_id": too_long }), None),
        (json!({ "card_id": 7 }), None),
    ] {
        // A running call that ends at the limit asks for the card only while there is one to open. Its page stays either way, because
        // it says why the call has ended.
        let mut phone = Phone::runs();
        let ended = json!({ "type": "ended", "failure": {
            "code": "spend_limit_reached", "class": "transient", "message": "m", "detail": detail,
        }});
        phone.does(Event::Watched(
            phone.watch.unwrap(),
            watch_says(CALL, &ended),
        ));
        assert_eq!(
            phone.over(),
            (Why::SpendLimit { card: card.clone() }, true),
            "{detail}"
        );
        assert!(!phone.page().closes_by_itself, "{detail}");
        assert!(phone.page().can_try_again, "{detail}");

        // A call that couldn't start stays on its page either way, and says which card if there is one.
        let mut phone = Phone::asks();
        phone.answers("realtime.token", refused("spend_limit_reached", &detail));
        assert_eq!(phone.over(), (Why::SpendLimit { card }, false), "{detail}");
        assert!(!phone.page().closes_by_itself, "{detail}");
        assert!(phone.page().can_try_again, "{detail}");
    }

    // A refusal for another reason is not a spending limit, whatever card it names.
    let mut phone = Phone::asks();
    phone.answers(
        "realtime.token",
        refused("no_route", &json!({ "card_id": "card-1" })),
    );
    assert_eq!(phone.over(), (Why::NotNow, false));
}

#[test]
fn the_page_shows_the_last_words_and_what_the_computer_does() {
    let mut phone = Phone::runs();
    let since = phone.now.steady;
    assert_eq!(phone.page().state, State::Running { since });
    assert_eq!((phone.page().said, phone.page().doing), (None, None));
    let says = |phone: &mut Phone, is_person, text| {
        phone.does(Event::Provider(CALL, words(is_person, text)));
        let said = phone.page().said.expect("somebody has spoken");
        (said.side, said.text)
    };
    assert_eq!(
        says(&mut phone, true, "Look up "),
        (Side::Person, "Look up ".to_owned())
    );
    let whole = format!("Look up {SECRET}");
    assert_eq!(says(&mut phone, true, SECRET), (Side::Person, whole));
    assert_eq!(
        says(&mut phone, false, "Sure."),
        (Side::Fonso, "Sure.".to_owned())
    );

    let watch = phone.watch.unwrap();
    for (tool, doing) in [
        ("ask", Doing::LookingUp),
        ("hand_off", Doing::PassedOn),
        ("a_new_one", Doing::PassedOn),
    ] {
        let message = watch_says(CALL, &json!({ "type": "tool_call", "tool": tool }));
        phone.does(Event::Watched(watch, message));
        assert_eq!(phone.page().doing, Some(doing), "{tool}");
    }
    // What is about another call, or can't be read, isn't about this one.
    let other = watch_says(phone_call::CallNumber(1), &json!({ "type": "ended" }));
    phone.does(Event::Watched(watch, other));
    phone.does(Event::Watched(watch, phone_call::Message(b"{".to_vec())));
    assert!(phone.goes_on());
}

#[test]
fn a_provider_that_hangs_up_ends_it() {
    let closed = crate::support::says(&json!({ "type": "session.closed", "reason": "x" }));
    for event in [Event::Lost(CALL), Event::Provider(CALL, closed)] {
        let mut phone = Phone::runs();
        phone.does(event.clone());
        assert_eq!(phone.over(), (Why::ProviderLost, true));
        let mut phone = Phone::joins();
        phone.does(event);
        assert_eq!(phone.over(), (Why::CouldNotStart, false));
    }
}

#[test]
fn a_quiet_call_wakes_nobody_every_second() {
    let mut phone = Phone::runs();
    let watch = phone.watch.unwrap();
    phone.does(Event::Watched(
        watch,
        watch_says(CALL, &json!({ "type": "started" })),
    ));
    let mut wakes = 0;
    let end = phone.now.steady + 59 * SECOND;
    while phone.calls.wake_at().is_some_and(|wake| wake <= end) {
        phone.after(phone.calls.wake_at().unwrap() - phone.now.steady);
        wakes += 1;
    }
    assert_eq!(wakes, 0);
}
