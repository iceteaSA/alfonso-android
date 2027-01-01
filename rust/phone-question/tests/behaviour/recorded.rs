//! All records that the service has recorded: what the page shows, whole.

use std::fmt::Write as _;

use phone_question::{
    Answering, CannotAnswer, Event, FormField, NotYet, Opening, RecordedWhole, Settled, State,
};
use serde_json::{Value, json};

use crate::support::{Phone, STUDIO, answer, listed, opening, sample, with};

/// The record as the first reading brings it, for a page that was opened from an alert.
fn shown(record: &Value) -> Phone {
    let id = record["requestID"].as_str().expect("an id");
    let mut phone = Phone::opens(Opening {
        question: id.into(),
        ..opening(None)
    });
    let (reading, _) = phone.reading();
    phone.does(Event::Read(reading, answer(Some(record))));
    phone
}

/// Each file with the names of the records in it.
fn records() -> Vec<(String, Value)> {
    let mut records = Vec::new();
    let mut add = |name: &str, record: &Value| records.push((name.to_owned(), record.clone()));
    for (file, whole) in [
        (
            "ask-form-v1/records.json",
            sample("ask-form-v1/records.json"),
        ),
        (
            "ask-form-v1/legacy-records.json",
            sample("ask-form-v1/legacy-records.json"),
        ),
    ] {
        for (name, record) in whole.as_object().expect("records") {
            let record = record.get(0).unwrap_or(record);
            add(&format!("{file} {name}"), record);
        }
    }
    for path in [
        "ask-attachments-v1/ask-read-both.json",
        "ask-attachments-v1/ask-read-bytes-and-link.json",
        "ask-attachments-v1/ask-read-pictures.json",
        "ask-attachments-v1/ask-read-source-file.json",
        "ask-attachments-v1/read-parked-policy-ask.json",
        "ask-attachments-v1/read-review-ask.json",
        "ask-closed-v1/answered-form.json",
        "ask-closed-v1/answered-free-text.json",
        "ask-closed-v1/answered-option.json",
        "ask-closed-v1/answered-undelivered.json",
        "ask-closed-v1/auto-proceeded.json",
        "ask-closed-v1/cancelled-task-ended.json",
        "ask-closed-v1/cancelled-withdrawn.json",
        "ask-closed-v1/dismissed-with-note.json",
        "ask-dismiss-checked-v1/never-edited-read.json",
        "ask-dismiss-checked-v1/read-after-stale.json",
        "ask-keep-for-later-v1/get-kept.json",
        "ask-open-again-v1.1/get-closed.json",
        "ask-open-again-v1.1/get-reopened.json",
        "ask-open-again-v1.1/get-reopened-by-asker.json",
        "ask-open-again-v1.1/get-reopened-form.json",
        "ask-open-again-v1.1/get-parked.json",
    ] {
        add(path, &sample(path)["reply"]["result"]);
    }
    for name in [
        "pending-list",
        "list-after-parking",
        "list-reopened-by-asker",
    ] {
        let path = format!("ask-open-again-v1.1/{name}.json");
        let list = sample(&path);
        for row in list["reply"]["result"]
            .as_array()
            .expect("pending questions")
        {
            let id = row["requestID"].as_str().expect("an id");
            add(&format!("{path} {id}"), row);
        }
    }
    for path in [
        "ask-thread-delivered-v1/mixed-thread-not-landed.json",
        "ask-thread-delivered-v1/unconfirmed.json",
        "ask-thread-delivered-v1/watch-change-landed.json",
    ] {
        add(path, &sample(path)["get"]);
    }
    let path = "phone-watch-v1/ask.watch_pending_for_user/attachment-revised-twice.json";
    add(path, &sample(path)["changed"][0]["row"]);
    let heads = sample("ask-head-agent-v1/records.json");
    add(
        "ask-head-agent-v1/records.json worker",
        &heads["get"]["worker"],
    );
    let head = &heads["get"]["head_without_residence"];
    add("ask-head-agent-v1/records.json head", head);
    for name in ["get-open", "get-answered", "get-ended", "get-person"] {
        let path = format!("ask-recipient-v1/{name}.json");
        add(&path, &sample(&path)["reply"]["result"]);
    }
    records
}

/// `pages.txt` has the whole page for each record, in the words of `Debug`. After a change that is meant,
/// `PHONE_QUESTION_PAGES=write` writes it anew, and the difference is read like any other code.
#[test]
fn every_recorded_question_shows_its_page() {
    let mut pages = String::new();
    for (name, record) in records() {
        writeln!(pages, "== {name}\n{:#?}\n", shown(&record).page()).expect("a text");
    }
    let path = format!("{}/tests/behaviour/pages.txt", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("PHONE_QUESTION_PAGES").is_ok_and(|what| what == "write") {
        std::fs::write(&path, &pages).expect("it can be written");
    }
    let expected = std::fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("== ").zip(expected.split("== ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

/// A place on the page that is only half known would be wrong, so then the picture is placed when it has come.
#[test]
fn the_size_of_a_picture_is_known_whole_or_not_at_all() {
    let record = sample("ask-attachments-v1/ask-read-pictures.json")["reply"]["result"].clone();
    let pixels = |width: Value, height: Value| {
        let mut record = record.clone();
        let picture = record["attachments"][0].as_object_mut().unwrap();
        for (name, side) in [("width", width), ("height", height)] {
            picture.insert(name.to_owned(), side);
        }
        let phone = shown(&record);
        let about = phone.page().about.as_ref().unwrap();
        about.attachments[0].pixels
    };
    assert_eq!(pixels(json!(11), json!(6)), Some((11, 6)));
    for (width, height) in [
        (json!(11), json!(null)),
        (json!(0), json!(6)),
        (json!(11), json!(-6)),
        (json!(11), json!(4_294_967_296_u64)),
        (json!("11"), json!(6)),
    ] {
        assert_eq!(pixels(width, height), None);
    }
}

/// The bell's row and a reading of the same question show the same.
#[test]
fn a_row_of_the_list_opens_the_page_at_once() {
    for path in [
        "ask-keep-for-later-v1/pending-kept.json",
        "ask-dismiss-checked-v1/never-edited-list.json",
    ] {
        let row = &sample(path)["reply"]["result"][0];
        let phone = Phone::opens(Opening {
            question: row["requestID"].as_str().expect("an id").into(),
            ..opening(Some(listed(STUDIO, row)))
        });
        assert_eq!(*phone.state(), State::Open, "{path}");
        let mut page = shown(row).page().clone();
        page.number = phone.page().number;
        assert_eq!(*phone.page(), page, "{path}");
    }
}

#[test]
fn what_this_version_cannot_answer_is_shown_and_can_be_dismissed() {
    let kinds = sample("ask-form-v1/records.json")["kinds_get"].clone();
    let mut no_kind = kinds.clone();
    no_kind["rounds"][0]["questions"][1]["kind"] = Value::Null;
    let mut twice = kinds.clone();
    twice["rounds"][0]["questions"][1]["id"] = "route".into();
    let unreadable = [
        no_kind,
        twice,
        with(kinds.clone(), &json!({ "rounds": [] })),
        with(kinds.clone(), &json!({ "round": 7 })),
        with(kinds.clone(), &json!({ "answerKind": "drawing" })),
        with(kinds.clone(), &json!({ "askedAt": "yesterday" })),
        with(kinds.clone(), &json!({ "blocking": 3 })),
    ];
    let mut table: Vec<(Value, CannotAnswer)> = (unreadable.into_iter())
        .map(|record| (record, CannotAnswer::Unreadable))
        .collect();
    let of = |purpose: &str| with(kinds.clone(), &json!({ "purpose": purpose }));
    table.push((of("hire_decision"), CannotAnswer::Hiring));
    table.push((
        of("a_new_one"),
        CannotAnswer::OtherPurpose("a_new_one".into()),
    ));
    for (record, why) in table {
        let mut phone = shown(&record);
        let page = phone.page().clone();
        assert_eq!(page.state, State::Open, "{record}");
        assert_eq!(page.answering, Some(Answering::Cannot(why)), "{record}");
        let about = page.about.expect("the question");
        let question = about.question.as_ref().map(|its| its.plain());
        assert_eq!(question.as_deref(), Some("Plan the release"));
        assert_eq!(page.can.send, Err(NotYet::CannotAnswer));
        phone.taps_send().passes(1_000);
        phone.taps_send();
        assert_eq!(phone.actions, []);
        assert_eq!(
            phone.dismisses().1.operation(),
            "ask.resolve_user_ask_checked"
        );
    }
    for purpose in [
        "general",
        "campaign_approval",
        "provider_consent",
        "tool_permission",
    ] {
        assert_eq!(shown(&of(purpose)).page().can.send, Ok(()), "{purpose}");
    }
}

/// Without a readable revision nothing can say which version the person has seen.
#[test]
fn a_broken_revision_leaves_nothing_to_send() {
    for revision in [json!(0), json!("2"), json!(null), json!(-1), json!(1.5)] {
        let record = with(
            sample("ask-closed-v1/auto-proceeded.json")["reply"]["result"].clone(),
            &json!({ "revision": revision, "autoProceededAt": null }),
        );
        let phone = shown(&record);
        assert_eq!(
            phone.page().can.send,
            Err(NotYet::CannotAnswer),
            "{revision}"
        );
        assert_eq!(
            phone.page().can.dismiss,
            Err(NotYet::CannotAnswer),
            "{revision}"
        );
    }
}

/// Whatever a computer sends, the page opens or stays where it was.
#[test]
fn nothing_that_comes_makes_it_stumble() {
    let odd = [
        json!(null),
        json!(true),
        json!(-1),
        json!(1e300),
        json!(""),
        json!("x"),
        json!([]),
        json!([null, 1, "a", [[]]]),
        json!({}),
        json!({ "a": {} }),
    ];
    for (name, record) in records() {
        for member in record.as_object().expect("a record").keys() {
            for value in &odd {
                if member == "requestID" {
                    continue;
                }
                let changed = with(record.clone(), &json!({ member.as_str(): value }));
                let phone = shown(&changed);
                let is_there = matches!(phone.state(), State::Open | State::Settled(_));
                assert!(is_there, "{name} {member} {value}");
            }
        }
        // And each part of a form.
        let rounds = record.get("rounds").and_then(Value::as_array);
        for part in [
            "id",
            "kind",
            "title",
            "options",
            "recommended",
            "min",
            "step",
        ] {
            for value in odd.iter().filter(|_| rounds.is_some()) {
                let mut changed = record.clone();
                changed["rounds"][0]["questions"][0][part] = value.clone();
                shown(&changed);
            }
        }
    }
}

#[test]
fn an_answer_in_own_words_is_shown_beside_the_options() {
    let mut record = sample("ask-form-v1/records.json")["answered_get"].clone();
    let answers = &mut record["rounds"][0]["answers"];
    answers["route"]["value"] = json!({ "own": "Neither" });
    answers["platforms"]["value"] = json!(["mac", { "own": "And the web" }]);
    let phone = shown(&record);
    let State::Settled(Settled::Answered {
        answer: Some(RecordedWhole::Rounds(rounds)),
        ..
    }) = phone.state()
    else {
        panic!("{:?}", phone.state());
    };
    let text = format!("{:?}", rounds[0].items);
    assert!(
        text.contains(r#"labels: [], own: Some("Neither")"#),
        "{text}"
    );
    let both = r#"labels: ["Ship on Mac"], own: Some("And the web")"#;
    assert!(text.contains(both), "{text}");
}

#[test]
fn a_kind_from_a_newer_version_goes_ahead_with_its_recommendation() {
    let record = &sample("ask-form-v1/records.json")["unknown_kind_get"];
    let mut phone = shown(record);
    let field = &crate::support::row(phone.page(), "shade").field;
    let recommended = r##"{"hex":"#336699"}"##;
    assert_eq!(*field, FormField::Recommended(recommended.into()));
    let (_, command) = phone.sends();
    let params: Value = serde_json::from_str(&command.params()).expect("JSON");
    // The computer refuses any value for it, also the recommended one.
    assert_eq!(params["answers"], json!({ "note": "" }));
}
