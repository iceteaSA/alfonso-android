//! What a screen gets of the restore review of each computer, and what its presses become.

use std::sync::Arc;

use phone_all::{
    Automations, AutomationsPage, OnAutomations, ReviewAction, ReviewCard, ReviewDetail,
    ReviewNoticeKind, ReviewPage,
};
use phone_automations::{Action, Filter, View};
use phone_feature::{Change, Computer, Event, Failure, Number, Offers, Order, TapEnd};
use phone_wire::services::BASAL;
use sentences::Sentence;
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, facts, key};

const STATUS: &str = "flow.restore_status";
const RESUME: &str = "flow.restore_resume";
const LIST: &str = "flow.overview_watch";

type Orders = Vec<Order<View, AutomationsPage>>;

fn named(number: u32, name: &str, session: u64, operations: &[&'static str]) -> Computer {
    let mut computer = computer(number, name, Some(session));
    let lists = ["flow.overview", LIST, "flow.enable", "flow.disable"];
    let all = lists.iter().chain(operations).map(|&op| (BASAL, op));
    computer.offers = Offers::new(all, true);
    computer
}

fn looks_for(search: &str) -> View {
    View::All {
        search: search.to_owned(),
        filter: Filter::default(),
    }
}

fn open(computers: &[Computer]) -> (Phone<Automations>, Orders) {
    let mut phone = Phone::new(Automations::default(), facts(computers));
    let orders = phone.hears(Event::Opened(PAGE, looks_for("")));
    (phone, orders)
}

/// The only question about a review among these orders, with its parameters.
fn asked(orders: &Orders) -> (Number, Value) {
    let asks: Vec<_> = (orders.iter())
        .filter_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == STATUS => {
                Some((*number, serde_json::from_str(&call.params).expect("JSON")))
            }
            _ => None,
        })
        .collect();
    assert_eq!(asks.len(), 1, "{orders:?}");
    asks[0].clone()
}

fn changes(orders: &Orders) -> Vec<(Number, Value)> {
    let its = orders.iter().filter_map(|order| match order {
        Order::Tap(tap) => match &tap.change {
            Change::Call { call, .. } if call.operation == RESUME => Some((
                tap.number,
                serde_json::from_str(&call.params).expect("JSON"),
            )),
            other => panic!("another change: {other:?}"),
        },
        _ => None,
    });
    its.collect()
}

fn list_of(orders: &Orders) -> Number {
    let watch = orders.iter().find_map(|order| match order {
        Order::Watch { number, call, .. } if call.operation == LIST => Some(*number),
        _ => None,
    });
    watch.expect("the list is watched")
}

fn body(value: &Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

fn pending(review: &str, count: usize, missed: usize) -> Value {
    json!({"restore": {"run": "spring", "review_id": review, "count": count, "missed": missed}})
}

fn released(choice: &str) -> Value {
    json!({"restore": null, "released": true, "run": "spring", "review_id": "one", "choice": choice})
}

fn answers(phone: &mut Phone<Automations>, number: Number, answer: &Value) -> Orders {
    phone.hears(Event::Answered(number, Ok(body(answer))))
}

/// The phone with studio, whose answer to the first question was this one.
fn with(answer: &Value) -> Phone<Automations> {
    let (mut phone, orders) = open(&[named(1, "studio", 1, &[STATUS, RESUME])]);
    let (number, params) = asked(&orders);
    assert_eq!(params, json!({}));
    answers(&mut phone, number, answer);
    phone
}

fn review(phone: &Phone<Automations>) -> &ReviewPage {
    let [review] = &phone.page().reviews[..] else {
        panic!("one review: {:?}", phone.page().reviews)
    };
    review
}

fn card(phone: &Phone<Automations>) -> &ReviewCard {
    review(phone).card.as_ref().expect("a card")
}

fn press(phone: &mut Phone<Automations>, action: ReviewAction) -> Orders {
    let review = review(phone);
    let input = OnAutomations::Review {
        computer: review.computer.clone(),
        seen: review.seen.expect("it was answered"),
        action,
    };
    phone.hears(Event::Input(PAGE, input))
}

fn text(sentence: &Sentence) -> String {
    sentences::text(sentence)
}

fn labels(card: &ReviewCard) -> Vec<(String, ReviewAction)> {
    let buttons = card.buttons.iter();
    buttons.map(|its| (text(&its.label), its.action)).collect()
}

fn notice(phone: &Phone<Automations>) -> (ReviewNoticeKind, String) {
    let notice = review(phone).notice.as_ref().expect("a notice");
    (notice.kind, text(&notice.text))
}

fn row(id: &str, more: Value) -> Value {
    let mut row = json!({
        "flow_id": id, "title": format!("Title of {id}"), "state": "disabled", "owner": "juniper",
        "audience": null, "disabled": {"by": "operator", "reason": null},
        "allowed_actions": ["resume", "uninstall"],
    });
    let members = row.as_object_mut().expect("an object");
    members.extend(more.as_object().expect("an object").clone());
    row
}

fn held(id: &str, review: &str, resumes: bool) -> Value {
    let restore = json!({"run": "spring", "review_id": review, "would_resume": resumes});
    row(id, json!({"restore": restore}))
}

fn snapshot(digest: &str, rows: &[Value]) -> Vec<u8> {
    body(
        &json!({"frame": "snapshot", "digest": digest, "body": {"removed_count": 0, "flows": rows}}),
    )
}

#[test]
fn the_buttons_name_the_count_and_send_the_choice_they_name() {
    let many = [
        (
            "Switch 5 back on",
            ReviewAction::SwitchBackOn,
            "switch_back_on",
        ),
        ("Keep all off", ReviewAction::KeepOff, "keep_all_off"),
    ];
    let one = [("Switch 1 back on", many[0].1, many[0].2), many[1]];
    let none = [("Done", ReviewAction::KeepOff, "keep_all_off")];
    for (count, buttons) in [(5, &many[..]), (1, &one[..]), (0, &none[..])] {
        for (at, (label, action, choice)) in buttons.iter().enumerate() {
            let mut phone = with(&pending("one", count, 3));
            let before = card(&phone).clone();
            assert_eq!(text(&before.heading), "studio was brought back");
            assert_eq!(before.can_go_on.count as usize, count);
            assert_eq!(before.reminders.count, 3);
            assert!(before.can_press && before.can_open);
            assert_eq!(before.sending, None);
            assert_eq!(before.buttons.len(), buttons.len());
            assert_eq!(labels(&before)[at], ((*label).to_owned(), *action));

            let sent = changes(&press(&mut phone, *action));
            let [(_, params)] = &sent[..] else {
                panic!("one change: {sent:?}")
            };
            let wanted = json!({"run": "spring", "review_id": "one", "choice": choice});
            assert_eq!(*params, wanted);
            let now = card(&phone).clone();
            assert_eq!(now.buttons, before.buttons, "they stay where they are");
            assert!(!now.can_press && !now.can_open);
            assert_eq!(now.sending, Some(*action));
            assert_eq!(notice(&phone).0, ReviewNoticeKind::UnderWay);
            for again in [ReviewAction::SwitchBackOn, ReviewAction::KeepOff] {
                assert!(changes(&press(&mut phone, again)).is_empty());
            }
        }
    }
}

#[test]
fn the_choice_that_the_computer_recorded_is_told_and_not_the_one_pressed() {
    for (action, recorded, says) in [
        (
            ReviewAction::SwitchBackOn,
            "keep_all_off",
            "Choice recorded: Keep all off.",
        ),
        (
            ReviewAction::KeepOff,
            "switch_back_on",
            "Choice recorded: Switch back on.",
        ),
    ] {
        let mut phone = with(&pending("one", 5, 0));
        let sent = changes(&press(&mut phone, action));
        let orders = phone.hears(Event::Tapped(sent[0].0, TapEnd::MayHaveRun));
        let (number, params) = asked(&orders);
        assert_eq!(params, json!({"run": "spring"}), "only the receipt is read");
        assert!(changes(&orders).is_empty());
        answers(&mut phone, number, &released(recorded));
        assert_eq!(review(&phone).card, None);
        assert_eq!(
            notice(&phone),
            (ReviewNoticeKind::Recorded, says.to_owned())
        );
    }
}

#[test]
fn a_receipt_that_doesnt_come_can_be_asked_for_again() {
    let mut phone = with(&pending("one", 5, 0));
    let sent = changes(&press(&mut phone, ReviewAction::SwitchBackOn));
    let orders = phone.hears(Event::Tapped(sent[0].0, TapEnd::MayHaveRun));
    phone.hears(Event::Answered(asked(&orders).0, Err(Failure::TooSlow)));
    let shown = review(&phone).notice.clone().expect("a notice");
    assert_eq!(shown.kind, ReviewNoticeKind::Attention);
    assert_eq!(
        text(shown.check_again.as_ref().expect("a button")),
        "Check again"
    );
    assert!(!card(&phone).can_press);

    let orders = press(&mut phone, ReviewAction::Check);
    assert!(changes(&orders).is_empty(), "the choice never goes twice");
    let (number, params) = asked(&orders);
    assert_eq!(params, json!({"run": "spring"}));
    answers(&mut phone, number, &released("switch_back_on"));
    assert_eq!(notice(&phone).0, ReviewNoticeKind::Recorded);
}

#[test]
fn another_revision_closes_what_was_open_and_takes_only_a_new_press() {
    let mut phone = with(&pending("one", 5, 3));
    let old = review(&phone).seen.expect("a number");
    press(&mut phone, ReviewAction::CanGoOn);
    assert!(card(&phone).detail.is_some());

    let (number, _) = asked(&press(&mut phone, ReviewAction::Refresh));
    assert!(!card(&phone).can_press && !card(&phone).can_open);
    assert_eq!(card(&phone).buttons.len(), 2);
    answers(&mut phone, number, &pending("two", 4, 3));
    let now = card(&phone);
    assert_eq!(now.detail, None);
    assert_eq!(labels(now)[0].0, "Switch 4 back on");
    let says = "This has changed since you looked. Check it again.";
    assert_eq!(
        notice(&phone),
        (ReviewNoticeKind::Attention, says.to_owned())
    );

    let computer = review(&phone).computer.clone();
    for action in [ReviewAction::SwitchBackOn, ReviewAction::CanGoOn] {
        let stale = OnAutomations::Review {
            computer: computer.clone(),
            seen: old,
            action,
        };
        assert!(phone.hears(Event::Input(PAGE, stale)).is_empty());
        assert_eq!(card(&phone).detail, None);
    }
    let sent = changes(&press(&mut phone, ReviewAction::SwitchBackOn));
    assert_eq!(sent[0].1["review_id"], "two");
}

#[test]
fn a_computer_that_is_lost_keeps_its_card_and_one_that_is_unpaired_doesnt() {
    let mut phone = with(&pending("one", 5, 3));
    let before = card(&phone).clone();
    let gone = computer(1, "studio", None);
    phone.learns(facts(&[gone]));
    let now = card(&phone);
    assert_eq!(
        (&now.buttons, &now.heading),
        (&before.buttons, &before.heading)
    );
    assert!(!now.can_press && !now.can_open);
    assert!(changes(&press(&mut phone, ReviewAction::SwitchBackOn)).is_empty());

    let orders = phone.learns(facts(&[named(1, "studio", 2, &[STATUS, RESUME])]));
    assert!(changes(&orders).is_empty(), "nothing goes by itself");
    answers(&mut phone, asked(&orders).0, &pending("one", 5, 3));
    assert!(card(&phone).can_press);

    phone.learns(facts(&[]));
    assert!(phone.page().reviews.is_empty());
}

#[test]
fn a_phone_that_may_only_look_has_no_buttons() {
    let (mut phone, orders) = open(&[named(1, "studio", 1, &[STATUS])]);
    answers(&mut phone, asked(&orders).0, &pending("one", 5, 3));
    let now = card(&phone);
    assert!(now.buttons.is_empty() && !now.can_press && now.can_open);
    assert_eq!(now.can_go_on.count, 5);

    let (phone, orders) = open(&[named(1, "studio", 1, &[])]);
    assert!(
        !orders
            .iter()
            .any(|its| matches!(its, Order::Ask { call, .. } if call.operation == STATUS))
    );
    assert!(phone.page().reviews.is_empty(), "nor is it called well");
}

#[test]
fn a_search_hides_neither_the_card_nor_what_is_behind_it() {
    let (mut phone, orders) = open(&[named(1, "studio", 1, &[STATUS, RESUME])]);
    answers(&mut phone, asked(&orders).0, &pending("one", 2, 0));
    let rows = [
        held("lift", "one", true),
        held("tide", "one", false),
        held("late", "two", true),
        row("plain", json!({})),
    ];
    phone.hears(Event::Frame(list_of(&orders), snapshot("a", &rows)));
    press(&mut phone, ReviewAction::CanGoOn);
    let before = phone.page().clone();
    let Some(ReviewDetail::CanGoOn {
        rows,
        title,
        incomplete,
        ..
    }) = &card(&phone).detail
    else {
        panic!("the page is open")
    };
    assert_eq!(text(title), "Can go on");
    assert_eq!(
        incomplete.as_ref().map(text).as_deref(),
        Some("Only 1 of 2 can be shown here. The button switches all 2 back on.")
    );
    assert_eq!(
        rows.iter().map(|its| &*its.key.id).collect::<Vec<_>>(),
        ["lift"]
    );
    let held: Vec<_> = (before.held.iter())
        .map(|its| (&*its.key.id, text(&its.label), its.is_on_card))
        .collect();
    let label = "Off since studio was brought back".to_owned();
    let wanted = [
        ("late", label.clone(), false),
        ("lift", label.clone(), true),
        ("tide", label, true),
    ];
    assert_eq!(held, wanted);

    phone.hears(Event::Input(
        PAGE,
        OnAutomations::Look(looks_for("nothing like it")),
    ));
    assert!(phone.page().lines.is_empty());
    assert_eq!(phone.page().reviews, before.reviews);
    assert_eq!(phone.page().held, before.held);

    // Not even a press on a button that a screen has drawn too late.
    let tap = OnAutomations::Press(before.held[1].key.clone(), Action::Resume);
    assert!(phone.hears(Event::Input(PAGE, tap)).is_empty());
}

/// Without the card of a review nothing else on the page would say that something waits for it.
#[test]
fn what_a_review_holds_has_a_row_of_its_own_until_its_card_is_there() {
    let (mut phone, orders) = open(&[named(1, "studio", 1, &[STATUS, RESUME])]);
    let rows = [held("a", "one", true)];
    phone.hears(Event::Frame(list_of(&orders), snapshot("a", &rows)));
    let has_row = |phone: &Phone<Automations>| {
        let mut lines = phone.page().lines.iter();
        let is_it = |line: &phone_automations::Line| {
            matches!(line.shows, phone_automations::Shows::Automation(..))
        };
        let paused = matches!(&phone.page().facts.head, phone_automations::Head::All { links: Some(links) } if links.paused.is_some());
        lines.any(is_it) || paused
    };
    assert!(has_row(&phone));
    answers(&mut phone, asked(&orders).0, &pending("one", 1, 0));
    assert!(phone.page().reviews[0].card.is_some());
    assert_eq!(phone.page().held.len(), 1);
}

#[test]
fn reminders_come_page_by_page_and_only_when_the_person_asks() {
    let mut phone = with(&pending("one", 0, 4));
    let read = |phone: &Phone<Automations>| match card(phone).detail.clone() {
        Some(ReviewDetail::Reminders {
            rows,
            is_reading,
            can_read_more,
            incomplete,
            ..
        }) => (rows, is_reading, can_read_more, incomplete.is_some()),
        other => panic!("no reminders: {other:?}"),
    };
    let (number, params) = asked(&press(&mut phone, ReviewAction::Reminders));
    assert_eq!(params["offset"], 0);
    let (rows, is_reading, can_read_more, incomplete) = read(&phone);
    assert_eq!(
        (rows.len(), is_reading, can_read_more, incomplete),
        (0, true, false, false)
    );

    let orders = phone.hears(Event::Answered(number, Err(Failure::TooSlow)));
    assert!(orders.is_empty(), "no other try by itself: {orders:?}");
    let (_, is_reading, can_read_more, incomplete) = read(&phone);
    assert_eq!((is_reading, can_read_more, incomplete), (false, true, true));

    let note = json!({"flow_id": "r", "at_ms": 1_767_312_000_000_i64, "outcome": "not_started",
        "agent_id": "juniper", "title": "Ask the printer", "note": "Ask the printer about the handout."});
    let title = json!({"flow_id": "s", "at_ms": 5, "outcome": "started_unknown", "title": "Close the books"});
    let mut page = pending("one", 0, 4);
    page["reminders"] = json!([note, note, title]);
    page["next_offset"] = 3.into();
    let (number, _) = asked(&press(&mut phone, ReviewAction::MoreReminders));
    answers(&mut phone, number, &page);
    let (rows, _, can_read_more, _) = read(&phone);
    assert!(can_read_more);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0], rows[1], "two that are the same are still two");
    assert_eq!(rows[0].fonso, Some("juniper".into()));
    let texts: Vec<_> = rows.iter().map(|row| row.text.as_ref().map(text)).collect();
    let wanted = "“Ask the printer about the handout.”".to_owned();
    assert_eq!(texts[0], Some(wanted));
    assert_eq!(texts[2], Some("“Close the books”".to_owned()));

    page["reminders"] = json!([{"at_ms": 7}]);
    page["next_offset"] = Value::Null;
    let (number, params) = asked(&press(&mut phone, ReviewAction::MoreReminders));
    assert_eq!(params["offset"], 3);
    answers(&mut phone, number, &page);
    let (rows, is_reading, can_read_more, incomplete) = read(&phone);
    assert_eq!(
        (rows.len(), is_reading, can_read_more, incomplete),
        (4, false, false, false)
    );
    assert_eq!(
        (&rows[3].heading, &rows[3].text),
        (&None, &None),
        "it keeps its place"
    );
}

#[test]
fn what_is_shown_of_a_review_is_made_again_only_when_it_may_differ() {
    let (mut phone, orders) = open(&[
        named(1, "studio", 1, &[STATUS, RESUME]),
        named(2, "attic", 1, &[]),
    ]);
    answers(&mut phone, asked(&orders).0, &pending("one", 1, 0));
    let watch = list_of(&orders);
    phone.hears(Event::Frame(
        watch,
        snapshot("a", &[held("lift", "one", true)]),
    ));
    let before = phone.page().clone();
    assert_eq!(before.reviews.len(), 1);
    for letter in ["l", "li", "lif"] {
        phone.hears(Event::Input(PAGE, OnAutomations::Look(looks_for(letter))));
        assert!(Arc::ptr_eq(&before.reviews, &phone.page().reviews));
        assert!(Arc::ptr_eq(&before.held, &phone.page().held));
    }
    phone.hears(Event::Frame(
        watch,
        snapshot("b", &[row("lift", json!({}))]),
    ));
    assert!(phone.page().held.is_empty());
    let computer = &phone.page().reviews[0].computer;
    assert_eq!(*computer, key(1));
}
