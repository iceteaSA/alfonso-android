//! What is written down of the answers, and what comes back after a start.

use phone_computers::{At, Came, Computer, Event, Offered, Page};
use sentences::text;
use serde_json::{Value, json};

use crate::phone::{MINUTE, Phone, SECOND, answer, key, off, on, on_with, part, row};

fn with_version(version: &str) -> Vec<u8> {
    answer(&[part("aft", version)], &[row("aft", version, "9.0.0")])
}

/// The same answer a minute later: only the measurements are others.
fn measured_again(body: &[u8]) -> Vec<u8> {
    let mut body: Value = serde_json::from_slice(body).unwrap();
    body["computer"]["read_at_ms"] = json!(99);
    body["computer"]["parts"][0]["resources"] = json!({"memory_bytes": 7});
    body["computer"]["parts"][0]["cpu_last_hour"] = json!({"cpu_ms": 7});
    body.to_string().into_bytes()
}

#[test]
fn only_something_new_is_written_and_at_most_once_a_minute() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::List);
    let one = with_version("1.0.0");
    phone.answers("a", &one);
    assert_eq!((phone.writes, &phone.kept[&key("a")]), (1, &one));

    phone.waits(MINUTE);
    phone.answers("a", &measured_again(&one));
    assert_eq!(phone.writes, 1);

    phone.hears(Event::Pulled);
    phone.answers("a", &with_version("2.0.0"));
    assert_eq!(phone.writes, 2, "the last one was written a minute ago");
    phone.hears(Event::Pulled);
    phone.answers("a", &with_version("3.0.0"));
    phone.hears(Event::Pulled);
    phone.answers("a", &with_version("4.0.0"));
    assert_eq!(phone.writes, 2);
    phone.waits(MINUTE - 1);
    assert_eq!(phone.writes, 2);
    phone.waits(1);
    assert_eq!(
        (phone.writes, &phone.kept[&key("a")]),
        (3, &with_version("4.0.0"))
    );
}

#[test]
fn what_is_written_already_isnt_written_when_a_change_was_taken_back() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::List);
    for version in ["1.0.0", "2.0.0", "1.0.0"] {
        phone.hears(Event::Pulled);
        phone.answers("a", &with_version(version));
    }
    phone.hears(Event::Closed);
    assert_eq!(
        (phone.writes, &phone.kept[&key("a")]),
        (1, &with_version("1.0.0"))
    );
}

#[test]
fn the_newest_one_is_there_when_the_app_is_closed() {
    for leaves in [
        Event::InFront(false),
        Event::Leaves(At::List),
        Event::Closed,
    ] {
        let mut phone = Phone::new(vec![on("a")]);
        phone.opens(At::List);
        phone.answers("a", &with_version("1.0.0"));
        phone.hears(Event::Pulled);
        phone.answers("a", &with_version("2.0.0"));
        assert_eq!(phone.writes, 1);
        phone.hears(leaves);
        assert_eq!(phone.kept[&key("a")], with_version("2.0.0"));
    }
}

#[test]
fn it_is_shown_until_the_computer_has_answered_itself() {
    let kept = [(key("a"), with_version("1.0.0"))].into();
    let mut phone = Phone::after(vec![on("a"), off("b")], kept);
    assert_eq!(
        phone.list(),
        Vec::<String>::new(),
        "it isn't read before a page is open"
    );
    phone.opens(At::List);
    assert_eq!(phone.list(), ["a: 1 update"]);
    phone.answers("a", &answer(&[part("aft", "9.0.0")], &[]));
    assert!(phone.list().is_empty());
}

#[test]
fn one_that_is_off_shows_what_it_said_last() {
    let kept = [(key("a"), with_version("1.0.0"))].into();
    let mut phone = Phone::after(vec![off("a")], kept);
    phone.opens(At::Updates);
    let page = phone.page();
    let row = page.updates_row.expect("it had an update");
    assert_eq!(text(&row.below), "For a");
    let its = &page.updates.expect("it has told of itself once").computers[0];
    assert!(its.is_away);
    assert_eq!(its.end.as_ref().map(text).as_deref(), Some("1 update"));
    assert!(phone.out.is_empty());
}

#[test]
fn nothing_is_shown_of_one_that_doesnt_tell_any_more() {
    for offered in [Offered::TooOld, Offered::SwitchedOff] {
        let kept = [(key("a"), with_version("1.0.0"))].into();
        let mut phone = Phone::after(vec![on_with("a", 1, offered)], kept);
        phone.opens(At::List);
        assert_eq!(phone.page().updates_row, None);
        assert!(phone.page().computers[0].groups.is_empty());
    }
    let kept = [(key("a"), with_version("1.0.0"))].into();
    let mut phone = Phone::after(vec![on("a")], kept);
    phone.opens(At::List);
    phone.ends("a", Came::Refused("service_too_old"));
    assert_eq!(phone.page().updates_row, None);
}

#[test]
fn what_cant_be_read_any_more_is_nothing() {
    for kept in [&b""[..], b"nonsense", b"{\"computer\": {}}"] {
        let kept = [(key("a"), kept.to_owned())].into();
        let mut phone = Phone::after(vec![off("a")], kept);
        phone.opens(At::List);
        assert_eq!(phone.page(), Page::default());
    }
}

#[test]
fn a_computer_that_was_paired_anew_begins_with_nothing() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::List);
    phone.answers("a", &with_version("1.0.0"));
    phone.waits(20 * SECOND);
    // The storage has dropped what belonged to the old pairing.
    phone.kept.clear();
    let anew = Computer {
        pairing: 2,
        ..off("a")
    };
    phone.hears(Event::Computers(vec![anew]));
    assert_eq!(phone.page(), Page::default());
    phone.hears(Event::Computers(Vec::new()));
    assert_eq!(phone.page(), Page::default());
}

#[test]
fn a_very_large_answer_isnt_written() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::List);
    let mut large = with_version("1.0.0");
    large.resize(phone_computers::KEPT + 1, b' ');
    phone.answers("a", &large);
    assert_eq!(phone.list(), ["a: 1 update"]);
    assert_eq!(phone.writes, 0);
}
