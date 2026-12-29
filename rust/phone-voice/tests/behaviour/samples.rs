//! Every recorded sample is read, and what comes of it is checked.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use chat_outbox::{Outcome, Standing};
use phone_voice::{Event, Strip, Why};
use phone_wire::operations::{Kind, OPERATIONS, kind_of};
use phone_wire::services::{COLLICULUS, STRIATUM};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::bench::{Bench, SECOND, engine, id, laptop, studio, words};

const VOICE: &str = "phone-voice-message";
const MONEY: &str = "spend-limit-v1";
const TRUST: &str = "catalog-trust-v1";
const PREFERRED: &str = "route-select-media-preferred-v1";
const LOCAL: &str = "local-speech-v1";
/// The choice of an engine, and the same for a message with words that the engine should know.
const ROUTES: [&str; 2] = ["route-select-media-v1", "route-select-media-v1.5"];

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn sample(folder_name: &str, name: &str) -> Value {
    let path = folder().join(folder_name).join(format!("{name}.json"));
    let text = fs::read_to_string(&path).unwrap_or_else(|_| panic!("{path:?}"));
    serde_json::from_str(&text).expect("JSON")
}

/// A sample of the choice of an engine, from whichever of the two folders has it.
fn route(name: &str) -> Value {
    let its = ROUTES
        .iter()
        .find(|folder_name| names(folder_name).contains(name));
    sample(
        its.unwrap_or_else(|| panic!("nobody has recorded {name}")),
        name,
    )
}

/// The names of the samples in a folder.
fn names(folder_name: &str) -> BTreeSet<String> {
    let files = fs::read_dir(folder().join(folder_name)).expect("the folder");
    let names = files.map(|file| file.expect("a file").file_name().into_string().unwrap());
    let samples = names.filter_map(|name| Some(name.strip_suffix(".json")?.to_owned()));
    samples.collect()
}

fn all_files(at: &Path, found: &mut BTreeSet<String>) {
    for file in fs::read_dir(at).expect("a folder") {
        let path = file.expect("a file").path();
        if path.is_dir() {
            all_files(&path, found);
        } else {
            let name = path.strip_prefix(folder()).unwrap().to_str().unwrap();
            found.insert(name.replace('\\', "/"));
        }
    }
}

#[test]
fn the_samples_are_those_that_were_recorded() {
    let sums = fs::read_to_string(folder().join("SHA256SUMS")).expect("the checksums");
    let mut listed = BTreeSet::from(["SHA256SUMS".to_owned()]);
    for line in sums.lines() {
        let (sum, name) = line.split_once("  ").expect("a sum and a name");
        let bytes = fs::read(folder().join(name)).expect(name);
        let its: String = Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(its, sum, "{name}");
        listed.insert(name.to_owned());
    }
    let mut files = BTreeSet::new();
    all_files(&folder(), &mut files);
    assert_eq!(files, listed);
}

/// What our request would look like with the names of the sample.
fn as_in_the_sample(asked: &Value) -> Value {
    let text = asked.to_string().replace("\"mila\"", "\"example-agent\"");
    serde_json::from_str(&text).unwrap()
}

/// A bench that has the word list of the sample.
fn with_the_list() -> Bench {
    let mut bench = Bench::new();
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.opens();
    let full = sample(VOICE, "context_full");
    let asked = bench.answers("context.for_agent", full["answer"].clone());
    assert_eq!(as_in_the_sample(&asked), full["request"]["params"]);
    bench
}

/// The same, with a job that is just asked for.
fn that_asks() -> Bench {
    let mut bench = with_the_list();
    bench.says("r1", 30 * SECOND);
    bench.comes_to_the_job();
    bench
}

/// The same, with a job that runs.
fn that_runs() -> Bench {
    let mut bench = that_asks();
    let accepted = sample(VOICE, "submit_accepted");
    bench.answers("media.submit", accepted["answer"].clone());
    bench.waits(SECOND);
    bench
}

#[test]
fn a_voice_message_goes_exactly_as_in_the_samples() {
    let sample = |name| sample(VOICE, name);
    let mut bench = with_the_list();
    bench.opens();
    let unchanged = sample("context_unchanged");
    let asked = bench.answers("context.for_agent", unchanged["answer"].clone());
    assert_eq!(as_in_the_sample(&asked), unchanged["request"]["params"]);

    bench.says("r1", 30 * SECOND);
    let chosen = json!({
        "decision_id": "example-decision-voice",
        "engine": { "model": "gpt-transcribe", "local": false, "caller_local": false },
    });
    bench.answers("route.select", chosen);

    // Ours is another recording, so only its size and digest differ.
    let (bytes, sha256) = (960_044, "ab".repeat(32));
    let begin = sample("upload_begin");
    let mut wanted = begin["request"]["params"].clone();
    wanted["bytes"] = bytes.into();
    wanted["sha256"] = sha256.clone().into();
    let asked = bench.answers("media.upload_begin", begin["answer"].clone());
    assert_eq!(asked, wanted);

    // The two samples of a piece are two forms of the same. Its bytes aren't in what this crate gives.
    let framed = sample("upload_append_framed");
    let mut as_json = sample("upload_append_json")["request"]["params"].clone();
    let data = as_json.as_object_mut().unwrap().remove("data");
    assert_eq!(data, Some(framed["request"]["payload_b64"].clone()));
    let asked = bench.answers("media.upload_append", framed["answer"].clone());
    assert_eq!(asked, framed["request"]["head"]["params"]);
    assert_eq!(asked, as_json);
    // The computer has said that it has 52 bytes, so the next piece begins there.
    let next = bench.loses("media.upload_append");
    assert_eq!(next["offset"], 52);
    bench.waits(5 * SECOND);
    let status = sample("upload_status");
    let asked = bench.answers("media.upload_status", status["answer"].clone());
    assert_eq!(asked, status["request"]["params"]);
    let rest = json!({ "received": bytes });
    bench.answers("media.upload_append", rest);

    let commit = sample("upload_commit");
    let mut answer = commit["answer"].clone();
    answer["result"]["bytes"] = bytes.into();
    answer["result"]["sha256"] = sha256.clone().into();
    let asked = bench.answers("media.upload_commit", answer);
    assert_eq!(asked, commit["request"]["params"]);

    let submit = sample("submit_ok_agent");
    let mut wanted = submit["request"]["params"].clone();
    wanted["client_job_id"] = "phone-voice-r1".into();
    wanted["input"]["audio"]["bytes"] = bytes.into();
    wanted["input"]["audio"]["sha256"] = sha256.into();
    let asked = bench.answers("media.submit", submit["answer"].clone());
    assert_eq!(as_in_the_sample(&asked), wanted);
    // The other one is the same without the Fonso.
    let mut other = sample("submit_accepted")["request"]["params"].clone();
    other["agent_id"] = "example-agent".into();
    other["client_job_id"] = "example-phone-message-agent".into();
    assert_eq!(other, submit["request"]["params"]);
}

#[test]
fn the_job_is_read_as_in_the_samples() {
    let mut bench = that_runs();
    for name in ["status_queued", "status_running", "status_done"] {
        let status = sample(VOICE, name);
        let asked = bench.answers("media.status", status["answer"].clone());
        assert_eq!(asked, status["request"]["params"]);
        assert!(bench.is_working());
        bench.waits(SECOND);
    }
    let early = sample(VOICE, "result_job_not_done");
    assert_eq!(
        refuses(&mut bench, "media.result", &early["answer"]),
        early["request"]["params"]
    );
    bench.waits(SECOND);
    let done = sample(VOICE, "status_done")["answer"].clone();
    bench.answers("media.status", done);
    let result = sample(VOICE, "result_done_bias");
    let asked = bench.answers("media.result", result["answer"].clone());
    assert_eq!(asked, result["request"]["params"]);
    let words = &result["answer"]["result"]["text"];
    assert_eq!(*words, bench.words[0].2);

    let mut bench = that_runs();
    let result = &sample(VOICE, "result_done")["answer"]["result"];
    bench.answers("media.status", json!({ "status": "done" }));
    bench.answers("media.result", result.clone());
    assert_eq!(result["text"], bench.words[0].2);
}

/// Refuses a call with the body of an error.
fn refuses(bench: &mut Bench, operation: &str, body: &Value) -> Value {
    let code = body["code"].as_str().expect("a code");
    bench.refuses(operation, code, body["detail"].clone())
}

/// What comes of a job that is refused like this.
fn when_refused(answer: &Value) -> (Why, Option<String>) {
    end_of(refused_job(answer))
}

fn refused_job(answer: &Value) -> Bench {
    let mut bench = that_asks();
    refuses(&mut bench, "media.submit", answer);
    if bench.is_working() {
        // An expired decision is made anew once.
        bench.answers("route.select", engine("d2", false));
        refuses(&mut bench, "media.submit", answer);
    }
    bench
}

#[test]
fn recorded_causes_do_not_change_a_refused_voice_message() {
    for file in [
        "submit_input_too_large",
        "submit_missing_decision",
        "submit_privacy_local_only",
        "submit_routing_refused",
    ] {
        let before = sample("cause-refusals-v1/before/phone-voice-message", file);
        let after = sample("cause-refusals-v1/after/phone-voice-message", file);
        assert!(after["answer"]["detail"]["causes"].is_array(), "{file}");
        let before = refused_job(&before["answer"]);
        let after = refused_job(&after["answer"]);
        let Some(Strip::Failed { id, mut failure }) = after.strip() else {
            panic!("the recorded refusal should fail: {file}");
        };
        assert!(failure.causes.take().is_some(), "{file}");
        assert_eq!(failure.answered_on.take(), Some(studio()), "{file}");
        assert_eq!(
            before.strip(),
            Some(Strip::Failed { id, failure }),
            "{file}"
        );
        assert_eq!(end_of(before), end_of(after), "{file}");
    }
}

/// What comes of a job that ends like this.
fn when_failed(failure: &Value) -> (Why, Option<String>) {
    let mut bench = that_runs();
    let status = json!({ "status": "failed", "failure": failure });
    bench.answers("media.status", status);
    end_of(bench)
}

/// The recording stays in every case, and it can be tried again.
fn end_of(bench: Bench) -> (Why, Option<String>) {
    let failure = bench.failure();
    assert!(bench.files.contains_key(&id("r1")) && bench.words.is_empty());
    assert!(failure.offers().try_again);
    if let Why::SpendingLimit { card } = &failure.why {
        assert_eq!(failure.offers().card, *card);
    } else {
        assert_eq!(failure.offers().card, None);
    }
    (failure.why, failure.code)
}

fn limit(card: Option<&str>) -> Why {
    let card = card.map(str::to_owned);
    Why::SpendingLimit { card }
}

#[test]
fn every_refusal_and_every_failure_of_voice_and_media_has_a_meaning() {
    let refused = [
        (
            VOICE,
            "submit_missing_decision",
            Why::Refused,
            "invalid_params",
        ),
        (
            VOICE,
            "submit_routing_refused",
            Why::Refused,
            "unknown_decision",
        ),
        (
            VOICE,
            "submit_input_too_large",
            Why::TooLarge,
            "input_too_large",
        ),
        (
            VOICE,
            "submit_privacy_local_only",
            Why::StaysOnDevices,
            "privacy_local_only",
        ),
        (
            MONEY,
            "voice-message-refused",
            limit(None),
            "spend_limit_reached",
        ),
        (
            MONEY,
            "voice-message-card",
            limit(Some("card-voice-message")),
            "spend_limit_reached",
        ),
        (
            MONEY,
            "call-key-refused",
            limit(None),
            "spend_limit_reached",
        ),
        (
            MONEY,
            "voice-message-refused-unsynced",
            limit(None),
            "spend_limit_reached",
        ),
        (
            MONEY,
            "voice-message-not-checked",
            Why::SpendingNotChecked { unsettled: false },
            "spend_check_unavailable",
        ),
        (
            MONEY,
            "voice-message-unsettled",
            Why::SpendingNotChecked { unsettled: true },
            "spending_unsettled",
        ),
        (
            MONEY,
            "call-key-not-checked",
            Why::SpendingNotChecked { unsettled: false },
            "spend_check_unavailable",
        ),
        (
            MONEY,
            "call-key-unsettled",
            Why::SpendingNotChecked { unsettled: true },
            "spending_unsettled",
        ),
        (
            TRUST,
            "voice-message-withdrawn",
            Why::ModelListWithdrawn,
            "engine_unavailable",
        ),
        (
            TRUST,
            "voice-message-unchecked",
            Why::ModelListUnchecked,
            "engine_unavailable",
        ),
        (
            TRUST,
            "call-key-withdrawn",
            Why::ModelListWithdrawn,
            "engine_unavailable",
        ),
        (
            TRUST,
            "call-key-unchecked",
            Why::ModelListUnchecked,
            "engine_unavailable",
        ),
    ];
    let failed = [
        (
            VOICE,
            "status_failed",
            Why::NothingSaid,
            "engine_empty_result",
        ),
        (
            MONEY,
            "call-ended",
            limit(Some("example-card")),
            "spend_limit_reached",
        ),
        (MONEY, "dictation-ended", limit(None), "spend_limit_reached"),
        (
            MONEY,
            "dictation-ended-unsynced",
            limit(None),
            "spend_limit_reached",
        ),
        (
            MONEY,
            "voice-message-key-limit",
            limit(None),
            "spend_limit_reached",
        ),
        (
            MONEY,
            "call-ended-not-checked",
            Why::SpendingNotChecked { unsettled: false },
            "spend_check_unavailable",
        ),
        (
            MONEY,
            "call-ended-unsettled",
            Why::SpendingNotChecked { unsettled: true },
            "spending_unsettled",
        ),
        (
            TRUST,
            "voice-message-failed",
            Why::ModelListWithdrawn,
            "engine_unavailable",
        ),
        (
            TRUST,
            "computer-dictation-ended",
            Why::ModelListWithdrawn,
            "engine_unavailable",
        ),
        (
            TRUST,
            "gpt-live-call-ended",
            Why::ModelListWithdrawn,
            "engine_unavailable",
        ),
        (
            TRUST,
            "gemini-call-ended",
            Why::ModelListWithdrawn,
            "engine_unavailable",
        ),
    ];
    let mut read = BTreeSet::new();
    for (folder, name, why, code) in refused {
        let its = sample(folder, name);
        assert_eq!(its["frame"], "error", "{name}");
        let wanted = (why, Some(code.to_owned()));
        assert_eq!(when_refused(&its["answer"]), wanted, "{name}");
        read.insert((folder, name.to_owned()));
    }
    for (folder, name, why, code) in failed {
        let its = sample(folder, name);
        // A job, a call and a dictation say it in different places and in the same form.
        let places = [
            &its["answer"]["result"]["failure"],
            &its["answer"]["failure"],
            &its["ended_answer"]["failure"],
            &its["event"]["failure"],
        ];
        let failures: Vec<_> = places.into_iter().filter(|its| !its.is_null()).collect();
        assert!(!failures.is_empty(), "{name}");
        for failure in failures {
            let wanted = (why.clone(), Some(code.to_owned()));
            assert_eq!(when_failed(failure), wanted, "{name}");
        }
        read.insert((folder, name.to_owned()));
    }
    // The other samples of voice messages have tests of their own above, and this one is about what a job has cost.
    let others = [
        "context_full",
        "context_unchanged",
        "result_done",
        "result_done_bias",
        "result_job_not_done",
        "status_done",
        "status_queued",
        "status_running",
        "submit_accepted",
        "submit_ok_agent",
        "upload_append_framed",
        "upload_append_json",
        "upload_begin",
        "upload_commit",
        "upload_status",
        "usage_read_with_caller",
    ];
    read.extend(others.map(|name| (VOICE, name.to_owned())));
    for folder in [VOICE, MONEY, TRUST] {
        for name in names(folder) {
            assert!(
                read.contains(&(folder, name.clone())),
                "nobody reads {name}"
            );
        }
    }
}

/// What comes of a choice that is answered like this. `None` when it's good and the recording goes on.
fn when_chosen(reply: &Value, is_local_only: bool) -> Option<(Why, Option<String>)> {
    let mut bench = with_the_list();
    if is_local_only {
        bench.opens();
        let list = crate::bench::words("strict", "local_only", false);
        bench.answers("context.for_agent", list);
    }
    bench.says("r1", 30 * SECOND);
    if reply.get("code").is_some() {
        refuses(&mut bench, "route.select", reply);
    } else {
        bench.answers("route.select", reply.clone());
    }
    if bench.is_working() {
        return None;
    }
    Some(end_of(bench))
}

#[test]
fn every_choice_of_an_engine_has_a_meaning() {
    let no_route = Some("no_route");
    let not_offered = Some("consumer_not_owned");
    let refused = [
        ("no-route", Why::StaysOnDevices, no_route),
        ("no-engines", Why::NoEngine, no_route),
        ("reachability-unavailable", Why::NoEngine, no_route),
        ("requirements-unmet", Why::NoEngine, no_route),
        ("dictation-token-no-engine", Why::NoEngine, no_route),
        ("missing-capability", Why::NoEngineForThis, no_route),
        ("caller-direct", Why::NotOffered, not_offered),
        ("caller-not-owner", Why::NotOffered, not_offered),
        (
            "unknown-consumer",
            Why::NotOffered,
            Some("unknown_consumer"),
        ),
        (
            "flow-scope-not-supported",
            Why::Refused,
            Some("flow_scope_not_supported"),
        ),
        ("invalid-request", Why::Refused, Some("invalid_request")),
        (
            "invalid-requirements",
            Why::Refused,
            Some("invalid_requirements"),
        ),
        ("kind-mismatch", Why::Refused, Some("invalid_request")),
        ("store-error", Why::Refused, Some("store_error")),
        ("decision-expired", Why::Refused, Some("unknown_decision")),
        (
            "decision-caller-mismatch",
            Why::Refused,
            Some("account_not_authorized"),
        ),
        // This one isn't about a choice at all.
        ("decision-admitted", Why::Unreadable, None),
        // An engine on a phone, which this one has never offered.
        ("voice-message-caller-local", Why::NoEngine, None),
        ("voice-message-caller-local-en", Why::NoEngine, None),
        ("voice-message-bias-caller-local", Why::NoEngine, None),
        ("voice-message-no-bias-caller-local", Why::NoEngine, None),
    ];
    let chosen = [
        "ladder",
        "pinned",
        "speech",
        "dictation-token-realtime",
        "voice-front-token-realtime",
        "voice-message-transcribe",
        "voice-message-caller-local-fr",
        "voice-message-bias-remote",
    ];
    let mut read = BTreeSet::new();
    for (name, why, code) in refused {
        let its = route(name);
        let is_local_only = its["request"]["params"]["privacy"] == "local_only";
        let wanted = Some((why, code.map(str::to_owned)));
        assert_eq!(when_chosen(&its["reply"], is_local_only), wanted, "{name}");
        read.insert(name.to_owned());
    }
    for name in chosen {
        let its = route(name);
        assert_eq!(when_chosen(&its["reply"], false), None, "{name}");
        // The same engine is somewhere else, so it's none for speech that has to stay.
        let stays = Some((Why::StaysOnDevices, None));
        assert_eq!(when_chosen(&its["reply"], true), stays, "{name}");
        read.insert(name.to_owned());
    }
    assert_eq!(read, ROUTES.into_iter().flat_map(names).collect());
}

#[test]
fn an_engine_is_asked_for_as_in_the_samples() {
    // Without words, and with words that may go along.
    for (has_words, privacy, name) in [
        (false, "remote_allowed", "voice-message-transcribe"),
        (false, "remote_allowed", "no-engines"),
        (false, "local_only", "no-route"),
        (true, "remote_allowed", "voice-message-bias-remote"),
    ] {
        let mut bench = Bench::ready();
        bench.opens();
        let mut list = crate::bench::words("next", privacy, true);
        if !has_words {
            list["terms"] = json!([]);
        }
        bench.answers("context.for_agent", list);
        bench.says("r1", 30 * SECOND);
        let asked = bench.answers("route.select", engine("d1", false));
        let mut wanted = route(name)["request"]["params"].clone();
        // This phone offers no engine, and nobody has said a language.
        let its = wanted.as_object_mut().unwrap();
        its.remove("caller_local");
        let requirements = its["requirements"].as_object_mut().unwrap();
        requirements.remove("language");
        assert_eq!(asked, wanted, "{name}");
    }
}

fn preferred_reply(bench: &mut Bench, name: &str, computer: &chat_outbox::ComputerId) {
    let its = sample(PREFERRED, name);
    let mut expected = its["request"]["params"].clone();
    expected
        .as_object_mut()
        .unwrap()
        .shift_remove("caller_local");
    let call = bench.call("route.select");
    assert_eq!(&call.computer, computer, "{name}");
    assert_eq!(call.params, expected.to_string(), "{name}");
    let reply = &its["reply"];
    let outcome = match reply["code"].as_str() {
        Some(code) => Outcome::Refused {
            code: code.to_owned(),
            detail: Some(reply["detail"].to_string()),
        },
        None => Outcome::Answered(reply.to_string()),
    };
    bench.does(Event::Ended(call.number, outcome));
}

#[test]
fn local_choices_and_exclusions_match_the_recorded_requests_byte_for_byte() {
    let mut bench = Bench::ready();
    bench.says("r1", 30 * SECOND);
    preferred_reply(&mut bench, "on-this-computer-first", &studio());
    bench.takes_the_file("u1");
    let first = bench.refuses(
        "media.submit",
        "engine_failed",
        json!({"class":"permanent"}),
    );
    preferred_reply(&mut bench, "again-without-it", &studio());
    bench.answers("media.upload_status", json!({"state":"committed"}));
    let next = bench.answers("media.submit", json!({"job_id":"j1"}));
    assert_eq!(first["client_job_id"], next["client_job_id"]);
    assert_eq!(next["model"], "example-transcribe");

    let mut bench = Bench::ready();
    bench.opens();
    bench.answers("context.for_agent", words("strict", "local_only", false));
    bench.says("r1", 30 * SECOND);
    preferred_reply(&mut bench, "keep-on-my-devices", &studio());
    bench.takes_the_file("u1");
    bench.refuses(
        "media.submit",
        "engine_failed",
        json!({"class":"permanent"}),
    );
    preferred_reply(&mut bench, "keep-on-my-devices-nothing-left", &studio());
    bench.has_failed(Why::Refused);

    let mut bench = Bench::new();
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.opens();
    let list = sample(LOCAL, "context_for_agent_local_first");
    bench.answers("context.for_agent", list["answer"].clone());
    bench.says("r1", 30 * SECOND);
    assert!(!bench.is_out("media.upload_begin"));
    bench.answers("route.select", engine("home", false));
    preferred_reply(
        &mut bench,
        "another-computer-that-prefers-online",
        &laptop(),
    );
    assert_eq!(bench.call("media.upload_begin").computer, studio());
}

#[test]
fn the_recorded_order_survives_a_restart_and_can_change() {
    let mut bench = Bench::new();
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.opens();
    let local = sample(LOCAL, "context_for_agent_local_first");
    let asked = bench.answers("context.for_agent", local["answer"].clone());
    assert_eq!(as_in_the_sample(&asked), local["request"]["params"]);
    bench.ends_and_starts(SECOND);
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    bench.answers("route.select", engine("home", false));
    assert_eq!(bench.call("route.select").computer, laptop());
    assert!(!bench.is_out("media.upload_begin"));
    bench.does(Event::Discard(id("r1")));
    bench.opens();
    let online = sample(LOCAL, "context_for_agent_online_first");
    let asked = bench.answers("context.for_agent", online["answer"].clone());
    assert_eq!(as_in_the_sample(&asked), online["request"]["params"]);
    bench.says("r2", SECOND);
    assert!(bench.is_out("media.upload_begin"));
    bench.answers("route.select", engine("home", false));
    assert!(!bench.is_out("route.select"));
}

#[test]
fn recorded_local_jobs_explain_when_they_fail_and_keep_the_words_when_they_succeed() {
    for (name, why) in [
        (
            "status_language_not_supported",
            Some(Why::LanguageNotSupported {
                language: Some("tr".to_owned()),
            }),
        ),
        ("status_model_not_installed", Some(Why::NoEngine)),
        ("result_done", None),
        ("result_no_speech", Some(Why::NothingSaid)),
    ] {
        let mut bench = Bench::ready();
        let its = sample(LOCAL, name);
        let operation = its["request"]["method"].as_str().unwrap();
        bench.says("r1", SECOND);
        bench.answers("route.select", engine("local", true));
        bench.takes_the_file("u1");
        bench.answers("media.submit", its["request"]["params"].clone());
        bench.waits(SECOND);
        if operation == "media.result" {
            bench.answers("media.status", json!({"status":"done"}));
        }
        let asked = bench.answers(operation, its["answer"].clone());
        assert_eq!(asked, its["request"]["params"], "{name}");
        if let Some(why) = why {
            bench.has_failed(why);
        } else {
            assert_eq!(bench.words[0].2, "Please open the example project.");
        }
    }
}

#[test]
fn the_records_of_what_a_job_has_cost_are_for_others() {
    let astro = folder().join(MONEY).join("astro");
    let mut files = BTreeSet::new();
    all_files(&astro, &mut files);
    let mut methods = BTreeSet::new();
    for name in files.iter().filter(|name| !name.ends_with(".md")) {
        let text = fs::read_to_string(folder().join(name)).unwrap();
        // One request in each line, or one record in the whole file.
        let is_lines = name.ends_with(".jsonl");
        let lines: Vec<_> = if is_lines {
            text.lines().collect()
        } else {
            vec![&text[..]]
        };
        for line in lines {
            let its: Value = serde_json::from_str(line).expect(name);
            assert_eq!(its.get("method").is_some(), is_lines, "{name}");
            methods.extend(its["method"].as_str().map(str::to_owned));
        }
    }
    let usage = sample(VOICE, "usage_read_with_caller");
    methods.extend(usage["request"]["method"].as_str().map(str::to_owned));
    assert!(methods.len() > 2, "{methods:?}");
    for method in methods {
        let is_ours = OPERATIONS.iter().any(|(_, its, _)| *its == method);
        assert!(!is_ours, "{method}");
    }
}

#[test]
fn every_call_stands_in_the_table_of_the_operations() {
    let mut bench = that_runs();
    bench.does(Event::Discard(id("r1")));
    bench.answers("media.cancel", json!({}));
    let mut bench = that_runs();
    bench.is_done("Hello");
    let questions = [
        "context.for_agent",
        "media.upload_status",
        "media.status",
        "media.result",
    ];
    let changes = [
        "media.upload_begin",
        "media.upload_append",
        "media.upload_commit",
        "media.submit",
        "media.cancel",
    ];
    for operation in questions {
        assert_eq!(kind_of(COLLICULUS, operation), Some(Kind::Question));
    }
    for operation in changes {
        assert_eq!(kind_of(COLLICULUS, operation), Some(Kind::Change));
    }
    assert_eq!(kind_of(STRIATUM, "route.select"), Some(Kind::Change));
    for operation in bench.said {
        let is_there = OPERATIONS.iter().any(|(_, its, _)| *its == operation);
        assert!(is_there, "{operation}");
    }
}
