//! The offer of a computer to pair this phone with others, too.

use phone_join::{
    Account, Action, ConfirmResult, Event, LeftOut, Offer, OfferId, OfferState, OfferStep, Secret,
    WhyNotPaired,
};
use phone_merge::ComputerKey;

use crate::confirming::is_comparing;
use crate::support::{MINUTE, Phone, QR, SECOND};

const FIRST: OfferId = OfferId(1);
const SECOND_ONE: OfferId = OfferId(2);

fn paired_phone() -> Phone {
    Phone::with(Account::Joined {
        has_computers: true,
    })
}

fn keys(names: &[&str]) -> Vec<ComputerKey> {
    names.iter().map(|name| ComputerKey::from(*name)).collect()
}

fn offer(names: &[&str]) -> Offer {
    Offer {
        from: "studio".to_owned(),
        computers: (names.iter())
            .map(|name| (ComputerKey::from(*name), format!("{name}-pc")))
            .collect(),
        left_out: Vec::new(),
    }
}

fn with_stranger(mut offer: Offer) -> Offer {
    offer.left_out.push(LeftOut {
        claimed: Some("attic".to_owned()),
        fingerprint: "1a2b3c4d".to_owned(),
    });
    offer
}

fn yes(id: OfferId, names: &[&str]) -> Event {
    Event::AcceptOffer {
        offer: id,
        computers: keys(names),
    }
}

fn step(phone: &Phone) -> Option<(OfferId, OfferStep)> {
    phone.joining.offer().map(|sheet| (sheet.id, sheet.step))
}

fn states(phone: &Phone) -> Vec<OfferState> {
    let sheet = phone.joining.offer().expect("there is a sheet");
    sheet
        .computers
        .iter()
        .map(|row| row.state.clone())
        .collect()
}

fn news(states: &[(&str, OfferState)]) -> Vec<(ComputerKey, OfferState)> {
    let one = |(name, state): &(&str, OfferState)| (ComputerKey::from(*name), state.clone());
    states.iter().map(one).collect()
}

#[test]
fn one_yes_pairs_with_exactly_what_stands_on_the_sheet() {
    let mut phone = paired_phone();
    assert!(phone.listens);
    assert_eq!(phone.does(Event::Offered(FIRST, offer(&["a", "b"]))), []);
    assert_eq!(step(&phone), Some((FIRST, OfferStep::Asks)));
    // Neither fewer nor more nor others, and not for another sheet.
    for wrong in [
        yes(FIRST, &["a"]),
        yes(FIRST, &["a", "b", "c"]),
        yes(FIRST, &["a", "c"]),
        yes(FIRST, &[]),
        yes(SECOND_ONE, &["a", "b"]),
    ] {
        assert_eq!(phone.does(wrong), []);
    }
    let answer = Action::AnswerOffer(FIRST, keys(&["a", "b"]));
    assert_eq!(phone.does(yes(FIRST, &["a", "b"])), [answer]);
    assert_eq!(phone.does(yes(FIRST, &["a", "b"])), []);
    assert_eq!(step(&phone), Some((FIRST, OfferStep::Pairs)));
    assert_eq!(states(&phone), [OfferState::Waiting, OfferState::Waiting]);
    assert!(phone.joining.is_pairing());

    phone.does(Event::OfferGoesOn(
        FIRST,
        news(&[("b", OfferState::Paired)]),
    ));
    assert_eq!(states(&phone), [OfferState::Waiting, OfferState::Paired]);
    // It can't be closed before it's over.
    assert_eq!(phone.does(Event::CloseOffer(FIRST)), []);
    assert!(phone.joining.offer().is_some());
    let not = OfferState::NotPaired(WhyNotPaired::NotReached);
    let last = news(&[("a", not.clone()), ("b", OfferState::Paired)]);
    phone.does(Event::OfferEnded(FIRST, last));
    assert_eq!(step(&phone), Some((FIRST, OfferStep::Over { paired: 1 })));
    assert_eq!(states(&phone), [not, OfferState::Paired]);
    phone.does(Event::CloseOffer(FIRST));
    assert_eq!(step(&phone), None);
    assert_eq!(phone.joining.wake_at(), None);
}

#[test]
fn not_now_is_an_answer() {
    let mut phone = paired_phone();
    phone.does(Event::Offered(FIRST, offer(&["a"])));
    let answer = Action::AnswerOffer(FIRST, Vec::new());
    assert_eq!(phone.does(Event::CloseOffer(FIRST)), [answer]);
    assert_eq!(step(&phone), None);
}

#[test]
fn a_computer_that_isnt_in_the_list_is_named_and_never_paired() {
    let mut phone = paired_phone();
    let stranger = with_stranger(offer(&["a"]));
    phone.does(Event::Offered(FIRST, stranger));
    let sheet = phone.joining.offer().expect("there is a sheet");
    assert_eq!(sheet.left_out.len(), 1);
    assert_eq!(sheet.computers.len(), 1);
    phone.does(Event::CloseOffer(FIRST));

    // Alone it's only said, and the computer has its answer already.
    let stranger = with_stranger(offer(&[]));
    let answer = Action::AnswerOffer(SECOND_ONE, Vec::new());
    assert_eq!(phone.does(Event::Offered(SECOND_ONE, stranger)), [answer]);
    let end = Event::OfferEnded(SECOND_ONE, Vec::new());
    phone.does(end);
    assert_eq!(step(&phone), Some((SECOND_ONE, OfferStep::NothingToPair)));
    assert_eq!(phone.does(Event::CloseOffer(SECOND_ONE)), []);
    assert_eq!(step(&phone), None);
}

#[test]
fn what_the_phone_has_already_shows_nothing() {
    let mut phone = paired_phone();
    let answer = Action::AnswerOffer(FIRST, Vec::new());
    assert_eq!(phone.does(Event::Offered(FIRST, offer(&[]))), [answer]);
    assert_eq!(step(&phone), None);
}

#[test]
fn an_offer_ends_after_two_minutes_and_says_so_only_to_whoever_sees_it() {
    let mut phone = paired_phone();
    phone.does(Event::Offered(FIRST, offer(&["a"])));
    phone.passes(SECOND);
    phone.does(Event::Offered(SECOND_ONE, offer(&["b"])));
    // The second one waits, and its time runs all the same.
    assert_eq!(step(&phone), Some((FIRST, OfferStep::Asks)));
    let dropped = phone.waits(2 * MINUTE);
    assert_eq!(
        dropped,
        [Action::DropOffer(FIRST), Action::DropOffer(SECOND_ONE)]
    );
    assert_eq!(step(&phone), Some((FIRST, OfferStep::Ended)));
    assert_eq!(phone.does(yes(FIRST, &["a"])), []);
    phone.does(Event::CloseOffer(FIRST));
    assert_eq!(step(&phone), None);
}

#[test]
fn an_offer_whose_session_ends_says_so_while_its_seen() {
    let mut phone = paired_phone();
    phone.does(Event::Offered(FIRST, offer(&["a"])));
    phone.does(Event::Offered(SECOND_ONE, offer(&["b"])));
    phone.does(Event::OfferEnded(SECOND_ONE, Vec::new()));
    phone.does(Event::OfferEnded(FIRST, Vec::new()));
    assert_eq!(step(&phone), Some((FIRST, OfferStep::Ended)));
    phone.does(Event::CloseOffer(FIRST));
    assert_eq!(step(&phone), None);
}

#[test]
fn the_back_ends_an_offer_before_the_yes_and_not_after_it() {
    let mut phone = paired_phone();
    phone.does(Event::Offered(FIRST, offer(&["a"])));
    assert_eq!(phone.does(Event::Back), [Action::DropOffer(FIRST)]);
    assert!(!phone.listens);
    assert_eq!(phone.does(Event::Front), []);
    assert_eq!(step(&phone), None);
    assert!(phone.listens);

    phone.does(Event::Offered(SECOND_ONE, offer(&["a"])));
    phone.does(yes(SECOND_ONE, &["a"]));
    assert_eq!(phone.does(Event::Back), []);
    assert!(phone.joining.is_pairing());
    // After three minutes the connections are closed. The library then says how far it was.
    let dropped = phone.does(Event::TookTooLong);
    assert_eq!(dropped, [Action::DropOffer(SECOND_ONE)]);
    let last = news(&[("a", OfferState::NoAnswer)]);
    phone.does(Event::OfferEnded(SECOND_ONE, last));
    phone.does(Event::Front);
    assert_eq!(states(&phone), [OfferState::NoAnswer]);
}

/// An offer that comes while the app is in the back is seen by nobody.
#[test]
fn nothing_is_offered_in_the_back() {
    let mut phone = paired_phone();
    phone.does(Event::Back);
    let came = phone.does(Event::Offered(FIRST, offer(&["a"])));
    assert_eq!(came, [Action::DropOffer(FIRST)]);
}

#[test]
fn a_library_that_never_ends_leaves_nobody_called_unpaired() {
    let mut phone = paired_phone();
    phone.does(Event::Offered(FIRST, offer(&["a", "b"])));
    phone.does(yes(FIRST, &["a", "b"]));
    let paired = news(&[("a", OfferState::Paired), ("b", OfferState::Pairing)]);
    phone.does(Event::OfferGoesOn(FIRST, paired));
    assert_eq!(phone.waits(4 * MINUTE), [Action::DropOffer(FIRST)]);
    assert_eq!(states(&phone), [OfferState::Paired, OfferState::NoAnswer]);
}

#[test]
fn the_page_of_a_pairing_goes_first() {
    // By a code: the library has a place of its own for it, so the offer stays and waits.
    let mut phone = paired_phone();
    phone.scans();
    assert_eq!(phone.does(Event::Offered(FIRST, offer(&["a"]))), []);
    assert_eq!(step(&phone), None);
    assert_eq!(phone.does(yes(FIRST, &["a"])), []);
    assert_eq!(phone.does(Event::CloseOffer(FIRST)), []);
    phone.does(Event::Close);
    assert_eq!(step(&phone), Some((FIRST, OfferStep::Asks)));

    // By comparing: there is one place for both, so the offer is given up without an answer, and comes again afterwards.
    let actions = phone.does(Event::Confirm {
        computer: "aa".into(),
        name: Some("home-pc".to_owned()),
    });
    assert_eq!(actions[0], Action::DropOffer(FIRST));
    let Action::Confirm { pairing, .. } = &actions[1] else {
        panic!("{actions:?}");
    };
    phone.does(Event::ConfirmingEnded(*pairing, ConfirmResult::Declined));
    phone.does(Event::Offered(SECOND_ONE, offer(&["a"])));
    assert_eq!(step(&phone), None);
    phone.does(Event::Close);
    assert_eq!(step(&phone), Some((SECOND_ONE, OfferStep::Asks)));
}

#[test]
fn while_an_offer_runs_nothing_else_is_paired() {
    let mut phone = paired_phone();
    phone.does(Event::Offered(FIRST, offer(&["a"])));
    phone.does(yes(FIRST, &["a"]));
    assert_eq!(phone.does(Event::Scanned(Secret::new(QR))), []);
    let confirm = Event::Confirm {
        computer: "aa".into(),
        name: Some("home-pc".to_owned()),
    };
    assert_eq!(phone.does(confirm), []);
    phone.does(Event::OfferEnded(FIRST, news(&[("a", OfferState::Paired)])));
    // The sheet with the results is no pairing.
    is_comparing(&mut phone);
}
