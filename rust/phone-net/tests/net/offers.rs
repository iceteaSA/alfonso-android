//! A paired computer offers others. Each of them does its real handshake with the phone.

use std::time::Duration;

use phone_core::{ComputerKey, LinkId, Order, Report};
use phone_join::{ConfirmResult, Event, OfferId, OfferState, OfferStep, Page, WhyNotPaired};
use phone_net::fakes::{CAN_OFFER, Device, FakeComputer, FakeLeaver, LeaverSeen, Offered, Seen};
use phone_store::computer_key;

use crate::departing::{ANOTHER, Removed, in_network};
use crate::person::Person;
use crate::scene::*;

/// A phone that is paired with a computer of its account, which can offer it the others.
struct Offering {
    studio: FakeComputer,
    others: Vec<FakeComputer>,
    link: LinkId,
    person: Person,
}

const NAMES: [&str; 3] = ["home-pc", "workshop", "attic"];

impl Offering {
    /// The phone listens already, if the computer can offer something.
    fn new(scene: &mut Scene, others: usize, can_offer: bool) -> Self {
        let its = Self::connects(scene, others, can_offer);
        if can_offer {
            scene.sees(&its.studio, |log| log.iter().any(is_watch));
        }
        its
    }

    fn connects(scene: &mut Scene, others: usize, can_offer: bool) -> Self {
        let studio = scene.computer();
        if can_offer {
            studio.offers_also(&CAN_OFFER);
        }
        let others: Vec<_> = (0..others).map(|_| scene.computer()).collect();
        // The library takes the addresses of an offer only from the list, and there none of this machine can stand.
        let mut listed = vec![Device::new(studio.key(), "studio")];
        for (computer, name) in others.iter().zip(NAMES) {
            listed.push(Device::new(computer.key(), name).on_relay());
            scene.service.relays_to(computer);
        }
        scene.service.lists(&listed);
        let key = scene.phone.pairs(&studio);
        scene.order(Order::MembersChanged);
        let mut person = Person::knows_the_account(scene);
        // The work loop says it whenever it has read who is paired.
        person.does(scene, Event::Computers { any: true });
        let link = scene.connect(&key);
        person.until_it(scene, |person| {
            person.heard_times(|its| matches!(its, Report::SessionUp(..))) == 1
        });
        Self {
            studio,
            others,
            link,
            person,
        }
    }

    fn all(&self) -> Vec<Offered> {
        let pairs = self.others.iter().zip(NAMES);
        pairs.map(|(its, name)| Offered::new(its, name)).collect()
    }

    fn offers(&self, scene: &Scene, others: &[Offered]) {
        self.studio.offers_to_pair(scene.phone.key(), others);
    }

    /// Goes on until the sheet is there, and returns its number with the keys on it.
    fn sheet(&mut self, scene: &mut Scene) -> (OfferId, Vec<ComputerKey>) {
        self.person
            .until_it(scene, |person| person.sheet().is_some());
        let sheet = self.person.sheet().expect("it's there");
        assert_eq!(sheet.from, "studio");
        let keys = sheet.computers.into_iter().map(|row| row.computer);
        (sheet.id, keys.collect())
    }

    fn says_yes(&mut self, scene: &mut Scene) {
        let (offer, computers) = self.sheet(scene);
        let yes = Event::AcceptOffer { offer, computers };
        self.person.does(scene, yes);
    }

    fn step(&self) -> Option<OfferStep> {
        self.person.sheet().map(|sheet| sheet.step)
    }

    fn states(&self) -> Vec<OfferState> {
        let sheet = self.person.sheet().expect("it's there");
        sheet
            .computers
            .iter()
            .map(|row| row.state.clone())
            .collect()
    }

    /// Goes on until the offer is over.
    fn is_over(&mut self, scene: &mut Scene) {
        self.person.until_it(scene, |person| {
            person
                .sheet()
                .is_none_or(|sheet| !matches!(sheet.step, OfferStep::Asks | OfferStep::Pairs))
        });
    }

    fn times_watched(&self) -> usize {
        self.studio
            .log()
            .iter()
            .filter(|line| is_watch(line))
            .count()
    }
}

fn is_watch(line: &Seen) -> bool {
    matches!(line, Seen::Watch(_, _, operation, _) if operation.ends_with("offer_watch"))
}

#[test]
fn one_yes_pairs_with_all_of_them() {
    let mut scene = Scene::real();
    let mut its = Offering::new(&mut scene, 2, true);
    its.offers(&scene, &its.all());
    let (_, keys) = its.sheet(&mut scene);
    assert_eq!(its.step(), Some(OfferStep::Asks));
    let expected: Vec<_> = its
        .others
        .iter()
        .map(|one| computer_key(one.key()))
        .collect();
    assert_eq!(keys, expected);
    // Nothing is opened before the yes.
    assert!(its.others.iter().all(|one| one.log().is_empty()));
    its.says_yes(&mut scene);
    its.is_over(&mut scene);
    assert_eq!(its.step(), Some(OfferStep::Over { paired: 2 }));
    assert_eq!(its.states(), [OfferState::Paired, OfferState::Paired]);
    // Whoever hears that they are paired finds them.
    assert_eq!(its.person.membership.computers.len(), 3);
    assert_eq!(its.person.account, []);
    // It listens again, and a second offer has a number of its own.
    let (first, _) = its.sheet(&mut scene);
    its.person.does(&mut scene, Event::CloseOffer(first));
    scene.sees(&its.studio, |log| {
        log.iter().filter(|line| is_watch(line)).count() == 2
    });
}

#[test]
fn each_reason_has_its_own_word() {
    let mut scene = Scene::real();
    let mut its = Offering::new(&mut scene, 3, true);
    let [home, workshop, attic] = its.all().try_into().ok().expect("three");
    its.offers(
        &scene,
        &[
            home.refused("fed_not_allowed"),
            workshop.refused("fed_target_unavailable"),
            attic.intercepted(),
        ],
    );
    its.says_yes(&mut scene);
    its.is_over(&mut scene);
    let reasons = [
        WhyNotPaired::NotAllowed,
        WhyNotPaired::NotReached,
        WhyNotPaired::Intercepted,
    ];
    assert_eq!(its.states(), reasons.map(OfferState::NotPaired));
    assert_eq!(its.person.membership.computers.len(), 1);
    assert_eq!(
        its.studio.offered_states(),
        ["skipped", "skipped", "mismatch"]
    );
}

/// An answer that got lost isn't "not paired", and the computer can be asked for it.
#[test]
fn a_lost_answer_stays_open_and_can_be_asked_for() {
    let mut scene = Scene::real();
    let mut its = Offering::new(&mut scene, 1, true);
    its.others[0].loses_the_answer(true);
    its.offers(&scene, &its.all());
    its.says_yes(&mut scene);
    its.is_over(&mut scene);
    assert_eq!(its.states(), [OfferState::NoAnswer]);
    assert_eq!(its.person.unfinished()[0].name, "home-pc");
    let (offer, keys) = its.sheet(&mut scene);
    its.person.does(&mut scene, Event::CloseOffer(offer));
    let looked = its.person.looks_again(&mut scene, &keys[0]);
    assert_eq!(looked, phone_join::Looked::Paired);
    assert_eq!(its.person.membership.computers.len(), 2);
}

#[test]
fn not_now_reaches_the_computer_and_opens_nothing() {
    let mut scene = Scene::real();
    let mut its = Offering::new(&mut scene, 1, true);
    its.offers(&scene, &its.all());
    let (offer, _) = its.sheet(&mut scene);
    its.person.does(&mut scene, Event::CloseOffer(offer));
    scene.sees(&its.studio, |log| {
        log.iter().any(
            |line| matches!(line, Seen::Call(asked) if asked.operation.ends_with("offer_accept")),
        )
    });
    its.person.until_it(&mut scene, |person| {
        person.heard_times(|its| matches!(its, Report::Joining(Event::OfferEnded(..)))) == 1
    });
    assert_eq!(its.studio.offered_states(), ["declined"]);
    assert!(its.others[0].log().is_empty());
}

#[test]
fn a_key_that_isnt_in_the_list_is_named_and_never_opened() {
    let mut scene = Scene::real();
    let mut its = Offering::new(&mut scene, 1, true);
    let stranger = scene.computer();
    let mut all = its.all();
    all.push(Offered::new(&stranger, "basement"));
    its.offers(&scene, &all);
    let (_, keys) = its.sheet(&mut scene);
    assert_eq!(keys.len(), 1);
    let left_out = its.person.sheet().expect("it's there").left_out;
    assert_eq!(left_out[0].claimed.as_deref(), Some("basement"));
    assert_eq!(left_out[0].fingerprint, stranger.key().fingerprint()[..8]);
    its.says_yes(&mut scene);
    its.is_over(&mut scene);
    assert_eq!(its.studio.offered_states(), ["granted", "key_disagrees"]);
    assert!(stranger.log().is_empty());
}

#[test]
fn a_computer_that_doesnt_know_offers_is_asked_once() {
    let mut scene = Scene::still();
    let its = Offering::connects(&mut scene, 1, false);
    let watch = "callosum.remote_pairing_offer_watch";
    its.studio.refuses_watches(watch, "unknown_method");
    scene.pass(Duration::from_secs(900));
    assert_eq!(its.times_watched(), 1);
    assert_eq!(its.step(), None);
}

/// Comparing a code and an offer need the same place in the library. The pairing has the way, and the offer is back by itself.
#[test]
fn an_offer_waits_behind_a_pairing_by_comparing_and_comes_again() {
    let mut scene = Scene::real();
    let mut its = Offering::new(&mut scene, 2, true);
    its.offers(&scene, &its.all()[..1]);
    let (first, _) = its.sheet(&mut scene);
    let workshop = its.others[1].clone();
    workshop.adds(scene.phone.key(), &its.studio, "studio");
    its.person.wants(&mut scene, &computer_key(workshop.key()));
    let code = its.person.code(&mut scene, &workshop);
    assert_eq!(its.step(), None);
    workshop.confirms(&code);
    its.person.says(&mut scene, &code, true);
    assert_eq!(its.person.end(&mut scene), ConfirmResult::Paired);
    its.person.does(&mut scene, Event::Close);
    let (again, keys) = its.sheet(&mut scene);
    assert_ne!(again, first);
    assert_eq!(keys, [computer_key(its.others[0].key())]);
    its.says_yes(&mut scene);
    its.is_over(&mut scene);
    assert_eq!(its.states(), [OfferState::Paired]);
}

/// An offer that comes while a code is compared doesn't disturb it, and is there afterwards.
#[test]
fn an_offer_that_comes_during_a_comparing_comes_again_after_it() {
    let mut scene = Scene::real();
    let mut its = Offering::new(&mut scene, 2, true);
    let workshop = its.others[1].clone();
    workshop.adds(scene.phone.key(), &its.studio, "studio");
    its.person.wants(&mut scene, &computer_key(workshop.key()));
    its.person.code(&mut scene, &workshop);
    its.offers(&scene, &its.all()[..1]);
    // The library says no to it at once, and it isn't asked for again before the place is free.
    scene.sees(&its.studio, |log| {
        log.iter()
            .any(|line| matches!(line, Seen::WatchGoodbye(..)))
    });
    assert!(its.times_watched() <= 2, "it spins");
    its.person.does(&mut scene, Event::Close);
    assert_eq!(its.person.page(), Page::Done);
    let (_, keys) = its.sheet(&mut scene);
    assert_eq!(keys.len(), 1);
}

#[test]
fn an_offer_ends_with_its_session_and_isnt_there_in_the_next_one() {
    let mut scene = Scene::real();
    let mut its = Offering::new(&mut scene, 1, true);
    its.offers(&scene, &its.all());
    its.sheet(&mut scene);
    its.studio.takes_the_offer_back();
    its.is_over(&mut scene);
    // The person was looking at it.
    assert_eq!(its.step(), Some(OfferStep::Ended));
    its.studio.breaks();
    its.person.until_it(&mut scene, |person| {
        person.heard_times(|its| matches!(its, Report::SessionUp(..))) == 2
    });
    scene.sees(&its.studio, |log| {
        let sessions = log
            .iter()
            .rposition(|line| matches!(line, Seen::Session(_)));
        log.iter().rposition(is_watch) > sessions
    });
    assert_eq!(its.step(), Some(OfferStep::Ended));
}

#[test]
fn the_back_ends_an_offer_only_before_the_yes() {
    let mut scene = Scene::real();
    let mut its = Offering::new(&mut scene, 1, true);
    its.offers(&scene, &its.all());
    its.sheet(&mut scene);
    its.person.does(&mut scene, Event::Back);
    assert_eq!(its.step(), None);
    its.person.until_it(&mut scene, |person| {
        person.heard_times(|its| matches!(its, Report::Joining(Event::OfferEnded(..)))) == 1
    });
    // Nobody listens in the back, and the offer is still open there.
    assert!(its.others[0].log().is_empty());
    its.person.does(&mut scene, Event::Front);
    its.says_yes(&mut scene);
    its.person.does(&mut scene, Event::Back);
    its.person.until_it(&mut scene, |person| {
        person.heard_times(|its| matches!(its, Report::Joining(Event::OfferEnded(..)))) == 2
    });
    its.person.does(&mut scene, Event::Front);
    assert_eq!(its.states(), [OfferState::Paired]);
    scene.order(Order::Disconnect(its.link));
}

/// The other watches of the app are more important. The one for offers comes last, and waits when there is no place.
#[test]
fn the_listener_gives_way_to_all_other_watches() {
    let mut scene = Scene::still();
    let mut its = Offering::connects(&mut scene, 1, true);
    let session = its.person.heard.iter().find_map(|report| match report {
        Report::SessionUp(_, session) => Some(*session),
        _ => None,
    });
    let session = session.expect("it's there");
    scene.pass(Duration::from_secs(4));
    assert_eq!(its.times_watched(), 0, "the others go first");
    let others: Vec<_> = (0..16).map(|_| scene.watch(session, "{}")).collect();
    scene.pass(Duration::from_secs(30));
    assert_eq!(its.times_watched(), 0, "there is no place");
    scene.order(Order::CloseWatch(others[0]));
    scene.pass(Duration::from_secs(25));
    assert_eq!(its.times_watched(), 0, "it asks once in a minute");
    scene.pass(Duration::from_secs(10));
    assert_eq!(its.times_watched(), 1);
    its.offers(&scene, &its.all());
    its.sheet(&mut scene);
}

/// Until the person has said yes, nothing of the library's own work has begun, and an offer can lie there for minutes.
#[test]
fn a_yes_to_an_offer_ends_a_departure_and_waits_for_it() {
    let leaver = FakeLeaver::default();
    let mut scene = Scene::departing(Some(&leaver), true);
    let mut its = Offering::connects(&mut scene, 1, true);
    scene.pass(Duration::from_secs(10));
    assert_eq!(its.times_watched(), 1);
    let removed = Removed::from(&scene, 1);
    leaver.holds(true);
    scene.order(in_network(&ANOTHER));
    scene.order(Order::Account(true));
    removed.is_dialed(&scene, &leaver);
    its.offers(&scene, &its.all());
    its.sheet(&mut scene);
    scene.pass(Duration::from_secs(1));
    assert!(!leaver.log().contains(&LeaverSeen::Stopped));

    its.says_yes(&mut scene);
    scene.pass(Duration::from_secs(1));
    assert!(leaver.log().contains(&LeaverSeen::Stopped));
    assert!(its.others[0].log().is_empty(), "the attempt hasn't ended");
    leaver.lets_go();
    its.is_over(&mut scene);
    assert_eq!(its.states(), [OfferState::Paired]);
}
