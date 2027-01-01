//! The row that Agent Coordination draws for a question.

use std::sync::Arc;

use phone_display::{Form, Row, Shows};
use serde_json::{Value, json};

use crate::phone::{Phone, makers, want};
use crate::support::{Set, command, digest_of};

fn sample(file: &str) -> Value {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
    let bytes = std::fs::read(format!("{folder}/{file}.json")).expect("a sample");
    serde_json::from_slice(&bytes).expect("JSON")
}

/// The row of a question that was asked with two options.
fn row(tool: &Value, record: Value, completion: Option<Value>) -> Row {
    const PIN: &str = "tp2-95fbf787";
    let mut set = Set::default();
    let mut view = json!({
        "provider": "core", "recordSchema": tool["record_schema"], "reads": tool["reads"],
        "templateRevision": tool["template_revision"],
    });
    for name in ["row", "page"] {
        let template = &tool["template"][name];
        let digest = digest_of(template);
        view[name] = json!(digest);
        let body = json!({ "result": { "template": template } });
        (set.templates).insert(digest, serde_json::to_vec(&body).expect("JSON"));
    }
    set.views.insert(PIN.into(), view);
    let mut call = command(json!({
        "question": "Should I continue?", "options": ["Continue", "Wait"],
    }));
    call.record = Some(Arc::new(record));
    call.completion = completion.map(Arc::new);
    let mut phone = Phone::of(&set);
    phone.opens(&[PIN]);
    phone.shows_rows(vec![want("ask", Some(PIN), call, true)]);
    phone.comes_to_rest();
    phone.row("ask").clone()
}

/// The title of this row reads the record of the call outside of a slot. The makers' own check calls that an error, because such a title
/// would change after the row was drawn. So the row stays the plain one, and the page of the call isn't touched by it.
#[test]
fn a_row_whose_title_reads_the_record_isnt_drawn() {
    let tool = sample("tool-views-ask-v1-2026-12-26/tp2-95fbf787");
    let open = sample("tool-views-ask-v1/record-open");
    let answered = sample("tool-views-ask-v1/record-completed");
    for completion in [None, Some(answered)] {
        let row = row(&tool, open.clone(), completion);
        assert_eq!(row.card, None);
        assert_eq!(row.form, Form::plain(0));
    }
}

#[test]
fn the_recorded_question_changes_only_the_end_of_its_header_when_answered() {
    let tool = sample("tool-views-ask-v1/tp2-95fbf787");
    let open = sample("tool-views-ask-v1/record-open");
    let answered = sample("tool-views-ask-v1/record-completed");
    for (completion, expected) in [
        (None, "Waiting for another Fonso"),
        (Some(answered), "Answered: Continue"),
    ] {
        let card = makers(&row(&tool, open.clone(), completion));
        assert_eq!(card.title, "Asked a question");
        let end = card.end.expect("the slot shows the answer state");
        assert!(
            end.parts.iter().any(
                |part| matches!(&part.shows, Shows::Text(text) if text.source.text == expected)
            )
        );
    }
}
