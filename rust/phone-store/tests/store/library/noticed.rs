//! What the phone keeps about additions of other devices, and how far it has read the list.

use std::sync::Arc;

use cortexkit_fed_client::{ClientStore as _, CredentialStore as _, added_computer::AddedComputer};
use phone_store::{ExactPairing, ForSent, LibraryStore};

use super::{BEGINNING, HOUR, Phone, key, pin, token};

const FIRST: &str = "fixture-account-one";
const SECOND: &str = "fixture-account-two";

fn sign_in(store: &LibraryStore, account: &str) {
    store
        .publish_sign_in(token(account, "synthetic-token"), pin("p"))
        .unwrap();
}

fn kept(store: &LibraryStore) -> Vec<(String, Vec<u8>)> {
    let all = store
        .noticed_additions(FIRST)
        .unwrap()
        .additions
        .into_iter();
    all.map(|(request, bytes)| (request, bytes.to_vec()))
        .collect()
}

#[test]
fn what_is_known_of_an_addition_stays_until_another_account() {
    let phone = Phone::new();
    let store = phone.start();
    assert!(store.noticed_additions(FIRST).is_err() && store.mark_additions().is_err());
    sign_in(&store, FIRST);
    store
        .keep_addition(FIRST, "one", Some(b"an early wish"))
        .unwrap();
    store.keep_addition(FIRST, "one", Some(b"a wish")).unwrap();
    store
        .keep_addition(FIRST, "two", Some(b"put away"))
        .unwrap();
    store.keep_addition(FIRST, "two", None).unwrap();
    assert!(store.keep_addition(SECOND, "one", Some(b"x")).is_err());
    drop(store);
    // The name of a computer is in it, so nobody can read it in the file.
    let connection = phone.folder.sqlite("sent.db");
    let query = "SELECT content FROM noticed_additions";
    let sealed: Vec<u8> = connection.query_row(query, [], |row| row.get(0)).unwrap();
    assert!(!sealed.windows(6).any(|part| part == b"a wish"));
    drop(connection);

    let store = phone.start();
    assert_eq!(kept(&store), [("one".to_owned(), b"a wish".to_vec())]);
    phone.wait(HOUR);
    sign_in(&store, FIRST);
    assert_eq!(kept(&store).len(), 1);
    let read = store.noticed_additions(FIRST).unwrap();
    assert_eq!(read.joined_at, Some(BEGINNING), "the first sign-in counts");
    store.keep_additions_read(FIRST, 700, 0).unwrap();

    sign_in(&store, SECOND);
    sign_in(&store, FIRST);
    assert!(kept(&store).is_empty());
    let read = store.noticed_additions(FIRST).unwrap();
    assert_eq!((read.joined_at, read.since), (Some(BEGINNING + HOUR), None));
}

#[test]
fn a_mark_stays_until_a_reading_that_has_begun_after_it() {
    let phone = Phone::new();
    let store = phone.start();
    sign_in(&store, FIRST);
    assert_eq!(store.mark_additions(), Ok(1));
    assert_eq!(store.mark_additions(), Ok(2));
    // This reading has begun between the two.
    store.keep_additions_read(FIRST, 700, 1).unwrap();
    drop(store);
    let read = phone.start().noticed_additions(FIRST).unwrap();
    assert_eq!((read.since, read.marks, read.answered), (Some(700), 2, 1));
}

#[test]
fn a_wish_is_stored_with_the_end_of_the_pairing_or_neither_is() {
    for is_still_paired in [true, false] {
        let phone = Phone::new();
        let store = Arc::new(phone.start());
        sign_in(&store, FIRST);
        let computer = AddedComputer {
            key: key(2),
            name: "Invented computer".into(),
            machine_id: [7; 16],
        };
        let pin = store.add_pin(FIRST.into(), "one".into(), key(1), computer, None);
        pin.watch_removal().pin_peer(key(2)).unwrap();
        let pairing = ExactPairing {
            file_name: store.local_identity().unwrap().incarnation,
            computer: key(2),
            number: store.computers().unwrap()[0].pairing,
        };
        if !is_still_paired {
            store.unpair(key(2), &ForSent::default()).unwrap();
        }
        let wish = store.seal_addition(FIRST, "one", b"a wish").unwrap();
        assert!(kept(&store).is_empty());
        let words = ForSent::default().with_addition(Some(wish));
        assert_eq!(
            store.unpair_local(&pairing, &words).is_ok(),
            is_still_paired
        );
        assert!(!store.is_pinned(key(2)).unwrap());
        assert_eq!(!kept(&store).is_empty(), is_still_paired);
    }
}
