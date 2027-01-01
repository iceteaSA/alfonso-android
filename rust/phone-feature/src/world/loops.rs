//! The loop of the toy world. It keeps the core's promises in the simplest way, and looks whether the feature keeps its own.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use phone_approval::phone_signed;
use phone_approval::{Checked, NoCheck, NotHere, SigningHere};
use phone_changes::{Answer, Call, ChangeId, CommandId, Outcome, StorageTrouble, WhyNot};
use phone_link::ComputerId;
use phone_recovery::Which;
use phone_views::{ChatOf, ComputerKey, ComputerName, Face, FonsoId, Millis, Now, Reach};
use phone_wire::operations::{Kind, OPERATIONS, kind_of};

use super::hiring::{Hiring, Wanted};
use super::owing::Owing;
use super::{Dice, InputOf, OpenOf, Page, PageOf, Promise, Said, Toy, made};
use crate::android::{AndroidEnd, AskAndroid, PasskeyGave, WipedBytes};
use crate::events::{
    Change, DepositSecret, Event, Failure, Fetched, Found, GoTo, Key, Number, Order, PageNumber,
    Place, Session, SignEnd, Tap, TapEnd,
};
use crate::facts::{Computer, Facts, Fonso, Offered, Offers, Portrait, Removable, ServiceRules};
use crate::feature::Feature;
use crate::owed::may_be_ordered;
use crate::random::Random;
use crate::told::{AllTold, Technical, Told};
use crate::waits::Waits;

/// So many questions and watches of the features may be open at one computer, as in the core.
const QUESTIONS: usize = 3;
const WATCHES: usize = 4;
/// And so many of the web, for all of them.
const FETCHES: usize = 3;

/// One moment never has more events than this in a feature that is well.
const AT_ONCE: usize = 300;

/// The world is calm for so long at the end, and a feature that is well hears no more than this meanwhile.
const CALM: Millis = 600_000;
const CALM_EVENTS: usize = 1_200;

/// The core reads the permissions so often while a page shows something of them.
const BETWEEN_LISTS: Millis = 30_000;

/// Something that a computer is owed is tried again so often while it isn't there.
const OWED_AGAIN: Millis = 20_000;

/// The last steps that a failure names.
const REMEMBERED: usize = 25;

/// A computer that is or was paired.
struct Toycomputer {
    id: ComputerId,
    key: ComputerKey,
    is_paired: bool,
    session: Option<Session>,
    offers: Offers,
}

struct Question {
    session: Session,
    call: Call,
    patience: Millis,
    /// It has a place, and its answer or its end is on the way.
    is_out: bool,
}

struct Watch {
    session: Session,
    call: Call,
    is_open: bool,
    said: Option<Vec<u8>>,
}

/// Something that arrives later.
enum Arrives {
    Answer(Number, Result<Vec<u8>, Failure>),
    Stands(Number),
    Refused(Number, &'static str),
    Tapped(Number, TapEnd),
    /// Android's prompt has ended: for a signature or for a check.
    Signed(Number, SignEnd),
    Checked(Number, Checked),
    Fetched(Number, Result<Fetched, Failure>),
    /// In this session, at this computer.
    Registered(Number, Session, Result<(), Option<String>>),
    /// It comes only while the page with this number lies uppermost.
    DepositKey(Number, PageNumber),
    /// Something that was asked for before the store's key was open.
    Found(Key),
    /// Android's page has ended, and only now it's decided how.
    Android(Number, AskAndroid),
    /// The computer at this place has a session again, if it's paired and still has none.
    Session(usize),
    /// What a computer offers is known, if its session is still this one.
    Offers(Session, Offers),
    /// A picture is drawn.
    Portrait(Portrait),
    /// What the last start has left of the hires is known.
    HiresFound,
    /// The line of a hire is written, or it couldn't be.
    HireStored(CommandId, Option<StorageTrouble>),
    /// A hire that was sent has ended.
    Hired(ChangeId, Outcome),
    /// The permissions of this computer were read for the page with this number, and whether the next reading comes by itself.
    Rules(PageNumber, ComputerKey, bool),
    /// The person closes the question about this rule, which lies over the page with this number. With a yes or without one.
    Answered(PageNumber, Rule, bool),
    /// The computer removes this rule.
    Removes(Rule),
    /// What is owed under this number has its turn, if the computer is there.
    Owed(u64),
}

/// A rule of Service Connections.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Rule {
    computer: ComputerKey,
    module: Arc<str>,
    id: Arc<str>,
}

type EventOf<T> = Event<OpenOf<T>, InputOf<T>>;
type Step = Result<(), Promise>;

pub(super) struct World<T: Toy> {
    toy: T,
    dice: Dice,
    feature: T::Feature,
    now: Now,
    lasting_offset: Millis,
    clock_dice: Dice,
    facts: Arc<Facts>,
    computers: Vec<Toycomputer>,
    /// The place of each Fonso's computer among [`computers`](Self::computers), and how often the Fonso has moved.
    fonsos: Vec<(usize, u32)>,
    in_front: bool,
    page: Option<Page<T>>,
    events: VecDeque<EventOf<T>>,
    /// The page that the feature wants to open by itself.
    called: Option<OpenOf<T>>,
    /// In the order in which they arrive.
    arrives: BTreeMap<(Millis, u64), Arrives>,
    /// Every number that the present feature has given out.
    used: BTreeSet<Number>,
    questions: BTreeMap<Number, Question>,
    watches: BTreeMap<Number, Watch>,
    /// What isn't settled of its taps and signatures.
    under_way: BTreeSet<Number>,
    /// What was asked of the web, and whether it has left.
    fetches: BTreeMap<Number, (String, Millis, bool)>,
    /// The places at each computer that others have just now: for questions and for watches.
    taken: (usize, usize),
    /// The pictures that the page shows, and which of them are drawn by now.
    portraits: Vec<(Portrait, Face)>,
    /// The rules that the page wants to know of, as they were read last.
    rules: Option<ServiceRules>,
    /// What was read last of each computer. The core keeps it, also over a start, and a page begins with it.
    last_rules: BTreeMap<ComputerKey, Vec<(Arc<str>, Removable)>>,
    /// How far the removals are to which the person has said yes, until the rules are read the next time.
    removals: BTreeMap<Rule, Removable>,
    is_asked_elsewhere: bool,
    /// What this feature or another one has told the whole app.
    told: AllTold,
    /// What the person has done and hasn't led to a tap yet.
    touches: usize,
    kept: BTreeMap<Key, (Option<ComputerKey>, Vec<u8>)>,
    /// What is kept sealed and can't be opened any more.
    broken: BTreeSet<Key>,
    /// The moment at which the store's key opens, once somebody has asked for something sealed since the start.
    unsealed_at: Option<Millis>,
    hiring: Hiring,
    owing: Owing,
    last: u64,
    heard: usize,
    /// The computers change nothing by themselves. So a page can only be out of date because an answer or a notice was lost.
    is_still: bool,
    /// The person stays on a page, does much on it, and soon comes back from everything else. Without such lives, hardly anybody would
    /// ever get to the third thing that a page needs, and what comes behind it would never be tried.
    is_patient: bool,
    /// The sessions in which a refusal or something unreadable was said. A feature may believe that until the next session.
    misled: BTreeSet<Session>,
    /// No question gets its answer just now, although the sessions stand.
    loses_answers: bool,
    /// Nothing goes wrong any more.
    is_calm: bool,
    pub steps: VecDeque<String>,
}

impl<T: Toy> World<T> {
    pub fn new(toy: T, mut dice: Dice) -> Self {
        let random = Random::of_a_life(dice.number());
        let computer = |number: u32| Toycomputer {
            id: ComputerId(number),
            key: made::key(number),
            is_paired: true,
            session: None,
            offers: Offers::default(),
        };
        let is_still = dice.once_in(3);
        let is_patient = dice.once_in(2);
        let clock_dice = Dice::new(dice.clone().number());
        let now = Now {
            steady: 1_000_000,
            real: 1_800_000_000_000,
        };
        let mut world = Self {
            feature: toy.begins(random),
            toy,
            dice,
            now,
            facts: Arc::default(),
            computers: (1..=3).map(computer).collect(),
            fonsos: vec![(0, 0), (0, 0), (1, 0), (2, 0)],
            in_front: true,
            page: None,
            events: VecDeque::new(),
            called: None,
            arrives: BTreeMap::new(),
            used: BTreeSet::new(),
            questions: BTreeMap::new(),
            watches: BTreeMap::new(),
            under_way: BTreeSet::new(),
            fetches: BTreeMap::new(),
            taken: (0, 0),
            portraits: Vec::new(),
            rules: None,
            last_rules: BTreeMap::new(),
            removals: BTreeMap::new(),
            is_asked_elsewhere: false,
            told: AllTold::default(),
            touches: 0,
            kept: BTreeMap::new(),
            broken: BTreeSet::new(),
            unsealed_at: None,
            hiring: Hiring::new(now),
            lasting_offset: now.real - now.steady,
            clock_dice,
            owing: Owing::default(),
            // The computers have the first three. One that is paired anew gets the next number, and mustn't get theirs.
            last: 3,
            heard: 0,
            is_still,
            is_patient,
            misled: BTreeSet::new(),
            loses_answers: false,
            is_calm: false,
            steps: VecDeque::new(),
        };
        world.toy.is_now(world.computers_now());
        world.finds_everybody();
        world.finds_the_hires();
        world.facts = Arc::new(world.facts_now());
        world.events.push_back(Event::Facts);
        world
    }

    pub fn lives(&mut self, steps: usize) -> Step {
        self.settle()?;
        for _ in 0..steps {
            self.step()?;
            self.settle()?;
            let page = self.page.as_ref().and_then(|page| page.shown.as_ref());
            let holds = self.toy.holds(page, &self.facts);
            holds.map_err(Promise::ItsOwn)?;
        }
        self.calms_down()
    }

    fn notes(&mut self, step: String) {
        if self.steps.len() == REMEMBERED {
            self.steps.pop_front();
        }
        let line = format!("{} {step}", self.now.steady);
        self.steps.push_back(line);
    }

    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    // What happens

    fn step(&mut self) -> Step {
        if self.is_patient && self.dice.once_in(3) && self.comes_back() {
            return Ok(());
        }
        let right = self.now.steady + self.lasting_offset;
        if self.now.real != right && self.clock_dice.once_in(15) {
            self.now.real = right;
            self.notes("the phone sets its date right while the app runs".to_owned());
            self.facts_may_differ();
            self.events.push_back(Event::Wakes);
            // Deliver the time change before the screen opens or closes another page.
            self.settle()?;
        }
        let what = match self.dice.below(28) {
            // Whoever stays touches the page instead of opening another one or leaving.
            9..=12 | 18 if self.is_patient && self.page.is_some() && !self.dice.once_in(8) => 13,
            what => what,
        };
        match what {
            0..=6 => {
                let span = self.dice.below(3_000) as Millis;
                self.passes(span)?;
            }
            7 => {
                let span = self.dice.below(400_000) as Millis;
                self.passes(span)?;
            }
            // Android stops the app for a while. Then everything that has come waits, and it all counts as from now.
            8 => {
                let span = self.dice.below(600_000) as Millis;
                self.notes(format!("sleeps for {span}"));
                self.goes_on(span);
                self.arrives_until_now();
            }
            9..=11 => self.opens(),
            12 => self.leaves(),
            13..=15 => self.touches(),
            16 => {
                if let Some(page) = &mut self.page {
                    page.is_on_top = !page.is_on_top;
                    let is_on_top = page.is_on_top;
                    self.notes(format!("the page is uppermost: {is_on_top}"));
                }
                self.facts_may_differ();
            }
            17 => {
                self.in_front = !self.in_front;
                self.notes(format!("the app is in front: {}", self.in_front));
                self.facts_may_differ();
            }
            18 => self.starts_anew(),
            19 | 20 => self.computer_changes(),
            21 => {
                let which = self.dice.below(self.fonsos.len());
                let to = self.dice.below(self.computers.len());
                self.fonsos[which] = (to, self.fonsos[which].1 + 1);
                self.notes(format!("fonso {which} is on computer {to} now"));
                self.facts_may_differ();
            }
            22 => self.is_locked(),
            23 => self.others_ask(),
            24 => {
                self.is_asked_elsewhere = !self.is_asked_elsewhere;
                self.notes(format!(
                    "Android asks for something else: {}",
                    self.is_asked_elsewhere
                ));
                self.facts_may_differ();
            }
            25 => self.others_tell(),
            _ if self.is_still => {}
            _ => self.toy.moves(&mut self.dice),
        }
        self.taps_a_row()?;
        self.watches_say();
        Ok(())
    }

    /// Whatever has come between the person and the page is over. `false` when nothing has.
    fn comes_back(&mut self) -> bool {
        let is_on_top = self.page.as_ref().is_none_or(|page| page.is_on_top);
        if self.in_front && is_on_top && !self.is_asked_elsewhere {
            return false;
        }
        self.notes("the person comes back".to_owned());
        (self.in_front, self.is_asked_elsewhere) = (true, false);
        if let Some(page) = &mut self.page {
            page.is_on_top = true;
        }
        self.facts_may_differ();
        true
    }

    fn rows_are_different(&self) -> Step {
        let waits = self.feature.waits();
        let is_same = |(one, other): (&Waits<OpenOf<T>>, &Waits<OpenOf<T>>)| {
            (one.code, &one.computer, one.since) == (other.code, &other.computer, other.since)
        };
        let has_two = (waits.iter().enumerate())
            .any(|(at, one)| waits[at + 1..].iter().any(|other| is_same((one, other))));
        if has_two {
            Err(Promise::RowsAreDifferent)
        } else {
            Ok(())
        }
    }

    /// What waits at the feature stands in the bell, and a tap opens its page.
    fn taps_a_row(&mut self) -> Step {
        if self.feature.waits().is_empty() || !self.dice.once_in(10) {
            return Ok(());
        }
        // What has just happened comes first, or the feature would show a page that is closed by now.
        self.settle()?;
        let waits = self.feature.waits();
        if waits.is_empty() {
            return Ok(());
        }
        let its = &waits[self.dice.below(waits.len())];
        self.notes(format!("taps the row {} of the bell", its.code));
        self.leaves();
        self.opens_with(its.opens.clone());
        Ok(())
    }

    fn opens(&mut self) {
        let Some(what) = self.toy.opens(&self.facts, &mut self.dice) else {
            return;
        };
        self.leaves();
        self.opens_with(what);
    }

    fn opens_with(&mut self, what: OpenOf<T>) {
        let number: PageNumber = self.next();
        self.notes(format!("opens page {number}: {what:?}"));
        self.page = Some(Page {
            number,
            what: what.clone(),
            shown: None,
            is_on_top: true,
        });
        self.facts_may_differ();
        self.events.push_back(Event::Opened(number, what));
    }

    fn leaves(&mut self) {
        if let Some(page) = self.page.take() {
            self.notes(format!("leaves page {}", page.number));
            self.portraits.clear();
            self.rules = None;
            // In this order, or the feature would show it once more with the new facts.
            self.events.push_back(Event::Closed(page.number));
            self.closes_androids_pages(|_| true);
            self.facts_may_differ();
        }
    }

    fn touches(&mut self) {
        let Some(page) = &self.page else { return };
        let Some(shown) = page.shown.as_ref().filter(|_| page.is_on_top) else {
            return;
        };
        let number = page.number;
        if let Some(input) = self.toy.does(shown, &mut self.dice) {
            self.notes(format!("does {input:?}"));
            self.touches += 1;
            self.events.push_back(Event::Input(number, input));
        }
    }

    /// The app has ended at some moment, and it's opened again. The page that was open is opened by the screen.
    fn starts_anew(&mut self) {
        let phone_restarts = self.clock_dice.once_in(10);
        self.notes(
            if phone_restarts {
                "the phone restarts"
            } else {
                "the app begins anew"
            }
            .to_owned(),
        );
        if phone_restarts {
            // After a boot the network restores the date. Discard the old uptime, not the age of saved work.
            let lasting = self.now.steady + self.lasting_offset;
            self.now = Now {
                steady: 0,
                real: lasting,
            };
            self.lasting_offset = lasting;
        } else if self.clock_dice.once_in(4) {
            let jump = 8 * 24 * 60 * 60 * 1_000;
            let change = if self.clock_dice.once_in(2) {
                jump
            } else {
                -jump
            };
            self.now.real = self.now.steady + self.lasting_offset + change;
            self.notes("the phone date is set while the app is closed".to_owned());
        }
        if self.dice.once_in(3) {
            // It was updated, or the storage was full.
            self.kept.retain(|key, _| key.place != Place::Passing);
        }
        // Android's page was open. What was done there is done, and nobody has heard of it.
        let open = |what: &mut Arrives| matches!(what, Arrives::Android(..));
        let open: Vec<_> = self
            .arrives
            .extract_if(.., |_, what| open(what))
            .map(|(_, what)| what)
            .collect();
        for what in open {
            if let Arrives::Android(_, what) = what
                && self.dice.once_in(2)
            {
                self.androids_page_ends(what);
            }
        }
        let sealed = self.kept.keys().filter(|key| key.place == Place::Sealed);
        for key in sealed.cloned().collect::<Vec<_>>() {
            if self.dice.once_in(20) {
                self.broken.insert(key);
            }
        }
        self.unsealed_at = None;
        let random = Random::of_a_life(self.dice.number());
        self.feature = self.toy.begins(random);
        self.events.clear();
        self.called = None;
        self.arrives.clear();
        self.used.clear();
        self.questions.clear();
        self.watches.clear();
        self.fetches.clear();
        self.portraits.clear();
        self.rules = None;
        self.removals.clear();
        self.under_way.clear();
        self.touches = 0;
        self.told = AllTold::default();
        self.in_front = true;
        for computer in &mut self.computers {
            computer.session = None;
            computer.offers = Offers::default();
        }
        self.finds_everybody();
        self.hiring
            .starts_anew(self.now, self.lasting_offset, phone_restarts);
        for number in self.owing.starts_anew() {
            let span = self.dice.below(10_000) as Millis;
            self.arrives_in(span, Arrives::Owed(number));
        }
        self.finds_the_hires();
        self.facts = Arc::new(self.facts_now());
        self.events.push_back(Event::Facts);
        if let Some(page) = self.page.take() {
            self.opens_with(page.what);
        }
    }

    /// The app has started. Mostly its computers are there within seconds, and some only much later or not at all.
    fn finds_everybody(&mut self) {
        for at in 0..self.computers.len() {
            let span = match self.dice.below(12) {
                0 => continue,
                1 => self.dice.below(200_000),
                _ => self.dice.below(3_000),
            };
            self.arrives_in(span as Millis, Arrives::Session(at));
        }
    }

    /// A session begins. **It never begins with what the computer offers:** its services say that one after the other, mostly within
    /// seconds.
    fn begins_a_session(&mut self, at: usize) {
        // Without the store's key there would be no session.
        self.store_is_open();
        let session = self.next();
        let its = &mut self.computers[at];
        its.session = Some(session);
        its.offers = Offers::default();
        let soon = self.dice.below(3_000) as Millis;
        let late = 5_000 + self.dice.below(120_000) as Millis;
        match self.dice.below(12) {
            // It says nothing until the session ends or something changes at the computer.
            0 => {}
            1 => self.arrives_in(late, Arrives::Offers(session, everything())),
            // One service is quicker than the others, and nobody knows yet whether they come.
            2 => {
                let some = self.some_offers(false);
                self.arrives_in(soon, Arrives::Offers(session, some));
                self.arrives_in(late, Arrives::Offers(session, everything()));
            }
            // An older computer, which doesn't have everything.
            3 => {
                let some = self.some_offers(true);
                self.arrives_in(soon, Arrives::Offers(session, some));
            }
            _ => self.arrives_in(soon, Arrives::Offers(session, everything())),
        }
    }

    /// Without every fifth operation.
    fn some_offers(&mut self, is_settled: bool) -> Offers {
        let without = self.dice.below(5);
        Offers::new(offered(|at| at % 5 != without), is_settled)
    }

    /// The phone is locked. Android closes its prompt with it, and nobody signs any more.
    fn is_locked(&mut self) {
        self.notes("the phone is locked".to_owned());
        self.in_front = false;
        self.events.push_back(Event::Locked);
        self.closes_androids_pages(|_| true);
        let ends = |what: &mut Arrives| {
            matches!(
                what,
                Arrives::Signed(..) | Arrives::Checked(..) | Arrives::DepositKey(..)
            )
        };
        let closed = self.arrives.extract_if(.., |_, what| ends(what));
        for (_, what) in closed {
            let (number, end) = match what {
                Arrives::Signed(number, _) => (number, Event::Signed(number, SignEnd::Cancelled)),
                Arrives::Checked(number, _) => (number, Event::Checked(number, Checked::Cancelled)),
                Arrives::DepositKey(number, _) => (number, Event::DepositKey(number, None)),
                _ => continue,
            };
            self.under_way.remove(&number);
            self.events.push_back(end);
        }
        self.facts_may_differ();
    }

    /// Other features take places, or give them back. A page that lies uppermost can close a watch of one that doesn't.
    fn others_ask(&mut self) {
        let (questions, watches) = (self.dice.below(QUESTIONS + 1), self.dice.below(WATCHES + 1));
        self.taken = (questions, watches);
        self.notes(format!(
            "others ask {questions} questions and watch {watches} things"
        ));
        let is_on_top = self.page.as_ref().is_some_and(|page| page.is_on_top);
        let gives_way = |its: &Watch| its.is_open && !is_always::<T>(&its.call);
        let mut its = self.watches.iter().filter(|(_, its)| gives_way(its));
        let last = its.next_back().map(|(number, _)| *number);
        if let Some(number) = last.filter(|_| watches == WATCHES && !is_on_top) {
            self.watches.remove(&number);
            let lost = Event::WatchEnded(number, Err(Failure::Lost));
            self.events.push_back(lost);
        }
    }

    /// Another feature tells the whole app something. The kinds that this feature tells itself stay as they are.
    fn others_tell(&mut self) {
        let told = match self.dice.once_in(4) {
            true => {
                let levels = [Technical::Everyday, Technical::Hacker];
                Told::Technical(self.dice.one_of(&levels).copied())
            }
            false => {
                let is_asked = !self.dice.once_in(3);
                let which = self.dice.below(self.computers.len());
                let its = is_asked.then(|| self.computers[which].key.clone());
                Told::Asks(its.into_iter().collect())
            }
        };
        if !T::Feature::TELLS.contains(&told.kind()) {
            self.notes(format!("another feature tells the app {told:?}"));
            self.told.hears(told);
            self.facts_may_differ();
        }
    }

    fn computer_changes(&mut self) {
        let which = self.dice.below(self.computers.len());
        let number = self.next();
        let what = self.dice.below(12);
        let soon = self.dice.below(20_000) as Millis;
        let its = &mut self.computers[which];
        let done = match what {
            _ if !its.is_paired => {
                its.is_paired = true;
                its.id = ComputerId(u32::try_from(number).unwrap_or(u32::MAX));
                self.arrives_in(soon, Arrives::Session(which));
                "is paired again"
            }
            0 => {
                its.is_paired = false;
                its.session = None;
                its.offers = Offers::default();
                let key = its.key.clone();
                self.hiring.is_unpaired(&key);
                self.owing.is_unpaired(&key);
                self.kept
                    .retain(|_, (about, _)| about.as_ref() != Some(&key));
                self.removals.retain(|rule, _| rule.computer != key);
                self.last_rules.remove(&key);
                if let Some(rules) = self.rules.as_mut().filter(|its| its.computer == key) {
                    rules.rules.clear();
                }
                "is unpaired"
            }
            1 | 2 => {
                its.session = None;
                its.offers = Offers::default();
                // Sometimes it's gone for as long as nothing else happens to it.
                if !self.dice.once_in(4) {
                    self.arrives_in(soon, Arrives::Session(which));
                }
                "has lost its session"
            }
            // The rest of its services starts, or one was updated and is there again.
            3..=5 if its.session.is_some() => {
                its.offers = everything();
                "offers everything"
            }
            6 if its.session.is_some() => {
                let is_settled = self.dice.once_in(2);
                self.computers[which].offers = self.some_offers(is_settled);
                "doesn't offer everything"
            }
            // With the old session everything in it ends, also when nobody has noticed the end.
            _ => {
                self.begins_a_session(which);
                "has a new session"
            }
        };
        self.notes(format!("computer {which} {done}"));
        self.facts_may_differ();
    }

    // The facts

    fn facts_now(&self) -> Facts {
        let paired = || self.computers.iter().filter(|its| its.is_paired);
        let computers = paired().map(|its| {
            let signing = match its.session {
                Some(_) => self.toy.may_sign(&its.key),
                None => SigningHere::Not(NotHere::Preparing),
            };
            Computer {
                id: its.id,
                key: its.key.clone(),
                vault: made::vault(&its.key),
                machine: made::machine(&its.key),
                name: Arc::new(ComputerName {
                    name: "studio".into(),
                    mark: Some(its.key.as_str()[60..].into()),
                }),
                session: its.session,
                reach: match its.session {
                    Some(_) => Reach::Answering,
                    None => Reach::silent(None),
                },
                offers: its.offers.clone(),
                extras: phone_wire::services::Extras {
                    worker_control: its
                        .offers
                        .of(phone_wire::services::PREFRONTAL, "worker.control_state")
                        == crate::Offer::Yes,
                    // Some computers have a newer Tracker than others, and that comes with each session anew.
                    budget_screen: its.session.is_some_and(|session| session % 2 == 0),
                    computer_read: its.session.is_some_and(|session| session % 3 != 0),
                    ..phone_wire::services::Extras::default()
                },
                // It comes with the first word about what the computer offers, and so after the session itself.
                reviews_presence: its.offers != Offers::default()
                    && its.session.is_some_and(|session| session % 3 != 0),
                // `Toy::frame` has no way to say that everything open was sent, which a watch with marks waits for. The rules for that are tested
                // in `phone-verify`, in a random world of its own.
                marks_presence: false,
                words_presence: false,
                session_proven: its.session.is_some_and(|session| session % 3 != 0),
                tap_key: its
                    .session
                    .filter(|_| matches!(signing, SigningHere::Ready(_)))
                    .and_then(|session| self.toy.tap_key(&its.key, session)),
                signing,
                vault_held: false,
                signs_at_vault: match its.session {
                    Some(_) => self.toy.may_sign_at_vault(&its.key),
                    None => SigningHere::Not(NotHere::Preparing),
                },
                clock_ahead: its.session.map(|_| self.lasting_offset),
            }
        });
        let fonsos = self
            .fonsos
            .iter()
            .enumerate()
            .map(|(at, (computer, moves))| {
                let on = &self.computers[*computer];
                let id: FonsoId = format!("fonso-{at}").into();
                Fonso {
                    id: id.clone(),
                    name: Some(format!("Fonso {at}").into()),
                    name_at_home: Some(format!("Fonso {at}").into()),
                    face: Face::default(),
                    on: on.is_paired.then_some(on.id),
                    now: self.toy.where_now(&id, &on.key),
                    chat: match on.is_paired {
                        true => ChatOf::At {
                            computer: on.key.clone(),
                            harness: "broca".to_owned(),
                            session: format!("ses-{at}-{moves}"),
                        },
                        false => ChatOf::Unknown,
                    },
                    // Two projects with the same name.
                    project: Some("garden".into()),
                    project_id: Some(format!("project-{}", at % 2).into()),
                    leads: at < 2,
                    row: self
                        .toy
                        .row(&id)
                        .filter(|_| on.is_paired && on.session.is_some()),
                    next_model: self.toy.next_model(&id),
                    pause: None,
                    model_change: None,
                }
            });
        let on_top = self.page.as_ref().filter(|page| page.is_on_top);
        Facts {
            language: Default::default(),
            check_by: approval_words::CheckBy::ThenVerify,
            app_version: "0.1.0".into(),
            lasting_offset: Some(self.lasting_offset),
            time_changes: 0,
            computers: computers.collect(),
            approval_keys: Arc::default(),
            account_members: Default::default(),
            fonsos: fonsos.collect(),
            projects: Arc::default(),
            saved: Arc::default(),
            in_front: self.in_front,
            on_top: on_top.map(|page| page.number),
            has_network: true,
            is_asked_elsewhere: self.is_asked_elsewhere,
            is_presence_check_busy: self.is_asked_elsewhere,
            portraits: self.portraits.clone().into(),
            own_device: Some("device-1".into()),
            new_creature: Facts::default().new_creature,
            creatures: creatures(),
            saved_resets: Arc::default(),
            hires: self.hiring.facts(),
            waiting: self.toy.waiting().into(),
            questions: self.toy.questions().into(),
            open_review: self.toy.open_review().filter(|_| self.in_front),
            question_review: None,
            open_question_document: None,
            owed: self.owing.owed(),
            not_owed: self.owing.not_owed(),
            told: self.told.clone(),
            service_rules: self.rules_now().map(Arc::new),
            open_room: self.toy.open_room(),
            room_trouble: None,
            open_work: self.toy.open_work(),
            speaking_fields: Arc::default(),
        }
    }

    fn rules_now(&self) -> Option<ServiceRules> {
        let mut now = self.rules.clone()?;
        for (rule, removal) in &self.removals {
            let mut rules = now.rules.iter_mut();
            if rule.computer == now.computer
                && let Some((_, its)) = rules.find(|(id, _)| *id == rule.id)
            {
                *its = *removal;
            }
        }
        Some(now)
    }

    fn facts_may_differ(&mut self) {
        let paired = self.computers.iter().filter(|its| its.is_paired);
        let paired = paired.map(|its| (its.id, its.key.clone(), its.session));
        (self.hiring).sees(paired.collect(), self.in_front, self.now);
        self.hires_go_on();
        let facts = self.facts_now();
        if facts == *self.facts {
            return;
        }
        self.facts = Arc::new(facts);
        self.events.push_back(Event::Facts);
        let is_over = |session: Session| self.facts.computer_in(session).is_none();
        let questions = (self.questions).extract_if(.., |_, its| is_over(its.session));
        for (number, _) in questions {
            let lost = Event::Answered(number, Err(Failure::Lost));
            self.events.push_back(lost);
        }
        let watches = (self.watches).extract_if(.., |_, its| is_over(its.session));
        for (number, _) in watches {
            let lost = Event::WatchEnded(number, Err(Failure::Lost));
            self.events.push_back(lost);
        }
    }

    // The time

    /// The clock of the computers. Neither a restart of the phone nor a date that somebody sets there changes anything about it.
    fn computers_now(&self) -> Now {
        let now = self.now.steady + self.lasting_offset;
        Now {
            steady: now,
            real: now,
        }
    }

    fn goes_on(&mut self, span: Millis) {
        self.now.steady += span;
        self.now.real += span;
        self.toy.is_now(self.computers_now());
        self.room_may_differ();
    }

    /// The core reads an open room by itself whenever something happens there.
    fn room_may_differ(&mut self) {
        if self.toy.open_room() != self.facts.open_room {
            self.facts_may_differ();
        }
    }

    /// Lets time pass, and does everything in it when it's due.
    fn passes(&mut self, span: Millis) -> Step {
        let until = self.now.steady + span;
        loop {
            self.settle()?;
            let first = self.arrives.keys().next().map(|(at, _)| *at);
            let wakes = self.feature.wake_at().into_iter();
            let wakes = wakes.chain(self.hiring.wake_at());
            let next = first.into_iter().chain(wakes).min();
            let Some(next) = next.filter(|next| *next <= until) else {
                self.goes_on(until - self.now.steady);
                return self.settle();
            };
            self.goes_on((next - self.now.steady).max(0));
            self.arrives_until_now();
            self.watches_say();
        }
    }

    fn arrives_until_now(&mut self) {
        while let Some(first) = self.arrives.first_entry() {
            if first.key().0 > self.now.steady {
                break;
            }
            match first.remove() {
                Arrives::Answer(number, result) => {
                    // The second one of two finds nothing, as in the core.
                    if self.questions.remove(&number).is_some() {
                        self.events.push_back(Event::Answered(number, result));
                    }
                }
                Arrives::Stands(number) => {
                    if self.watches.contains_key(&number) {
                        self.events.push_back(Event::WatchStands(number));
                        self.watches.entry(number).and_modify(|its| its.said = None);
                    }
                }
                Arrives::Refused(number, code) => {
                    if self.watches.remove(&number).is_some() {
                        let ended = Event::WatchEnded(number, Err(refused(code)));
                        self.events.push_back(ended);
                    }
                }
                Arrives::Tapped(number, end) => {
                    self.under_way.remove(&number);
                    self.events.push_back(Event::Tapped(number, end));
                }
                Arrives::Fetched(number, end) => {
                    if self.fetches.remove(&number).is_some() {
                        self.events.push_back(Event::Fetched(number, end));
                    }
                }
                Arrives::Portrait(portrait) => {
                    let its = self.portraits.iter_mut().find(|(its, _)| *its == portrait);
                    if let Some((_, face)) = its {
                        face.file = Some("a picture".into());
                        self.facts_may_differ();
                    }
                }
                Arrives::HiresFound => {
                    self.hiring.finds(self.now);
                    self.facts_may_differ();
                }
                Arrives::HireStored(command, trouble) => {
                    self.hiring.is_stored(command, trouble, self.now);
                    self.facts_may_differ();
                }
                Arrives::Hired(change, outcome) => {
                    self.hiring.has_ended(change, outcome, self.now);
                    self.facts_may_differ();
                }
                Arrives::Session(at) => {
                    let its = &self.computers[at];
                    if its.is_paired && its.session.is_none() {
                        self.begins_a_session(at);
                        self.notes(format!("computer {at} is there"));
                        self.facts_may_differ();
                    }
                }
                Arrives::Offers(session, offers) => {
                    let mut its = self.computers.iter_mut();
                    // In the calm at the end, everything is offered already.
                    let its = its.find(|its| its.session == Some(session) && !self.is_calm);
                    if let Some(its) = its {
                        its.offers = offers;
                        self.facts_may_differ();
                    }
                }
                Arrives::Signed(number, end) => {
                    if self.under_way.remove(&number) {
                        self.events.push_back(Event::Signed(number, end));
                    }
                }
                Arrives::Checked(number, end) => {
                    if self.under_way.remove(&number) {
                        self.events.push_back(Event::Checked(number, end));
                    }
                }
                Arrives::Android(number, what) => {
                    let end = self.androids_page_ends(what);
                    self.under_way.remove(&number);
                    self.events.push_back(Event::Android(number, end));
                }
                Arrives::Found(key) => self.finds(key),
                Arrives::Registered(number, session, end) => {
                    // The end of the session was its end.
                    let is_here = self.facts.computer_in(session).is_some();
                    let end = if is_here { end } else { Err(None) };
                    if self.under_way.remove(&number) {
                        self.events.push_back(Event::Registered(number, end));
                    }
                }
                Arrives::Rules(page, computer, goes_on) => {
                    self.reads_the_rules(page, computer, goes_on);
                }
                Arrives::Answered(page, rule, is_yes) => {
                    if let Some(its) = self.page.as_mut().filter(|its| its.number == page) {
                        its.is_on_top = true;
                    }
                    let is_offered = |its: &(Arc<str>, Removable)| {
                        its.0 == rule.id && matches!(its.1, Removable::Offered { .. })
                    };
                    let rules = self.toy.service_rules(&rule.computer);
                    let can_be = !self.removals.contains_key(&rule)
                        && self.has_a_session(&rule.computer)
                        && rules.iter().any(is_offered);
                    if is_yes && can_be {
                        self.notes("the person says yes to a removal".to_owned());
                        self.removals.insert(rule.clone(), Removable::Underway);
                        let span = self.dice.below(20_000) as Millis;
                        self.arrives_in(span, Arrives::Removes(rule));
                    }
                    self.facts_may_differ();
                }
                Arrives::Removes(rule) => self.removes(rule),
                Arrives::Owed(number) => self.hears_what_it_is_owed(number),
                Arrives::DepositKey(number, page) => {
                    let its = self.page.as_ref();
                    let is_there = its.is_some_and(|its| its.number == page && its.is_on_top);
                    // The storage can fail, too.
                    let is_there = is_there && (self.is_calm || !self.dice.once_in(10));
                    let key = self.toy.deposit_key().filter(|_| is_there);
                    let key = key.map(|key| DepositSecret::new(key.into()));
                    if self.under_way.remove(&number) {
                        self.events.push_back(Event::DepositKey(number, key));
                    }
                }
            }
        }
    }

    // The rules of Service Connections

    fn has_a_session(&self, computer: &ComputerKey) -> bool {
        let its = self.facts.computer_with_key(computer);
        its.is_some_and(|its| its.session.is_some())
    }

    /// As the core reads them: every half minute, while the app is in front and the computer is there.
    fn reads_the_rules(&mut self, page: PageNumber, computer: ComputerKey, goes_on: bool) {
        let is_open = self.page.as_ref().is_some_and(|its| its.number == page);
        let is_wanted = (self.rules.as_ref()).is_some_and(|rules| rules.computer == computer);
        if !is_open || !is_wanted {
            return;
        }
        if self.in_front && self.has_a_session(&computer) {
            let rules = self.toy.service_rules(&computer);
            self.last_rules.insert(computer.clone(), rules.clone());
            self.rules = Some(ServiceRules {
                rules,
                computer: computer.clone(),
            });
            let is_over = |rule: &Rule, how_far: &Removable| {
                rule.computer == computer && *how_far != Removable::Underway
            };
            self.removals
                .retain(|rule, how_far| !is_over(rule, how_far));
            self.facts_may_differ();
        }
        if goes_on {
            self.arrives_in(BETWEEN_LISTS, Arrives::Rules(page, computer, true));
        }
    }

    /// The computer has the person's yes. It does it, unless its own check of the person comes to nothing.
    fn removes(&mut self, rule: Rule) {
        if self.removals.remove(&rule) != Some(Removable::Underway) {
            // The computer was unpaired meanwhile.
            return;
        }
        let is_done = self.is_calm || !self.dice.once_in(5);
        if is_done {
            self.notes("a rule is removed".to_owned());
            self.toy.removes(&rule.computer, &rule.module, &rule.id);
            self.removals.insert(rule.clone(), Removable::Removed);
        }
        if let Some(page) = self.page.as_ref().map(|page| page.number) {
            let span = self.dice.below(500) as Millis;
            self.arrives_in(span, Arrives::Rules(page, rule.computer, false));
        }
        self.facts_may_differ();
    }

    fn arrives_in(&mut self, span: Millis, what: Arrives) {
        let number = self.next();
        self.arrives.insert((self.now.steady + span, number), what);
    }

    /// The computer hears of something small. Until it's there, it's tried again.
    fn hears_what_it_is_owed(&mut self, number: u64) {
        let Some((computer, what)) = self.owing.on_its_way(number) else {
            return;
        };
        let chance = if self.is_calm { 9 } else { self.dice.below(12) };
        if chance == 0 || !self.has_a_session(&computer) {
            return self.arrives_in(OWED_AGAIN, Arrives::Owed(number));
        }
        let said = match chance {
            1 => Said::Refused("not_allowed"),
            _ => self.toy.hears_of(&computer, &what),
        };
        self.notes(format!("a computer hears of {what:?}: {said:?}"));
        let end = match said {
            Said::Body(_) => Ok(()),
            Said::Refused(code) | Said::RefusedWith { code, .. } => Err(code.into()),
        };
        self.owing.has_ended(number, end);
        self.facts_may_differ();
    }

    // The feature

    /// Gives it everything that waits, and what follows from it.
    fn settle(&mut self) -> Step {
        for _ in 0..AT_ONCE {
            let is_due = |at: Millis| at <= self.now.steady;
            let event = match self.events.pop_front() {
                Some(event) => event,
                None if self.feature.wake_at().is_some_and(is_due) => Event::Wakes,
                None if self.hiring.wake_at().is_some_and(is_due) => {
                    self.hiring.ticks(self.now);
                    self.facts_may_differ();
                    continue;
                }
                None => {
                    self.gives_places();
                    if let Some(what) = self.called.take() {
                        // As the screen does it.
                        self.leaves();
                        self.opens_with(what);
                    }
                    if self.events.is_empty() {
                        return Ok(());
                    }
                    continue;
                }
            };
            self.hears(event)?;
        }
        Err(Promise::ItComesToRest)
    }

    fn hears(&mut self, event: EventOf<T>) -> Step {
        self.heard += 1;
        let is_waking = matches!(event, Event::Wakes);
        let has_closed = matches!(event, Event::Closed(_));
        let orders = self.feature.hears(event, &self.facts, self.now);
        for order in orders {
            self.does(order)?;
        }
        self.rows_are_different()?;
        if is_waking
            && self
                .feature
                .wake_at()
                .is_some_and(|at| at <= self.now.steady)
        {
            return Err(Promise::MomentsPass);
        }
        let is_waited_for =
            !self.questions.is_empty() || !self.watches.is_empty() || !self.fetches.is_empty();
        if has_closed && self.page.is_none() && is_waited_for && !self.toy.works_alone() {
            return Err(Promise::NothingIsAskedForAClosedPage);
        }
        Ok(())
    }

    fn is_new(&mut self, number: Number) -> Step {
        match self.used.insert(number) {
            true => Ok(()),
            false => Err(Promise::NumbersAreUsedOnce),
        }
    }

    fn is_listed(&self, call: &Call, kind: Kind) -> Step {
        match kind_of(call.service, call.operation) == Some(kind) {
            true => Ok(()),
            false => Err(Promise::CallsAreListed),
        }
    }

    fn may_ask(&self) -> Step {
        match self.page.is_some() || self.toy.works_alone() {
            true => Ok(()),
            false => Err(Promise::NothingIsAskedForAClosedPage),
        }
    }

    fn does(&mut self, order: Order<OpenOf<T>, PageOf<T>>) -> Step {
        match order {
            Order::Ask {
                number,
                session,
                call,
                patience,
            } => {
                self.notes(format!("asks {number:?}: {}", call.operation));
                self.is_new(number)?;
                self.is_listed(&call, Kind::Question)?;
                self.may_ask()?;
                if self.facts.computer_in(session).is_none() {
                    let lost = Event::Answered(number, Err(Failure::Lost));
                    self.events.push_back(lost);
                    return Ok(());
                }
                let question = Question {
                    session,
                    call,
                    patience,
                    is_out: false,
                };
                self.questions.insert(number, question);
            }
            Order::Watch {
                number,
                session,
                call,
            } => {
                self.notes(format!("watches {number:?}: {}", call.operation));
                self.is_new(number)?;
                self.is_listed(&call, Kind::Watch)?;
                self.may_ask()?;
                if self.facts.computer_in(session).is_none() {
                    let lost = Event::WatchEnded(number, Err(Failure::Lost));
                    self.events.push_back(lost);
                    return Ok(());
                }
                let watch = Watch {
                    session,
                    call,
                    is_open: false,
                    said: None,
                };
                self.watches.insert(number, watch);
            }
            Order::Forget(number) => {
                self.notes(format!("forgets {number:?}"));
                self.questions.remove(&number);
                self.watches.remove(&number);
                self.fetches.remove(&number);
                self.closes_androids_pages(|its| its == number);
                let signs = |what: &Arrives| match what {
                    Arrives::Signed(its, _)
                    | Arrives::Checked(its, _)
                    | Arrives::Registered(its, ..)
                    | Arrives::DepositKey(its, _) => *its == number,
                    _ => false,
                };
                let before = self.arrives.len();
                self.arrives.retain(|_, what| !signs(what));
                if self.arrives.len() < before {
                    self.under_way.remove(&number);
                }
            }
            Order::Tap(tap) | Order::TapOnce(tap) => self.taps(tap)?,
            Order::Fetch {
                number,
                path,
                patience,
            } => {
                self.notes(format!("fetches {number:?}: {path}"));
                self.is_new(number)?;
                self.may_ask()?;
                if !T::Feature::FETCHES || !path.starts_with('/') || path.starts_with("//") {
                    return Err(Promise::ItFetchesOnlyWhatItMay);
                }
                self.fetches.insert(number, (path, patience, false));
            }
            Order::Portraits(number, portraits) => {
                if self.page.as_ref().is_none_or(|page| page.number != number) {
                    return Err(Promise::ThePageIsTheOpenOne);
                }
                self.shows_portraits(portraits);
            }
            Order::Dictates(number, _) => {
                if self.page.as_ref().is_none_or(|page| page.number != number) {
                    return Err(Promise::ThePageIsTheOpenOne);
                }
            }
            Order::Sign { number, bytes, .. } => {
                self.notes(format!("wants a signature {number:?}"));
                self.is_new(number)?;
                self.under_way.insert(number);
                let end = match self.dice.below(4) {
                    0 if !self.is_calm => SignEnd::Cancelled,
                    1 if !self.is_calm => SignEnd::KeyGone,
                    _ => SignEnd::Signature(self.toy.signs(&bytes)),
                };
                let (span, end) = match self.is_prompted() {
                    Some(span) => (span, end),
                    None => (0, SignEnd::Cancelled),
                };
                self.arrives_in(span, Arrives::Signed(number, end));
            }
            Order::SignByTap {
                number,
                computer,
                session,
                grant,
            } => {
                self.notes(format!("wants a tap signature {number:?}"));
                self.is_new(number)?;
                self.under_way.insert(number);
                let (span, end) = match self.is_prompted() {
                    Some(span) => (span, self.signs_by_tap(computer, session, grant.grant())),
                    None => (0, SignEnd::Cancelled),
                };
                self.arrives_in(span, Arrives::Signed(number, end));
            }
            Order::Check { number, what } => {
                self.notes(format!("wants a check {number:?}: {what:?}"));
                self.is_new(number)?;
                self.under_way.insert(number);
                let end = match self.dice.below(4) {
                    0 if !self.is_calm => Checked::Cancelled,
                    1 if !self.is_calm => Checked::NotPossible(NoCheck::NoScreenLock),
                    _ => Checked::Verified,
                };
                let (span, end) = match self.is_prompted() {
                    Some(span) => (span, end),
                    None => (0, Checked::Cancelled),
                };
                self.arrives_in(span, Arrives::Checked(number, end));
            }
            Order::Android { number, what } => {
                self.notes(format!("wants Android's page {number:?}: {what:?}"));
                self.is_new(number)?;
                let Some(span) = self.is_prompted() else {
                    self.events
                        .push_back(Event::Android(number, AndroidEnd::Cancelled));
                    return Ok(());
                };
                self.under_way.insert(number);
                self.arrives_in(span, Arrives::Android(number, what));
            }
            Order::Register { number, computer } => {
                self.notes(format!("tells a vault the keys {number:?}"));
                self.is_new(number)?;
                let its = self.facts.computer(computer);
                let its = its.and_then(|its| Some((its.key.clone(), its.session?)));
                let Some((key, session)) = its else {
                    self.events.push_back(Event::Registered(number, Err(None)));
                    return Ok(());
                };
                self.under_way.insert(number);
                let end = match self.dice.below(4) {
                    0 if !self.is_calm => Err(None),
                    _ => (self.toy.registers(&key)).map_err(|code| Some(code.to_owned())),
                };
                let span = self.dice.below(5_000) as Millis;
                self.arrives_in(span, Arrives::Registered(number, session, end));
            }
            Order::DepositKey(number) => {
                self.notes(format!("wants the key for a seal {number:?}"));
                self.is_new(number)?;
                if !T::Feature::SEALS {
                    return Err(Promise::ItSealsOnlyIfItMay);
                }
                let Some(page) = self.page.as_ref().map(|page| page.number) else {
                    self.events.push_back(Event::DepositKey(number, None));
                    return Ok(());
                };
                self.under_way.insert(number);
                let span = self.dice.below(50) as Millis;
                self.arrives_in(span, Arrives::DepositKey(number, page));
            }
            Order::Keep { key, about, value } => {
                self.notes(format!("keeps {key:?}"));
                self.keeps(key, about, value)?;
            }
            Order::Find(key) if key.place == Place::Sealed => {
                let opens = self.store_opens_at();
                if opens <= self.now.steady {
                    self.finds(key);
                } else {
                    self.arrives_in(opens - self.now.steady, Arrives::Found(key));
                }
            }
            Order::Find(key) => self.finds(key),
            Order::Shows(number, shown) => match &mut self.page {
                Some(page) if page.number == number => page.shown = Some(shown),
                _ => return Err(Promise::ThePageIsTheOpenOne),
            },
            Order::Ends(number, _) => {
                self.notes(format!("ends page {number}"));
                if self.page.take_if(|page| page.number == number).is_none() {
                    return Err(Promise::ThePageIsTheOpenOne);
                }
                self.portraits.clear();
                self.rules = None;
                self.events.push_back(Event::Closed(number));
                self.closes_androids_pages(|_| true);
                self.facts_may_differ();
            }
            Order::TakeBack(number) => {
                self.notes(format!("takes {number:?} back"));
                if self.questions.get(&number).is_some_and(|its| !its.is_out) {
                    self.questions.remove(&number);
                    let not_sent = Event::Answered(number, Err(Failure::NotSent));
                    self.events.push_back(not_sent);
                }
            }
            Order::Calls(what) => {
                self.notes(format!("calls the person to {what:?}"));
                if self.in_front {
                    self.called = Some(what);
                }
            }
            Order::Hire(hire) => {
                self.notes(format!("hires with {hire:?}"));
                self.is_a_touch()?;
                if self.facts.hires.is_none() {
                    return Err(Promise::ItHiresOnlyWhenTheLastOnesAreKnown);
                }
                self.hiring.hires(hire, self.now);
                self.facts_may_differ();
            }
            Order::HireAgain(key) => {
                self.notes(format!("hires with {key} again"));
                self.is_a_touch()?;
                self.hiring.hires_again(key, self.now);
                self.facts_may_differ();
            }
            Order::HireSeen(key) => {
                self.notes(format!("the hire {key} was seen"));
                self.hiring.was_seen(key, self.now);
                self.facts_may_differ();
            }
            Order::Owes(computer, what) => {
                self.notes(format!("owes {computer:?} {what:?}"));
                if !may_be_ordered(&what) {
                    return Err(Promise::ItOwesOnlyWhatItMay);
                }
                let number = self.next();
                let key = self.facts.computer(computer).map(|its| its.key.clone());
                let number = key.and_then(|key| self.owing.owes(&key, what, number));
                if let Some(number) = number {
                    let span = self.dice.below(5_000) as Millis;
                    self.arrives_in(span, Arrives::Owed(number));
                    self.facts_may_differ();
                }
            }
            Order::SawNotices(saw) => {
                self.notes(format!("says what the person sees: {saw:?}"));
                if self.page.is_none() || !self.facts.in_front {
                    return Err(Promise::OnlyWhatIsShownIsSeen);
                }
                if let Some(its) = self.facts.computer(saw.computer) {
                    (self.toy.saw_notices(&its.key, &saw)).map_err(Promise::ItsOwn)?;
                }
            }
            Order::Tells(told) => {
                self.notes(format!("tells the app {told:?}"));
                if !T::Feature::TELLS.contains(&told.kind()) {
                    return Err(Promise::ItTellsOnlyWhatIsItsOwn);
                }
                self.told.hears(told);
                self.facts_may_differ();
            }
            Order::ServiceRules(number, computer) => {
                if self.page.as_ref().is_none_or(|page| page.number != number) {
                    return Err(Promise::ThePageIsTheOpenOne);
                }
                let Some(computer) = computer else {
                    self.notes("needs no rules any more".to_owned());
                    self.rules = None;
                    self.facts_may_differ();
                    return Ok(());
                };
                if (self.rules.as_ref()).is_none_or(|rules| rules.computer != computer) {
                    self.notes("wants to know the rules of a computer".to_owned());
                    self.rules = Some(ServiceRules {
                        computer: computer.clone(),
                        rules: self.last_rules.get(&computer).cloned().unwrap_or_default(),
                    });
                    self.facts_may_differ();
                    let span = self.dice.below(3_000) as Millis;
                    self.arrives_in(span, Arrives::Rules(number, computer, true));
                }
            }
            // The question lies over the page until the person has answered it.
            Order::GoTo(GoTo::Removal {
                computer,
                module,
                id,
            }) => {
                self.notes(format!("leads to the removal of {id}"));
                let rule = Rule {
                    computer,
                    module,
                    id,
                };
                if let Some(page) = &mut self.page {
                    page.is_on_top = false;
                    let number = page.number;
                    let is_yes = self.is_calm || !self.dice.once_in(3);
                    let span = self.dice.below(10_000) as Millis;
                    self.arrives_in(span, Arrives::Answered(number, rule, is_yes));
                    self.facts_may_differ();
                }
            }
            Order::ReadsRoom(room, mark) => {
                self.notes(format!("wants {room:?} read again: {mark}"));
                self.toy.reads_the_room(&room, mark);
            }
            Order::ReadsWork(fonso, work) => self.toy.reads_the_work(&fonso, &work),
            Order::ReviewSeen(_) => {}
            Order::GoTo(_)
            | Order::ResetIsRead(_)
            | Order::PermissionsMayDiffer(_)
            | Order::ApprovalKeyFront(..)
            | Order::AskApprovalKeyAgain(..)
            | Order::ReadVaultHold(..)
            | Order::Note(_) => {}
        }
        Ok(())
    }

    fn signs_by_tap(
        &mut self,
        computer: ComputerId,
        session: Session,
        grant: &phone_signed::ChoiceGrant,
    ) -> SignEnd {
        let no = SignEnd::NotPossible(NoCheck::Other);
        let Some(its) = self
            .facts
            .computer(computer)
            .filter(|its| its.session == Some(session))
        else {
            return no;
        };
        let Some(key) = &its.tap_key else {
            return no;
        };
        let names_it = its.machine.as_deref().is_some_and(|machine| {
            grant
                .permission()
                .computers
                .iter()
                .any(|its| its.machine_id == machine)
        });
        if !names_it {
            return no;
        }
        let now = match its.clock_ahead {
            Some(ahead) => phone_signed::Now {
                ms: self.now.steady.saturating_add(ahead),
                by: phone_signed::Clock::Computer,
            },
            None => phone_signed::Now {
                ms: self.now.real,
                by: phone_signed::Clock::Phone,
            },
        };
        match phone_signed::sign_by_tap(grant, key, now) {
            Ok(signing) => self.toy.signs_by_tap(signing.bytes()),
            Err(_) => no,
        }
    }

    /// How long the person takes for Android's prompt. `None` when they get none, because they don't see the page or have one already.
    fn is_prompted(&mut self) -> Option<Millis> {
        let span = self.dice.below(20_000) as Millis;
        let mut coming = self.arrives.values();
        let has_one = coming.any(|its| {
            matches!(
                its,
                Arrives::Signed(..) | Arrives::Checked(..) | Arrives::Android(..)
            )
        });
        let is_seen = self.page.as_ref().is_some_and(|page| page.is_on_top);
        (is_seen && self.in_front && !self.is_asked_elsewhere && !has_one).then_some(span)
    }

    /// Closes Android's page a moment later. What was done on it by then is done.
    fn closes_androids_pages(&mut self, is_it: impl Fn(Number) -> bool) {
        let open = |what: &Arrives| matches!(what, Arrives::Android(number, _) if is_it(*number));
        let its = self.arrives.extract_if(.., |_, what| open(what));
        let its: Vec<Arrives> = its.map(|(_, what)| what).collect();
        for what in its {
            let Arrives::Android(number, what) = what else {
                continue;
            };
            self.notes(format!("Android closes the page {number:?}"));
            let end = match self.dice.once_in(3) {
                true => self.androids_page_ends(what),
                false => AndroidEnd::Cancelled,
            };
            self.under_way.remove(&number);
            self.events.push_back(Event::Android(number, end));
        }
    }

    /// The person does something on Android's page, or it goes wrong.
    fn androids_page_ends(&mut self, what: AskAndroid) -> AndroidEnd {
        let end = match (self.dice.below(10), &what) {
            _ if self.is_calm => None,
            (0, _) => Some(AndroidEnd::Cancelled),
            (1, _) => Some(AndroidEnd::Failed),
            (2, AskAndroid::Passkey(_)) => Some(AndroidEnd::NotOnThisPhone),
            // A new one is made whatever is there already.
            (3, AskAndroid::Passkey(ask)) if !matches!(ask.which, Which::New { .. }) => {
                Some(AndroidEnd::NoneThere)
            }
            _ => None,
        };
        let end = end.unwrap_or_else(|| match what {
            AskAndroid::Passkey(ask) => match self.toy.has_a_passkey(&ask) {
                None => AndroidEnd::NoneThere,
                Some((credential, value)) => AndroidEnd::Passkey {
                    credential,
                    gave: match self.dice.below(8) {
                        0 if !self.is_calm => PasskeyGave::Nothing,
                        1 if !self.is_calm => PasskeyGave::CannotLock,
                        _ => PasskeyGave::Value(WipedBytes::new(value)),
                    },
                },
            },
            AskAndroid::SaveFile { name, bytes } => {
                self.toy.saves_a_file(&name, bytes.bytes());
                AndroidEnd::Saved
            }
            AskAndroid::OpenFile { most } => match self.toy.chooses_a_file(&mut self.dice) {
                None => AndroidEnd::Cancelled,
                Some(mut bytes) => {
                    bytes.truncate(most.saturating_add(1));
                    AndroidEnd::Opened(WipedBytes::new(bytes))
                }
            },
        });
        self.notes(format!("Android's page has ended: {end:?}"));
        end
    }

    /// When the store's key opens, after the start of the app.
    fn store_opens_at(&mut self) -> Millis {
        let now = self.now.steady;
        *(self.unsealed_at).get_or_insert_with(|| now + self.dice.below(2_000) as Millis)
    }

    /// It's open now, and whoever has waited for it finds what is there.
    fn store_is_open(&mut self) {
        let now = self.now.steady;
        self.unsealed_at = Some(self.unsealed_at.map_or(now, |at| at.min(now)));
        let waits = |what: &mut Arrives| matches!(what, Arrives::Found(_));
        let found = self.arrives.extract_if(.., |_, what| waits(what));
        for (_, what) in found.collect::<Vec<_>>() {
            if let Arrives::Found(key) = what {
                self.finds(key);
            }
        }
    }

    fn finds(&mut self, key: Key) {
        let found = match self.kept.get(&key) {
            None => Found::Nothing,
            Some(_) if self.broken.contains(&key) => Found::Unreadable,
            Some((_, value)) => Found::Value(value.clone()),
        };
        self.events.push_back(Event::Found(key, found));
    }

    fn shows_portraits(&mut self, portraits: Vec<Portrait>) {
        self.notes(format!("shows {} pictures", portraits.len()));
        let before = std::mem::take(&mut self.portraits);
        for portrait in portraits {
            let known = before.iter().find(|(its, _)| *its == portrait);
            let face = known.map(|(_, face)| face.clone()).unwrap_or_default();
            // Some are never drawn: the computer that has one is gone, or this version of the app can't draw it.
            if known.is_none() && !self.dice.once_in(3) {
                let span = self.dice.below(3_000) as Millis;
                self.arrives_in(span, Arrives::Portrait(portrait.clone()));
            }
            self.portraits.push((portrait, face));
        }
        self.facts_may_differ();
    }

    fn keeps(&mut self, key: Key, about: Option<ComputerId>, value: Option<Vec<u8>>) -> Step {
        if key.place == Place::Sealed && self.store_opens_at() > self.now.steady {
            return Ok(());
        }
        self.broken.remove(&key);
        let Some(value) = value else {
            self.kept.remove(&key);
            return Ok(());
        };
        let about = match about {
            // It's unpaired by now.
            Some(id) if self.facts.computer(id).is_none() => return Ok(()),
            Some(id) => self.facts.computer(id).map(|its| its.key.clone()),
            None => None,
        };
        if key.place != Place::Passing {
            let others =
                (self.kept.iter()).filter(|(its, _)| its.place != Place::Passing && **its != key);
            let others: usize = others
                .map(|(key, (_, value))| key.name.len() + value.len())
                .sum();
            if others + key.name.len() + value.len() > T::Feature::LASTS {
                return Err(Promise::LastingThingsAreSmall);
            }
        }
        self.kept.insert(key, (about, value));
        Ok(())
    }

    fn taps(&mut self, tap: Tap) -> Step {
        self.notes(format!("taps {:?}: {:?}", tap.number, tap.change));
        self.is_new(tap.number)?;
        if let Change::Call { call, .. } = &tap.change {
            self.is_listed(call, Kind::Change)?;
            if !T::Feature::CHANGES.contains(&(call.service, call.operation)) {
                return Err(Promise::CallsAreListed);
            }
        }
        let may_go_again = match &tap.change {
            Change::Call { call, .. } => self.toy.may_go_again(call),
            Change::Known(_) => false,
        };
        if !may_go_again {
            self.is_a_touch()?;
        }
        self.under_way.insert(tap.number);
        let chance = if self.is_calm { 9 } else { self.dice.below(10) };
        let its = self.facts.computer(tap.computer);
        let there = its.filter(|its| its.session.is_some());
        let Some(key) = there.map(|its| its.key.clone()).filter(|_| chance > 0) else {
            let span = self.dice.below(30_000) as Millis;
            let end = match self.is_calm || !self.dice.once_in(3) {
                true => TapEnd::NotSent,
                false => TapEnd::NotStored {
                    is_full: self.dice.once_in(2),
                },
            };
            self.arrives_in(span, Arrives::Tapped(tap.number, end));
            return Ok(());
        };
        let end = match chance {
            // Its answer is lost, whether or not it has run.
            1 => TapEnd::MayHaveRun,
            2 => {
                self.is_changed(&key, &tap.change);
                TapEnd::MayHaveRun
            }
            3 => ended(Said::Refused("not_allowed")),
            _ => ended(self.is_changed(&key, &tap.change)),
        };
        let span = self.dice.below(5_000) as Millis;
        self.arrives_in(span, Arrives::Tapped(tap.number, end));
        Ok(())
    }

    /// Something that only the person may do. Each touch leads to one such thing at most.
    fn is_a_touch(&mut self) -> Step {
        self.touches = (self.touches.checked_sub(1)).ok_or(Promise::TapsAreSentOnce)?;
        Ok(())
    }

    // The hires

    fn finds_the_hires(&mut self) {
        let span = self.dice.below(3_000) as Millis;
        self.arrives_in(span, Arrives::HiresFound);
    }

    /// Does what `phone_changes` wants for them, by chance well or badly.
    fn hires_go_on(&mut self) {
        while let Some(wanted) = self.hiring.next() {
            match wanted {
                Wanted::Store(command, line, instead_of) => {
                    let trouble = match self.dice.below(16) {
                        0 if !self.is_calm => Some(StorageTrouble::Full),
                        1 if !self.is_calm => Some(StorageTrouble::Other),
                        _ => None,
                    };
                    if trouble.is_none() {
                        self.hiring.writes(line, instead_of, self.now.steady);
                    }
                    let span = self.dice.below(100) as Millis;
                    self.arrives_in(span, Arrives::HireStored(command, trouble));
                }
                Wanted::Send(change, computer, call) => {
                    self.notes(format!("a hire goes out: {}", call.params));
                    let chance = if self.is_calm { 9 } else { self.dice.below(10) };
                    let outcome = match chance {
                        0 => Outcome::DidNotRun(WhyNot::NotReady),
                        1 => Outcome::Unknown,
                        2 | 3 => {
                            self.toy.changes(&computer, &call);
                            Outcome::Unknown
                        }
                        _ => Outcome::Ran(match answered(self.toy.changes(&computer, &call)) {
                            Ok(body) => Answer::Body(body),
                            Err(Failure::Refused {
                                code,
                                detail,
                                message,
                            }) => Answer::Refused {
                                code,
                                detail,
                                message,
                            },
                            Err(_) => unreachable!("a computer answers or refuses"),
                        }),
                    };
                    let span = self.dice.below(20_000) as Millis;
                    self.arrives_in(span, Arrives::Hired(change, outcome));
                }
            }
        }
    }

    fn is_changed(&mut self, computer: &ComputerKey, change: &Change) -> Said {
        match change {
            Change::Call { call, .. } => self.toy.changes(computer, call),
            Change::Known(tap) => self.toy.changes_what_is_known(computer, tap),
        }
    }

    // The computers

    /// Sends the questions and watches that have waited until their computer had room for another one.
    fn gives_places(&mut self) {
        let sessions: Vec<Session> = self
            .facts
            .computers
            .iter()
            .filter_map(|its| its.session)
            .collect();
        for session in sessions {
            let questions = self.questions.iter();
            let its = questions.filter(|(_, its)| its.session == session);
            let (out, waits): (Vec<_>, Vec<_>) = its.partition(|(_, its)| its.is_out);
            let free = QUESTIONS.saturating_sub(self.taken.0 + out.len());
            let next: Vec<Number> = waits
                .iter()
                .take(free)
                .map(|(number, _)| **number)
                .collect();
            for number in next {
                self.is_asked(number);
            }
            let watches = self.watches.iter();
            let here = watches.filter(|(_, its)| its.session == session);
            let (always, its): (Vec<_>, Vec<_>) =
                here.partition(|(_, its)| is_always::<T>(&its.call));
            let always = always.into_iter().filter(|(_, its)| !its.is_open);
            let always: Vec<Number> = always.map(|(number, _)| *number).collect();
            let its = its.into_iter();
            let (open, waits): (Vec<_>, Vec<_>) = its.partition(|(_, its)| its.is_open);
            let free = WATCHES.saturating_sub(self.taken.1 + open.len());
            let next: Vec<Number> = waits
                .iter()
                .take(free)
                .map(|(number, _)| **number)
                .collect();
            for number in always.into_iter().chain(next) {
                self.is_watched(number);
            }
        }
        let out = self.fetches.values().filter(|(.., is_out)| *is_out).count();
        let waits = self.fetches.iter().filter(|(_, (.., is_out))| !is_out);
        let next = waits.take(FETCHES.saturating_sub(out));
        for number in next.map(|(number, _)| *number).collect::<Vec<_>>() {
            self.is_fetched(number);
        }
    }

    fn is_fetched(&mut self, number: Number) {
        let Some((path, patience, is_out)) = self.fetches.get_mut(&number) else {
            return;
        };
        *is_out = true;
        let (path, patience) = (path.clone(), *patience);
        let quick = self.dice.below(800) as Millis;
        let chance = if self.is_calm { 9 } else { self.dice.below(8) };
        let answer = self.toy.fetches(&path);
        let status = |status| {
            Ok(Fetched {
                status,
                body: b"nothing that anybody can read".to_vec(),
            })
        };
        let (span, end) = match chance {
            0 => (patience, Err(Failure::TooSlow)),
            1 => (quick, Err(Failure::Lost)),
            2 => (quick, status(503)),
            3 => (quick, status(302)),
            4 => (quick * 30, Ok(answer)),
            _ => (quick, Ok(answer)),
        };
        let (span, end) = match span > patience {
            true => (patience, Err(Failure::TooSlow)),
            false => (span, end),
        };
        self.arrives_in(span, Arrives::Fetched(number, end));
    }

    fn is_asked(&mut self, number: Number) {
        let Some(question) = self.questions.get_mut(&number) else {
            return;
        };
        question.is_out = true;
        let (call, patience) = (question.call.clone(), question.patience);
        let session = question.session;
        let Some(key) = (self.facts.computer_in(question.session)).map(|its| its.key.clone())
        else {
            return;
        };
        let quick = self.dice.below(500) as Millis;
        let chance = match (self.is_calm, self.loses_answers) {
            (true, _) => 11,
            (_, true) => self.dice.below(2),
            _ => self.dice.below(12),
        };
        if matches!(chance, 2 | 3) {
            self.misled.insert(session);
        }
        let (span, result) = match chance {
            0 => (patience, Err(Failure::TooSlow)),
            1 => (quick, Err(Failure::Lost)),
            2 => (quick, answered(Said::Refused("busy"))),
            // Somebody else's answer, half of one, or nothing like it.
            3 => (quick, Ok(wrong(&mut self.dice))),
            4 => (quick * 30, answered(self.toy.answers(&key, &call))),
            5 => {
                let second = Arrives::Answer(number, answered(self.toy.answers(&key, &call)));
                self.arrives_in(quick + 1, second);
                (quick, answered(self.toy.answers(&key, &call)))
            }
            _ => (quick, answered(self.toy.answers(&key, &call))),
        };
        let (span, result) = match span > patience {
            true => (patience, Err(Failure::TooSlow)),
            false => (span, result),
        };
        self.arrives_in(span, Arrives::Answer(number, result));
    }

    fn is_watched(&mut self, number: Number) {
        if let Some(watch) = self.watches.get_mut(&number) {
            watch.is_open = true;
            // Its first frame comes after the word that it stands.
            watch.said = Some(Vec::new());
        }
        let quick = self.dice.below(500) as Millis;
        let is_refused = self.dice.once_in(8) && !self.is_calm;
        let its = self.watches.get(&number);
        if is_refused {
            self.misled.extend(its.map(|its| its.session));
        }
        let never = its.and_then(|its| {
            let computer = self.facts.computer_in(its.session)?;
            self.toy.refuses(&computer.key, &its.call)
        });
        let what = match (is_refused, never) {
            (true, _) => Arrives::Refused(number, "busy"),
            (false, Some(code)) => Arrives::Refused(number, code),
            (false, None) => Arrives::Stands(number),
        };
        self.arrives_in(quick, what);
    }

    /// Each watch that stands says how things are, if that's another thing than before.
    fn watches_say(&mut self) {
        let is_waiting = |number: Number| {
            let mut coming = self.arrives.values();
            coming.any(|what| matches!(what, Arrives::Stands(its) | Arrives::Refused(its, _) if *its == number))
        };
        let open = self.watches.iter().filter(|(_, its)| its.is_open);
        let stands: Vec<Number> = (open.map(|(number, _)| *number))
            .filter(|number| !is_waiting(*number))
            .collect();
        for number in stands {
            let Some(watch) = self.watches.get_mut(&number) else {
                continue;
            };
            let Some(computer) = self.facts.computer_in(watch.session) else {
                continue;
            };
            if let Some(code) = self.toy.ends(&computer.key, &watch.call) {
                self.watches.remove(&number);
                let ended = Event::WatchEnded(number, Err(refused(code)));
                self.events.push_back(ended);
                continue;
            }
            let frame = self.toy.frame(&computer.key, &watch.call);
            if let Some(frame) = frame.filter(|frame| watch.said.as_ref() != Some(frame)) {
                watch.said = Some(frame.clone());
                let is_wrong = !self.is_calm && self.dice.once_in(15);
                if is_wrong {
                    self.misled.insert(watch.session);
                }
                let frame = match is_wrong {
                    true => wrong(&mut self.dice),
                    false => frame,
                };
                self.events.push_back(Event::Frame(number, frame));
            }
        }
    }

    // The end

    /// Nothing goes wrong from now on. After a while, everything has to be right.
    fn calms_down(&mut self) -> Step {
        if self.is_still && self.dice.once_in(2) {
            // The last thing that goes wrong is the reading of a new page. Without this, a page that gives up after it would mostly be
            // saved by a new session or by the next change.
            self.notes("no answer comes any more".to_owned());
            self.loses_answers = true;
            self.opens();
            self.passes(20_000)?;
        }
        self.notes("everything calms down".to_owned());
        self.is_calm = true;
        self.taken = (0, 0);
        self.is_asked_elsewhere = false;
        self.in_front = true;
        for at in 0..self.computers.len() {
            let session = self.next();
            let its = &mut self.computers[at];
            if its.is_paired {
                // Mostly a new session. When the old one goes on, a feature has to ask again by itself for what was lost in it.
                let stays =
                    self.is_still && its.session.is_some_and(|its| !self.misled.contains(&its));
                if !stays {
                    its.session = Some(session);
                }
                its.offers = everything();
            }
        }
        if let Some(page) = &mut self.page {
            page.is_on_top = true;
        }
        self.facts_may_differ();
        self.passes(CALM / 2)?;
        self.heard = 0;
        self.passes(CALM)?;
        if self.heard > CALM_EVENTS {
            return Err(Promise::ItComesToRest);
        }
        // A feature that reads once in a while, on a timer, may be waiting for an answer just now.
        for _ in 0..100 {
            if self.questions.is_empty() && self.fetches.is_empty() {
                break;
            }
            self.passes(100)?;
        }
        let is_waiting = !self.questions.is_empty() || !self.fetches.is_empty();
        if is_waiting || !self.under_way.is_empty() {
            return Err(Promise::NothingWaitsInTheEnd);
        }
        if let Some(page) = &self.page {
            let Some(shown) = &page.shown else {
                return Err(Promise::NothingWaitsInTheEnd);
            };
            let is_right = self.toy.is_right(&page.what, shown, &self.facts);
            is_right.map_err(Promise::ItsOwn)?;
        }
        self.leaves();
        self.settle()
    }
}

fn is_always<T: Toy>(call: &Call) -> bool {
    T::Feature::ALWAYS == Some((call.service, call.operation))
}

fn refused(code: &str) -> Failure {
    Failure::Refused {
        code: code.to_owned(),
        detail: None,
        message: None,
    }
}

fn answered(said: Said) -> Result<Vec<u8>, Failure> {
    let (code, detail, message) = match said {
        Said::Body(body) => return Ok(body),
        Said::Refused(code) => (code, None, None),
        Said::RefusedWith {
            code,
            detail,
            message,
        } => (code, detail, message),
    };
    Err(Failure::Refused {
        code: code.to_owned(),
        detail,
        message,
    })
}

fn ended(said: Said) -> TapEnd {
    match answered(said) {
        Ok(body) => TapEnd::Done(body),
        Err(Failure::Refused {
            code,
            detail,
            message,
        }) => TapEnd::Refused {
            code,
            detail,
            message,
        },
        Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
            TapEnd::MayHaveRun
        }
    }
}

fn everything() -> Offers {
    Offers::new(offered(|_| true), true)
}

/// The operations of the table at the places that `is_there` names.
fn offered(is_there: impl Fn(usize) -> bool) -> Vec<(&'static str, &'static str)> {
    let all = OPERATIONS
        .iter()
        .enumerate()
        .filter(|(at, _)| is_there(*at));
    all.map(|(_, (service, operation, _))| (*service, *operation))
        .collect()
}

/// A body that isn't what was asked for.
fn wrong(dice: &mut Dice) -> Vec<u8> {
    let bodies: [&[u8]; 6] = [
        b"",
        b"{",
        b"{}",
        b"[]",
        b"null",
        br#"{"result":{"what":7}}"#,
    ];
    dice.one_of(&bodies).copied().unwrap_or_default().to_vec()
}

/// What a library could offer: the usual kind of [`Facts::default`], and two more.
fn creatures() -> Arc<[Offered]> {
    let more =
        [("creature.sprouts", 4), ("creature.small-robots", 2)].map(|(kind, version)| Offered {
            kind: kind.into(),
            version,
            versions: (1..=version).collect(),
        });
    (Facts::default().creatures.iter().cloned())
        .chain(more)
        .collect()
}
