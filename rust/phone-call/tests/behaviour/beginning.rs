//! From the tap to the provider's first word.

use phone_call::{Action, CallNumber, Event, Gate, Hindrance, How, Kind, Outcome, Sdp, State, Why};
use serde_json::{Value, json};

use crate::support::{
    CALL, FONSO, MAC, MINUTE, MODEL, Phone, SECOND, granted, offer, params, refused, selected,
    started, token,
};

/// The operations that these actions ask for, in their order.
fn asked(actions: &[Action]) -> Vec<&'static str> {
    let asks = actions.iter().filter_map(|action| match action {
        Action::Ask { request, .. } => Some(request.operation),
        _ => None,
    });
    asks.collect()
}

/// Up to this question, which is still out.
fn up_to(operation: &str) -> Phone {
    match operation {
        "route.select" => Phone::routes(),
        "head_reader.grant" => Phone::prepares(),
        "realtime.token" => Phone::asks(),
        other => panic!("{other} isn't among them"),
    }
}

#[test]
fn the_route_comes_first_then_android_and_then_two_things_at_once() {
    let mut phone = Phone::new();
    let actions = phone.calls();
    assert_eq!((asked(&actions), actions.len()), (vec!["route.select"], 1));
    let consumer = &params(&phone.request("route.select"))["consumer"];
    assert_eq!(consumer, "colliculus.voice_front_token");
    assert_eq!(phone.page().state, State::Connecting);
    let actions = phone.answers("route.select", selected());
    assert_eq!(actions, [Action::Prepare(CALL)]);
    let actions = phone.does(Event::Ready(CALL));
    assert_eq!(actions[0], Action::MakeOffer(CALL, Kind::OpenAi));
    assert_eq!(asked(&actions), ["head_reader.grant"]);

    // The token waits for both, in whatever order they come.
    for order in [[0, 1], [1, 0]] {
        let mut phone = Phone::prepares();
        for (place, step) in order.into_iter().enumerate() {
            let actions = match step {
                0 => phone.answers("head_reader.grant", granted(CALL, FONSO)),
                _ => phone.does(Event::Offer(CALL, Some(offer()))),
            };
            let is_last = place == 1;
            assert_eq!(
                matches!(actions[..], [Action::StoreLine(_)]),
                is_last,
                "{order:?}"
            );
        }
        assert_eq!(
            phone.asked("realtime.token"),
            None,
            "the line isn't written yet"
        );
        let actions = phone.does(Event::LineStored(CALL));
        assert_eq!(asked(&actions), ["realtime.token"]);
        assert_eq!(phone.calls.gate(), Gate::SHUT);
    }
}

#[test]
fn when_android_refuses_no_computer_hears_of_it() {
    for (hindrance, why) in [
        (Hindrance::Microphone, Why::MicrophoneDenied),
        (Hindrance::System, Why::AndroidRefused),
    ] {
        let mut phone = Phone::routes();
        phone.answers("route.select", selected());
        let actions = phone.does(Event::NotReady(CALL, hindrance));
        assert_eq!(actions, [Action::HangUp(CALL)]);
        assert_eq!(phone.over(), (why.clone(), false));
        assert_eq!(phone.after(120 * SECOND), []);
        // It stays until the person has read it.
        assert_eq!(phone.over(), (why, false));
        phone.does(Event::Close(CALL));
        assert_eq!(phone.calls.page(), None);
    }
}

#[test]
fn without_a_line_there_is_no_call() {
    let mut phone = Phone::prepares();
    phone.answers("head_reader.grant", granted(CALL, FONSO));
    phone.does(Event::Offer(CALL, Some(offer())));
    let actions = phone.does(Event::LineNotStored(CALL));
    assert_eq!(phone.over(), (Why::NotStored, false));
    assert!(actions.contains(&Action::DeleteLine(CALL)));
    assert_eq!(asked(&actions), ["head_reader.end"]);
}

#[test]
fn a_lost_answer_leads_to_the_same_request_again() {
    let mut phone = Phone::asks();
    let first = phone.request("realtime.token");
    for _ in 0..2 {
        phone.answers("realtime.token", Outcome::Unknown);
        phone.after(SECOND);
        assert_eq!(phone.request("realtime.token"), first);
    }
    assert_eq!(phone.lines.len(), 1);
    phone.answers("realtime.token", Outcome::Unknown);
    let actions = phone.after(SECOND);
    assert_eq!(phone.over(), (Why::CouldNotStart, false));
    // None of the three answers came, and the computer may have begun a call that costs money.
    assert_eq!(asked(&actions), ["realtime.call_ended", "head_reader.end"]);
    assert_eq!(params(&phone.request("realtime.call_ended"))["video_ms"], 0);
}

#[test]
fn an_answer_that_nobody_reports_counts_as_lost() {
    let mut phone = Phone::asks();
    let ask = phone.asked("realtime.token").unwrap();
    phone.after(69 * SECOND);
    assert_eq!(phone.asked("realtime.token"), Some(ask));
    phone.out.remove(&ask);
    phone.after(2 * SECOND);
    let again = phone.asked("realtime.token");
    assert!(again.is_some_and(|again| again != ask));
}

#[test]
fn a_token_that_surely_never_left_needs_no_end() {
    let mut phone = Phone::asks();
    for _ in 0..5 {
        phone.answers("realtime.token", Outcome::DidNotRun);
        phone.after(SECOND);
        assert!(
            phone.asked("realtime.token").is_some(),
            "it doesn't count as a try"
        );
    }
    phone.answers("realtime.token", Outcome::DidNotRun);
    let actions = phone.does(Event::HangUp(CALL));
    assert!(actions.contains(&Action::DeleteLine(CALL)));
    assert_eq!(asked(&actions), ["head_reader.end"]);
    assert!(phone.lines.is_empty());

    // But one that is certain doesn't unsay an earlier one that isn't.
    let mut phone = Phone::asks();
    phone.answers("realtime.token", Outcome::Unknown);
    phone.after(SECOND);
    phone.answers("realtime.token", Outcome::DidNotRun);
    let actions = phone.does(Event::HangUp(CALL));
    assert_eq!(asked(&actions), ["realtime.call_ended", "head_reader.end"]);

    // And while it's out, nobody knows it.
    let mut phone = Phone::asks();
    let ask = phone.asked("realtime.token").unwrap();
    let actions = phone.does(Event::HangUp(CALL));
    assert!(actions.contains(&Action::Forget(ask)));
    assert_eq!(asked(&actions), ["realtime.call_ended", "head_reader.end"]);
}

type Gives = fn(&mut Phone);
type Ends = fn(&mut Phone) -> Vec<Action>;

/// Asking for both at once has this price: the permission may be there when something else fails.
#[test]
fn a_permission_that_no_call_used_is_given_back() {
    let grants: [(&str, Gives); 3] = [
        ("given", |phone| {
            phone.answers("head_reader.grant", granted(CALL, FONSO));
        }),
        ("its answer is lost", |phone| {
            phone.answers("head_reader.grant", Outcome::Unknown);
        }),
        ("still on its way", |_| {}),
    ];
    let ends: [(&str, Ends); 5] = [
        ("there's no offer", |phone| {
            phone.does(Event::Offer(CALL, None))
        }),
        ("the person hangs up", |phone| {
            phone.does(Event::HangUp(CALL))
        }),
        ("the connection fails", |phone| {
            phone.does(Event::Lost(CALL))
        }),
        ("the microphone fails", |phone| {
            phone.does(Event::SoundFailed(CALL))
        }),
        ("it takes too long", |phone| phone.after(20 * SECOND)),
    ];
    for (grant, gives) in grants {
        for (end, ends) in ends {
            let mut phone = Phone::prepares();
            gives(&mut phone);
            let actions = ends(&mut phone);
            assert!(!phone.goes_on(), "{grant}, {end}");
            assert_eq!(
                asked(&actions).last(),
                Some(&"head_reader.end"),
                "{grant}, {end}"
            );
            assert_eq!(phone.asked("realtime.call_ended"), None, "{grant}, {end}");
            let lanes: Vec<_> = actions
                .iter()
                .filter_map(|action| match action {
                    Action::Ask { how, .. } => Some(how),
                    _ => None,
                })
                .collect();
            // It goes behind the request that may still be on its way.
            assert!(matches!(lanes.last(), Some(How::ChangeInTurn(_))));
            let request = params(&phone.request("head_reader.end"));
            assert_eq!(request["call_id"], json!(CALL.id()));
        }
    }
}

#[test]
fn a_permission_that_was_never_given_is_not_given_back() {
    let refusal = refused(
        "voice_front_unavailable",
        &json!({ "reason": "say_unavailable" }),
    );
    let mut phone = Phone::prepares();
    let actions = phone.answers("head_reader.grant", refusal);
    assert_eq!(
        (phone.over(), asked(&actions)),
        ((Why::CannotYet, false), vec![])
    );

    let mut phone = Phone::prepares();
    phone.answers("head_reader.grant", Outcome::DidNotRun);
    let actions = phone.does(Event::HangUp(CALL));
    assert!(asked(&actions).is_empty());
}

#[test]
fn a_computer_that_is_away_is_waited_for_but_not_for_long() {
    let mut phone = Phone::with(&[]);
    assert_eq!(phone.calls(), []);
    assert_eq!(phone.after(15 * SECOND), []);
    let actions = phone.does(Event::SessionUp(MAC));
    assert_eq!(asked(&actions), ["route.select"]);
    assert!(phone.goes_on());

    phone.does(Event::SessionDown(MAC));
    phone.after(5 * SECOND);
    assert_eq!(phone.over(), (Why::NoConnection, false));
}

#[test]
fn routing_not_ready_keeps_connecting_and_retries_three_times() {
    let mut phone = Phone::routes();
    let mut ask = phone.asked("route.select").unwrap();
    // Replace these hand-written refusals with a recording from the routing service when it is available.
    let reply = |ms| {
        refused(
            "routing_not_ready",
            &json!({"retryable": true, "retry_after_ms": ms}),
        )
    };
    for delay in [10_000, 10_000, 10_000] {
        phone.answers("route.select", reply(delay));
        assert_eq!(phone.page().state, State::Connecting);
        phone.after(delay - 1);
        assert!(phone.asked("route.select").is_none());
        phone.after(1);
        let next = phone.asked("route.select").unwrap();
        assert_ne!(ask, next);
        ask = next;
    }
    phone.answers("route.select", reply(5_000));
    assert_eq!(phone.over(), (Why::NotNow, false));
    assert!(phone.page().can_try_again);
    assert!(!asked(&phone.after(11_000)).contains(&"route.select"));
}

#[test]
fn routing_not_ready_wait_is_canceled_and_is_not_shortened_by_reconnect() {
    for stop in [Event::Close(CALL), Event::HangUp(CALL)] {
        let mut phone = Phone::routes();
        // Replace this hand-written refusal with a recording from the routing service when it is available.
        phone.answers(
            "route.select",
            refused("routing_not_ready", &json!({"retryable": true})),
        );
        phone.does(Event::SessionDown(MAC));
        let actions = phone.does(Event::SessionUp(MAC));
        assert!(!asked(&actions).contains(&"route.select"));
        phone.after(999);
        assert_eq!(phone.page().state, State::Connecting);
        assert!(phone.asked("route.select").is_none());
        assert!(!asked(&phone.does(stop)).contains(&"route.select"));
        assert!(!phone.goes_on());
        assert!(!asked(&phone.after(2_000)).contains(&"route.select"));
    }
}

#[test]
fn routing_not_ready_must_explicitly_allow_another_route_select() {
    for (operation, detail) in [
        ("route.select", json!({"retryable": false})),
        ("head_reader.grant", json!({"retryable": true})),
    ] {
        let mut phone = up_to(operation);
        // Replace this hand-written refusal with a recording from the routing service when it is available.
        let actions = phone.answers(operation, refused("routing_not_ready", &detail));
        assert!(!asked(&actions).contains(&"route.select"));
        assert!(!phone.goes_on());
        assert!(!asked(&phone.after(2_000)).contains(&"route.select"));
    }
}

/// The computer counts the two minutes from when it handles the request.
#[test]
fn a_slow_answer_never_makes_a_permission_longer() {
    let mut phone = Phone::prepares();
    phone.after(12 * SECOND);
    phone.answers("head_reader.grant", granted(CALL, FONSO));
    phone.does(Event::Offer(CALL, Some(offer())));
    phone.does(Event::LineStored(CALL));
    phone.answers("realtime.token", token());
    phone.does(Event::Provider(CALL, started()));
    phone.does(Event::Active(CALL));
    assert_eq!(
        phone.calls.gate().until,
        phone.now.steady - 12 * SECOND + 110 * SECOND
    );
    phone.after(47 * SECOND);
    assert_eq!(phone.asked("head_reader.grant"), None);
    phone.after(SECOND);
    assert!(
        phone.asked("head_reader.grant").is_some(),
        "a minute after the first left"
    );
}

#[test]
fn the_provider_has_to_begin_in_time() {
    let mut phone = Phone::joins();
    phone.after(14 * SECOND);
    assert!(phone.goes_on());
    let actions = phone.after(SECOND);
    assert_eq!(phone.over(), (Why::CouldNotStart, false));
    assert_eq!(asked(&actions), ["realtime.call_ended", "head_reader.end"]);
    // A word that comes too late changes nothing.
    assert_eq!(phone.does(Event::Provider(CALL, started())), []);
    assert_eq!(phone.calls.gate(), Gate::SHUT);
}

#[test]
fn an_answer_of_another_kind_is_no_call() {
    let other = |change: fn(&mut Value)| {
        let mut answer = json!({
            "protocol": "openai_live", "model": crate::support::MODEL, "answer_sdp": "v=0", "vendor_session_id": "s",
        });
        change(&mut answer);
        crate::support::body(&answer)
    };
    for answer in [
        other(|it| it["protocol"] = json!("gemini_live")),
        other(|it| it["model"] = json!("another")),
        other(|it| it["answer_sdp"] = json!("")),
        other(|it| it["answer_sdp"] = json!("x".repeat(65_537))),
        other(|it| it["vendor_session_id"] = json!("")),
        other(|it| *it = json!([1, 2])),
        Outcome::LeftOut,
    ] {
        let mut phone = Phone::asks();
        phone.answers("realtime.token", answer);
        assert_eq!(phone.over(), (Why::CouldNotStart, false));
        assert!(phone.asked("realtime.call_ended").is_some());
        assert_eq!(phone.watch, None);
    }
}

#[test]
fn only_an_engine_of_the_computer_can_begin_a_call() {
    for (engine, decision) in [
        (
            json!({ "model": "m", "module": "striatum", "provider": "openai" }),
            "d",
        ),
        (
            json!({ "model": "m", "module": "colliculus", "provider": "openai", "caller_local": true }),
            "d",
        ),
        (
            json!({ "model": "", "module": "colliculus", "provider": "openai" }),
            "d",
        ),
        (
            json!({ "model": "m", "module": "colliculus", "provider": "openai" }),
            "",
        ),
    ] {
        let mut phone = Phone::routes();
        let answer = json!({ "decision_id": decision, "engine": engine });
        phone.answers("route.select", crate::support::body(&answer));
        assert_eq!(phone.over(), (Why::NotNow, false), "{answer}");
    }
}

/// This version can talk with these two and with nobody else.
#[test]
fn a_voice_goes_only_to_a_provider_that_the_phone_can_call() {
    let engine = |provider: Option<Value>| {
        let mut engine = json!({ "model": MODEL, "module": "colliculus", "local": false, "caller_local": false });
        if let Some(provider) = provider {
            engine["provider"] = provider;
        }
        crate::support::body(&json!({ "decision_id": "d", "engine": engine }))
    };
    let after = |answer: Outcome| {
        let mut phone = Phone::routes();
        phone.does(Event::CarriesGoogle(MAC, true));
        let actions = phone.answers("route.select", answer);
        (phone, actions)
    };
    for (known, protocol) in [
        ("openai", "openai_live"),
        ("openai-platform", "openai_live"),
        ("google", "gemini_live"),
    ] {
        let (mut phone, _) = after(engine(Some(json!(known))));
        phone.does(Event::Ready(CALL));
        phone.answers("head_reader.grant", granted(CALL, FONSO));
        phone.does(Event::Offer(CALL, Some(offer())));
        phone.does(Event::LineStored(CALL));
        let token = params(&phone.request("realtime.token"));
        assert_eq!(token["protocols"], json!([protocol]), "{known}");
    }
    let others = [
        None,
        Some(json!(null)),
        Some(json!("")),
        Some(json!("x")),
        Some(json!("OpenAI")),
        Some(json!("openai ")),
        Some(json!("openai-compatible")),
        Some(json!("openai-platform-2")),
        Some(json!("Google")),
        Some(json!("local")),
        Some(json!(7)),
    ];
    for other in others {
        let (mut phone, mut actions) = after(engine(other.clone()));
        assert_eq!(phone.over(), (Why::NotNow, false), "{other:?}");
        // Android and the line of its end wouldn't bring it back either.
        actions.extend(phone.does(Event::Ready(CALL)));
        actions.extend(phone.does(Event::LineStored(CALL)));
        actions.extend(phone.after(MINUTE));
        assert_eq!(phone.asked("realtime.token"), None, "{other:?}");
        let connects = |action: &Action| {
            matches!(
                action,
                Action::Prepare(_)
                    | Action::Post { .. }
                    | Action::Connect(..)
                    | Action::Activate(_)
            )
        };
        assert!(!actions.iter().any(connects), "{other:?}: {actions:?}");
    }
}

#[test]
fn a_refusal_has_its_reason() {
    let reason = |reason: &str| json!({ "class": "permanent", "reason": reason });
    let none = json!({ "class": "permanent" });
    for (operation, code, detail, why, again) in [
        (
            "head_reader.grant",
            "voice_front_unavailable",
            reason("say_unavailable"),
            Why::CannotYet,
            false,
        ),
        (
            "head_reader.grant",
            "voice_front_unavailable",
            reason("fork_answer_missing"),
            Why::NotNow,
            true,
        ),
        (
            "head_reader.grant",
            "head_reader_head_moving",
            json!(null),
            Why::Moving,
            true,
        ),
        (
            "head_reader.grant",
            "head_reader_store",
            json!(null),
            Why::CouldNotStart,
            true,
        ),
        (
            "route.select",
            "no_route",
            reason("no_available_model"),
            Why::NotNow,
            true,
        ),
        (
            "route.select",
            "store_error",
            none.clone(),
            Why::CouldNotStart,
            true,
        ),
        (
            "realtime.token",
            "front_unavailable",
            reason("fork_unsupported"),
            Why::CannotYet,
            false,
        ),
        (
            "realtime.token",
            "front_unavailable",
            reason("fork_refused"),
            Why::NotThisMoment,
            true,
        ),
        (
            "realtime.token",
            "front_unavailable",
            reason("a_new_one"),
            Why::NotNow,
            true,
        ),
        (
            "realtime.token",
            "privacy_local_only",
            none.clone(),
            Why::VoiceStaysHome,
            false,
        ),
        (
            "realtime.token",
            "engine_unavailable",
            reason("catalog_withdrawn"),
            Why::ModelsWithdrawn,
            false,
        ),
        (
            "realtime.token",
            "engine_unavailable",
            reason("catalog_unchecked"),
            Why::ModelsUnchecked,
            true,
        ),
        (
            "realtime.token",
            "engine_unavailable",
            reason("no_catalog"),
            Why::CouldNotStart,
            true,
        ),
        (
            "realtime.token",
            "spend_limit_reached",
            json!({ "card_id": "c" }),
            Why::SpendLimit {
                card: Some("c".into()),
            },
            true,
        ),
        (
            "realtime.token",
            "spend_limit_reached",
            json!({ "limit": {} }),
            Why::SpendLimit { card: None },
            true,
        ),
        (
            "realtime.token",
            "call_id_reuse",
            none.clone(),
            Why::CouldNotStart,
            true,
        ),
        (
            "realtime.token",
            "admission_lapsed",
            json!({ "class": "transient" }),
            Why::CouldNotStart,
            true,
        ),
    ] {
        let mut phone = up_to(operation);
        phone.answers(operation, refused(code, &detail));
        assert_eq!(
            phone.over(),
            (why.clone(), false),
            "{operation} {code} {detail}"
        );
        assert_eq!(why.can_try_again(), again, "{why:?}");
    }
}

#[test]
fn a_person_who_taps_quickly_makes_one_call() {
    let mut phone = Phone::new();
    phone.calls();
    assert_eq!(phone.calls(), [], "the same tap twice");
    let other = Event::Call {
        call: CallNumber(2),
        computer: MAC,
        fonso: "another".to_owned(),
        language: None,
    };
    assert_eq!(phone.does(other.clone()), []);
    assert_eq!(phone.page().call, CALL);

    // After the end the next one begins at once, and the old number never does again.
    phone.does(Event::HangUp(CALL));
    assert_eq!(phone.calls(), []);
    assert_eq!(asked(&phone.does(other)), ["route.select"]);
    assert_eq!(phone.page().state, State::Connecting);
    assert_eq!(phone.does(Event::Ready(CALL)), []);
    assert_eq!(phone.does(Event::Offer(CALL, Some(Sdp(String::new())))), []);
    assert_eq!(phone.does(Event::HangUp(CALL)), []);
    assert!(phone.goes_on());
}
