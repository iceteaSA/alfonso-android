//! What a tap on the account's alert opens, and when the alerts go.

use cortexkit_fed_client::approvals::ApprovalError;
use phone_devices::{Action, Arrival, Event, Member, Place, Private};
use serde_json::{Value, json};

use crate::support::{
    MINUTE, OWN, Phone, SECOND, device_id, joins, listed, read_in, removal, removal_id, with,
};

/// Taps the alert, and gives the lists that are read for it.
fn taps(phone: &mut Phone, rows: &[Value]) -> Vec<Action> {
    let number = read_in(&phone.does(Event::AlertTapped)).expect("the lists are read at once");
    assert_eq!(phone.devices.arrival(), Some(Arrival::Checking));
    phone.does(Event::Read(
        number,
        Private(Ok(listed(rows))),
        Box::new(Ok(None)),
    ))
}

#[test]
fn one_card_opens_its_page() {
    let mut phone = Phone::ready(&[]);
    let actions = taps(&mut phone, &[joins(1, 1)]);
    assert_eq!(actions, [Action::Show(Place::Page(device_id(1)))]);
    assert_eq!(phone.page().id, device_id(1));
    assert_eq!(phone.devices.arrival(), None);
}

#[test]
fn several_rows_open_the_bell() {
    let broken = with(joins(1, 1), |row| {
        row["fingerprint"] = json!("11".repeat(32))
    });
    for rows in [
        vec![joins(1, 1), removal(2, 2)],
        // One that has no page.
        vec![broken.clone()],
        vec![joins(2, 2), broken],
    ] {
        let mut phone = Phone::ready(&[]);
        assert_eq!(taps(&mut phone, &rows), [Action::Show(Place::Bell)]);
        assert!(phone.devices.page().is_none());
        assert_eq!(phone.devices.arrival(), None);
    }
}

#[test]
fn setup_requests_offer_the_oldest_unopened_and_an_alert_can_reopen_it() {
    let older = with(joins(2, 2), |row| {
        row["created_at_ms"] = json!((crate::support::START - 2 * MINUTE).to_string());
    });
    let rows = [removal(3, 3), joins(1, 1), older];
    let mut phone = Phone::ready(&rows);
    let first = device_id(2);
    let second = device_id(1);
    assert_eq!(phone.devices.setup_request(|_| false), Some(&first));
    assert_eq!(
        phone.devices.setup_request(|id| id == &first),
        Some(&second)
    );
    assert!(phone.devices.page().is_none());

    let actions = phone.does(Event::SetupAlertTapped);
    let number = read_in(&actions).expect("an explicit tap reads at once");
    let actions = phone.does(Event::Read(
        number,
        Private(Ok(listed(&rows))),
        Box::new(Ok(None)),
    ));
    assert_eq!(actions, [Action::Show(Place::SetupRequest(first.clone()))]);
    assert_eq!(phone.page().id, first);

    phone.does(Event::Close);
    assert!(phone.devices.page().is_none());
    phone.reads(Ok(listed(&[removal(3, 3)])));
    assert!(phone.devices.setup_request(|_| false).is_none());
}

#[test]
fn setup_requests_need_a_fresh_list_after_returning() {
    let rows = [joins(1, 1)];
    let mut phone = Phone::ready(&rows);
    let old = phone.begins_reading();
    assert!(phone.devices.setup_request(|_| false).is_some());
    assert!(phone.does(Event::SetupReturned).is_empty());
    assert!(phone.devices.setup_request(|_| false).is_none());
    phone.does(Event::Read(
        old,
        Private(Ok(listed(&rows))),
        Box::new(Ok(None)),
    ));
    assert!(phone.devices.setup_request(|_| false).is_none());

    let fresh =
        read_in(&phone.passes(11 * SECOND)).expect("the usual reader checks on a real return");
    phone.does(Event::Read(
        fresh,
        Private(Ok(listed(&[]))),
        Box::new(Ok(None)),
    ));
    assert!(
        phone.devices.setup_request(|_| false).is_none(),
        "the request ended while the app was away"
    );
    phone.reads(Ok(listed(&[joins(2, 2)])));
    assert_eq!(phone.devices.setup_request(|_| false), Some(&device_id(2)));
}

#[test]
fn no_card_says_so() {
    let mut phone = Phone::ready(&[]);
    let actions = taps(&mut phone, &[]);
    assert_eq!(actions, [Action::ClearAlerts]);
    assert_eq!(phone.devices.arrival(), Some(Arrival::NothingWaits));
    // It stays until the person leaves, whatever comes.
    phone.passes(MINUTE);
    let number = read_in(&phone.does(Event::Connected)).unwrap();
    let lists = Private(Ok(listed(&[joins(1, 1)])));
    assert!(
        phone
            .does(Event::Read(number, lists, Box::new(Ok(None))))
            .is_empty()
    );
    assert_eq!(phone.devices.arrival(), Some(Arrival::NothingWaits));
    phone.does(Event::Close);
    assert_eq!(phone.devices.arrival(), None);
}

/// Also with an old list that still has a card: it may be about another one.
#[test]
fn a_failed_reading_never_says_that_nothing_waits() {
    for rows in [vec![], vec![joins(1, 1)]] {
        let mut phone = Phone::ready(&rows);
        let number = read_in(&phone.does(Event::AlertTapped)).unwrap();
        let end = Private(Err(ApprovalError::Transport));
        assert!(
            phone
                .does(Event::Read(number, end, Box::new(Ok(None))))
                .is_empty()
        );
        assert_eq!(phone.devices.arrival(), Some(Arrival::Failed));
        // "Try again", or the next reading for another reason.
        let number = read_in(&phone.does(Event::LookAgain)).unwrap();
        assert_eq!(phone.devices.arrival(), Some(Arrival::Checking));
        let lists = Private(Ok(listed(&[joins(1, 1)])));
        let actions = phone.does(Event::Read(number, lists, Box::new(Ok(None))));
        assert_eq!(actions, [Action::Show(Place::Page(device_id(1)))]);
    }
}

#[test]
fn a_list_from_before_the_tap_doesnt_count() {
    let mut phone = Phone::ready(&[]);
    let older = phone.begins_reading();
    assert!(phone.does(Event::AlertTapped).is_empty());
    let actions = phone.does(Event::Read(
        older,
        Private(Ok(listed(&[]))),
        Box::new(Ok(None)),
    ));
    assert_eq!(phone.devices.arrival(), Some(Arrival::Checking));
    let number = read_in(&actions).expect("another one begins at once");
    phone.does(Event::Read(
        number,
        Private(Ok(listed(&[removal(1, 1)]))),
        Box::new(Ok(None)),
    ));
    assert_eq!(phone.page().id, removal_id(1));

    // The same when the older one fails.
    let mut phone = Phone::ready(&[]);
    let older = phone.begins_reading();
    phone.does(Event::AlertTapped);
    phone.does(Event::Read(
        older,
        Private(Err(ApprovalError::Transport)),
        Box::new(Ok(None)),
    ));
    assert_eq!(phone.devices.arrival(), Some(Arrival::Checking));
}

/// The app wasn't running, so the tap is there before the store is open.
#[test]
fn a_tap_that_starts_the_app() {
    let mut phone = Phone::new();
    phone.does(Event::Front);
    assert!(phone.does(Event::AlertTapped).is_empty());
    assert_eq!(phone.devices.arrival(), Some(Arrival::Checking));
    let member = Member {
        own_device: OWN.to_owned(),
        registration: None,
        seen: Vec::new(),
        deletion: None,
    };
    let number = read_in(&phone.does(Event::SignedIn(member))).unwrap();
    phone.does(Event::Read(
        number,
        Private(Ok(listed(&[joins(1, 1)]))),
        Box::new(Ok(None)),
    ));
    assert_eq!(phone.page().id, device_id(1));
}

#[test]
fn a_row_that_has_just_gone() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    let actions = phone.does(Event::Open(device_id(5)));
    assert_eq!(phone.devices.arrival(), Some(Arrival::Checking));
    let number = read_in(&actions).unwrap();
    phone.does(Event::Read(
        number,
        Private(Ok(listed(&[joins(1, 1)]))),
        Box::new(Ok(None)),
    ));
    // Not the page of another card, although it's the only one.
    assert_eq!(phone.devices.arrival(), Some(Arrival::NothingWaits));
    assert!(phone.devices.page().is_none());
}

#[test]
fn the_alerts_go_when_nothing_waits_any_more() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    let clears = |actions: &[Action]| actions.contains(&Action::ClearAlerts);
    let actions = phone.reads(Ok(listed(&[])));
    assert!(clears(&actions));
    assert!(!clears(&phone.reads(Ok(listed(&[])))), "once is enough");

    // One that comes while the lists are being read isn't about them.
    let number = phone.begins_reading();
    phone.does(Event::AlertCame);
    assert!(!clears(&phone.does(Event::Read(
        number,
        Private(Ok(listed(&[]))),
        Box::new(Ok(None))
    ))));
    phone.passes(11 * SECOND);
    assert!(!clears(&phone.reads(Err(ApprovalError::Transport))));
    assert!(clears(&phone.reads(Ok(listed(&[])))));

    // While the app was in the back, alerts may have come without its knowing.
    phone.does(Event::Back);
    phone.waits(MINUTE);
    let number = read_in(&phone.does(Event::Front)).unwrap();
    assert!(clears(&phone.does(Event::Read(
        number,
        Private(Ok(listed(&[]))),
        Box::new(Ok(None))
    ))));
}

/// News have come while the lists were on their way, so an empty one isn't the last word.
#[test]
fn an_empty_list_isnt_the_last_word_when_news_are_due() {
    let mut phone = Phone::ready(&[]);
    phone.passes(MINUTE);
    let number = read_in(&phone.does(Event::AlertTapped)).unwrap();
    phone.does(Event::Connected);
    let actions = phone.does(Event::Read(
        number,
        Private(Ok(listed(&[]))),
        Box::new(Ok(None)),
    ));
    assert!(actions.is_empty(), "the alerts stay, too: {actions:?}");
    assert_eq!(phone.devices.arrival(), Some(Arrival::Checking));
    let number = read_in(&phone.passes(11 * SECOND)).unwrap();
    let actions = phone.does(Event::Read(
        number,
        Private(Ok(listed(&[joins(1, 1)]))),
        Box::new(Ok(None)),
    ));
    assert_eq!(actions, [Action::Show(Place::Page(device_id(1)))]);
}
