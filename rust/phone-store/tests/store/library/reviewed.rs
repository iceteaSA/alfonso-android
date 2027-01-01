//! Removing a computer after the account has confirmed it: only what the person has read about may go.

use phone_store::{Error, ExactPairing, ForSent, NewCommand, computer_key};

use super::computers::with_everything;
use super::*;

fn setup() -> (Phone, Arc<Sent>, LibraryStore, ExactPairing) {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    with_everything(&store, &sent, 1);
    with_everything(&store, &sent, 2);
    let pairing = current(&store, &sent);
    (phone, sent, store, pairing)
}

fn current(store: &LibraryStore, sent: &Sent) -> ExactPairing {
    let mut saved = store.computers().unwrap().into_iter();
    ExactPairing {
        file_name: sent.identity().name,
        computer: key(1),
        number: saved.find(|saved| saved.key == key(1)).unwrap().pairing,
    }
}

fn is_paired(store: &LibraryStore) -> bool {
    let computers = store.computers().unwrap();
    computers.iter().any(|saved| saved.key == key(1))
}

fn command(id: &'static str, sent: &Sent, at: i64) {
    let computer = computer_key(key(1));
    let new = NewCommand {
        id,
        kind: "room.rename",
        computer: Some(&computer),
        at,
    };
    sent.start_command(&new).unwrap();
}

#[test]
fn what_has_joined_or_changed_since_the_review_keeps_the_pairing() {
    let new_words = |sent: &Sent| {
        let its = computer_key(key(1));
        sent.save_draft(&field("ada-1"), &its, &draft("other words"))
            .unwrap();
    };
    let new_field = |sent: &Sent| {
        let its = computer_key(key(1));
        sent.save_draft(&field("cy-1"), &its, &draft("words"))
            .unwrap();
    };
    let new_command = |sent: &Sent| command("a tap", sent, 7);
    let changes: [&dyn Fn(&Sent); 3] = [&new_words, &new_field, &new_command];
    for change in changes {
        let (_phone, sent, store, pairing) = setup();
        let reviewed = store.loss_mark(&pairing).unwrap();
        change(&sent);
        let words = sent.written_words().unwrap();
        assert_eq!(
            store.unpair_reviewed(&pairing, &ForSent::default(), &reviewed),
            Err(Error::OldEdition)
        );
        assert!(is_paired(&store), "nothing goes");
        assert_eq!(sent.written_words().unwrap(), words);
        // What is there now is a review of its own.
        let reviewed = store.loss_mark(&pairing).unwrap();
        store
            .unpair_reviewed(&pairing, &ForSent::default(), &reviewed)
            .unwrap();
        assert!(!is_paired(&store));
    }
}

#[test]
fn another_computer_a_place_of_the_cursor_and_a_known_reply_change_nothing() {
    let (_phone, sent, store, pairing) = setup();
    command("a tap", &sent, 7);
    sent.end_command("a tap", b"done", 8);
    let reviewed = store.loss_mark(&pairing).unwrap();
    let its = computer_key(key(1));
    let mut moved = draft("words");
    moved.edition = sent.draft(&field("ada-1")).unwrap().unwrap().edition;
    moved.cursor = Some(2);
    // This write also puts the reply into the file, which was known when the mark was made.
    sent.save_draft(&field("ada-1"), &its, &moved).unwrap();
    sent.save_draft(&field("ada-2"), &computer_key(key(2)), &draft("more"))
        .unwrap();
    assert!(store.loss_mark(&pairing).unwrap() == reviewed);
    store
        .unpair_reviewed(&pairing, &ForSent::default(), &reviewed)
        .unwrap();
    assert!(!is_paired(&store));
    assert_eq!(store.computers().unwrap().len(), 1, "the other one stays");
}

#[test]
fn a_newer_pairing_or_another_file_is_never_removed() {
    let (_phone, sent, store, old) = setup();
    let reviewed = store.loss_mark(&old).unwrap();
    pair(&store, key(1), [2; 16]);
    let new = current(&store, &sent);
    assert_ne!(new.number, old.number);
    let elsewhere = ExactPairing {
        file_name: "another file".into(),
        ..new.clone()
    };
    for wrong in [&old, &elsewhere] {
        assert!(store.loss_mark(wrong) == Err(Error::OldEdition));
        assert_eq!(
            store.unpair_reviewed(wrong, &ForSent::default(), &reviewed),
            Err(Error::OldEdition)
        );
    }
    assert!(is_paired(&store));
    assert_eq!(current(&store, &sent), new);
}

#[test]
fn a_mark_says_nothing_of_what_it_stands_for() {
    let (_phone, _sent, store, pairing) = setup();
    let mark = store.loss_mark(&pairing).unwrap();
    assert_eq!(format!("{mark:?}"), "LossMark(..)");
}
