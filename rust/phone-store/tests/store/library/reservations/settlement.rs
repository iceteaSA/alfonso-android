use phone_store::DepartureOutcome::*;
use phone_store::{DepartureOutcome, PairingBinding, Standing};

use super::*;

#[path = "storage.rs"]
mod storage;

pub(super) fn reserve(setup: &Setup, pairing: &ExactPairing) -> DepartureReservation {
    setup.store.reserve_departure(pairing).unwrap().unwrap()
}

pub(super) fn settle(
    setup: &Setup,
    held: &DepartureReservation,
    outcome: DepartureOutcome,
) -> bool {
    setup.store.settle_departure(held, outcome).unwrap()
}

pub(super) fn watch_key_retirement(db: &Connection) {
    db.execute_batch(
        "CREATE TABLE retired_keys (number INTEGER NOT NULL);
         CREATE TRIGGER watch_retirement AFTER UPDATE OF standing ON release_keys
         WHEN NEW.standing = 'to_delete' BEGIN INSERT INTO retired_keys VALUES (NEW.number); END;",
    )
    .unwrap();
}

pub(super) fn retired_count(db: &Connection) -> i64 {
    db.query_row("SELECT count(*) FROM retired_keys", [], |row| row.get(0))
        .unwrap()
}

pub(super) fn retained_addresses(db: &Connection) -> i64 {
    db.query_row("SELECT count(*) FROM departure_addresses", [], |row| {
        row.get(0)
    })
    .unwrap()
}

fn assert_retires_exactly_once(outcome: DepartureOutcome) {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let held = reserve(&setup, &pairing);
    let db = setup.db();
    watch_key_retirement(&db);
    let old_name = setup.store.proof_keys().unwrap()[0].name.clone();
    let newer = setup
        .store
        .offer_proof_key(pairing.computer, &challenge(2))
        .unwrap();
    assert_eq!(retained_addresses(&db), 1);
    assert!(settle(&setup, &held, outcome));
    assert!(setup.store.list_departures(None).unwrap().is_empty());
    assert_eq!(retained_addresses(&db), 0);
    assert!(!settle(&setup, &held, outcome));
    assert!(!settle(&setup, &held, NotDispatched));
    let keys = setup.store.proof_keys().unwrap();
    assert_eq!(keys.len(), 2);
    assert_eq!(
        (&keys[0].name, keys[0].standing),
        (&old_name, Standing::ToDelete)
    );
    assert_eq!(
        (&keys[1].name, keys[1].standing),
        (&newer, Standing::Offered)
    );
    assert_eq!(retired_count(&db), 1);
}

#[test]
fn confirmed_retires_the_exact_departure_key_once() {
    assert_retires_exactly_once(Confirmed);
}

#[test]
fn pairing_changed_retires_the_exact_departure_key_once() {
    assert_retires_exactly_once(PairingChanged);
}

#[test]
fn removed_by_computer_retires_the_exact_departure_key_once() {
    assert_retires_exactly_once(RemovedByComputer);
}

#[test]
fn proven_not_dispatched_returns_to_ready_and_a_later_attempt_can_succeed() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let a = reserve(&setup, &pairing);
    // Busy is retryable only if the caller knows this particular attempt was never dispatched.
    assert!(settle(&setup, &a, NotDispatched));
    let db = setup.db();
    assert_eq!(delivery(&db, &pairing), ("ready".into(), 1, EXPIRY));
    assert_eq!(
        setup.store.proof_keys().unwrap()[0].standing,
        Standing::Kept
    );
    assert_eq!(retained_addresses(&db), 1);
    let b = reserve(&setup, &pairing);
    assert_reservation(&b, &pairing, 2);
    assert!(settle(&setup, &b, Confirmed));
    assert!(setup.store.list_departures(None).unwrap().is_empty());
}

#[test]
fn unsupported_survives_reopen_and_needs_named_reserve_before_expiry() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let a = reserve(&setup, &pairing);
    assert!(settle(&setup, &a, Unsupported));
    assert!(setup.store.reserve_departure(&pairing).unwrap().is_none());
    let setup = setup.reopen();
    assert_eq!(
        setup.store.list_departures(None).unwrap()[0].state,
        DepartureState::Dormant
    );
    assert!(setup.store.reserve_departure(&pairing).unwrap().is_none());
    setup.phone.jump(30 * DAY - 1);
    let b = setup
        .store
        .reserve_dormant_departure(&pairing)
        .unwrap()
        .unwrap();
    assert_reservation(&b, &pairing, 2);
    assert!(settle(&setup, &b, NotDispatched));
    setup.phone.jump(1);
    assert_eq!(
        delivery(&setup.db(), &pairing),
        ("dormant".into(), 2, EXPIRY)
    );
    reserve_both_refused(&setup.store, &pairing);
}

#[test]
fn unknown_stays_blocked_after_a_late_not_dispatched_answer_and_reopen() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let a = reserve(&setup, &pairing);
    assert!(settle(&setup, &a, Unknown));
    assert!(!settle(&setup, &a, NotDispatched));
    reserve_both_refused(&setup.store, &pairing);
    let setup = setup.reopen();
    assert!(!settle(&setup, &a, NotDispatched));
    reserve_both_refused(&setup.store, &pairing);
    let listed = &setup.store.list_departures(None).unwrap()[0];
    assert_eq!(listed.state, DepartureState::Unknown);
    assert_eq!(listed.expires_at, EXPIRY);
    setup.phone.jump(30 * DAY);
    reserve_both_refused(&setup.store, &pairing);
    assert_eq!(
        delivery(&setup.db(), &pairing),
        ("unknown".into(), 1, EXPIRY)
    );
    assert_eq!(
        setup.store.proof_keys().unwrap()[0].standing,
        Standing::Kept
    );
}

#[test]
fn stale_settlement_and_release_of_a_leave_b_in_flight_after_reopen() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let a = reserve(&setup, &pairing);
    assert!(settle(&setup, &a, NotDispatched));
    let b = reserve(&setup, &pairing);
    assert!(!settle(&setup, &a, NotDispatched));
    assert!(!settle(&setup, &a, Confirmed));
    a.release();
    let store = Arc::new(setup.phone.library(setup.sent.clone()));
    assert!(
        store
            .departure_view(&b)
            .unwrap()
            .unwrap()
            .is_pinned(pairing.computer)
            .unwrap()
    );
    drop(store);
    let setup = setup.reopen();
    assert_eq!(
        delivery(&setup.db(), &pairing),
        ("in_flight".into(), 2, EXPIRY)
    );
    reserve_both_refused(&setup.store, &pairing);
    assert!(!settle(&setup, &b, NotDispatched));
}

#[test]
fn a_consumed_reservation_cannot_settle_even_if_the_durable_tuple_still_matches() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let a = reserve(&setup, &pairing);
    assert!(settle(&setup, &a, NotDispatched));
    let db = setup.db();
    // Restore the same row fields to isolate the live-ownership guard from the durable guard.
    set_delivery(&db, &pairing, "in_flight", a.attempt());
    assert!(!settle(&setup, &a, NotDispatched));
    assert_eq!(delivery(&db, &pairing), ("in_flight".into(), 1, EXPIRY));
    assert_eq!(
        setup.store.list_departures(None).unwrap()[0].state,
        DepartureState::Unknown
    );
    reserve_both_refused(&setup.store, &pairing);
}

#[test]
fn release_drop_and_reopen_without_settlement_cannot_make_the_attempt_ready() {
    let setup = Setup::new();
    let store = Arc::new(setup.phone.library(setup.sent.clone()));
    let released = setup.remove(1);
    let dropped = setup.remove(2);
    let interrupted = setup.remove(3);
    for (pairing, end) in [
        (
            &released,
            DepartureReservation::release as fn(DepartureReservation),
        ),
        (&dropped, drop),
    ] {
        let held = reserve(&setup, pairing);
        let view = store.departure_view(&held).unwrap().unwrap();
        assert!(view.is_pinned(pairing.computer).unwrap());
        // Both paths consume the reservation, so safe Rust cannot submit a late outcome with it.
        end(held);
        assert!(!view.is_pinned(pairing.computer).unwrap());
        reserve_both_refused(&setup.store, pairing);
    }
    let old_open = reserve(&setup, &interrupted);
    drop(store);
    let setup = setup.reopen();
    assert!(!settle(&setup, &old_open, NotDispatched));
    let db = setup.db();
    for pairing in [&released, &dropped, &interrupted] {
        assert_eq!(delivery(&db, pairing), ("in_flight".into(), 1, EXPIRY));
        reserve_both_refused(&setup.store, pairing);
    }
}

#[test]
fn a_failed_write_of_an_unknown_result_never_allows_another_attempt() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let held = reserve(&setup, &pairing);
    let db = setup.db();
    db.execute_batch(
        "CREATE TRIGGER stop_unknown BEFORE UPDATE OF state ON departures
         WHEN NEW.state = 'unknown' BEGIN SELECT RAISE(ABORT, 'no room'); END;",
    )
    .unwrap();
    assert!(setup.store.settle_departure(&held, Unknown).is_err());
    db.execute_batch("DROP TRIGGER stop_unknown").unwrap();
    assert!(!settle(&setup, &held, NotDispatched));
    assert!(!settle(&setup, &held, Unsupported));
    assert_eq!(delivery(&db, &pairing), ("in_flight".into(), 1, EXPIRY));
    reserve_both_refused(&setup.store, &pairing);
    assert!(settle(&setup, &held, Unknown));
    assert_eq!(delivery(&db, &pairing), ("unknown".into(), 1, EXPIRY));
    reserve_both_refused(&setup.store, &pairing);
}

#[test]
fn failed_settlement_commit_allows_only_the_same_outcome_to_take_effect_once() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let held = reserve(&setup, &pairing);
    let db = setup.db();
    watch_key_retirement(&db);
    assert_eq!(setup.sent.sqlite_setting("foreign_keys").unwrap(), "1");
    db.execute_batch(
        "CREATE TABLE parent (id INTEGER PRIMARY KEY);
         CREATE TABLE child (parent INTEGER REFERENCES parent(id) DEFERRABLE INITIALLY DEFERRED);
         CREATE TRIGGER stop_settlement AFTER DELETE ON departures
         BEGIN INSERT INTO child VALUES (1); END;",
    )
    .unwrap();
    let failed = setup.store.settle_departure(&held, Confirmed);
    assert!(failed.is_err(), "expected COMMIT to fail, got {failed:?}");
    assert_eq!(delivery(&db, &pairing), ("in_flight".into(), 1, EXPIRY));
    assert_eq!(
        setup.store.list_departures(None).unwrap()[0].state,
        DepartureState::InFlight
    );
    assert_eq!(
        setup.store.proof_keys().unwrap()[0].standing,
        Standing::Kept
    );
    assert_eq!(retained_addresses(&db), 1);
    assert_eq!(retired_count(&db), 0);
    reserve_both_refused(&setup.store, &pairing);

    db.execute_batch("DROP TRIGGER stop_settlement;").unwrap();
    assert!(!settle(&setup, &held, NotDispatched));
    assert!(!settle(&setup, &held, PairingChanged));
    assert!(settle(&setup, &held, Confirmed));
    assert!(!settle(&setup, &held, Confirmed));
    assert!(setup.store.list_departures(None).unwrap().is_empty());
    assert_eq!(retained_addresses(&db), 0);
    assert_eq!(
        setup.store.proof_keys().unwrap()[0].standing,
        Standing::ToDelete
    );
    assert_eq!(retired_count(&db), 1);
}

#[test]
fn settlement_requires_the_unchanged_durable_tuple_and_readable_account() {
    let setup = Setup::new();
    let pairing = setup.remove(1);
    let held = reserve(&setup, &pairing);
    let db = setup.db();
    for (computer, number, account, attempt, state) in [
        (key(2), pairing.number, "ada", 1, "in_flight"),
        (pairing.computer, pairing.number + 1, "ada", 1, "in_flight"),
        (pairing.computer, pairing.number, "bea", 1, "in_flight"),
        (pairing.computer, pairing.number, "ada", 2, "in_flight"),
        (pairing.computer, pairing.number, "ada", 1, "dormant"),
        (pairing.computer, pairing.number, "ada", 1, "unknown"),
    ] {
        db.execute(
            "UPDATE departures SET computer = ?1, pairing = ?2, account = ?3, attempt = ?4, state = ?5",
            params![computer.to_hex(), number, account, attempt, state],
        )
        .unwrap();
        assert!(!settle(&setup, &held, NotDispatched));
        assert_eq!(
            db.query_row("SELECT state FROM departures", [], |row| row
                .get::<_, String>(0))
                .unwrap(),
            state
        );
    }
    db.execute_batch("UPDATE departures SET state = 'in_flight'")
        .unwrap();
    let account_seal: Vec<u8> = db
        .query_row("SELECT content FROM account", [], |row| row.get(0))
        .unwrap();
    db.execute_batch("UPDATE account SET content = X'00'")
        .unwrap();
    assert!(!settle(&setup, &held, NotDispatched));
    assert_eq!(delivery(&db, &pairing), ("in_flight".into(), 1, EXPIRY));
    db.execute("UPDATE account SET content = ?1", [account_seal])
        .unwrap();
    assert!(settle(&setup, &held, NotDispatched));
}

#[test]
fn late_pairing_changed_for_the_old_id_preserves_the_new_pin_binding_and_key() {
    const FIRST_PAIRING_ID: &str = "00000000-0000-4000-8000-000000000022:0";
    const LATER_PAIRING_ID: &str = "00000000-0000-4000-8000-000000000022:1";

    let setup = Setup::new();
    let computer = key(1);
    let (old, old_proof) = setup.pair(computer, 1, FIRST_PAIRING_ID);
    setup.remove_pairing(&old);
    let held = reserve(&setup, &old);
    assert_eq!(held.remote_id(), FIRST_PAIRING_ID);
    let db = setup.db();
    watch_key_retirement(&db);

    let (current, new_proof) = setup.pair(computer, 2, LATER_PAIRING_ID);
    assert_eq!(current.number, old.number + 1);
    assert_eq!(held.remote_id(), FIRST_PAIRING_ID);
    // The computer returns `pairing_changed` when the request still names the old pairing id.
    assert!(!settle(&setup, &held, PairingChanged));
    assert!(setup.store.is_pinned(computer).unwrap());
    assert_eq!(setup.store.computers().unwrap()[0].pairing, current.number);
    assert_eq!(
        setup.store.pairing_binding(&current).unwrap(),
        PairingBinding::Bound(LATER_PAIRING_ID.into())
    );
    assert_eq!(
        setup.store.proof_key(computer).unwrap().as_deref(),
        Some(new_proof.as_str())
    );
    let keys = setup.store.proof_keys().unwrap();
    assert_eq!(
        (&keys[0].name, keys[0].standing),
        (&old_proof, Standing::ToDelete)
    );
    assert_eq!(
        (&keys[1].name, keys[1].standing),
        (&new_proof, Standing::Kept)
    );
    assert_eq!(retired_count(&db), 1);
    assert!(setup.store.list_departures(None).unwrap().is_empty());
}
