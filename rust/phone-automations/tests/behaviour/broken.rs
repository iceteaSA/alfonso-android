//! Computers that send nonsense. It costs as little as possible, and it's counted.

use crate::support::*;

#[test]
fn a_broken_row_costs_itself_and_is_counted() {
    let mut phone = Phone::new(1);
    let rows = [
        flow("a"),
        json!({"flow_id": "b"}),
        json!({"flow_id": "c", "state": 7}),
        json!({"state": "enabled"}),
        json!([]),
        with(
            flow("d"),
            json!({"title": 7, "purpose": [], "version": "one", "persona": 3, "params": 9, "last_run": "never",
            "when": [], "template": {}, "icon": "A Bell", "disabled": 1, "unknown": {"x": 1}}),
        ),
        flow("a"),
    ];
    phone.is_told(0, &snapshot("d1", &rows));
    let ids: Vec<_> = phone
        .cards()
        .iter()
        .map(|card| card.key.id.to_string())
        .collect();
    assert_eq!(ids, ["d", "a"]);
    assert!(matches!(
        phone.notes()[..],
        [Note::Unreadable { count: 5, .. }]
    ));
    // It comes back as one that can be read, and another one breaks.
    phone.is_told(
        0,
        &changes("d1", "d2", &[flow("b"), json!({"flow_id": "a"})], &["c"]),
    );
    assert!(phone.has(0, "b") && !phone.has(0, "a"));
    assert!(matches!(
        phone.notes()[..],
        [Note::Unreadable { count: 4, .. }]
    ));
}

/// A change without a name may be about anything that is held.
#[test]
fn a_change_that_does_not_say_what_it_is_about_opens_the_watch_anew() {
    for frame in [
        changes("d1", "d2", &[json!({"state": "enabled"})], &[]),
        bytes(&with(
            list(&[]),
            json!({"frame": "changes", "base": "d1", "digest": "d2", "gone": [7]}),
        )),
        bytes(&with(
            list(&[]),
            json!({"frame": "changes", "base": "d1", "digest": "d2"}),
        )),
        bytes(&json!({"frame": "snapshot", "digest": "d2"})),
        b"{".to_vec(),
    ] {
        let mut phone = Phone::new(1);
        phone.is_told(0, &snapshot("d1", &[flow("a")]));
        let watch = phone.watch(0);
        assert!(phone.all.told(watch, &frame, phone.now).is_some());
        phone.goes_on();
        assert_ne!(phone.watch(0), watch);
        assert!(phone.has(0, "a"));
    }
}

#[test]
fn an_unknown_frame_is_passed_over() {
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", &[flow("a")]));
    phone.is_told(0, &bytes(&json!({"frame": "greeting"})));
    phone.is_told(0, &changes("d1", "d2", &[flow("b")], &[]));
    assert_eq!(phone.cards().len(), 2);
}

#[test]
fn an_answer_that_is_none_leaves_the_list() {
    let no_watch = Offers {
        overview_watch: false,
        ..everything()
    };
    let mut phone = Phone::with_offers(&[no_watch]);
    phone.reads(0, &[flow("a")]);
    for body in ["", "[]", "{}", r#"{"flows": {}}"#, r#"{"result": 7}"#] {
        phone.waits(30 * SECOND);
        let ask = phone.takes(0, "flow.overview", "{}");
        let why = phone.hears(ask, Came::Answer(body.as_bytes()));
        assert!(why.is_some(), "{body}");
        assert!(phone.has(0, "a"));
        assert!(matches!(phone.notes()[..], [Note::Silent { .. }]));
    }
}

/// Ten thousand letters in a parameter: the search has the first 4,000 of a row, whatever they are in.
#[test]
fn long_texts_are_cut() {
    let mut phone = Phone::new(1);
    let words = |count: usize, last: &str| format!("{}{last}", "ab ".repeat(count));
    let row = json!({
        "title": "T".repeat(5_000), "purpose": words(3_000, ""),
        "params": {"one": words(1_330, "first"), "two": words(5, "second"), "three": words(3_333, "third")},
    });
    phone.is_told(0, &snapshot("d1", &[with(flow("a"), row)]));
    let card = phone.card(0, "a");
    assert_eq!(name_of(&card.name).chars().count(), 201);
    assert!(card.does.as_ref().unwrap().as_str().ends_with('…'));
    let finds = |word: &str| phone.page(search(word, Filter::default())).0.len();
    assert_eq!((finds("first"), finds("second"), finds("third")), (1, 0, 0));
}

#[test]
fn more_rows_than_anybody_has_are_counted() {
    let mut phone = Phone::new(1);
    let rows: Vec<Value> = (0..10_003).map(|index| flow(&index.to_string())).collect();
    phone.is_told(0, &snapshot("d1", &rows));
    let (lines, facts) = phone.page(home());
    assert_eq!(names(&lines).len(), 10_000);
    assert!(matches!(
        facts.notes[..],
        [Note::Unreadable { count: 3, .. }]
    ));
}
