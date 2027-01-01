//! Durable reservations and the driver listing, without creating any connection.

mod cleanup;
mod events;
mod settlement;

use std::sync::Barrier;
use std::time::UNIX_EPOCH;

use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::control::RegistryStore as _;
use phone_store::{DepartureReservation, DepartureState, ExactPairing, ForSent};
use rusqlite::{Connection, params};

use super::*;

const REMOTE_ID: &str = "  first pairing  ";
const EXPIRY: i64 = BEGINNING + 30 * DAY;

struct Setup {
    phone: Phone,
    sent: Arc<Sent>,
    store: LibraryStore,
}

impl Setup {
    fn new() -> Self {
        let setup = Self::open(Phone::new());
        setup.sign_in("ada");
        setup
    }

    fn open(phone: Phone) -> Self {
        let sent = Arc::new(phone.folder.open().sent);
        unlock(&sent);
        let store = phone.library(sent.clone());
        Self { phone, sent, store }
    }

    fn reopen(self) -> Self {
        let Self { phone, sent, store } = self;
        drop(store);
        drop(sent);
        Self::open(phone)
    }

    fn db(&self) -> Connection {
        self.phone.folder.sqlite("sent.db")
    }

    fn sign_in(&self, account: &str) {
        self.store
            .publish_sign_in(token(account, "seal"), pin(account))
            .unwrap();
    }

    fn remove(&self, number: i64) -> ExactPairing {
        let computer = key(number);
        let (pairing, _) = self.pair(computer, number, REMOTE_ID);
        self.remove_pairing(&pairing);
        pairing
    }

    fn pair(&self, computer: PublicKey, proof: i64, remote_id: &str) -> (ExactPairing, String) {
        self.store.pin_peer(computer).unwrap();
        self.store
            .keep_first_machine_id(computer, &[1; 16])
            .unwrap();
        self.store
            .learn_address(computer, "192.0.2.1:9444")
            .unwrap();
        let proof = prove(&self.store, computer, proof);
        let pairing = ExactPairing {
            file_name: self.sent.identity().name,
            computer,
            number: self
                .store
                .computers()
                .unwrap()
                .into_iter()
                .find(|row| row.key == computer)
                .unwrap()
                .pairing,
        };
        self.store
            .remember_pairing_binding(&pairing, remote_id)
            .unwrap();
        (pairing, proof)
    }

    fn remove_pairing(&self, pairing: &ExactPairing) {
        assert_eq!(
            self.store
                .remove_explicitly(pairing, &ForSent::default())
                .unwrap(),
            phone_store::ExplicitRemoval::DepartureStored(pairing.number)
        );
    }
}

// Non-ready states normally come from settlement; exercise them here without fabricating a network result.
fn set_delivery(db: &Connection, pairing: &ExactPairing, state: &str, attempt: i64) {
    db.execute(
        "UPDATE departures SET state = ?2, attempt = ?3 WHERE computer = ?1",
        params![pairing.computer.to_hex(), state, attempt],
    )
    .unwrap();
}

fn delivery(db: &Connection, pairing: &ExactPairing) -> (String, i64, i64) {
    db.query_row(
        "SELECT state, attempt, expires_at FROM departures WHERE computer = ?1",
        [pairing.computer.to_hex()],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .unwrap()
}

fn reserve_both_refused(store: &LibraryStore, pairing: &ExactPairing) {
    assert!(store.reserve_departure(pairing).unwrap().is_none());
    assert!(store.reserve_dormant_departure(pairing).unwrap().is_none());
}

fn assert_reservation(held: &DepartureReservation, pairing: &ExactPairing, attempt: i64) {
    assert_eq!(held.pairing(), pairing);
    assert_eq!(held.account(), "ada");
    assert_eq!(held.remote_id().as_bytes(), REMOTE_ID.as_bytes());
    assert_eq!(held.attempt(), attempt);
}

#[test]
fn two_library_stores_share_one_committed_reservation_without_an_ordinary_pin() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let other = setup.phone.library(setup.sent.clone());
    let start = Barrier::new(2);
    let reserve = |store: &LibraryStore| {
        start.wait();
        store.reserve_departure(&pairing).unwrap()
    };
    let (a, b) = std::thread::scope(|scope| {
        let a = scope.spawn(|| reserve(&setup.store));
        let b = reserve(&other);
        (a.join().unwrap(), b)
    });
    let held = match (a, b) {
        (Some(held), None) | (None, Some(held)) => held,
        attempts => panic!("expected one reservation, got {attempts:?}"),
    };
    assert_reservation(&held, &pairing, 1);
    assert_eq!(
        delivery(&setup.db(), &pairing),
        ("in_flight".into(), 1, EXPIRY)
    );
    let peer = pairing.computer;
    for store in [&setup.store, &other] {
        reserve_both_refused(store, &pairing);
        assert_eq!(
            store.list_departures(None).unwrap()[0].state,
            DepartureState::InFlight
        );
        assert!(!store.is_pinned(peer).unwrap());
        assert_eq!(store.peer_machine_id(peer).unwrap(), None);
        assert_eq!(store.proof_key(peer).unwrap(), None);
        assert_eq!(store.pairing_record(peer).unwrap(), None);
        assert!(store.registry_row("ada", peer).unwrap().is_none());
        assert!(!store.learn_address(peer, "192.0.2.2:9444").unwrap());
        let (members, computers) = store.members().unwrap();
        assert!(
            members.computers.is_empty() && members.pairings.is_empty() && computers.is_empty()
        );
        assert!(store.computers().unwrap().is_empty());
    }
}

#[test]
fn a_failed_reservation_commit_publishes_neither_the_attempt_nor_its_owner() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let db = setup.db();
    assert_eq!(setup.sent.sqlite_setting("foreign_keys").unwrap(), "1");
    db.execute_batch(
        "CREATE TABLE parent (id INTEGER PRIMARY KEY);
         CREATE TABLE child (parent INTEGER REFERENCES parent(id) DEFERRABLE INITIALLY DEFERRED);
         CREATE TRIGGER stop_reserve AFTER UPDATE OF state ON departures
         WHEN NEW.state = 'in_flight' BEGIN INSERT INTO child VALUES (1); END;",
    )
    .unwrap();
    let failed = setup.store.reserve_departure(&pairing);
    assert!(failed.is_err(), "expected COMMIT to fail, got {failed:?}");
    assert_eq!(delivery(&db, &pairing), ("ready".into(), 0, EXPIRY));
    assert_eq!(
        setup.store.list_departures(None).unwrap()[0].state,
        DepartureState::Ready
    );
    db.execute_batch("DROP TRIGGER stop_reserve;").unwrap();
    let held = setup.store.reserve_departure(&pairing).unwrap().unwrap();
    assert_reservation(&held, &pairing, 1);
}

#[test]
fn release_drop_and_reopen_lose_ownership_but_cannot_offer_a_second_attempt() {
    let setup = Setup::new();
    let released = setup.remove(1);
    let dropped = setup.remove(2);
    let interrupted = setup.remove(3);
    setup
        .store
        .reserve_departure(&released)
        .unwrap()
        .unwrap()
        .release();
    drop(setup.store.reserve_departure(&dropped).unwrap().unwrap());
    let old_handle = setup
        .store
        .reserve_departure(&interrupted)
        .unwrap()
        .unwrap();
    let before = setup.store.list_departures(None).unwrap();
    assert_eq!(before[0].state, DepartureState::Unknown);
    assert_eq!(before[1].state, DepartureState::Unknown);
    assert_eq!(before[2].state, DepartureState::InFlight);
    assert_eq!(Arc::strong_count(&setup.sent), 2);
    let open_sent = Arc::downgrade(&setup.sent);

    // The old handle stays in scope, but it does not keep the file open.
    let setup = setup.reopen();
    assert!(open_sent.upgrade().is_none());
    drop(old_handle);
    let db = setup.db();
    let rows = setup.store.list_departures(None).unwrap();
    assert_eq!(rows.len(), 3);
    for (row, pairing) in rows.iter().zip([released, dropped, interrupted]) {
        assert_eq!(row.pairing, pairing);
        assert_eq!(row.state, DepartureState::Unknown);
        assert_eq!(row.expires_at, EXPIRY);
        assert_eq!(delivery(&db, &pairing), ("in_flight".into(), 1, EXPIRY));
        reserve_both_refused(&setup.store, &pairing);
    }
}

#[test]
fn reopen_lists_each_state_and_only_the_matching_reserve_mode_can_take_it() {
    let setup = Setup::new();
    let expired = setup.remove(1);
    let dormant_expired = setup.remove(2);
    setup.phone.jump(DAY);
    let ready = setup.remove(3);
    let dormant = setup.remove(4);
    let unknown = setup.remove(5);
    let near_expiry = setup.remove(6);
    {
        let db = setup.db();
        set_delivery(&db, &dormant_expired, "dormant", 1);
        set_delivery(&db, &dormant, "dormant", 4);
        set_delivery(&db, &unknown, "unknown", 3);
    }
    setup.phone.jump(29 * DAY);
    let setup = setup.reopen();
    let expected = [
        (&expired, DepartureState::Ready, EXPIRY),
        (&dormant_expired, DepartureState::Dormant, EXPIRY),
        (&ready, DepartureState::Ready, EXPIRY + DAY),
        (&dormant, DepartureState::Dormant, EXPIRY + DAY),
        (&unknown, DepartureState::Unknown, EXPIRY + DAY),
        (&near_expiry, DepartureState::Ready, EXPIRY + DAY),
    ];
    let page = setup.store.list_departures(None).unwrap();
    assert_eq!(page.len(), expected.len());
    for (row, (pairing, state, expiry)) in page.iter().zip(expected) {
        assert_eq!(
            (&row.pairing, row.state, row.expires_at),
            (pairing, state, expiry)
        );
    }
    for pairing in [&expired, &dormant_expired, &unknown] {
        reserve_both_refused(&setup.store, pairing);
    }
    assert!(
        setup
            .store
            .reserve_dormant_departure(&ready)
            .unwrap()
            .is_none()
    );
    assert!(setup.store.reserve_departure(&dormant).unwrap().is_none());
    let ready_held = setup.store.reserve_departure(&ready).unwrap().unwrap();
    let dormant_held = setup
        .store
        .reserve_dormant_departure(&dormant)
        .unwrap()
        .unwrap();
    assert_reservation(&ready_held, &ready, 1);
    assert_reservation(&dormant_held, &dormant, 5);
    setup.phone.jump(DAY - 1);
    assert_reservation(
        &setup
            .store
            .reserve_departure(&near_expiry)
            .unwrap()
            .unwrap(),
        &near_expiry,
        1,
    );
    let db = setup.db();
    assert_eq!(delivery(&db, &expired), ("ready".into(), 0, EXPIRY));
    assert_eq!(
        delivery(&db, &dormant_expired),
        ("dormant".into(), 1, EXPIRY)
    );
    assert_eq!(delivery(&db, &ready), ("in_flight".into(), 1, EXPIRY + DAY));
    assert_eq!(
        delivery(&db, &dormant),
        ("in_flight".into(), 5, EXPIRY + DAY)
    );
}

#[test]
fn any_pairing_record_blocks_both_modes_until_deleted_without_success() {
    let setup = Setup::new();
    let ready = setup.remove(1);
    let dormant = setup.remove(2);
    set_delivery(&setup.db(), &dormant, "dormant", 1);
    for pairing in [&ready, &dormant] {
        let start = PairingStart {
            id: [3; 32],
            target: pairing.computer,
            class: Class::App,
        };
        setup.store.begin_pairing(start).unwrap();
        reserve_both_refused(&setup.store, pairing);
        for matched_at in [SystemTime::now(), UNIX_EPOCH] {
            let receipt = reach_receipt(&setup.store, pairing.computer, matched_at);
            reserve_both_refused(&setup.store, pairing);
            assert!(
                setup
                    .store
                    .replace_pairing(&PairingRecord::Matched(receipt), None)
                    .unwrap()
            );
        }
    }
    assert_reservation(
        &setup.store.reserve_departure(&ready).unwrap().unwrap(),
        &ready,
        1,
    );
    assert_reservation(
        &setup
            .store
            .reserve_dormant_departure(&dormant)
            .unwrap()
            .unwrap(),
        &dormant,
        2,
    );
}

#[test]
fn both_modes_require_the_current_readable_account() {
    let setup = Setup::new();
    let ready = setup.remove(1);
    let dormant = setup.remove(2);
    let db = setup.db();
    set_delivery(&db, &dormant, "dormant", 1);
    let rejected = || {
        reserve_both_refused(&setup.store, &ready);
        reserve_both_refused(&setup.store, &dormant);
        assert_eq!(delivery(&db, &ready), ("ready".into(), 0, EXPIRY));
        assert_eq!(delivery(&db, &dormant), ("dormant".into(), 1, EXPIRY));
    };
    setup.sent.lock_again();
    rejected();
    unlock(&setup.sent);

    db.execute_batch("UPDATE departures SET account = 'bea'")
        .unwrap();
    rejected();
    assert!(setup.store.list_departures(None).unwrap().is_empty());
    db.execute_batch("UPDATE departures SET account = 'ada'")
        .unwrap();

    // The seal itself is unreadable, although both rows still name the original account.
    db.execute_batch("UPDATE account SET content = X'00'")
        .unwrap();
    rejected();
    assert!(setup.store.list_departures(None).is_err());
    db.execute_batch("DELETE FROM account").unwrap();
    rejected();
    assert!(setup.store.list_departures(None).unwrap().is_empty());
}

#[test]
fn only_ready_departures_of_this_account_contribute_a_job_deadline() {
    let setup = Setup::new();
    let ready = setup.remove(1);
    let dormant = setup.remove(2);
    let unknown = setup.remove(3);
    let other = setup.remove(4);
    let db = setup.db();
    set_delivery(&db, &dormant, "dormant", 1);
    set_delivery(&db, &unknown, "unknown", 1);
    db.execute(
        "UPDATE departures SET account = 'bea' WHERE computer = ?1",
        [other.computer.to_hex()],
    )
    .unwrap();
    // Every ineligible departure expires later than the ready one.
    db.execute(
        "UPDATE departures SET expires_at = ?2 WHERE computer <> ?1",
        params![ready.computer.to_hex(), EXPIRY + DAY],
    )
    .unwrap();
    assert_eq!(setup.store.ready_departures_until().unwrap(), Some(EXPIRY));
    let reserved = setup.store.reserve_departure(&ready).unwrap().unwrap();
    assert_eq!(setup.store.ready_departures_until().unwrap(), None);
    reserved.release();
    assert_eq!(setup.store.ready_departures_until().unwrap(), None);
}

#[test]
fn stale_demo_malformed_or_conflicting_rows_and_exhausted_attempts_grant_no_reservation() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let mut stale = pairing.clone();
    stale.number += 1;
    reserve_both_refused(&setup.store, &stale);
    stale.number = pairing.number;
    stale.file_name.push_str("not the same file");
    reserve_both_refused(&setup.store, &stale);

    let db = setup.db();
    let demo = LibraryStore::of_a_demo(setup.sent.clone(), setup.phone.clock());
    for state in ["ready", "dormant"] {
        set_delivery(&db, &pairing, state, 1);
        reserve_both_refused(&demo, &pairing);
        db.execute_batch("UPDATE departures SET remote_id = char(0)")
            .unwrap();
        reserve_both_refused(&setup.store, &pairing);
        db.execute("UPDATE departures SET remote_id = ?1", [REMOTE_ID])
            .unwrap();
        db.execute(
            "INSERT INTO pairing_bindings (pairing, remote_id, conflicted) VALUES (?1, ?2, 1)",
            params![pairing.number, REMOTE_ID],
        )
        .unwrap();
        reserve_both_refused(&setup.store, &pairing);
        db.execute_batch("DELETE FROM pairing_bindings").unwrap();
        set_delivery(&db, &pairing, state, i64::MAX);
        reserve_both_refused(&setup.store, &pairing);
        assert_eq!(delivery(&db, &pairing), (state.into(), i64::MAX, EXPIRY));
    }
}

#[test]
fn a_retired_or_missing_proof_key_never_reserves_a_departure() {
    let setup = Setup::new();
    let ready = setup.remove(1);
    let dormant = setup.remove(2);
    let db = setup.db();
    set_delivery(&db, &dormant, "dormant", 1);
    for sql in [
        "UPDATE release_keys SET standing = 'to_delete'",
        "DELETE FROM release_keys",
    ] {
        assert_eq!(db.execute(sql, []).unwrap(), 2);
        reserve_both_refused(&setup.store, &ready);
        reserve_both_refused(&setup.store, &dormant);
        assert_eq!(delivery(&db, &ready), ("ready".into(), 0, EXPIRY));
        assert_eq!(delivery(&db, &dormant), ("dormant".into(), 1, EXPIRY));
    }
}

#[test]
fn listing_uses_a_stable_position_even_when_the_previous_page_is_deleted() {
    let setup = Setup::new();
    let first = setup.remove(1);
    let held = setup.store.reserve_departure(&first).unwrap().unwrap();
    let mut db = setup.db();
    // The driver only lists these extra rows; it does not try to reserve or join them.
    let transaction = db.transaction().unwrap();
    let mut expected = vec![first.computer];
    for number in 2..=101 {
        let account = if number % 3 == 0 { "bea" } else { "ada" };
        if account == "ada" {
            expected.push(key(number));
        }
        transaction.execute(
            "INSERT INTO departures (computer, pairing, remote_id, account, proof_key, expires_at, state)
             VALUES (?1, ?2, ?3, ?4, 1, ?5, 'ready')",
            params![key(number).to_hex(), number, REMOTE_ID, account, EXPIRY],
        ).unwrap();
    }
    transaction.commit().unwrap();

    let mut listed = Vec::new();
    let mut pages = 0;
    loop {
        let page = setup.store.list_departures(listed.last().copied()).unwrap();
        if page.is_empty() {
            break;
        }
        pages += 1;
        assert!(page.len() <= 32);
        for row in page {
            let peer = row.pairing.computer;
            listed.push(peer);
            if peer != held.pairing().computer {
                db.execute(
                    "DELETE FROM departures WHERE computer = ?1",
                    [peer.to_hex()],
                )
                .unwrap();
            }
        }
        assert!(listed.len() <= expected.len(), "the cursor repeated a row");
    }
    assert!(pages > 1);
    assert_eq!(listed, expected);
    let remaining = setup.store.list_departures(None).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].pairing, first);
    assert_eq!(remaining[0].state, DepartureState::InFlight);
}

#[test]
fn an_open_store_has_one_owner_of_its_departures_at_a_time() {
    let setup = Setup::new();
    // A second library over the same open file is no way around it.
    let other = setup.phone.library(setup.sent.clone());
    let owner = setup.store.own_departures().expect("nobody has it");
    assert!(setup.store.own_departures().is_none());
    assert!(other.own_departures().is_none());
    drop(owner);
    let owner = other.own_departures().expect("it was given back");
    assert!(setup.store.own_departures().is_none());
    drop((owner, other));

    let owner = setup.store.own_departures().expect("it was given back");
    let setup = setup.reopen();
    assert!(
        setup.store.own_departures().is_some(),
        "another open file has a right of its own"
    );
    drop(owner);
}
