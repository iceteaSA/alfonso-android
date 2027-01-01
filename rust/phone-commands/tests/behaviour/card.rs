//! The card: its values, and the previews in their order.

use phone_commands::{Came, ChoiceOption, Event, Field, Given, Order, PressId, PreviewState, Tone};
use serde_json::{Value, json};

use crate::support::{MINUTE, Phone, SECOND, STUDIO, asks, beds, came, entry, params, runs};

/// One value of each kind.
fn sow() -> Value {
    entry(
        "sow",
        "Sow",
        &["reversible"],
        json!([
            {"key": "count", "kind": "number", "label": "Count", "default": 20},
            {"key": "note", "kind": "text", "label": "Note", "default": "Early"},
            {"key": "bed", "kind": "choice", "label": "Bed", "default": "a",
                "options": [{"value": "a", "label": "Bed A"}, {"value": "b", "label": "Bed B"}]},
            {"key": "deep", "kind": "toggle", "label": "Deep", "default": false},
            {"key": "who", "kind": "agent", "label": "Who", "default": "Juniper"},
        ]),
    )
}

fn ready() -> Phone {
    Phone::with_card(&sow(), &beds("v1", 1))
}

/// What the next preview is asked for with.
fn args(phone: &mut Phone) -> Value {
    phone.wait(400);
    params(&phone.asked().params)["args"].clone()
}

#[test]
fn its_values_stand_there_with_their_defaults_and_none_of_them_is_sent() {
    let sow = sow();
    let mut phone = Phone::with(std::slice::from_ref(&sow));
    phone.picks(&sow);
    let ask = phone.asked();
    assert_eq!(
        (ask.service, ask.operation),
        ("occipital", "commands.preview")
    );
    assert_eq!(params(&ask.params)["args"], json!({}));
    let fields: Vec<_> = phone.card().rows.into_iter().map(|row| row.field).collect();
    let option = |value: &str, label: &str| ChoiceOption {
        value: value.into(),
        label: label.into(),
    };
    let wanted = [
        Field::Number("20".into()),
        Field::Text("Early".into()),
        Field::Choice {
            options: vec![option("a", "Bed A"), option("b", "Bed B")],
            chosen: Some("a".into()),
        },
        Field::Switch(false),
        Field::Fonso("Juniper".into()),
    ];
    assert_eq!(fields, wanted);
}

#[test]
fn only_what_was_changed_is_sent_and_the_default_is_no_change() {
    let mut phone = ready();
    let set = |phone: &mut Phone, key: &str, given| {
        phone.event(Event::Set {
            key: key.into(),
            given,
        });
    };
    set(&mut phone, "count", Given::Text("21".into()));
    set(&mut phone, "bed", Given::Choice("b".into()));
    set(&mut phone, "deep", Given::Switch(true));
    assert_eq!(
        args(&mut phone),
        json!({"count": 21, "bed": "b", "deep": true})
    );
    set(&mut phone, "count", Given::Text("20.0".into()));
    set(&mut phone, "note", Given::Text(String::new()));
    set(&mut phone, "who", Given::Text("Lark".into()));
    set(&mut phone, "deep", Given::Switch(false));
    set(&mut phone, "bed", Given::Choice("a".into()));
    assert_eq!(
        args(&mut phone),
        json!({"note": "", "who": "Lark"}),
        "an empty text is a value"
    );
}

#[test]
fn numbers_are_read_in_the_signs_of_the_phones_language() {
    for (text, number) in [
        ("12", json!(12)),
        ("0", json!(0)),
        ("-3", json!(-3)),
        ("2.5", json!(2.5)),
        (".5", json!(0.5)),
        ("5.", json!(5)),
        ("1e3", json!(1000)),
        ("007", json!(7)),
    ] {
        let mut phone = ready();
        phone.sets("count", text);
        assert_eq!(args(&mut phone), json!({ "count": number }), "{text}");
    }
    for text in [
        "x", "1 2", "1,5", "1.2.3", ".", "-", "1e", "1e9999", "inf", "nan", "0x1", "--1",
    ] {
        let mut phone = ready();
        phone.sets("count", text);
        assert_eq!(phone.wait(MINUTE), [], "{text}");
        let card = phone.card();
        assert!(card.rows[0].is_not_taken, "{text}");
        assert_eq!(card.preview.state, PreviewState::NeedsValues);
        assert!(!phone.is_on());
    }
    let now = phone_commands::Now { steady: 0, real: 0 };
    let mut phone = ready();
    phone.commands = phone_commands::Commands::start(Vec::new(), ',', now).0;
    phone.now = 0;
    phone.event(Event::Session(STUDIO.into(), true));
    phone.event(Event::Open(crate::support::chat("ses_1")));
    phone.event(Event::Quiet);
    phone.tells_the_subject();
    let half = entry(
        "half",
        "Half",
        &["reversible"],
        json!([
        {"key": "part", "kind": "number", "label": "Part", "default": 0.5}]),
    );
    phone.answers(&json!({"commands": [half]}));
    phone.picks(&half);
    assert_eq!(phone.card().rows[0].field, Field::Number("0,5".into()));
    phone.sets("part", "1,5");
    assert_eq!(args(&mut phone), json!({"part": 1.5}));
}

#[test]
fn a_value_that_is_needed_is_waited_for() {
    let plant = entry(
        "plant",
        "Plant",
        &["reversible"],
        json!([
            {"key": "who", "kind": "agent", "label": "Who"},
            {"key": "deep", "kind": "toggle", "label": "Deep"},
            {"key": "note", "kind": "text", "label": "Note", "default": "Early"},
            {"key": "bed", "kind": "choice", "label": "Bed", "options": [{"value": "a", "label": "Bed A"}]},
        ]),
    );
    let mut phone = Phone::with(std::slice::from_ref(&plant));
    phone.picks(&plant);
    assert!(asks(&phone.said).is_empty());
    assert_eq!(phone.card().preview.state, PreviewState::NeedsValues);
    assert!(
        phone.card().rows.iter().all(|row| !row.is_not_taken),
        "it's only missing"
    );
    phone.sets("who", "Lark");
    phone.event(Event::Set {
        key: "bed".into(),
        given: Given::Choice("a".into()),
    });
    // The switch has no default either. It shows "off", and what it shows is sent.
    assert_eq!(
        args(&mut phone),
        json!({"who": "Lark", "deep": false, "bed": "a"})
    );
    phone.sets("who", "");
    assert_eq!(phone.card().preview.state, PreviewState::NeedsValues);
    assert_eq!(phone.wait(MINUTE), []);
    phone.sets("who", &"x".repeat(129));
    assert!(phone.card().rows[0].is_not_taken);
}

#[test]
fn a_preview_waits_for_four_hundred_milliseconds_of_quiet() {
    let mut phone = ready();
    phone.sets("count", "1");
    assert_eq!(phone.wait(399), []);
    phone.sets("count", "12");
    assert_eq!(phone.wait(399), []);
    assert_eq!(phone.card().preview.state, PreviewState::Reads);
    assert_eq!(
        phone.card().preview.shown,
        None,
        "the last one was about 20"
    );
    assert_eq!(args(&mut phone), json!({"count": 12}));
    // The same once more is no change.
    phone.sets("count", "12");
    assert_eq!(phone.said, []);
}

/// On the iPhone an older preview that came after a newer one had put its facts under the new values.
#[test]
fn two_previews_whose_answers_come_swapped() {
    let mut phone = ready();
    phone.sets("count", "1");
    phone.wait(400);
    let first = phone.asked();
    phone.sets("count", "2");
    assert_eq!(phone.said, [Order::Forget(first.id)]);
    phone.wait(400);
    let second = phone.asked();
    phone.hears(second.id, came(&beds("for 2", 2)));
    phone.hears(first.id, came(&beds("for 1", 1)));
    assert_eq!(phone.shown().facts[0].text.as_deref(), Some("2"));
    phone.presses(5);
    assert_eq!(phone.run().preview, "for 2");
    assert_eq!(params(phone.run().args.get()), json!({"count": 2}));

    // The older one alone doesn't stand there either.
    let mut phone = ready();
    phone.sets("count", "1");
    phone.wait(400);
    let first = phone.asked();
    phone.sets("count", "2");
    phone.wait(400);
    phone.hears(first.id, came(&beds("for 1", 1)));
    assert_eq!(phone.card().preview.shown, None);
    assert!(!phone.is_on());
}

#[test]
fn a_value_that_the_service_refuses_marks_its_row() {
    let refused = |field: &str, code: &str| Came::Refused {
        code: code.into(),
        detail: Some(format!(r#"{{"field":"{field}"}}"#).into_bytes()),
    };
    let mut phone = ready();
    phone.sets("count", "13");
    phone.wait(400);
    let id = phone.asked().id;
    phone.hears(id, refused("args.count", "invalid_params"));
    let marked: Vec<_> = phone
        .card()
        .rows
        .iter()
        .map(|row| row.is_not_taken)
        .collect();
    assert_eq!(marked, [true, false, false, false, false]);
    assert_eq!(phone.card().preview.state, PreviewState::NeedsValues);
    assert!(!phone.is_on());
    // Coming back doesn't ask with the same value again, and another value doesn't make this one better.
    phone.event(Event::Front(false));
    assert_eq!(phone.event(Event::Front(true)), []);
    phone.sets("note", "Late");
    assert_eq!(phone.wait(SECOND), []);
    phone.sets("count", "14");
    assert_eq!(args(&mut phone), json!({"count": 14, "note": "Late"}));

    // Only exactly the name of a value is about a row.
    for (field, code) in [
        ("count", "invalid_params"),
        ("args.other", "invalid_params"),
        ("args.count", "unknown_command"),
    ] {
        let id = phone.asked().id;
        phone.hears(id, refused(field, code));
        let card = phone.card();
        assert!(
            card.rows.iter().all(|row| !row.is_not_taken),
            "{field} {code}"
        );
        assert_eq!(card.preview.state, PreviewState::Failed);
        assert!(!phone.is_on());
        phone.event(Event::Front(false));
        phone.event(Event::Front(true));
    }
}

#[test]
fn it_is_read_again_when_the_person_comes_back() {
    let mut phone = ready();
    phone.event(Event::Front(false));
    phone.event(Event::Front(true));
    let id = phone.asked().id;
    assert_eq!(
        phone.shown().facts[0].text.as_deref(),
        Some("1"),
        "it stays"
    );
    assert!(!phone.is_on(), "and a newer one is on its way");
    // Nobody looks, so nothing is read, and what was asked for doesn't count.
    assert_eq!(phone.event(Event::Front(false)), [Order::Forget(id)]);
    assert_eq!(phone.wait(MINUTE), []);
    phone.event(Event::Front(true));
    phone.answers(&beds("v2", 2));
    assert!(phone.is_on());
    // The chat goes on, and that alone reads nothing.
    phone.event(Event::Quiet);
    assert_eq!(phone.wait(10 * MINUTE), []);
}

#[test]
fn one_that_could_not_be_read_comes_with_the_connection() {
    let mut phone = ready();
    phone.sets("count", "1");
    phone.wait(400);
    let id = phone.asked().id;
    phone.hears(id, Came::Nothing);
    assert_eq!(phone.card().preview.state, PreviewState::Failed);
    phone.event(Event::Session(STUDIO.into(), false));
    phone.event(Event::Session(STUDIO.into(), true));
    // It never comes.
    phone.asked();
    phone.wait(30 * SECOND);
    assert_eq!(phone.card().preview.state, PreviewState::Failed);
    phone.event(Event::Session(STUDIO.into(), false));
    phone.sets("count", "2");
    assert_eq!(phone.wait(MINUTE), []);
    assert_eq!(
        phone.card().preview.state,
        PreviewState::Failed,
        "nothing is on its way"
    );
    phone.event(Event::Session(STUDIO.into(), true));
    phone.answers(&beds("v2", 2));
    assert!(phone.is_on());
}

#[test]
fn only_an_answer_that_is_a_preview_counts() {
    for odd in [
        json!([]),
        json!({"available": true}),
        json!({"version": "", "available": true}),
        json!({"version": "é", "available": true}),
        json!({"version": "x".repeat(129), "available": true}),
        json!({"version": "v1", "available": "yes"}),
    ] {
        let phone = Phone::with_card(&sow(), &odd);
        assert_eq!(phone.card().preview.state, PreviewState::Failed, "{odd}");
        assert!(!phone.is_on());
    }
}

#[test]
fn one_that_says_no_has_nothing_to_press() {
    let no = json!({"version": "v1", "available": false, "reason": "asleep"});
    let mut phone = Phone::with_card(&sow(), &no);
    assert_eq!(phone.shown().reason.as_deref(), Some("asleep"));
    assert!(!phone.is_on());
    assert_eq!(phone.presses(5), []);
}

#[test]
fn a_fact_that_the_library_refuses_costs_only_itself() {
    let preview = json!({"version": "v1", "available": true, "facts": [
        {"label": "Beds", "value": 3, "noun": "beds"},
        {"label": "Secret", "value": "words of nobody"},
        {"label": "Both", "value": 1, "state": "ready"},
        "odd",
        {"label": "Errors", "value": 2, "tone": "danger"},
        {"label": "Map", "state": "building", "progress": 0.4},
    ], "table": {"columns": ["Now", "After"], "rows": [
        {"label": "Beds", "cells": [{"value": 1}, {"value": 2}]},
        {"label": "Odd", "cells": [{"value": 1, "label": "x"}, {"value": true}]},
        {"label": "Short", "cells": [{"value": 1}]},
        "odd",
    ]}, "figure": {"label": "Wet", "value": 0.28, "was": 0.42, "unit": "ratio"}});
    let phone = Phone::with_card(&sow(), &preview);
    let shown = phone.shown();
    let facts: Vec<_> = (shown.facts.iter())
        .map(|fact| (&fact.label[..], fact.text.as_deref(), fact.tone))
        .collect();
    let wanted = [
        ("Beds", Some("3 beds"), Tone::Neutral),
        ("Secret", None, Tone::Neutral),
        ("Both", None, Tone::Neutral),
        ("", None, Tone::Neutral),
        ("Errors", Some("2"), Tone::Danger),
        ("Map", Some("Building, 40%"), Tone::Info),
    ];
    assert_eq!(facts, wanted);
    let table = shown.table.expect("a table");
    let cells: Vec<Vec<_>> = (table.rows.iter())
        .map(|row| row.cells.iter().map(|cell| cell.text.as_deref()).collect())
        .collect();
    // With one cell for two columns nobody knows which it is.
    assert_eq!(cells, [[Some("1"), Some("2")], [None, None], [None, None]]);
    let figure = shown.figure.expect("a figure");
    assert_eq!(
        (figure.then.text.as_deref(), figure.was.as_deref()),
        (Some("28%"), Some("42%"))
    );
}

#[test]
fn only_exact_endpoints_say_zero_or_one_hundred_percent() {
    for (value, expected) in [
        (0.0, "0%"),
        (0.00101010101010101, "<1%"),
        (0.01, "1%"),
        (0.5, "50%"),
        (0.99, "99%"),
        (0.995, ">99%"),
        (1.0, "100%"),
        (1.001, ">100%"),
    ] {
        let preview = json!({
            "version": "v1", "available": true,
            "facts": [{"label": "Map", "state": "building", "progress": 0.995}],
            "figure": {"label": "Usage", "unit": "ratio", "value": value, "was": 0.001}
        });
        let phone = Phone::with_card(&sow(), &preview);
        let shown = phone.shown();
        assert_eq!(shown.facts[0].text.as_deref(), Some("Building, >99%"));
        let figure = shown.figure.expect("a figure");
        assert_eq!(figure.then.text.as_deref(), Some(expected), "{value}");
        assert_eq!(figure.was.as_deref(), Some("<1%"));
    }
}

#[test]
fn a_command_that_goes_takes_its_reading_along() {
    let mut phone = Phone::with(&[sow()]);
    phone.picks(&sow());
    let id = phone.asked().id;
    assert_eq!(phone.event(Event::Drop), [Order::Forget(id)]);
    assert_eq!(phone.hears(id, came(&beds("v1", 1))), []);
    assert_eq!(phone.page().card, None);
    assert_eq!(phone.commands.wake_at(), None);
}

#[test]
fn no_words_of_the_person_get_into_a_log() {
    let secret = "Lighthouse";
    let mut phone = ready();
    let given = Given::Text(secret.into());
    let events = [
        Event::Draft {
            text: secret.into(),
            has_more: false,
        },
        Event::Set {
            key: "note".into(),
            given,
        },
    ];
    for event in events {
        assert!(!format!("{event:?}").contains(secret));
        phone.event(event);
    }
    phone.wait(400);
    assert!(phone.asked().params.contains(secret));
    assert!(!format!("{:?}", phone.said).contains(secret));
    phone.answers(&beds("v1", 1));
    phone.presses(5);
    assert!(phone.run().args.get().contains(secret));
    assert!(!format!("{:?}", phone.said).contains(secret));
    let answer = came(&json!({ "outcome": secret }));
    assert!(!format!("{:?}", Event::Heard(first_id(), answer)).contains(secret));
    let end = crate::support::said(&json!({ "outcome": secret }));
    assert!(!format!("{:?}", Event::Ended(PressId(5), end)).contains(secret));
    assert!(runs(&phone.said).len() == 1);
}

fn first_id() -> phone_commands::AskId {
    let mut phone = Phone::new();
    phone.event(Event::Session(STUDIO.into(), true));
    phone.event(Event::Open(crate::support::chat("ses_1")));
    phone.event(Event::Quiet);
    phone.asked().id
}

/// Somebody can write a whole page into the app's record. What the person has typed mustn't stand there.
#[test]
fn what_was_typed_is_in_no_record() {
    for field in [Field::Text, Field::Number, Field::Fonso] {
        let shown = format!("{:?}", field("my words".into()));
        assert!(!shown.contains("my words"), "{shown}");
    }
}
