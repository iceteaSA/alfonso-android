//! When a computer is asked, and when not.

use phone_computers::{At, Came, Computer, Event, Offered, Page, Pulls};
use phone_views::Reach;

use crate::phone::{MINUTE, Phone, SECOND, answer, key, off, on, on_with, part, row};

fn good() -> Vec<u8> {
    answer(&[part("aft", "1.0.0")], &[row("aft", "1.0.0", "1.1.0")])
}

fn all_pages() -> [At; 4] {
    [
        At::List,
        At::Computer(key("a")),
        At::Parts(key("a")),
        At::Updates,
    ]
}

/// That's how it is for most people until their computers are updated.
#[test]
fn when_no_computer_offers_it_nothing_is_asked_and_nothing_is_shown() {
    for offered in [Offered::TooOld, Offered::SwitchedOff, Offered::NotKnownYet] {
        for at in all_pages() {
            let mut phone = Phone::new(vec![on_with("a", 1, offered), off("b")]);
            assert_eq!(phone.page(), Page::default());
            phone.opens(at);
            phone.waits(5 * MINUTE);
            phone.hears(Event::Pulled);
            assert!(phone.out.is_empty());
            assert_eq!(phone.page(), Page::default());
            assert_eq!(phone.page().pulls, Pulls::Not);
            assert_eq!(phone.rules.wake_at(), None);
        }
    }
}

#[test]
fn each_page_asks_when_it_opens_and_then_once_a_minute() {
    for at in all_pages() {
        let mut phone = Phone::new(vec![on("a"), on("b"), off("c")]);
        phone.hears(Event::Opened);
        phone.waits(MINUTE);
        assert!(phone.out.is_empty(), "no page is in front");
        phone.hears(Event::Comes(at.clone()));
        assert_eq!(phone.asks(), ["a", "b"]);
        phone.answers("a", &good());
        phone.waits(MINUTE - 1);
        assert_eq!(
            phone.asks(),
            ["b"],
            "the first question to b is still under way"
        );
        phone.waits(1);
        assert_eq!(phone.asks(), ["b", "a"]);
        phone.ends("b", Came::Nothing);
        // The minute has passed for this one, too.
        assert_eq!(phone.asks(), ["a", "b"]);
    }
}

#[test]
fn an_answer_of_the_last_ten_seconds_counts_on_every_page() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::List);
    phone.answers("a", &good());
    phone.waits(9 * SECOND);
    for at in [At::Computer(key("a")), At::Updates, At::List] {
        phone.hears(Event::Comes(at));
        assert!(phone.out.is_empty());
    }
    phone.waits(SECOND);
    phone.hears(Event::Comes(At::Updates));
    assert_eq!(phone.asks(), ["a"]);
    // While it's asked, another page doesn't ask once more, also not behind the answer.
    phone.waits(20 * SECOND);
    phone.hears(Event::Comes(At::List));
    phone.answers("a", &good());
    assert!(phone.out.is_empty());
}

#[test]
fn nothing_is_asked_in_the_background_or_below_another_page() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::List);
    phone.answers("a", &good());
    phone.hears(Event::InFront(false));
    phone.waits(5 * MINUTE);
    assert!(phone.out.is_empty());
    phone.hears(Event::InFront(true));
    assert_eq!(phone.asks(), ["a"]);
    phone.answers("a", &good());
    phone.hears(Event::Leaves(At::List));
    phone.waits(5 * MINUTE);
    assert!(phone.out.is_empty());
    phone.hears(Event::Comes(At::List));
    assert_eq!(phone.asks(), ["a"]);
    phone.hears(Event::Closed);
    assert!(phone.out.is_empty(), "nobody waits for it any more");
}

#[test]
fn the_page_below_says_that_it_left_after_the_next_one_has_come() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::List);
    phone.answers("a", &good());
    phone.hears(Event::Comes(At::Updates));
    phone.hears(Event::Leaves(At::List));
    phone.waits(MINUTE);
    assert_eq!(phone.asks(), ["a"]);
}

#[test]
fn a_computer_that_connects_is_asked_at_once() {
    let mut phone = Phone::new(vec![off("a"), on("b")]);
    phone.opens(At::List);
    phone.answers("b", &good());
    phone.hears(Event::Computers(vec![on("a"), on("b")]));
    assert_eq!(phone.asks(), ["a"]);
    phone.answers("a", &good());
    // The same with the next connection, also a moment later: something may have been updated.
    phone.hears(Event::Computers(vec![off("a"), on("b")]));
    phone.hears(Event::Computers(vec![
        on_with("a", 2, Offered::Yes),
        on("b"),
    ]));
    assert_eq!(phone.asks(), ["a"]);
    phone.answers("a", &good());
    // What it offers comes later than the connection.
    let starts = on_with("a", 3, Offered::NotKnownYet);
    phone.hears(Event::Computers(vec![starts, on("b")]));
    assert!(phone.out.is_empty());
    phone.hears(Event::Computers(vec![
        on_with("a", 3, Offered::Yes),
        on("b"),
    ]));
    assert_eq!(phone.asks(), ["a"]);
}

#[test]
fn a_pull_asks_everybody_and_says_so_until_all_have_answered() {
    let mut phone = Phone::new(vec![on("a"), on("b")]);
    phone.opens(At::List);
    assert_eq!(phone.page().pulls, Pulls::Offered);
    phone.answers("a", &good());
    phone.hears(Event::Pulled);
    assert_eq!(phone.asks(), ["b", "a"], "b is being asked already");
    assert_eq!(phone.page().pulls, Pulls::UnderWay);
    phone.answers("b", &good());
    assert_eq!(phone.page().pulls, Pulls::UnderWay);
    phone.ends("a", Came::Nothing);
    assert_eq!(phone.page().pulls, Pulls::Offered);
    // The wheel isn't for the questions that come by themselves. It would move the page each minute.
    phone.waits(2 * MINUTE);
    assert_eq!(phone.asks(), ["a", "b"]);
    assert_eq!(phone.page().pulls, Pulls::Offered);
}

#[test]
fn what_was_said_stays_when_the_next_question_fails() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::List);
    phone.answers("a", &good());
    let before = phone.page();
    for came in [
        Came::Nothing,
        Came::Refused("not_ready"),
        Came::Refused("something_new"),
        Came::Answer(b"nonsense"),
        Came::Answer(b"{\"computer\": {\"schema\": \"ck.computer/v9\"}}"),
    ] {
        phone.waits(MINUTE);
        phone.ends("a", came);
        assert_eq!(phone.page(), before);
        assert!(phone.out.is_empty());
    }
    assert_eq!(phone.notes.len(), 2, "{:?}", phone.notes);
    assert!(phone.notes.iter().all(|note| !note.contains("nonsense")));
    // One that is too large isn't read at all.
    let mut large = good();
    large.resize(300 * 1_024, b' ');
    phone.waits(MINUTE);
    phone.answers("a", &large);
    assert_eq!(phone.page(), before);
}

#[test]
fn a_service_that_is_too_old_says_so_itself() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::Updates);
    phone.ends("a", Came::Refused("service_too_old"));
    let page = phone.page();
    let its = &page.updates.expect("a computer offers it").computers[0];
    let below = its.below.as_ref().map(sentences::text);
    let too_old = "Its CortexKit is too old to show its parts here.";
    assert_eq!(below.as_deref(), Some(too_old));
    assert!(page.computers[0].groups.is_empty());
    // After an update it answers.
    phone.waits(MINUTE);
    phone.answers("a", &good());
    assert_eq!(phone.list(), ["a: 1 update"]);
}

#[test]
fn nothing_is_known_yet() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::Parts(key("a")));
    let its = &phone.page().computers[0];
    assert!(its.is_awaited && its.groups.is_empty() && its.stands.is_none());
    phone.ends("a", Came::Refused("not_ready"));
    let page = phone.page();
    assert!(!page.computers[0].is_awaited);
    let updates = page.updates.expect("a computer offers it");
    let below = updates.computers[0].below.as_ref().map(sentences::text);
    assert_eq!(
        below.as_deref(),
        Some("It isn’t known whether it has updates.")
    );
}

#[test]
fn a_computer_that_is_being_updated_is_there() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::List);
    phone.answers("a", &good());
    phone.hears(Event::Computers(vec![Computer {
        reach: Reach::Updating,
        ..off("a")
    }]));
    assert_eq!(phone.list(), ["a: 1 update"]);
    phone.hears(Event::Computers(vec![off("a")]));
    assert!(
        phone.list().is_empty(),
        "the row of one that is off says so itself"
    );
}
