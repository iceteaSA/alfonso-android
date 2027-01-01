//! Every recorded answer, and what the page makes of it, as a text that a person can read through.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::support::*;

fn here() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_owned()
}

/// The names of all recorded files, in their order.
fn names() -> Vec<String> {
    let folder = here().join("fixtures");
    let mut names = Vec::new();
    for entry in fs::read_dir(&folder).expect("the folder") {
        let path = entry.expect("an entry").path();
        if !path.is_dir() {
            continue;
        }
        for file in fs::read_dir(&path).expect("a folder") {
            let path = file.expect("a file").path();
            let name = path.strip_prefix(&folder).expect("below it");
            names.push(name.to_str().expect("a name").replace('\\', "/"));
        }
    }
    names.sort();
    names
}

#[test]
fn the_files_are_the_recorded_ones() {
    let sums = fs::read_to_string(here().join("fixtures/SHA256SUMS")).expect("the checksums");
    let lines = sums.lines();
    let mut listed: Vec<_> = lines
        .map(|line| (line[66..].to_owned(), line[..64].to_owned()))
        .collect();
    listed.sort();
    let digest = |name: String| {
        let bytes = fs::read(here().join("fixtures").join(&name)).expect("a file");
        let digest = Sha256::digest(&bytes);
        let digest: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        (name, digest)
    };
    let found: Vec<_> = names().into_iter().map(digest).collect();
    assert_eq!(listed, found);
}

/// `pages.txt` has what the page makes of each answer. After a change that is meant, `PHONE_JOURNEY_PAGES=write` writes it anew, and the
/// difference is read like any other code.
#[test]
fn every_recorded_answer_makes_its_page() {
    let mut pages = String::new();
    for name in names()
        .iter()
        .filter(|name| name.ends_with(".json") && !name.starts_with("participant-causes-v1/"))
    {
        let text = fs::read_to_string(here().join("fixtures").join(name)).expect("a file");
        let cases: Vec<Value> = serde_json::from_str(&text).expect("a list");
        for case in &cases {
            if let Some(shown) = shown(&Case::of(case)) {
                let at = case["computer"].as_str().unwrap_or("?");
                writeln!(
                    pages,
                    "== {name}: {} at {at}\n{}\n",
                    title(case),
                    shown.trim_end()
                )
                .expect("a text");
            }
        }
    }
    let path = here().join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_JOURNEY_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "another page:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

fn title(case: &Value) -> &str {
    let name = case["case"].as_str().or(case["op"].as_str());
    name.expect("each has one of the two")
}

/// One call. The two sorts of recordings write it down in different ways.
struct Case {
    is_at_the_old_computer: bool,
    operation: String,
    params: Value,
    reply: Value,
}

impl Case {
    fn of(case: &Value) -> Self {
        let read = |name: &str| {
            let text = case[name].as_str().unwrap_or("null");
            serde_json::from_str::<Value>(text).expect("JSON")
        };
        let is_at_the_old_computer = case["computer"] == "A";
        match case["op"].as_str() {
            Some(operation) => Self {
                is_at_the_old_computer,
                operation: operation.to_owned(),
                params: case["request"].clone(),
                reply: case["reply"].clone(),
            },
            None => {
                let request = read("request_bytes");
                Self {
                    is_at_the_old_computer,
                    operation: request["method"].as_str().expect("a call").to_owned(),
                    params: request["params"].clone(),
                    reply: read("reply_bytes"),
                }
            }
        }
    }

    fn end(&self) -> End {
        match self.reply["code"].as_str() {
            Some(code) => End::Refused {
                code: code.to_owned(),
                detail: (self.reply.get("detail")).map(|its| its.to_string().into()),
                message: self.reply["message"].as_str().map(str::to_owned),
            },
            None => done(&self.reply),
        }
    }
}

/// `None` for a call that this app doesn't make on this page.
fn shown(case: &Case) -> Option<String> {
    let result = &case.reply["result"];
    let mut text = String::new();
    match case.operation.as_str() {
        TARGETS => {
            let mut phone = Phone::new();
            phone.at_the_sheet(&case.reply);
            let sheet = phone.sheet();
            let List::Are(targets) = &sheet.list else {
                return Some(format!("{:?}", sheet.list));
            };
            for its in targets.iter() {
                let name = its.name.as_ref().map(|its| &*its.name);
                writeln!(text, "{}: {:?}", name.unwrap_or("no name"), its.says).expect("a text");
                let Costs {
                    is_not_connected,
                    out_of_reach,
                    waits_for,
                } = &its.costs;
                writeln!(text, "  not connected: {is_not_connected}, out of reach: {out_of_reach:?}, waits for {waits_for:?}")
                    .expect("a text");
            }
            let picked = sheet.picked.expect("one can be chosen");
            writeln!(text, "chosen: {}", picked.member).expect("a text");
        }
        MOVE => {
            let mut phone = Phone::started();
            phone.ends(case.end());
            match phone.page().start {
                Some(start) => writeln!(text, "{:?}", start.state).expect("a text"),
                None => text = moving(&phone),
            }
        }
        ABORT => {
            let cut = case.params["cut_id"].as_str().expect("a move");
            let mut phone = running(cut);
            phone.stops();
            phone.ends(case.end());
            if let Some(failed) = phone.page().stop {
                writeln!(text, "{failed:?}").expect("a text");
            }
            text += &moving(&phone);
        }
        MOVES if !case.is_at_the_old_computer => {
            text += "It isn't asked: only the computer that the Fonso leaves is.";
        }
        STATUS if !case.is_at_the_old_computer => {
            // The Fonso is being handed over, and this is what the one says that gets it.
            let cut = case.params["cut_id"].as_str().expect("a move");
            let mut phone = running(cut);
            phone.is_said(&record(cut, "published", &json!({})));
            phone.place(Some(B), Some(way(cut)));
            phone.says_of_it("home-pc", result);
            text = moving(&phone);
        }
        STATUS => text = each_place(result),
        MOVES => {
            for record in result["moves"].as_array().expect("a list") {
                writeln!(text, "{}:\n{}", record["cut_id"], each_place(record)).expect("a text");
            }
        }
        _ => return None,
    }
    Some(text)
}

/// A move that is followed, at its first step.
fn running(cut: &str) -> Phone {
    let mut phone = Phone::new();
    phone.place(Some(A), Some(way(cut)));
    phone.answers(MOVES, &moves(&[record(cut, "preparing", &json!({}))]));
    phone
}

fn recorded_participant_stop(file: &str, computer: &str) -> Value {
    let path = here().join("fixtures/agent-move-v1").join(file);
    let cases: Vec<Value> = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    cases
        .iter()
        .filter(|case| case["computer"] == computer)
        .map(Case::of)
        .find(|case| case.operation == STATUS)
        .unwrap()
        .reply["result"]
        .clone()
}

fn stopped_at(record: &Value) -> Phone {
    let mut phone = running(record["cut_id"].as_str().unwrap());
    phone.is_said(record);
    phone
}

fn cause_view<'a>(
    module: &'a str,
    computer: &'a ComputerKey,
    language: &str,
) -> phone_causes::View<'a> {
    phone_causes::View {
        module,
        computer: "studio",
        computer_id: Some(computer.as_str()),
        clock_ahead: None,
        app_version: "1",
        language: phone_causes::app_language(language),
        names: &(),
        fonso: Some(JUNIPER),
        may_unlock: false,
        may_install: false,
        changes: false,
        same_again: false,
    }
}

#[test]
fn a_stopped_move_keeps_the_causes_of_the_part_that_refused_and_explains_them() {
    let file = "import-participant-failed-causes.json";
    let record = recorded_participant_stop(file, "A");
    let receiver = recorded_participant_stop(file, "B");
    let refusal: Value = serde_json::from_str(include_str!(
        "../../fixtures/participant-causes-v1/refusal.json"
    ))
    .unwrap();
    // Both move records carry the original reason from the part that refused.
    assert_eq!(
        record["detail"]["detail"]["causes"],
        refusal["detail"]["causes"]
    );
    assert_eq!(
        receiver["detail"]["detail"]["causes"],
        refusal["detail"]["causes"]
    );
    let phone = stopped_at(&record);
    let card = phone.page().card.expect("the stopped card");
    let (computer, module, reasons) = phone
        .journey
        .stopped_reasons(&card)
        .expect("the nested causes");
    assert_eq!(module, "prefrontal");
    assert_eq!(computer.as_str(), "studio");
    assert_eq!(
        reasons.add_to(None)["causes"],
        record["detail"]["detail"]["causes"]
    );
    assert!(
        reasons
            .show_explanation(&cause_view(module, computer, "en"), None)
            .is_some()
    );
    assert_eq!(
        phone.page(),
        stopped_at(&recorded_participant_stop(
            "import-participant-failed.json",
            "A"
        ))
        .page()
    );
}

#[test]
fn stopped_move_causes_replace_only_the_general_reason() {
    let mut record = recorded_participant_stop("import-participant-failed-causes.json", "A");
    record["detail"]["detail"]["causes"] = json!([{"code":"no_model_available", "group":"other"}]);
    let phone = stopped_at(&record);
    let card = phone.page().card.expect("the stopped card");
    let (computer, module, reasons) = phone
        .journey
        .stopped_reasons(&card)
        .expect("the nested causes");
    let en = reasons
        .show_explanation(&cause_view(module, computer, "en"), None)
        .expect("the known reason");
    let de = reasons
        .show_explanation(&cause_view(module, computer, "de"), None)
        .expect("the known reason in German");
    assert_ne!(en.says, de.says);
    assert!(!en.can_try_again);
    assert_eq!(
        phone.page(),
        stopped_at(&recorded_participant_stop(
            "import-participant-failed.json",
            "A"
        ))
        .page()
    );
}

#[test]
fn a_truncated_participant_refusal_keeps_the_general_reason_without_details() {
    let record = recorded_participant_stop("import-participant-failed-truncated.json", "A");
    let phone = stopped_at(&record);
    let card = phone.page().card.expect("the stopped card");
    assert!(matches!(card.state, CardState::Stopped {
        why: WhyStopped::ByService(ref service, ServiceSaid::Refused), details: None,
    } if service.as_ref() == "prefrontal"));
    assert!(phone.journey.stopped_reasons(&card).is_none());
}

/// The record says the same wherever the Fonso is, and the page doesn't.
fn each_place(record: &Value) -> String {
    let mut phone = running(record["cut_id"].as_str().expect("a move"));
    phone.is_said(record);
    let mut text = String::new();
    for (words, on) in [
        ("on the old computer", Some(A)),
        ("on the new one", Some(B)),
        ("nobody knows where", None),
    ] {
        let moves = phone.fonso.clone().and_then(|its| its.now.moves);
        phone.place(on, moves);
        writeln!(text, "- {words}\n{}", moving(&phone).trim_end()).expect("a text");
    }
    text
}

fn moving(phone: &Phone) -> String {
    let Some(card) = phone.page().card else {
        return "no card\n".to_owned();
    };
    let to = card.to.map(|its| its.name.to_string());
    let mut text = format!("to {}: ", to.as_deref().unwrap_or("no name"));
    match card.state {
        CardState::Moves { steps, stuck, stop } => {
            writeln!(text, "{} {stop:?}", phone.marks()).expect("a text");
            for step in steps.iter().filter(|step| step.note.is_some()) {
                writeln!(text, "  {:?}: {:?}", step.what, step.note).expect("a text");
            }
            if let Some(stuck) = stuck {
                writeln!(text, "  {stuck:?}").expect("a text");
            }
        }
        state => writeln!(text, "{state:?}").expect("a text"),
    }
    text
}
