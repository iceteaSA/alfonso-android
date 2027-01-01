use std::fs::{self, File};
use std::path::PathBuf;
use std::process::Command;

use phone_store::DepartureCleanup::{Held, NotDue, Removed};
use phone_store::{Error, OwedThing};

use super::*;
use crate::{child, full::NO_SPACE};

struct Pressure(PathBuf);

impl Pressure {
    fn run(test: &str, freed_by: &str, check: impl FnOnce(Self)) {
        const MARKER: &str = "STORE_TEST_REFUSE_WHEN";
        if let Some(marker) = std::env::var_os(MARKER) {
            check(Self(marker.into()));
            return;
        }
        let folder = Folder::new();
        let marker = Self(folder.file("full"));
        let mut command = Command::new(std::env::current_exe().unwrap());
        child::through_our_system(&mut command);
        let (_, module) = module_path!().split_once("::").unwrap();
        let ran = command
            .arg("--exact")
            .arg(format!("{module}::{test}"))
            .env(MARKER, &marker.0)
            .env("STORE_TEST_REFUSE", "0")
            .env("STORE_TEST_ERROR", NO_SPACE.to_string())
            .env("STORE_TEST_FREED_BY", freed_by)
            .env("STORE_TEST_LOG", marker.log())
            .output()
            .unwrap();
        assert!(
            ran.status.success() && String::from_utf8_lossy(&ran.stdout).contains("1 passed"),
            "{ran:?}"
        );
        assert!(
            fs::read_to_string(marker.log())
                .unwrap()
                .contains("refused\n")
        );
    }

    fn log(&self) -> PathBuf {
        self.0.with_extension("log")
    }

    fn arm(&self) {
        File::create(&self.0).unwrap();
    }

    fn make_room(&self) {
        fs::remove_file(&self.0).unwrap();
    }
}

fn queue(sent: &Sent) -> OwedThing {
    let owed = OwedThing {
        computer: "studio".into(),
        key: "notice:1".into(),
        content: "unrelated notice".into(),
        since: 1,
    };
    sent.owe(owed.clone());
    assert_eq!(sent.owed(), Ok(vec![]));
    owed
}

fn assert_still_waiting(sent: &Sent, owed: OwedThing) {
    assert_eq!(sent.owed(), Ok(vec![]));
    sent.write_waiting().unwrap();
    assert_eq!(sent.owed(), Ok(vec![owed]));
}

#[test]
fn reserve_retries_a_full_write_with_one_attempt() {
    Pressure::run(
        "reserve_retries_a_full_write_with_one_attempt",
        "cache.db",
        |pressure| {
            let setup = Setup::new();
            let pairing = setup.remove(1);
            let db = setup.db();
            let cache = setup.phone.folder.file("cache.db");
            let owed = queue(&setup.sent);

            pressure.arm();
            assert!(
                setup
                    .store
                    .reserve_dormant_departure(&pairing)
                    .unwrap()
                    .is_none()
            );
            assert!(cache.is_file(), "a refused reservation did not need space");
            let held = reserve(&setup, &pairing);
            assert!(!cache.exists());
            assert_reservation(&held, &pairing, 1);
            assert_eq!(delivery(&db, &pairing), ("in_flight".into(), 1, EXPIRY));
            assert_eq!(
                setup.store.list_departures(None).unwrap()[0].state,
                DepartureState::InFlight
            );
            reserve_both_refused(&setup.store, &pairing);
            assert_still_waiting(&setup.sent, owed);
        },
    );
}

#[test]
fn binding_retries_a_full_write() {
    Pressure::run("binding_retries_a_full_write", "cache.db", |pressure| {
        let setup = Setup::new();
        let computer = key(1);
        setup.store.pin_peer(computer).unwrap();
        let pairing = ExactPairing {
            file_name: setup.sent.identity().name,
            computer,
            number: setup.store.computers().unwrap()[0].pairing,
        };
        assert_eq!(
            setup.store.pairing_binding(&pairing),
            Ok(PairingBinding::Missing)
        );
        let cache = setup.phone.folder.file("cache.db");
        assert!(cache.is_file());
        let owed = queue(&setup.sent);

        pressure.arm();
        setup
            .store
            .remember_pairing_binding(&pairing, REMOTE_ID)
            .unwrap();
        assert!(!cache.exists());
        assert_eq!(
            setup.store.pairing_binding(&pairing),
            Ok(PairingBinding::Bound(REMOTE_ID.into()))
        );
        assert_still_waiting(&setup.sent, owed);
    });
}

#[test]
fn settlement_retries_a_full_write_and_retires_once() {
    Pressure::run(
        "settlement_retries_a_full_write_and_retires_once",
        "cache.db",
        |pressure| {
            let setup = Setup::new();
            let pairing = setup.remove(1);
            let held = reserve(&setup, &pairing);
            let db = setup.db();
            watch_key_retirement(&db);
            let cache = setup.phone.folder.file("cache.db");
            assert!(cache.is_file());
            let owed = queue(&setup.sent);

            pressure.arm();
            assert!(settle(&setup, &held, Confirmed));
            assert!(!cache.exists());
            assert!(!settle(&setup, &held, Confirmed));
            assert!(setup.store.list_departures(None).unwrap().is_empty());
            assert_eq!(retained_addresses(&db), 0);
            assert_eq!(retired_count(&db), 1);
            assert_still_waiting(&setup.sent, owed);
        },
    );
}

#[test]
fn expiry_cleanup_retries_a_full_write_only_after_release() {
    Pressure::run(
        "expiry_cleanup_retries_a_full_write_only_after_release",
        "cache.db",
        |pressure| {
            let setup = Setup::new();
            let pairing = setup.remove(1);
            let held = reserve(&setup, &pairing);
            setup.phone.jump(30 * DAY);
            let db = setup.db();
            watch_key_retirement(&db);
            let cache = setup.phone.folder.file("cache.db");
            let owed = queue(&setup.sent);

            pressure.arm();
            assert_eq!(setup.store.cleanup_expired_departure(&pairing), Ok(Held));
            assert!(cache.is_file(), "a held departure did not need space");
            assert_eq!(delivery(&db, &pairing), ("in_flight".into(), 1, EXPIRY));
            held.release();
            assert_eq!(setup.store.cleanup_expired_departure(&pairing), Ok(Removed));
            assert!(!cache.exists());
            assert_eq!(setup.store.cleanup_expired_departure(&pairing), Ok(NotDue));
            assert_eq!(retained_addresses(&db), 0);
            assert_eq!(retired_count(&db), 1);
            assert_still_waiting(&setup.sent, owed);
        },
    );
}

#[test]
fn full_without_cache_preserves_durable_and_live_attempt_state() {
    Pressure::run(
        "full_without_cache_preserves_durable_and_live_attempt_state",
        "",
        |pressure| {
            let phone = Phone::new();
            let opened = phone.folder.open();
            let sent = Arc::new(opened.sent);
            unlock(&sent);
            let store = phone.library(sent.clone());
            let setup = Setup { phone, sent, store };
            setup.sign_in("ada");
            let held_pairing = setup.remove(1);
            let held = reserve(&setup, &held_pairing);
            setup.phone.jump(DAY);
            let ready = setup.remove(2);
            let expired = setup.remove(3);
            let db = setup.db();
            watch_key_retirement(&db);
            let owed = queue(&setup.sent);
            opened.cache.clear().unwrap();
            assert!(!setup.phone.folder.file("cache.db").exists());

            pressure.arm();
            assert!(matches!(
                setup.store.reserve_departure(&ready),
                Err(Error::Full)
            ));
            assert_eq!(
                setup.store.settle_departure(&held, Confirmed),
                Err(Error::Full)
            );
            assert_eq!(
                delivery(&db, &held_pairing),
                ("in_flight".into(), 1, EXPIRY)
            );
            assert_eq!(delivery(&db, &ready), ("ready".into(), 0, EXPIRY + DAY));
            assert_eq!(
                setup.store.list_departures(None).unwrap()[0].state,
                DepartureState::InFlight
            );
            setup.phone.jump(30 * DAY);
            assert_eq!(
                setup.store.cleanup_expired_departure(&expired),
                Err(Error::Full)
            );
            assert_eq!(delivery(&db, &expired), ("ready".into(), 0, EXPIRY + DAY));
            assert_eq!(
                setup.store.cleanup_expired_departure(&held_pairing),
                Ok(Held)
            );
            assert_eq!(retained_addresses(&db), 3);
            assert_eq!(retired_count(&db), 0);
            assert_eq!(setup.sent.owed(), Ok(vec![]));

            pressure.make_room();
            setup.phone.jump(-30 * DAY);
            assert!(!settle(&setup, &held, NotDispatched));
            assert!(settle(&setup, &held, Confirmed));
            assert!(!settle(&setup, &held, Confirmed));
            assert_reservation(&reserve(&setup, &ready), &ready, 1);
            setup.phone.jump(30 * DAY);
            assert_eq!(setup.store.cleanup_expired_departure(&expired), Ok(Removed));
            assert_eq!(retired_count(&db), 2);
            assert_still_waiting(&setup.sent, owed);
        },
    );
}
