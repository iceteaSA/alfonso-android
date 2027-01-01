use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::sync::Arc;

use cortexkit_fed_client::{ClientStore as _, CredentialStore as _, added_computer::AddedComputer};
use phone_store::{AddRunOutcome, AddRunStart, AddWrite, Error, LibraryStore};
use rusqlite::Connection;

use super::{BEGINNING, DAY, HOUR, Phone, key, pin, token};
use crate::support::{open_at, unlock};
use crate::{child, full};

const FIRST: &str = "fixture-account-one";
const SECOND: &str = "fixture-account-two";
const ORIGINAL: &[u8] = b"invented notebook and its approval bytes\0\xff";
const NEW: &[u8] = b"different sealed bytes";

fn sign_in(store: &LibraryStore, account: &str) {
    store
        .publish_sign_in(token(account, "synthetic-token"), pin("p"))
        .unwrap();
}

fn row(store: &LibraryStore, account: &str) -> Option<(u32, Vec<u8>)> {
    store
        .read_current_add(account)
        .unwrap()
        .map(|one| (one.phase, one.content.to_vec()))
}

fn added(peer: i64) -> AddedComputer {
    AddedComputer {
        key: key(peer),
        name: "Invented computer".into(),
        machine_id: [7; 16],
    }
}

fn save(
    store: &Arc<LibraryStore>,
    computer: AddedComputer,
    request: &str,
    proof: Option<String>,
) -> bool {
    let peer = computer.key;
    store
        .add_pin(FIRST.into(), request.into(), key(1), computer, proof)
        .watch_removal()
        .pin_peer(peer)
        .is_ok()
}

#[test]
fn add_pin_keeps_the_first_take_in_time_with_the_account_and_exact_pairing() {
    let phone = Phone::new();
    let store = Arc::new(phone.start());
    sign_in(&store, FIRST);
    let computer = added(2);
    assert!(save(&store, computer.clone(), "one", None));
    let number = store.computers().unwrap()[0].pairing;
    phone.wait(HOUR);
    assert!(save(&store, computer.clone(), "one", None));
    drop(store);

    let connection = phone.folder.sqlite("sent.db");
    let facts = connection
        .query_row(
            "SELECT account, request, pairing, taken_in_at FROM added_pairings",
            [],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(facts, (FIRST.into(), "one".into(), number, BEGINNING));
}

#[test]
fn a_watched_take_out_leaves_a_new_pairing_with_the_same_computer() {
    let phone = Phone::new();
    let store = Arc::new(phone.start());
    sign_in(&store, FIRST);
    let computer = added(2);
    assert!(save(&store, computer.clone(), "one", None));
    let watched = store.watched_additions(FIRST).unwrap().remove(0);
    assert!(store.watched_additions(SECOND).is_err());

    store.pin_peer(computer.key).unwrap();
    assert!(
        !store
            .finish_watched_addition(FIRST, &watched, true)
            .unwrap()
    );
    assert!(store.is_pinned(computer.key).unwrap());
    assert!(store.watched_additions(FIRST).unwrap().is_empty());
}

#[test]
fn settling_a_watched_take_in_keeps_the_pin_unless_the_service_took_it_back() {
    for take_out in [false, true] {
        let phone = Phone::new();
        let store = Arc::new(phone.start());
        sign_in(&store, FIRST);
        let computer = added(2);
        assert!(save(&store, computer.clone(), "one", None));
        let watched = store.watched_additions(FIRST).unwrap().remove(0);
        assert_eq!(
            store.finish_watched_addition(FIRST, &watched, take_out),
            Ok(take_out)
        );
        assert_eq!(store.is_pinned(computer.key).unwrap(), !take_out);
        assert!(store.watched_additions(FIRST).unwrap().is_empty());
    }
}

#[test]
fn add_pin_owns_only_its_exact_pairing_and_keeps_its_first_session() {
    let phone = Phone::new();
    let store = Arc::new(phone.start());
    sign_in(&store, FIRST);
    let computer = added(2);
    let proof = store
        .offer_add_proof_key(FIRST, computer.key, &[21; 32])
        .unwrap();
    assert_eq!(store.proof_key(computer.key).unwrap(), None);
    assert!(save(&store, computer.clone(), "one", Some(proof.clone())));
    let saved = store.computers().unwrap().remove(0);
    assert_eq!(saved.key, computer.key);
    assert_eq!(saved.machine_id, Some(computer.machine_id));
    assert_eq!(saved.name.as_deref(), Some("Invented computer"));
    assert_eq!(store.proof_key(computer.key).unwrap(), Some(proof.clone()));
    let exact = phone_store::ExactPairing {
        file_name: store.local_identity().unwrap().incarnation,
        computer: computer.key,
        number: saved.pairing,
    };
    assert_eq!(store.added_pairing_unconnected(&exact), Ok(true));
    assert_eq!(
        store.added_pairing_connected(&exact),
        Ok(Some("one".into()))
    );
    assert_eq!(store.added_pairing_unconnected(&exact), Ok(false));
    assert!(save(&store, computer.clone(), "one", Some(proof)));
    assert_eq!(store.computers().unwrap(), vec![saved]);
    assert_eq!(store.added_pairing_unconnected(&exact), Ok(false));
    store.pin_peer(computer.key).unwrap();
    assert_eq!(store.added_pairing(FIRST, "one"), Ok(None));
    assert_eq!(
        store.end_added_pairing(FIRST, "one", Some(computer.key)),
        Ok(false)
    );
    assert!(store.is_pinned(computer.key).unwrap());
}

#[test]
fn add_pin_leaves_an_older_pin_and_can_save_the_same_machine_with_another_key() {
    let phone = Phone::new();
    let store = Arc::new(phone.start());
    sign_in(&store, FIRST);
    let old = added(2);
    super::pair(&store, old.key, old.machine_id);
    let original = store.computers().unwrap().remove(0);
    let proof = store
        .offer_add_proof_key(FIRST, old.key, &[22; 32])
        .unwrap();
    assert!(save(
        &store,
        old.clone(),
        "already-paired",
        Some(proof.clone())
    ));
    assert_eq!(store.computers().unwrap(), vec![original.clone()]);
    assert!(
        store
            .proof_keys()
            .unwrap()
            .iter()
            .any(|key| key.name == proof && key.standing == phone_store::Standing::ToDelete)
    );
    assert_eq!(
        store.end_added_pairing(FIRST, "already-paired", Some(old.key)),
        Ok(false)
    );
    let other = added(3);
    assert!(save(&store, other.clone(), "another-key", None));
    let rows = store.computers().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], original);
    assert_eq!(rows[1].machine_id, Some(old.machine_id));
    assert_eq!(rows[1].key, other.key);
    assert_eq!(
        store.end_added_pairing(FIRST, "another-key", Some(old.key)),
        Ok(false)
    );
    assert_eq!(
        store.end_added_pairing(FIRST, "another-key", Some(other.key)),
        Ok(true)
    );
    assert_eq!(store.computers().unwrap(), vec![original]);
}

#[test]
fn add_pin_refuses_a_retired_key_own_key_and_another_account() {
    let phone = Phone::new();
    let store = Arc::new(phone.start());
    sign_in(&store, FIRST);
    assert!(!save(&store, added(1), "ours", None));
    let computer = added(2);
    let peer = computer.key;
    let view = Arc::new(store.add_pin(
        SECOND.into(),
        "other-account".into(),
        key(1),
        computer.clone(),
        None,
    ));
    assert!(view.pin_peer(peer).is_err());
    let removed = super::removal(peer, 1);
    store.apply_unverified(FIRST, &removed).unwrap();
    assert!(store.is_tombstoned(peer).unwrap());
    assert!(!save(&store, computer, "retired", None));
    assert!(store.computers().unwrap().is_empty());
}

#[test]
fn add_readiness_cannot_follow_a_replacement_or_a_different_approval_key() {
    let phone = Phone::new();
    let store = Arc::new(phone.start());
    sign_in(&store, FIRST);
    let computer = added(2);
    super::pair(&store, computer.key, computer.machine_id);
    let exact = phone_store::ExactPairing {
        file_name: store.local_identity().unwrap().incarnation,
        computer: computer.key,
        number: store.computers().unwrap()[0].pairing,
    };
    store.remember_pairing_binding(&exact, "remote-id").unwrap();
    assert_eq!(
        store.add_readiness(&exact, "remote-id", FIRST, "first-key", Some(true)),
        Ok(Some(true))
    );
    assert_eq!(
        store.add_readiness(&exact, "remote-id", FIRST, "first-key", None),
        Ok(Some(true))
    );
    assert_eq!(
        store.add_readiness(&exact, "remote-id", FIRST, "later-key", None),
        Ok(None)
    );
    assert_eq!(
        store.add_readiness(&exact, "not-the-bound-id", FIRST, "first-key", Some(false)),
        Ok(None)
    );
    store.pin_peer(computer.key).unwrap();
    let replacement = phone_store::ExactPairing {
        number: store.computers().unwrap()[0].pairing,
        ..exact.clone()
    };
    store
        .remember_pairing_binding(&replacement, "remote-id")
        .unwrap();
    assert_eq!(
        store.add_readiness(&replacement, "remote-id", FIRST, "first-key", None),
        Ok(None)
    );
    assert_eq!(
        store.add_readiness(&exact, "remote-id", FIRST, "first-key", Some(true)),
        Ok(None)
    );
}

#[test]
fn add_limits_count_pending_and_failed_but_not_good_runs() {
    use AddRunStart::*;
    let phone = Phone::new();
    let now = BEGINNING;
    let store = phone.start();
    assert_eq!(store.begin_add_run(&[0; 32], now), Ok(Started));
    assert_eq!(
        store.finish_add_run(&[0; 32], AddRunOutcome::Good),
        Ok(true)
    );
    assert_eq!(
        store.finish_add_run(&[0; 32], AddRunOutcome::WithoutResult),
        Ok(false)
    );
    for i in 1..=10 {
        assert_eq!(
            store.begin_add_run(&[i; 32], now + i64::from(i)),
            Ok(Started)
        );
    }
    assert_eq!(
        store.finish_add_run(&[1; 32], AddRunOutcome::WithoutResult),
        Ok(true)
    );
    drop(store);
    let store = phone.start();
    assert_eq!(
        store.begin_add_run(&[0; 32], now + DAY * 10),
        Ok(AlreadyTried)
    );
    assert_eq!(store.begin_add_run(&[1; 32], now), Ok(AlreadyTried));
    assert_eq!(
        store.begin_add_run(&[11; 32], now),
        Ok(Limited {
            retry_after_ms: HOUR
        })
    );
    assert_eq!(
        store.begin_add_run(&[11; 32], now + 17),
        Ok(Limited {
            retry_after_ms: HOUR - 16
        })
    );
    assert_eq!(store.begin_add_run(&[11; 32], now + HOUR + 1), Ok(Started));
}

#[test]
fn an_add_waits_for_both_windows_and_a_good_run_frees_a_place() {
    use AddRunStart::*;
    let phone = Phone::new();
    let store = phone.start();
    for batch in 0_u8..3 {
        for i in 0..10 {
            assert_eq!(
                store.begin_add_run(&[batch * 10 + i; 32], BEGINNING + i64::from(batch) * HOUR),
                Ok(Started)
            );
        }
    }
    assert_eq!(
        store.begin_add_run(&[30; 32], BEGINNING + 2 * HOUR),
        Ok(Limited {
            retry_after_ms: DAY - 2 * HOUR
        })
    );
    assert_eq!(
        store.finish_add_run(&[1; 32], AddRunOutcome::Good),
        Ok(true)
    );
    assert_eq!(
        store.begin_add_run(&[30; 32], BEGINNING + 2 * HOUR),
        Ok(Limited {
            retry_after_ms: HOUR
        })
    );
    assert_eq!(
        store.begin_add_run(&[30; 32], BEGINNING + 3 * HOUR),
        Ok(Started)
    );
    assert_eq!(store.begin_add_run(&[31; 32], BEGINNING + DAY), Ok(Started));
}

#[test]
fn add_phase_revision_and_account_are_sealed() {
    let phone = Phone::new();
    let store = phone.start();
    assert!(store.read_current_add(FIRST).is_err());
    sign_in(&store, FIRST);
    assert_eq!(
        store.compare_current_add(FIRST, None, Some((7, ORIGINAL))),
        Ok(AddWrite::Written(1))
    );
    assert_eq!(
        store.compare_current_add(FIRST, None, Some((8, NEW))),
        Ok(AddWrite::Conflict)
    );
    assert_eq!(
        store.compare_current_add(FIRST, Some(8), None),
        Ok(AddWrite::Conflict)
    );
    assert!(store.read_current_add(SECOND).is_err());
    assert!(store.write_current_add(SECOND, None).is_err());
    assert_eq!(row(&store, FIRST), Some((7, ORIGINAL.into())));
    drop(store);

    let connection = phone.folder.sqlite("sent.db");
    let (account, phase, revision, sealed): (String, u32, i64, Vec<u8>) = connection
        .query_row(
            "SELECT account, phase, revision, content FROM current_add",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!((account.as_str(), phase, revision), (FIRST, 7, 1));
    assert!(
        !sealed
            .windows(ORIGINAL.len())
            .any(|bytes| bytes == ORIGINAL)
    );
    let store = phone.start();
    assert_eq!(row(&store, FIRST), Some((7, ORIGINAL.into())));
    connection
        .execute("UPDATE current_add SET phase = 8", [])
        .unwrap();
    assert!(matches!(
        store.read_current_add(FIRST),
        Err(Error::SealBroken)
    ));
    assert_eq!(
        store.compare_current_add(FIRST, Some(8), None),
        Err(Error::SealBroken)
    );
    connection
        .execute("UPDATE current_add SET phase = 7", [])
        .unwrap();
    connection
        .execute("UPDATE current_add SET revision = 2", [])
        .unwrap();
    assert!(matches!(
        store.read_current_add(FIRST),
        Err(Error::SealBroken)
    ));
    connection
        .execute("UPDATE current_add SET revision = 1", [])
        .unwrap();
    assert_eq!(
        store.compare_current_add(FIRST, Some(1), Some((8, NEW))),
        Ok(AddWrite::Written(2))
    );
    assert_eq!(row(&store, FIRST), Some((8, NEW.into())));
    store.write_current_add(FIRST, None).unwrap();
    assert_eq!(row(&store, FIRST), None);
}

#[test]
fn a_stale_revision_cannot_replace_the_same_phase_or_a_recreated_row() {
    use AddWrite::*;
    let phone = Phone::new();
    let store = phone.start();
    sign_in(&store, FIRST);
    let Written(first) = store
        .compare_current_add(FIRST, None, Some((1, ORIGINAL)))
        .unwrap()
    else {
        panic!("initial addition was not written");
    };
    let Written(second) = store
        .compare_current_add(FIRST, Some(first), Some((1, NEW)))
        .unwrap()
    else {
        panic!("same-phase update was not written");
    };
    assert_eq!(
        store.compare_current_add(FIRST, Some(first), None),
        Ok(Conflict)
    );
    assert_eq!(row(&store, FIRST), Some((1, NEW.into())));
    assert_eq!(
        store.compare_current_add(FIRST, Some(second), None),
        Ok(Deleted)
    );
    store.write_current_add(FIRST, Some((1, ORIGINAL))).unwrap();
    assert_eq!(
        store.compare_current_add(FIRST, Some(second), None),
        Ok(Conflict)
    );
    assert_eq!(row(&store, FIRST), Some((1, ORIGINAL.into())));
}

#[test]
fn changing_accounts_or_signing_out_drops_the_add_but_keeps_phone_run_limits() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    sign_in(&store, FIRST);
    store.write_current_add(FIRST, Some((7, ORIGINAL))).unwrap();
    for i in 0..10 {
        assert_eq!(
            store.begin_add_run(&[i; 32], BEGINNING),
            Ok(AddRunStart::Started)
        );
    }
    sign_in(&store, FIRST);
    assert_eq!(row(&store, FIRST), Some((7, ORIGINAL.into())));
    sign_in(&store, SECOND);
    assert_eq!(row(&store, SECOND), None);
    sign_in(&store, FIRST);
    assert_eq!(row(&store, FIRST), None);
    store.write_current_add(FIRST, Some((8, NEW))).unwrap();
    drop(store);
    drop(Arc::try_unwrap(sent).unwrap().start_over(None).unwrap());
    let store = phone.start();
    assert!(store.read_current_add(FIRST).is_err());
    assert_eq!(
        store.begin_add_run(&[10; 32], BEGINNING),
        Ok(AddRunStart::Limited {
            retry_after_ms: HOUR
        })
    );
    assert_eq!(
        store.begin_add_run(&[7; 32], BEGINNING + DAY * 7),
        Ok(AddRunStart::AlreadyTried)
    );
    sign_in(&store, FIRST);
    assert_eq!(row(&store, FIRST), None);
}

pub fn write_in_child(folder: &Path) {
    let sent = Arc::new(open_at(folder).unwrap().sent);
    unlock(&sent);
    let store = LibraryStore::new(sent, Arc::new(|| BEGINNING));
    let marker = folder.join("add-write");
    let operation = std::env::var("ADD_WRITE").unwrap();
    let revision = store
        .read_current_add(FIRST)
        .unwrap()
        .map(|one| one.revision);
    fs::File::create(&marker).unwrap();
    let wrote = match operation.as_str() {
        "begin" => store
            .begin_add_run(&[2; 32], BEGINNING)
            .map(|result| assert_eq!(result, AddRunStart::Started)),
        "finish" => store
            .finish_add_run(&[1; 32], AddRunOutcome::Good)
            .map(|result| assert!(result)),
        "insert" => store
            .compare_current_add(FIRST, None, Some((7, ORIGINAL)))
            .map(|result| assert!(matches!(result, AddWrite::Written(_)))),
        "advance" => store
            .compare_current_add(FIRST, revision, Some((8, NEW)))
            .map(|result| assert!(matches!(result, AddWrite::Written(_)))),
        "clear" => store
            .compare_current_add(FIRST, revision, None)
            .map(|result| assert_eq!(result, AddWrite::Deleted)),
        _ => panic!("unexpected add operation"),
    };
    fs::remove_file(marker).unwrap();
    std::io::stdout()
        .write_all(format!("add: {wrote:?}\n").as_bytes())
        .unwrap();
    // Nothing from a destructor can complete a write the app didn't get to finish.
    std::process::exit(0);
}

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    started: bool,
    finished: bool,
    row: Option<(u32, Vec<u8>)>,
}

fn snapshot(phone: &Phone) -> Snapshot {
    let reopened = phone.folder.open();
    assert!(reopened.put_aside.is_none());
    let sent = Arc::new(reopened.sent);
    unlock(&sent);
    let store = phone.library(sent);
    let connection = phone.folder.sqlite("sent.db");
    let has = |byte: u8, outcome: i64| {
        connection
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM add_runs WHERE digest = ?1 AND outcome = ?2)",
                rusqlite::params![[byte; 32], outcome],
                |row| row.get(0),
            )
            .unwrap()
    };
    Snapshot {
        started: has(2, 0),
        finished: has(1, 1),
        row: row(&store, FIRST),
    }
}

#[test]
fn add_writes_are_whole_when_the_process_ends_or_the_disk_fills() {
    for operation in ["begin", "finish", "insert", "advance", "clear"] {
        let prepared = Phone::new();
        let store = prepared.start();
        sign_in(&store, FIRST);
        store.begin_add_run(&[1; 32], BEGINNING).unwrap();
        if operation != "insert" {
            store.write_current_add(FIRST, Some((7, ORIGINAL))).unwrap();
        }
        drop(store);
        let before = snapshot(&prepared);
        let mut after = snapshot(&prepared);
        match operation {
            "begin" => after.started = true,
            "finish" => after.finished = true,
            "insert" => after.row = Some((7, ORIGINAL.into())),
            "advance" => after.row = Some((8, NEW.into())),
            "clear" => after.row = None,
            _ => unreachable!(),
        }
        for error in [0, full::NO_SPACE] {
            for cut in 0.. {
                let phone = Phone::new();
                for name in prepared.folder.names("") {
                    fs::copy(prepared.folder.file(&name), phone.folder.file(&name)).unwrap();
                }
                let mut command = child::command("add write", phone.folder.path());
                child::through_our_system(&mut command);
                let ran = command
                    .env("ADD_WRITE", operation)
                    .env("STORE_TEST_REFUSE", cut.to_string())
                    .env("STORE_TEST_ERROR", error.to_string())
                    .env("STORE_TEST_LOG", phone.folder.file("add-log"))
                    .env("STORE_TEST_REFUSE_WHEN", phone.folder.file("add-write"))
                    .output()
                    .unwrap();
                assert!(ran.status.success());
                let said = String::from_utf8_lossy(&ran.stdout);
                let log = fs::read_to_string(phone.folder.file("add-log")).unwrap();
                let observed = snapshot(&phone);
                assert!(
                    observed == before || observed == after,
                    "{operation} at write {cut}"
                );
                if said.contains("add: Ok(())") {
                    assert_eq!(observed, after);
                } else if error != 0 {
                    assert!(said.contains("add: Err(Full)"), "{said}");
                    assert_eq!(observed, before);
                }
                if cut == 0 {
                    assert_eq!(observed, before);
                }
                if !log.contains("refused") {
                    assert!(cut > 0);
                    assert_eq!(observed, after);
                    break;
                }
            }
        }
    }
}

pub fn interrupt_migration(folder: &Path) {
    let connection = Connection::open(folder.join("sent.db")).unwrap();
    connection.execute_batch("BEGIN IMMEDIATE").unwrap();
    connection
        .execute_batch(include_str!("../../../src/sent-5.sql"))
        .unwrap();
    connection
        .execute(
            "INSERT INTO cortexkit_schema_version VALUES ('sent', 5, 0)",
            [],
        )
        .unwrap();
    std::process::exit(17);
}

#[test]
fn the_interrupted_add_migration_recovers_and_keeps_version_four_records() {
    let phone = Phone::new();
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/files/sent-4.db");
    fs::copy(old, phone.folder.file("sent.db")).unwrap();
    let ran = child::command("add migration", phone.folder.path())
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(17));
    let connection = phone.folder.sqlite("sent.db");
    let has_v5 = || {
        connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE name IN ('add_runs', 'current_add'))", [],
        |row| row.get::<_, bool>(0),
    ).unwrap()
    };
    assert!(!has_v5());
    let old_collection: Vec<u8> = connection
        .query_row("SELECT content FROM checklists", [], |row| row.get(0))
        .unwrap();
    let store = phone.start();
    assert!(has_v5());
    let migrated_collection: Vec<u8> = connection
        .query_row("SELECT content FROM checklists", [], |row| row.get(0))
        .unwrap();
    assert!(old_collection == migrated_collection);
    assert_eq!(row(&store, "ada"), None);
    assert_eq!(
        store.begin_add_run(&[1; 32], BEGINNING),
        Ok(AddRunStart::Started)
    );
    store.write_current_add("ada", Some((7, ORIGINAL))).unwrap();
    assert_eq!(row(&store, "ada"), Some((7, ORIGINAL.into())));
}
