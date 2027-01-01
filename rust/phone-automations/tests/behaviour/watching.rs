//! The watch that keeps a list right: its frames, its ends, and what is done when there is none.

use crate::support::*;

#[test]
fn a_watch_with_changes_is_opened_for_each_computer_and_nothing_else_is_read() {
    let phone = Phone::new(2);
    for index in 0..2 {
        assert_eq!(phone.watch_params(index), r#"{"changes":true}"#);
        assert_eq!(phone.asked(index, "flow.templates", "{}").len(), 1);
        assert_eq!(phone.asked(index, "flow.overview", "").len(), 0);
    }
    let (lines, facts) = phone.page(home());
    assert_eq!((lines.len(), facts.empty), (0, Some(Empty::Reading)));
    assert!(matches!(
        facts.notes[..],
        [Note::NotYetRead { .. }, Note::NotYetRead { .. }]
    ));
}

#[test]
fn changes_are_put_over_the_list() {
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", &[flow("a"), flow("b"), flow("c")]));
    assert_eq!(phone.page(home()).1.notes[..], []);
    phone.is_told(0, &changes("d1", "d2", &[paused("b"), flow("d")], &["a"]));
    phone.is_told(0, &changes("d2", "d3", &[flow("e")], &[]));
    let ids: Vec<_> = phone
        .cards()
        .iter()
        .map(|card| card.key.id.to_string())
        .collect();
    assert_eq!(
        ids,
        ["c", "d", "e", "b"],
        "what is paused stands on a page of its own"
    );
    assert_eq!(phone.card(0, "b").standing, Standing::Paused { by: None });
    assert!(phone.asked(0, "flow.overview", "").is_empty());
}

#[test]
fn changes_to_another_list_open_the_watch_anew_and_the_page_stays() {
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", &[flow("a")]));
    let first = phone.watch(0);
    let why = phone
        .all
        .told(first, &changes("other", "d2", &[], &["a"]), phone.now);
    assert!(why.is_some());
    phone.goes_on();
    let second = phone.watch(0);
    assert_ne!(first, second);
    assert!(phone.has(0, "a"));
    // What the closed watch still sends doesn't count.
    assert_eq!(phone.all.told(first, &snapshot("d3", &[]), phone.now), None);
    assert!(phone.has(0, "a"));
    phone.is_told(0, &snapshot("d2", &[flow("b")]));
    assert!(!phone.has(0, "a") && phone.has(0, "b"));
}

/// A computer that sends nothing but nonsense isn't asked without end, and its list is read in between.
#[test]
fn a_watch_that_ends_at_once_rests_longer_and_longer() {
    let mut phone = Phone::new(1);
    let begin = phone.now.steady;
    let mut opened = Vec::new();
    for _ in 0..10 {
        opened.push((phone.now.steady - begin) / SECOND);
        phone.watch_ends(0, WatchEnd::Ended);
        while phone.watches.is_empty() {
            let at = phone.all.wake_at().expect("it comes back");
            phone.waits(at - phone.now.steady);
        }
    }
    assert_eq!(opened, [0, 0, 1, 3, 7, 15, 31, 63, 123, 183]);
    assert_eq!(
        phone.asked(0, "flow.overview", "{}").len(),
        1,
        "one at a time"
    );
    phone.reads(0, &[flow("a")]);
    assert!(phone.has(0, "a"));
    // One that lasts makes good for it.
    phone.is_told(0, &snapshot("d1", &[flow("a")]));
    phone.waits(MINUTE);
    phone.watch_ends(0, WatchEnd::Refused("lagged"));
    phone.watch(0);
}

#[test]
fn an_older_computer_gets_the_watch_without_changes() {
    let mut phone = Phone::new(1);
    phone.watch_ends(0, WatchEnd::Refused("invalid_params"));
    assert_eq!(phone.watch_params(0), "{}");
    phone.is_told(0, &snapshot("d1", &[flow("a"), flow("b")]));
    phone.is_told(0, &snapshot("d2", &[flow("b")]));
    assert!(!phone.has(0, "a") && phone.has(0, "b"));
    // It's remembered as long as the session, also when the page was away.
    phone.all.set_shown(false, phone.now);
    phone.goes_on();
    assert!(phone.watches.is_empty());
    phone.all.set_shown(true, phone.now);
    phone.goes_on();
    assert_eq!(phone.watch_params(0), "{}");
    phone.is_there(0, 2, everything());
    phone.goes_on();
    assert_eq!(phone.watch_params(0), r#"{"changes":true}"#);
}

#[test]
fn without_a_watch_the_list_is_read_every_half_minute() {
    let no_watch = Offers {
        overview_watch: false,
        ..everything()
    };
    let mut phone = Phone::with_offers(&[no_watch]);
    assert!(phone.watches.is_empty());
    phone.reads(0, &[flow("a")]);
    let checked = phone.now;
    phone.waits(29 * SECOND);
    assert!(phone.asked(0, "flow.overview", "").is_empty());
    assert_eq!(phone.page(home()).1.checked_at, Some(checked.steady));
    phone.waits(SECOND);
    let ask = phone.takes(0, "flow.overview", "{}");
    phone.hears(ask, Came::NoAnswer);
    let Note::Silent { since, .. } = phone.notes()[0] else {
        panic!("{:?}", phone.notes());
    };
    assert_eq!(since, Some(checked.real));
    assert!(phone.has(0, "a"));
    phone.waits(30 * SECOND);
    phone.reads(0, &[flow("a")]);
    assert_eq!(phone.notes(), []);
}

#[test]
fn one_watch_too_many_is_replaced_by_readings_until_somebody_comes_back() {
    let mut phone = Phone::new(1);
    phone.watch_ends(0, WatchEnd::Refused("watch_limit_reached"));
    phone.reads(0, &[flow("a")]);
    phone.waits(30 * SECOND);
    phone.reads(0, &[flow("a")]);
    assert!(phone.watches.is_empty());
    phone.all.set_shown(false, phone.now);
    phone.goes_on();
    phone.waits(MINUTE);
    assert!(
        phone.asked(0, "flow.overview", "").is_empty(),
        "in the back nothing is read"
    );
    assert_eq!(phone.all.wake_at(), None);
    phone.all.set_shown(true, phone.now);
    phone.goes_on();
    phone.watch(0);
}

/// Neither the watch with changes nor the old one: every operation but the list is unknown there.
#[test]
fn a_computer_that_knows_none_of_it_is_read() {
    let mut phone = Phone::new(1);
    phone.watch_ends(0, WatchEnd::Refused("invalid_params"));
    phone.watch_ends(0, WatchEnd::Refused("invalid_params"));
    assert!(phone.watches.is_empty());
    phone.reads(0, &[flow("a")]);
    assert!(phone.has(0, "a"));

    let phone = Phone::with_offers(&[Offers::default()]);
    assert!(phone.watches.is_empty() && phone.asks.is_empty());
    let (_, facts) = phone.page(home());
    assert!(matches!(facts.notes[..], [Note::NotOffered { .. }]));
    assert_eq!(facts.empty, Some(Empty::NotKnown));
}

#[test]
fn a_hint_reads_the_list_at_most_every_ten_seconds() {
    let mut phone = Phone::new(1);
    let hint = bytes(&json!({"frame": "hint", "digest": "d1"}));
    phone.is_told(0, &hint);
    let first = phone.takes(0, "flow.overview", "{}");
    // It was asked before the next hint, so it may not have what that is about.
    phone.is_told(0, &hint);
    phone.hears(first, Came::Answer(&bytes(&list(&[flow("a")]))));
    assert!(phone.has(0, "a"));
    phone.waits(9 * SECOND);
    assert!(phone.asked(0, "flow.overview", "").is_empty());
    phone.waits(SECOND);
    phone.reads(0, &[flow("b")]);
    assert!(phone.has(0, "b") && !phone.has(0, "a"));
    phone.waits(5 * MINUTE);
    assert!(
        phone
            .asks
            .iter()
            .all(|ask| ask.operation != "flow.overview")
    );
    // A frame that brings the list itself makes a reading needless.
    phone.is_told(0, &hint);
    let late = phone.takes(0, "flow.overview", "{}");
    phone.is_told(0, &snapshot("d2", &[flow("c")]));
    phone.hears(late, Came::Answer(&bytes(&list(&[flow("b")]))));
    assert!(phone.has(0, "c") && !phone.has(0, "b"));
}

#[test]
fn a_refusal_is_final_until_the_next_session() {
    for (code, why) in [
        ("not_permitted", Refusal::NotPermitted),
        ("operator_carrier_required", Refusal::NotConfirmed),
    ] {
        let mut phone = Phone::new(2);
        phone.is_told(1, &snapshot("d1", &[flow("a")]));
        phone.watch_ends(0, WatchEnd::Refused(code));
        phone.waits(10 * MINUTE);
        assert!(phone.asked(0, "flow.overview", "").is_empty());
        let notes = phone.notes();
        let [
            Note::NotAllowed {
                computer,
                why: told,
            },
        ] = &notes[..]
        else {
            panic!("{notes:?}");
        };
        assert_eq!((&*computer.name, told), ("studio", &why));
        phone.is_there(0, 2, everything());
        phone.goes_on();
        phone.is_told(0, &snapshot("d1", &[flow("b")]));
        assert_eq!(phone.notes(), []);
    }
}

#[test]
fn a_computer_that_goes_away_leaves_its_list_with_the_moment() {
    let mut phone = Phone::new(2);
    phone.is_told(0, &snapshot("d1", &[flow("a")]));
    phone.is_told(1, &snapshot("d1", &[flow("b")]));
    phone.waits(2 * MINUTE);
    let last = phone.now;
    phone.is_away(0, Reach::Connecting);
    phone.waits(MINUTE);
    let (_, facts) = phone.page(home());
    assert_eq!(
        (facts.checked_at, facts.notes.len()),
        (Some(last.steady), 0)
    );
    phone.is_away(0, Reach::Silent);
    let (lines, facts) = phone.page(home());
    assert_eq!(names(&lines).len(), 2);
    assert!(matches!(facts.notes[..], [Note::Silent { since: Some(at), .. }] if at == last.real));
    assert_eq!(facts.checked_at, None, "the other one is watched");
}

/// Nothing that was asked for in an earlier session or before something newer takes its place.
#[test]
fn late_answers_change_nothing() {
    let no_watch = Offers {
        overview_watch: false,
        ..everything()
    };
    let mut phone = Phone::with_offers(&[no_watch]);
    let old = phone.takes(0, "flow.overview", "{}");
    phone.is_there(0, 2, no_watch);
    phone.goes_on();
    phone.reads(0, &[flow("new")]);
    phone.hears(old, Came::Answer(&bytes(&list(&[flow("old")]))));
    assert!(phone.has(0, "new") && !phone.has(0, "old"));

    // A reading that began while the watch rested comes back after the next watch has told the list.
    let mut phone = Phone::new(1);
    phone.waits(30 * SECOND);
    let late = phone.takes(0, "flow.overview", "{}");
    phone.is_told(0, &snapshot("d1", &[flow("new")]));
    phone.hears(late, Came::Answer(&bytes(&list(&[flow("old")]))));
    assert!(phone.has(0, "new") && !phone.has(0, "old"));
}

#[test]
fn templates_are_read_with_the_page_and_once_more_for_a_new_name() {
    let mut phone = Phone::new(1);
    let templates = |names: &[&str]| {
        let one =
            |name: &&str| json!({"name": name, "title": format!("Title {name}"), "copies": 1});
        json!({"templates": names.iter().map(one).collect::<Vec<_>>()})
    };
    let copy = |id: &str, template: &str| with(flow(id), json!({"template": template}));
    phone.is_told(0, &snapshot("d1", &[copy("a", "one")]));
    phone.answers(0, "flow.templates", "{}", &templates(&["one"]));
    phone.is_told(
        0,
        &changes("d1", "d2", &[copy("b", "two"), copy("c", "lost")], &[]),
    );
    assert!(phone.asks.is_empty());
    phone.waits(MINUTE);
    phone.answers(0, "flow.templates", "{}", &templates(&["one", "two"]));
    assert_eq!(
        ["lost", "one", "two"].map(|name| {
            let Head::Kind(Some(head)) = phone.page(kind(name)).1.head else {
                panic!("no kind {name}");
            };
            head.title.as_str().to_owned()
        }),
        ["Lost", "Title one", "Title two"]
    );
    // The computer has told that it doesn't know the third one.
    phone.waits(10 * MINUTE);
    assert!(phone.asks.is_empty());
    let copies = [copy("d", "three")];
    phone.is_told(0, &changes("d2", "d3", &copies, &[]));
    assert_eq!(phone.asked(0, "flow.templates", "{}").len(), 1);
}

/// Templates that never come are not on their way for ever. They're tried again each minute, and what was read once stays.
#[test]
fn templates_that_dont_come_are_said_not_to_be_there() {
    let view = View::Templates {
        search: String::new(),
    };
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", &[]));
    phone.looks(view.clone());
    assert_eq!(phone.page(view.clone()).1.empty, Some(Empty::Reading));
    let studio = |facts: &Facts| matches!(facts.notes[..], [Note::NoTemplates { .. }]);
    for came in [Came::NoAnswer, Came::Refused("busy", None)] {
        let ask = phone.takes(0, "flow.templates", "{}");
        phone.hears(ask, came);
        let (_, facts) = phone.page(view.clone());
        assert_eq!(facts.empty, Some(Empty::NotKnown));
        assert!(studio(&facts), "{:?}", facts.notes);
        assert!(phone.asked(0, "flow.templates", "{}").is_empty());
        phone.waits(MINUTE);
    }
    let one = json!({"templates": [{"name": "tides", "title": "Tide table", "copies": 0}]});
    phone.answers(0, "flow.templates", "{}", &one);
    // The next failure takes nothing away.
    phone.all.set_shown(false, phone.now);
    phone.goes_on();
    phone.waits(MINUTE);
    phone.all.set_shown(true, phone.now);
    phone.goes_on();
    let ask = phone.takes(0, "flow.templates", "{}");
    phone.hears(ask, Came::NoAnswer);
    let (lines, facts) = phone.page(view);
    assert_eq!((lines.len(), studio(&facts)), (1, false));
}

/// Somebody who opens the page anew doesn't wait for the rest of the minute.
#[test]
fn templates_that_didnt_come_are_read_at_once_when_the_page_comes_back() {
    let mut phone = Phone::new(1);
    let ask = phone.takes(0, "flow.templates", "{}");
    phone.hears(ask, Came::NoAnswer);
    phone.all.set_shown(false, phone.now);
    phone.goes_on();
    phone.all.set_shown(true, phone.now);
    phone.goes_on();
    assert_eq!(phone.asked(0, "flow.templates", "{}").len(), 1);
}
