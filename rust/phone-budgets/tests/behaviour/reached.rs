//! The limits that were reached, page after page.

use crate::support::*;

fn event(number: u64, more: Value) -> Value {
    let event = json!({
        "at_ms": NOW + number as i64, "cursor": format!("c{number}"), "decision": "refuse",
        "limit": {"scope": "overall", "period": "day", "limit_nanos": number},
    });
    with(event, more)
}

fn page(numbers: impl IntoIterator<Item = u64>, through: u64) -> End {
    let rows: Vec<Value> = numbers
        .into_iter()
        .map(|one| event(one, json!({})))
        .collect();
    answer(&json!({"rows": rows, "through": format!("c{through}")}))
}

/// A computer with a limit. Without one the page has no such section.
fn limit() -> Value {
    with(
        status(Some(1), 1, 1),
        json!({"alfonso_default": {"day_nanos": 5}}),
    )
}

/// The numbers of the events on the page.
fn numbers(phone: &Phone) -> Vec<Nanos> {
    let number = |row: Row| match row.what {
        What::Reached { limit, .. } => limit,
        other => panic!("{other:?}"),
    };
    (phone.rows(Section::Reached).into_iter())
        .map(number)
        .collect()
}

fn outcomes(phone: &Phone) -> Vec<Outcome> {
    let outcome = |row: Row| match row.what {
        What::Reached { outcome, .. } => outcome,
        other => panic!("{other:?}"),
    };
    (phone.rows(Section::Reached).into_iter())
        .map(outcome)
        .collect()
}

#[test]
fn page_after_page_with_the_cursor_and_the_newest_50_first() {
    let mut phone = Phone::with(&limit());
    assert_eq!(phone.asked(0, EVENTS).unwrap().params, json!({}));
    phone.ends(0, EVENTS, page(1..=40, 95));
    assert!(
        numbers(&phone).is_empty(),
        "the oldest ones aren't the newest"
    );
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"after": "c40"})
    );
    phone.ends(0, EVENTS, page(41..=80, 95));
    // One more has come meanwhile.
    phone.ends(0, EVENTS, page(81..=96, 96));
    assert_eq!(phone.asked(0, EVENTS).map(|asked| asked.params), None);
    assert_eq!(numbers(&phone), (47..=96).rev().collect::<Vec<Nanos>>());

    phone.says_anew(0, &limit());
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"after": "c96"})
    );
    phone.ends(0, EVENTS, page(97..=98, 98));
    assert_eq!(numbers(&phone), (49..=98).rev().collect::<Vec<Nanos>>());
}

#[test]
fn a_reading_that_breaks_off_goes_on_where_it_was() {
    let mut phone = Phone::with(&limit());
    phone.ends(0, EVENTS, page(1..=3, 9));
    phone.ends(0, EVENTS, End::NoAnswer);
    assert_eq!(numbers(&phone), [3, 2, 1]);
    phone.says_anew(0, &limit());
    phone.ends(0, EVENTS, page(3..=9, 9));
    assert_eq!(numbers(&phone), [9, 8, 7, 6, 5, 4, 3, 2, 1], "none twice");
}

#[test]
fn a_refused_cursor_begins_anew_once() {
    let mut phone = Phone::with(&limit());
    phone.ends(0, EVENTS, page(1..=9, 9));
    phone.says_anew(0, &limit());
    phone.ends(0, EVENTS, End::Refused("invalid_request".into()));
    assert_eq!(phone.asked(0, EVENTS).unwrap().params, json!({}));
    assert_eq!(
        numbers(&phone)[0],
        9,
        "the old ones stay until the new ones are there"
    );
    phone.ends(0, EVENTS, page(1..=2, 3));
    assert_eq!(numbers(&phone)[0], 9);
    phone.ends(0, EVENTS, End::Refused("invalid_request".into()));
    assert!(phone.asked(0, EVENTS).is_none(), "once is enough");
    assert_eq!(numbers(&phone)[0], 9);

    phone.says_anew(0, &limit());
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"after": "c2"})
    );
    phone.ends(0, EVENTS, page(3..=3, 3));
    assert_eq!(numbers(&phone), [3, 2, 1]);

    // Any other refusal says nothing about the cursor.
    phone.says_anew(0, &limit());
    phone.ends(0, EVENTS, End::Refused("internal".into()));
    assert!(phone.asked(0, EVENTS).is_none());
    assert_eq!(numbers(&phone), [3, 2, 1]);
}

#[test]
fn a_service_that_goes_round_in_circles_is_left_after_a_while() {
    let mut phone = Phone::with(&limit());
    let mut pages = 0;
    while phone.asked(0, EVENTS).is_some() {
        pages += 1;
        phone.ends(0, EVENTS, page([1 + pages % 2], 9));
    }
    assert_eq!(pages, 100);
    assert_eq!(numbers(&phone), [2, 1]);

    let mut phone = Phone::with(&limit());
    phone.ends(0, EVENTS, page([1], 9));
    phone.ends(0, EVENTS, page([1], 9));
    assert!(
        phone.asked(0, EVENTS).is_none(),
        "nothing comes after this one"
    );
}

#[test]
fn the_newest_stand_first_also_when_they_were_stored_in_another_order() {
    let mut phone = Phone::with(&limit());
    let rows = [
        event(1, json!({"at_ms": 30})),
        event(2, json!({"at_ms": 10})),
        event(3, json!({"at_ms": 30})),
    ];
    phone.ends(0, EVENTS, answer(&json!({"rows": rows, "through": "c3"})));
    assert_eq!(numbers(&phone), [3, 1, 2]);
}

#[test]
fn only_a_card_that_still_waits_can_be_opened() {
    let asked = |number, card: &str| event(number, json!({"decision": "pending", "card_id": card}));
    let rows = [
        asked(1, "one"),
        asked(2, "two"),
        // A refusal has no card, whatever is sent.
        event(3, json!({"card_id": "one"})),
        event(4, json!({"decision": "pending"})),
    ];
    let mut phone = Phone::with(&limit());
    phone.ends(0, EVENTS, answer(&json!({"rows": rows, "through": "c4"})));
    phone.on(Event::Cards(vec![
        (key(0), text("one")),
        (key(1), text("two")),
    ]));
    let waits = Outcome::Waits {
        computer: key(0),
        card: text("one"),
    };
    let asked = Outcome::AskedFirst;
    let expected = [asked.clone(), Outcome::Refused, asked.clone(), waits];
    assert_eq!(outcomes(&phone), expected);
    phone.on(Event::Cards(Vec::new()));
    assert_eq!(outcomes(&phone)[3], asked);
}

#[test]
fn whose_limit_it_was_is_said_with_a_name_or_without_one() {
    let limit_of = |scope: &str, id: &str| json!({"limit": {"scope": scope, "id": id, "period": "month", "limit_nanos": 1}});
    let rows = [
        event(1, limit_of("alfonso", "ada")),
        event(2, limit_of("alfonso", "nobody")),
        // The older form names the Fonso beside the limit.
        event(
            3,
            json!({"agent_id": "ada", "limit": {"scope": "alfonso", "period": "day", "limit_nanos": 1}}),
        ),
        event(4, limit_of("project", "app")),
        event(5, limit_of("sign_in", "apikey:x")),
        // These say nothing to this version.
        event(6, limit_of("galaxy", "ada")),
        event(7, json!({"decision": "barter"})),
        event(
            8,
            json!({"limit": {"scope": "overall", "period": "year", "limit_nanos": 1}}),
        ),
        json!({"cursor": "c9"}),
    ];
    let mut phone = Phone::with(&limit());
    phone.on(Event::Fonsos(vec![("ada".into(), text("Ada"))]));
    phone.ends(0, EVENTS, answer(&json!({"rows": rows, "through": "c9"})));
    assert!(phone.asked(0, EVENTS).is_none());
    let whose: Vec<Who> = (phone.rows(Section::Reached).into_iter())
        .map(|row| match row.what {
            What::Reached { whose, .. } => whose,
            other => panic!("{other:?}"),
        })
        .collect();
    let fonso = |id: &str, name: Option<&str>| Who::Fonso {
        id: Some(id.into()),
        name: name.map(text),
    };
    let expected = [
        Who::SignIn { name: None },
        Who::Project { name: None },
        fonso("ada", Some("Ada")),
        fonso("nobody", None),
        fonso("ada", Some("Ada")),
    ];
    assert_eq!(whose, expected);
}

#[test]
fn events_that_say_nothing_to_this_version_take_no_place_of_the_50() {
    let known = (1..=50).map(|number| event(number, json!({})));
    let other = (51..=90).map(|number| event(number, json!({"decision": "barter"})));
    let rows: Vec<Value> = known.chain(other).collect();
    let mut phone = Phone::with(&limit());
    phone.ends(0, EVENTS, answer(&json!({"rows": rows, "through": "c90"})));
    assert_eq!(numbers(&phone).len(), 50);
}

#[test]
fn each_computer_keeps_its_own_events() {
    let mut phone = Phone::front(2);
    phone.says(0, &with(limit(), json!({"synced_at_ms": 10})));
    phone.ends(0, EVENTS, page(1..=2, 2));
    phone.says(1, &with(limit(), json!({"synced_at_ms": 20})));
    assert!(numbers(&phone).is_empty());
    phone.ends(1, EVENTS, page(7..=8, 8));
    assert_eq!(numbers(&phone), [8, 7]);
    phone.says_anew(0, &with(limit(), json!({"synced_at_ms": 30})));
    assert_eq!(numbers(&phone), [2, 1]);
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"after": "c2"})
    );
}

#[test]
fn without_any_limit_there_is_nothing_to_have_reached() {
    let mut phone = Phone::with(&status(Some(1), 1, 1));
    phone.ends(0, EVENTS, page(1..=2, 2));
    assert!(phone.rows(Section::Reached).is_empty());
}

/// A computer whose Tracker can begin with the newest ones.
fn newer(status: &Value) -> Phone {
    let mut phone = Phone::new(1);
    let newer = Computer {
        has_small_answers: true,
        ..computer(0)
    };
    phone.on(Event::Computers(vec![newer]));
    phone.on(Event::Front(true));
    assert_eq!(
        phone.asked(0, STATUS).unwrap().params,
        json!({"view": "budgets"})
    );
    phone.says(0, status);
    phone
}

#[test]
fn one_page_is_enough_where_the_newest_can_come_first() {
    let mut phone = newer(&limit());
    let newest = json!({"newest": true, "limit": 50});
    assert_eq!(phone.asked(0, EVENTS).unwrap().params, newest);
    phone.ends(0, EVENTS, page(46..=95, 95));
    assert_eq!(phone.asked(0, EVENTS), None);
    assert_eq!(numbers(&phone), (46..=95).rev().collect::<Vec<Nanos>>());

    // From then on it goes forward, page after page.
    phone.says_anew(0, &limit());
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"after": "c95"})
    );
    phone.ends(0, EVENTS, page(96..=97, 99));
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"after": "c97"})
    );
    phone.ends(0, EVENTS, page(98..=99, 99));
    assert_eq!(numbers(&phone), (50..=99).rev().collect::<Vec<Nanos>>());
}

#[test]
fn a_full_newest_page_with_an_unreadable_event_scans_from_the_start() {
    for unreadable in [
        event(51, json!({"decision": "barter"})),
        json!({"cursor": "c51"}),
    ] {
        let mut phone = newer(&limit());
        let events = |range: std::ops::RangeInclusive<u64>| range.map(|one| event(one, json!({})));
        let newest: Vec<Value> = events(2..=50).chain([unreadable.clone()]).collect();
        phone.ends(
            0,
            EVENTS,
            answer(&json!({"rows": newest, "through": "c51"})),
        );
        assert_eq!(
            phone.asked(0, EVENTS).map(|asked| asked.params),
            Some(json!({}))
        );

        phone.ends(0, EVENTS, page(1..=40, 51));
        assert_eq!(
            phone.asked(0, EVENTS).unwrap().params,
            json!({"after": "c40"})
        );
        let rest: Vec<Value> = events(41..=50).chain([unreadable]).collect();
        phone.ends(0, EVENTS, answer(&json!({"rows": rest, "through": "c51"})));
        assert!(phone.asked(0, EVENTS).is_none());
        assert_eq!(numbers(&phone), (1..=50).rev().collect::<Vec<Nanos>>());

        phone.says_anew(0, &limit());
        assert_eq!(
            phone.asked(0, EVENTS).unwrap().params,
            json!({"after": "c51"})
        );
    }
}

/// All of them can be so old that the Tracker has thrown them away. It still says how far it was.
#[test]
fn without_any_it_goes_on_from_where_the_tracker_is() {
    let mut phone = newer(&limit());
    phone.ends(0, EVENTS, page([], 7));
    assert_eq!((numbers(&phone), phone.asked(0, EVENTS)), (vec![], None));
    phone.says_anew(0, &limit());
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"after": "c7"})
    );
    phone.ends(0, EVENTS, page([8], 8));
    assert_eq!(numbers(&phone), [8]);
}

/// The Tracker began a new ledger. The newest of it are the whole truth at once.
#[test]
fn after_a_refused_cursor_the_newest_come_first_again() {
    let mut phone = newer(&limit());
    phone.ends(0, EVENTS, page(1..=9, 9));
    phone.says_anew(0, &limit());
    phone.ends(0, EVENTS, End::Refused("invalid_request".into()));
    assert_eq!(numbers(&phone)[0], 9);
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"newest": true, "limit": 50})
    );
    phone.ends(0, EVENTS, page(1..=2, 2));
    assert_eq!(
        (numbers(&phone), phone.asked(0, EVENTS)),
        (vec![2, 1], None)
    );
}

/// The newest of a new ledger show at once, also when some of them can't be read and the older ones still have to come.
#[test]
fn a_new_ledger_shows_before_its_older_events_come() {
    let mut phone = newer(&limit());
    phone.ends(0, EVENTS, page(1..=9, 9));
    phone.says_anew(0, &limit());
    phone.ends(0, EVENTS, End::Refused("invalid_request".into()));
    let mut newest: Vec<Value> = (102..=150).map(|one| event(one, json!({}))).collect();
    newest.push(event(151, json!({"decision": "barter"})));
    phone.ends(
        0,
        EVENTS,
        answer(&json!({"rows": newest, "through": "c151"})),
    );
    assert_eq!(phone.asked(0, EVENTS).unwrap().params, json!({}));
    assert_eq!(numbers(&phone)[0], 150);
}

/// An answer that never came leaves nothing behind: the next question is the same.
#[test]
fn a_first_question_without_an_answer_comes_again() {
    let mut phone = newer(&limit());
    phone.ends(0, EVENTS, End::NoAnswer);
    phone.says_anew(0, &limit());
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"newest": true, "limit": 50})
    );

    // Its session is another one now, with an older Tracker.
    phone.on(Event::Computers(vec![computer(0)]));
    phone.on(Event::Session(key(0)));
    assert_eq!(phone.asked(0, STATUS).unwrap().params, json!({}));
    phone.says(0, &limit());
    assert_eq!(phone.asked(0, EVENTS).unwrap().params, json!({}));
    phone.ends(0, EVENTS, page(1..=2, 9));
    assert_eq!(
        phone.asked(0, EVENTS).unwrap().params,
        json!({"after": "c2"})
    );
}
