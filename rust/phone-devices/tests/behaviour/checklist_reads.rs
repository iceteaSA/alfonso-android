use std::collections::BTreeMap;

use phone_devices::{
    Private,
    account_removal::{Account, AccountLifetime},
    checklist::{ChecklistCollection, ReadOutcome, ReadReply, ReadState, ReadTicket, ReadValue},
};
use remove_computer::KeyList;
use serde_json::{Value, json};

const ACCOUNT_A: &str = "synthetic-account-a";
const ACCOUNT_B: &str = "synthetic-account-b";
const KEY_NAME: &str = "synthetic-private-key-name";

fn account(lifetime: u64, id: &str) -> Account {
    Account {
        lifetime: AccountLifetime(lifetime),
        id: Private(id.to_owned()),
    }
}

fn reply(ticket: ReadTicket, owner: &str, value: ReadValue) -> ReadReply {
    ReadReply {
        ticket,
        owner: Private(owner.to_owned()),
        value,
    }
}

fn assert_applied(outcome: ReadOutcome) {
    assert!(matches!(outcome, ReadOutcome::Applied(None)), "{outcome:?}");
}

fn assert_completed_read(outcome: ReadOutcome) {
    let ReadOutcome::Applied(Some(prune)) = outcome else {
        panic!("completed list read should start pruning: {outcome:?}");
    };
    assert!(prune.bytes.0.is_none());
}

fn assert_ignored(outcome: ReadOutcome) {
    assert!(matches!(outcome, ReadOutcome::Ignored), "{outcome:?}");
}

fn valid_bytes() -> Vec<u8> {
    let names = json!({"items": [{"name": KEY_NAME, "domain": "credential", "kind": "account"}]});
    let mut list = KeyList::new("", &names).unwrap();
    list.press(0);
    assert!(list.is_done());
    serde_json::to_vec(&BTreeMap::from([("a".repeat(64), list)])).unwrap()
}

#[test]
fn failed_read_is_not_empty_and_a_later_authenticated_read_recovers() {
    let mut collection = ChecklistCollection::default();
    assert!(collection.begin_read().is_none());
    let current = account(1, ACCOUNT_A);
    collection.set_account(Some(current.clone()));
    assert_eq!(collection.read_state(), Some(ReadState::Unread));

    let first = collection.begin_read().unwrap();
    assert_eq!(first.account, current);
    collection.set_account(Some(current));
    assert!(collection.begin_read().is_none());
    assert_applied(collection.finish_read(reply(first.ticket, ACCOUNT_A, ReadValue::Failed)));
    assert_eq!(collection.read_state(), Some(ReadState::Failed));

    let second = collection.begin_read().unwrap();
    assert_ne!(first.ticket, second.ticket);
    assert_eq!(collection.read_state(), Some(ReadState::Failed));
    assert_ignored(collection.finish_read(reply(first.ticket, ACCOUNT_A, ReadValue::Empty)));
    assert_applied(collection.finish_read(reply(second.ticket, ACCOUNT_A, ReadValue::Empty)));
    assert_eq!(collection.read_state(), Some(ReadState::Empty));
    assert!(collection.begin_read().is_none());
    assert_ignored(collection.finish_read(reply(second.ticket, ACCOUNT_A, ReadValue::Failed)));
    assert_eq!(collection.read_state(), Some(ReadState::Empty));
}

#[test]
fn wrong_owner_cannot_install_and_the_ticket_cannot_be_replayed() {
    let mut collection = ChecklistCollection::default();
    collection.set_account(Some(account(1, ACCOUNT_A)));
    let first = collection.begin_read().unwrap().ticket;
    let bytes = valid_bytes();

    assert_ignored(collection.finish_read(reply(
        first,
        ACCOUNT_B,
        ReadValue::Stored(Private(bytes.clone())),
    )));
    assert_eq!(collection.read_state(), Some(ReadState::Unread));
    assert_ignored(collection.finish_read(reply(
        first,
        ACCOUNT_A,
        ReadValue::Stored(Private(bytes.clone())),
    )));
    assert_eq!(collection.read_state(), Some(ReadState::Unread));

    let second = collection.begin_read().unwrap().ticket;
    assert_completed_read(collection.finish_read(reply(
        second,
        ACCOUNT_A,
        ReadValue::Stored(Private(bytes)),
    )));
    assert_eq!(collection.read_state(), Some(ReadState::Loaded));
    assert_ignored(collection.finish_read(reply(second, ACCOUNT_A, ReadValue::Empty)));
    assert_eq!(collection.read_state(), Some(ReadState::Loaded));
}

#[test]
fn account_changes_discard_outstanding_reads_and_loaded_state() {
    let mut collection = ChecklistCollection::default();
    collection.set_account(Some(account(1, ACCOUNT_A)));
    let first_a = collection.begin_read().unwrap().ticket;
    collection.set_account(Some(account(2, ACCOUNT_B)));
    let first_b = collection.begin_read().unwrap().ticket;
    collection.set_account(Some(account(3, ACCOUNT_A)));
    let next_a = collection.begin_read().unwrap().ticket;

    assert_ne!(first_a, next_a);
    assert_ignored(collection.finish_read(reply(first_a, ACCOUNT_A, ReadValue::Empty)));
    assert_ignored(collection.finish_read(reply(first_b, ACCOUNT_B, ReadValue::Failed)));
    assert_eq!(collection.read_state(), Some(ReadState::Unread));
    assert_completed_read(collection.finish_read(reply(
        next_a,
        ACCOUNT_A,
        ReadValue::Stored(Private(valid_bytes())),
    )));
    assert_eq!(collection.read_state(), Some(ReadState::Loaded));

    collection.set_account(None);
    assert_eq!(collection.read_state(), None);
    assert!(collection.begin_read().is_none());
    assert_ignored(collection.finish_read(reply(next_a, ACCOUNT_A, ReadValue::Empty)));
    collection.set_account(Some(account(4, ACCOUNT_A)));
    assert_eq!(collection.read_state(), Some(ReadState::Unread));
}

#[test]
fn one_invalid_list_rejects_the_whole_slot_and_latches_malformed() {
    let mut collection = ChecklistCollection::default();
    collection.set_account(Some(account(1, ACCOUNT_A)));
    let read = collection.begin_read().unwrap().ticket;

    let mut mixed: BTreeMap<String, Value> = serde_json::from_slice(&valid_bytes()).unwrap();
    let invalid = json!({"computer": "", "items": [{"name": "\u{2003}", "kind": "sign_in", "changed": false}]});
    mixed.insert("b".repeat(64), invalid);
    let bytes = serde_json::to_vec(&mixed).unwrap();
    let typed: BTreeMap<String, KeyList> = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(typed.len(), 2);
    assert_eq!(serde_json::to_vec(&typed).unwrap(), bytes);

    assert_applied(collection.finish_read(reply(
        read,
        ACCOUNT_A,
        ReadValue::Stored(Private(bytes)),
    )));
    assert_eq!(collection.read_state(), Some(ReadState::Malformed));
    assert!(collection.begin_read().is_none());
    assert_ignored(collection.finish_read(reply(read, ACCOUNT_A, ReadValue::Empty)));
    assert_eq!(collection.read_state(), Some(ReadState::Malformed));
}

#[test]
fn checklist_read_debug_hides_owner_bytes_and_loaded_names() {
    let mut collection = ChecklistCollection::default();
    collection.set_account(Some(account(1, ACCOUNT_A)));
    let request = collection.begin_read().unwrap();
    let bytes = valid_bytes();
    let byte_debug = format!("{bytes:?}");
    let response = reply(request.ticket, ACCOUNT_A, ReadValue::Stored(Private(bytes)));

    for debug in [
        format!("{request:?}"),
        format!("{:?}", request.ticket),
        format!("{:?}", response.value),
        format!("{response:?}"),
    ] {
        assert!(!debug.contains(ACCOUNT_A));
        assert!(!debug.contains(KEY_NAME));
        assert!(!debug.contains(&byte_debug));
    }

    assert_completed_read(collection.finish_read(response));
    let debug = format!("{collection:?}");
    assert!(!debug.contains(ACCOUNT_A));
    assert!(!debug.contains(KEY_NAME));
}
