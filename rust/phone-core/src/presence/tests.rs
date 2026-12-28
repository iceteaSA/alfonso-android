//! The machine alone, and then together with `phone_changes` against computers that lose and refuse.

use std::collections::BTreeMap;

use phone_changes::{
    Action, Answer, ChangeId, Changes, ComputerId, Event, Found, HereHeard, Now, Order, Outcome,
    Owed, PersonIs, WhyNot,
};
use phone_views::Millis;
use phone_wire::{PERSON_HOLDS, person_is};

use super::{Number, Presence};
use crate::driver::SessionId;

const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;

fn chat(of: &str) -> PersonIs {
    PersonIs::InFront {
        chat_of: Some(of.to_owned()),
    }
}

const NO_CHAT: PersonIs = PersonIs::InFront { chat_of: None };

/// The machine, and a clock that only the test moves.
#[derive(Default)]
struct Desk {
    presence: Presence,
    now: Millis,
}

type Words = Vec<(Millis, Number, PersonIs)>;

impl Desk {
    /// Computer 1 has a session and knows that the person is on the home page.
    fn knows() -> Self {
        let mut desk = Self::default();
        desk.is(NO_CHAT);
        desk.listen(&[(1, 1)]);
        desk
    }

    fn says(&mut self, is_quiet: bool) -> Words {
        let due = self.presence.due(is_quiet, self.now);
        let (numbers, person) = due.unwrap_or_else(|| (Vec::new(), NO_CHAT));
        let words = numbers.iter();
        words
            .map(|number| (self.now, *number, person.clone()))
            .collect()
    }

    fn is(&mut self, person: PersonIs) -> Words {
        self.presence.person_is(person, self.now);
        self.says(false)
    }

    fn listen(&mut self, computers: &[(Number, u64)]) -> Words {
        let all = computers.iter();
        let all: Vec<_> = all
            .map(|(number, session)| (*number, SessionId(*session)))
            .collect();
        self.presence.listen(&all);
        self.says(false)
    }

    fn hears(&mut self, heard: HereHeard) -> Option<String> {
        self.presence.was_heard(1, heard, self.now)
    }

    /// Lets the time go on, and gives what is said meanwhile.
    fn wait(&mut self, span: Millis) -> Words {
        let end = self.now + span;
        let mut words = Vec::new();
        while let Some(at) = self.presence.wake_at().filter(|at| *at <= end) {
            assert!(at > self.now, "it wakes and has nothing to do");
            self.now = at;
            words.extend(self.says(true));
        }
        self.now = end;
        words
    }
}

#[test]
fn a_walk_through_three_chats_is_one_word() {
    let mut desk = Desk::knows();
    for name in ["ada", "bo", "cy"] {
        assert_eq!(desk.is(chat(name)), []);
        assert_eq!(desk.wait(200), []);
    }
    assert_eq!(desk.wait(299), []);
    assert_eq!(desk.wait(1), [(900, 1, chat("cy"))]);
    // Whoever is back before anybody was told has gone nowhere.
    desk.is(chat("ada"));
    desk.wait(499);
    desk.is(chat("cy"));
    assert_eq!(desk.wait(MINUTE), []);
}

#[test]
fn leaving_and_locking_go_at_once_and_only_in_front_is_said_again() {
    let mut desk = Desk::knows();
    // Also while a change of the chat still waits, which nobody has to hear any more.
    desk.is(chat("ada"));
    assert_eq!(desk.is(PersonIs::InBack), [(0, 1, PersonIs::InBack)]);
    assert_eq!(
        desk.presence.wake_at(),
        None,
        "nothing wakes a phone for it"
    );
    assert_eq!(desk.is(PersonIs::Locked), [(0, 1, PersonIs::Locked)]);
    assert_eq!(desk.wait(60 * MINUTE), []);

    desk.is(chat("ada"));
    let began = desk.now;
    let words = desk.wait(10 * MINUTE);
    let at: Vec<_> = words.iter().map(|(at, ..)| at - began).collect();
    assert_eq!(
        at,
        [500, 90_500, 180_500, 270_500, 360_500, 450_500, 540_500]
    );
    assert!(words.iter().all(|(.., person)| *person == chat("ada")));
    const { assert!(super::AGAIN + 15 * SECOND < PERSON_HOLDS) };
}

/// The word that the person has left can stand behind others in the queue after Android has stopped the app.
#[test]
fn what_only_the_time_brings_waits_until_everything_else_was_heard() {
    let mut desk = Desk::knows();
    desk.is(chat("ada"));
    desk.now += 60 * MINUTE;
    assert_eq!(desk.says(false), []);
    assert_eq!(desk.is(PersonIs::Locked), [(desk.now, 1, PersonIs::Locked)]);
    assert_eq!(desk.says(true), []);
}

#[test]
fn a_new_session_hears_it_at_once_and_so_does_a_service_that_comes_back() {
    let mut desk = Desk::default();
    desk.is(chat("ada"));
    assert_eq!(desk.presence.wake_at(), None, "nobody listens");
    // It doesn't wait for the half second either.
    assert_eq!(desk.listen(&[(1, 1)]), [(0, 1, chat("ada"))]);
    assert_eq!(desk.listen(&[(1, 1), (2, 2)]), [(0, 2, chat("ada"))]);
    assert_eq!(desk.listen(&[(1, 3), (2, 2)]), [(0, 1, chat("ada"))]);
    desk.listen(&[(2, 2)]);
    assert_eq!(desk.listen(&[(1, 3), (2, 2)]), [(0, 1, chat("ada"))]);
    assert_eq!(desk.wait(MINUTE), []);
    desk.is(PersonIs::InBack);
    desk.listen(&[(1, 4)]);
    assert_eq!(desk.presence.wake_at(), None);
}

#[test]
fn after_a_refusal_nothing_goes_there_any_more_in_this_session() {
    let mut desk = Desk::knows();
    let no = || HereHeard::Refused("presence_device_not_allowed".to_owned());
    let code = desk.hears(no());
    assert_eq!(code.as_deref(), Some("presence_device_not_allowed"));
    assert_eq!(desk.hears(no()), None, "the record has it once");
    assert_eq!(desk.is(PersonIs::InBack), []);
    desk.is(chat("ada"));
    assert_eq!(desk.wait(10 * MINUTE), []);
    // A service that goes and comes back is still the same session.
    desk.listen(&[]);
    assert_eq!(desk.listen(&[(1, 1)]), []);
    assert_eq!(desk.listen(&[(1, 2)]).len(), 1);
}

/// "In front" comes again by itself. Behind these two nothing would come, and the computer would go on with "in front" for two minutes.
#[test]
fn only_a_lost_in_the_back_or_locked_is_said_once_more_and_twice_at_most() {
    let mut desk = Desk::knows();
    desk.hears(HereHeard::Lost);
    assert_eq!(desk.wait(89 * SECOND), []);
    for person in [PersonIs::InBack, PersonIs::Locked] {
        desk.is(person.clone());
        for _ in 0..2 {
            desk.hears(HereHeard::Lost);
            let at = desk.now + 5 * SECOND;
            assert_eq!(desk.wait(MINUTE), [(at, 1, person.clone())]);
        }
        desk.hears(HereHeard::Lost);
        assert_eq!(desk.wait(60 * MINUTE), []);
    }
    // Nobody needs one that isn't true any more.
    desk.is(PersonIs::InBack);
    desk.hears(HereHeard::Lost);
    desk.wait(4_900);
    let at = desk.now + 500;
    desk.is(NO_CHAT);
    assert_eq!(desk.wait(MINUTE), [(at, 1, NO_CHAT)]);
    desk.is(PersonIs::InBack);
    desk.hears(HereHeard::Taken);
    assert_eq!(desk.wait(60 * MINUTE), []);
}

#[test]
fn what_was_told_last_stays_known_after_the_session() {
    let mut desk = Desk::knows();
    let told = |desk: &mut Desk| {
        let told = desk.presence.take_told()?.get(&1)?;
        Some((told.person.clone(), told.heard.clone()))
    };
    assert_eq!(told(&mut desk), Some((NO_CHAT, None)));
    assert_eq!(told(&mut desk), None, "nothing is new");
    desk.hears(HereHeard::Taken);
    assert_eq!(told(&mut desk), Some((NO_CHAT, Some(HereHeard::Taken))));
    desk.is(PersonIs::InBack);
    desk.listen(&[]);
    let lost = Some((PersonIs::InBack, Some(HereHeard::Lost)));
    assert_eq!(
        told(&mut desk),
        lost,
        "nobody says any more what became of it"
    );
    desk.presence.are_paired(&[]);
    assert_eq!(desk.presence.take_told().map(BTreeMap::len), Some(0));
}

// Together with `phone_changes`, and computers that lose and refuse

/// Random numbers that are the same in every run (SplitMix64).
struct Random(u64);

impl Random {
    fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % end
    }

    fn span(&mut self, longest: Millis) -> Millis {
        self.below(longest.unsigned_abs() + 1).cast_signed()
    }
}

/// A word, and which change of the person's place it's about. The later one has the larger number.
type Word = (u64, PersonIs);

enum Flight {
    Arrives(Number, Word),
    Ends(ChangeId, Outcome),
}

#[derive(Default)]
struct Computer {
    session: Option<SessionId>,
    offers: bool,
    refuses: bool,
    /// The library lets nothing go in this lane before that.
    is_free_at: Millis,
    /// The changes whose end the phone hasn't heard.
    out: Vec<ChangeId>,
    /// The newest word that the phone wants it to hear.
    newest: Option<Word>,
    /// The last word that it has heard, and when.
    heard: Option<(Word, Millis)>,
}

struct World {
    random: Random,
    now: Millis,
    presence: Presence,
    changes: Changes,
    person: Word,
    computers: BTreeMap<Number, Computer>,
    flights: Vec<(Millis, Flight)>,
    sessions: u64,
    /// Everything arrives and is answered.
    is_good: bool,
    log: Vec<String>,
}

impl World {
    fn new(seed: u64) -> Self {
        let now = Now {
            steady: 0,
            real: 0,
            lasting: 0,
        };
        Self {
            random: Random(seed),
            now: 0,
            presence: Presence::default(),
            changes: Changes::start(Found::default(), now).0,
            person: (0, PersonIs::InBack),
            computers: (1..=2)
                .map(|number| (number, Computer::default()))
                .collect(),
            flights: Vec::new(),
            sessions: 0,
            is_good: false,
            log: Vec::new(),
        }
    }

    fn computer(&mut self, number: Number) -> &mut Computer {
        self.computers.get_mut(&number).expect("there are two")
    }

    fn tell(&mut self, event: Event) {
        self.log.push(format!("{} {event:?}", self.now));
        let now = Now {
            steady: self.now,
            real: self.now,
            lasting: self.now,
        };
        for action in self.changes.handle(event, now) {
            match action {
                Action::Send {
                    change,
                    computer,
                    order,
                    call,
                    time,
                    ..
                } => {
                    assert_eq!(order, Order::WHERE_THE_PERSON_IS);
                    self.goes_out(change, computer.0, &call.params, time);
                }
                Action::HereHeard(computer, heard) => {
                    self.presence.was_heard(computer.0, heard, self.now);
                }
                other => panic!("nothing else is said here: {other:?}"),
            }
        }
    }

    /// As the client library does it: in this lane, one goes only when the one before has really ended.
    fn goes_out(&mut self, change: ChangeId, number: Number, params: &str, time: Millis) {
        let now = self.now;
        let chance = if self.is_good {
            0
        } else {
            self.random.below(8)
        };
        let (way, back) = (self.random.span(SECOND), self.random.span(SECOND));
        let late = self.random.span(2 * MINUTE);
        let computer = self.computer(number);
        let word = computer.newest.clone().expect("the phone has said it");
        assert_eq!(person_is(&word.1), params, "it isn't the newest");
        assert!(computer.session.is_some(), "nobody is there");
        assert!(computer.out.is_empty(), "two at the same time");
        computer.out.push(change);
        let wait = (computer.is_free_at - now).max(0);
        let no = Outcome::DidNotRun(WhyNot::NotReady);
        if wait >= time || chance == 1 {
            let at = now + wait.min(time);
            return self.flights.push((at, Flight::Ends(change, no)));
        }
        let arrives = now + wait + way;
        let answer = match computer.refuses {
            true => Answer::Refused {
                code: "invalid_params".into(),
                detail: None,
                message: None,
            },
            false => Answer::Body(b"{}".to_vec()),
        };
        let (does_arrive, ends, outcome) = match chance {
            // It never arrives, and nobody knows that.
            2 => (None, now + time, Outcome::Unknown),
            // It arrives, and the answer is lost.
            3 => (Some(arrives), now + time, Outcome::Unknown),
            // It arrives long after the phone has given it up.
            4 => (Some(now + time + late), now + time, Outcome::Unknown),
            _ => (Some(arrives), arrives + back, Outcome::Ran(answer)),
        };
        computer.is_free_at = ends.max(does_arrive.unwrap_or(ends));
        if let Some(at) = does_arrive.filter(|_| !computer.refuses) {
            self.flights.push((at, Flight::Arrives(number, word)));
        }
        self.flights.push((ends, Flight::Ends(change, outcome)));
    }

    /// What the work loop does behind each message.
    fn looks(&mut self, is_quiet: bool) {
        self.presence.person_is(self.person.1.clone(), self.now);
        let listen = (self.computers.iter()).filter(|(_, its)| its.offers);
        let listen = listen.filter_map(|(number, its)| Some((*number, its.session?)));
        self.presence.listen(&listen.collect::<Vec<_>>());
        if let Some((numbers, person)) = self.presence.due(is_quiet, self.now) {
            for number in numbers {
                let word = self.person.clone();
                assert_eq!(word.1, person);
                self.computer(number).newest = Some(word);
                let here = Owed::Here {
                    person: person.clone(),
                };
                self.tell(Event::Owe(ComputerId(number), here));
            }
        }
    }

    fn lands(&mut self, flight: Flight) {
        match flight {
            Flight::Arrives(number, word) => {
                self.log
                    .push(format!("{} {number} hears {word:?}", self.now));
                let before = self.computers[&number].heard.as_ref();
                let is_older = before.is_some_and(|((before, _), _)| *before > word.0);
                assert!(!is_older, "the last one:\n{}", self.log.join("\n"));
                let now = self.now;
                self.computer(number).heard = Some((word, now));
            }
            Flight::Ends(change, outcome) => {
                for computer in self.computers.values_mut() {
                    computer.out.retain(|its| *its != change);
                }
                self.tell(Event::Ended(change, outcome));
            }
        }
    }

    fn run(&mut self, span: Millis) {
        let end = self.now + span;
        loop {
            let flights = self.flights.iter().enumerate();
            let flight = flights.min_by_key(|(at, (due, _))| (*due, *at));
            let flight = flight.map(|(at, (due, _))| (*due, at));
            let wakes = [self.changes.wake_at(), self.presence.wake_at()];
            let wake = wakes.into_iter().flatten().min();
            match flight {
                Some((due, at)) if due <= end && wake.is_none_or(|wake| due <= wake) => {
                    self.now = self.now.max(due);
                    let (_, flight) = self.flights.remove(at);
                    self.lands(flight);
                    self.looks(false);
                }
                _ => match wake.filter(|wake| *wake <= end) {
                    Some(wake) => {
                        self.now = self.now.max(wake);
                        self.tell(Event::Tick);
                        self.looks(true);
                    }
                    None => break,
                },
            }
        }
        self.now = end;
    }

    fn goes_to(&mut self, person: PersonIs) {
        if self.person.1 != person {
            self.person = (self.person.0 + 1, person);
            self.log.push(format!("{} --- {:?}", self.now, self.person));
        }
        self.looks(false);
    }

    fn session(&mut self, number: Number, is_there: bool) {
        self.sessions += 1;
        let session = SessionId(self.sessions);
        self.computer(number).session = is_there.then_some(session);
        self.tell(match is_there {
            true => Event::SessionUp(ComputerId(number)),
            false => Event::SessionDown(ComputerId(number)),
        });
        self.looks(false);
    }

    fn does_anything(&mut self) {
        let number = 1 + self.random.below(2) as Number;
        match self.random.below(16) {
            0..3 => self.goes_to(PersonIs::InBack),
            3 | 4 => self.goes_to(PersonIs::Locked),
            5 => self.goes_to(NO_CHAT),
            6..10 => {
                let name = ["ada", "bo", "cy"][self.random.below(3) as usize];
                self.goes_to(chat(name));
            }
            10 | 11 => self.session(number, true),
            12 => self.session(number, false),
            13 => {
                let refuses = self.random.below(3) == 0;
                self.computer(number).refuses = refuses;
            }
            _ => {
                let offers = self.random.below(4) > 0;
                self.computer(number).offers = offers;
                self.looks(false);
            }
        }
    }
}

/// Whatever happens in whatever order: no computer ever hears an older word behind a newer one, none hears two at a time, and when
/// everything has come to rest, what still holds at a computer is what is true.
#[test]
fn the_last_word_that_a_computer_has_heard_is_the_newest() {
    let mut knew = 0;
    for seed in 0..2_000 {
        let mut world = World::new(seed);
        for _ in 0..60 {
            world.does_anything();
            let longest = [0, 300, SECOND, 20 * SECOND, 3 * MINUTE];
            let longest = longest[world.random.below(5) as usize];
            let span = world.random.span(longest);
            world.run(span);
        }
        world.is_good = true;
        world.run(5 * MINUTE);
        let story = || format!("case {seed}:\n{}", world.log.join("\n"));
        let is_in_front = matches!(world.person.1, PersonIs::InFront { .. });
        for computer in world.computers.values() {
            let holds = computer.heard.as_ref();
            let holds = holds.filter(|(_, at)| at + PERSON_HOLDS > world.now);
            if let Some(((_, person), _)) = holds {
                assert_eq!(*person, world.person.1, "{}", story());
                knew += 1;
            } else {
                let could_know = computer.session.is_some() && computer.offers;
                // One that has refused hears nothing more in its session, also when it would take it by now.
                let may_have_refused = world.log.iter().any(|line| line.contains("Refused"));
                let is_right = !(is_in_front && could_know) || may_have_refused;
                assert!(is_right, "nobody has told it: {}", story());
            }
        }

        // And a change now reaches both of them within a second or two, whatever was before.
        for number in 1..=2 {
            world.computer(number).offers = true;
            world.computer(number).refuses = false;
            world.session(number, true);
        }
        world.run(30 * SECOND);
        for person in [chat("dee"), PersonIs::InBack, chat("eve"), PersonIs::Locked] {
            world.goes_to(person.clone());
            world.run(3 * SECOND);
            for computer in world.computers.values() {
                let heard = computer.heard.as_ref().map(|((_, person), _)| person);
                assert_eq!(
                    heard,
                    Some(&person),
                    "case {seed}:\n{}",
                    world.log.join("\n")
                );
            }
        }
    }
    assert!(
        knew > 500,
        "a world in which nobody knows anything proves nothing"
    );
}
