use std::sync::Arc;

use cortexkit_fed_client::ClientStore as _;
use fed_core::identity::PublicKey;
use phone_store::{ExactPairing, ForSent, LibraryStore, PairingBinding, Sent};
use rusqlite::{Connection, params};

use super::{Phone, key};

fn pin(sent: &Sent, store: &LibraryStore, computer: PublicKey) -> ExactPairing {
    store.pin_peer(computer).unwrap();
    let number = store
        .computers()
        .unwrap()
        .into_iter()
        .find(|paired| paired.key == computer)
        .unwrap()
        .pairing;
    ExactPairing {
        file_name: sent.identity().name,
        computer,
        number,
    }
}

fn data_version(connection: &Connection) -> i64 {
    connection
        .query_row("PRAGMA data_version", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn a_demo_cannot_record_a_pairing_for_later_departure() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    let demo = LibraryStore::of_a_demo(sent.clone(), phone.clock());
    let pairing = pin(&sent, &demo, key(1));
    let observer = phone.folder.sqlite("sent.db");
    let before = data_version(&observer);
    demo.remember_pairing_binding(&pairing, "demo").unwrap();
    assert_eq!(demo.pairing_binding(&pairing), Ok(PairingBinding::Missing));
    assert_eq!(data_version(&observer), before);
}

#[test]
fn the_first_id_survives_conflict_and_no_evidence_afterward_writes() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    let store = phone.library(sent.clone());
    let pairing = pin(&sent, &store, key(1));
    let observer = phone.folder.sqlite("sent.db");
    assert_eq!(store.pairing_binding(&pairing), Ok(PairingBinding::Missing));
    store.remember_pairing_binding(&pairing, "A").unwrap();
    assert_eq!(
        store.pairing_binding(&pairing),
        Ok(PairingBinding::Bound("A".into()))
    );
    let bound = data_version(&observer);
    store.remember_pairing_binding(&pairing, "A").unwrap();
    assert_eq!(data_version(&observer), bound);

    store.remember_pairing_binding(&pairing, "B").unwrap();
    let conflicted = data_version(&observer);
    assert_ne!(conflicted, bound);
    assert_eq!(
        store.pairing_binding(&pairing),
        Ok(PairingBinding::Unusable)
    );
    store.remember_pairing_binding(&pairing, "B").unwrap();
    assert_eq!(data_version(&observer), conflicted);
    drop((store, sent));

    let sent = Arc::new(phone.folder.open().sent);
    let store = phone.library(sent.clone());
    let reopened = data_version(&observer);
    store.remember_pairing_binding(&pairing, "A").unwrap();
    assert_eq!(data_version(&observer), reopened);
    assert_eq!(
        store.pairing_binding(&pairing),
        Ok(PairingBinding::Unusable)
    );
    let row: (String, i64) = observer
        .query_row(
            "SELECT remote_id, conflicted FROM pairing_bindings WHERE pairing = ?1",
            [pairing.number],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(row, ("A".into(), 1));

    let next = pin(&sent, &store, key(1));
    assert!(next.number > pairing.number);
    assert_eq!(
        store.pairing_binding(&pairing),
        Ok(PairingBinding::NotCurrent)
    );
    assert_eq!(store.pairing_binding(&next), Ok(PairingBinding::Missing));
    store.remember_pairing_binding(&pairing, "late").unwrap();
    store.remember_pairing_binding(&next, "B").unwrap();
    assert_eq!(
        store.pairing_binding(&next),
        Ok(PairingBinding::Bound("B".into()))
    );
    let count = || {
        observer
            .query_row("SELECT count(*) FROM pairing_bindings", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap()
    };
    assert_eq!(count(), 1);
    store.unpair(next.computer, &ForSent::default()).unwrap();
    store.remember_pairing_binding(&next, "late").unwrap();
    assert_eq!(store.pairing_binding(&next), Ok(PairingBinding::NotCurrent));
    assert_eq!(count(), 0);
}

#[test]
fn ids_are_printable_ascii_of_one_to_128_bytes_without_trimming() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    let store = phone.library(sent.clone());
    let first = pin(&sent, &store, key(1));
    let observer = phone.folder.sqlite("sent.db");
    let empty = data_version(&observer);
    for rejected in ["".into(), "a".repeat(129), "a\x7f".into(), "é".into()] {
        store.remember_pairing_binding(&first, &rejected).unwrap();
        assert_eq!(store.pairing_binding(&first), Ok(PairingBinding::Missing));
    }
    assert_eq!(data_version(&observer), empty);

    for (pairing, id) in [
        (first, " ".into()),
        (
            pin(&sent, &store, key(2)),
            format!(" {}~ ", "x".repeat(125)),
        ),
    ] {
        store.remember_pairing_binding(&pairing, &id).unwrap();
        assert_eq!(
            store.pairing_binding(&pairing),
            Ok(PairingBinding::Bound(id))
        );
    }
}

#[test]
fn malformed_and_unreadable_stored_ids_do_not_authorize_departure() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    let store = phone.library(sent.clone());
    let pairing = pin(&sent, &store, key(1));
    store
        .remember_pairing_binding(&pairing, "original")
        .unwrap();
    let connection = phone.folder.sqlite("sent.db");
    for invalid in [b"".as_slice(), b"\x00", b"\xff"] {
        connection
            .execute(
                "UPDATE pairing_bindings SET remote_id = CAST(?1 AS TEXT) WHERE pairing = ?2",
                params![invalid, pairing.number],
            )
            .unwrap();
        assert_eq!(
            store.pairing_binding(&pairing),
            Ok(PairingBinding::Unusable)
        );
        let version = data_version(&connection);
        store.remember_pairing_binding(&pairing, "new").unwrap();
        assert_eq!(data_version(&connection), version);
    }
}

#[test]
fn evidence_needs_the_current_peer_number_and_full_file_name() {
    let first = Phone::new();
    let sent = Arc::new(first.folder.open().sent);
    let store = first.library(sent.clone());
    let pairing = pin(&sent, &store, key(1));
    let other = pin(&sent, &store, key(2));
    let wrong = ExactPairing {
        computer: other.computer,
        ..pairing.clone()
    };
    store
        .remember_pairing_binding(&wrong, "wrong peer")
        .unwrap();
    assert_eq!(
        store.pairing_binding(&wrong),
        Ok(PairingBinding::NotCurrent)
    );
    assert_eq!(store.pairing_binding(&other), Ok(PairingBinding::Missing));
    assert_eq!(store.pairing_binding(&pairing), Ok(PairingBinding::Missing));

    let second = Phone::new();
    let sent = Arc::new(second.folder.open().sent);
    let store = second.library(sent.clone());
    let current = pin(&sent, &store, pairing.computer);
    assert_eq!(current.number, pairing.number);
    assert_ne!(current.file_name, pairing.file_name);
    store
        .remember_pairing_binding(&pairing, "old file")
        .unwrap();
    assert_eq!(
        store.pairing_binding(&pairing),
        Ok(PairingBinding::NotCurrent)
    );
    assert_eq!(store.pairing_binding(&current), Ok(PairingBinding::Missing));

    store.keep_computer_refusal(current.number, true).unwrap();
    store
        .remember_pairing_binding(&current, "removed by computer")
        .unwrap();
    assert_eq!(
        store.pairing_binding(&current),
        Ok(PairingBinding::NotCurrent)
    );
    store.keep_computer_refusal(current.number, false).unwrap();
    assert_eq!(store.pairing_binding(&current), Ok(PairingBinding::Missing));
}
