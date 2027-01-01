//! What Fonsos can set up: the templates of all computers, and the page of one.

use crate::support::*;

fn copy(id: &str, template: &str) -> Value {
    with(flow(id), json!({"template": template}))
}

fn templates() -> Value {
    json!({"templates": [
        {"name": "remind-at", "title": "Reminders", "purpose": "It reminds a Fonso once.", "icon": "bell", "version": 2,
            "copies": 41, "made_by": {"agents": true}, "params": [
                {"name": "at", "title": "When", "type": "timestamp", "max_ahead": "365d", "required": true},
                {"name": "text", "type": "string", "required": true},
                {"name": "tone", "title": "Tone", "type": "enum", "values": ["short", "long"], "labels": {"long": "Detailed"},
                    "required": false},
                {"name": "limit", "type": "integer", "min": 1, "max": 5, "required": true}]},
        {"name": "board-tidy", "title": "Tidy the board", "purpose": "It tidies.", "icon": "broom", "version": 1, "copies": 2,
            "made_by": {"personas": ["alfonso"], "persona_titles": {"alfonso": "Alfonso"}}, "params": []},
        {"title": "A template without a name"},
    ]})
}

/// A flow belongs to its computer, also when another one has the same id.
#[test]
fn the_same_id_on_two_computers_is_two_automations() {
    let mut phone = Phone::new(2);
    phone.is_told(0, &snapshot("d1", &[flow("a")]));
    phone.is_told(1, &snapshot("d1", &[paused("a")]));
    assert_eq!(phone.cards().len(), 2);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    assert_eq!(call.computer, computer(0));
    assert_eq!(phone.card(1, "a").tapped, None);
}

#[test]
fn templates_of_all_computers_are_one_list() {
    let mut phone = Phone::new(2);
    phone.is_told(0, &snapshot("d1", &[]));
    phone.is_told(1, &snapshot("d1", &[]));
    phone.answers(0, "flow.templates", "{}", &templates());
    let newer = json!({"name": "remind-at", "title": "Reminder", "version": 3, "copies": 4});
    phone.answers(1, "flow.templates", "{}", &json!({"templates": [newer]}));
    let view = |search: &str| View::Templates {
        search: search.to_owned(),
    };
    let (lines, facts) = phone.page(view(""));
    assert_eq!(told(&lines), ["Reminder (45)", "Tidy the board (2)"]);
    assert!(matches!(
        facts.notes[..],
        [Note::TemplatesUnreadable { count: 1, .. }]
    ));
    let card = |line: &Line| match &line.shows {
        Shows::Template(card, _) => card.clone(),
        other => panic!("no template: {other:?}"),
    };
    let (reminder, tidy) = (card(&lines[0]), card(&lines[1]));
    assert_eq!(
        (reminder.version, reminder.computer.clone()),
        (Some(3), None)
    );
    assert_eq!(reminder.makers, Makers::NoFonso);
    assert_eq!(tidy.computer.as_ref().unwrap().name, text("studio"));
    assert!(matches!(&tidy.makers, Makers::Personas(all) if &*all[0].id == "alfonso"));
    assert_eq!(told(&phone.page(view("alfonso")).0), ["Tidy the board (2)"]);
    let (lines, facts) = phone.page(view("harbor"));
    assert_eq!((lines.len(), facts.empty), (0, Some(Empty::NoHits)));
}

#[test]
fn a_template_has_its_newest_copies() {
    let mut phone = Phone::new(1);
    let ran = |id: &str, at: i64| {
        with(
            copy(id, "remind-at"),
            json!({"last_run": {"at_ms": at, "outcome": "succeeded"}}),
        )
    };
    let waits = |id: &str, at: &str| reminder(id, at, "x");
    let rows = [
        copy("a", "remind-at"),
        waits("b", "2027-12-27T09:00:00Z"),
        waits("c", "2027-05-01T18:00:00Z"),
        ran("d", 5),
        ran("e", 9),
        copy("f", "pr-watch"),
    ];
    phone.is_told(0, &snapshot("d1", &rows));
    phone.answers(0, "flow.templates", "{}", &templates());
    let view = View::Template(text("remind-at"));
    let newest = |phone: &Phone| -> Vec<_> {
        let lines = phone.page(view.clone()).0;
        lines
            .iter()
            .map(|line| card_of(line).key.id.to_string())
            .collect()
    };
    assert_eq!(newest(&phone), ["e", "d", "c"]);
    phone.is_told(0, &changes("d1", "d2", &[], &["d", "e"]));
    assert_eq!(newest(&phone), ["c", "b", "a"]);
    let Head::Template(Some(page)) = phone.page(view).1.head else {
        panic!("a template");
    };
    assert_eq!(page.card.made, 41);
    assert_eq!(page.kind, Some(text("remind-at")));
    let asks: Vec<_> = page.asks_for.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(asks, ["When", "text", "Tone", "limit"]);
    assert_eq!(
        page.asks_for[0].kind,
        ParamKind::Moment {
            within: Some(365 * 86_400)
        }
    );
    assert_eq!(
        page.asks_for[1].kind,
        ParamKind::Other {
            word: Some(text("string"))
        }
    );
    let ParamKind::Choice(choices) = &page.asks_for[2].kind else {
        panic!("a choice");
    };
    let choices: Vec<_> = choices.iter().map(TheirWords::as_str).collect();
    assert_eq!(
        (choices, page.asks_for[2].required),
        (vec!["short", "Detailed"], false)
    );
    assert_eq!(
        page.asks_for[3].kind,
        ParamKind::Number {
            min: Some(1),
            max: Some(5)
        }
    );
    let (lines, facts) = phone.page(View::Template(text("nothing")));
    assert!(lines.is_empty() && facts.head == Head::Template(None));
}

#[test]
fn template_duration_compares_exact_values_without_changing_units() {
    use DurationUnit::{Days, Hours, Minutes, Seconds};

    let bound = |count, unit| DurationBound { count, unit };
    let cases = [
        ("000000060s", "1m", bound(60, Seconds), bound(1, Minutes)),
        ("24h", "1d", bound(24, Hours), bound(1, Days)),
        (
            "61s",
            "999999999d",
            bound(61, Seconds),
            bound(999_999_999, Days),
        ),
        (
            "999999998d",
            "999999999d",
            bound(999_999_998, Days),
            bound(999_999_999, Days),
        ),
    ];
    let params = cases.map(|(min, max, _, _)| {
        json!({
            "type": "duration", "name": "every", "min": min, "max": max,
        })
    });
    let page = template_with_parameters(&params);
    assert_eq!(page.asks_for.len(), cases.len());
    for (ask, (low, high, min, max)) in page.asks_for.iter().zip(cases) {
        assert_eq!(
            ask.kind,
            ParamKind::Duration { min, max },
            "{low} to {high}"
        );
    }
}

#[test]
fn template_duration_leaves_bad_and_future_parameters_visible() {
    let base =
        json!({ "type": "duration", "name": "every", "required": false, "min": "1m", "max": "1d" });
    let mut params = vec![without(base.clone(), "min"), without(base.clone(), "max")];
    params.extend([
        with(base.clone(), json!({"min": null})),
        with(base.clone(), json!({"max": 86400})),
        with(base.clone(), json!({"max": "0d"})),
        with(base.clone(), json!({"min": "2m", "max": "119s"})),
        with(base.clone(), json!({"min": "25h"})),
    ]);
    for value in [
        "",
        "m",
        "0m",
        "59s",
        "0000000001m",
        "99999999999999999999d",
        "1.5m",
        "-1m",
        "+1m",
        " 1m",
        "1m ",
        "1 m",
        "1h1m",
        "60000ms",
        "1w",
        "1M",
        "١m",
    ] {
        params.push(with(base.clone(), json!({"min": value})));
    }
    params.push(with(base, json!({"type": "future"})));

    let page = template_with_parameters(&params);
    assert_eq!(page.asks_for.len(), params.len());
    for (ask, param) in page.asks_for.iter().zip(params) {
        assert_eq!(ask.title.as_str(), "every");
        assert!(!ask.required);
        assert_eq!(
            ask.kind,
            ParamKind::Other {
                word: param["type"].as_str().map(text)
            },
            "{param}"
        );
    }
}

fn template_with_parameters(params: &[Value]) -> std::sync::Arc<TemplatePage> {
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", &[]));
    phone.answers(
        0,
        "flow.templates",
        "{}",
        &json!({"templates": [{"name": "interval", "params": params}]}),
    );
    let Head::Template(Some(page)) = phone.page(View::Template(text("interval"))).1.head else {
        panic!("missing template");
    };
    page
}

#[test]
fn a_computer_without_templates_says_so_only_there() {
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", &[copy("a", "remind-at")]));
    let ask = phone.takes(0, "flow.templates", "{}");
    phone.hears(ask, Came::Refused("not_permitted", None));
    assert_eq!(phone.notes(), []);
    let view = View::Templates {
        search: String::new(),
    };
    let (_, facts) = phone.page(view);
    assert!(matches!(facts.notes[..], [Note::NoTemplates { .. }]));
    assert_eq!(facts.empty, Some(Empty::NotKnown));
    phone.waits(10 * MINUTE);
    assert!(phone.asks.is_empty());
}

/// "No automations" is said only when it's true.
#[test]
fn an_empty_page_says_why() {
    let mut phone = Phone::new(2);
    let empty = |phone: &Phone| phone.page(home()).1.empty;
    phone.is_told(0, &snapshot("d1", &[]));
    assert_eq!(empty(&phone), Some(Empty::Reading));
    phone.is_told(1, &snapshot("d1", &[]));
    assert!(matches!(empty(&phone), Some(Empty::NothingYet(_))));
    phone.is_told(1, &snapshot("d2", &[json!({"flow_id": "a"})]));
    assert_eq!(empty(&phone), Some(Empty::NotKnown));
    phone.is_told(1, &snapshot("d3", &[]));
    phone.is_away(1, Reach::Silent);
    assert_eq!(empty(&phone), Some(Empty::NotKnown));
}

#[test]
fn two_computers_with_one_name_have_a_mark() {
    let mut phone = Phone::new(2);
    let same = [0, 1].map(|index| Computer {
        key: computer(index),
        name: "studio".into(),
    });
    phone.all.set_computers(same.to_vec());
    phone.is_told(0, &snapshot("d1", &[flow("a")]));
    let mark = phone.card(0, "a").computer.as_ref().unwrap().mark.clone();
    assert_eq!(mark.as_deref(), Some("key-of-s"));
    // One that isn't paired any more takes everything with it.
    phone.all.set_computers(vec![same[1].clone()]);
    phone.watches.retain(|(_, on, _)| *on == computer(1));
    assert!(phone.cards().is_empty());
}
