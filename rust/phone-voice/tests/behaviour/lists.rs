//! The word list, and where speech may go.

use chat_outbox::Standing;
use phone_voice::{Event, Why};
use serde_json::{Value, json};

use crate::bench::{Bench, MINUTE, SECOND, engine, id, laptop, mila, studio, words};

const LIST: &str = "context.for_agent";

#[test]
fn it_is_kept_by_its_version_also_over_an_end_of_the_app() {
    let mut bench = Bench::new();
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.opens();
    let asked = bench.answers(LIST, words("v1", "remote_allowed", true));
    assert_eq!(asked, json!({ "agent_id": "mila", "purpose": "bias" }));
    bench.ends_and_starts(MINUTE);
    bench.does(Event::Computer(studio(), Standing::Here));
    assert!(!bench.is_out(LIST), "it's read when a chat opens");
    bench.opens();
    let unchanged = json!({ "unchanged": true, "version": "v1" });
    let asked = bench.answers(LIST, unchanged);
    assert_eq!(asked["if_version"], "v1");
    bench.says("r1", SECOND);
    let asked = bench.answers("route.select", engine("d1", false));
    assert_eq!(asked["requirements"]["bias"], true);
}

#[test]
fn the_microphone_never_waits_for_it_and_the_finished_recording_does() {
    let mut bench = Bench::new();
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.says("r1", SECOND);
    assert_eq!(bench.said, [LIST], "and nothing is uploaded before");
    bench.answers(LIST, words("v1", "remote_allowed", true));
    assert!(bench.is_out("route.select") && bench.is_out("media.upload_begin"));
}

#[test]
fn a_computer_that_does_not_give_it_has_a_code_of_its_own() {
    let mut bench = Bench::new();
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.says("r1", SECOND);
    bench.refuses(LIST, "unknown_agent", json!({ "class": "permanent" }));
    bench.has_failed(Why::WordListRefused);
    assert_eq!(bench.failure().code.as_deref(), Some("unknown_agent"));
    bench.does(Event::Use(id("r1")));
    bench.answers(LIST, words("v1", "remote_allowed", true));
    assert!(bench.is_out("media.upload_begin"));
}

#[test]
fn a_computer_that_does_not_answer_is_just_that() {
    let mut bench = Bench::new();
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.says("r1", SECOND);
    bench.loses(LIST);
    for _ in 0..5 {
        bench.waits(5 * SECOND);
        bench.loses(LIST);
    }
    assert!(bench.is_working());
    bench.waits(5 * SECOND);
    bench.has_failed(Why::NotAnswering);
}

#[test]
fn a_refused_list_leaves_the_one_that_is_there() {
    let mut bench = Bench::ready();
    bench.opens();
    bench.refuses(LIST, "unknown_agent", json!({}));
    bench.says("r1", SECOND);
    assert!(bench.is_out("media.upload_begin"));
}

#[test]
fn whatever_is_not_said_about_privacy_counts_as_the_strictest() {
    let privacies = [
        json!({}),
        json!({ "transcribe": {} }),
        json!({ "transcribe": { "media": "a word from later" } }),
        json!({ "transcribe": { "media": 1 } }),
        json!({ "realtime": { "media": "remote_allowed" } }),
        Value::Null,
    ];
    for privacy in privacies {
        let mut bench = Bench::new();
        bench.does(Event::Computer(studio(), Standing::Here));
        bench.opens();
        bench.answers(
            LIST,
            json!({ "version": "1", "terms": [], "privacy": privacy }),
        );
        bench.says("r1", SECOND);
        assert!(!bench.is_out("media.upload_begin"), "{privacy}");
        let asked = bench.answers("route.select", engine("d1", false));
        assert_eq!(asked["privacy"], "local_only", "{privacy}");
        // An engine somewhere else is none, whoever has chosen it.
        bench.has_failed(Why::StaysOnDevices);
        assert_eq!(bench.how_often("media.upload_begin"), 0);
    }
}

#[test]
fn an_engine_on_the_computer_gets_what_stays_on_the_devices() {
    let mut bench = Bench::ready();
    bench.opens();
    bench.answers(LIST, words("v2", "local_only", false));
    bench.says("r1", SECOND);
    let asked = bench.answers("route.select", engine("d1", true));
    // The words stay on the computer, too, so its engine can have them.
    assert_eq!(asked["requirements"]["bias"], true);
    bench.takes_the_file("u1");
    let asked = bench.answers("media.submit", json!({ "job_id": "j1" }));
    let terms = json!([{ "text": "Fusiform", "weight": 1.0 }]);
    assert_eq!(asked["input"]["bias"]["terms"], terms);
}

#[test]
fn a_foreign_transcription_engine_counts_as_no_route() {
    for (privacy, why) in [
        ("local_only", Why::StaysOnDevices),
        ("remote_allowed", Why::NoEngine),
    ] {
        let mut bench = Bench::ready();
        bench.opens();
        bench.answers(LIST, words("v2", privacy, false));
        bench.says("r1", SECOND);
        let asked = bench.answers("route.select", json!({
            "decision_id": "d1",
            "engine": {"module": "synapse", "provider": "local", "model": "parakeet-tdt-0.6b-v3", "local": true},
        }));
        assert_eq!(asked["privacy"], privacy);
        bench.has_failed(why);
        if privacy == "local_only" {
            assert_eq!(bench.how_often("media.upload_begin"), 0);
        } else {
            // With remote speech allowed the upload can already be in flight, but nothing else is sent.
            bench.answers("media.upload_begin", json!({"upload_id": "u1"}));
        }
        assert!(!bench.is_out("media.upload_append"));
        assert_eq!(bench.how_often("media.submit"), 0);
    }
}

#[test]
fn a_voice_route_without_a_module_still_works() {
    let mut bench = Bench::ready();
    bench.opens();
    bench.answers(LIST, words("v2", "local_only", false));
    bench.says("r1", SECOND);
    assert!(!bench.is_out("media.upload_begin"));
    let mut selected = engine("d1", true);
    selected["engine"].as_object_mut().unwrap().remove("module");
    bench.answers("route.select", selected);
    bench.takes_the_file("u1");
    let job = bench.answers("media.submit", json!({"job_id": "j1"}));
    assert_eq!(job["decision_id"], "d1");
}

#[test]
fn words_that_may_not_leave_go_to_no_engine_elsewhere() {
    let mut bench = Bench::ready();
    bench.opens();
    bench.answers(LIST, words("v2", "remote_allowed", false));
    bench.says("r1", SECOND);
    let asked = bench.answers("route.select", engine("d1", false));
    assert_eq!(asked["requirements"].get("bias"), None);
    bench.takes_the_file("u1");
    let asked = bench.answers("media.submit", json!({ "job_id": "j1" }));
    assert_eq!(asked["input"].get("bias"), None);
}

#[test]
fn a_setting_that_gets_stricter_stops_the_upload() {
    let mut bench = Bench::ready();
    bench.says("r1", 3 * MINUTE);
    bench.answers("route.select", engine("d1", false));
    bench.answers("media.upload_begin", json!({ "upload_id": "u1" }));
    bench.opens();
    bench.answers(LIST, words("v2", "local_only", false));
    let call = bench.call("media.upload_append");
    let answer = chat_outbox::Outcome::Answered(json!({ "received": 131_072 }).to_string());
    bench.does(Event::Ended(call.number, answer));
    assert!(!bench.is_out("media.upload_append"));
    let detail = json!({ "reason": "no_available_model" });
    let asked = bench.refuses("route.select", "no_route", detail);
    assert_eq!(asked["privacy"], "local_only");
    bench.has_failed(Why::StaysOnDevices);
}

#[test]
fn a_setting_that_is_loosened_later_does_not_count_for_what_was_said_before() {
    let mut bench = Bench::ready();
    bench.opens();
    bench.answers(LIST, words("v2", "local_only", false));
    bench.says("r1", SECOND);
    let detail = json!({ "reason": "no_available_model" });
    bench.refuses("route.select", "no_route", detail);
    bench.does(Event::Use(id("r1")));
    bench.answers(LIST, words("v3", "remote_allowed", true));
    while bench.is_out("route.select") && bench.is_working() {
        let detail = json!({ "reason": "no_available_model" });
        let asked = bench.refuses("route.select", "no_route", detail);
        assert_eq!(asked["privacy"], "local_only");
    }
    bench.has_failed(Why::StaysOnDevices);
    assert_eq!(bench.how_often("media.upload_begin"), 0);
}

#[test]
fn routing_not_ready_retries_a_voice_route_without_starting_over() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    let mut sent = bench.call("route.select");
    // Made by hand, for waits that aren't recorded.
    for (delay, detail) in [
        (5_000, json!({"retryable": true, "retry_after_ms": 5_000})),
        (1_000, json!({"retryable": true, "retry_after_ms": -1})),
        (250, json!({"retryable": true, "retry_after_ms": 250})),
    ] {
        bench.does(Event::Ended(
            sent.number,
            chat_outbox::Outcome::Refused {
                code: "routing_not_ready".into(),
                detail: Some(detail.to_string()),
            },
        ));
        assert!(bench.is_working());
        bench.waits(delay - 1);
        assert!(!bench.is_out("route.select"));
        bench.waits(1);
        let next = bench.call("route.select");
        assert_ne!(sent.number, next.number);
        assert_eq!(sent.params, next.params);
        sent = next;
    }
    bench.does(Event::Ended(
        sent.number,
        chat_outbox::Outcome::Refused {
            code: "routing_not_ready".into(),
            detail: Some(json!({"retryable": true}).to_string()),
        },
    ));
    bench.has_failed(Why::Refused);
    assert!(bench.failure().offers().try_again);
    assert_eq!(bench.failure().code.as_deref(), Some("routing_not_ready"));
    bench.waits(10_000);
    assert_eq!(bench.how_often("route.select"), 4);
}

/// The recorded refusal, as it was before the service said its causes and as it is since.
#[test]
fn a_recorded_routing_that_isnt_ready_is_asked_again_with_and_without_causes() {
    for recorded in [
        include_str!("../../fixtures/route-open-causes-v1-preview/09-media-start.old.json"),
        include_str!("../../fixtures/route-open-causes-v1-preview/09-media-start.new.json"),
    ] {
        let refusal: Value = serde_json::from_str(recorded).expect("JSON");
        let mut bench = Bench::ready();
        bench.says("r1", SECOND);
        let sent = bench.call("route.select");
        bench.does(Event::Ended(
            sent.number,
            chat_outbox::Outcome::Refused {
                code: refusal["code"].as_str().expect("a code").into(),
                detail: Some(refusal["detail"].to_string()),
            },
        ));
        assert!(bench.is_working());
        bench.waits(999);
        assert!(!bench.is_out("route.select"));
        bench.waits(1);
        assert_eq!(bench.call("route.select").params, sent.params);
    }
}

#[test]
fn routing_not_ready_voice_retries_stop_when_the_recording_is_discarded() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    // Replace this hand-written refusal with a recording from the routing service when it is available.
    bench.refuses(
        "route.select",
        "routing_not_ready",
        json!({"retryable": true, "retry_after_ms": 1001}),
    );
    assert!(bench.is_working());
    bench.does(Event::Discard(id("r1")));
    bench.waits(10_000);
    assert_eq!(bench.how_often("route.select"), 1);
}

#[test]
fn the_list_is_that_of_the_computer_where_the_fonso_is() {
    let mut bench = Bench::ready();
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.begins("r1");
    bench.speaks("r1", SECOND);
    let (fonso, computer) = (mila(), laptop());
    bench.does(Event::Lives { fonso, computer });
    bench.does(Event::LetGo(id("r1")));
    let call = bench.call(LIST);
    assert_eq!(call.computer, laptop());
    assert!(!bench.is_out("media.upload_begin"));
}

#[test]
fn the_lists_of_a_computer_that_is_not_paired_any_more_go() {
    let mut bench = Bench::ready();
    assert_eq!(bench.lists.len(), 1);
    bench.does(Event::Computer(studio(), Standing::NotPaired));
    assert!(bench.lists.is_empty());
}
