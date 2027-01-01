//! Pairing, unpairing, and what the account's list says.

use std::sync::atomic::{AtomicBool, Ordering};

use cortexkit_fed_client::control::RegistryStore as _;
use cortexkit_fed_client::{ClientStore as _, CredentialStore as _};
use phone_store::{
    AnswerPhotos, Membership, OwedThing, SavedComputer, Standing, VaultCard, Words, computer_key,
    sort,
};
use phone_views::{PairedComputer, StoreAction};

use super::*;

#[test]
fn a_paired_computer_is_listed_with_all_that_is_known_of_it() {
    let phone = Phone::new();
    let store = phone.start();
    let [first, second, third] = [1, 2, 3].map(key);
    let rows = vec![row(first, "Studio"), row(second, "St\u{202e}udy")];
    store.apply_unverified(ACCOUNT, &list(rows)).unwrap();
    pair(&store, second, [2; 16]);
    phone.wait(5);
    store.pin_peer(first).unwrap();
    store.pin_peer(third).unwrap();
    assert!(store.learn_address(first, "192.0.2.1:9444").unwrap());
    assert!(store.learn_address(first, "192.0.2.2:9444").unwrap());
    drop(store);

    let store = phone.start();
    let computers = store.computers().unwrap();
    let expected = [
        SavedComputer {
            key: second,
            pairing: 1,
            name: Some("Study".into()),
            machine_id: Some([2; 16]),
            paired_at: BEGINNING,
            removed_by_computer: false,
            addresses: vec![],
        },
        SavedComputer {
            key: first,
            pairing: 2,
            name: Some("Studio".into()),
            machine_id: None,
            paired_at: BEGINNING + 5,
            removed_by_computer: false,
            addresses: vec!["192.0.2.2:9444".into(), "192.0.2.1:9444".into()],
        },
        SavedComputer {
            key: third,
            pairing: 3,
            name: None,
            machine_id: None,
            paired_at: BEGINNING + 5,
            removed_by_computer: false,
            addresses: vec![],
        },
    ];
    assert_eq!(computers, expected);
    assert_eq!(computer_key(first).as_str(), first.to_hex());
}

#[test]
fn a_computer_keeps_the_last_name_that_the_list_has_given_it() {
    let store = Phone::new().start();
    let name = || store.computers().unwrap()[0].name.clone();
    store.pin_peer(key(1)).unwrap();
    for (update, expected) in [
        (list(vec![row(key(1), "first")]), "first"),
        (delta(row(key(1), "second")), "second"),
        // It has left the list. The page still has to call it something.
        (list(vec![]), "second"),
        (list(vec![row(key(1), "third")]), "third"),
    ] {
        store.apply_unverified(ACCOUNT, &update).unwrap();
        assert_eq!(name().as_deref(), Some(expected));
    }
}

/// Each connection begins with the whole list. A cheap phone must not write it down each time.
#[test]
fn a_list_without_news_writes_nothing() {
    let phone = Phone::new();
    let store = phone.start();
    let rows: Vec<_> = (0..20)
        .map(|number| new_row(key(number), "name", 3))
        .collect();
    store.pin_peer(key(1)).unwrap();
    store
        .apply_unverified(ACCOUNT, &list(rows.clone()))
        .unwrap();
    store
        .apply_unverified(ACCOUNT, &removal(key(50), 1))
        .unwrap();
    store.learn_address(key(1), "192.0.2.1:9444").unwrap();
    let log = || std::fs::read(phone.folder.file("sent.db-wal")).unwrap();
    let before = log();
    store
        .apply_unverified(ACCOUNT, &list(rows.clone()))
        .unwrap();
    store
        .apply_unverified(ACCOUNT, &delta(rows[1].clone()))
        .unwrap();
    store
        .apply_unverified(ACCOUNT, &removal(key(50), 1))
        .unwrap();
    store.learn_address(key(1), "192.0.2.1:9444").unwrap();
    assert!(log() == before);
}

#[test]
fn the_newest_addresses_of_a_paired_computer_are_kept() {
    let store = Phone::new().start();
    assert!(!store.learn_address(key(1), "192.0.2.1:9444").unwrap());
    store.pin_peer(key(1)).unwrap();
    store.pin_peer(key(2)).unwrap();
    store.learn_address(key(2), "198.51.100.1:9444").unwrap();
    for number in [1, 2, 3, 4, 5, 6, 7, 8, 9, 3] {
        store
            .learn_address(key(1), &format!("192.0.2.{number}:9444"))
            .unwrap();
    }
    let computers = store.computers().unwrap();
    let expected = [3, 9, 8, 7, 6, 5, 4, 2].map(|number| format!("192.0.2.{number}:9444"));
    assert_eq!(computers[0].addresses, expected);
    assert_eq!(computers[1].addresses, ["198.51.100.1:9444"]);
}

/// Gives a computer everything that a pairing can have, and a change that is still open.
pub(super) fn with_everything(store: &LibraryStore, sent: &Sent, computer: i64) -> EffectRef {
    let its = key(computer);
    pair(store, its, [1; 16]);
    store.learn_address(its, "192.0.2.1:9444").unwrap();
    // Each pairing has a challenge of its own, also the next one with the same computer.
    let pairing = store.proof_keys().unwrap().len() as i64;
    prove(store, its, pairing);
    store.offer_proof_key(its, &challenge(pairing + 1)).unwrap();
    reach_receipt(store, its, SystemTime::now());
    store
        .poison_epoch(&its.fingerprint(), "old", "a reason")
        .unwrap();
    for fonso in ["ada", "bo"] {
        let fonso = format!("{fonso}-{computer}");
        sent.save_draft(&field(&fonso), &computer_key(its), &draft("words"))
            .unwrap();
    }
    let question = format!("q-{computer}").as_str().into();
    sent.save_answer(
        &question,
        &computer_key(its),
        b"words",
        1,
        AnswerPhotos::default(),
        &[],
    )
    .unwrap();
    intent(store, &peer(computer, "new"))
}

/// Whether the pairing is there, whole. Panics when a part of it is.
fn is_there(store: &LibraryStore, computer: i64) -> bool {
    let its = key(computer);
    let parts = [
        store.is_pinned(its).unwrap(),
        store.peer_machine_id(its).unwrap().is_some(),
        store.pairing_record(its).unwrap().is_some(),
        store.computers().unwrap().iter().any(|one| one.key == its),
        store.proof_key(its).unwrap().is_some(),
    ];
    assert!(parts == [parts[0]; 5], "{parts:?}");
    parts[0]
}

/// The home page is there before Android has opened a key.
#[test]
fn who_belongs_to_the_account_is_known_without_a_key() {
    let phone = Phone::new();
    assert_eq!(phone.folder.open().membership, Membership::default());
    let store = phone.start();
    store
        .publish_sign_in(token("ada", "seal"), pin("p"))
        .unwrap();
    let rows = vec![row(key(2), "Studio")];
    store.apply_unverified(ACCOUNT, &list(rows)).unwrap();
    pair(&store, key(2), [0xab; 16]);
    store.pin_peer(key(1)).unwrap();
    drop(store);

    let opened = phone.folder.open();
    let membership = opened.membership;
    assert!(membership.signed_in);
    let computer = |number: i64, name: &str, box_id: Option<String>| PairedComputer {
        key: computer_key(key(number)),
        name: name.to_owned(),
        box_id: box_id.map(|id| id.as_str().into()),
    };
    let expected = [
        computer(2, "Studio", Some("ab".repeat(16))),
        // The list hasn't named this one yet, and it has said nothing about its machine.
        computer(1, "", None),
    ];
    assert_eq!(membership.computers, expected);
    // The driver asks the open store the same.
    let store = phone.library(Arc::new(opened.sent));
    let (again, saved) = store.members().unwrap();
    assert_eq!(again, membership);
    assert_eq!(saved, store.computers().unwrap());
}

#[test]
fn unpairing_deletes_all_that_makes_a_pairing_and_keeps_what_was_sent() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    let open = with_everything(&store, &sent, 1);
    with_everything(&store, &sent, 2);

    for computer in [1, 2] {
        let its = computer_key(key(computer));
        let card = VaultCard {
            computer: its.clone(),
            id: "card".into(),
            round: 0,
        };
        sent.owe(OwedThing {
            computer: its.clone(),
            key: "room:rm_1".into(),
            content: "read".into(),
            since: 1,
        });
        // It's written along with this.
        sent.keep_vault_answer(&card, &its, b"yes").unwrap();
    }

    let mut words = sort(vec![]).0;
    words.stays(Words::Draft(field("bo-1")), computer_key(key(2)));
    store.unpair(key(1), &words).unwrap();
    let only_the_other = computer_key(key(2));
    let answers = sent.vault_answers().unwrap();
    assert!(matches!(&answers[..], [one] if one.vault == only_the_other));
    let owed = sent.owed().unwrap();
    assert!(matches!(&owed[..], [one] if one.computer == only_the_other));
    assert!(!is_there(&store, 1));
    assert!(is_there(&store, 2));
    assert_eq!(sent.draft(&field("ada-1")), Ok(None));
    assert_eq!(sent.answer(&"q-1".into()), Ok(None));
    assert_eq!(sent.words_on(&computer_key(key(1))), Ok(vec![]));
    // Two drafts and an answer of its own, and the draft whose Fonso has moved there.
    assert_eq!(sent.words_on(&computer_key(key(2))).unwrap().len(), 4);
    let fingerprint = key(1).fingerprint();
    assert_eq!(store.unsettled(&fingerprint).unwrap()[0].seq, open.seq);
    assert!(store.is_epoch_poisoned(&fingerprint, "old").unwrap());
    let to_delete = |keys: Vec<phone_store::ProofKey>| {
        let its = keys.into_iter().filter(|one| one.computer == key(1));
        its.map(|one| one.standing).collect::<Vec<_>>()
    };
    assert_eq!(
        to_delete(store.proof_keys().unwrap()),
        [Standing::ToDelete; 2]
    );

    // Paired anew, it has nothing of the old pairing. A wish to forget its words that comes late doesn't end the new one.
    pair(&store, key(1), [1; 16]);
    assert_eq!(store.computers().unwrap()[1].addresses, [""; 0]);
    let late = sort(vec![StoreAction::Forget(computer_key(key(1)))]).0;
    sent.write_settings(&late).unwrap();
    assert!(store.is_pinned(key(1)).unwrap());
}

/// Pairing once more is how a computer comes to trust the app, and the person has said nothing about the alerts by that.
#[test]
fn a_computer_stays_quiet_as_long_as_it_is_paired() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    let studio = computer_key(key(1));
    // It isn't paired, so there is nothing to choose.
    sent.keep_alerts_of(&studio, false).unwrap();
    pair(&store, key(1), [1; 16]);
    pair(&store, key(2), [2; 16]);
    drop((store, sent));

    let quiet = |change: &dyn Fn(&LibraryStore, &Sent)| {
        let opened = phone.folder.open();
        let found = opened.saved.quiet.clone();
        let sent = Arc::new(opened.sent);
        unlock(&sent);
        change(&phone.library(sent.clone()), &sent);
        found
    };
    let none: [phone_views::ComputerKey; 0] = [];
    assert_eq!(
        quiet(&|_, sent| {
            sent.keep_alerts_of(&studio, false).unwrap();
            sent.keep_alerts_of(&studio, false).unwrap();
        }),
        none
    );
    assert_eq!(
        quiet(&|store, _| pair(store, key(1), [1; 16])),
        std::slice::from_ref(&studio)
    );
    let words = sort(vec![]).0;
    let unpair = |store: &LibraryStore, _: &Sent| {
        store.unpair(key(1), &words).unwrap();
        pair(store, key(1), [1; 16]);
    };
    assert_eq!(quiet(&unpair), std::slice::from_ref(&studio));
    assert_eq!(
        quiet(&|_, sent| {
            sent.keep_alerts_of(&studio, false).unwrap();
            sent.keep_alerts_of(&studio, true).unwrap();
        }),
        none
    );
    assert_eq!(quiet(&|_, _| {}), none);
}

#[test]
fn a_removal_by_the_account_ends_the_pairing_and_a_repeated_one_does_not_end_the_next() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    store
        .apply_unverified(ACCOUNT, &list(vec![row(key(1), "Studio")]))
        .unwrap();
    with_everything(&store, &sent, 1);
    store
        .apply_unverified(ACCOUNT, &removal(key(1), 1))
        .unwrap();
    assert!(!is_there(&store, 1));
    assert!(store.has_unsettled(&key(1).fingerprint()).unwrap());
    assert!(store.registry_row(ACCOUNT, key(1)).unwrap().is_none());
    assert!(store.pin_peer(key(1)).is_err());
    assert!(!store.learn_address(key(1), "192.0.2.1:9444").unwrap());
    // The words are still here. Some may belong to another computer by now, which only the caller can know.
    assert_eq!(sent.words_on(&computer_key(key(1))).unwrap().len(), 3);

    store
        .apply_unverified(ACCOUNT, &delta(new_row(key(1), "Studio", 3)))
        .unwrap();
    assert!(!is_there(&store, 1));
    with_everything(&store, &sent, 1);
    store
        .apply_unverified(ACCOUNT, &removal(key(1), 1))
        .unwrap();
    assert!(is_there(&store, 1));
    // A second removal, of the new enrollment, does.
    store
        .apply_unverified(ACCOUNT, &removal(key(1), 2))
        .unwrap();
    assert!(!is_there(&store, 1));
}

/// A grant and the start of a new pairing meet. Whoever is first, the other one sees all of it.
#[test]
fn a_grant_and_a_new_start_never_see_half_of_one_another() {
    let phone = Phone::new();
    let store = phone.start();
    for round in 0..100 {
        let its = key(round);
        let receipt = reach_receipt(&store, its, SystemTime::now());
        let start = PairingStart {
            id: [8; 32],
            target: its,
            class: Class::App,
        };
        let (granted, begun) = std::thread::scope(|scope| {
            let granted = scope.spawn(|| store.commit_pairing_grant(&receipt).unwrap());
            let begun = scope.spawn(|| store.begin_batch_pairing(start).unwrap());
            (granted.join().unwrap(), begun.join().unwrap())
        });
        // There is a receipt or a pin all the time, so the other start never gets in.
        assert!(granted && !begun);
        assert_eq!(store.pairing_record(its).unwrap(), None);
    }
}

/// `alerts.db` compares the numbers to find out whether an answer was asked for in an older pairing. So a number mustn't come
/// again, whichever way a pairing ends or begins, also when the computer was still paired.
#[test]
fn each_pairing_has_a_higher_number_than_every_one_before() {
    let phone = Phone::new();
    let mut store = phone.start();
    let mut highest = 0;
    let mut is_new = |store: &LibraryStore, how: &str| {
        let computers = store.computers().unwrap();
        let last = computers.last().unwrap();
        assert!(last.key == key(1) && last.pairing > highest, "{how}");
        highest = last.pairing;
        assert_eq!(computers.len(), 2, "{how}");
    };
    store.pin_peer(key(2)).unwrap();
    pair(&store, key(1), [1; 16]);
    is_new(&store, "the first one");
    pair(&store, key(1), [3; 16]);
    is_new(&store, "granted again");
    store.pin_peer(key(1)).unwrap();
    is_new(&store, "by a code on the screen, again");
    // That way names no machine, and the one of an earlier pairing doesn't count any more: the first hello says it anew.
    assert_eq!(store.peer_machine_id(key(1)).unwrap(), None);
    store
        .commit_pairing_grant(&reach_receipt(&store, key(1), SystemTime::now()))
        .unwrap();
    is_new(&store, "granted without a machine");
    assert_eq!(store.peer_machine_id(key(1)).unwrap(), None);
    store.unpair(key(1), &sort(vec![]).0).unwrap();
    drop(store);
    store = phone.start();
    store.pin_peer(key(1)).unwrap();
    is_new(&store, "unpaired, and the app has started anew");
    store
        .apply_unverified(ACCOUNT, &removal(key(1), 1))
        .unwrap();
    store
        .apply_unverified(ACCOUNT, &delta(new_row(key(1), "Studio", 3)))
        .unwrap();
    pair(&store, key(1), [1; 16]);
    is_new(&store, "removed by the account, and joined again");
}

/// The page reads the computers while the account's list changes them.
#[test]
fn a_reader_never_sees_half_a_list() {
    let phone = Phone::new();
    let store = phone.start();
    let name = |round: usize| ["one", "two"][round % 2];
    let rows = |round| [1, 2, 3].map(|it| row(key(it), name(round))).to_vec();
    store.apply_unverified(ACCOUNT, &list(rows(0))).unwrap();
    for it in [1, 2, 3] {
        store.pin_peer(key(it)).unwrap();
    }
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    let computers = store.computers().unwrap();
                    assert!(matches!(computers.len(), 0 | 3), "{computers:?}");
                    assert!(computers.iter().all(|it| it.name == computers[0].name));
                }
            });
        }
        for round in 0..200 {
            store.apply_unverified(ACCOUNT, &list(rows(round))).unwrap();
        }
        done.store(true, Ordering::Relaxed);
    });
}

/// Each account counts removals and lineages from 1. The phone keeps its file when two accounts are joined into one, and the
/// numbers of the old one must not decide about a computer in the new one.
#[test]
fn another_account_that_names_a_computer_begins_to_count_anew_and_restores_nothing() {
    const NEW: &str = "another account";
    let phone = Phone::new();
    let store = phone.start();
    let is_removed = |store: &LibraryStore| store.is_tombstoned(key(1)).unwrap();
    store.pin_peer(key(1)).unwrap();
    store
        .apply_unverified(ACCOUNT, &removal(key(1), 40))
        .unwrap();
    // It isn't in the new account, so nothing is new about it.
    store.apply_unverified(NEW, &list(vec![])).unwrap();
    assert!(is_removed(&store));

    let rows = list(vec![row(key(1), "Studio")]);
    store.apply_unverified(NEW, &rows).unwrap();
    assert!(!is_removed(&store));
    assert_eq!(store.computers().unwrap(), [], "the person pairs again");
    store.pin_peer(key(1)).unwrap();
    drop(store);

    // The first removal there has a number that the old account has given out, too.
    let store = phone.start();
    store.apply_unverified(NEW, &removal(key(1), 40)).unwrap();
    assert!(is_removed(&store));
    assert_eq!(store.computers().unwrap(), []);
    // The same removal is heard once more, after the computer has joined again and was paired.
    let again = delta(new_row(key(1), "Studio", 42));
    store.apply_unverified(NEW, &again).unwrap();
    store.pin_peer(key(1)).unwrap();
    store.apply_unverified(NEW, &removal(key(1), 40)).unwrap();
    assert!(!is_removed(&store));
    assert_eq!(store.computers().unwrap().len(), 1);
}

/// The card "didn't finish" goes by these.
#[test]
fn a_pairing_without_an_answer_is_found_until_nobody_can_ask_about_it() {
    let phone = Phone::new();
    let store = phone.start();
    let unanswered = |store: &LibraryStore| {
        let receipts = store.unanswered_pairings().unwrap();
        receipts
            .into_iter()
            .map(|receipt| receipt.start.target)
            .collect::<Vec<_>>()
    };
    let now = SystemTime::now();
    reach_receipt(&store, key(1), now);
    let day = Duration::from_secs(24 * 3_600);
    reach_receipt(&store, key(2), now - day - Duration::from_secs(1));
    // One that waits for the computer has no receipt.
    let start = PairingStart {
        id: [3; 32],
        target: key(3),
        class: Class::Phone,
    };
    store.begin_pairing(start).unwrap();
    assert_eq!(unanswered(&store), [key(1)]);
    drop(store);
    let store = phone.start();
    assert_eq!(unanswered(&store), [key(1)]);

    // Paired in another way since, for example by its code.
    let receipt = store.unanswered_pairings().unwrap()[0];
    assert!(store.commit_pairing_grant(&receipt).unwrap());
    reach_receipt(&store, key(1), now);
    assert_eq!(unanswered(&store), []);
}

/// The library's own rule says when the id of a first hello is kept. Here is what it doesn't say: what the pages hear of it, that a hello without
/// news costs the storage nothing, and that pairing once more by the code on the screen begins anew.
#[test]
fn the_machine_of_a_first_hello_counts_like_the_one_of_a_pairing_until_the_next_pairing() {
    let phone = Phone::new();
    let store = phone.start();
    store.pin_peer(key(1)).unwrap();
    pair(&store, key(2), [2; 16]);
    let hex = |byte: u8| Some(format!("{byte:02x}").repeat(16).as_str().into());
    let known = |store: &LibraryStore| {
        let computers = store.members().unwrap().0.computers;
        let ids = computers.into_iter().map(|its| its.box_id);
        ids.collect::<Vec<_>>()
    };
    assert_eq!(known(&store), [None, hex(2)]);
    store.keep_first_machine_id(key(1), &[7; 16]).unwrap();
    assert_eq!(known(&store), [hex(7), hex(2)]);

    let log = || std::fs::read(phone.folder.file("sent.db-wal")).unwrap();
    let before = log();
    for computer in [1, 2, 3] {
        store
            .keep_first_machine_id(key(computer), &[8; 16])
            .unwrap();
    }
    assert!(log() == before);
    drop(store);
    let store = phone.start();
    assert_eq!(known(&store), [hex(7), hex(2)]);

    // The same computer is paired once more. Whatever was wrong with its id is over then.
    store.pin_peer(key(1)).unwrap();
    assert_eq!(known(&store), [hex(2), None]);
    store.keep_first_machine_id(key(1), &[9; 16]).unwrap();
    assert_eq!(known(&store), [hex(2), hex(9)]);
}
