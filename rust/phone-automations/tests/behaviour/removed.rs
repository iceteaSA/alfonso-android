//! What was uninstalled, fifty at a time.

use crate::support::*;

const OVERVIEW: &str = "flow.overview";

fn gone(id: &str) -> Value {
    with(flow(id), json!({"state": "removed", "allowed_actions": []}))
}

fn page(ids: &[&str], count: u32, next: Option<&str>) -> Value {
    let rows: Vec<Value> = ids.iter().map(|id| gone(id)).collect();
    with(
        list(&rows),
        json!({"removed_count": count, "removed_next_cursor": next}),
    )
}

fn with_removed(phone: &mut Phone, index: usize, count: u32) {
    let body = with(list(&[flow("live")]), json!({"removed_count": count}));
    let frame = json!({"frame": "snapshot", "digest": "d1", "body": body});
    phone.is_told(index, &bytes(&frame));
}

fn shown(phone: &Phone) -> Vec<String> {
    told(&phone.page(View::Removed).0)
}

fn opened(count: u32) -> Phone {
    let mut phone = Phone::new(1);
    with_removed(&mut phone, 0, count);
    phone.looks(View::Removed);
    phone
}

#[test]
fn they_are_read_only_on_their_page_and_page_by_page() {
    let mut phone = Phone::new(2);
    with_removed(&mut phone, 0, 3);
    with_removed(&mut phone, 1, 0);
    let Head::All { links: Some(links) } = phone.page(home()).1.head else {
        panic!("the first page");
    };
    assert_eq!(said(&links.removed.expect("a way there")), "Removed");
    assert!(phone.asked(0, OVERVIEW, "").is_empty());
    phone.looks(View::Removed);
    assert!(phone.asked(1, OVERVIEW, "").is_empty(), "there is nothing");
    let ask = phone.takes(0, OVERVIEW, "");
    assert_eq!(ask.params, r#"{"only_removed":true,"removed_limit":50}"#);
    assert_eq!(shown(&phone), ["studio: 0 of Some(3), OnItsWay"]);
    phone.hears(
        ask,
        Came::Answer(&bytes(&page(&["a", "b"], 3, Some("next")))),
    );
    assert_eq!(
        shown(&phone),
        ["studio: 2 of Some(3), Yes", "Title of a", "Title of b"]
    );
    phone.all.more_removed(&computer(0));
    phone.goes_on();
    phone.answers(
        0,
        OVERVIEW,
        r#""removed_cursor":"next""#,
        &page(&["b", "c"], 3, None),
    );
    let all = [
        "studio: 3 of Some(3), No",
        "Title of a",
        "Title of b",
        "Title of c",
    ];
    assert_eq!(shown(&phone), all);
    phone.all.more_removed(&computer(0));
    phone.goes_on();
    assert!(phone.asked(0, OVERVIEW, "").is_empty());
    let card = phone.page(View::Removed).0;
    assert_eq!(card_of(&card[1]).standing, Standing::Removed);
    assert!(phone.all.open(&key(0, "a")));
    assert_eq!(phone.sheet().card.offer, Offer::default());

    // Somebody comes back to the page. It begins anew, and what is known stays until then.
    phone.looks(home());
    phone.looks(View::Removed);
    assert_eq!(shown(&phone).len(), 4);
    phone.answers(
        0,
        OVERVIEW,
        "only_removed",
        &page(&["d", "a"], 4, Some("next")),
    );
    assert_eq!(
        shown(&phone),
        ["studio: 2 of Some(4), Yes", "Title of d", "Title of a"]
    );
}

#[test]
fn an_older_computer_sends_the_others_with_them() {
    let mut phone = opened(2);
    let ask = phone.takes(0, OVERVIEW, "only_removed");
    phone.hears(ask, Came::Refused("invalid_params", None));
    let ask = phone.takes(0, OVERVIEW, "");
    assert_eq!(ask.params, r#"{"include_removed":true,"removed_limit":50}"#);
    let mut answer = page(&["a"], 2, Some("next"));
    answer["flows"]
        .as_array_mut()
        .unwrap()
        .insert(0, flow("live"));
    phone.hears(ask, Came::Answer(&bytes(&answer)));
    assert_eq!(shown(&phone), ["studio: 1 of Some(2), Yes", "Title of a"]);
    assert_eq!(names(&phone.page(home()).0), ["Title of live"]);
    phone.all.more_removed(&computer(0));
    phone.goes_on();
    assert_eq!(
        phone.asked(0, OVERVIEW, r#"{"include_removed":true"#).len(),
        1
    );
}

/// A place that the computer doesn't know any more leads back to the beginning, once.
#[test]
fn a_lost_place_begins_anew_and_not_for_ever() {
    for code in ["invalid_params", "invalid_cursor"] {
        let mut phone = opened(3);
        phone.answers(0, OVERVIEW, "only_removed", &page(&["a"], 3, Some("next")));
        for round in 0..2 {
            phone.all.more_removed(&computer(0));
            phone.goes_on();
            let ask = phone.takes(0, OVERVIEW, "removed_cursor");
            phone.hears(ask, Came::Refused(code, None));
            if round == 0 {
                assert_eq!(shown(&phone).len(), 2, "what is there stays meanwhile");
                phone.answers(
                    0,
                    OVERVIEW,
                    r#"{"only_removed":true,"removed_limit":50}"#,
                    &page(&["a"], 3, Some("next")),
                );
            }
        }
        assert_eq!(
            shown(&phone),
            ["studio: 1 of Some(3), NotRead", "Title of a"]
        );
        assert!(phone.asked(0, OVERVIEW, "").is_empty());
        phone.all.more_removed(&computer(0));
        phone.goes_on();
        phone.answers(0, OVERVIEW, "only_removed", &page(&["b"], 1, None));
        assert_eq!(shown(&phone), ["studio: 1 of Some(1), No", "Title of b"]);
    }
}

#[test]
fn a_page_that_leads_to_itself_ends() {
    let mut phone = opened(9);
    phone.answers(0, OVERVIEW, "only_removed", &page(&["a"], 9, Some("next")));
    phone.all.more_removed(&computer(0));
    phone.goes_on();
    phone.answers(
        0,
        OVERVIEW,
        "removed_cursor",
        &page(&["a"], 9, Some("next")),
    );
    assert_eq!(
        shown(&phone),
        ["studio: 1 of Some(9), NotRead", "Title of a"]
    );
}

#[test]
fn trouble_on_the_way_can_be_tried_again() {
    let mut phone = opened(1);
    let ask = phone.takes(0, OVERVIEW, "only_removed");
    phone.hears(ask, Came::NoAnswer);
    assert_eq!(shown(&phone), ["studio: 0 of Some(1), NotRead"]);
    phone.all.more_removed(&computer(0));
    phone.goes_on();
    // The session ends, and the next one goes on with it.
    phone.is_away(0, Reach::Connecting);
    phone.is_there(0, 2, everything());
    phone.goes_on();
    phone.answers(0, OVERVIEW, "only_removed", &page(&["a"], 1, None));
    assert_eq!(shown(&phone).len(), 2);
}

/// Somebody leaves the automations from this page and comes back to it later.
#[test]
fn whoever_comes_back_to_the_page_has_it_read_again() {
    let mut phone = opened(1);
    phone.answers(0, OVERVIEW, "only_removed", &page(&["a"], 1, None));
    phone.all.close(phone.now);
    phone.goes_on();
    assert!(phone.asked(0, OVERVIEW, "").is_empty(), "nobody looks");
    phone.watches.clear();
    phone.all.set_shown(true, phone.now);
    phone.looks(View::Removed);
    assert_eq!(shown(&phone), ["studio: 0 of Some(1), OnItsWay"]);
    phone.answers(0, OVERVIEW, "only_removed", &page(&["a"], 1, None));
    assert_eq!(shown(&phone), ["studio: 1 of Some(1), No", "Title of a"]);
}

#[test]
fn a_computer_that_is_paired_while_somebody_looks_is_read_too() {
    let mut phone = opened(0);
    let paired = (0..2).map(|index| Computer {
        key: computer(index),
        name: NAMES[index].into(),
    });
    phone.all.set_computers(paired.collect());
    phone.is_there(1, 1, everything());
    phone.goes_on();
    with_removed(&mut phone, 1, 1);
    phone.answers(1, OVERVIEW, "only_removed", &page(&["a"], 1, None));
    assert_eq!(shown(&phone), ["mbp: 1 of Some(1), No", "Title of a"]);
}

/// The list says another number, and each number leads to one reading: a computer whose list and pages never agree isn't asked
/// for ever.
#[test]
fn what_is_removed_while_somebody_looks_is_read_once() {
    let mut phone = opened(1);
    phone.answers(0, OVERVIEW, "only_removed", &page(&["a"], 1, None));
    with_removed(&mut phone, 0, 2);
    // What is there stays meanwhile.
    assert_eq!(
        shown(&phone),
        ["studio: 1 of Some(1), OnItsWay", "Title of a"]
    );
    // One more is removed before the answer comes, and the answer doesn't have it yet.
    let ask = phone.takes(0, OVERVIEW, "only_removed");
    with_removed(&mut phone, 0, 3);
    phone.hears(ask, Came::Answer(&bytes(&page(&["b", "a"], 2, None))));
    phone.answers(0, OVERVIEW, "only_removed", &page(&["b", "a"], 2, None));
    assert_eq!(shown(&phone).len(), 3);
    with_removed(&mut phone, 0, 3);
    assert!(phone.asked(0, OVERVIEW, "").is_empty());
    // Nobody looks any more.
    phone.looks(home());
    with_removed(&mut phone, 0, 4);
    assert!(phone.asked(0, OVERVIEW, "").is_empty());
}
