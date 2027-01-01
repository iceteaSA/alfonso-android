use chat_outbox::{Outcome, Standing};
use phone_voice::{Event, Field, HintContext};
use serde_json::{Value, json};

use crate::bench::{Bench, MINUTE, SECOND, engine, id, studio, words};

const SUBMIT: &str = "media.submit";
const PRIVATE: &str = "PrivateQuestionSentinel";

fn service_terms() -> Value {
    json!([
        {"text": "Atlas", "weight": 1},
        {"text": "Basalt", "weight": 0.1}
    ])
}

fn ready(may_leave: bool) -> Bench {
    let mut bench = Bench::new();
    bench.forbidden_in_writes = Some(PRIVATE);
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.opens();
    let mut list = words("v1", "remote_allowed", may_leave);
    list["terms"] = service_terms();
    bench.answers("context.for_agent", list);
    bench
}

fn says_in(bench: &mut Bench, name: &str, visible: Option<&str>) {
    let hints = visible.map(|text| HintContext::new(Default::default(), [text]));
    bench.begins_with_hints(name, Field::new(name), hints);
    bench.files.insert(id(name), 44);
    bench.speaks(name, SECOND);
    bench.does(Event::LetGo(id(name)));
}

fn ranked(public: &str) -> Value {
    json!([
        {"text": "Basalt", "weight": 0.1},
        {"text": public, "weight": 1.0},
        {"text": "Atlas", "weight": 1}
    ])
}

fn saved_params(bench: &Bench) -> String {
    let kept: Value = serde_json::from_slice(&bench.recordings[&id("r1")].bytes()[1..]).unwrap();
    kept["job"]["asked"]["params"].as_str().unwrap().to_owned()
}

#[test]
fn spelling_saves_only_safe_terms_and_replays_the_exact_request() {
    let mut bench = ready(true);
    says_in(
        &mut bench,
        "r1",
        Some("fonso Basalt PrivateQuestionSentinel"),
    );
    assert!(!format!("{:?}", bench.voice).contains(PRIVATE));
    bench.comes_to_the_job();
    let first = bench.call(SUBMIT);
    let job: Value = serde_json::from_str(&first.params).unwrap();
    assert_eq!(job["input"]["bias"]["terms"], ranked("Fonso"));
    assert_eq!(saved_params(&bench), first.params);
    bench.does(Event::Ended(first.number, Outcome::Unknown));
    bench.opens();
    bench.answers("context.for_agent", words("v2", "remote_allowed", false));
    bench.ends_and_starts(MINUTE);
    bench.does(Event::Computer(studio(), Standing::Here));
    assert_eq!(bench.call(SUBMIT).params, first.params);
}

#[test]
fn spelling_rechecks_online_permission_after_saving_the_first_request() {
    for is_local in [false, true] {
        let mut bench = ready(true);
        says_in(&mut bench, "r1", Some("Basalt fonso"));
        bench.answers("route.select", engine("chosen", is_local));
        bench.answers("media.upload_begin", json!({"upload_id": "u1"}));
        bench.appends_the_pieces();
        bench.hold_next_recording_write();
        bench.commits();
        let prepared = saved_params(&bench);
        let before: Value = serde_json::from_str(&prepared).unwrap();
        assert_eq!(before["input"]["bias"]["terms"], ranked("Fonso"));
        assert!(!bench.is_out(SUBMIT));

        bench.opens();
        bench.answers("context.for_agent", words("v2", "remote_allowed", false));
        assert!(!bench.is_out(SUBMIT));
        bench.finish_recording_write();
        let submitted = bench.call(SUBMIT).params;
        assert_eq!(saved_params(&bench), submitted);
        if is_local {
            assert_eq!(submitted, prepared);
        } else {
            let mut expected = before;
            expected["input"].as_object_mut().unwrap().remove("bias");
            assert_eq!(serde_json::from_str::<Value>(&submitted).unwrap(), expected);
        }
        assert_eq!(bench.how_often(SUBMIT), 1);
        assert_eq!(bench.how_often("route.select"), 1);
    }
}

#[test]
fn spelling_is_per_recording_and_the_service_cache_is_unchanged() {
    let mut bench = ready(true);
    let cached = bench.lists.clone();
    // Keep the first requests pending while the person records into other fields.
    for (name, visible, expected) in [
        ("r1", Some("Basalt fonso"), ranked("Fonso")),
        ("r2", Some("Basalt cortexkit"), ranked("CortexKit")),
        ("r3", None, service_terms()),
    ] {
        says_in(&mut bench, name, visible);
        bench.comes_to_the_job();
        let call = bench.call(SUBMIT);
        let job: Value = serde_json::from_str(&call.params).unwrap();
        assert_eq!(job["input"]["bias"]["terms"], expected);
    }
    assert_eq!(bench.lists, cached);
}

#[test]
fn spelling_stays_off_an_online_engine_after_a_local_engine_fails() {
    let mut bench = ready(false);
    says_in(&mut bench, "r1", Some("Basalt fonso"));
    let mut local = engine("local", true);
    local["engine"]["provider"] = json!("local");
    let select = bench.answers("route.select", local);
    assert_eq!(select["requirements"].get("bias"), None);
    bench.takes_the_file("u1");
    let local = bench.refuses(SUBMIT, "engine_failed", json!({}));
    assert_eq!(local["input"]["bias"]["terms"], ranked("Fonso"));

    let select = bench.answers("route.select", engine("online", false));
    assert_eq!(select["requirements"].get("bias"), None);
    bench.answers("media.upload_status", json!({"state": "committed"}));
    let online = bench.answers(SUBMIT, json!({"job_id": "j2"}));
    assert_eq!(online["input"].get("bias"), None);
    assert_eq!(online["client_job_id"], local["client_job_id"]);
}

#[test]
fn spelling_context_is_gone_if_the_app_ends_before_there_is_a_job() {
    let mut bench = ready(true);
    says_in(&mut bench, "r1", Some("Basalt fonso"));
    bench.ends_and_starts(MINUTE);
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.comes_to_the_job();
    let job = bench.answers(SUBMIT, json!({"job_id": "j1"}));
    assert_eq!(job["input"]["bias"]["terms"], service_terms());
}
