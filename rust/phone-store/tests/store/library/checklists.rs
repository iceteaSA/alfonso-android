use std::fs;
use std::sync::Arc;

use cortexkit_fed_client::CredentialStore as _;
use phone_store::{Error, ForSent, LibraryStore};
use rusqlite::{Connection, params};

use super::{DAY, Phone, key, pair, pin, token};
use crate::support::{WRAPPED, unlock};

const FIRST: &str = "fixture-account-one";
const SECOND: &str = "fixture-account-two";
const ORIGINAL: &[u8] = b"invented target name and checklist ticks\0\xff";
const REPLACEMENT: &[u8] = b"another invented collection";

fn sign_in(store: &LibraryStore, account: &str, seal: &str) {
    store
        .publish_sign_in(token(account, seal), pin("p"))
        .unwrap();
}

fn check(store: &LibraryStore, account: &str, content: Option<&[u8]>) {
    assert!(store.read_checklists(account).unwrap().as_deref() == content);
}

fn sealed(database: &Connection) -> Vec<u8> {
    database
        .query_row("SELECT content FROM checklists WHERE id = 1", [], |row| {
            row.get(0)
        })
        .unwrap()
}

fn refused(store: &LibraryStore, account: &str) {
    assert!(store.read_checklists(account).is_err());
    assert!(store.write_checklists(account, Some(REPLACEMENT)).is_err());
    assert!(store.write_checklists(account, None).is_err());
}

fn broken(store: &LibraryStore, account: &str) {
    assert!(matches!(
        store.read_checklists(account),
        Err(Error::SealBroken)
    ));
    assert!(matches!(
        store.write_checklists(account, Some(REPLACEMENT)),
        Err(Error::SealBroken)
    ));
    assert!(matches!(
        store.write_checklists(account, None),
        Err(Error::SealBroken)
    ));
}

#[test]
fn collection_survives_reopening_unpairing_age_and_cache_cleanup() {
    let phone = Phone::new();
    let opened = phone.folder.open();
    let sent = Arc::new(opened.sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    sign_in(&store, FIRST, "initial");
    check(&store, FIRST, None);
    store.write_checklists(FIRST, None).unwrap();
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    check(&store, FIRST, Some(ORIGINAL));

    let first_seal = sealed(&phone.folder.sqlite("sent.db"));
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    assert!(first_seal != sealed(&phone.folder.sqlite("sent.db")));
    pair(&store, key(1), [1; 16]);
    store.unpair(key(1), &ForSent::default()).unwrap();
    phone.wait(31 * DAY);
    opened.cache.clear().unwrap();
    sent.shorten().unwrap();
    drop((store, sent, opened.cache));

    let raw = fs::read(phone.folder.file("sent.db")).unwrap();
    let name = b"invented target name";
    assert!(!raw.windows(name.len()).any(|bytes| bytes == name));

    let store = phone.start();
    check(&store, FIRST, Some(ORIGINAL));
    store.write_checklists(FIRST, Some(REPLACEMENT)).unwrap();
    check(&store, FIRST, Some(REPLACEMENT));
    store.write_checklists(FIRST, None).unwrap();
    check(&store, FIRST, None);
}

#[test]
fn collection_rejects_signed_out_wrong_empty_locked_and_demo_scopes() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    refused(&store, FIRST);
    sign_in(&store, FIRST, "initial");
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    refused(&store, "");
    refused(&store, SECOND);
    assert!(store.write_checklists(FIRST, Some(b"")).is_err());
    let demo = LibraryStore::of_a_demo(sent.clone(), phone.clock());
    refused(&demo, FIRST);
    sent.lock_again();
    assert!(matches!(store.read_checklists(FIRST), Err(Error::Locked)));
    assert!(matches!(
        store.write_checklists(FIRST, Some(REPLACEMENT)),
        Err(Error::Locked)
    ));
    assert!(matches!(
        store.write_checklists(FIRST, None),
        Err(Error::Locked)
    ));
    unlock(&sent);
    check(&store, FIRST, Some(ORIGINAL));
}

#[test]
fn signing_out_drops_collection_even_when_the_same_account_returns() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    sign_in(&store, FIRST, "initial");
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    drop(store);
    let sent = Arc::try_unwrap(sent).unwrap().start_over(None).unwrap();
    unlock(&sent);
    let store = phone.library(Arc::new(sent));
    refused(&store, FIRST);
    sign_in(&store, FIRST, "return");
    check(&store, FIRST, None);
}

#[test]
fn renewal_and_same_account_publish_keep_collection_but_a_switch_does_not() {
    let phone = Phone::new();
    let store = phone.start();
    sign_in(&store, FIRST, "initial");
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    assert!(
        store
            .renew(&token(FIRST, "initial"), token(FIRST, "renewed"))
            .unwrap()
    );
    check(&store, FIRST, Some(ORIGINAL));
    sign_in(&store, FIRST, "again");
    check(&store, FIRST, Some(ORIGINAL));

    sign_in(&store, SECOND, "switch");
    check(&store, SECOND, None);
    store.write_checklists(SECOND, Some(REPLACEMENT)).unwrap();
    refused(&store, FIRST);
    check(&store, SECOND, Some(REPLACEMENT));
    sign_in(&store, FIRST, "return");
    check(&store, FIRST, None);
}

#[test]
fn unreadable_account_rejects_access_but_a_new_sign_in_clears_the_old_collection() {
    let phone = Phone::new();
    let store = phone.start();
    sign_in(&store, FIRST, "initial");
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    let database = phone.folder.sqlite("sent.db");
    database
        .execute("UPDATE account SET content = X'00'", [])
        .unwrap();
    broken(&store, FIRST);
    database
        .execute("UPDATE checklists SET content = X'00'", [])
        .unwrap();
    sign_in(&store, SECOND, "switch");
    check(&store, SECOND, None);
    sign_in(&store, FIRST, "return");
    check(&store, FIRST, None);
}

#[test]
fn changing_the_discriminator_does_not_transfer_a_collection() {
    let phone = Phone::new();
    let store = phone.start();
    sign_in(&store, FIRST, "initial");
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    let database = phone.folder.sqlite("sent.db");
    database
        .execute("UPDATE checklists SET account = ?1", [SECOND])
        .unwrap();
    broken(&store, FIRST);
    // The row now claims to belong to the incoming account; only the seal can disprove that.
    sign_in(&store, SECOND, "switch");
    broken(&store, SECOND);
}

#[test]
fn foreign_and_damaged_ciphertexts_are_rejected_without_overwriting_them() {
    let phone = Phone::new();
    let store = phone.start();
    sign_in(&store, FIRST, "initial");
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    let database = phone.folder.sqlite("sent.db");
    let mut damaged = sealed(&database);
    damaged[0] ^= 1;

    let foreign = Phone::new();
    let foreign_sent = Arc::new(foreign.folder.open().sent);
    foreign_sent
        .keep_key(foreign_sent.new_key().unwrap(), WRAPPED)
        .unwrap();
    let foreign_store = foreign.library(foreign_sent);
    sign_in(&foreign_store, FIRST, "foreign");
    foreign_store
        .write_checklists(FIRST, Some(REPLACEMENT))
        .unwrap();
    let foreign_bytes = sealed(&foreign.folder.sqlite("sent.db"));

    for bytes in [damaged, foreign_bytes] {
        database
            .execute("UPDATE checklists SET content = ?1", [&bytes])
            .unwrap();
        broken(&store, FIRST);
        assert!(sealed(&database) == bytes);
    }
}

#[test]
fn a_failed_checklist_write_or_account_switch_leaves_the_previous_collection() {
    let phone = Phone::new();
    let store = phone.start();
    sign_in(&store, FIRST, "initial");
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    let database = phone.folder.sqlite("sent.db");
    database
        .execute_batch(
            "CREATE TRIGGER stop_update BEFORE UPDATE ON checklists
                 BEGIN SELECT RAISE(ABORT, 'stopped checklist update'); END;
             CREATE TRIGGER stop_delete BEFORE DELETE ON checklists
                 BEGIN SELECT RAISE(ABORT, 'stopped checklist delete'); END;",
        )
        .unwrap();
    assert!(store.write_checklists(FIRST, Some(REPLACEMENT)).is_err());
    assert!(store.write_checklists(FIRST, None).is_err());
    assert!(
        store
            .publish_sign_in(token(SECOND, "switch"), pin("p"))
            .is_err()
    );
    assert!(store.own_account().unwrap().as_deref() == Some(FIRST));
    check(&store, FIRST, Some(ORIGINAL));
    database
        .execute_batch("DROP TRIGGER stop_update; DROP TRIGGER stop_delete;")
        .unwrap();
    sign_in(&store, SECOND, "switch");
    check(&store, SECOND, None);
}

#[test]
fn checklist_schema_rejects_a_second_row_and_empty_fields() {
    let phone = Phone::new();
    let store = phone.start();
    sign_in(&store, FIRST, "initial");
    store.write_checklists(FIRST, Some(ORIGINAL)).unwrap();
    let database = phone.folder.sqlite("sent.db");
    let insert = "INSERT OR REPLACE INTO checklists (id, account, content) VALUES (?1, ?2, ?3)";
    let content = sealed(&database);
    assert!(
        database
            .execute(insert, params![2, FIRST, content])
            .is_err()
    );
    assert!(database.execute(insert, params![1, "", content]).is_err());
    assert!(
        database
            .execute(insert, params![1, FIRST, b"".as_slice()])
            .is_err()
    );
    check(&store, FIRST, Some(ORIGINAL));
}
