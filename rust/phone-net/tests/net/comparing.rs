//! Pairing with a computer by comparing a code on another one, with the real handshake on both sides, and the computers of the account.

use std::time::Duration;

use phone_core::{ComputerKey, Order, Report};
use phone_join::{
    Action, ConfirmEnd, ConfirmPhase, ConfirmResult, Event, Looked, Page, PairingId, Phase,
};
use phone_net::fakes::{Device, FakeComputer, Seen, ServiceSeen};
use phone_store::computer_key;

use crate::person::{Android, Person, chain};
use crate::scene::*;

/// Two computers of the account. The phone wants the first one, and the second one has it already.
pub struct Two {
    pub home: FakeComputer,
    pub studio: FakeComputer,
}

impl Two {
    pub fn of(scene: &Scene) -> Self {
        let (home, studio) = (scene.computer(), scene.computer());
        scene.service.lists(&[
            Device::new(home.key(), "home-pc"),
            Device::new(studio.key(), "studio"),
        ]);
        Self { home, studio }
    }

    pub fn key(&self) -> ComputerKey {
        computer_key(self.home.key())
    }

    /// Somebody begins at the other computer.
    pub fn begins(&self, scene: &Scene) {
        scene.phone.finds(&self.home);
        self.home.adds(scene.phone.key(), &self.studio, "studio");
    }
}

impl Person {
    /// A phone that belongs to the account and knows its computers.
    pub fn knows_the_account(scene: &mut Scene) -> Self {
        let mut person = Self::new(scene);
        person.until_it(scene, |person| !person.account.is_empty());
        person
    }

    pub fn wants(&mut self, scene: &mut Scene, computer: &ComputerKey) {
        let its = self.account.iter().find(|its| its.key == *computer);
        let name = its.map(|its| its.name.clone());
        let computer = computer.clone();
        self.does(scene, Event::Confirm { computer, name });
    }

    /// Goes on until both sides show the same code, and returns it. The phone has it first: only what it sends then lets the computer work it
    /// out. Nobody there can say yes before that, or be cut off while comparing.
    pub fn code(&mut self, scene: &mut Scene, computer: &FakeComputer) -> String {
        loop {
            if let Page::Confirming {
                phase: ConfirmPhase::Compare { code, confirmer },
                ..
            } = self.page()
            {
                assert_eq!(confirmer, "studio");
                scene.sees(computer, |log| log.contains(&Seen::Comparing(code.clone())));
                return code;
            }
            self.hears(scene);
        }
    }

    pub fn says(&mut self, scene: &mut Scene, code: &str, same: bool) {
        let code = code.to_owned();
        self.does(scene, Event::Compared { code, same });
    }

    /// Goes on until the comparing has ended.
    pub fn end(&mut self, scene: &mut Scene) -> ConfirmResult {
        loop {
            if let Some(Report::Joining(Event::ConfirmingEnded(_, result))) = self.heard.last() {
                return result.clone();
            }
            self.hears(scene);
        }
    }

    fn why(&self) -> ConfirmEnd {
        match self.page() {
            Page::ConfirmingEnded { why, .. } => why,
            other => panic!("it hasn't ended: {other:?}"),
        }
    }

    /// Asks a computer once more, and returns what it says.
    pub fn looks_again(&mut self, scene: &mut Scene, computer: &ComputerKey) -> Looked {
        let before = self.heard.len();
        self.does(scene, Event::LookAgain(computer.clone()));
        loop {
            let looked = self.heard[before..].iter().find_map(|report| match report {
                Report::Joining(Event::LookedAgain(_, looked)) => Some(*looked),
                _ => None,
            });
            if let Some(looked) = looked {
                return looked;
            }
            self.hears(scene);
        }
    }

    fn ends(&self) -> usize {
        self.heard_times(|report| matches!(report, Report::Joining(Event::ConfirmingEnded(..))))
    }
}

fn is_paired(scene: &Scene) -> bool {
    let (membership, _) = scene.phone.store.members().unwrap();
    !membership.computers.is_empty()
}

#[test]
fn both_say_yes_and_the_computer_is_there() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    let code = person.code(&mut scene, &two.home);
    // The proof was sent before the code came, and nothing is saved yet.
    scene.sees(&two.home, |log| log.contains(&Seen::Certificates(chain())));
    assert!(!is_paired(&scene));
    assert!(two.home.confirms(&code), "it's the same on both sides");
    person.says(&mut scene, &code, true);
    assert_eq!(person.end(&mut scene), ConfirmResult::Paired);
    // Whoever hears "paired" finds the computer.
    assert_eq!(person.membership.computers[0].key, two.key());
    assert!(is_paired(&scene));
    let connecting = Phase::ConnectingAgain;
    assert!(matches!(person.page(), Page::Pairing { phase, .. } if phase == connecting));
    assert_eq!(person.unfinished(), []);
    // The key of the proof is the one that the sessions sign with.
    let key = scene.phone.store.proof_key(two.home.key()).unwrap();
    assert!(key.is_some());
    // It has left the list of those that can be added, and the other one is still there.
    assert_eq!(person.account.len(), 1);
    assert_eq!(person.account[0].name, "studio");
}

/// Without the person's word on the phone, the word at the other computer pairs nothing.
#[test]
fn the_yes_at_the_other_computer_alone_pairs_nothing() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    let code = person.code(&mut scene, &two.home);
    assert!(two.home.confirms(&code));
    // A yes for another code is none.
    person.says(&mut scene, "no code", true);
    person.says(&mut scene, &code, false);
    assert_eq!(person.why(), ConfirmEnd::DidntMatch);
    assert_eq!(person.end(&mut scene), ConfirmResult::Declined);
    scene.sees(&two.home, |log| log.contains(&Seen::ComparingOver));
    assert!(two.home.log().contains(&Seen::CodesMatch(false)));
    assert!(!is_paired(&scene));
    assert_eq!(person.why(), ConfirmEnd::DidntMatch);
}

#[test]
fn a_no_at_the_other_computer_is_told() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    // Before the person has said anything.
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    person.code(&mut scene, &two.home);
    two.home.decides(false);
    assert_eq!(person.end(&mut scene), ConfirmResult::Refused);
    assert_eq!(person.why(), ConfirmEnd::Refused);
    // And after it. "Try again" leads to the same computer.
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    let code = person.code(&mut scene, &two.home);
    person.says(&mut scene, &code, true);
    scene.sees(&two.home, |log| log.contains(&Seen::CodesMatch(true)));
    two.home.decides(false);
    person.until_it(&mut scene, |person| person.ends() == 2);
    assert_eq!(person.why(), ConfirmEnd::NotAdded);
    assert!(!is_paired(&scene));
    assert_eq!(person.unfinished(), []);
}

#[test]
fn a_computer_that_takes_no_phones_says_so() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    scene.phone.finds(&two.home);
    (two.home).adds_only_apps(scene.phone.key(), &two.studio, "studio");
    person.wants(&mut scene, &two.key());
    assert_eq!(person.end(&mut scene), ConfirmResult::PhonesNotAccepted);
    assert_eq!(person.why(), ConfirmEnd::PhonesNotAccepted);
}

#[test]
fn a_connection_that_is_lost_before_the_yes_leaves_nothing_behind() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    person.code(&mut scene, &two.home);
    two.home.hangs_up_on_comparing();
    assert_eq!(person.end(&mut scene), ConfirmResult::NoConnection);
    assert_eq!(person.why(), ConfirmEnd::NoConnection);
    assert_eq!(scene.phone.store.unanswered_pairings().unwrap(), []);
}

/// The computer has added the phone, and nobody hears it. The phone never says that it wasn't paired, and finds out by asking.
#[test]
fn an_answer_that_is_lost_is_asked_for_also_after_a_start() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    two.begins(&scene);
    two.home.loses_the_answer(true);
    person.wants(&mut scene, &two.key());
    let code = person.code(&mut scene, &two.home);
    person.says(&mut scene, &code, true);
    two.home.confirms(&code);
    assert_eq!(person.end(&mut scene), ConfirmResult::NoAnswer);
    assert_eq!(person.why(), ConfirmEnd::NoAnswer);
    assert!(!is_paired(&scene));
    assert_eq!(person.unfinished()[0].name, "home-pc");

    drop(person);
    scene.starts_again();
    let mut person = Person::knows_the_account(&mut scene);
    assert_eq!(person.unfinished()[0].computer, two.key());
    // Nothing goes on by itself.
    assert_eq!(person.page(), Page::NoComputer { after_all: false });
    let looked = person.looks_again(&mut scene, &two.key());
    assert_eq!(looked, Looked::Paired);
    assert_eq!(person.membership.computers[0].key, two.key());
    assert!(matches!(person.page(), Page::Pairing { .. }));
    assert_eq!(person.unfinished(), []);
}

#[test]
fn a_computer_that_has_said_no_after_all_says_it_when_its_asked() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    two.begins(&scene);
    two.home.loses_the_answer(true);
    person.wants(&mut scene, &two.key());
    let code = person.code(&mut scene, &two.home);
    person.says(&mut scene, &code, true);
    scene.sees(&two.home, |log| log.contains(&Seen::CodesMatch(true)));
    two.home.decides(false);
    assert_eq!(person.end(&mut scene), ConfirmResult::NoAnswer);
    let looked = person.looks_again(&mut scene, &two.key());
    assert_eq!(looked, Looked::NotAdded);
    assert_eq!(person.why(), ConfirmEnd::NotAdded);
    assert_eq!(person.unfinished(), []);
    assert!(!is_paired(&scene));
    // Now there's nothing left to ask with.
    let looks = |number| Order::Joining(Action::LookAgain(number, two.key()));
    let number = person_number(&person);
    scene.order(looks(number));
    person.until_it(&mut scene, |person| {
        let last = person.heard.last();
        let nothing = Report::Joining(Event::LookedAgain(number, Looked::NothingLeft));
        last == Some(&nothing)
    });
}

/// The number of the last pairing that was ordered.
fn person_number(person: &Person) -> PairingId {
    let numbers = person
        .orders
        .iter()
        .rev()
        .filter_map(|action| match action {
            Action::Confirm { pairing, .. } | Action::LookAgain(pairing, _) => Some(*pairing),
            _ => None,
        });
    numbers.into_iter().next().expect("there was one")
}

/// A yes that names another computer than the one that has shaken hands isn't believed. But it's no "no" either.
#[test]
fn a_grant_for_another_key_pairs_nobody() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    two.begins(&scene);
    two.home.answers_for_another();
    person.wants(&mut scene, &two.key());
    let code = person.code(&mut scene, &two.home);
    person.says(&mut scene, &code, true);
    two.home.confirms(&code);
    assert_eq!(person.end(&mut scene), ConfirmResult::NoAnswer);
    assert!(!is_paired(&scene));
}

#[test]
fn stopping_ends_it_once_and_the_next_one_can_begin() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    person.code(&mut scene, &two.home);
    person.does(&mut scene, Event::Close);
    // At once, while the first one is still ending.
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    let code = person.code(&mut scene, &two.home);
    assert_eq!(person.ends(), 1);
    person.says(&mut scene, &code, true);
    // After the person's word, "Cancel" only ends the waiting.
    scene.sees(&two.home, |log| log.contains(&Seen::CodesMatch(true)));
    person.does(&mut scene, Event::Stop);
    assert_eq!(person.why(), ConfirmEnd::Stopped);
    person.until_it(&mut scene, |person| person.ends() == 2);
    assert_eq!(person.why(), ConfirmEnd::Stopped);
    assert_eq!(person.unfinished().len(), 1);
}

/// Nobody has begun at the other computer. The phone tries for two minutes and says then what to do.
#[test]
fn a_computer_that_doesnt_know_of_it_never_answers() {
    let mut scene = Scene::still();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    scene.phone.finds(&two.home);
    person.wants(&mut scene, &two.key());
    person.waits(&mut scene, 60);
    assert!(matches!(person.page(), Page::Confirming { .. }));
    // The other computer has begun meanwhile.
    two.begins(&scene);
    person.waits(&mut scene, 10);
    let code = person.code(&mut scene, &two.home);
    person.does(&mut scene, Event::Close);
    drop(code);

    person.wants(&mut scene, &two.key());
    person.waits(&mut scene, 125);
    assert_eq!(person.end(&mut scene), ConfirmResult::Expired);
    assert_eq!(person.why(), ConfirmEnd::NoConnection);
}

/// Android needs longer than the library waits. The code comes all the same.
#[test]
fn a_proof_that_never_comes_holds_nothing_up() {
    let mut scene = Scene::still();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    person.android = Android::IsSlow;
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    person.until_it(&mut scene, |person| !person.keys.is_empty());
    let ready = ConfirmPhase::GettingReady;
    assert!(matches!(person.page(), Page::Confirming { phase, .. } if phase == ready));
    person.waits(&mut scene, 16);
    let code = person.code(&mut scene, &two.home);
    assert!(two.home.confirms(&code));
    person.says(&mut scene, &code, true);
    assert_eq!(person.end(&mut scene), ConfirmResult::Paired);
}

#[test]
fn a_computer_without_an_address_is_reached_over_the_relay() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    scene.service.lists(&[
        Device::new(two.home.key(), "home-pc").on_relay(),
        Device::new(two.studio.key(), "studio"),
    ]);
    scene.service.relays_to(&two.home);
    let mut person = Person::knows_the_account(&mut scene);
    two.home.adds(scene.phone.key(), &two.studio, "studio");
    person.wants(&mut scene, &two.key());
    let code = person.code(&mut scene, &two.home);
    assert!(two.home.confirms(&code));
    person.says(&mut scene, &code, true);
    assert_eq!(person.end(&mut scene), ConfirmResult::Paired);
    let way = ServiceSeen::OnRelay(two.home.key());
    assert!(scene.service.log().contains(&way));
}

/// The list says whom the phone dials, and nothing else does.
#[test]
fn a_computer_that_left_the_account_isnt_dialled() {
    let mut scene = Scene::real();
    let two = Two::of(&scene);
    let mut person = Person::knows_the_account(&mut scene);
    two.begins(&scene);
    person.wants(&mut scene, &two.key());
    person.does(&mut scene, Event::Stop);
    person.until_it(&mut scene, |person| person.ends() == 1);
    scene.service.removes(two.home.key());
    person.until_it(&mut scene, |person| person.account.len() == 1);
    let knocks = two.home.log().len();
    person.wants(&mut scene, &two.key());
    person.until_it(&mut scene, |person| person.ends() == 2);
    assert_eq!(person.why(), ConfirmEnd::Failed);
    assert_eq!(two.home.log().len(), knocks);
}

// The computers of the account

fn names(person: &Person) -> Vec<(&str, bool)> {
    let computers = person.account.iter();
    computers
        .map(|its| (its.name.as_str(), its.is_online))
        .collect()
}

#[test]
fn the_computers_of_the_account_are_told_when_something_is_different() {
    let mut scene = Scene::still();
    let mut person = Person::new(&mut scene);
    let hears = |scene: &mut Scene, person: &mut Person| {
        scene.pass(Duration::from_secs(1));
        let before = person.heard_times(|its| matches!(its, Report::AccountComputers(_)));
        for report in scene.all() {
            person.takes(scene, report);
        }
        person.heard_times(|its| matches!(its, Report::AccountComputers(_))) - before
    };
    // Only this phone is there.
    assert_eq!(hears(&mut scene, &mut person), 1);
    assert_eq!(names(&person), []);

    let (home, studio) = (scene.computer(), scene.computer());
    let phone = scene.computer();
    let mut other_phone = Device::new(phone.key(), "A tablet");
    other_phone.platform = "android";
    let listed = Device::new(home.key(), "home-pc");
    scene.service.lists(&[
        Device::new(studio.key(), "Studio").offline(),
        listed.clone(),
        other_phone,
    ]);
    assert_eq!(hears(&mut scene, &mut person), 1);
    assert_eq!(names(&person), [("home-pc", true), ("Studio", false)]);

    // An address isn't something that the page shows.
    scene.service.changes(listed.at("192.168.1.9:8443"));
    assert_eq!(hears(&mut scene, &mut person), 0);
    // It renames itself, with a sign that turns the text around it.
    scene
        .service
        .changes(Device::new(home.key(), "\u{202E}kitchen"));
    assert_eq!(hears(&mut scene, &mut person), 1);
    assert_eq!(names(&person), [("kitchen", true), ("Studio", false)]);
    scene.service.changes(Device::new(home.key(), "\u{200B} "));
    assert_eq!(hears(&mut scene, &mut person), 1);
    assert_eq!(names(&person)[1], ("Unnamed computer", true));
    scene.service.changes(Device::new(home.key(), "a"));
    scene
        .service
        .changes(Device::new(home.key(), "a").offline());
    assert_eq!(hears(&mut scene, &mut person), 2);
    assert_eq!(names(&person), [("a", false), ("Studio", false)]);

    // It's paired, and removed from the phone again.
    let key = scene.phone.pairs(&home);
    scene.order(Order::MembersChanged);
    assert_eq!(hears(&mut scene, &mut person), 1);
    assert_eq!(names(&person), [("Studio", false)]);
    let words = phone_store::sort(Vec::new()).0;
    let peer = phone_store::public_key(&key).unwrap();
    scene.phone.store.unpair(peer, &words).unwrap();
    scene.order(Order::MembersChanged);
    assert_eq!(hears(&mut scene, &mut person), 1);
    assert_eq!(person.account.len(), 2);

    scene.service.removes(home.key());
    assert_eq!(hears(&mut scene, &mut person), 1);
    assert_eq!(names(&person), [("Studio", false)]);
}
