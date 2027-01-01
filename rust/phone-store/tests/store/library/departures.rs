//! Removing a pairing without retaining an ordinary pin.

use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::proof::PairingProofOutcome::{Accepted, NotUsed, Refused, Unknown};
use phone_store::ExplicitRemoval::{DepartureStored, NoLongerCurrent, RemovedLocally};
use phone_store::{
    DepartureOutcome, DepartureState, ExactPairing, ForSent, KeptCallEnd, KeptOfFeature,
    ListedDeparture, NewCommand, NewRun, OwedThing, PairingBinding, ProofKey, Standing, VaultCard,
    Words, computer_key,
};
use rusqlite::{Connection, OptionalExtension as _, types::Value};

use super::computers::with_everything;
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
        let phone = Phone::new();
        let sent = Arc::new(phone.folder.open().sent);
        unlock(&sent);
        let store = phone.library(sent.clone());
        Self { phone, sent, store }
    }

    fn sign_in(&self) {
        sign_in(&self.store);
    }

    fn exact(&self, computer: PublicKey) -> ExactPairing {
        exact(&self.store, &self.sent, computer)
    }

    fn db(&self) -> Connection {
        self.phone.folder.sqlite("sent.db")
    }
}

fn sign_in(store: &LibraryStore) {
    store
        .publish_sign_in(token("ada", "seal"), pin("ada"))
        .unwrap();
}

fn exact(store: &LibraryStore, sent: &Sent, computer: PublicKey) -> ExactPairing {
    let saved = store
        .computers()
        .unwrap()
        .into_iter()
        .find(|saved| saved.key == computer)
        .unwrap();
    ExactPairing {
        file_name: sent.identity().name,
        computer,
        number: saved.pairing,
    }
}

fn bind(store: &LibraryStore, pairing: &ExactPairing) {
    store.remember_pairing_binding(pairing, REMOTE_ID).unwrap();
}

fn proof_number(db: &Connection, pairing: i64) -> i64 {
    db.query_row(
        "SELECT number FROM release_keys WHERE challenge = ?1",
        [challenge(pairing)],
        |row| row.get(0),
    )
    .unwrap()
}

#[derive(Debug, PartialEq, Eq)]
struct Departure {
    pairing: i64,
    remote_id: String,
    machine_id: Option<[u8; 16]>,
    account: String,
    proof_key: i64,
    expires_at: i64,
    state: String,
    attempt: i64,
}

fn departure(db: &Connection, computer: PublicKey) -> Option<Departure> {
    db.query_row(
        "SELECT pairing, remote_id, machine_id, account, proof_key, expires_at, state, attempt
         FROM departures WHERE computer = ?1",
        [computer.to_hex()],
        |row| {
            Ok(Departure {
                pairing: row.get(0)?,
                remote_id: row.get(1)?,
                machine_id: row.get(2)?,
                account: row.get(3)?,
                proof_key: row.get(4)?,
                expires_at: row.get(5)?,
                state: row.get(6)?,
                attempt: row.get(7)?,
            })
        },
    )
    .optional()
    .unwrap()
}

fn addresses(db: &Connection, computer: PublicKey) -> Vec<String> {
    db.prepare("SELECT address FROM departure_addresses WHERE computer = ?1 ORDER BY position")
        .unwrap()
        .query_map([computer.to_hex()], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn standings(store: &LibraryStore) -> Vec<Standing> {
    store
        .proof_keys()
        .unwrap()
        .into_iter()
        .map(|key| key.standing)
        .collect()
}

fn rows(db: &Connection, table: &str) -> Vec<Vec<Value>> {
    let mut statement = db.prepare(&format!("SELECT * FROM {table}")).unwrap();
    let columns = statement.column_count();
    statement
        .query_map([], |row| {
            (0..columns).map(|column| row.get(column)).collect()
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn owed(computer: PublicKey) -> OwedThing {
    OwedThing {
        computer: computer_key(computer),
        key: "room:rm_1".into(),
        content: "read".into(),
        since: 1,
    }
}

fn with_cleanup_data(setup: &Setup) -> (ExactPairing, ForSent, EffectRef) {
    let Setup { sent, store, .. } = setup;
    setup.sign_in();
    let open = with_everything(store, sent, 1);
    let pairing = setup.exact(key(1));
    bind(store, &pairing);
    let computer = computer_key(key(1));
    sent.owe(owed(key(1)));
    sent.keep_vault_answer(
        &VaultCard {
            computer: computer.clone(),
            id: "card".into(),
            round: 0,
        },
        &computer,
        b"yes",
    )
    .unwrap();
    sent.keep_signed_records(&computer, "record", b"a signed record")
        .unwrap();
    sent.keep_hire("a hire", &computer, b"its words", None)
        .unwrap();
    sent.keep_alerts_of(&computer, false).unwrap();
    let feature = KeptOfFeature {
        feature: "shells".into(),
        key: "whose".into(),
        computer: Some(computer.clone()),
        value: b"a choice".into(),
    };
    sent.keep_for_a_feature(&feature).unwrap();
    sent.seal_for_a_feature(&feature).unwrap();
    sent.keep_call_end(&KeptCallEnd {
        call: "a call".into(),
        computer: computer.clone(),
        content: "its end".into(),
        since: 1,
    })
    .unwrap();
    sent.start_run(
        &NewCommand {
            id: "a press",
            kind: "commands.run",
            computer: Some(&computer),
            at: 1,
        },
        &NewRun {
            computer: &computer,
            record: "a run",
            others: &[],
        },
    )
    .unwrap();
    let mut words = ForSent::default();
    words.stays(Words::Draft(field("bo-1")), computer_key(key(2)));
    (pairing, words, open)
}

const CLEANED: [&str; 13] = [
    "computers",
    "pairing_bindings",
    "addresses",
    "pairings",
    "owed",
    "vault_answers",
    "signed_records",
    "hires",
    "quiet_computers",
    "kept_for_features",
    "sealed_for_features",
    "call_ends",
    "kept_runs",
];

#[test]
fn explicit_removal_hides_the_pairing_and_keeps_only_the_material_for_departure() {
    let setup = Setup::new();
    let (pairing, words, effect) = with_cleanup_data(&setup);
    let Setup { phone, store, sent } = &setup;
    let computer = pairing.computer;
    for last in 1..=10 {
        store
            .learn_address(computer, &format!("192.0.2.{last}:9444"))
            .unwrap();
    }
    phone.jump(2 * DAY);
    assert_eq!(
        store.remove_explicitly(&pairing, &words).unwrap(),
        DepartureStored(pairing.number)
    );
    let db = setup.db();
    assert_eq!(
        departure(&db, computer),
        Some(Departure {
            pairing: pairing.number,
            remote_id: REMOTE_ID.into(),
            machine_id: Some([1; 16]),
            account: "ada".into(),
            proof_key: proof_number(&db, 0),
            expires_at: EXPIRY + 2 * DAY,
            state: "ready".into(),
            attempt: 0,
        })
    );
    assert_eq!(
        addresses(&db, computer),
        (3..=10)
            .rev()
            .map(|last| format!("192.0.2.{last}:9444"))
            .collect::<Vec<_>>()
    );
    assert_eq!(standings(store), [Standing::Kept, Standing::ToDelete]);
    assert!(!store.is_pinned(computer).unwrap());
    assert_eq!(store.peer_machine_id(computer).unwrap(), None);
    assert_eq!(store.proof_key(computer).unwrap(), None);
    assert_eq!(store.pairing_record(computer).unwrap(), None);
    assert!(!store.learn_address(computer, "192.0.2.27:9444").unwrap());
    assert!(store.members().unwrap().0.computers.is_empty());
    assert_eq!(
        store.pairing_binding(&pairing).unwrap(),
        PairingBinding::NotCurrent
    );
    for table in CLEANED {
        assert!(rows(&db, table).is_empty(), "{table}");
    }
    assert!(sent.draft(&field("ada-1")).unwrap().is_none());
    assert!(sent.answer(&"q-1".into()).unwrap().is_none());
    assert!(sent.words_on(&computer_key(computer)).unwrap().is_empty());
    assert_eq!(
        sent.words_on(&computer_key(key(2))).unwrap(),
        [Words::Draft(field("bo-1"))]
    );
    assert_eq!(
        store.unsettled(&computer.fingerprint()).unwrap()[0].seq,
        effect.seq
    );
    assert!(
        store
            .is_epoch_poisoned(&computer.fingerprint(), "old")
            .unwrap()
    );
}

#[test]
fn a_failed_account_query_must_not_commit_a_local_only_removal() {
    let setup = Setup::new();
    let (pairing, words, _) = with_cleanup_data(&setup);
    let db = setup.db();
    // Break the query, not the sealed value. A database failure must abort the whole write.
    db.execute_batch("ALTER TABLE account RENAME COLUMN content TO unavailable;")
        .unwrap();
    let result = setup.store.remove_explicitly(&pairing, &words);
    db.execute_batch("ALTER TABLE account RENAME COLUMN unavailable TO content;")
        .unwrap();
    assert!(result.is_err(), "{result:?}");
    assert!(setup.store.is_pinned(pairing.computer).unwrap());
    assert_eq!(departure(&db, pairing.computer), None);
    assert_eq!(
        setup.store.remove_explicitly(&pairing, &words).unwrap(),
        DepartureStored(pairing.number)
    );
}

#[test]
fn an_error_after_removal_cleanup_begins_leaves_all_seeded_data_in_place() {
    let setup = Setup::new();
    let (pairing, words, _) = with_cleanup_data(&setup);
    let db = setup.db();
    let snapshot = || {
        CLEANED
            .into_iter()
            .chain([
                "drafts",
                "answers",
                "release_keys",
                "effects",
                "poisons",
                "departures",
                "departure_addresses",
            ])
            .map(|table| rows(&db, table))
            .collect::<Vec<_>>()
    };
    for table in CLEANED {
        assert!(!rows(&db, table).is_empty(), "{table} was not seeded");
    }
    let before = snapshot();
    // Owed is removed after the pin, proof keys and words have been changed in the transaction.
    db.execute_batch("CREATE TRIGGER stop_removal BEFORE DELETE ON owed BEGIN SELECT RAISE(ABORT, 'stopped removal'); END;").unwrap();
    assert!(setup.store.remove_explicitly(&pairing, &words).is_err());
    assert_eq!(snapshot(), before);
    assert!(setup.store.is_pinned(pairing.computer).unwrap());
    assert_eq!(
        setup.store.pairing_binding(&pairing).unwrap(),
        PairingBinding::Bound(REMOTE_ID.into())
    );
    db.execute_batch("DROP TRIGGER stop_removal;").unwrap();
    assert_eq!(
        setup.store.remove_explicitly(&pairing, &words).unwrap(),
        DepartureStored(pairing.number)
    );
}

#[test]
fn stale_confirmation_after_repair_does_not_flush_waiting_writes() {
    let setup = Setup::new();
    let store = &setup.store;
    setup.sign_in();
    let computer = key(1);
    pair(store, computer, [1; 16]);
    let old = setup.exact(computer);
    bind(store, &old);
    pair(store, computer, [2; 16]);
    let current = setup.exact(computer);
    assert_eq!(current.number, old.number + 1);
    store
        .remember_pairing_binding(&current, "new pairing")
        .unwrap();
    let new_key = prove(store, computer, 2);
    setup.sent.owe(owed(computer));

    assert_eq!(
        store.remove_explicitly(&old, &ForSent::default()).unwrap(),
        NoLongerCurrent
    );
    assert_eq!(store.peer_machine_id(computer).unwrap(), Some([2; 16]));
    assert_eq!(store.proof_key(computer).unwrap(), Some(new_key));
    assert_eq!(
        store.pairing_binding(&current).unwrap(),
        PairingBinding::Bound("new pairing".into())
    );
    assert!(setup.sent.owed().unwrap().is_empty());
    assert_eq!(departure(&setup.db(), computer), None);

    store.learn_address(computer, "192.0.2.1:9444").unwrap();
    assert_eq!(setup.sent.owed().unwrap(), [owed(computer)]);
}

#[test]
fn a_missing_unusable_or_unreadable_authority_only_removes_locally() {
    for unavailable in [
        "binding",
        "conflict",
        "invalid id",
        "unreadable id",
        "proof",
        "deleting proof",
        "account",
        "locked account",
        "damaged account",
        "removed by computer",
    ] {
        let setup = Setup::new();
        let store = &setup.store;
        let computer = key(1);
        if unavailable != "account" {
            setup.sign_in();
        }
        pair(store, computer, [1; 16]);
        let pairing = setup.exact(computer);
        if unavailable != "binding" {
            bind(store, &pairing);
        }
        if unavailable != "proof" {
            store.offer_proof_key(computer, &challenge(1)).unwrap();
        }
        let db = setup.db();
        match unavailable {
            "conflict" => store
                .remember_pairing_binding(&pairing, "different")
                .unwrap(),
            "invalid id" => {
                db.execute("UPDATE pairing_bindings SET remote_id = ''", [])
                    .unwrap();
            }
            "unreadable id" => {
                db.execute(
                    "UPDATE pairing_bindings SET remote_id = CAST(X'FF' AS TEXT)",
                    [],
                )
                .unwrap();
            }
            "deleting proof" => {
                assert!(store.settle_proof_key(&challenge(1), Refused).unwrap());
            }
            "locked account" => setup.sent.lock_again(),
            "damaged account" => {
                db.execute("UPDATE account SET content = X'00'", [])
                    .unwrap();
            }
            "removed by computer" => store.keep_computer_refusal(pairing.number, true).unwrap(),
            _ => (),
        }
        assert_eq!(
            store
                .remove_explicitly(&pairing, &ForSent::default())
                .unwrap(),
            RemovedLocally(pairing.number),
            "{unavailable}"
        );
        assert!(!store.is_pinned(computer).unwrap(), "{unavailable}");
        assert_eq!(departure(&db, computer), None, "{unavailable}");
        assert!(
            standings(store)
                .into_iter()
                .all(|standing| standing == Standing::ToDelete),
            "{unavailable}"
        );
    }
}

#[test]
fn even_a_seeded_binding_does_not_authorize_departure_from_a_demo() {
    let setup = Setup::new();
    setup.sign_in();
    pair(&setup.store, key(1), [1; 16]);
    let pairing = setup.exact(key(1));
    bind(&setup.store, &pairing);
    prove(&setup.store, key(1), 1);
    let demo = LibraryStore::of_a_demo(setup.sent.clone(), setup.phone.clock());
    assert_eq!(
        demo.remove_explicitly(&pairing, &ForSent::default())
            .unwrap(),
        RemovedLocally(pairing.number)
    );
    assert_eq!(departure(&setup.db(), key(1)), None);
    assert_eq!(standings(&demo), [Standing::ToDelete]);
    assert!(!demo.is_pinned(key(1)).unwrap());
}

#[test]
fn local_unpair_and_account_tombstones_do_not_store_a_departure_even_with_authority() {
    let setup = Setup::new();
    setup.sign_in();
    let store = &setup.store;
    for computer in [key(1), key(2)] {
        pair(store, computer, [1; 16]);
        bind(store, &setup.exact(computer));
    }
    prove(store, key(1), 1);
    prove(store, key(2), 2);
    store.unpair(key(1), &ForSent::default()).unwrap();
    store.apply_unverified("ada", &removal(key(2), 1)).unwrap();
    for computer in [key(1), key(2)] {
        assert!(!store.is_pinned(computer).unwrap());
        assert_eq!(departure(&setup.db(), computer), None);
    }
    assert!(store.is_tombstoned(key(2)).unwrap());
    assert_eq!(standings(store), [Standing::ToDelete, Standing::ToDelete]);
}

#[test]
fn starting_over_for_sign_out_revocation_or_account_deletion_never_carries_a_departure() {
    // At the storage boundary these paths differ only in the note saved for the next sign-in.
    for why in ["signed out", "device removed", "account deleted"] {
        let setup = Setup::new();
        setup.sign_in();
        let store = &setup.store;
        for computer in [key(1), key(2)] {
            pair(store, computer, [1; 16]);
            bind(store, &setup.exact(computer));
        }
        prove(store, key(1), 1);
        prove(store, key(2), 2);
        let old = setup.exact(key(1));
        let pending = setup.exact(key(2));
        assert_eq!(
            store
                .remove_explicitly(&pending, &ForSent::default())
                .unwrap(),
            DepartureStored(pending.number)
        );
        let Setup { phone, sent, store } = setup;
        drop(store);
        let sent = Arc::new(
            Arc::try_unwrap(sent)
                .unwrap()
                .start_over(Some(why))
                .unwrap(),
        );
        unlock(&sent);
        assert!(
            rows(&phone.folder.sqlite("sent.db"), "departures").is_empty(),
            "{why}"
        );
        let store = phone.library(sent.clone());
        sign_in(&store);
        pair(&store, key(1), [2; 16]);
        let current = exact(&store, &sent, key(1));
        assert_eq!(current.number, old.number);
        assert_ne!(current.file_name, old.file_name);
        bind(&store, &current);
        prove(&store, key(1), 3);
        assert_eq!(
            store.remove_explicitly(&old, &ForSent::default()).unwrap(),
            NoLongerCurrent,
            "{why}"
        );
        assert!(store.is_pinned(key(1)).unwrap(), "{why}");
        assert_eq!(
            store.pairing_binding(&current).unwrap(),
            PairingBinding::Bound(REMOTE_ID.into())
        );
    }
}

#[test]
fn the_newest_offered_key_is_held_without_a_kept_key() {
    let setup = Setup::new();
    setup.sign_in();
    let store = &setup.store;
    let computer = key(1);
    store.pin_peer(computer).unwrap();
    let pairing = setup.exact(computer);
    bind(store, &pairing);
    for pairing in 1..=3 {
        store
            .offer_proof_key(computer, &challenge(pairing))
            .unwrap();
    }
    store.settle_proof_key(&challenge(3), Refused).unwrap();
    assert_eq!(
        store
            .remove_explicitly(&pairing, &ForSent::default())
            .unwrap(),
        DepartureStored(pairing.number)
    );
    let db = setup.db();
    let row = departure(&db, computer).unwrap();
    assert_eq!(row.proof_key, proof_number(&db, 2));
    assert_eq!(row.machine_id, None);
    assert_eq!(
        standings(store),
        [Standing::ToDelete, Standing::Offered, Standing::ToDelete]
    );
    assert_eq!(store.proof_key(computer).unwrap(), None);
}

#[test]
fn neither_challenge_can_give_up_the_held_key_and_its_late_result_cannot_touch_the_new_key() {
    for new_result in [Accepted, Refused, NotUsed, Unknown] {
        for held_first in [false, true] {
            let setup = Setup::new();
            setup.sign_in();
            let store = &setup.store;
            let computer = key(1);
            pair(store, computer, [1; 16]);
            let pairing = setup.exact(computer);
            bind(store, &pairing);
            let held_name = store.offer_proof_key(computer, &challenge(1)).unwrap();
            assert_eq!(
                store
                    .remove_explicitly(&pairing, &ForSent::default())
                    .unwrap(),
                DepartureStored(pairing.number)
            );
            let new_name = store.offer_proof_key(computer, &challenge(2)).unwrap();
            reach_receipt(store, computer, SystemTime::now());
            let settle_held = |new_standing| {
                for late in [Accepted, Refused, NotUsed, Unknown] {
                    assert!(
                        !store.settle_proof_key(&challenge(1), late).unwrap(),
                        "{late:?}"
                    );
                    assert_eq!(standings(store), [Standing::Offered, new_standing]);
                }
            };
            if held_first {
                settle_held(Standing::Offered);
            }
            assert_eq!(
                store.proof_key(computer).unwrap().as_deref(),
                Some(new_name.as_str())
            );
            store.settle_proof_key(&challenge(2), new_result).unwrap();
            let new_standing = match new_result {
                Accepted => Standing::Kept,
                Refused | NotUsed => Standing::ToDelete,
                Unknown => Standing::Offered,
            };
            settle_held(new_standing);
            store.proof_key_is_deleted(&held_name).unwrap();
            assert_eq!(standings(store), [Standing::Offered, new_standing]);
        }
    }
}

#[test]
fn after_proof_acceptance_and_reopen_only_successful_repair_retires_the_old_departure() {
    for confirmed in [false, true] {
        let setup = Setup::new();
        setup.sign_in();
        let computer = key(1);
        let store = &setup.store;
        pair(store, computer, [1; 16]);
        let old = setup.exact(computer);
        bind(store, &old);
        store.learn_address(computer, "192.0.2.1:9444").unwrap();
        store.offer_proof_key(computer, &challenge(1)).unwrap();
        assert_eq!(
            store.remove_explicitly(&old, &ForSent::default()).unwrap(),
            DepartureStored(old.number)
        );
        let new_name = prove(store, computer, 2);
        let Setup { phone, store, sent } = setup;
        drop((store, sent));
        phone.jump(DAY);
        let sent = Arc::new(phone.folder.open().sent);
        unlock(&sent);
        let store = phone.library(sent.clone());
        let db = phone.folder.sqlite("sent.db");
        let pending = departure(&db, computer).unwrap();
        assert_eq!(pending.pairing, old.number);
        assert_eq!(pending.proof_key, proof_number(&db, 1));
        assert_eq!(pending.expires_at, EXPIRY);
        assert_eq!(standings(&store), [Standing::Offered, Standing::Kept]);
        assert!(!store.is_pinned(computer).unwrap());

        let receipt = confirmed.then(|| reach_receipt(&store, computer, SystemTime::now()));
        let pin = || {
            if let Some(receipt) = &receipt {
                store.commit_pairing_grant_with_machine_id(receipt, Some(&[2; 16]))
            } else {
                store.pin_peer(computer).map(|()| true)
            }
        };
        db.execute_batch("CREATE TRIGGER stop_pairing BEFORE INSERT ON computers BEGIN SELECT RAISE(ABORT, 'stopped pairing'); END;").unwrap();
        assert!(pin().is_err());
        assert_eq!(departure(&db, computer), Some(pending));
        assert_eq!(addresses(&db, computer), ["192.0.2.1:9444"]);
        assert_eq!(standings(&store), [Standing::Offered, Standing::Kept]);
        db.execute_batch("DROP TRIGGER stop_pairing;").unwrap();
        assert!(pin().unwrap());
        let new = exact(&store, &sent, computer);
        assert_eq!(new.number, old.number + 1);
        assert!(departure(&db, computer).is_none());
        assert!(addresses(&db, computer).is_empty());
        assert_eq!(standings(&store), [Standing::ToDelete, Standing::Kept]);
        assert_eq!(
            store.proof_key(computer).unwrap().as_deref(),
            Some(new_name.as_str())
        );
        assert!(store.computers().unwrap()[0].addresses.is_empty());
        assert!(!store.settle_proof_key(&challenge(1), Accepted).unwrap());
        assert_eq!(
            store.pairing_binding(&new).unwrap(),
            PairingBinding::Missing
        );
        assert_eq!(
            store.remove_explicitly(&old, &ForSent::default()).unwrap(),
            NoLongerCurrent
        );
        assert_eq!(
            store.remove_explicitly(&new, &ForSent::default()).unwrap(),
            RemovedLocally(new.number)
        );
        assert!(departure(&db, computer).is_none());
    }
}

#[test]
fn after_proof_acceptance_and_reopen_a_departure_uses_and_retires_only_its_held_key() {
    let setup = Setup::new();
    setup.sign_in();
    let computer = key(1);
    let store = &setup.store;
    pair(store, computer, [1; 16]);
    let old = setup.exact(computer);
    bind(store, &old);
    store.learn_address(computer, "192.0.2.1:9444").unwrap();
    let held_name = store.offer_proof_key(computer, &challenge(1)).unwrap();
    assert_eq!(
        store.remove_explicitly(&old, &ForSent::default()).unwrap(),
        DepartureStored(old.number)
    );
    let new_name = prove(store, computer, 2);
    assert_ne!(held_name, new_name);

    let Setup { phone, store, sent } = setup;
    drop((store, sent));
    phone.jump(DAY);
    let store = Arc::new(phone.start());
    let listed = |state| ListedDeparture {
        pairing: old.clone(),
        state,
        expires_at: EXPIRY,
    };
    assert_eq!(
        store.list_departures(None).unwrap(),
        [listed(DepartureState::Ready)]
    );
    assert!(!store.is_pinned(computer).unwrap());
    let reservation = store.reserve_departure(&old).unwrap().unwrap();
    assert_eq!(reservation.pairing(), &old);
    assert_eq!(reservation.remote_id(), REMOTE_ID);
    assert_eq!(
        store.list_departures(None).unwrap(),
        [listed(DepartureState::InFlight)]
    );

    let view = store.departure_view(&reservation).unwrap().unwrap();
    assert_eq!(view.direct_addresses(computer).unwrap(), ["192.0.2.1:9444"]);
    assert_eq!(view.proof_key(computer).unwrap(), held_name);
    assert_eq!(
        store.proof_key(computer).unwrap().as_deref(),
        Some(new_name.as_str())
    );
    let held = |standing| ProofKey {
        name: held_name.clone(),
        computer,
        standing,
    };
    let ordinary = ProofKey {
        name: new_name.clone(),
        computer,
        standing: Standing::Kept,
    };
    assert_eq!(
        store.proof_keys().unwrap(),
        [held(Standing::Offered), ordinary.clone()]
    );

    assert!(
        store
            .settle_departure(&reservation, DepartureOutcome::Confirmed)
            .unwrap()
    );
    assert!(
        !store
            .settle_departure(&reservation, DepartureOutcome::Confirmed)
            .unwrap()
    );
    assert!(store.list_departures(None).unwrap().is_empty());
    assert!(store.reserve_departure(&old).unwrap().is_none());
    assert!(store.departure_view(&reservation).unwrap().is_none());
    assert!(view.proof_key(computer).is_err());
    assert_eq!(store.proof_key(computer).unwrap(), Some(new_name));
    assert_eq!(
        store.proof_keys().unwrap(),
        [held(Standing::ToDelete), ordinary.clone()]
    );
    store.proof_key_is_deleted(&held_name).unwrap();
    assert_eq!(store.proof_keys().unwrap(), [ordinary]);
}

#[test]
fn a_new_tombstone_retires_the_departure_but_a_repeated_one_does_not() {
    let setup = Setup::new();
    setup.sign_in();
    let store = &setup.store;
    let computer = key(1);
    let db = setup.db();
    let remove = |challenge_id| {
        pair(store, computer, [1; 16]);
        let pairing = setup.exact(computer);
        bind(store, &pairing);
        store.learn_address(computer, "192.0.2.1:9444").unwrap();
        prove(store, computer, challenge_id);
        assert_eq!(
            store
                .remove_explicitly(&pairing, &ForSent::default())
                .unwrap(),
            DepartureStored(pairing.number)
        );
    };
    let tombstone = |generation| {
        store
            .apply_unverified("ada", &removal(computer, generation))
            .unwrap()
    };
    remove(1);
    tombstone(1);
    assert!(store.is_tombstoned(computer).unwrap());
    assert_eq!(departure(&db, computer), None);
    assert!(addresses(&db, computer).is_empty());
    assert_eq!(standings(store), [Standing::ToDelete]);
    store
        .apply_unverified("ada", &delta(new_row(computer, "Studio", 3)))
        .unwrap();
    remove(2);
    let pending = departure(&db, computer).unwrap();
    tombstone(1);
    assert_eq!(departure(&db, computer), Some(pending));
    assert_eq!(standings(store), [Standing::ToDelete, Standing::Kept]);
    tombstone(2);
    assert_eq!(departure(&db, computer), None);
    assert!(addresses(&db, computer).is_empty());
    assert_eq!(standings(store), [Standing::ToDelete, Standing::ToDelete]);
}

#[test]
fn storing_more_departures_does_not_evict_earlier_peers() {
    let setup = Setup::new();
    setup.sign_in();
    let store = &setup.store;
    let db = setup.db();
    for number in 1..=40 {
        let computer = key(number);
        store.pin_peer(computer).unwrap();
        let pairing = setup.exact(computer);
        bind(store, &pairing);
        prove(store, computer, number);
        assert_eq!(
            store
                .remove_explicitly(&pairing, &ForSent::default())
                .unwrap(),
            DepartureStored(pairing.number)
        );
    }
    assert_eq!(rows(&db, "departures").len(), 40);
    assert_eq!(standings(store), [Standing::Kept; 40]);
    assert!(store.computers().unwrap().is_empty());
}
