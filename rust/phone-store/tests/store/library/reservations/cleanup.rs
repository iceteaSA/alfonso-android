use std::slice;

use phone_store::DepartureCleanup::{Held, NotDue, Removed};
use phone_store::DepartureOutcome::{Unknown, Unsupported};
use phone_store::Standing;

use super::settlement::{reserve, retained_addresses, retired_count, settle, watch_key_retirement};
use super::*;

#[test]
fn the_departure_deadline_is_set_after_local_pairing_cleanup() {
    let setup = Setup::new();
    let (pairing, _) = setup.pair(key(1), 1, REMOTE_ID);
    let db = setup.db();
    // Observe the order inside the transaction, without timing the phone's storage.
    db.execute_batch(
        "CREATE TABLE deadlines_before_cleanup (deadline INTEGER NOT NULL);
         CREATE TRIGGER before_unpair BEFORE DELETE ON computers BEGIN
             INSERT INTO deadlines_before_cleanup SELECT expires_at FROM departures WHERE computer = OLD.key;
         END;",
    ).unwrap();
    setup.remove_pairing(&pairing);
    let prepared: i64 = db
        .query_row(
            "SELECT count(*) FROM deadlines_before_cleanup WHERE deadline > 0",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        prepared, 0,
        "local cleanup must not consume the departure lifetime"
    );
    assert_eq!(delivery(&db, &pairing).2, EXPIRY);
}

#[test]
fn at_thirty_days_cleanup_retires_every_state_including_an_attempt_interrupted_by_restart() {
    let setup = Setup::new();
    let ready = setup.remove(1);
    let dormant = setup.remove(2);
    let unknown = setup.remove(3);
    let interrupted = setup.remove(4);
    assert!(settle(&setup, &reserve(&setup, &dormant), Unsupported));
    assert!(settle(&setup, &reserve(&setup, &unknown), Unknown));
    let old_open = reserve(&setup, &interrupted);
    let setup = setup.reopen();
    let rows = [ready, dormant, unknown, interrupted];
    let db = setup.db();
    watch_key_retirement(&db);
    setup.phone.jump(30 * DAY - 1);
    assert!(
        setup
            .store
            .list_expired_departures(None)
            .unwrap()
            .is_empty()
    );
    for (row, (state, attempt)) in rows.iter().zip([
        ("ready", 0),
        ("dormant", 1),
        ("unknown", 1),
        ("in_flight", 1),
    ]) {
        assert_eq!(setup.store.cleanup_expired_departure(row).unwrap(), NotDue);
        assert_eq!(delivery(&db, row), (state.into(), attempt, EXPIRY));
    }
    assert_eq!(retained_addresses(&db), 4);
    assert_eq!(retired_count(&db), 0);

    setup.phone.jump(1);
    assert_eq!(setup.store.list_expired_departures(None).unwrap(), rows);
    for row in &rows {
        reserve_both_refused(&setup.store, row);
        assert_eq!(setup.store.cleanup_expired_departure(row).unwrap(), Removed);
        assert_eq!(setup.store.cleanup_expired_departure(row).unwrap(), NotDue);
    }
    assert!(setup.store.list_departures(None).unwrap().is_empty());
    assert_eq!(retained_addresses(&db), 0);
    assert_eq!(retired_count(&db), 4);
    assert!(
        setup
            .store
            .proof_keys()
            .unwrap()
            .iter()
            .all(|key| key.standing == Standing::ToDelete)
    );
    drop(old_open);
}

#[test]
fn expiry_denies_trust_at_the_boundary_without_freeing_a_live_attempt() {
    let setup = Setup::new();
    let row = setup.remove(1);
    let held = reserve(&setup, &row);
    let store = Arc::new(setup.phone.library(setup.sent.clone()));
    let view = store.departure_view(&held).unwrap().unwrap();
    let db = setup.db();
    watch_key_retirement(&db);
    setup.phone.jump(30 * DAY - 1);
    assert!(view.is_pinned(row.computer).unwrap());
    assert_eq!(store.cleanup_expired_departure(&row).unwrap(), NotDue);
    setup.phone.jump(1);
    assert!(!view.is_pinned(row.computer).unwrap());
    assert!(view.proof_key(row.computer).is_err());
    assert_eq!(
        store.list_expired_departures(None).unwrap().as_slice(),
        slice::from_ref(&row)
    );
    assert_eq!(store.cleanup_expired_departure(&row).unwrap(), Held);
    assert_eq!(delivery(&db, &row), ("in_flight".into(), 1, EXPIRY));
    assert_eq!(retained_addresses(&db), 1);
    assert_eq!(retired_count(&db), 0);
    drop(view);
    held.release();
    assert_eq!(store.cleanup_expired_departure(&row).unwrap(), Removed);
    assert_eq!(retained_addresses(&db), 0);
    assert_eq!(retired_count(&db), 1);
}

#[test]
fn cleanup_rechecks_file_pairing_and_expiry_without_touching_a_replacement() {
    let setup = Setup::new();
    let old = setup.remove(1);
    setup.phone.jump(30 * DAY);
    let listed = setup.store.list_expired_departures(None).unwrap().remove(0);
    assert_eq!(listed, old);
    let mut wrong_file = old.clone();
    wrong_file.file_name.push_str("wrong file");
    assert_eq!(
        setup.store.cleanup_expired_departure(&wrong_file).unwrap(),
        NotDue
    );
    setup.phone.jump(-1);
    assert_eq!(
        setup.store.cleanup_expired_departure(&listed).unwrap(),
        NotDue
    );

    let (new, new_key) = setup.pair(old.computer, 2, "new pairing");
    setup.remove_pairing(&new);
    setup.phone.jump(30 * DAY);
    assert_eq!(
        setup
            .store
            .list_expired_departures(None)
            .unwrap()
            .as_slice(),
        slice::from_ref(&new)
    );
    assert_eq!(
        setup.store.cleanup_expired_departure(&listed).unwrap(),
        NotDue
    );
    let db = setup.db();
    assert_eq!(
        delivery(&db, &new),
        ("ready".into(), 0, EXPIRY + 30 * DAY - 1)
    );
    assert_eq!(retained_addresses(&db), 1);
    let keys = setup.store.proof_keys().unwrap();
    assert_eq!(keys[0].standing, Standing::ToDelete);
    assert_eq!(
        (&keys[1].name, keys[1].standing),
        (&new_key, Standing::Kept)
    );
    assert_eq!(
        setup.store.cleanup_expired_departure(&new).unwrap(),
        Removed
    );
}

#[test]
fn deleting_a_page_never_skips_due_rows_even_if_a_held_row_stays() {
    let setup = Setup::new();
    let mut expected = Vec::new();
    for number in 1..=68 {
        if number == 18 {
            setup.sign_in("bea");
        }
        expected.push(setup.remove(number));
    }
    let held = reserve(&setup, &expected[17]);
    setup.phone.jump(DAY);
    let not_due = setup.remove(69);
    setup.phone.jump(29 * DAY);
    // Neither listing nor removing expired material needs the current account or the key that opens it.
    setup.sent.lock_again();

    let mut listed = Vec::<ExactPairing>::new();
    let mut pages = 0;
    loop {
        let page = setup
            .store
            .list_expired_departures(listed.last().map(|row| row.computer))
            .unwrap();
        if page.is_empty() {
            break;
        }
        pages += 1;
        assert!(page.len() <= 32);
        for row in page {
            let result = if &row == held.pairing() {
                Held
            } else {
                Removed
            };
            assert_eq!(setup.store.cleanup_expired_departure(&row).unwrap(), result);
            listed.push(row);
        }
        assert!(listed.len() <= expected.len(), "the cursor repeated a row");
    }
    assert!(pages > 1);
    assert_eq!(listed, expected);
    let held_pairing = held.pairing().clone();
    assert_eq!(
        setup
            .store
            .list_expired_departures(None)
            .unwrap()
            .as_slice(),
        slice::from_ref(&held_pairing)
    );
    held.release();
    assert_eq!(
        setup
            .store
            .cleanup_expired_departure(&held_pairing)
            .unwrap(),
        Removed
    );
    assert!(
        setup
            .store
            .list_expired_departures(None)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        setup.store.cleanup_expired_departure(&not_due).unwrap(),
        NotDue
    );
}

#[test]
fn a_failed_expiry_cleanup_leaves_the_row_addresses_and_key_unchanged() {
    let setup = Setup::new();
    let row = setup.remove(1);
    let db = setup.db();
    watch_key_retirement(&db);
    db.execute_batch(
        "CREATE TABLE parent (id INTEGER PRIMARY KEY);
         CREATE TABLE child (parent INTEGER REFERENCES parent(id) DEFERRABLE INITIALLY DEFERRED);
         CREATE TRIGGER stop_cleanup AFTER UPDATE OF standing ON release_keys
         WHEN NEW.standing = 'to_delete' BEGIN INSERT INTO child VALUES (1); END;",
    )
    .unwrap();
    setup.phone.jump(30 * DAY);
    assert!(setup.store.cleanup_expired_departure(&row).is_err());
    assert_eq!(delivery(&db, &row), ("ready".into(), 0, EXPIRY));
    assert_eq!(retained_addresses(&db), 1);
    assert_eq!(retired_count(&db), 0);
    assert_eq!(
        setup.store.proof_keys().unwrap()[0].standing,
        Standing::Kept
    );
    db.execute_batch("DROP TRIGGER stop_cleanup;").unwrap();
    assert_eq!(
        setup.store.cleanup_expired_departure(&row).unwrap(),
        Removed
    );
    assert_eq!(setup.store.cleanup_expired_departure(&row).unwrap(), NotDue);
    assert_eq!(retained_addresses(&db), 0);
    assert_eq!(retired_count(&db), 1);
}
