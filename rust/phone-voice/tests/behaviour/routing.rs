//! Which computers may hear a recording, and when they get another chance.

use chat_outbox::{ComputerId, Outcome, Standing};
use phone_voice::{Event, Record, Why};
use serde_json::{Value, json};

use crate::bench::{Bench, SECOND, engine, id, laptop, mila, studio, words};

const SELECT: &str = "route.select";
const BEGIN: &str = "media.upload_begin";
const SUBMIT: &str = "media.submit";

fn office() -> ComputerId {
    ComputerId::new("office")
}

fn ready(media: &str, order: &str) -> Bench {
    let mut bench = Bench::new();
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.opens();
    let mut list = words("v1", media, false);
    list["privacy"]["transcribe"]["order"] = json!(order);
    bench.answers("context.for_agent", list);
    bench
}

fn known(decision: &str, is_local: bool) -> Value {
    let mut reply = engine(decision, is_local);
    reply["engine"]["provider"] = json!(if is_local { "local" } else { "online" });
    reply
}

fn route_at(bench: &mut Bench, target: &ComputerId, reply: Value) -> Value {
    let index = bench
        .calls
        .iter()
        .position(|call| call.operation == SELECT && &call.computer == target);
    let call = bench.calls.remove(index.expect("the computer was asked"));
    bench.does(Event::Ended(
        call.number,
        Outcome::Answered(reply.to_string()),
    ));
    serde_json::from_str(&call.params).unwrap()
}

fn no_engine(bench: &mut Bench) -> Value {
    bench.refuses(SELECT, "no_route", json!({"reason":"no_available_model"}))
}

fn first_job(bench: &mut Bench, is_local: bool) {
    bench.says("r1", SECOND);
    route_at(bench, &studio(), known("first", is_local));
    bench.takes_the_file("u1");
}

fn takes_another_job(bench: &mut Bench) -> Value {
    bench.answers("media.upload_status", json!({"state":"committed"}));
    bench.answers(SUBMIT, json!({"job_id":"j2"}))
}

#[test]
fn the_fonsos_own_model_is_taken_without_asking_elsewhere() {
    let mut bench = ready("remote_allowed", "local_first");
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    assert_eq!(bench.calls.len(), 1);
    assert!(!bench.is_out(BEGIN));
    route_at(&mut bench, &studio(), known("home", true));
    assert!(!bench.is_out(SELECT));
    assert_eq!(bench.call(BEGIN).computer, studio());
}

#[test]
fn online_first_and_unknown_orders_keep_uploading_in_parallel_at_home() {
    for order in ["online_first", "something_new"] {
        let mut bench = ready("remote_allowed", order);
        bench.does(Event::Computer(laptop(), Standing::Here));
        bench.says("r1", SECOND);
        assert_eq!(bench.call(BEGIN).computer, studio());
        route_at(&mut bench, &studio(), known("home", false));
        assert!(!bench.is_out(SELECT));
    }
}

#[test]
fn speech_that_stays_on_devices_waits_for_the_first_local_answer() {
    let mut bench = ready("local_only", "online_first");
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.does(Event::Computer(office(), Standing::Here));
    bench.says("r1", SECOND);
    assert!(!bench.is_out(BEGIN));
    no_engine(&mut bench);
    assert_eq!(bench.calls.len(), 2, "both peers are asked together");
    assert!(!bench.is_out(BEGIN));
    let asked = route_at(&mut bench, &office(), known("office-local", true));
    assert_eq!(asked["privacy"], "local_only");
    route_at(&mut bench, &laptop(), known("laptop-local", true));
    assert_eq!(bench.call(BEGIN).computer, office());
}

#[test]
fn another_computers_online_engine_never_gets_the_recording() {
    let mut bench = ready("remote_allowed", "local_first");
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    route_at(&mut bench, &studio(), known("home", false));
    assert!(!bench.is_out(BEGIN));
    route_at(&mut bench, &laptop(), known("other-online", false));
    assert_eq!(bench.calls[0].computer, studio());
    bench.takes_the_file("u1");
    let call = bench.call(SUBMIT);
    let params: Value = serde_json::from_str(&call.params).unwrap();
    assert_eq!(call.computer, studio());
    assert_eq!(params["decision_id"], "home");
    assert!(params["input"].get("bias").is_none());
}

#[test]
fn the_online_choice_is_used_after_five_seconds_even_if_one_computer_is_slow() {
    let mut bench = ready("remote_allowed", "local_first");
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.does(Event::Computer(office(), Standing::Here));
    bench.says("r1", SECOND);
    route_at(&mut bench, &studio(), known("home", false));
    bench.refuses(SELECT, "unknown_module", json!({}));
    bench.waits(5 * SECOND - 1);
    assert!(!bench.is_out(BEGIN));
    bench.waits(1);
    route_at(&mut bench, &office(), known("too-late", true));
    assert_eq!(bench.call(BEGIN).computer, studio());
}

#[test]
fn the_fonsos_computer_has_to_answer_before_anyone_else_is_asked() {
    let mut bench = ready("local_only", "local_first");
    bench.does(Event::Computer(studio(), Standing::Away));
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    bench.waits(30 * SECOND);
    assert!(bench.calls.is_empty());
    bench.has_failed(Why::NotAnswering);
}

#[test]
fn a_computer_that_goes_away_before_submit_is_replaced() {
    let mut bench = ready("remote_allowed", "local_first");
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    route_at(&mut bench, &studio(), known("old-home", false));
    route_at(&mut bench, &laptop(), known("old-peer", true));
    let old_upload = bench.call(BEGIN);
    assert_eq!(old_upload.computer, laptop());
    bench.does(Event::Computer(laptop(), Standing::Away));
    route_at(&mut bench, &studio(), known("new-home", false));
    bench.does(Event::Ended(
        old_upload.number,
        Outcome::Answered(json!({"upload_id":"wrong-computer"}).to_string()),
    ));
    assert_eq!(bench.calls[0].computer, studio());
    bench.takes_the_file("home-audio");
    let job = bench.answers(SUBMIT, json!({"job_id":"j1"}));
    assert_eq!(job["input"]["audio"]["object_id"], "home-audio");
    assert_eq!(job["decision_id"], "new-home");
}

#[test]
fn a_job_stays_on_its_local_computer_even_after_the_app_ends() {
    let mut bench = ready("local_only", "local_first");
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    no_engine(&mut bench);
    route_at(&mut bench, &laptop(), known("peer", true));
    assert_eq!(bench.calls[0].computer, laptop());
    bench.takes_the_file("peer-audio");
    let first = bench.call(SUBMIT);
    assert_eq!(first.computer, laptop());
    let params: Value = serde_json::from_str(&first.params).unwrap();
    assert_eq!(params["decision_id"], "peer");
    assert_eq!(params["agent_id"], mila().as_str());
    assert_eq!(params["input"]["bias"]["terms"][0]["text"], "Fusiform");
    bench.ends_and_starts(SECOND);
    bench.does(Event::Computer(laptop(), Standing::Here));
    let second = bench.call(SUBMIT);
    assert_eq!(first.computer, second.computer);
    assert_eq!(first.params, second.params);
    bench.does(Event::Ended(
        second.number,
        Outcome::Answered(json!({"job_id":"j1"}).to_string()),
    ));
    bench.waits(SECOND);
    assert_eq!(bench.calls[0].computer, laptop());
    bench.answers("media.status", json!({"status":"done"}));
    assert_eq!(bench.calls[0].computer, laptop());
    bench.answers("media.result", json!({"text":"hello"}));
    assert_eq!(bench.words.len(), 1);
    assert_eq!(bench.how_often("context.for_agent"), 1);
}

#[test]
fn discarding_ends_the_job_on_the_computer_that_heard_it() {
    let mut bench = ready("remote_allowed", "local_first");
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    route_at(&mut bench, &studio(), known("home", false));
    route_at(&mut bench, &laptop(), known("peer", true));
    bench.takes_the_file("u1");
    bench.answers(SUBMIT, json!({"job_id":"j1"}));
    bench.does(Event::Discard(id("r1")));
    assert_eq!(bench.call("media.cancel").computer, laptop());
}

#[test]
fn one_local_failure_can_try_again_but_a_second_local_failure_cannot() {
    let mut bench = ready("remote_allowed", "local_first");
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    route_at(&mut bench, &studio(), known("home", false));
    route_at(&mut bench, &laptop(), known("peer", true));
    bench.takes_the_file("peer-audio");
    let first = bench.answers(SUBMIT, json!({"job_id":"j1"}));
    bench.waits(SECOND);
    bench.answers("media.status", json!({"status":"failed", "failure":{"code":"language_not_supported", "detail":{"language":"tr"}}}));

    bench.ends_and_starts(SECOND);
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.does(Event::Computer(office(), Standing::Here));
    bench.does(Event::Computer(studio(), Standing::Here));
    let home = route_at(&mut bench, &studio(), known("home", false));
    assert!(home.get("exclude").is_none());
    let peer = route_at(&mut bench, &laptop(), known("peer-online", false));
    assert_eq!(peer["exclude"], json!(["local/m1"]));
    let another = route_at(&mut bench, &office(), known("other-local", true));
    assert!(another.get("exclude").is_none());
    bench.takes_the_file("office-audio");
    let second = bench.answers(SUBMIT, json!({"job_id":"j2"}));
    assert_eq!(first["client_job_id"], "phone-voice-r1");
    assert_eq!(second["client_job_id"], "phone-voice-r1-2");
    bench.waits(SECOND);
    bench.answers(
        "media.status",
        json!({"status":"failed", "failure":{"code":"engine_failed"}}),
    );
    assert!(!bench.is_out(SELECT));
    bench.has_failed(Why::LanguageNotSupported {
        language: Some("tr".to_owned()),
    });
}

#[test]
fn a_second_try_that_hears_nothing_or_is_ended_says_so_instead_of_the_first_reason() {
    for (status, why) in [("done", Why::NothingSaid), ("cancelled", Why::Ended)] {
        let mut bench = Bench::ready();
        first_job(&mut bench, true);
        let first = bench.refuses(SUBMIT, "engine_failed", json!({}));
        route_at(&mut bench, &studio(), known("second", false));
        let second = takes_another_job(&mut bench);
        assert_eq!(first["client_job_id"], second["client_job_id"]);
        bench.waits(SECOND);
        bench.answers("media.status", json!({"status":status}));
        if status == "done" {
            bench.answers("media.result", json!({"text":" \n"}));
        }
        bench.has_failed(why);
    }
}

#[test]
fn the_second_try_keeps_speech_on_the_devices_if_the_first_job_had_to() {
    let mut bench = ready("remote_allowed", "local_first");
    bench.says("r1", SECOND);
    bench.opens();
    bench.answers("context.for_agent", words("strict", "local_only", false));
    route_at(&mut bench, &studio(), known("old-policy", true));
    let first = route_at(&mut bench, &studio(), known("strict", true));
    assert_eq!(first["privacy"], "local_only");
    bench.takes_the_file("u1");
    bench.answers(SUBMIT, json!({"job_id":"j1"}));
    bench.opens();
    bench.answers("context.for_agent", words("loose", "remote_allowed", false));
    bench.waits(SECOND);
    bench.answers(
        "media.status",
        json!({"status":"failed", "failure":{"code":"engine_failed"}}),
    );
    bench.ends_and_starts(SECOND);
    bench.does(Event::Computer(studio(), Standing::Here));
    let second = no_engine(&mut bench);
    assert_eq!(second["privacy"], "local_only");
    assert!(!bench.is_out(BEGIN));
    bench.has_failed(Why::Refused);
    bench.does(Event::Use(id("r1")));
    let after_tap = route_at(&mut bench, &studio(), known("loose", false));
    assert_eq!(after_tap["privacy"], "remote_allowed");
}

#[test]
fn a_tap_tries_other_engines_first_and_gives_exhausted_engines_another_chance() {
    let mut bench = Bench::ready();
    first_job(&mut bench, true);
    bench.refuses(SUBMIT, "engine_failed", json!({}));
    route_at(&mut bench, &studio(), known("second", false));
    takes_another_job(&mut bench);
    bench.waits(SECOND);
    bench.answers("media.status", json!({"status":"done"}));
    bench.answers("media.result", json!({"text":""}));
    bench.has_failed(Why::NothingSaid);
    bench.does(Event::Use(id("r1")));
    let excluded = no_engine(&mut bench);
    assert_eq!(excluded["exclude"], json!(["local/m1", "online/m1"]));
    let all = route_at(&mut bench, &studio(), known("all", false));
    assert!(all.get("exclude").is_none());
    takes_another_job(&mut bench);
    bench.is_done("hello");
    assert_eq!(bench.words.len(), 1);
}

#[test]
fn an_online_failure_waits_for_a_tap_before_asking_for_another_engine() {
    let mut bench = Bench::ready();
    first_job(&mut bench, false);
    bench.refuses(SUBMIT, "engine_failed", json!({"class":"transient"}));
    assert!(!bench.is_out(SELECT));
    bench.has_failed(Why::Refused);
    bench.does(Event::Use(id("r1")));
    let asked = route_at(&mut bench, &studio(), known("other", true));
    assert_eq!(asked["exclude"], json!(["online/m1"]));
}

#[test]
fn a_limit_a_catalog_problem_and_a_setting_leave_the_model_available() {
    for (code, detail, why) in [
        (
            "spend_limit_reached",
            json!({}),
            Why::SpendingLimit { card: None },
        ),
        (
            "engine_unavailable",
            json!({"reason":"catalog_unchecked"}),
            Why::ModelListUnchecked,
        ),
        (
            "engine_unavailable",
            json!({"reason":"catalog_unavailable"}),
            Why::ModelListMissing,
        ),
        (
            "engine_unavailable",
            json!({"reason":"catalog_withdrawn"}),
            Why::ModelListWithdrawn,
        ),
        ("privacy_local_only", json!({}), Why::StaysOnDevices),
        ("input_too_large", json!({}), Why::TooLarge),
        // The computer has given up the file, or we have asked for something that no engine would do.
        ("unknown_object", json!({}), Why::Refused),
        ("upload_not_committed", json!({}), Why::Refused),
        ("invalid_params", json!({}), Why::Refused),
    ] {
        let mut bench = Bench::ready();
        first_job(&mut bench, true);
        bench.refuses(SUBMIT, code, detail);
        bench.has_failed(why);
        assert!(!bench.is_out(SELECT), "{code}");
        bench.does(Event::Use(id("r1")));
        let params = route_at(&mut bench, &studio(), known("same-engine", true));
        assert!(params.get("exclude").is_none(), "{code}");
    }
}

#[test]
fn an_unchecked_spending_limit_retries_the_same_engine_only_on_a_tap() {
    for (code, unsettled) in [
        ("spend_check_unavailable", false),
        ("spending_unsettled", true),
    ] {
        let mut bench = Bench::ready();
        first_job(&mut bench, true);
        let first = bench.refuses(SUBMIT, code, json!({"class": "transient"}));
        bench.has_failed(Why::SpendingNotChecked { unsettled });
        assert!(!bench.is_out(SELECT) && !bench.is_out(SUBMIT), "{code}");
        bench.does(Event::Use(id("r1")));
        assert!(!bench.is_out(SELECT), "{code}");
        let second = bench.answers(SUBMIT, json!({"job_id": "j1"}));
        assert_eq!(second, first, "{code}");
    }
}

/// Voice and Media has two words for a model that was removed after it was chosen.
#[test]
fn a_model_that_is_gone_is_replaced_whichever_word_says_so() {
    for (code, detail) in [
        ("model_not_installed", json!({"class": "permanent"})),
        (
            "engine_unavailable",
            json!({"class": "permanent", "reason": "model_not_installed"}),
        ),
    ] {
        let mut bench = Bench::ready();
        first_job(&mut bench, true);
        bench.refuses(SUBMIT, code, detail);
        let params = route_at(&mut bench, &studio(), known("another", false));
        assert_eq!(params["exclude"], json!(["local/m1"]), "{code}");
    }
}

#[test]
fn a_model_without_a_provider_cannot_be_automatically_replaced() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    route_at(&mut bench, &studio(), engine("no-provider", true));
    bench.takes_the_file("u1");
    bench.refuses(SUBMIT, "engine_failed", json!({}));
    assert!(!bench.is_out(SELECT));
    bench.has_failed(Why::Refused);
}

#[test]
fn the_language_is_shown_only_if_it_looks_like_a_language_tag() {
    for (tag, is_tag) in [
        ("sr-Latn-RS", true),
        ("es-419", true),
        ("", false),
        ("tr--TR", false),
        ("-tr", false),
        ("Türkçe", false),
        ("tr<script>", false),
        ("abcdefghijklmnopqrstuvwxyz0123456789", false),
    ] {
        let mut bench = Bench::ready();
        first_job(&mut bench, false);
        bench.refuses(
            SUBMIT,
            "language_not_supported",
            json!({"class":"permanent", "language":tag}),
        );
        bench.has_failed(Why::LanguageNotSupported {
            language: is_tag.then(|| tag.to_owned()),
        });
    }
}

fn old_record(row: &mut Record, remove: &[&str], job: &[&str]) {
    assert_eq!(row.bytes()[0], 1);
    let mut contents: Value = serde_json::from_slice(&row.bytes()[1..]).unwrap();
    for name in remove {
        contents.as_object_mut().unwrap().remove(*name);
    }
    for name in job {
        contents["job"]["asked"]
            .as_object_mut()
            .unwrap()
            .remove(*name);
    }
    let mut bytes = vec![1];
    bytes.extend(contents.to_string().bytes());
    *row = Record::new(bytes);
}

#[test]
fn recordings_and_word_lists_kept_by_an_older_app_still_work() {
    let mut bench = Bench::ready();
    first_job(&mut bench, false);
    let asked = bench.call(SUBMIT);
    old_record(
        bench.recordings.get_mut(&id("r1")).unwrap(),
        &["retries"],
        &["home", "engine"],
    );
    old_record(bench.lists.values_mut().next().unwrap(), &["order"], &[]);
    bench.ends_and_starts(SECOND);
    bench.does(Event::Computer(studio(), Standing::Here));
    let again = bench.call(SUBMIT);
    assert_eq!(again.params, asked.params);
    bench.does(Event::Ended(
        again.number,
        Outcome::Answered(json!({"job_id":"j1"}).to_string()),
    ));
    bench.is_done("the old recording");
    assert_eq!(bench.words.len(), 1);
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r2", SECOND);
    assert_eq!(bench.call(BEGIN).computer, studio());
    route_at(&mut bench, &studio(), known("new", false));
    assert!(!bench.is_out(SELECT));
}
