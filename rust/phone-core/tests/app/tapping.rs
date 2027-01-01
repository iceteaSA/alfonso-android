//! The phone's second key, which signs everyday permissions after a tap: how one finger introduces it, how each computer hears of it, and
//! that it goes with the first one.

use phone_core::phone_approval::phone_signed::PublicKey;
use phone_core::phone_approval::{By, Ending, Line, Offer, SignedLine, State};
use phone_core::{Answer, Kind, Note, OnLeaving, OpenPage, SigningNote};
use serde_json::Value;

use crate::changing::Manner;
use crate::guards::{Given, decode, digest, is_a_statement};
use crate::support::{MINUTE, SECOND, cases};
use crate::truth::{At, key_of};
use crate::world::World;

const LOOK: &str = "callosum.tap_key_status";
const REGISTER: &str = "callosum.tap_key_register";
const REGISTER_THE_FIRST: &str = "callosum.consent_key_register";
const ANSWER: &str = "consent.answer";

impl World {
    /// Looks at everything that the second key was asked to sign since the last look. Once it's the statement that names it. Everything
    /// else is one record whose card is on the screen.
    pub fn looks_at_what_was_tapped(&mut self) {
        for (key, bytes) in std::mem::take(&mut self.screens.tapped) {
            assert!(self.truth.guards.is_everyday);
            let says: Value = serde_json::from_slice(&bytes).unwrap_or_default();
            let shown = &mut self.truth.guards.have_shown_themselves;
            if is_a_statement(&bytes) {
                assert_eq!(decode(&says["tap_public_key_b64url"]), key);
                assert!(shown.insert(digest(&key)), "once is enough");
                continue;
            }
            assert!(shown.contains(&digest(&key)), "it signs that first");
            assert!(self.front, "nobody has its card on the screen");
            let record = says["record_digest"].as_str().expect("it's one record");
            let needs_the_finger = &self.truth.guards.need_the_finger;
            assert!(
                !needs_the_finger.contains(record),
                "it isn't an everyday one"
            );
            let Some(OpenPage::Approval(card)) = &self.person.open else {
                panic!("no card is open")
            };
            let at = (0..self.computers.len()).find(|at| key_of(*at) == card.computer.as_str());
            let card = (at.expect("it's of this world"), card.id.to_string());
            self.truth.guards.tap_keys.insert(digest(&key));
            self.truth.guards.given.push(Given {
                key,
                card,
                bytes,
                at: self.now(),
                run: self.truth.guards.run,
                is_dead: None,
            });
        }
    }

    fn files_a_lasting_one(&mut self, at: At, is_everyday: bool) -> String {
        self.truth.guards.real = self.real();
        let fonsos = self.truth.fonsos.iter();
        let fonso = fonsos
            .filter(|(_, its)| its.at == at)
            .map(|(id, _)| id.clone());
        let fonso = fonso.min().unwrap_or_else(|| self.truth.hire(at));
        let id = self.truth.file_a_lasting_one(at, &fonso, is_everyday);
        self.tell_truth();
        id
    }

    /// Such a card is there and open, and the person has had time to read it.
    pub(super) fn opens_everyday(&mut self, at: At) -> String {
        self.opens_a_lasting_one(at, true)
    }

    fn opens_a_lasting_one(&mut self, at: At, is_everyday: bool) -> String {
        let id = self.files_a_lasting_one(at, is_everyday);
        self.run(SECOND);
        self.open_approval(at, &id);
        self.run(5 * SECOND);
        id
    }

    fn always(&self) -> Offer {
        let offers = &self.approval().options;
        let its = offers.iter().find(|offer| offer.id == "always");
        its.unwrap_or_else(|| panic!("{:?}", self.approval()))
            .clone()
    }

    fn taps_always(&mut self) {
        self.tap_option("always");
        self.settle();
    }

    fn was_allowed_here(&self, id: &str) -> bool {
        let State::Settled(settled) = &self.approval().state else {
            return false;
        };
        assert_eq!(self.truth.asked.count(ANSWER, "elicitationId", id), 1);
        settled.by == By::ThisPhone && matches!(settled.how, Ending::Allowed(_))
    }

    fn registered(&self) -> Vec<At> {
        let calls = self.truth.guards.calls.iter();
        let its = calls.filter(|(_, called)| *called == REGISTER);
        its.map(|(at, _)| *at).collect()
    }

    fn looks(&self) -> u32 {
        self.tally.looks.get(LOOK).copied().unwrap_or_default()
    }

    fn knows_it(&self, at: At) -> bool {
        self.truth
            .guards
            .all
            .get(&at)
            .is_some_and(|guard| guard.tap.is_some())
    }

    /// One finger, and the second key is there from then on.
    fn introduces(&mut self, at: At) {
        let id = self.opens_everyday(at);
        assert!(self.always().then_a_tap_is_enough);
        self.taps_always();
        self.gives_the_finger();
        self.run(3 * SECOND);
        assert!(self.was_allowed_here(&id), "{:?}", self.approval());
    }

    fn nothing_was_allowed(&self, id: &str, line: Line) {
        let page = self.approval();
        assert_eq!(
            (&page.state, &page.line),
            (&State::Open { without: None }, &Some(line))
        );
        assert_eq!(self.truth.asked.count(ANSWER, "elicitationId", id), 0);
    }
}

/// So many computers on which a tap is enough for everyday permissions.
fn everyday(count: usize) -> World {
    let mut world = World::new(count, 1);
    world.truth.guards.is_everyday = true;
    world.open();
    world.run(5 * SECOND);
    world
}

fn not_set_up() -> Line {
    Line::Signed(SignedLine::TapNotSetUp)
}

/// The whole way: nothing happens before a card needs it, one finger gives the first yes, and the next ones take only a tap, on every
/// computer.
#[test]
fn one_finger_and_then_only_taps() {
    let mut world = everyday(2);
    assert_eq!((world.looks(), world.screens.tap_keys.len()), (0, 0));
    let id = world.opens_everyday(0);
    assert_eq!(world.screens.tap_keys.len(), 1, "Android has made it");
    // It has signed its statement before anybody was asked for anything, so the finger waits for nothing more.
    assert_eq!(world.truth.guards.have_shown_themselves.len(), 1);
    assert!(world.screens.prompts.is_empty());
    let offer = world.always();
    assert!(offer.needs_check && offer.then_a_tap_is_enough && offer.is_ready);
    assert_eq!(
        world.registered(),
        [] as [At; 0],
        "nobody has introduced it"
    );
    world.taps_always();
    assert_eq!(world.screens.prompts.len(), 1);
    world.gives_the_finger();
    world.run(3 * SECOND);
    assert!(world.was_allowed_here(&id), "{:?}", world.approval());
    assert!(world.screens.prompts.is_empty());
    // The other computer has got the same four things by itself.
    let mut registered = world.registered();
    registered.sort_unstable();
    assert_eq!(registered, [0, 1]);
    assert_eq!(
        world.truth.guards.at(0).tap.clone(),
        world.truth.guards.at(1).tap.clone()
    );

    for at in [1, 0] {
        let id = world.opens_everyday(at);
        let offer = world.always();
        assert!(!offer.needs_check && !offer.then_a_tap_is_enough);
        world.taps_always();
        assert!(world.screens.prompts.is_empty(), "nobody is asked");
        world.run(2 * SECOND);
        assert!(world.was_allowed_here(&id), "{:?}", world.approval());
    }
    assert_eq!(world.registered().len(), 2, "once is enough");
}

/// The app starts again, and a computer comes that has lost the key or was paired later: it gets it without another finger.
#[test]
fn the_next_start_brings_it_where_it_is_missing() {
    let mut world = everyday(2);
    world.introduces(0);
    world.truth.guards.at(1).tap = None;
    world.end_core();
    world.open();
    world.run(10 * SECOND);
    assert_eq!(world.registered().last(), Some(&1));
    assert_eq!(world.registered().len(), 3);
    let id = world.opens_everyday(1);
    world.taps_always();
    world.run(2 * SECOND);
    assert!(world.was_allowed_here(&id));
    assert_eq!(world.screens.tap_keys.len(), 1);
}

/// To send email to an address needs the finger, and this computer says that a tap is enough for it. The phone goes by what it reads in the
/// permission. So it asks for the finger, no computer is asked about a second key, and Android never makes one.
#[test]
fn a_computer_that_says_tap_beside_something_else_changes_nothing() {
    let mut world = World::new(2, 1);
    world.open();
    world.run(5 * SECOND);
    let id = world.opens_a_lasting_one(0, false);
    let offer = world.always();
    assert!(offer.needs_check && !offer.then_a_tap_is_enough);
    world.taps_always();
    world.gives_the_finger();
    world.run(3 * SECOND);
    assert!(world.was_allowed_here(&id));
    assert_eq!((world.looks(), world.registered()), (0, Vec::new()));
    assert!(world.screens.tap_keys.is_empty());
    world.command(Kind::Leave(OnLeaving::Ask));
    world.settle();
    world.remove_phone();
    world.run(MINUTE);
    let deleted = world.screens.deleted.iter();
    assert_eq!(deleted.filter(|name| name.starts_with("tap-")).count(), 0);
}

/// The same after everyday permissions have led to a second key that this computer knows.
#[test]
fn a_known_second_key_signs_nothing_that_needs_the_finger() {
    let mut world = everyday(1);
    world.introduces(0);
    let id = world.opens_a_lasting_one(0, false);
    let offer = world.always();
    assert!(offer.needs_check && !offer.then_a_tap_is_enough);
    world.taps_always();
    assert_eq!(world.screens.prompts.len(), 1);
    world.gives_the_finger();
    world.run(2 * SECOND);
    assert!(world.was_allowed_here(&id));
}

/// Nothing was allowed. In this session the first key signs there, and the next one brings the second once more, without a finger.
#[test]
fn a_computer_that_refuses_it_costs_a_second_finger_once() {
    let mut world = everyday(1);
    world.truth.guards.at(0).refuses_the_second = Some(("attestation_refused", Some("revoked")));
    let id = world.opens_everyday(0);
    world.taps_always();
    world.gives_the_finger();
    world.run(3 * SECOND);
    world.nothing_was_allowed(&id, not_set_up());
    let note = Note::Signing(SigningNote::SecondKeyRefused {
        computer: key_of(0).into(),
        code: "attestation_refused".into(),
        reason: Some("revoked".into()),
    });
    assert!(world.notes.lock().unwrap().contains(&note));
    let offer = world.always();
    assert!(offer.needs_check && !offer.then_a_tap_is_enough);
    world.taps_always();
    world.gives_the_finger();
    world.run(3 * SECOND);
    assert!(world.was_allowed_here(&id));
    assert_eq!(world.registered(), [0], "not in a loop");

    world.truth.guards.at(0).refuses_the_second = None;
    world.break_session(0, 0);
    world.run(10 * SECOND);
    assert!(world.knows_it(0));
    let id = world.opens_everyday(0);
    world.taps_always();
    assert!(world.screens.prompts.is_empty());
    world.run(2 * SECOND);
    assert!(world.was_allowed_here(&id));
}

/// An older computer doesn't know the question, so Android makes no key for it, and everything is as before.
#[test]
fn an_older_computer_leads_to_no_second_key() {
    let mut world = everyday(1);
    world.truth.guards.at(0).knows_no_second = true;
    let id = world.opens_everyday(0);
    assert!(world.always().needs_check && !world.always().then_a_tap_is_enough);
    assert!(world.screens.tap_keys.is_empty());
    world.taps_always();
    world.gives_the_finger();
    world.run(3 * SECOND);
    assert!(world.was_allowed_here(&id));
    assert_eq!((world.looks(), world.registered()), (1, Vec::new()));
}

/// The computer says nothing for ten seconds. The yes is over, and what comes later is good for the next one.
#[test]
fn a_computer_that_is_too_slow_allows_nothing() {
    let mut world = everyday(1);
    let id = world.opens_everyday(0);
    world.taps_always();
    world.manners.insert(0, Manner::Slow(15 * SECOND));
    world.gives_the_finger();
    world.run(9 * SECOND);
    assert!(matches!(world.approval().state, State::Signing { .. }));
    world.run(2 * SECOND);
    world.nothing_was_allowed(&id, not_set_up());
    world.manners.remove(&0);
    world.run(10 * SECOND);
    assert!(world.knows_it(0) && !world.always().needs_check);
    world.taps_always();
    world.run(2 * SECOND);
    assert!(world.was_allowed_here(&id));
}

/// Android's prompt has taken the app out of the front, and brings it back late. Nothing is signed before its card is there again.
#[test]
fn it_signs_only_when_the_app_is_in_front_again() {
    let mut world = everyday(1);
    let id = world.opens_everyday(0);
    world.taps_always();
    world.go_back();
    world.run(SECOND);
    world.gives_the_finger();
    world.run(4 * SECOND);
    assert!(world.knows_it(0), "the sessions have stayed");
    assert!(matches!(world.approval().state, State::Signing { .. }));
    // Who is asked while the app is away is looked at by the world.
    world.go_front();
    world.run(2 * SECOND);
    assert!(world.was_allowed_here(&id), "{:?}", world.approval());
}

/// The computer refuses the key while the app is away. The yes is over with that, and so nothing holds the connections any more: the
/// world looks after each step whether they're closed soon.
#[test]
fn a_refusal_in_the_back_lets_the_computers_go() {
    let mut world = everyday(1);
    world.truth.guards.at(0).refuses_the_second = Some(("attestation_refused", Some("revoked")));
    let id = world.opens_everyday(0);
    world.taps_always();
    world.go_back();
    // Everything else that would wake the core soon after the app has left is over by then.
    world.run(40 * SECOND);
    world.gives_the_finger();
    world.run(MINUTE);
    assert_eq!(world.registered(), [0]);
    world.go_front();
    world.run(10 * SECOND);
    world.nothing_was_allowed(&id, not_set_up());
}

/// It never comes back in time. Then the computers go, as they do after every check.
#[test]
fn an_app_that_stays_away_signs_nothing() {
    let mut world = everyday(1);
    let id = world.opens_everyday(0);
    world.taps_always();
    world.go_back();
    world.run(SECOND);
    world.gives_the_finger();
    world.run(2 * MINUTE);
    world.go_front();
    world.run(10 * SECOND);
    assert_eq!(world.truth.asked.count(ANSWER, "elicitationId", &id), 0);
    assert!(!world.always().needs_check, "the finger wasn't for nothing");
}

#[test]
fn a_locked_phone_ends_a_yes_that_waits() {
    for slow in [0, 5 * SECOND] {
        let mut world = everyday(1);
        let id = world.opens_everyday(0);
        world.taps_always();
        world.manners.insert(0, Manner::Slow(5 * SECOND));
        world.gives_the_finger();
        if slow > 0 {
            world.go_back();
        }
        world.run(slow + SECOND);
        world.lock();
        world.settle();
        world.nothing_was_allowed(&id, Line::NothingApproved);
        world.go_front();
        world.run(20 * SECOND);
        assert_eq!(world.truth.asked.count(ANSWER, "elicitationId", &id), 0);
    }
}

/// The person's switch on the computer has changed, and the card doesn't say so yet.
#[test]
fn a_tap_that_the_computer_does_not_take_allows_nothing() {
    let mut world = everyday(1);
    world.introduces(0);
    let id = world.opens_everyday(0);
    world.truth.guards.at(0).wants_the_check = true;
    world.taps_always();
    world.run(2 * SECOND);
    world.nothing_was_allowed(&id, Line::NothingApproved);
    assert!(world.always().needs_check);
    world.taps_always();
    world.gives_the_finger();
    world.run(2 * SECOND);
    assert!(world.was_allowed_here(&id));
}

/// The key is gone for good. The same press asks for a finger, and the next everyday yes introduces another key.
#[test]
fn a_key_that_android_has_lost_is_made_anew() {
    let mut world = everyday(1);
    world.introduces(0);
    let old = world.truth.guards.at(0).tap.clone();
    world.screens.tap_keys.clear();
    let id = world.opens_everyday(0);
    world.taps_always();
    assert_eq!(world.screens.prompts.len(), 1, "the finger instead");
    world.gives_the_finger();
    world.run(3 * SECOND);
    assert!(world.was_allowed_here(&id));
    world.introduces(0);
    assert_ne!(world.truth.guards.at(0).tap, old);
}

/// Android can't make one. Everything is as before, and the next card tries it once more.
#[test]
fn a_key_that_cannot_be_made_changes_nothing() {
    let mut world = everyday(1);
    world.screens.instead_of_a_tap = Some(Answer::Failed);
    let id = world.opens_everyday(0);
    assert!(world.always().needs_check && !world.always().then_a_tap_is_enough);
    world.taps_always();
    world.gives_the_finger();
    world.run(3 * SECOND);
    assert!(world.was_allowed_here(&id));
    world.screens.instead_of_a_tap = None;
    world.introduces(0);
}

/// Android has made the key, and it can't sign its statement, or somebody else has signed it. No computer would take it, so no card hears of
/// it: the first key signs as today, and the next card has another one made.
#[test]
fn a_key_that_cannot_sign_its_statement_is_not_offered() {
    for instead in [Answer::Failed, Answer::Gone, Answer::Signed(vec![1, 2, 3])] {
        let mut world = everyday(1);
        world.screens.instead_of_a_statement = Some(instead.clone());
        let id = world.opens_everyday(0);
        assert_eq!(world.screens.tap_keys.len(), 1, "it's there");
        assert!(world.always().needs_check && !world.always().then_a_tap_is_enough);
        world.taps_always();
        world.gives_the_finger();
        world.run(3 * SECOND);
        assert!(world.was_allowed_here(&id), "{instead:?}");
        assert_eq!(world.registered(), [] as [At; 0]);
        world.screens.instead_of_a_statement = None;
        world.introduces(0);
    }
}

/// The computer has lost the first key since the phone has looked. It gets that one first, and then the second.
#[test]
fn a_computer_without_the_first_key_gets_both() {
    let mut world = everyday(2);
    world.introduces(0);
    world.end_core();
    world.open();
    world.run(10 * SECOND);
    let guard = world.truth.guards.at(1);
    (guard.key, guard.tap) = (None, None);
    let before = world.truth.guards.calls.len();
    world.meets_again(1);
    let calls = world.truth.guards.calls[before..].iter();
    let calls: Vec<&str> = calls
        .filter(|(at, _)| *at == 1)
        .map(|(_, called)| *called)
        .filter(|called| [REGISTER, REGISTER_THE_FIRST].contains(called))
        .collect();
    assert_eq!(calls, [REGISTER_THE_FIRST, REGISTER]);
    assert!(world.knows_it(1));
}

impl World {
    /// A new session with this computer.
    fn meets_again(&mut self, at: At) {
        self.break_session(at, 0);
        self.run(10 * SECOND);
    }
}

/// The first key is gone, for example because the person has taken the screen lock away. The second one goes with it at once.
#[test]
fn it_goes_with_the_first_key() {
    let mut world = everyday(1);
    world.introduces(0);
    let tap = world.screens.tap_keys.first().cloned().unwrap();
    world.opens_everyday(0);
    world.truth.guards.at(0).wants_the_check = true;
    world.taps_always();
    world.run(2 * SECOND);
    world.taps_always();
    world.screens.approval_keys.clear();
    world.answers_a_prompt(Answer::Gone);
    world.run(5 * SECOND);
    assert!(world.screens.deleted.contains(&tap));
    assert!(world.screens.tap_keys.is_empty());

    // Another first key that is there at the next start hasn't introduced it either.
    world.truth.guards.at(0).wants_the_check = false;
    world.introduces(0);
    world.end_core();
    world.screens.approval_keys.clear();
    world.screens.deleted.clear();
    world.open();
    world.run(10 * SECOND);
    assert!(world.screens.deleted.contains(&tap));
    // Nobody has a tap for nothing: the next finger introduces a new one.
    world.introduces(0);
}

/// Signing out deletes it, also when nobody has ever introduced it.
#[test]
fn signing_out_deletes_it() {
    for is_introduced in [true, false] {
        let mut world = everyday(1);
        if is_introduced {
            world.introduces(0);
        } else {
            world.opens_everyday(0);
        }
        let tap = world.screens.tap_keys.first().cloned().expect("it's there");
        assert!(tap.starts_with("tap-"));
        world.command(Kind::Leave(OnLeaving::Ask));
        world.settle();
        world.remove_phone();
        world.run(MINUTE);
        assert!(
            world.screens.deleted.contains(&tap),
            "{:?}",
            world.screens.deleted
        );
        assert!(world.screens.tap_keys.is_empty());
    }
}

/// Without the lock of the screen there's no first key, and so no second one.
#[test]
fn it_goes_when_there_is_no_screen_lock() {
    let mut world = everyday(1);
    world.introduces(0);
    world.end_core();
    world.screens.approval_keys.clear();
    world.screens.has_no_lock = true;
    world.open();
    world.run(10 * SECOND);
    assert!(world.screens.tap_keys.is_empty());
    let id = world.opens_everyday(0);
    world.tap_option("always");
    world.run(5 * SECOND);
    assert_eq!(world.truth.asked.count(ANSWER, "elicitationId", &id), 0);
}

/// Anything happens, in any order. What the second key may sign and what a computer may get is looked at by the world and by its guards at
/// every single step. In the end everything is well, and one finger at most is needed.
#[test]
fn whatever_happens_one_finger_is_enough_in_the_end() {
    cases(
        "whatever_happens_one_finger_is_enough_in_the_end",
        120,
        |case| {
            let count = 1 + (case % 2) as usize;
            let mut world = World::new(count, case);
            world.truth.guards.is_everyday = true;
            world.open();
            world.run(2 * SECOND);
            for _ in 0..60 {
                something(&mut world);
                traces(&world);
                let span = world
                    .random
                    .one_of(&[0, 200, SECOND, 3 * SECOND, 12 * SECOND]);
                world.run(span);
            }
            gets_well(&mut world);
        },
    );
}

fn something(world: &mut World) {
    let at = world.random.below(world.computers.len());
    if !world.screens.prompts.is_empty() && !world.random.once_in(3) {
        return match world.random.below(8) {
            0 => world.answers_a_prompt(Answer::Cancelled),
            1 => {
                world.screens.approval_keys.clear();
                world.answers_a_prompt(Answer::Gone);
            }
            _ => world.gives_the_finger(),
        };
    }
    let what = world.random.below(16);
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        println!("{} does {what} at {at}", world.now());
    }
    match what {
        0 | 1 => {
            let is_everyday = !world.random.once_in(4);
            let id = world.files_a_lasting_one(at, is_everyday);
            world.open_approval(at, &id);
        }
        2..=6 => {
            let is_there = world.person_is_on(phone_core::View::Approval)
                && matches!(world.approval().state, State::Open { .. })
                && world
                    .approval()
                    .options
                    .iter()
                    .any(|its| its.id == "always");
            if is_there && world.front {
                world.taps_always();
            }
        }
        7 => world.break_session(at, 0),
        8 => {
            world.end_core();
            world.go_front_unopened();
            world.open();
        }
        9 if world.front => world.go_back(),
        9 | 10 => world.go_front(),
        11 => world.lock(),
        12 => {
            let no = [
                ("tap_key_unavailable", None),
                ("attestation_refused", Some("revoked")),
            ];
            let no = world.random.one_of(&no);
            let guard = world.truth.guards.at(at);
            guard.refuses_the_second = match guard.refuses_the_second {
                None => Some(no),
                Some(_) => None,
            };
        }
        13 => {
            let slow = world.random.between(0, 12 * SECOND);
            match world.random.below(3) {
                0 => world.manners.insert(at, Manner::Slow(slow)),
                1 => world.manners.insert(at, Manner::LosesTheAnswer),
                _ => world.manners.remove(&at),
            };
        }
        14 => match world.random.below(4) {
            0 => world.screens.tap_keys.clear(),
            1 => world.screens.instead_of_a_tap = Some(Answer::Failed),
            2 => world.screens.instead_of_a_statement = Some(Answer::Failed),
            _ => {
                world.screens.instead_of_a_tap = None;
                world.screens.instead_of_a_statement = None;
            }
        },
        _ => {
            let guard = world.truth.guards.at(at);
            match guard.wants_the_check {
                true => guard.wants_the_check = false,
                false if guard.key.is_some() => (guard.key, guard.tap) = (None, None),
                false => guard.wants_the_check = true,
            }
        }
    }
}

/// What has happened up to here, when a single case is repeated.
fn traces(world: &World) {
    if std::env::var_os("PHONE_CORE_CASE").is_none() {
        return;
    }
    let page = world.screens.approval.as_ref().map(|(_, page)| {
        let always = page.options.iter().find(|its| its.id == "always");
        let pale = always.map(|its| (its.is_ready, its.needs_check, its.pale.clone()));
        format!("{} {:?} {:?} {pale:?}", page.id, page.state, page.line)
    });
    let calls = &world.truth.guards.calls;
    let last = &calls[calls.len().saturating_sub(4)..];
    println!(
        "{} front {} prompts {} first {:?} second {:?} calls {} {last:?} page {page:?}",
        world.now(),
        world.front,
        world.screens.prompts.len(),
        world.screens.approval_keys,
        world.screens.tap_keys,
        calls.len(),
    );
}

fn gets_well(world: &mut World) {
    world.manners.clear();
    world.screens.instead_of_a_tap = None;
    world.screens.instead_of_a_statement = None;
    for guard in world.truth.guards.all.values_mut() {
        guard.refuses_the_second = None;
        guard.wants_the_check = false;
    }
    if !world.screens.prompts.is_empty() {
        world.answers_a_prompt(Answer::Cancelled);
    }
    world.end_core();
    world.go_front_unopened();
    world.open();
    world.run(30 * SECOND);
    traces(world);
    let mut fingers = 0;
    for at in 0..world.computers.len() {
        for _ in 0..2 {
            let id = world.opens_everyday(at);
            traces(world);
            world.taps_always();
            traces(world);
            if !world.screens.prompts.is_empty() {
                fingers += 1;
                world.gives_the_finger();
            }
            world.run(5 * SECOND);
            assert!(world.was_allowed_here(&id), "{:?}", world.approval());
        }
    }
    // One for a key that Android has lost without a word, which only the first tap finds out, and one for the introduction.
    assert!(fingers <= 2, "{fingers}");
    for at in 0..world.computers.len() {
        let tap = world.truth.guards.at(at).tap.clone().expect("each has it");
        assert!(PublicKey::new(&tap).is_some());
    }
}
