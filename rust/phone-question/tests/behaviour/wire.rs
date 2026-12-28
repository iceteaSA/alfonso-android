//! What goes out and comes back, against what the service has recorded.

use phone_causes::fakes::without_causes;
use phone_question::{Answer, Command, Given, Recorded, TapEnd};
use serde_json::{Value, json};

use crate::support::sample;

fn is_like(command: &Command, path: &str) {
    let request = &sample(path)["request"];
    assert_eq!(request["method"], command.operation(), "{path}");
    let mut expected = request["params"].clone();
    // These two come later or not at all: pictures, and a note with which a question is dismissed.
    for name in ["attachments", "resolution"] {
        expected.as_object_mut().expect("params").remove(name);
    }
    let params: Value = serde_json::from_str(&command.params()).expect("JSON");
    assert_eq!(params, expected, "{path}");
}

#[test]
fn each_command_is_the_request_that_the_service_has_recorded() {
    is_like(
        &Command::Answer {
            question: "ask-photos".into(),
            revision: 1,
            answer: Answer::Words("Here are the photos.".into()),
            at: 2_000,
            photos: Vec::new(),
            notes: None,
        },
        "ask-dismiss-checked-v1/answer-two-photos-expected-revision.json",
    );
    is_like(
        &Command::AskBack {
            question: "<ask-with-agent-file>".into(),
            text: "Which tables does it touch?".into(),
            at: 2_000,
            photos: Vec::new(),
        },
        "ask-attachments-v1/clarification-after-agent-file.json",
    );
    let question = "ask-keep-example".into();
    let note = Some("Waits on the pricing decision.".into());
    is_like(
        &Command::Keep { question, note },
        "ask-keep-for-later-v1/keep-with-note.json",
    );
    let question = "ask-keep-example".into();
    is_like(
        &Command::Keep {
            question,
            note: None,
        },
        "ask-keep-for-later-v1/keep-without-note.json",
    );
    let question = "ask-keep-example".into();
    is_like(
        &Command::TakeBack { question },
        "ask-keep-for-later-v1/clear.json",
    );
    is_like(
        &Command::Dismiss {
            question: "ask-revised".into(),
            revision: 2,
            at: 2_000,
        },
        "ask-dismiss-checked-v1/dismiss-revised-at-2.json",
    );
}

#[test]
fn a_forms_answers_go_out_by_id_letter_for_letter() {
    let several = |own: Option<&str>| Given::Several {
        options: vec!["b".into(), "a".into()],
        own: own.map(Into::into),
    };
    let answers = [
        ("snake_case", Given::Option("the_option".into())),
        ("camelCase", Given::Text(String::new())),
        ("Mixed-Case.1", Given::Number(15.0)),
        ("share", Given::Number(0.25)),
        ("own", Given::Own("mine".into())),
        ("several", several(None)),
        ("several_own", several(Some("mine, too"))),
    ];
    let answers = answers.map(|(id, given)| (id.to_owned(), given));
    let command = Command::Answer {
        question: "ask".into(),
        revision: 3,
        answer: Answer::Form(answers.into_iter().collect()),
        at: 7,
        photos: Vec::new(),
        notes: None,
    };
    let params: Value = serde_json::from_str(&command.params()).expect("JSON");
    let expected = json!({
        "requestID": "ask", "expectedRevision": 3, "answeredAt": 7,
        "answers": {
            "snake_case": "the_option", "camelCase": "", "Mixed-Case.1": 15, "share": 0.25,
            "own": { "own": "mine" }, "several": ["b", "a"], "several_own": ["b", "a", { "own": "mine, too" }],
        },
    });
    assert_eq!(params, expected);
    // A whole number has no decimals, because some questions take only whole ones.
    assert!(command.params().contains(r#""Mixed-Case.1":15,"#));
}

fn read(value: &Value) -> Option<TapEnd> {
    TapEnd::read(value.to_string().as_bytes())
}

#[test]
fn each_recorded_reply_is_read() {
    let replies = sample("ask-form-v1/replies.json");
    let code = |end: Option<TapEnd>| match end {
        Some(TapEnd::Refused {
            code,
            record,
            errors,
        }) => (code, record.is_some(), errors.len()),
        other => panic!("{other:?}"),
    };
    assert!(matches!(
        read(&replies["persist_answer_success"]),
        Some(TapEnd::Recorded(Recorded::Question(_)))
    ));
    let table = [
        ("persist_answer_conflict", ("conflict", true, 0)),
        ("persist_answer_revised", ("ask_revised", true, 0)),
        (
            "persist_answer_invalid_answers",
            ("invalid_answers", false, 3),
        ),
        (
            "persist_answer_unknown_kind_sent",
            ("invalid_answers", false, 1),
        ),
    ];
    for (name, (word, has_record, errors)) in table {
        let expected = (word.to_owned(), has_record, errors);
        assert_eq!(code(read(&replies[name])), expected, "{name}");
    }

    let folder = |path: &str| read(&sample(path)["reply"]);
    for path in [
        "ask-attachments-v1/answer-two-photos.json",
        "ask-attachments-v1/review-verdict-photo.json",
        "ask-dismiss-checked-v1/dismiss-never-edited-at-1.json",
    ] {
        let end = folder(path);
        let is_recorded = matches!(end, Some(TapEnd::Recorded(Recorded::Question(_))));
        assert!(is_recorded, "{path}");
    }
    assert!(matches!(
        folder("ask-attachments-v1/clarification-one-photo.json"),
        Some(TapEnd::Recorded(Recorded::Thread(_)))
    ));
    assert!(matches!(
        folder("ask-keep-for-later-v1/keep-without-note.json"),
        Some(TapEnd::Recorded(Recorded::Kept(Some(_))))
    ));
    assert!(matches!(
        folder("ask-keep-for-later-v1/clear.json"),
        Some(TapEnd::Recorded(Recorded::Kept(None)))
    ));
    for (path, word) in [
        (
            "ask-keep-for-later-v1/refused-not-open.json",
            "ask_not_open",
        ),
        (
            "ask-attachments-v1/refused-policy.json",
            "attachments_not_supported_for_ask",
        ),
        (
            "ask-dismiss-checked-v1/refused-zero.json",
            "invalid_request",
        ),
    ] {
        assert_eq!(code(folder(path)), (word.to_owned(), false, 0), "{path}");
        let before = without_causes(&sample(path)["reply"]);
        assert_eq!(read(&before), folder(path), "{path}");
    }
    let stale = "ask-dismiss-checked-v1/dismiss-stale-refused.json";
    assert_eq!(
        read(&without_causes(&sample(stale)["reply"])),
        folder(stale)
    );
    assert_eq!(
        code(folder("ask-dismiss-checked-v1/dismiss-stale-refused.json")).0,
        "ask_revised"
    );
}

#[test]
fn a_reply_that_makes_no_sense_leaves_a_doubt() {
    for text in [
        "",
        "null",
        "[]",
        "{}",
        r#"{"ok":true}"#,
        r#"{"ok":"yes"}"#,
        r#"{"ok":false}"#,
    ] {
        assert_eq!(TapEnd::read(text.as_bytes()), None, "{text}");
    }
}
