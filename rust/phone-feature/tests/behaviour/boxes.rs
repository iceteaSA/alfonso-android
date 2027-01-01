//! A box hides the types of a feature, and the facts find what somebody looks for.

use std::sync::Arc;

use phone_feature::{
    Boxed, Event, Facts, Failure, Feature as _, Now, Offer, Offers, Order, Parcel, Random, Said,
    TapEnd,
};

use crate::counter::Counter;

const NOW: Now = Now {
    steady: 5,
    real: 1_800_000_000_000,
};

#[test]
fn what_goes_through_a_box_comes_out_as_it_was() {
    let mut boxed = Boxed::new(Counter::new(Random::system()));
    let facts = Arc::new(Facts::default());
    assert_eq!(
        (boxed.name, boxed.keeps, boxed.lasts),
        ("counter", 100, 1_000)
    );
    let studio = phone_feature::ComputerKey::from("studio");
    let orders = boxed.hears(Event::Opened(7, Parcel::new(studio)), &facts, NOW);
    let shown = orders.into_iter().find_map(|order| match order {
        Order::Shows(7, page) => page.open::<crate::counter::Page>(),
        _ => None,
    });
    assert_eq!(shown.expect("the page is there at once").count, None);
}

#[test]
fn a_parcel_says_nothing_of_what_is_in_it() {
    let words = Parcel::new("a word of the person".to_owned());
    assert_eq!(format!("{words:?}"), "Parcel(..)");
    assert_eq!(words.clone(), words);
    assert_ne!(Parcel::new(1_u8), Parcel::new(1_u8));
    assert_eq!(words.clone().open::<u8>(), None);
    assert_eq!(
        words.open::<String>().as_deref(),
        Some("a word of the person")
    );
}

#[test]
fn a_transcript_event_does_not_log_its_words() {
    let words = "a dictated private purpose";
    let event = Event::<(), ()>::Said(
        7,
        "purpose".into(),
        Said {
            recording: "one".into(),
            words: words.into(),
            cursor: None,
        },
    );
    assert!(!format!("{event:?}").contains(words));
}

/// A page that calls a computer too old while its services are still starting would send the person to an update for nothing.
#[test]
fn what_is_missing_in_the_first_moment_may_still_come() {
    let first = Offers::new([("aft", "shells.watch")], false);
    assert_eq!(first.of("aft", "shells.watch"), Offer::Yes);
    assert_eq!(first.of("aft", "shells.output"), Offer::NotKnownYet);
    assert_eq!(
        Offers::default().of("aft", "shells.watch"),
        Offer::NotKnownYet
    );
    let settled = Offers::new([("aft", "shells.watch")], true);
    assert_eq!(settled.of("aft", "shells.output"), Offer::No);
}

#[test]
fn a_key_has_32_hex_digits_and_comes_once() {
    let mut random = Random::system();
    let keys: std::collections::BTreeSet<String> = (0..1_000).map(|_| random.key()).collect();
    assert_eq!(keys.len(), 1_000);
    let is_hex = |key: &String| key.len() == 32 && key.bytes().all(|it| it.is_ascii_hexdigit());
    assert!(keys.iter().all(is_hex));
    assert_ne!(random.bytes::<20>(), [0; 20]);
    assert_ne!(Random::system().key(), Random::system().key());
}

/// What a computer writes into a refusal can hold names, and a record must have none.
#[test]
fn a_refusal_shows_only_its_code_in_a_record() {
    let (code, detail) = ("denied".to_owned(), Some(b"a name".to_vec()));
    let message = Some("a sentence with a name".to_owned());
    let failure = Failure::Refused {
        code: code.clone(),
        detail: detail.clone(),
        message: message.clone(),
    };
    assert_eq!(format!("{failure:?}"), "Refused(denied)");
    let end = TapEnd::Refused {
        code,
        detail,
        message,
    };
    assert_eq!(format!("{end:?}"), "Refused(denied)");
}
