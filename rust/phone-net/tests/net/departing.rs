//! A computer that was removed on the phone is told once that the phone has left, and nothing of that ever touches a later pairing.
//!
//! What stands in the library's place here makes no connection. It ends an attempt when the test says so.

use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cortexkit_fed_client::proof::PairingProofOutcome;
use cortexkit_fed_client::{ClientStore as _, CredentialStore as _};
use phone_core::{
    Away, ComputerKey, DepartureNumber, Leaving, Order, PhoneAddress, ProofAnswer, Report,
};
use phone_join::ConfirmResult;
use phone_net::fakes::{FakeComputer, FakeLeaver, LeaverSeen};
use phone_net::{Line, LinkLine};
use phone_store::{
    DepartureOutcome, DepartureState, ExactPairing, ExplicitRemoval, ForSent, LibraryStore,
};

use crate::comparing::Two;
use crate::person::Person;
use crate::proofs::signed;
use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);
const THIRTY_DAYS: i64 = 30 * 24 * 60 * 60 * 1_000;
/// The computers answer in the first of these networks.
pub const HOME: [u8; 4] = [192, 168, 7, 5];
pub const ANOTHER: [u8; 4] = [192, 168, 8, 5];
const ADDRESS: &str = "192.168.7.20:9444";

pub fn in_network(own: &[u8; 4]) -> Order {
    Order::Network {
        addresses: vec![PhoneAddress {
            address: IpAddr::from(*own),
            prefix: 24,
        }],
        proxy: None,
    }
}

/// A computer with everything that a departure needs.
pub struct Removed {
    pub computer: FakeComputer,
    key: ComputerKey,
    pairing: ExactPairing,
    /// The name of its key for the proof.
    pub proof: String,
    /// What the computer calls the pairing.
    pub id: String,
}

impl Removed {
    /// It's paired, and the person hasn't removed it yet.
    fn paired(scene: &Scene, computer: FakeComputer, number: u8) -> Self {
        let key = scene.phone.pairs(&computer);
        let store = &scene.phone.store;
        store.learn_address(computer.key(), ADDRESS).unwrap();
        let proof = store
            .offer_proof_key(computer.key(), &[number; 32])
            .unwrap();
        store
            .settle_proof_key(&[number; 32], PairingProofOutcome::Accepted)
            .unwrap();
        let saved = store.computers().unwrap().into_iter();
        let mut saved = saved.filter(|its| its.key == computer.key());
        let pairing = ExactPairing {
            file_name: scene.phone.sent.identity().name,
            computer: computer.key(),
            number: saved.next().expect("it's paired").pairing,
        };
        let id = format!(" pairing:{number} ");
        store.remember_pairing_binding(&pairing, &id).unwrap();
        Self {
            computer,
            key,
            pairing,
            proof,
            id,
        }
    }

    /// The person removes it. The driver hears of it when the test says so.
    pub fn is_removed(&self, scene: &Scene) {
        let removal = scene
            .phone
            .store
            .remove_explicitly(&self.pairing, &ForSent::default());
        let number = self.pairing.number;
        assert_eq!(removal.unwrap(), ExplicitRemoval::DepartureStored(number));
    }

    pub fn from(scene: &Scene, number: u8) -> Self {
        Self::of(scene, scene.computer(), number)
    }

    pub fn of(scene: &Scene, computer: FakeComputer, number: u8) -> Self {
        let its = Self::paired(scene, computer, number);
        its.is_removed(scene);
        its
    }

    /// Waits until the last attempt that has begun is one with this computer.
    pub fn is_dialed(&self, scene: &Scene, leaver: &FakeLeaver) {
        waits(scene, || {
            let last = leaver.attempts().pop();
            last.is_some_and(|dialed| dialed.computer == self.computer.key())
        });
    }

    pub fn state(&self, store: &LibraryStore) -> Option<DepartureState> {
        let all = store.list_departures(None).unwrap();
        let its = all.into_iter().find(|its| its.pairing == self.pairing)?;
        Some(its.state)
    }
}

/// Waits until this is so.
fn waits(scene: &Scene, is_so: impl Fn() -> bool) {
    scene.until(async {
        while !is_so() {
            tokio::task::yield_now().await;
        }
    });
}

/// The app is open in this network.
fn opens(scene: &mut Scene) {
    scene.order(in_network(&HOME));
    scene.order(Order::Account(true));
}

/// Another occasion, and it has passed. What was told since is thrown away.
fn passes_an_occasion(scene: &mut Scene, network: u8) {
    scene.order(in_network(&[10, 9, network, 5]));
    scene.pass(SECOND);
    scene.all();
}

fn has(scene: &Scene, line: &LinkLine) -> bool {
    let is_it = |its: &Line| matches!(its, Line::Link(_, its) if its == line);
    scene.record().iter().any(is_it)
}

fn times(reports: &[Report], report: &Report) -> usize {
    reports.iter().filter(|its| *its == report).count()
}

fn departed(number: u64) -> Report {
    Report::Departed(DepartureNumber(number))
}

/// A computer that is paired and connected, and whose sessions ask for the proof.
pub fn connected(scene: &mut Scene, number: u8) -> (Removed, phone_core::LinkId) {
    let its = Removed::paired(scene, scene.computer(), number);
    let link = scene.connect(&its.key);
    let Report::ProofWanted { proof, .. } = scene.next() else {
        panic!("each session asks");
    };
    let answer = Some(ProofAnswer::Signature(signed(false)));
    scene.order(Order::Proof { proof, answer });
    scene.up(link);
    (its, link)
}

// The links

/// The work loop orders the end of a link only when it hears of the removal, and the order alone doesn't say when the goodbye is over.
#[test]
fn a_computer_is_dialed_only_when_its_link_has_said_goodbye() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let (its, link) = connected(&mut scene, 1);
    let record = scene.phone.record.clone();
    let closed = Arc::new(Mutex::new(Vec::new()));
    let seen = closed.clone();
    leaver.at_the_beginning(move |_| {
        let record = record.lock().unwrap();
        let is_it = |line: &Line| matches!(line, Line::Link(_, LinkLine::Closed));
        seen.lock().unwrap().push(record.iter().any(is_it));
    });
    // It doesn't answer the goodbye, so the library waits for some seconds before it gives up the old connection.
    its.computer.falls_silent();
    its.is_removed(&scene);
    opens(&mut scene);
    scene.pass(2 * SECOND);
    assert!(!has(&scene, &LinkLine::Closed));
    assert_eq!(leaver.attempts(), [], "the old connection is still there");
    scene.pass(20 * SECOND);
    assert_eq!(*closed.lock().unwrap(), [true]);
    // The order of the work loop comes behind it and finds nothing left to do.
    scene.order(Order::Disconnect(link));
    scene.pass(SECOND);
    assert_eq!(leaver.attempts().len(), 1);
}

#[test]
fn a_link_for_a_computer_that_is_gone_is_never_made() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    scene.hears_away = true;
    let its = Removed::from(&scene, 1);
    let link = scene.connect(&its.key);
    assert_eq!(
        scene.next(),
        Report::LinkAway(link, Some(Away::NotPaired)),
        "the work loop hears what it always hears about such a computer"
    );
    scene.order(Order::Check(link));
    scene.pass(120 * SECOND);
    scene.nothing();
    assert!(!has(&scene, &LinkLine::Opened));
    assert_eq!(its.computer.log(), []);
    // The task of the links has gone on, so it can say that none is open.
    opens(&mut scene);
    its.is_dialed(&scene, &leaver);
}

/// Nobody pairs beside an attempt, so the store is told here by hand what only a mistake could bring about.
#[test]
fn a_new_pairing_outlives_the_late_end_of_an_attempt_and_its_link_waits_for_that() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let its = Removed::from(&scene, 1);
    leaver.then(DepartureOutcome::Confirmed);
    leaver.holds(false);
    opens(&mut scene);
    its.is_dialed(&scene, &leaver);

    let store = scene.phone.store.clone();
    store.pin_peer(its.computer.key()).unwrap();
    scene.connect(&its.key);
    scene.pass(SECOND);
    // The work loop has thought better of it, and the second one waits in the same way.
    scene.connect(&its.key);
    scene.pass(SECOND);
    assert!(!has(&scene, &LinkLine::Opened));
    leaver.lets_go();
    waits(&scene, || has(&scene, &LinkLine::Opened));
    scene.all();
    scene.pass(5 * SECOND);
    let saved = store.computers().unwrap();
    assert_eq!(saved.len(), 1);
    assert!(saved[0].pairing > its.pairing.number);
    assert_eq!(its.state(&store), None);
    assert!(has(&scene, &LinkLine::Up));
    passes_an_occasion(&mut scene, 1);
    assert_eq!(leaver.attempts().len(), 1);
}

// Pairing

/// A pairing with the very computer that is being told that the phone has left.
#[test]
fn a_pairing_ends_the_attempt_and_begins_only_then() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    let its = Removed::of(&scene, two.home, 1);
    let two = Two {
        home: its.computer,
        studio: two.studio,
    };
    leaver.holds(true);
    // Nobody knows whether it was sent. Tried again, it could reach the computer after the new pairing.
    leaver.when_stopped(DepartureOutcome::Unknown);
    scene.order(in_network(&HOME));
    waits(&scene, || leaver.attempts().len() == 1);

    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    scene.pass(SECOND);
    assert!(leaver.log().contains(&LeaverSeen::Stopped));
    assert_eq!(two.home.log(), [], "the attempt hasn't ended");
    leaver.lets_go();
    let code = person.code(&mut scene, &two.home);
    assert!(two.home.confirms(&code));
    person.says(&mut scene, &code, true);
    assert_eq!(person.end(&mut scene), ConfirmResult::Paired);

    for network in 1..4 {
        passes_an_occasion(&mut scene, network);
    }
    assert_eq!(leaver.attempts().len(), 1);
    let store = &scene.phone.store;
    let saved = store.computers().unwrap();
    assert_eq!(saved.len(), 1);
    assert!(saved[0].pairing > its.pairing.number);
    assert_eq!(store.list_departures(None).unwrap(), []);
}

/// The round goes on behind the pairing. What it knew about the computers from before that doesn't count any more.
#[test]
fn a_computer_that_is_paired_while_others_are_told_is_left_alone() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    let before = |one: &FakeComputer| one.key().to_hex() < two.home.key().to_hex();
    let first = std::iter::repeat_with(|| scene.computer()).find(before);
    let first = Removed::of(&scene, first.expect("there are enough"), 1);
    let its = Removed::of(&scene, two.home, 2);
    let two = Two {
        home: its.computer,
        studio: two.studio,
    };
    leaver.holds(true);
    scene.order(in_network(&HOME));
    first.is_dialed(&scene, &leaver);
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    leaver.lets_go();
    let code = person.code(&mut scene, &two.home);
    assert!(two.home.confirms(&code));
    person.says(&mut scene, &code, true);
    assert_eq!(person.end(&mut scene), ConfirmResult::Paired);
    let link = scene.connect(&two.key());
    let is_up = |report: &Report| matches!(report, Report::SessionUp(its, _) if *its == link);
    person.until_it(&mut scene, |person| person.heard_times(is_up) == 1);
    passes_an_occasion(&mut scene, 1);
    let dialed = leaver.attempts();
    let dialed: Vec<_> = dialed.iter().map(|its| its.computer).collect();
    // The first one wasn't reached, so it was tried again at the second occasion.
    assert_eq!(dialed, [first.computer.key(); 2]);
    assert!(!has(&scene, &LinkLine::Closed));
}

/// The desk hands on every answer of Android's, whoever waits for the end of an attempt just then.
#[test]
fn an_answer_for_a_session_arrives_while_a_pairing_waits() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    let its = Removed::from(&scene, 1);
    leaver.holds(true);
    scene.order(in_network(&HOME));
    its.is_dialed(&scene, &leaver);
    person.wants(&mut scene, &two.key());
    scene.pass(SECOND);
    assert!(leaver.log().contains(&LeaverSeen::Stopped));
    scene.all();
    connected(&mut scene, 2);
    leaver.lets_go();
}

// The account

#[test]
fn signing_out_ends_an_attempt_that_waits_for_the_proof() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let its = Removed::from(&scene, 1);
    leaver.asks_android();
    leaver.holds(true);
    opens(&mut scene);
    let proof = loop {
        if let Report::ProofWanted { proof, key, .. } = scene.next() {
            assert_eq!(key, its.proof, "the key that was kept for this");
            break proof;
        }
    };
    scene.order(Order::PrepareLeave(1));
    while scene.next() != Report::LeavePrepared(1, Ok(false)) {}
    assert_ne!(
        leaver.log().last(),
        Some(&LeaverSeen::Stopped),
        "nobody has signed out yet"
    );
    scene.order(Order::ConfirmLeave(1));
    scene.pass(SECOND);
    assert_eq!(leaver.log().last(), Some(&LeaverSeen::Stopped));
    let left = Report::Left(1, Leaving::Gone);
    assert_eq!(times(&scene.all(), &left), 0, "it's still ending");
    assert!(!scene.service.has_left(scene.phone.key()));
    // It comes too late, and belongs to nothing any more.
    let answer = Some(ProofAnswer::Signature(signed(false)));
    scene.order(Order::Proof { proof, answer });
    leaver.lets_go();
    while scene.next() != left {}
    assert_eq!(
        leaver.log().last(),
        Some(&LeaverSeen::Ended(DepartureOutcome::NotDispatched))
    );
    // The phone isn't in the account any more, so nobody is told anything in its name.
    passes_an_occasion(&mut scene, 1);
    scene.order(Order::Depart(DepartureNumber(1)));
    scene.pass(SECOND);
    assert_eq!(times(&scene.all(), &departed(1)), 1);
    assert_eq!(leaver.attempts().len(), 1);
}

#[test]
fn an_answer_of_androids_signs_with_the_kept_key() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let its = Removed::from(&scene, 1);
    leaver.asks_android();
    opens(&mut scene);
    loop {
        if let Report::ProofWanted { proof, key, .. } = scene.next() {
            assert_eq!(key, its.proof);
            let answer = Some(ProofAnswer::Signature(signed(true)));
            scene.order(Order::Proof { proof, answer });
            break;
        }
    }
    waits(&scene, || leaver.log().len() == 3);
    // Both forms are the same signature, and a computer takes only the one with the small number.
    assert_eq!(leaver.log()[1], LeaverSeen::Signed(signed(false)));
}

/// Another account has nothing to do with the computers of the first one. What is left of them still goes when its time is over.
#[test]
fn what_is_due_goes_with_whichever_account_it_was() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let its = Removed::from(&scene, 1);
    let token = scene.service.token_of_another_account(scene.phone.key());
    let store = scene.phone.store.clone();
    store.publish_sign_in(token, scene.service.pin()).unwrap();
    scene.order(in_network(&HOME));
    scene.order(Order::Depart(DepartureNumber(1)));
    scene.pass(SECOND);
    assert_eq!(times(&scene.all(), &departed(1)), 1);
    let kept = |scene: &Scene| {
        let expired = scene.phone.store.list_expired_departures(None).unwrap();
        assert_eq!(expired, [], "nothing is due any more");
        let keys = scene.phone.store.proof_keys().unwrap();
        keys[0].standing == phone_store::Standing::Kept
    };
    assert!(kept(&scene), "it isn't due");
    scene.phone.passes(THIRTY_DAYS);
    scene.order(Order::Depart(DepartureNumber(2)));
    scene.pass(SECOND);
    let told = scene.all();
    assert_eq!(times(&told, &departed(2)), 1);
    assert_eq!(times(&told, &Report::ProofKeysAreOver), 1);
    assert!(!kept(&scene));
    assert_eq!(leaver.attempts(), []);
    assert_eq!(its.computer.log(), []);
}

// What comes of an attempt

#[test]
fn an_attempt_has_only_what_was_kept_for_it() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let its = Removed::from(&scene, 1);
    let paired = scene.computer();
    scene.phone.pairs(&paired);
    opens(&mut scene);
    its.is_dialed(&scene, &leaver);
    let dialed = leaver.attempts().remove(0);
    assert_eq!(dialed.pairing_id, its.id, "to the last space");
    // Behind it are those that every link of a test tries, see `Parts::more_addresses`.
    assert_eq!(dialed.addresses[0], ADDRESS);
    assert!(dialed.has_relay);
    scene.pass(SECOND);
    assert_eq!(its.state(&scene.phone.store), Some(DepartureState::Ready));
}

/// The receipt of the computer got lost, and then the app is started again. Whoever sent it once more could end a pairing made since.
#[test]
fn what_nobody_knows_is_never_sent_again() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing_and_real(&leaver);
    let its = Removed::from(&scene, 1);
    leaver.then(DepartureOutcome::Unknown);
    for number in 1..4 {
        opens(&mut scene);
        scene.order(Order::Depart(DepartureNumber(number)));
        while scene.next() != departed(number) {}
        assert_eq!(leaver.attempts().len(), 1);
        let state = its.state(&scene.phone.store);
        assert_eq!(state, Some(DepartureState::Unknown));
        scene.starts_again();
    }
}

/// The app ends, and the attempt can't be ended in the time that is left for that. The store knew of it before it began.
#[test]
fn an_attempt_that_the_end_of_the_app_cuts_off_is_never_made_again() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing_and_real(&leaver);
    let its = Removed::from(&scene, 1);
    leaver.holds(true);
    opens(&mut scene);
    its.is_dialed(&scene, &leaver);
    scene.starts_again();
    assert_eq!(leaver.log().last(), Some(&LeaverSeen::Stopped));
    leaver.lets_go();
    opens(&mut scene);
    scene.order(Order::Depart(DepartureNumber(1)));
    while scene.next() != departed(1) {}
    assert_eq!(leaver.attempts().len(), 1);
    assert_eq!(its.state(&scene.phone.store), Some(DepartureState::Unknown));
}

/// The driver ends, and an attempt that can still end is waited for. What came of it is on the storage.
#[test]
fn the_end_of_the_driver_waits_for_the_attempt() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing_and_real(&leaver);
    let its = Removed::from(&scene, 1);
    leaver.holds(false);
    opens(&mut scene);
    its.is_dialed(&scene, &leaver);
    scene.starts_again();
    let ended = LeaverSeen::Ended(DepartureOutcome::NotDispatched);
    assert_eq!(leaver.log()[1..3], [LeaverSeen::Stopped, ended]);
    // It surely wasn't sent, so the next occasion may try it again.
    leaver.lets_go();
    leaver.then(DepartureOutcome::Confirmed);
    opens(&mut scene);
    waits(&scene, || its.state(&scene.phone.store).is_none());
    assert_eq!(leaver.attempts().len(), 2);
}

/// Android may delete the key then, and it's asked for that once.
#[test]
fn a_key_that_is_not_needed_any_more_is_told_once() {
    for outcome in [
        DepartureOutcome::Confirmed,
        DepartureOutcome::PairingChanged,
        DepartureOutcome::RemovedByComputer,
    ] {
        let leaver = FakeLeaver::default();
        let mut scene = Scene::departing(Some(&leaver), true);
        let its = Removed::from(&scene, 1);
        leaver.then(outcome);
        scene.order(Order::MembersChanged);
        opens(&mut scene);
        scene.pass(SECOND);
        let mut told = scene.all();
        scene.order(Order::MembersChanged);
        scene.order(in_network(&ANOTHER));
        scene.pass(SECOND);
        told.extend(scene.all());
        assert_eq!(times(&told, &Report::ProofKeysAreOver), 1, "{outcome:?}");
        assert_eq!(its.state(&scene.phone.store), None);
        assert_eq!(leaver.attempts().len(), 1);
    }
}

// The occasions

/// An address in another network can lead to a stranger, so each attempt has those that lead somewhere from here.
#[test]
fn another_network_is_another_occasion_and_the_same_one_is_none() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    Removed::from(&scene, 1);
    scene.order(in_network(&ANOTHER));
    scene.pass(SECOND);
    assert_eq!(leaver.attempts(), [], "the app isn't open");
    scene.order(Order::Account(true));
    scene.pass(SECOND);
    for _ in 0..3 {
        scene.order(in_network(&ANOTHER));
        scene.order(Order::Account(true));
        scene.pass(60 * SECOND);
    }
    let dialed = leaver.attempts();
    assert_eq!(dialed.len(), 1, "nobody tries again by the clock");
    assert!(!dialed[0].addresses.contains(&ADDRESS.to_owned()));
    scene.order(in_network(&HOME));
    scene.pass(SECOND);
    let dialed = leaver.attempts();
    assert_eq!(dialed.len(), 2);
    assert_eq!(dialed[1].addresses[0], ADDRESS);
    // In the back nothing is dialed. When the app is opened again, that's an occasion.
    scene.order(Order::Account(false));
    scene.order(in_network(&ANOTHER));
    scene.pass(SECOND);
    assert_eq!(leaver.attempts().len(), 2);
    scene.order(Order::Account(true));
    scene.pass(SECOND);
    assert_eq!(leaver.attempts().len(), 3);
}

#[test]
fn each_computer_has_one_attempt_in_an_occasion_and_none_after_a_last_word() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let all: Vec<_> = (1..5).map(|number| Removed::from(&scene, number)).collect();
    let mut keys: Vec<_> = all.iter().map(|its| its.computer.key()).collect();
    keys.sort_by_key(|key| key.to_hex());
    leaver.then(DepartureOutcome::Unsupported);
    leaver.then(DepartureOutcome::NotDispatched);
    leaver.then(DepartureOutcome::Unknown);
    leaver.then(DepartureOutcome::NotDispatched);
    opens(&mut scene);
    scene.pass(SECOND);
    let dialed = |leaver: &FakeLeaver| -> Vec<_> {
        let all = leaver.attempts();
        all.into_iter().map(|its| its.computer).collect()
    };
    assert_eq!(dialed(&leaver), keys);
    passes_an_occasion(&mut scene, 1);
    // Only what surely wasn't sent.
    assert_eq!(dialed(&leaver)[4..], [keys[0], keys[1], keys[3]]);
}

#[test]
fn a_later_session_can_deliver_a_departure_that_was_not_offered() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let its = Removed::from(&scene, 1);
    leaver.then(DepartureOutcome::Unsupported);
    opens(&mut scene);
    scene.pass(SECOND);
    assert_eq!(times(&scene.all(), &Report::DepartureRoundEnded), 1);
    assert_eq!(its.state(&scene.phone.store), Some(DepartureState::Dormant));
    assert_eq!(leaver.attempts().len(), 1);

    leaver.then(DepartureOutcome::Confirmed);
    passes_an_occasion(&mut scene, 1);
    assert_eq!(leaver.attempts().len(), 2);
    assert_eq!(its.state(&scene.phone.store), None);
    passes_an_occasion(&mut scene, 2);
    assert_eq!(leaver.attempts().len(), 2);
    assert_eq!(
        leaver
            .log()
            .iter()
            .filter(|event| **event == LeaverSeen::Ended(DepartureOutcome::Confirmed))
            .count(),
        1
    );
}

#[test]
fn an_unsupported_departure_is_tried_on_later_occasions_until_it_expires() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let its = Removed::from(&scene, 1);
    leaver.then(DepartureOutcome::Unsupported);
    opens(&mut scene);
    scene.pass(SECOND);
    assert_eq!(its.state(&scene.phone.store), Some(DepartureState::Dormant));
    assert_eq!(leaver.attempts().len(), 1);

    scene.phone.passes(THIRTY_DAYS - 1);
    leaver.then(DepartureOutcome::Unsupported);
    passes_an_occasion(&mut scene, 1);
    assert_eq!(its.state(&scene.phone.store), Some(DepartureState::Dormant));
    assert_eq!(leaver.attempts().len(), 2);

    scene.phone.passes(1);
    passes_an_occasion(&mut scene, 2);
    assert_eq!(its.state(&scene.phone.store), None);
    assert_eq!(leaver.attempts().len(), 2);
}

/// The phone has lain in a drawer without a network. Nothing can be said about whether the computer has heard anything, and nothing is.
#[test]
fn what_is_too_old_goes_without_a_network() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing_and_real(&leaver);
    let its = Removed::from(&scene, 1);
    scene.phone.passes(THIRTY_DAYS - 1);
    scene.starts_again();
    scene.order(Order::Depart(DepartureNumber(1)));
    while scene.next() != departed(1) {}
    let state = its.state(&scene.phone.store);
    assert_eq!(state, Some(DepartureState::Ready), "not yet");
    scene.phone.passes(1);
    scene.starts_again();
    assert_eq!(scene.next(), Report::ProofKeysAreOver);
    assert_eq!(its.state(&scene.phone.store), None);
    assert_eq!(leaver.attempts(), []);
}

/// A job has no connection to the account's service unless other work needs one, and none is made for this.
#[test]
fn a_job_with_only_a_departure_ends_with_it() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    scene.standing();
    let its = Removed::from(&scene, 1);
    scene.order(in_network(&HOME));
    leaver.holds(false);
    scene.order(Order::Depart(DepartureNumber(1)));
    its.is_dialed(&scene, &leaver);
    scene.pass(10 * SECOND);
    assert_eq!(scene.all(), [], "it hasn't ended");
    assert!(!leaver.attempts()[0].has_relay);
    assert_eq!(scene.service.log(), [], "nobody has asked the account");
    leaver.lets_go();
    assert_eq!(scene.next(), departed(1));
    // One without anything to do ends, too, and so does one that is stopped in the middle, but only when nothing runs any more.
    leaver.holds(true);
    leaver.when_stopped(DepartureOutcome::Unknown);
    scene.order(Order::Depart(DepartureNumber(2)));
    waits(&scene, || leaver.attempts().len() == 2);
    scene.order(Order::StopDeparting(DepartureNumber(2)));
    scene.pass(10 * SECOND);
    assert_eq!(leaver.log().last(), Some(&LeaverSeen::Stopped));
    assert_eq!(scene.all(), []);
    leaver.lets_go();
    assert_eq!(scene.next(), departed(2));
    scene.order(Order::StopDeparting(DepartureNumber(2)));
    scene.order(Order::Depart(DepartureNumber(3)));
    assert_eq!(scene.next(), departed(3));
    scene.pass(SECOND);
    assert_eq!(scene.all(), []);
    assert_eq!(leaver.attempts().len(), 2);
}

/// Two drivers never send at the same time over one store. The other one may still be ending an attempt.
#[test]
fn a_driver_sends_nothing_while_another_one_has_the_right_to() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let its = Removed::from(&scene, 1);
    let other = scene.phone.store.own_departures();
    assert!(other.is_some(), "nothing of the driver has run yet");
    opens(&mut scene);
    scene.pass(SECOND);
    assert_eq!(leaver.attempts(), []);
    drop(other);
    passes_an_occasion(&mut scene, 1);
    its.is_dialed(&scene, &leaver);
    assert!(scene.phone.store.own_departures().is_none());
}

// The switch

#[test]
fn without_the_switch_nobody_is_told_anything() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), false);
    scene.standing();
    let its = Removed::from(&scene, 1);
    opens(&mut scene);
    scene.order(Order::Depart(DepartureNumber(1)));
    passes_an_occasion(&mut scene, 1);
    scene.order(Order::Depart(DepartureNumber(2)));
    scene.order(Order::StopDeparting(DepartureNumber(2)));
    let told = scene.all();
    assert_eq!(times(&told, &departed(2)), 1, "nobody waits for ever");
    scene.phone.passes(THIRTY_DAYS);
    passes_an_occasion(&mut scene, 2);
    assert_eq!(leaver.log(), []);
    let store = &scene.phone.store;
    assert_eq!(its.state(store), Some(DepartureState::Ready));
    assert!(store.own_departures().is_some(), "there is no task for it");
}
