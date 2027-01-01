use phone_store::DepartureCleanup::{Held, Removed};
use phone_store::DepartureOutcome::{Confirmed, NotDispatched, Unsupported};
use phone_store::Standing;

use super::settlement::{reserve, retained_addresses, retired_count, settle, watch_key_retirement};
use super::*;

#[test]
fn both_pairing_completions_invalidate_a_live_reservation_and_only_retire_its_key() {
    for confirmed in [false, true] {
        let setup = Setup::new();
        let old = setup.remove(1);
        let peer = old.computer;
        let held = reserve(&setup, &old);
        let store = Arc::new(setup.phone.library(setup.sent.clone()));
        let view = store.departure_view(&held).unwrap().unwrap();
        let db = setup.db();
        watch_key_retirement(&db);
        let receipt = confirmed.then(|| reach_receipt(&store, peer, SystemTime::now()));
        let new_key = prove(&store, peer, 2);
        assert!(view.is_pinned(peer).unwrap());

        if let Some(receipt) = receipt {
            assert!(store.commit_pairing_grant(&receipt).unwrap());
        } else {
            assert!(store.pairing_record(peer).unwrap().is_none());
            store.pin_peer(peer).unwrap();
        }
        assert!(!view.is_pinned(peer).unwrap());
        assert!(view.proof_key(peer).is_err());
        assert!(store.departure_view(&held).unwrap().is_none());
        assert!(store.list_departures(None).unwrap().is_empty());
        assert_eq!(retained_addresses(&db), 0);
        assert_eq!(retired_count(&db), 1);
        assert!(store.is_pinned(peer).unwrap());
        assert_eq!(store.proof_key(peer).unwrap(), Some(new_key.clone()));

        let new = ExactPairing {
            number: store.computers().unwrap()[0].pairing,
            ..old.clone()
        };
        assert_ne!(new.number, old.number);
        store.remember_pairing_binding(&new, "new pairing").unwrap();
        setup.remove_pairing(&new);
        let next = reserve(&setup, &new);
        assert_eq!(next.remote_id(), "new pairing");
        assert!(!settle(&setup, &held, Confirmed));
        assert!(!settle(&setup, &held, NotDispatched));
        assert_eq!(store.list_departures(None).unwrap()[0].pairing, new);
        assert_eq!(delivery(&db, &new), ("in_flight".into(), 1, EXPIRY));
        assert_eq!(retired_count(&db), 1);
        let keys = store.proof_keys().unwrap();
        assert_eq!(keys[0].standing, Standing::ToDelete);
        assert_eq!(
            (&keys[1].name, keys[1].standing),
            (&new_key, Standing::Kept)
        );
    }
}

#[test]
fn an_unanswered_or_failed_confirmation_leaves_the_departure_and_key_held() {
    let setup = Setup::new();
    let old = setup.remove(1);
    let peer = old.computer;
    let db = setup.db();
    watch_key_retirement(&db);
    let receipt = reach_receipt(&setup.store, peer, UNIX_EPOCH);
    reserve_both_refused(&setup.store, &old);
    assert!(!setup.store.commit_pairing_grant(&receipt).unwrap());
    reserve_both_refused(&setup.store, &old);
    assert_eq!(delivery(&db, &old), ("ready".into(), 0, EXPIRY));
    assert_eq!(
        setup.store.proof_keys().unwrap()[0].standing,
        Standing::Kept
    );
    assert_eq!(retained_addresses(&db), 1);
    assert_eq!(retired_count(&db), 0);
    assert!(
        setup
            .store
            .replace_pairing(&PairingRecord::Matched(receipt), None)
            .unwrap()
    );
    assert_eq!(reserve(&setup, &old).pairing(), &old);
}

#[test]
fn a_new_tombstone_retires_a_live_departure_atomically_and_a_duplicate_is_inert() {
    let setup = Setup::new();
    let old = setup.remove(1);
    let peer = old.computer;
    let held = reserve(&setup, &old);
    let store = Arc::new(setup.phone.library(setup.sent.clone()));
    let view = store.departure_view(&held).unwrap().unwrap();
    let tombstone = removal(peer, 1);
    let db = setup.db();
    watch_key_retirement(&db);
    let old_number: i64 = db
        .query_row("SELECT proof_key FROM departures", [], |row| row.get(0))
        .unwrap();
    let unfinished_key = store.offer_proof_key(peer, &challenge(2)).unwrap();
    db.execute_batch(
        "CREATE TRIGGER stop_tombstone BEFORE UPDATE OF standing ON release_keys
         WHEN NEW.standing = 'to_delete' BEGIN SELECT RAISE(ABORT, 'stopped retirement'); END;",
    )
    .unwrap();
    assert!(store.apply_unverified("ada", &tombstone).is_err());
    assert!(!store.is_tombstoned(peer).unwrap());
    assert!(view.is_pinned(peer).unwrap());
    assert_eq!(retained_addresses(&db), 1);
    assert_eq!(retired_count(&db), 0);
    db.execute_batch("DROP TRIGGER stop_tombstone;").unwrap();

    store.apply_unverified("ada", &tombstone).unwrap();
    assert!(store.is_tombstoned(peer).unwrap());
    assert!(!view.is_pinned(peer).unwrap());
    assert!(view.proof_key(peer).is_err());
    assert!(store.list_departures(None).unwrap().is_empty());
    assert_eq!(retained_addresses(&db), 0);
    assert!(store.pin_peer(peer).is_err());
    let old_retirements: i64 = db
        .query_row(
            "SELECT count(*) FROM retired_keys WHERE number = ?1",
            [old_number],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(old_retirements, 1);
    assert_eq!(retired_count(&db), 2);
    let keys = store.proof_keys().unwrap();
    assert_eq!(keys[0].standing, Standing::ToDelete);
    assert_eq!(
        (&keys[1].name, keys[1].standing),
        (&unfinished_key, Standing::ToDelete)
    );

    store
        .apply_unverified("ada", &delta(new_row(peer, "Studio", 3)))
        .unwrap();
    let (new, new_key) = setup.pair(peer, 3, "new pairing");
    store.apply_unverified("ada", &tombstone).unwrap();
    assert!(!settle(&setup, &held, NotDispatched));
    assert!(!settle(&setup, &held, Confirmed));
    assert!(!store.is_tombstoned(peer).unwrap());
    assert!(store.is_pinned(peer).unwrap());
    assert_eq!(store.computers().unwrap()[0].pairing, new.number);
    assert_eq!(store.proof_key(peer).unwrap(), Some(new_key));
    assert_eq!(retired_count(&db), 2);
}

#[test]
fn replacing_an_account_permanently_fences_its_departures_even_after_reopen() {
    let setup = Setup::new();
    let ready = setup.remove(1);
    let dormant = setup.remove(2);
    assert!(settle(&setup, &reserve(&setup, &dormant), Unsupported));
    let in_flight = setup.remove(3);
    let held = reserve(&setup, &in_flight);
    let store = Arc::new(setup.phone.library(setup.sent.clone()));
    let view = store.departure_view(&held).unwrap().unwrap();
    let db = setup.db();
    let a_rows = || [&ready, &dormant, &in_flight].map(|pairing| delivery(&db, pairing));
    let original = a_rows();
    assert!(
        store
            .renew(&token("ada", "seal"), token("ada", "renewed"))
            .unwrap()
    );
    store
        .publish_sign_in(token("ada", "signed in again"), pin("ada"))
        .unwrap();
    assert_eq!(a_rows(), original);
    assert!(view.is_pinned(in_flight.computer).unwrap());

    db.execute_batch(
        "CREATE TABLE parent (id INTEGER PRIMARY KEY);
         CREATE TABLE child (parent INTEGER REFERENCES parent(id) DEFERRABLE INITIALLY DEFERRED);
         CREATE TRIGGER stop_account_change AFTER UPDATE OF state ON departures
         WHEN NEW.state = 'unknown' BEGIN INSERT INTO child VALUES (1); END;",
    )
    .unwrap();
    assert!(
        store
            .publish_sign_in(token("bea", "seal"), pin("bea"))
            .is_err()
    );
    assert_eq!(store.own_account().unwrap().as_deref(), Some("ada"));
    assert_eq!(a_rows(), original);
    assert!(view.is_pinned(in_flight.computer).unwrap());
    db.execute_batch("DROP TRIGGER stop_account_change; DROP TABLE child; DROP TABLE parent;")
        .unwrap();

    setup.sign_in("bea");
    let fenced = [
        ("unknown".into(), 0, EXPIRY),
        ("unknown".into(), 1, EXPIRY),
        ("unknown".into(), 1, EXPIRY),
    ];
    assert_eq!(a_rows(), fenced);
    assert!(store.list_departures(None).unwrap().is_empty());
    assert!(!view.is_pinned(in_flight.computer).unwrap());
    assert!(!settle(&setup, &held, NotDispatched));
    setup.phone.jump(DAY);
    let bea = setup.remove(4);
    setup.sign_in("ada");
    assert_eq!(a_rows(), fenced);
    assert_eq!(delivery(&db, &bea), ("unknown".into(), 0, EXPIRY + DAY));
    assert!(!view.is_pinned(in_flight.computer).unwrap());
    assert!(!settle(&setup, &held, Confirmed));
    assert_eq!(a_rows(), fenced);
    setup.sign_in("bea");
    drop((db, store, view));

    let setup = setup.reopen();
    assert_eq!(setup.sent.identity().name, ready.file_name);
    assert_eq!(setup.store.own_account().unwrap().as_deref(), Some("bea"));
    setup.sign_in("ada");
    let rows = setup.store.list_departures(None).unwrap();
    assert_eq!(rows.len(), 3);
    for (row, pairing) in rows.iter().zip([&ready, &dormant, &in_flight]) {
        assert_eq!(
            (&row.pairing, row.state, row.expires_at),
            (pairing, DepartureState::Unknown, EXPIRY)
        );
        reserve_both_refused(&setup.store, pairing);
    }
    setup.phone.jump(29 * DAY);
    assert_eq!(
        setup.store.list_expired_departures(None).unwrap(),
        [ready.clone(), dormant.clone(), in_flight.clone()]
    );
    for pairing in [&ready, &dormant, &in_flight] {
        assert_eq!(
            setup.store.cleanup_expired_departure(pairing).unwrap(),
            Removed
        );
    }
    assert!(
        setup
            .store
            .list_expired_departures(None)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        delivery(&setup.db(), &bea),
        ("unknown".into(), 0, EXPIRY + DAY)
    );
}

#[test]
fn account_change_ends_trust_but_expiry_still_waits_for_release() {
    let setup = Setup::new();
    let old = setup.remove(1);
    let held = reserve(&setup, &old);
    setup.sign_in("bea");
    setup.phone.jump(30 * DAY);
    assert_eq!(delivery(&setup.db(), &old), ("unknown".into(), 1, EXPIRY));
    assert_eq!(setup.store.cleanup_expired_departure(&old).unwrap(), Held);
    assert_eq!(
        setup.store.proof_keys().unwrap()[0].standing,
        Standing::Kept
    );
    held.release();
    assert_eq!(
        setup.store.cleanup_expired_departure(&old).unwrap(),
        Removed
    );
    assert_eq!(
        setup.store.proof_keys().unwrap()[0].standing,
        Standing::ToDelete
    );
}

#[test]
fn sign_out_replaces_the_file_and_an_old_reservation_cannot_touch_a_matching_peer_and_number() {
    let setup = Setup::new();
    let old = setup.remove(1);
    let held = reserve(&setup, &old);
    let open_sent = Arc::downgrade(&setup.sent);
    let Setup { phone, sent, store } = setup;
    drop(store);
    let sent = Arc::into_inner(sent).unwrap().start_over(None).unwrap();
    assert!(open_sent.upgrade().is_none());
    assert_ne!(sent.identity().name, old.file_name);
    let sent = Arc::new(sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    let setup = Setup { phone, sent, store };
    setup.sign_in("ada");
    assert!(setup.store.list_departures(None).unwrap().is_empty());
    assert!(setup.store.proof_keys().unwrap().is_empty());

    let new = setup.remove(1);
    assert_eq!((new.computer, new.number), (old.computer, old.number));
    let next = reserve(&setup, &new);
    assert_eq!(next.attempt(), held.attempt());
    let store = Arc::new(setup.phone.library(setup.sent.clone()));
    let view = store.departure_view(&next).unwrap().unwrap();
    assert!(store.departure_view(&held).unwrap().is_none());
    assert!(!settle(&setup, &held, Confirmed));
    assert!(!settle(&setup, &held, NotDispatched));
    held.release();
    assert!(view.is_pinned(new.computer).unwrap());
    assert_eq!(
        setup.store.proof_keys().unwrap()[0].standing,
        Standing::Kept
    );
    assert_eq!(delivery(&setup.db(), &new), ("in_flight".into(), 1, EXPIRY));
}
