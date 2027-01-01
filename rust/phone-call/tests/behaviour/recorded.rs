//! What the owners of the services have recorded.
//!
//! This phone makes its own numbers for calls. So the recorded number is replaced in the answers by the phone's, and in the
//! requests the other way round. Nothing else is changed.

use std::collections::BTreeSet;
use std::path::PathBuf;

use phone_call::{
    Action, Answer, CallNumber, Doing, Event, Language, Message, Outcome, Sdp, State, Why,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::support::{CALL, FONSO, MAC, Phone, SECOND, granted, offer, params, started};

fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

fn sample(folder_name: &str, file: &str) -> Value {
    let path = folder(folder_name).join(format!("{file}.json"));
    let text = std::fs::read(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
    serde_json::from_slice(&text).expect("a sample is JSON")
}

fn live(file: &str) -> Value {
    sample("phone-gpt-live-v1", file)
}

fn with_our_number(value: &Value, theirs: &str) -> Vec<u8> {
    value.to_string().replace(theirs, &CALL.id()).into_bytes()
}

const THEIR_CALL: &str = "example-gpt-live-call";

/// What the driver would report for a recorded exchange.
fn outcome(sample: &Value) -> Outcome {
    let answer = &sample["answer"];
    Outcome::Ran(match sample["frame"].as_str() {
        Some("response") => Answer::Body(with_our_number(answer, THEIR_CALL)),
        Some("error") => Answer::Refused {
            code: answer["code"].as_str().unwrap().to_owned(),
            detail: Some(answer["detail"].to_string().into()),
        },
        frame => panic!("{frame:?} isn't the end of a call"),
    })
}

/// A phone that is about to ask for a token exactly as the sample does. Returns the question.
fn asks_like(sample: &Value, language: Option<Language>) -> (Phone, Value) {
    let their = &sample["request"]["params"];
    let fonso = their["agent_id"].as_str().unwrap();
    let mut phone = Phone::new();
    phone.does(Event::Call {
        call: CALL,
        computer: MAC,
        fonso: fonso.to_owned(),
        language,
    });
    phone.answers(
        "route.select",
        crate::support::body(&json!({
            "decision_id": their["decision_id"], "expires_at_ms": 5,
            "engine": { "model": their["model"], "module": "colliculus", "provider": "openai", "caller_local": false },
        })),
    );
    phone.does(Event::Ready(CALL));
    phone.answers("head_reader.grant", granted(CALL, fonso));
    let sdp = Sdp(their["offer_sdp"].as_str().unwrap().to_owned());
    phone.does(Event::Offer(CALL, Some(sdp)));
    phone.does(Event::LineStored(CALL));
    let request = phone.request("realtime.token");
    let mut ours = params(&request);
    ours["call_id"] = their["call_id"].clone();
    (phone, ours)
}

#[test]
fn the_files_are_those_of_their_owners() {
    for (name, has_readme) in [
        ("phone-gpt-live-v1", true),
        ("phone-gemini-live-v1", true),
        ("call-language-v1", true),
        ("head-reader-v3", false),
        ("spend-limit-v1.3", false),
    ] {
        let sums = std::fs::read_to_string(folder(name).join("SHA256SUMS")).unwrap();
        let mut listed = BTreeSet::from(["SHA256SUMS".to_owned()]);
        for line in sums.lines() {
            let (sum, file) = line.split_once("  ").unwrap();
            let bytes = std::fs::read(folder(name).join(file)).unwrap();
            assert_eq!(
                format!("{:x}", Sha256::digest(&bytes)),
                sum,
                "{name}/{file}"
            );
            listed.insert(file.to_owned());
        }
        if !has_readme {
            listed.insert("README.md".to_owned());
        }
        let found = std::fs::read_dir(folder(name)).unwrap();
        let found: BTreeSet<String> = found
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(found, listed, "{name}");
    }
}

#[test]
fn the_token_is_asked_for_as_recorded_and_its_answer_connects() {
    let recorded = live("token_ok");
    let (mut phone, ours) = asks_like(&recorded, None);
    assert_eq!(ours, recorded["request"]["params"]);
    assert_eq!(phone.request("realtime.token").service, "colliculus");

    let first = phone.request("realtime.token");
    phone.answers("realtime.token", Outcome::Unknown);
    phone.after(SECOND);
    assert_eq!(phone.request("realtime.token"), first, "the same once more");
    // An equal repeat brings the recorded answer.
    let repeated = live("token_repeat_same_offer");
    assert_eq!(repeated["request"], recorded["request"]);
    let actions = phone.answers("realtime.token", outcome(&repeated));
    let sdp = recorded["answer"]["result"]["answer_sdp"].as_str().unwrap();
    assert!(actions.contains(&Action::Connect(CALL, Sdp(sdp.to_owned()))));
    // This answer has no line for a picture.
    phone.does(Event::Provider(CALL, started()));
    assert_eq!(phone.page().camera, phone_call::CameraPage::NotOffered);
}

#[test]
fn a_refused_token_ends_the_call_and_still_gets_an_end() {
    for (file, why) in [
        ("token_offer_changed", Why::CouldNotStart),
        ("token_offer_invalid", Why::CouldNotStart),
        ("token_protocol_unsupported", Why::NotNow),
    ] {
        let mut phone = Phone::asks();
        phone.answers("realtime.token", outcome(&live(file)));
        assert_eq!(phone.over(), (why, false), "{file}");
        assert!(phone.asked("realtime.call_ended").is_some(), "{file}");
    }
}

#[test]
fn recorded_causes_do_not_change_a_refused_call() {
    let sums = std::fs::read_to_string(folder("cause-refusals-v1").join("SHA256SUMS")).unwrap();
    let mut pairs = 0;
    for line in sums.lines() {
        let (sum, path) = line.split_once("  ").unwrap();
        let bytes = std::fs::read(folder("cause-refusals-v1").join(path)).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(&bytes)), sum, "{path}");
        let Some(file) = path.strip_prefix("after/") else {
            continue;
        };
        let before: Value = serde_json::from_slice(
            &std::fs::read(folder("cause-refusals-v1/before").join(file)).unwrap(),
        )
        .unwrap();
        let after: Value = serde_json::from_slice(&bytes).unwrap();
        assert!(after["answer"]["detail"]["causes"].is_array(), "{file}");
        let google = file.starts_with("phone-gemini");
        let operation = after["request"]["method"].as_str().unwrap();
        let run = |sample: &Value| {
            let mut phone = match operation {
                "realtime.token" if google => asks_google(),
                "realtime.token" => Phone::asks(),
                _ => Phone::runs(),
            };
            let answer = outcome(sample);
            let actions = match operation {
                "realtime.call_started" => {
                    // This protocol doesn't report starts, so it has no page transition to refuse.
                    assert!(phone.asked(operation).is_none());
                    Vec::new()
                }
                "realtime.call_ended" => {
                    phone.does(Event::HangUp(CALL));
                    phone.answers(operation, answer)
                }
                "realtime.token" => phone.answers(operation, answer),
                _ => panic!("{operation}"),
            };
            (phone.page(), actions)
        };
        let (mut page, actions) = run(&after);
        assert_eq!(
            page.causes.take().is_some(),
            operation == "realtime.token" && matches!(page.state, State::Over { .. }),
            "{file}"
        );
        assert_eq!(run(&before), (page, actions), "{file}");
        pairs += 1;
    }
    assert_eq!(pairs, 6);
}

#[test]
fn an_offer_that_the_computer_would_refuse_is_never_sent() {
    let recorded = live("token_offer_invalid");
    let sdp = recorded["request"]["params"]["offer_sdp"].as_str().unwrap();
    let mut phone = Phone::prepares();
    phone.does(Event::Offer(CALL, Some(Sdp(sdp.to_owned()))));
    assert_eq!(phone.over(), (Why::CouldNotStart, false));
    assert_eq!(phone.asked("realtime.token"), None);
}

/// The computer notes the beginning of such a call itself and refuses the phone's word about it.
#[test]
fn this_kind_of_call_never_says_that_it_has_started() {
    let recorded = live("call_started_refused");
    assert_eq!(recorded["answer"]["code"], "token_call_mismatch");
    let mut phone = Phone::runs();
    let started = |phone: &Phone| phone.asked("realtime.call_started");
    assert_eq!(started(&phone), None);
    phone.does(Event::HangUp(CALL));
    assert_eq!(started(&phone), None);
}

#[test]
fn the_end_is_reported_as_recorded() {
    let recorded = live("call_ended_with_video");
    let video = recorded["request"]["params"]["video_ms"].as_i64().unwrap();
    let mut phone = Phone::runs();
    phone.does(Event::Camera(CALL, true));
    phone.does(Event::CameraOn(phone.camera.unwrap()));
    phone.after(video);
    phone.does(Event::Camera(CALL, false));
    phone.does(Event::HangUp(CALL));
    let mut ours = params(&phone.request("realtime.call_ended"));
    ours["call_id"] = json!(THEIR_CALL);
    assert_eq!(ours, recorded["request"]["params"]);
    phone.answers("realtime.call_ended", outcome(&recorded));
    assert!(phone.lines.is_empty() && phone.calls.owes().is_empty());
}

#[test]
fn without_a_known_time_of_the_camera_the_end_names_none() {
    let recorded = live("call_ended_no_video");
    let line = Phone::asks().lines[&CALL].clone();
    let mut phone = Phone::with(&[line]);
    phone.does(Event::SessionUp(MAC));
    let mut ours = params(&phone.request("realtime.call_ended"));
    ours["call_id"] = json!(THEIR_CALL);
    assert_eq!(ours, recorded["request"]["params"]);
    phone.answers("realtime.call_ended", outcome(&recorded));
    assert!(phone.lines.is_empty());
}

/// The refusal has ended nothing, so the end goes once more without what was wrong.
#[test]
fn a_refused_time_of_the_camera_is_left_out() {
    let mut phone = Phone::runs();
    phone.does(Event::HangUp(CALL));
    let refusal = outcome(&live("call_ended_video_other_protocol"));
    phone.answers("realtime.call_ended", refusal.clone());
    let again = params(&phone.request("realtime.call_ended"));
    assert_eq!(again, json!({ "call_id": CALL.id() }));
    assert_eq!(phone.lines[&CALL].content, "{}", "a start repeats this one");
    // A computer that refuses that one, too, will never take any.
    phone.answers("realtime.call_ended", refusal);
    assert!(phone.lines.is_empty() && phone.out.is_empty());
}

#[test]
fn the_watch_says_what_was_recorded() {
    let message = |file: &str| {
        let recorded = live(file);
        assert_eq!(recorded["request"]["method"], "realtime.watch");
        Message(with_our_number(&recorded["answer"], THEIR_CALL))
    };
    let mut phone = Phone::joins();
    let watch = phone
        .watch
        .expect("it's open as soon as the token is there");
    phone.does(Event::Watched(watch, message("watch_started")));
    // Only the provider says when it begins.
    assert_eq!(phone.page().state, State::Connecting);
    phone.does(Event::Provider(CALL, started()));
    phone.does(Event::Watched(watch, message("watch_tool_call_ask")));
    assert_eq!(phone.page().doing, Some(Doing::LookingUp));
    phone.does(Event::Watched(watch, message("watch_started")));
    assert_eq!(phone.page().doing, Some(Doing::LookingUp));
    let actions = phone.does(Event::Watched(watch, message("watch_ended")));
    assert!(actions.contains(&Action::HangUp(CALL)));
    assert_eq!(phone.over(), (Why::ComputerEnded, true));
    assert!(phone.asked("realtime.call_ended").is_some());
}

#[test]
fn a_paid_call_can_be_refused_or_end_without_a_spending_check() {
    for (suffix, unsettled) in [("not-checked", false), ("unsettled", true)] {
        let why = Why::SpendingNotChecked { unsettled };
        let key = sample("spend-limit-v1.3", &format!("call-key-{suffix}"));
        let (mut phone, _) = asks_like(&key, None);
        phone.answers("realtime.token", outcome(&key));
        assert_eq!(phone.over(), (why.clone(), false));
        assert!(phone.page().can_try_again && !phone.page().closes_by_itself);

        let ended = sample("spend-limit-v1.3", &format!("call-ended-{suffix}"));
        let mut phone = Phone::runs();
        let watch = phone.watch.unwrap();
        let their_call = ended["event"]["call_id"].as_str().unwrap();
        let event = Message(with_our_number(&ended["event"], their_call));
        let actions = phone.does(Event::Watched(watch, event));
        assert!(actions.contains(&Action::HangUp(CALL)));
        assert_eq!(phone.over(), (why.clone(), true));
        assert!(phone.page().can_try_again && !phone.page().closes_by_itself);

        // The same reason can arrive only in the answer to ending a call, for instance when the watch was lost.
        let answer = Answer::Body(with_our_number(&ended["ended_answer"], their_call));
        let mut phone = Phone::runs();
        phone.does(Event::SoundFailed(CALL));
        phone.answers("realtime.call_ended", Outcome::Ran(answer));
        assert_eq!(phone.over(), (why, true));
        assert!(phone.page().can_try_again);
    }
}

#[test]
fn a_paid_call_that_reaches_a_limit_is_still_distinct() {
    let key = sample("spend-limit-v1.3", "call-key-refused");
    let (mut phone, _) = asks_like(&key, None);
    phone.answers("realtime.token", outcome(&key));
    assert_eq!(phone.over(), (Why::SpendLimit { card: None }, false));

    let ended = sample("spend-limit-v1.3", "call-ended");
    let mut phone = Phone::runs();
    let event = &ended["event"];
    let message = Message(with_our_number(event, event["call_id"].as_str().unwrap()));
    phone.does(Event::Watched(phone.watch.unwrap(), message));
    assert_eq!(
        phone.over(),
        (
            Why::SpendLimit {
                card: Some("example-card".into())
            },
            true
        )
    );
}

fn lease(file: &str) -> (Value, Outcome) {
    let recorded = sample("head-reader-v3", file);
    let request = recorded["request"].clone();
    let theirs = request["params"]["call_id"].as_str().unwrap().to_owned();
    let reply = &recorded["reply"];
    let answer = match reply.get("error") {
        Some(error) => Answer::Refused {
            code: error["code"].as_str().unwrap().to_owned(),
            detail: Some(error["detail"].to_string().into()),
        },
        None => Answer::Body(with_our_number(reply, &theirs)),
    };
    (request, Outcome::Ran(answer))
}

#[test]
fn the_permission_is_asked_for_renewed_and_given_back_as_recorded() {
    let theirs = |phone: &Phone, operation: &str, call: &Value| {
        let request = phone.request(operation);
        assert_eq!(request.service, "prefrontal");
        let mut ours = params(&request);
        ours["call_id"] = call["params"]["call_id"].clone();
        json!({ "method": operation, "params": ours })
    };
    for first in ["call-grant", "call-replace"] {
        let (request, answer) = lease(first);
        let mut phone = Phone::new();
        phone.does(Event::Call {
            call: CALL,
            computer: MAC,
            fonso: "head-reader-test".to_owned(),
            language: None,
        });
        phone.answers("route.select", crate::support::selected());
        phone.does(Event::Ready(CALL));
        assert_eq!(theirs(&phone, "head_reader.grant", &request), request);
        phone.answers("head_reader.grant", answer);
        let actions = phone.does(Event::Offer(CALL, Some(offer())));
        assert!(
            matches!(actions[..], [Action::StoreLine(_)]),
            "{first}: {actions:?}"
        );

        phone.does(Event::LineStored(CALL));
        phone.answers("realtime.token", crate::support::token());
        phone.does(Event::Provider(CALL, started()));
        phone.after(59 * SECOND);
        phone.does(Event::Provider(CALL, crate::support::words(true, "x")));
        phone.after(SECOND);
        let (request, answer) = lease("call-renew");
        assert_eq!(theirs(&phone, "head_reader.grant", &request), request);
        phone.answers("head_reader.grant", answer);
        phone.after(50 * SECOND);
        assert!(phone.goes_on(), "the old one would be over");
        phone.does(Event::Provider(CALL, crate::support::words(true, "x")));
        phone.after(10 * SECOND);
        phone.answers("head_reader.grant", lease("refused-call-renew").1);
        assert_eq!(phone.over(), (Why::PermissionOver, true));
    }
    for end in [
        "call-module-end-current",
        "call-module-end-replaced",
        "call-module-end-expired",
    ] {
        let (request, answer) = lease(end);
        let mut phone = Phone::new();
        phone.does(Event::Call {
            call: CALL,
            computer: MAC,
            fonso: "head-reader-test".to_owned(),
            language: None,
        });
        phone.answers("route.select", crate::support::selected());
        phone.does(Event::Ready(CALL));
        phone.answers("head_reader.grant", lease("call-grant").1);
        phone.does(Event::HangUp(CALL));
        assert_eq!(theirs(&phone, "head_reader.end", &request), request);
        phone.answers("head_reader.end", answer);
        phone.after(30 * SECOND);
        assert_eq!(phone.asked("head_reader.end"), None, "{end}");
        assert!(phone.calls.owes().is_empty(), "{end}");
    }
}

/// The list isn't read by this app. But its rows are the same leases, and one that has ended is no permission.
#[test]
fn a_permission_that_has_ended_is_none() {
    let recorded = sample("head-reader-v3", "call-list");
    for row in recorded["reply"]["result"]["leases"].as_array().unwrap() {
        let theirs = row["call_id"].as_str().unwrap();
        let mut phone = Phone::new();
        phone.does(Event::Call {
            call: CALL,
            computer: MAC,
            fonso: "head-reader-test".to_owned(),
            language: None,
        });
        phone.answers("route.select", crate::support::selected());
        phone.does(Event::Ready(CALL));
        let answer = with_our_number(&json!({ "result": { "lease": row } }), theirs);
        phone.answers("head_reader.grant", Outcome::Ran(Answer::Body(answer)));
        let actions = phone.does(Event::Offer(CALL, Some(offer())));
        assert_eq!(actions, [], "nothing begins with it");
    }
}

#[test]
fn the_number_of_a_call_is_one_that_every_service_takes() {
    let id = CallNumber(u128::MAX).id();
    assert!(id.len() <= 128 && id.bytes().all(|byte| (b'!'..=b'~').contains(&byte)));
    assert_ne!(CallNumber(1).id(), CallNumber(16).id());
    assert!(!CALL.id().contains(FONSO));
}

// ---- A call with Google's voices ----

const THEIR_GOOGLE_CALL: &str = "example-gemini-call";

fn gemini(file: &str) -> Value {
    sample("phone-gemini-live-v1", file)
}

fn google_outcome(sample: &Value) -> Outcome {
    let answer = &sample["answer"];
    Outcome::Ran(match sample["frame"].as_str() {
        Some("response") => Answer::Body(with_our_number(answer, THEIR_GOOGLE_CALL)),
        Some("error") => Answer::Refused {
            code: answer["code"].as_str().unwrap().to_owned(),
            detail: Some(answer["detail"].to_string().into()),
        },
        frame => panic!("{frame:?} isn't the end of a call"),
    })
}

fn google_event(file: &str) -> Message {
    Message(with_our_number(&gemini(file)["answer"], THEIR_GOOGLE_CALL))
}

/// Whether the phone asks for this just as it was recorded.
#[track_caller]
fn asks_as_recorded(phone: &Phone, recorded: &Value) {
    let method = recorded["request"]["method"].as_str().unwrap();
    let mut ours = params(&phone.request(method));
    ours["call_id"] = json!(THEIR_GOOGLE_CALL);
    assert_eq!(ours, recorded["request"]["params"]);
}

/// A phone that is about to ask for a pass as this sample does.
fn asks_google_like(token: &str) -> Phone {
    asks_google_for(&gemini(token), None)
}

fn asks_google_for(recorded: &Value, language: Option<Language>) -> Phone {
    let their = &recorded["request"]["params"];
    let fonso = their["agent_id"].as_str().unwrap();
    let mut phone = Phone::new();
    phone.does(Event::CarriesGoogle(MAC, true));
    // The recorded pass ends when the computer's clock shows a minute.
    phone.does(Event::Clock(MAC, -phone.now.steady));
    phone.does(Event::Call {
        call: CALL,
        computer: MAC,
        fonso: fonso.to_owned(),
        language,
    });
    phone.answers(
        "route.select",
        crate::support::body(&json!({
            "decision_id": their["decision_id"], "expires_at_ms": 5,
            "engine": { "model": their["model"], "module": "colliculus", "provider": "google" },
        })),
    );
    phone.does(Event::Ready(CALL));
    phone.answers("head_reader.grant", granted(CALL, fonso));
    phone.does(Event::LineStored(CALL));
    phone
}

fn asks_google() -> Phone {
    asks_google_like("token_ok")
}

fn runs_google() -> Phone {
    runs_google_like("token_ok")
}

/// Up to a call that runs, by the recorded answers.
fn runs_google_like(token: &str) -> Phone {
    let mut phone = asks_google_like(token);
    phone.answers("realtime.token", google_outcome(&gemini(token)));
    phone.does(Event::Closed(phone.close.unwrap()));
    phone.does(Event::Offer(CALL, Some(offer())));
    let (post, _) = phone.post.clone().unwrap();
    phone.does(Event::Posted(post, Some(crate::support::google_answer())));
    phone.google(&json!({ "event_type": "interaction.connected" }));
    let recorded = gemini("call_started_ok");
    asks_as_recorded(&phone, &recorded);
    phone.answers("realtime.call_started", google_outcome(&recorded));
    assert!(matches!(phone.page().state, State::Running { .. }));
    phone
}

#[test]
fn a_call_with_google_begins_as_recorded() {
    let recorded = gemini("token_ok");
    let phone = asks_google();
    asks_as_recorded(&phone, &recorded);
    let phone = runs_google();
    let address = recorded["answer"]["result"]["connect_url"]
        .as_str()
        .unwrap();
    assert_eq!(phone.post.unwrap().1.0, address);
}

#[test]
fn call_language_tokens_match_the_recorded_requests_and_read_the_answers() {
    let language = || Some(Language::from_locale("tr-TR").unwrap());
    let openai = sample("call-language-v1", "openai_live-token_languages_ok");
    let (mut phone, ours) = asks_like(&openai, language());
    let request = phone.request("realtime.token");
    assert_eq!(request.service, "colliculus");
    assert_eq!(
        json!({"method": request.operation, "params": ours}),
        openai["request"]
    );
    let actions = phone.answers("realtime.token", outcome(&openai));
    let sdp = openai["answer"]["result"]["answer_sdp"].as_str().unwrap();
    assert!(actions.contains(&Action::Connect(CALL, Sdp(sdp.to_owned()))));

    let google = sample("call-language-v1", "gemini_live-token_languages_ok");
    let mut phone = asks_google_for(&google, language());
    let request = phone.request("realtime.token");
    assert_eq!(request.service, "colliculus");
    let mut ours = params(&request);
    ours["call_id"] = json!(THEIR_GOOGLE_CALL);
    assert_eq!(
        json!({"method": request.operation, "params": ours}),
        google["request"]
    );
    phone.answers("realtime.token", google_outcome(&google));
    phone.does(Event::Closed(phone.close.unwrap()));
    phone.does(Event::Offer(CALL, Some(offer())));
    let url = google["answer"]["result"]["connect_url"].as_str().unwrap();
    assert_eq!(phone.post.unwrap().1.0, url);
}

#[test]
fn a_refused_pass_is_read_as_recorded() {
    // Both name the kind that this app has just asked for.
    for file in ["token_protocol_unsupported", "token_protocols_omitted"] {
        let mut phone = asks_google();
        phone.answers("realtime.token", google_outcome(&gemini(file)));
        assert_eq!(phone.over(), (Why::NotNow, false), "{file}");
        // Asked for as the other kind first, it helps, with a new choice that names the provider of this kind.
        let mut phone = Phone::asks();
        phone.does(Event::CarriesGoogle(MAC, true));
        phone.answers("realtime.token", google_outcome(&gemini(file)));
        phone.answers("route.select", crate::support::google_selected());
        phone.does(Event::LineStored(CALL));
        let again = params(&phone.request("realtime.token"));
        assert_eq!(again["protocols"], json!(["gemini_live"]), "{file}");
    }
    // The computer's side of the call is over, whether or not it had begun here.
    let lapsed = gemini("token_admission_lapsed");
    let mut phone = asks_google();
    asks_as_recorded(&phone, &lapsed);
    phone.answers("realtime.token", google_outcome(&lapsed));
    assert_eq!(phone.over(), (Why::CouldNotStart, false));
    let mut phone = runs_google();
    phone.after(30 * SECOND);
    asks_as_recorded(&phone, &lapsed);
    phone.answers("realtime.token", google_outcome(&lapsed));
    assert_eq!(phone.over(), (Why::PermissionOver, true));
}

#[test]
fn questions_are_asked_and_answered_as_recorded() {
    for file in [
        "tool_call_ask_answered",
        "tool_call_ask_timeout",
        "tool_call_hand_off_delivery_failed",
        "tool_call_hand_off_empty",
        "tool_call_hand_off_passed",
        "tool_call_hand_off_timeout",
        "tool_call_unknown",
    ] {
        let mut recorded = gemini(file);
        let their = recorded["request"]["params"].clone();
        // Nothing is sent when the 15 seconds are over. The samples about that differ only in their time.
        recorded["request"]["params"]["elapsed_ms"] = json!(0);
        let mut phone = runs_google();
        phone.google(&json!({
            "event_type": "function_call", "call_id": their["tool_call_id"], "name": their["name"],
            "arguments": their["arguments"],
        }));
        asks_as_recorded(&phone, &recorded);
        phone.answers("realtime.tool_call", google_outcome(&recorded));
        let answer = &recorded["answer"]["result"];
        let told = &phone.told[0].1;
        assert_eq!(told["result"]["text"], answer["result"], "{file}");
        assert_eq!(told["is_error"], answer["is_error"], "{file}");

        // An answer without the envelope says the same.
        let mut phone = runs_google();
        phone.asks_the_phone("q", "ask");
        let bare = Outcome::Ran(Answer::Body(answer.to_string().into()));
        phone.answers("realtime.tool_call", bare);
        assert_eq!(
            phone.told[0].1["result"]["text"], answer["result"],
            "{file}"
        );
    }
}

/// Google's other model hears nothing during the call except answers to its own questions. So the computer never sends anything to
/// speak, and the voice asks for the Fonso's answers instead.
#[test]
fn a_call_with_duplex_goes_as_recorded() {
    let mut phone = asks_google_like("duplex_token_ok");
    asks_as_recorded(&phone, &gemini("duplex_token_ok"));
    phone = runs_google_like("duplex_token_ok");
    for file in [
        "duplex_tool_call_hand_off_passed",
        "duplex_tool_call_check_replies_no_answer",
        "duplex_tool_call_check_replies_answered",
    ] {
        let recorded = gemini(file);
        let their = &recorded["request"]["params"];
        phone.google(&json!({
            "event_type": "function_call", "call_id": their["tool_call_id"], "name": their["name"],
            "arguments": their["arguments"],
        }));
        asks_as_recorded(&phone, &recorded);
        // The computer counts what stands in a result as given out, so a lost result is asked for again under the same id.
        phone.answers("realtime.tool_call", Outcome::Unknown);
        phone.after(SECOND);
        let again = params(&phone.request("realtime.tool_call"));
        assert_eq!(again["tool_call_id"], their["tool_call_id"], "{file}");
        phone.answers("realtime.tool_call", google_outcome(&recorded));
        let answer = &recorded["answer"]["result"];
        let told = phone.takes_all();
        assert_eq!(told.len(), 1, "{file}: {told:?}");
        assert_eq!(told[0]["event_type"], "function_result", "{file}");
        assert_eq!(told[0]["result"]["text"], answer["result"], "{file}");
        assert_eq!(told[0]["is_error"], answer["is_error"], "{file}");
    }

    // This model's cost has seconds beside the tokens. One report has gone before, as in the recorded end.
    let recorded = gemini("duplex_call_ended_final");
    phone.google(&json!({ "event_type": "usage_update", "usage": { "total_audio_seconds": 9 } }));
    phone.after(10 * SECOND);
    let report = phone.takes_the_report();
    assert_eq!(report["usage"][0]["usage"]["total_audio_seconds"], 9);
    phone.does(Event::HangUp(CALL));
    phone.google(&recorded["request"]["params"]["final"]["reports"][0]["usage"][0]);
    asks_as_recorded(&phone, &recorded);
    phone.answers("realtime.call_ended", google_outcome(&recorded));
    assert!(phone.lines.is_empty());
}

#[test]
fn a_report_and_the_end_go_out_as_recorded() {
    let recorded = gemini("call_report_ack");
    let line = &recorded["request"]["params"]["transcript"][0];
    let mut phone = runs_google();
    phone.line("t", "user", line["text"].as_str().unwrap());
    phone.after(10 * SECOND);
    asks_as_recorded(&phone, &recorded);
    phone.answers("realtime.call_report", google_outcome(&recorded));
    phone.after(10 * SECOND);
    assert_eq!(phone.asked("realtime.call_report"), None, "it's taken");

    let usage =
        |recorded: &Value| recorded["request"]["params"]["final"]["reports"][0]["usage"][0].clone();
    let recorded = gemini("call_ended_final");
    phone.does(Event::HangUp(CALL));
    phone.google(&usage(&recorded));
    asks_as_recorded(&phone, &recorded);
    phone.answers("realtime.call_ended", google_outcome(&recorded));
    assert!(phone.lines.is_empty());

    // Google's last count doesn't come.
    let recorded = gemini("call_ended_incomplete");
    let mut phone = runs_google();
    phone.google(&usage(&recorded));
    phone.does(Event::HangUp(CALL));
    phone.after(3 * SECOND);
    asks_as_recorded(&phone, &recorded);
    phone.answers("realtime.call_ended", google_outcome(&recorded));
    assert!(phone.lines.is_empty());
}

#[test]
fn the_watch_of_a_call_with_google_says_what_was_recorded() {
    let mut phone = runs_google();
    let watch = phone.watch.unwrap();
    phone.does(Event::Watched(watch, google_event("watch_say")));
    let text = &gemini("watch_say")["answer"]["text"];
    assert_eq!(phone.told[0].1["content"][0]["text"], *text);

    for (file, why) in [
        ("watch_ended", Why::ComputerEnded),
        (
            "watch_ended_spend_limit_reached",
            Why::SpendLimit {
                card: Some("example-card".into()),
            },
        ),
    ] {
        let mut phone = runs_google();
        phone.does(Event::Watched(phone.watch.unwrap(), google_event(file)));
        assert_eq!(phone.over(), (why, true), "{file}");
    }
}

/// Google's own messages aren't recorded. See the README beside them.
#[test]
fn every_made_up_message_means_what_its_file_says() {
    let mut phone = Phone::runs_with_google();
    for row in sample("made-up", "google-says").as_array().unwrap() {
        let about = row.to_string();
        let mut all = phone.google(&row["message"]);
        match row["means"].as_str().unwrap() {
            // The connection stands already.
            "connected" | "nothing" => assert_eq!(all, [], "{about}"),
            "note" => assert!(matches!(all[..], [Action::Note(_)]), "{about}"),
            "cost" => {
                phone.after(10 * SECOND);
                assert_eq!(phone.takes_the_report()["usage"], json!([row["message"]]));
            }
            "line" => {
                phone.after(10 * SECOND);
                let report = phone.takes_the_report();
                let line = &report["transcript"][0];
                assert_eq!(line["speaker"], row["line"]["speaker"], "{about}");
                assert_eq!(line["text"], row["line"]["text"], "{about}");
            }
            "question" => {
                let asked = params(&phone.request("realtime.tool_call"));
                assert_eq!(asked["name"], row["name"]);
                assert_eq!(asked["arguments"], row["message"]["arguments"]);
                let answer = json!({ "is_error": false, "result": "Yes." });
                phone.answers("realtime.tool_call", crate::support::body(&answer));
                phone.takes_all();
            }
            "connects again" => {
                assert!(phone.page().is_connecting_again, "{about}");
                phone.gets_a_pass();
                phone.connects();
                assert!(!phone.page().is_connecting_again);
            }
            "over" => {
                all.retain(|action| *action == Action::HangUp(CALL));
                assert_eq!(all.len(), 1, "{about}");
                assert_eq!(phone.over(), (Why::ProviderLost, true));
                phone = Phone::runs_with_google();
            }
            other => panic!("{other}"),
        }
    }
}

#[test]
fn what_google_hears_is_what_its_file_says() {
    let hears = sample("made-up", "google-hears");
    let mut phone = Phone::runs_with_google();
    phone.asks_the_phone("q1", "ask");
    let answer = json!({ "is_error": false, "result": "The bread is ready." });
    phone.answers("realtime.tool_call", crate::support::body(&answer));
    let say = json!({ "type": "say", "say_id": "s", "text": "The bread is ready." });
    let say = crate::support::watch_says(CALL, &say);
    phone.does(Event::Watched(phone.watch.unwrap(), say));
    phone.does(Event::HangUp(CALL));
    let messages: Vec<Value> = hears
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["message"].clone())
        .collect();
    assert_eq!(phone.takes_all(), messages);
}
