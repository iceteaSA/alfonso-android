//! Every recorded answer is read, and every recorded change is what this crate would send.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use phone_panel::{Choice, End, NotChanged, details_of, read_details, read_models, set_model};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::phone::{Phone, choice};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The recorded files of these folders, with their names.
fn files(folders: &[&str]) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for folder in folders {
        for file in fs::read_dir(fixtures().join(folder)).expect("a folder") {
            let path = file.expect("a file").path();
            let name = path.file_name().expect("a name").to_string_lossy();
            let bytes = fs::read(&path).expect("it can be read");
            files.push((format!("{folder}/{name}"), bytes));
        }
    }
    files.sort();
    files
}

const CHANGE: &str = "runner-head-set-model-v1";
const COSTS: &str = "runner-head-model-change-v1";
/// What this one says is read in `phone-all`, for all pages that choose a model.
const EMPTY: &str = "route-head-choices-empty-v1";
/// The same for each reason that a list can have.
const PICKER: &str = "route-picker-causes-v1";
/// The same answers with and without causes. They are read there, too.
const CAUSES: &str = "route-open-causes-v1-preview";
const LISTS: [&str; 2] = ["route-head-choices-platform-v1", "route-head-choices-v1"];

fn samples(folders: &[&str]) -> Vec<(String, Value)> {
    let files = files(folders).into_iter();
    let json = files.filter(|(name, _)| name.ends_with(".json"));
    json.map(|(name, bytes)| (name, serde_json::from_slice(&bytes).expect("it's JSON")))
        .collect()
}

#[test]
fn the_files_are_the_recorded_ones() {
    let sums = fs::read_to_string(fixtures().join("SHA256SUMS")).expect("the checksums");
    let listed = sums
        .lines()
        .map(|line| (line[66..].to_owned(), line[..64].to_owned()));
    let mut listed: Vec<_> = listed.collect();
    listed.sort();
    let found = files(&[CHANGE, COSTS, EMPTY, CAUSES, PICKER, LISTS[0], LISTS[1]]);
    // The owners' own lists of checksums aren't in it.
    let found = found
        .iter()
        .filter(|(name, _)| !name.ends_with("SHA256SUMS"));
    let found: Vec<_> = found
        .map(|(name, bytes)| {
            let digest = Sha256::digest(bytes);
            (
                name.clone(),
                digest
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>(),
            )
        })
        .collect();
    assert_eq!(listed, found);
}

#[test]
fn the_details_say_the_model() {
    let opus = Choice {
        provider: "anthropic".into(),
        model: "claude-opus-5-5".into(),
        variant: Some("medium".into()),
        service_tier: Some("fast".into()),
    };
    let mut seen = 0;
    for (name, sample) in samples(&[CHANGE]) {
        let Some(name) = name.strip_prefix("runner-head-set-model-v1/details-") else {
            continue;
        };
        seen += 1;
        let params: Value = sample["request"]["params"].clone();
        let fonso = params["agentId"].as_str().expect("an id").into();
        assert_eq!(
            serde_json::from_str::<Value>(&details_of(&fonso)).unwrap(),
            params
        );
        let its = read_details(sample["reply"].to_string().as_bytes()).expect(name);
        let is_there = name != "plugin-head.json";
        assert_eq!(its.model.as_ref(), is_there.then_some(&opus), "{name}");
        assert_eq!(
            its.module.as_deref(),
            is_there.then_some("thalamus-harness")
        );
        assert_eq!(its.harness.as_deref(), is_there.then_some("opencode2"));
        let applies = name == "pending-non-model.json";
        assert_eq!(its.applied.as_ref(), applies.then_some(&opus), "{name}");
    }
    assert_eq!(seen, 4);
}

#[test]
fn each_change_goes_out_as_recorded_and_each_end_is_understood() {
    let mut seen = 0;
    for (name, sample) in samples(&[CHANGE]) {
        let name = name.rsplit('/').next().expect("a name");
        if name.starts_with("details-") {
            continue;
        }
        seen += 1;
        let params = &sample["request"]["params"];
        let wish: Choice = serde_json::from_value(params["model"].clone()).expect(name);
        let fonso = params["agent_id"].as_str().expect("an id").into();
        let sent: Value = serde_json::from_str(&set_model(&fonso, &wish)).expect("it's JSON");
        // This one has a member that no app sends.
        assert_eq!(
            sent == *params,
            name != "refused-invalid-shape.json",
            "{name}"
        );

        let mut phone = Phone::with(&choice("sol", None, None));
        phone.taps("terra");
        let reply = &sample["reply"];
        let Some(code) = reply["code"].as_str() else {
            phone.ends(End::Answered(reply.to_string().into()));
            // The details known here have another model, whether or not the answer says that something was changed.
            assert!(phone.asks_for_details().is_some(), "{name}");
            continue;
        };
        phone.ends(End::Refused {
            code: code.to_owned(),
            detail: reply.get("detail").map(|detail| detail.to_string().into()),
        });
        phone.is_not_changed(match name {
            "refused-not-runner-head.json" => NotChanged::NotFromThePhone,
            "refused-head-selection-unadvertised.json"
            | "refused-session-change-unadvertised.json" => NotChanged::NotYet,
            "refused-scope-mismatch.json" => NotChanged::HasANewChat,
            "refused-unsupported-tier.json" => NotChanged::NoSuchSpeed,
            "refused-unsupported-model.json" => NotChanged::NoSuchModel,
            "refused-bad-tier.json"
            | "refused-blank-field.json"
            | "refused-invalid-shape.json"
            | "refused-operator-required.json" => NotChanged::Refused,
            name => panic!("nobody has said what {name} means"),
        });
        // The list has gone back to what is true, and the details are read once more.
        assert_eq!(phone.checked().expect("a check").0, "sol");
        assert!(phone.asks_for_details().is_some());
    }
    assert_eq!(seen, 12);
}

#[test]
fn a_fonso_that_moves_has_its_own_words() {
    for (code, why) in [
        ("agent_move_frozen", NotChanged::Moves),
        ("agent_move_released", NotChanged::HasMoved),
        ("something_new", NotChanged::Refused),
    ] {
        let mut phone = Phone::with(&choice("sol", None, None));
        phone.taps("terra");
        let (code, detail) = (code.to_owned(), None);
        phone.ends(End::Refused { code, detail });
        phone.is_not_changed(why);
    }
}

fn words(all: &[Arc<str>]) -> Vec<&str> {
    all.iter().map(|word| &**word).collect()
}

#[test]
fn every_recorded_list_is_read_whole() {
    let mut seen = 0;
    for (name, sample) in samples(&LISTS) {
        seen += 1;
        if sample.get("refusal").is_some() {
            assert_eq!(read_models(sample["refusal"].to_string().as_bytes()), None);
            continue;
        }
        let models = read_models(sample["reply"].to_string().as_bytes()).expect(&name);
        let rows = sample["reply"]["result"]["models"]
            .as_array()
            .expect("a list");
        assert_eq!(models.len(), rows.len(), "{name}");
        for (its, row) in models.iter().zip(rows) {
            assert_eq!(row["provider"], *its.provider);
            assert_eq!(row["model"], *its.model);
            assert_eq!(row["pin_only"], its.only_by_hand);
            assert_eq!(row["billing"] == "per_token", its.per_token);
            assert_eq!(row["variants"], Value::from(words(&its.variants)));
            assert_eq!(row["service_tiers"], Value::from(words(&its.service_tiers)));
            assert_eq!(
                row.get("default_variant").and_then(Value::as_str),
                its.default_variant.as_deref()
            );
        }
        let mut phone = Phone::new();
        phone.opens(crate::phone::MOSS, 1);
        phone.says_details(&choice("sol", None, None));
        phone.says_models(Some(models));
        assert_eq!(phone.page().list.rows.len(), rows.len(), "{name}");
    }
    assert_eq!(seen, 17);
}

#[test]
fn an_answer_that_names_its_causes_has_the_same_models() {
    let (_, pairs) = samples(&[PICKER]).remove(0);
    let pairs = pairs.as_object().expect("the pairs");
    assert_eq!(pairs.len(), 8);
    for (name, pair) in pairs {
        let read = |which: &str| read_models(pair[which].to_string().as_bytes());
        let before = read("before").expect(name);
        assert_eq!(read("after"), Some(before), "{name}");
        let why = |which: &str| {
            let reason = pair[which]["result"]["empty"]["reason"].as_str();
            reason.and_then(phone_wire::WhyEmpty::of)
        };
        assert_eq!(why("before"), why("after"), "{name}");
    }
}
