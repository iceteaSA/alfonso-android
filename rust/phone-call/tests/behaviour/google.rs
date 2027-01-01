//! A call with Google's voices, rule by rule. What happens when everything goes wrong at once is in `random`.

use phone_call::{
    Action, CallNumber, ComputerId, Event, Gate, Kind, Message, Note, Outcome, Sdp, State, Why,
};
use serde_json::{Value, json};

use crate::support::{
    ADDRESS, AHEAD, CALL, FONSO, MAC, MINUTE, PASS, Phone, SECOND, SECRET, attached, body,
    connected, ended, google_answer, google_selected, granted, offer, params, pass, refused, says,
    selected, token, watch_says,
};

const TOKEN: &str = "realtime.token";
const STARTED: &str = "realtime.call_started";
const REPORT: &str = "realtime.call_report";
const TOOL: &str = "realtime.tool_call";
const END: &str = "realtime.call_ended";

fn usage(tokens: u64) -> Value {
    json!({ "event_type": "usage_update", "usage": { "total_input_tokens": tokens } })
}

fn tool_answer(text: &str) -> Outcome {
    body(&json!({ "result": text, "is_error": false }))
}

/// What the voice hears as the answer to its only question.
fn answer(phone: &mut Phone) -> (String, bool) {
    let told = phone.takes_all();
    let [message] = &told[..] else {
        panic!("one answer: {told:?}")
    };
    assert_eq!(message["event_type"], "function_result");
    let text = message["result"]["text"].as_str().unwrap().to_owned();
    (text, message["is_error"].as_bool().unwrap())
}

// ---- Which kind ----

#[test]
fn the_provider_decides_the_kind() {
    let phone = Phone::asks_for_google();
    let asked = params(&phone.request(TOKEN));
    assert_eq!(asked["protocols"], json!(["gemini_live"]));
    assert_eq!(asked.get("offer_sdp"), None);
    let asked = params(&Phone::asks().request(TOKEN));
    assert_eq!(asked["protocols"], json!(["openai_live"]));
    assert!(asked.get("offer_sdp").is_some());

    // Google doesn't wait for the first offer.
    let mut phone = Phone::prepares_for_google();
    phone.does(Event::CarriesGoogle(MAC, true));
    phone.answers("head_reader.grant", granted(CALL, FONSO));
    phone.does(Event::LineStored(CALL));
    assert!(phone.asked(TOKEN).is_some());
    // But a phone that can't make one can't make one for Google either.
    phone.does(Event::Offer(CALL, None));
    assert_eq!(phone.over(), (Why::CouldNotStart, false));
}

#[test]
fn a_wrong_guess_is_asked_once_more_with_the_choice_of_the_right_provider() {
    let wrong = |kind: &str| {
        let detail = json!({ "class": "permanent", "protocol": kind, "model": "m" });
        refused("protocol_unsupported", &detail)
    };
    let mut phone = Phone::asks();
    phone.does(Event::CarriesGoogle(MAC, true));
    phone.answers(TOKEN, wrong("gemini_live"));
    assert_eq!(phone.asked(TOKEN), None, "the choice has named another one");
    phone.answers("route.select", google_selected());
    phone.does(Event::LineStored(CALL));
    let asked = params(&phone.request(TOKEN));
    assert_eq!(asked["protocols"], json!(["gemini_live"]));
    assert_eq!(asked["call_id"], json!(CALL.id()));
    // It doesn't go back and forth.
    phone.answers(TOKEN, wrong("openai_live"));
    assert_eq!(phone.over(), (Why::NotNow, false));

    // The first offer is still there for the other way round.
    let mut phone = Phone::asks_for_google();
    phone.answers(TOKEN, wrong("openai_live"));
    phone.answers("route.select", selected());
    phone.does(Event::LineStored(CALL));
    let asked = params(&phone.request(TOKEN));
    assert_eq!(asked["offer_sdp"], json!(offer().0));
    phone.answers(TOKEN, token());
    assert!(phone.goes_on());

    // A kind that this app doesn't know is a refusal like any other.
    let mut phone = Phone::asks();
    phone.answers(TOKEN, wrong("a_new_one"));
    assert_eq!(phone.over(), (Why::NotNow, false));
}

#[test]
fn a_computer_that_cannot_carry_google_is_told_before_the_token() {
    let mut phone = Phone::routes();
    phone.does(Event::CarriesGoogle(MAC, false));
    phone.answers("route.select", google_selected());
    assert_eq!(phone.over(), (Why::ComputerTooOld, false));
    assert!(!phone.page().can_try_again && !phone.page().closes_by_itself);
    assert!(phone.lines.is_empty(), "nothing has begun");

    // The other kind doesn't need it.
    let mut phone = Phone::routes();
    phone.does(Event::CarriesGoogle(MAC, false));
    phone.answers("route.select", selected());
    assert!(phone.goes_on());

    // As long as nobody knows, the call waits.
    let mut phone = Phone::prepares_for_google();
    phone.answers("head_reader.grant", granted(CALL, FONSO));
    assert!(phone.lines.is_empty());
    phone.does(Event::CarriesGoogle(ComputerId(9), true));
    assert!(phone.lines.is_empty());
    phone.does(Event::CarriesGoogle(MAC, true));
    assert!(phone.lines.contains_key(&CALL));
}

// ---- The beginning ----

#[test]
fn the_way_up_to_the_first_sound() {
    let mut phone = Phone::asks_for_google();
    let actions = phone.gets_a_pass();
    assert!(
        matches!(actions[..], [Action::Close(CALL, _)]),
        "{actions:?}"
    );
    // An offer of the old connection, and its end, are still on their way.
    assert_eq!(phone.does(Event::Offer(CALL, Some(offer()))), []);
    assert_eq!(phone.does(Event::Lost(CALL)), []);
    let actions = phone.does(Event::Closed(phone.close.unwrap()));
    assert_eq!(actions, [Action::MakeOffer(CALL, Kind::Google)]);
    let ours = Sdp(format!(
        "v=0\r\nc=IN IP4 {ADDRESS}\r\nm=audio 9 X 111\r\ns=second\r\n"
    ));
    let actions = phone.does(Event::Offer(CALL, Some(ours.clone())));
    let [
        Action::Post {
            post,
            address,
            offer: sent,
            ..
        },
    ] = &actions[..]
    else {
        panic!("{actions:?}")
    };
    assert_eq!(
        address.0,
        format!("https://voices.example/connect/1?pass={PASS}-1")
    );
    assert_eq!(*sent, ours);
    let actions = phone.does(Event::Posted(*post, Some(google_answer())));
    assert!(
        matches!(actions[..], [Action::Connect(CALL, _)]),
        "{actions:?}"
    );
    assert_eq!(phone.asked(STARTED), None);
    phone.does(Event::Provider(CALL, connected()));
    let started = params(&phone.request(STARTED));
    assert_eq!(
        started,
        json!({ "call_id": CALL.id(), "token_ref": "ref-1", "vendor_session_id": "interaction-1" })
    );
    phone.does(Event::Active(CALL));
    assert_eq!(
        phone.is_open(),
        (false, false),
        "the computer hasn't noted it yet"
    );
    assert_eq!((phone.page().state, phone.watch), (State::Connecting, None));
    let actions = phone.answers(STARTED, attached(CALL));
    assert_eq!(actions[0], Action::Activate(CALL));
    assert!(phone.watch.is_some());
    assert_eq!(phone.is_open(), (true, false));
}

#[test]
fn what_google_says_before_the_call_counts_once_it_runs() {
    let mut phone = Phone::asks_for_google();
    phone.gets_a_pass();
    phone.connects();
    phone.google(&usage(7));
    phone.line("t", "user", "Is it done?");
    phone.after(2 * SECOND);
    phone.asks_the_phone("q", "ask");
    phone.after(2 * SECOND);
    assert_eq!((phone.asked(TOOL), phone.page().said), (None, None));
    phone.answers(STARTED, attached(CALL));
    let asked = params(&phone.request(TOOL));
    assert_eq!(asked["elapsed_ms"], 2_000, "from its arrival on");
    phone.after(10 * SECOND);
    let report = phone.takes_the_report();
    assert_eq!(report["usage"], json!([usage(7)]));
    assert_eq!(report["transcript"][0]["text"], "Is it done?");
}

#[test]
fn a_lost_answer_to_the_beginning_is_asked_for_again() {
    let mut phone = Phone::asks_for_google();
    phone.gets_a_pass();
    phone.connects();
    let first = phone.request(STARTED);
    for _ in 0..2 {
        phone.answers(STARTED, Outcome::Unknown);
        phone.after(SECOND);
        assert_eq!(phone.request(STARTED), first);
    }
    phone.answers(STARTED, Outcome::Unknown);
    assert_eq!(phone.over(), (Why::CouldNotStart, false));
    assert_eq!(params(&phone.request(END)), json!({ "call_id": CALL.id() }));

    for outcome in [
        refused("token_call_mismatch", &json!({ "class": "permanent" })),
        attached(CallNumber(3)),
    ] {
        let mut phone = Phone::asks_for_google();
        phone.gets_a_pass();
        phone.connects();
        phone.answers(STARTED, outcome);
        assert_eq!(phone.over(), (Why::CouldNotStart, false));
    }
}

#[test]
fn a_first_connection_that_fails_ends_the_call() {
    type Breaks = fn(&mut Phone);
    let ways: [Breaks; 5] = [
        |phone| {
            phone.does(Event::Offer(CALL, None));
        },
        |phone| {
            phone.does(Event::Offer(CALL, Some(offer())));
            phone.does(Event::Posted(phone.post.as_ref().unwrap().0, None));
        },
        |phone| {
            phone.does(Event::Offer(CALL, Some(offer())));
            let nothing = Message(b"{}".to_vec());
            phone.does(Event::Posted(phone.post.as_ref().unwrap().0, Some(nothing)));
        },
        |phone| {
            phone.does(Event::Offer(CALL, Some(offer())));
            phone.does(Event::Posted(
                phone.post.as_ref().unwrap().0,
                Some(google_answer()),
            ));
            phone.does(Event::Lost(CALL));
        },
        |phone| {
            phone.after(15 * SECOND);
        },
    ];
    for breaks in ways {
        let mut phone = Phone::asks_for_google();
        phone.gets_a_pass();
        phone.does(Event::Closed(phone.close.unwrap()));
        breaks(&mut phone);
        assert_eq!(phone.over(), (Why::CouldNotStart, false));
        assert!(phone.asked(END).is_some());
    }
}

/// The pass is in the address. So nothing goes to one that could show it to somebody.
#[test]
fn an_address_that_could_give_the_pass_away_is_never_used() {
    for address in [
        "http://voices.example/connect",
        "https://",
        "https:///connect",
        "https://somebody@voices.example/connect",
        "https://a:b@voices.example/connect",
        "https://voices.example/connect#part",
        "https://voices.example/con nect",
        "https://voices.example\\@other.example/connect",
        "voices.example/connect",
        &format!("https://voices.example/{}", "x".repeat(2_048)),
    ] {
        let mut phone = Phone::asks_for_google();
        let answer = body(&json!({
            "protocol": "gemini_live", "model": "voices-9", "expires_at_ms": phone.now.steady + AHEAD + MINUTE,
            "connect_url": address, "token_ref": "r", "interaction_id": "i",
        }));
        phone.answers(TOKEN, answer);
        assert_eq!(phone.over(), (Why::CouldNotStart, false), "{address}");
    }
}

// ---- The pass ----

#[test]
fn the_pass_is_renewed_halfway_with_the_same_words() {
    let mut phone = Phone::asks_for_google();
    let first = phone.request(TOKEN);
    phone.gets_a_pass();
    phone.connects();
    phone.answers(STARTED, attached(CALL));
    phone.does(Event::Active(CALL));
    phone.after(30 * SECOND - 1);
    assert_eq!(phone.asked(TOKEN), None);
    phone.after(1);
    assert_eq!(phone.request(TOKEN), first);
    let actions = phone.gets_a_pass();
    assert!(
        !actions.iter().any(|it| matches!(it, Action::Close(..))),
        "the connection stays"
    );

    // Never sooner than ten seconds after an answer, however short the pass is.
    phone.does(Event::Heard(CALL, phone_call::Side::Person));
    let short = phone.now.steady + AHEAD + 12 * SECOND;
    phone.after(30 * SECOND);
    phone.answers(TOKEN, pass(8, short + 30 * SECOND));
    phone.after(10 * SECOND - 1);
    assert_eq!(phone.asked(TOKEN), None);
    phone.after(1);
    assert!(phone.asked(TOKEN).is_some());
}

#[test]
fn the_gate_ends_with_the_earlier_permission() {
    let phone = Phone::runs_with_google();
    let until = phone.now.steady + MINUTE;
    assert_eq!(
        phone.calls.gate().until,
        until,
        "the permission holds for longer"
    );

    // Nobody knows how the computer's clock stands. Then the minute counts from the request.
    let mut phone = Phone::prepares_for_google();
    phone.does(Event::CarriesGoogle(MAC, true));
    phone.answers("head_reader.grant", granted(CALL, FONSO));
    phone.does(Event::LineStored(CALL));
    let sent = phone.now.steady;
    phone.after(5 * SECOND);
    phone.gets_a_pass();
    phone.connects();
    phone.answers(STARTED, attached(CALL));
    phone.does(Event::Active(CALL));
    assert_eq!(phone.calls.gate().until, sent + MINUTE);
    phone.does(Event::Clock(MAC, AHEAD));
    assert_eq!(phone.calls.gate().until, sent + 65 * SECOND);
}

#[test]
fn a_pass_that_is_not_renewed_ends_the_call() {
    let mut phone = Phone::runs_with_google();
    let refusal = refused("routing_refused", &json!({ "class": "permanent" }));
    let mut tries = 0;
    for _ in 0..59 {
        phone.after(SECOND);
        phone.does(Event::Heard(CALL, phone_call::Side::Person));
        if phone.asked(TOKEN).is_some() {
            phone.answers(TOKEN, refusal.clone());
            tries += 1;
        }
    }
    assert_eq!(tries, 3, "at 30, 40 and 50 seconds");
    assert!(phone.is_open().0, "the old one holds as long as it did");
    let actions = phone.after(SECOND);
    assert_eq!(phone.over(), (Why::PermissionOver, true));
    // Without a pass Google isn't asked for its last count.
    assert!(actions.contains(&Action::HangUp(CALL)) && !actions.contains(&Action::Farewell(CALL)));
    assert_eq!(params(&phone.request(END)), json!({ "call_id": CALL.id() }));
}

#[test]
fn some_refusals_of_a_renewal_end_the_call() {
    for (refusal, why) in [
        (
            refused("admission_lapsed", &json!({ "class": "transient" })),
            Why::PermissionOver,
        ),
        // The computer's side of the call is over for good, and nobody has said it on the watch.
        (
            refused("call_id_reuse", &json!({ "class": "permanent" })),
            Why::PermissionOver,
        ),
        (
            refused("spend_limit_reached", &json!({ "card_id": "c" })),
            Why::SpendLimit {
                card: Some("c".into()),
            },
        ),
        (
            refused("privacy_local_only", &json!(null)),
            Why::VoiceStaysHome,
        ),
    ] {
        let mut phone = Phone::runs_with_google();
        phone.after(30 * SECOND);
        phone.answers(TOKEN, refusal);
        assert_eq!(phone.over(), (why, true));
    }
}

// ---- Connecting again ----

#[test]
fn a_lost_connection_is_made_again() {
    let closed = says(&json!({ "event_type": "interaction.requires_reconnection" }));
    for event in [Event::Lost(CALL), Event::Provider(CALL, closed)] {
        let mut phone = Phone::runs_with_google();
        phone.does(Event::Camera(CALL, true));
        phone.does(Event::CameraOn(phone.camera.unwrap()));
        assert_eq!(phone.is_open(), (true, true));
        let actions = phone.does(event);
        assert_eq!(actions[0], Action::Gate(Gate::SHUT));
        assert!(phone.page().is_connecting_again && phone.goes_on());
        assert_eq!(phone.camera, None);
        assert!(
            !actions.iter().any(|it| matches!(it, Action::MakeOffer(..))),
            "not beside the old one"
        );
        // The first address is used up.
        phone.gets_a_pass();
        let actions = phone.connects();
        assert_eq!(
            phone.post.as_ref().unwrap().1.0,
            format!("https://voices.example/connect/2?pass={PASS}-2")
        );
        assert!(
            !actions.contains(&Action::Activate(CALL)),
            "Android has never lost it"
        );
        assert_eq!(phone.asked(STARTED), None);
        assert!(!phone.page().is_connecting_again);
        assert_eq!(phone.is_open(), (true, false), "the camera needs a tap");
    }
}

#[test]
fn three_tries_and_no_more() {
    let mut phone = Phone::runs_with_google();
    phone.does(Event::Lost(CALL));
    for pause in [Some(1), Some(3), None] {
        phone.gets_a_pass();
        phone.does(Event::Closed(phone.close.unwrap()));
        phone.does(Event::Offer(CALL, Some(offer())));
        let failed = phone.does(Event::Posted(phone.post.as_ref().unwrap().0, None));
        let Some(pause) = pause else {
            assert!(failed.contains(&Action::HangUp(CALL)));
            break;
        };
        assert!(phone.goes_on());
        phone.does(Event::Closed(phone.close.unwrap()));
        let waits = phone.after(pause * SECOND - 1);
        assert!(!waits.iter().any(|it| matches!(it, Action::MakeOffer(..))));
        phone.after(1);
    }
    assert_eq!(phone.over(), (Why::ProviderLost, true));

    // Without a new pass there's nothing to try with.
    let mut phone = Phone::runs_with_google();
    phone.does(Event::Lost(CALL));
    phone.does(Event::Closed(phone.close.unwrap()));
    phone.after(30 * SECOND - 1);
    assert!(phone.goes_on());
    phone.after(1);
    assert_eq!(phone.over(), (Why::ProviderLost, true));
}

#[test]
fn a_try_that_hangs_makes_room_for_the_next_one() {
    let mut phone = Phone::runs_with_google();
    phone.does(Event::Lost(CALL));
    phone.gets_a_pass();
    phone.does(Event::Closed(phone.close.unwrap()));
    let old = phone.close;
    phone.after(10 * SECOND);
    assert_ne!(phone.close, old);
    // Its offer comes now.
    phone.does(Event::Offer(CALL, Some(offer())));
    phone.does(Event::Closed(phone.close.unwrap()));
    let actions = phone.after(SECOND);
    assert!(actions.contains(&Action::MakeOffer(CALL, Kind::Google)));
}

#[test]
fn a_channel_that_takes_nothing_counts_as_lost() {
    let mut phone = Phone::runs_with_google();
    for round in 0..2 {
        phone.asks_the_phone(&format!("q{round}"), "ask");
        phone.answers(TOOL, tool_answer("Yes."));
        phone.after(5 * SECOND - 1);
        assert!(!phone.page().is_connecting_again);
        phone.after(1);
        if round == 0 {
            assert!(phone.page().is_connecting_again);
            phone.gets_a_pass();
            phone.told.clear();
            phone.connects();
            assert_eq!(phone.told.len(), 1, "the answer goes again");
        }
    }
    assert_eq!(phone.over(), (Why::ProviderLost, true));
}

// ---- What the voice asks ----

#[test]
fn a_question_goes_to_the_computer_and_its_answer_back() {
    let mut phone = Phone::runs_with_google();
    let arguments = r#"{ "question" : "Is \u00e9 1.0?", "n": 1.0 }"#;
    let text = format!(
        r#"{{"event_type":"function_call","call_id":"q","name":"thinker:ask","arguments":{arguments}}}"#
    );
    phone.does(Event::Provider(CALL, Message(text.clone().into())));
    let request = phone.request(TOOL);
    assert!(
        request.params.contains(arguments),
        "byte for byte: {}",
        request.params
    );
    assert_eq!(params(&request)["name"], "ask");
    // The same id again is the same question.
    assert_eq!(phone.does(Event::Provider(CALL, Message(text.into()))), []);
    phone.answers(TOOL, tool_answer("Yes."));
    let told = phone.takes_all();
    assert_eq!(
        told,
        [json!({
            "event_type": "function_result", "call_id": "q", "name": "ask", "is_error": false, "result": { "text": "Yes." },
        })]
    );
    assert_eq!(phone.asks_the_phone("q", "hand_off"), []);
}

#[test]
fn the_phone_answers_by_itself_in_time() {
    let refusal = || refused("a_new_one", &json!({ "class": "permanent" }));
    let again = "Couldn't look for an answer just now. Check again in a moment.";
    for (tool, late, wrong) in [
        (
            "ask",
            "Lookup timed out. Offer to look into it properly instead.",
            "The lookup failed.",
        ),
        (
            "hand_off",
            "Delivery not confirmed.",
            "Delivery not confirmed.",
        ),
        ("check_replies", again, again),
        (
            "a_new_one",
            "That tool isn't available.",
            "That tool isn't available.",
        ),
    ] {
        let mut phone = Phone::runs_with_google();
        phone.asks_the_phone("q", tool);
        phone.after(15 * SECOND - 1);
        assert_eq!(phone.told, [], "{tool}");
        phone.after(1);
        assert_eq!(answer(&mut phone), (late.to_owned(), true));
        // The real answer comes too late.
        phone.answers(TOOL, tool_answer("Yes."));
        assert_eq!(phone.told, []);

        for outcome in [refusal(), body(&json!({ "answer": "Yes." }))] {
            let mut phone = Phone::runs_with_google();
            phone.asks_the_phone("q", tool);
            phone.answers(TOOL, outcome);
            assert_eq!(answer(&mut phone), (wrong.to_owned(), true));
        }
    }
}

#[test]
fn a_question_without_a_computer_waits_for_five_seconds() {
    for tool in ["ask", "hand_off"] {
        let mut phone = Phone::runs_with_google();
        phone.does(Event::SessionDown(MAC));
        phone.after(3 * SECOND);
        phone.asks_the_phone("q", tool);
        phone.after(5 * SECOND - 1);
        assert_eq!(phone.told, []);
        phone.after(1);
        assert_eq!(
            answer(&mut phone),
            ("The computer can't be reached right now.".to_owned(), true)
        );
        phone.does(Event::SessionUp(MAC));
        assert_eq!(phone.asked(TOOL), None, "the voice knows it already");

        // One that may be there already waits for its answer as long as there's time.
        let mut phone = Phone::runs_with_google();
        phone.asks_the_phone("q", tool);
        phone.does(Event::SessionDown(MAC));
        phone.answers(TOOL, Outcome::Unknown);
        phone.after(9 * SECOND);
        phone.does(Event::SessionUp(MAC));
        assert_eq!(params(&phone.request(TOOL))["tool_call_id"], "q");
        assert_eq!(phone.told, []);
    }
}

/// The question has run, and its answer is gone: the phone never writes one down. The computer gives the first answer again to the same id,
/// so the voice hears it and never that something has failed.
#[test]
fn a_question_whose_answer_is_gone_is_asked_again_under_its_id() {
    for tool in ["ask", "check_replies"] {
        let mut phone = Phone::runs_with_google();
        phone.asks_the_phone("q", tool);
        assert_eq!(params(&phone.request(TOOL))["tool_call_id"], "q");
        phone.answers(TOOL, Outcome::LeftOut);
        assert_eq!(phone.told, []);
        phone.after(2 * SECOND);
        let again = params(&phone.request(TOOL));
        assert_eq!(
            (&again["tool_call_id"], &again["name"]),
            (&json!("q"), &json!(tool))
        );
        phone.answers(TOOL, tool_answer("At nine."));
        assert_eq!(answer(&mut phone), ("At nine.".to_owned(), false));
    }
}

/// Up to a `check_replies` whose result was lost until the voice was told to check again.
fn loses_a_check() -> Phone {
    let mut phone = Phone::runs_with_google();
    phone.asks_the_phone("q1", "check_replies");
    phone.does(Event::SessionDown(MAC));
    phone.answers(TOOL, Outcome::Unknown);
    phone.after(15 * SECOND);
    assert!(answer(&mut phone).1);
    phone
}

/// The computer counts what stands in a result as given out, so nobody would ever say it.
#[test]
fn what_a_lost_check_has_fetched_goes_to_the_next_one() {
    // The old one goes on under its id, with its real time.
    let mut phone = loses_a_check();
    phone.after(5 * SECOND);
    phone.does(Event::SessionUp(MAC));
    let again = params(&phone.request(TOOL));
    assert_eq!(
        (&again["tool_call_id"], &again["elapsed_ms"]),
        (&json!("q1"), &json!(20_000))
    );
    phone.answers(TOOL, Outcome::Unknown);
    phone.after(5 * SECOND);
    assert_eq!(params(&phone.request(TOOL))["elapsed_ms"], 25_000);
    // Whatever stands in it: only the computer knows what it means.
    phone.answers(TOOL, tool_answer("No answer yet."));
    assert_eq!(phone.told, [], "the voice has its answer to that one");
    phone.asks_the_phone("q2", "ask");
    assert_eq!(params(&phone.request(TOOL))["name"], "ask");
    phone.answers(TOOL, tool_answer("Yes."));
    assert_eq!(answer(&mut phone).0, "Yes.");
    phone.asks_the_phone("q3", "check_replies");
    assert_eq!(phone.asked(TOOL), None);
    assert_eq!(phone.told[0].1["call_id"], "q3");
    assert_eq!(answer(&mut phone), ("No answer yet.".to_owned(), false));
    // Once.
    phone.asks_the_phone("q4", "check_replies");
    assert_eq!(params(&phone.request(TOOL))["tool_call_id"], "q4");
}

#[test]
fn a_check_that_has_left_gets_its_own_result() {
    let mut phone = Phone::runs_with_google();
    phone.asks_the_phone("q1", "check_replies");
    phone.after(15 * SECOND);
    assert!(answer(&mut phone).1);
    let first = phone.asked(TOOL).unwrap();
    phone.out.remove(&first);
    phone.asks_the_phone("q2", "check_replies");
    phone.does(Event::Ended(first, tool_answer("The bread is ready.")));
    assert_eq!(phone.told, []);
    phone.answers(TOOL, tool_answer("The tea, too."));
    assert_eq!(answer(&mut phone).0, "The tea, too.");
    phone.asks_the_phone("q3", "check_replies");
    assert_eq!(answer(&mut phone).0, "The bread is ready.");
}

#[test]
fn a_lost_check_that_brings_nothing_is_forgotten() {
    let failed = body(&json!({ "result": "Timed out.", "is_error": true }));
    let refusal = refused("a_new_one", &json!({ "class": "permanent" }));
    for outcome in [failed, refusal, body(&json!({}))] {
        let mut phone = loses_a_check();
        phone.does(Event::SessionUp(MAC));
        phone.answers(TOOL, outcome);
        phone.after(20 * SECOND);
        assert_eq!(phone.asked(TOOL), None);
        phone.asks_the_phone("q2", "check_replies");
        assert_eq!(params(&phone.request(TOOL))["tool_call_id"], "q2");
        assert_eq!(phone.told, []);
    }
    // This one never got there, so the computer has given out nothing for it.
    let mut phone = Phone::runs_with_google();
    phone.asks_the_phone("q1", "check_replies");
    phone.after(15 * SECOND);
    phone.answers(TOOL, Outcome::DidNotRun);
    phone.after(20 * SECOND);
    assert_eq!(phone.asked(TOOL), None);
}

#[test]
fn arguments_that_are_none_are_refused_at_once() {
    let long = "x".repeat(65_536);
    for arguments in [
        json!([]),
        json!("text"),
        json!(null),
        json!({ "text": long }),
    ] {
        let mut phone = Phone::runs_with_google();
        let question = json!({ "event_type": "function_call", "call_id": "q", "name": "ask", "arguments": arguments });
        phone.google(&question);
        assert_eq!(phone.asked(TOOL), None);
        assert_eq!(answer(&mut phone), ("The lookup failed.".to_owned(), true));
    }
    for question in [
        json!({ "event_type": "function_call", "name": "ask", "arguments": {} }),
        json!({ "event_type": "function_call", "call_id": "", "name": "ask", "arguments": {} }),
        json!({ "event_type": "function_call", "call_id": "i".repeat(257), "name": "ask", "arguments": {} }),
        json!({ "event_type": "function_call", "call_id": "q", "name": 7, "arguments": {} }),
        json!({ "event_type": "function_call", "call_id": "q", "name": "thinker:", "arguments": {} }),
    ] {
        let mut phone = Phone::runs_with_google();
        assert_eq!(phone.google(&question), [Action::Note(Note::NoWayToAnswer)]);
        phone.after(15 * SECOND);
        assert_eq!(phone.told, []);
    }
}

// ---- Passing on ----

#[test]
fn what_was_said_is_there_before_it_is_passed_on() {
    let mut phone = Phone::runs_with_google();
    phone.line("a", "user", "Prepare the release.");
    phone.google(
        &json!({ "event_type": "output.transcript.start", "transcript_id": "b", "source": "user" }),
    );
    phone.asks_the_phone("q", "hand_off");
    // What the voice is saying isn't waited for, and the person hasn't finished yet.
    phone.google(&json!({ "event_type": "output.transcript.start", "transcript_id": "v", "source": "model" }));
    // What the person begins now belongs to the next one.
    phone.line("c", "user", "And buy bread.");
    assert_eq!((phone.asked(REPORT), phone.asked(TOOL)), (None, None));
    phone.google(&json!({
        "event_type": "output.transcript.delta", "transcript_id": "b", "transcription_type": "final", "text": "Today.",
    }));
    phone.google(&json!({ "event_type": "output.transcript.stop", "transcript_id": "b" }));
    assert_eq!(phone.asked(TOOL), None);
    let report = phone.takes_the_report();
    let texts: Vec<_> = report["transcript"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| &line["text"])
        .collect();
    assert_eq!(texts, ["Prepare the release.", "Today."]);
    assert_eq!(params(&phone.request(TOOL))["name"], "hand_off");

    // The next one waits for the first, also when the voice has its answer long since.
    phone.asks_the_phone("q2", "hand_off");
    assert_eq!(
        phone.out.values().filter(|it| it.operation == TOOL).count(),
        1
    );
    assert_eq!(phone.asked(REPORT), None);
    phone.answers(TOOL, tool_answer("Passed on."));
    assert_eq!(
        phone.takes_the_report()["transcript"][0]["text"],
        "And buy bread."
    );
    assert_eq!(params(&phone.request(TOOL))["tool_call_id"], "q2");
}

#[test]
fn a_broken_line_stops_one_passing_on_and_no_later_one() {
    let start =
        json!({ "event_type": "output.transcript.start", "transcript_id": "b", "source": "user" });
    let delta = |more: Value| {
        let mut message = json!({ "event_type": "output.transcript.delta", "transcript_id": "b" });
        message
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        message
    };
    let stop = json!({ "event_type": "output.transcript.stop", "transcript_id": "b" });
    let ways = [
        // Two speakers, one nobody knows, none.
        vec![start.clone(), delta(json!({ "source": "model" }))],
        vec![start.clone(), delta(json!({ "source": "narrator" }))],
        vec![
            json!({ "event_type": "output.transcript.start", "transcript_id": "b" }),
            stop.clone(),
        ],
        // Words that can't be read, or that Google never settled.
        vec![
            start.clone(),
            delta(json!({ "transcription_type": "final", "text": 7 })),
        ],
        vec![start.clone(), delta(json!({ "text": "x" }))],
        vec![
            start.clone(),
            delta(json!({ "transcription_type": "interim", "text": "x" })),
            stop.clone(),
        ],
        // Nobody knows what was in front of it, or whose it is.
        vec![delta(json!({ "transcription_type": "final", "text": "x" }))],
        vec![json!({ "event_type": "output.transcript.delta", "text": "x" })],
        vec![json!([])],
    ];
    for way in ways {
        let mut phone = Phone::runs_with_google();
        for message in &way {
            phone.google(message);
        }
        phone.line("c", "user", "Whole.");
        phone.asks_the_phone("q", "hand_off");
        let part_lost =
            "Not passed on: part of what the person said was lost. Ask them to say it again.";
        assert_eq!(answer(&mut phone), (part_lost.to_owned(), true), "{way:?}");
        phone.asks_the_phone("q2", "hand_off");
        assert_eq!(
            phone.takes_the_report()["transcript"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            params(&phone.request(TOOL))["tool_call_id"],
            "q2",
            "{way:?}"
        );
    }

    // A line of the voice, one without a word, and a message of a new sort stop nothing.
    let voice = json!({ "event_type": "output.transcript.delta", "transcript_id": "b", "source": "model", "text": 7 });
    let empty = delta(json!({ "transcription_type": "final", "text": "" }));
    for way in [
        vec![voice],
        vec![start.clone(), stop.clone()],
        vec![
            start,
            delta(json!({ "transcription_type": "interim", "text": "x" })),
            empty,
            stop,
        ],
        vec![json!({ "event_type": "output.of.tomorrow", "text": 7 })],
    ] {
        let mut phone = Phone::runs_with_google();
        for message in &way {
            phone.google(message);
        }
        phone.asks_the_phone("q", "hand_off");
        assert!(phone.asked(TOOL).is_some(), "{way:?}");
    }
}

#[test]
fn a_line_that_breaks_with_the_connection_is_not_passed_on() {
    let mut phone = Phone::runs_with_google();
    phone.google(
        &json!({ "event_type": "output.transcript.start", "transcript_id": "b", "source": "user" }),
    );
    phone.asks_the_phone("q", "hand_off");
    phone.does(Event::Lost(CALL));
    phone.gets_a_pass();
    phone.connects();
    let (text, _) = answer(&mut phone);
    assert!(text.starts_with("Not passed on"), "{text}");

    // The old connection has still brought the end of this one before it was closed.
    phone.google(
        &json!({ "event_type": "output.transcript.start", "transcript_id": "c", "source": "user" }),
    );
    phone.google(&json!({
        "event_type": "output.transcript.delta", "transcript_id": "c", "transcription_type": "final", "text": "Whole.",
    }));
    phone.google(&json!({ "event_type": "interaction.requires_reconnection" }));
    phone.google(&json!({ "event_type": "output.transcript.stop", "transcript_id": "c" }));
    phone.gets_a_pass();
    phone.connects();
    phone.after(10 * SECOND);
    assert_eq!(phone.takes_the_report()["transcript"][0]["text"], "Whole.");

    // Google goes on with it as if nothing had happened.
    let rest = json!({
        "event_type": "output.transcript.delta", "transcript_id": "b", "transcription_type": "final", "text": "x",
    });
    phone.google(&rest);
    phone.google(&json!({ "event_type": "output.transcript.stop", "transcript_id": "b" }));
    phone.asks_the_phone("q2", "hand_off");
    assert!(phone.asked(TOOL).is_some() && phone.asked(REPORT).is_none());
}

// ---- What the Fonso says ----

#[test]
fn what_the_fonso_says_is_spoken_once() {
    let mut phone = Phone::runs_with_google();
    let say = |id: &str, text: &str| {
        watch_says(CALL, &json!({ "type": "say", "say_id": id, "text": text }))
    };
    let watch = phone.watch.unwrap();
    phone.does(Event::Watched(watch, say("s1", "It's done.")));
    assert_eq!(
        phone.told[0].1,
        json!({ "event_type": "input", "content": [{ "type": "text", "text": "It's done." }] })
    );
    // The channel is lost before it has taken it. Meanwhile the watch brings everything again.
    phone.does(Event::Lost(CALL));
    phone.does(Event::Watched(watch, say("s1", "It's done.")));
    phone.does(Event::Watched(watch, say("s2", "Really.")));
    phone.gets_a_pass();
    phone.told.clear();
    phone.connects();
    assert_eq!(phone.takes_all().len(), 2);
    phone.does(Event::Watched(watch, say("s2", "Really.")));
    assert_eq!(phone.told, []);
    phone.after(10 * SECOND);
    assert_eq!(phone.takes_the_report()["said"], json!(["s1", "s2"]));

    let odd = say("with a blank", "x");
    assert_eq!(
        phone.does(Event::Watched(watch, odd)),
        [Action::Note(Note::SayWithoutId)]
    );
}

// ---- Reports ----

#[test]
fn what_it_costs_is_passed_on_byte_for_byte() {
    let mut phone = Phone::runs_with_google();
    let known = r#"{ "event_type":"interaction.status_update", "usage" : {"n": 1.0, "big": 123456789012345678901234567890} }"#;
    let new = r#"{"event_type":"output.of.tomorrow","usage":{"n":2e3}}"#;
    for text in [known, new] {
        assert_eq!(phone.does(Event::Provider(CALL, Message(text.into()))), []);
    }
    for odd in [r#""x""#, "7", "[]"] {
        let text = format!(r#"{{"event_type":"interaction.status_update","usage":{odd}}}"#);
        let actions = phone.does(Event::Provider(CALL, Message(text.into())));
        assert_eq!(actions, [Action::Note(Note::CostLeftOut)]);
    }
    phone.after(10 * SECOND);
    let request = phone.request(REPORT);
    assert!(
        request
            .params
            .contains(&format!(r#""usage":[{known},{new}]"#)),
        "{}",
        request.params
    );
    assert!(phone.goes_on());
}

#[test]
fn a_report_goes_again_until_it_is_taken() {
    let mut phone = Phone::runs_with_google();
    phone.google(&usage(1));
    phone.after(10 * SECOND - 1);
    assert_eq!(phone.asked(REPORT), None);
    phone.after(1);
    let first = phone.request(REPORT);
    phone.google(&usage(2));
    phone.answers(REPORT, Outcome::Unknown);
    phone.after(10 * SECOND);
    assert_eq!(phone.request(REPORT), first, "the same bytes");
    phone.answers(REPORT, body(&json!({ "acked_seq": 9 })));
    // A new session needs no pause.
    phone.does(Event::SessionDown(MAC));
    phone.does(Event::SessionUp(MAC));
    assert_eq!(phone.request(REPORT), first);
    phone.takes_the_report();
    let second = phone.takes_the_report();
    assert_eq!(
        (&second["seq"], &second["usage"]),
        (&json!(2), &json!([usage(2)]))
    );
}

#[test]
fn a_full_report_goes_at_once() {
    let mut phone = Phone::runs_with_google();
    for tokens in 0..63 {
        phone.google(&usage(tokens));
    }
    assert_eq!(phone.asked(REPORT), None);
    phone.google(&usage(63));
    assert_eq!(
        phone.takes_the_report()["usage"].as_array().unwrap().len(),
        64
    );

    // Many bytes, in lines that are too long for the computer.
    let long = "é\u{1}字🌙".repeat(20_000);
    phone.line("a", "user", &long);
    let mut whole = String::new();
    let mut ids = std::collections::BTreeSet::new();
    phone.asks_the_phone("q", "hand_off");
    while phone.asked(REPORT).is_some() {
        assert!(phone.request(REPORT).params.len() <= 262_144);
        for line in phone.takes_the_report()["transcript"].as_array().unwrap() {
            let text = line["text"].as_str().unwrap();
            assert!(text.len() <= 16_384 && ids.insert(line["line_id"].to_string()));
            whole.push_str(text);
        }
    }
    assert_eq!(whole, long);
    assert!(phone.asked(TOOL).is_some());
}

#[test]
fn a_computer_that_takes_no_reports_ends_the_call() {
    for refusal in [
        refused("unknown_call", &json!(null)),
        refused(
            "invalid_params",
            &json!({ "class": "permanent", "field": "seq" }),
        ),
    ] {
        let mut phone = Phone::runs_with_google();
        phone.google(&usage(1));
        phone.after(10 * SECOND);
        phone.answers(REPORT, refusal);
        assert_eq!(phone.over(), (Why::ComputerForgot, true));
    }
    let mut phone = Phone::runs_with_google();
    phone.google(&usage(1));
    phone.after(10 * SECOND);
    phone.answers(REPORT, refused("busy", &json!({ "class": "transient" })));
    assert!(phone.goes_on());
}

// ---- The end ----

#[test]
fn google_is_asked_for_its_last_count() {
    let mut phone = Phone::runs_with_google();
    phone.google(&usage(1));
    phone.google(
        &json!({ "event_type": "output.transcript.start", "transcript_id": "a", "source": "user" }),
    );
    phone.google(&json!({
        "event_type": "output.transcript.delta", "transcript_id": "a", "transcription_type": "final", "text": "Bye.",
    }));
    phone.google(
        &json!({ "event_type": "output.transcript.start", "transcript_id": "b", "source": "user" }),
    );
    let actions = phone.does(Event::HangUp(CALL));
    assert_eq!(
        actions[..2],
        [Action::Gate(Gate::SHUT), Action::Farewell(CALL)]
    );
    assert!(!actions.contains(&Action::HangUp(CALL)));
    assert_eq!(phone.over(), (Why::HungUp, true));
    assert_eq!(
        phone.told[0].1,
        json!({ "event_type": "interaction.complete" })
    );
    assert_eq!(phone.asked(END), None);
    assert_eq!(phone.calls.owes().into_iter().collect::<Vec<_>>(), [MAC]);

    phone.google(&json!({ "event_type": "output.transcript.stop", "transcript_id": "a" }));
    // Nobody has heard this any more.
    phone.line("c", "model", "Goodbye!");
    let last =
        json!({ "event_type": "interaction.completed", "usage": { "total_input_tokens": 9 } });
    let actions = phone.google(&last);
    assert_eq!(actions[0], Action::HangUp(CALL));
    let end = params(&phone.request(END));
    assert_eq!(
        end,
        json!({ "call_id": CALL.id(), "final": { "reports": [{
            "seq": 1, "said": [], "usage": [usage(1), last],
            "transcript": [{ "line_id": "line-1", "speaker": "person", "text": "Bye." }],
        }]}})
    );
    phone.answers(END, Outcome::Unknown);
    phone.after(2 * SECOND);
    assert_eq!(params(&phone.request(END)), end, "the same again");
    phone.answers(END, ended(CALL));
    assert!(phone.lines.is_empty() && phone.calls.owes().is_empty());
}

#[test]
fn the_last_count_is_waited_for_three_seconds_at_most() {
    let mut phone = Phone::runs_with_google();
    phone.google(&usage(1));
    phone.does(Event::HangUp(CALL));
    assert_eq!(phone.after(3 * SECOND - 1), []);
    let actions = phone.after(1);
    assert_eq!(actions[0], Action::HangUp(CALL));
    assert_eq!(params(&phone.request(END))["final"]["reports"][0]["seq"], 1);

    // Not when Google is gone, and not longer than the pass.
    let mut phone = Phone::runs_with_google();
    let actions = phone.google(&json!({ "event_type": "interaction.cancelled" }));
    assert_eq!(
        actions[..2],
        [Action::Gate(Gate::SHUT), Action::HangUp(CALL)]
    );
    assert_eq!(phone.over(), (Why::ProviderLost, true));
    let mut phone = Phone::runs_with_google();
    phone.does(Event::Heard(CALL, phone_call::Side::Person));
    phone.after(58 * SECOND);
    phone.does(Event::HangUp(CALL));
    let actions = phone.after(2 * SECOND);
    assert_eq!(actions[0], Action::HangUp(CALL));
    // The computer has closed its count by then.
    assert_eq!(params(&phone.request(END)), json!({ "call_id": CALL.id() }));

    // Nobody listens on a connection that is just being made.
    let mut phone = Phone::runs_with_google();
    phone.does(Event::Lost(CALL));
    assert!(
        phone
            .does(Event::HangUp(CALL))
            .contains(&Action::HangUp(CALL))
    );
}

#[test]
fn a_new_call_does_not_wait_for_the_last_count_of_the_old_one() {
    let mut phone = Phone::runs_with_google();
    phone.google(&usage(1));
    phone.does(Event::HangUp(CALL));
    let next = CallNumber(2);
    let call = |call| Event::Call {
        call,
        computer: MAC,
        fonso: FONSO.to_owned(),
        language: None,
    };
    assert_eq!(phone.does(call(CALL)), [], "that one is over");
    let actions = phone.does(call(next));
    assert_eq!(actions[0], Action::HangUp(CALL));
    assert!(phone.asked("route.select").is_some());
    assert_eq!(
        params(&phone.request(END))["final"]["reports"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(phone.goes_on());
}

#[test]
fn the_end_goes_without_reports_when_the_pass_is_over() {
    let mut phone = Phone::runs_with_google();
    phone.google(&usage(1));
    phone.does(Event::SessionDown(MAC));
    phone.does(Event::HangUp(CALL));
    phone.after(MINUTE);
    phone.does(Event::SessionUp(MAC));
    assert_eq!(params(&phone.request(END)), json!({ "call_id": CALL.id() }));
    assert_eq!(
        phone.lines[&CALL].content, "{}",
        "nothing of it was ever written"
    );

    // A report that the computer can't read mustn't keep the call open.
    let mut phone = Phone::runs_with_google();
    phone.google(&usage(1));
    phone.does(Event::HangUp(CALL));
    phone.after(3 * SECOND);
    phone.answers(
        END,
        refused(
            "invalid_params",
            &json!({ "class": "permanent", "field": "final" }),
        ),
    );
    assert_eq!(params(&phone.request(END)), json!({ "call_id": CALL.id() }));
}

#[test]
fn reports_that_do_not_fit_into_the_end_go_first() {
    let mut phone = Phone::runs_with_google();
    // The computer takes nothing, and 70 full reports wait.
    for tokens in 0..70 * 64 {
        phone.google(&usage(tokens));
    }
    phone.does(Event::HangUp(CALL));
    phone.after(3 * SECOND);
    for number in 1..=6 {
        assert_eq!(phone.asked(END), None, "{number}");
        assert_eq!(phone.takes_the_report()["seq"], number);
    }
    let end = params(&phone.request(END));
    let reports = end["final"]["reports"].as_array().unwrap();
    assert_eq!((reports.len(), &reports[0]["seq"]), (64, &json!(7)));
    assert_eq!(phone.asked(REPORT), None);
}

#[test]
fn the_computer_ends_the_call_and_google_hears_of_it() {
    let mut phone = Phone::runs_with_google();
    let failure = json!({ "type": "ended", "failure": { "code": "spend_limit_reached", "detail": { "card_id": "c" } } });
    let actions = phone.does(Event::Watched(
        phone.watch.unwrap(),
        watch_says(CALL, &failure),
    ));
    assert!(actions.contains(&Action::Farewell(CALL)));
    assert_eq!(
        phone.over(),
        (
            Why::SpendLimit {
                card: Some("c".into())
            },
            true
        )
    );
    phone.after(3 * SECOND);
    phone.answers(END, ended(CALL));
    assert!(phone.lines.is_empty());

    // A computer that isn't paired any more hears of nothing.
    let mut phone = Phone::runs_with_google();
    phone.does(Event::Unpaired(MAC));
    assert!(phone.lines.is_empty() && phone.calls.owes().is_empty());
    assert!(phone.after(3 * SECOND).contains(&Action::HangUp(CALL)));
    assert_eq!(phone.asked(END), None);
}

// ---- Around it ----

#[test]
fn a_message_that_counts_for_nothing_is_only_noted() {
    let mut phone = Phone::runs_with_google();
    let error = json!({ "event_type": "error", "error": { "message": SECRET } });
    assert_eq!(phone.google(&error), [Action::Note(Note::GoogleError)]);
    let other = json!({ "event_type": "usage_update", "interaction_id": "another", "usage": {} });
    assert_eq!(
        phone.google(&other),
        [Action::Note(Note::AnotherInteraction)]
    );
    for text in ["", "{", "[]", "null", "{}", r#"{"event_type":7}"#] {
        let actions = phone.does(Event::Provider(CALL, Message(text.into())));
        assert_eq!(actions, [Action::Note(Note::Unreadable)], "{text}");
    }
    assert!(phone.goes_on() && phone.is_open().0);
    phone.after(20 * SECOND);
    assert_eq!(phone.asked(REPORT), None);
}

#[test]
fn a_connection_of_another_call_does_not_count() {
    let mut phone = Phone::asks_for_google();
    phone.gets_a_pass();
    phone.does(Event::Closed(phone.close.unwrap()));
    phone.does(Event::Offer(CALL, Some(offer())));
    phone.does(Event::Posted(
        phone.post.as_ref().unwrap().0,
        Some(google_answer()),
    ));
    phone.google(&json!({ "event_type": "interaction.connected", "interaction_id": "another" }));
    assert_eq!(phone.asked(STARTED), None);
    phone.does(Event::Provider(CALL, connected()));
    assert!(phone.asked(STARTED).is_some());
}

#[test]
fn the_page_shows_what_was_said_last() {
    let mut phone = Phone::runs_with_google();
    let delta = |phone: &mut Phone, id: &str, kind: &str, text: &str| {
        phone.google(&json!({
            "event_type": "output.transcript.delta", "transcript_id": id, "transcription_type": kind, "text": text,
        }));
        let said = phone.page().said.map(|said| (said.side, said.text));
        said.expect("somebody has spoken")
    };
    let start = |id: &str, source: &str| json!({ "event_type": "output.transcript.start", "transcript_id": id, "source": source });
    phone.google(&start("a", "user"));
    use phone_call::Side::{Fonso, Person};
    assert_eq!(
        delta(&mut phone, "a", "interim", "Is"),
        (Person, "Is".to_owned())
    );
    assert_eq!(
        delta(&mut phone, "a", "interim", "Is the"),
        (Person, "Is the".to_owned())
    );
    assert_eq!(
        delta(&mut phone, "a", "final", "Is there "),
        (Person, "Is there ".to_owned())
    );
    assert_eq!(
        delta(&mut phone, "a", "interim", "br"),
        (Person, "Is there br".to_owned())
    );
    phone.google(&start("b", "model"));
    assert_eq!(
        delta(&mut phone, "b", "final", "Yes."),
        (Fonso, "Yes.".to_owned())
    );
    // The older line doesn't come back over the newer one.
    assert_eq!(
        delta(&mut phone, "a", "final", "bread?"),
        (Fonso, "Yes.".to_owned())
    );
}

#[test]
fn a_long_call_goes_on_and_on() {
    let mut phone = Phone::runs_with_google();
    for minute in 0..20 {
        phone.line(&format!("t{minute}"), "model", SECRET);
        phone.goes_well(50 * SECOND);
        phone.takes_the_report();
        assert!(phone.goes_on() && phone.is_open().0, "{minute}");
    }
}

/// The channel had something to speak when the person hung up. The last report still names it.
#[test]
fn what_is_spoken_in_the_farewell_is_named() {
    let mut phone = Phone::runs_with_google();
    let say = watch_says(
        CALL,
        &json!({ "type": "say", "say_id": "s1", "text": "It's done." }),
    );
    phone.does(Event::Watched(phone.watch.unwrap(), say));
    phone.does(Event::HangUp(CALL));
    phone.takes_all();
    phone.after(3 * SECOND);
    let end = params(&phone.request(END));
    assert_eq!(end["final"]["reports"][0]["said"], json!(["s1"]));
}

/// A page that says why a call has ended waits for the person, and one that only says that it's over goes by itself.
#[test]
fn a_page_that_gives_a_reason_stays() {
    let stays = |failure: Value, causes: Value| {
        let mut phone = Phone::runs();
        let ended = json!({ "type": "ended", "failure": failure, "causes": causes });
        phone.does(Event::Watched(
            phone.watch.unwrap(),
            watch_says(CALL, &ended),
        ));
        let closes = phone.page().closes_by_itself;
        phone.after(MINUTE);
        assert_eq!(phone.calls.page().is_none(), closes);
        !closes
    };
    let limit = |detail| json!({ "code": "spend_limit_reached", "detail": detail });
    assert!(stays(limit(json!({ "card_id": "c" })), Value::Null));
    assert!(stays(limit(json!({ "scope": "overall" })), Value::Null));
    // Any other end says only that the computer has ended the call, unless it has a cause that the app has words for.
    let failed = || json!({ "code": "provider_failed" });
    let known = json!([{ "code": "key_spending_limit_reached", "group": "limit" }]);
    let newer = json!([{ "code": "from_a_newer_part", "group": "other" }]);
    assert!(stays(failed(), known));
    assert!(!stays(failed(), newer));
    assert!(!stays(failed(), Value::Null));

    // The reason can also come with the answer to the end, when the page is about to go.
    let mut phone = Phone::runs();
    phone.does(Event::Lost(CALL));
    assert!(phone.page().closes_by_itself && phone.page().can_try_again);
    let failure = json!({ "code": "spend_limit_reached", "detail": { "card_id": "c" } });
    phone.answers(
        END,
        body(&json!({ "call_id": CALL.id(), "status": "ended", "failure": failure })),
    );
    phone.after(MINUTE);
    assert_eq!(
        phone.over(),
        (
            Why::SpendLimit {
                card: Some("c".into())
            },
            true
        )
    );
    assert!(!phone.page().closes_by_itself);
}
