//! A world around the keeper: computers, a network, a phone that Android stops, and a person.
//!
//! It has three parts.
//!
//! - **The computers** ([`Machine`]) hold a version of each thing, which is all that this world knows of its content.
//!   They serve watches and readings by the rules of the real services, or misbehave as their [`Conduct`] says.
//! - **The phone** does what the keeper says, as a driver would, holds the version it knows of each thing, and hands
//!   everything that arrives to the keeper. It measures the patience of each reading as the library does, see
//!   `arrivals`. It refuses to do what makes no sense, such as opening a watch twice.
//! - **The rules** ([`World::check`]) are looked at after every single event.
//!
//! A test changes the world (a network, a conduct, a page) and lets the time pass with [`World::run`]. Nothing happens
//! between two moments, so an hour in which nothing happens costs nothing.
//!
//! A new thing in the keeper's table needs a line in [`Machine::first_notice`], and nothing else here.

use std::collections::{BTreeMap, BTreeSet};

use phone_link::{
    Action, ComputerId, Event, FonsoNumber, Keeper, LinkId, Millis, Rank, ReadingId, Refusal,
    Standing, Thing, Wanted, WatchEnd, WatchId,
};

use crate::arrivals::{Arrivals, Clock};
use crate::support::{MINUTE, Random, SECOND};

/// The things that are wanted from every computer.
pub const ALWAYS: [Thing; 7] = [
    Thing::Questions,
    Thing::Approvals,
    Thing::Fleet,
    Thing::Names,
    Thing::Places,
    Thing::OwnProof,
    Thing::Rooms,
];

/// Those of them that have a watch.
pub const WATCHED: [Thing; 6] = [
    Thing::Questions,
    Thing::Approvals,
    Thing::Fleet,
    Thing::Names,
    Thing::Places,
    Thing::Rooms,
];

type Key = (ComputerId, Thing);

// ---------------------------------------------------------------------------------------------------------------------
// The computers

/// What a computer does when somebody wants to watch or read something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conduct {
    pub watch: OnWatch,
    pub read: OnRead,
    /// Nobody can read its notices.
    pub garbled: bool,
    /// In how many pages an answer comes.
    pub pages: u32,
    /// How long each page of an answer takes to arrive, piece by piece.
    pub arrives: Millis,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OnWatch {
    Serve,
    Refuse(WatchEnd),
    /// Serves it, and ends it after this time.
    EndAfter(Millis, WatchEnd),
    /// Neither serves nor refuses it, until it behaves well again.
    Hang,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OnRead {
    /// Answers after this time.
    Answer(Millis),
    Refuse(Refusal),
    /// The connection swallows it, and the phone is told so.
    Fail,
    /// Never answers.
    Hang,
}

/// What a computer does that is well.
pub const GOOD: Conduct = Conduct {
    watch: OnWatch::Serve,
    read: OnRead::Answer(0),
    garbled: false,
    pages: 1,
    arrives: 0,
};

struct Machine {
    reachable: bool,
    /// How long a word takes from here to the phone or back.
    delay: Millis,
    conduct: Conduct,
    /// Things for which it behaves in another way.
    especially: BTreeMap<Thing, Conduct>,
    /// The version of each thing. A thing that never changed has version 1.
    truth: BTreeMap<Thing, u64>,
    /// The watches it serves.
    served: BTreeMap<WatchId, Thing>,
    /// The watches it neither serves nor refuses.
    hanging: Vec<(SessionNo, WatchId)>,
    /// It has refused something that it offers again when it is well.
    owes_operations: bool,
    /// It has said that something is too large, which counts until the next session.
    owes_session: bool,
}

impl Machine {
    fn conduct(&self, thing: Thing) -> Conduct {
        *self.especially.get(&thing).unwrap_or(&self.conduct)
    }

    fn truth(&self, thing: Thing) -> u64 {
        *self.truth.get(&thing).unwrap_or(&1)
    }

    /// The first notice of a watch, if there is one at once.
    fn first_notice(&self, thing: Thing, cursor: Option<u64>) -> Option<Content> {
        let truth = self.truth(thing);
        match thing {
            Thing::Places => Some(Content::Hint),
            Thing::Names => (cursor != Some(truth)).then_some(Content::Hint),
            Thing::Fleet => (cursor != Some(truth)).then_some(Content::Rows(truth)),
            // It names the version that is there, whatever the phone has.
            Thing::Board(_) => Some(Content::Version(truth)),
            // A room that can be watched from the beginning is like a list. The one that can't has tests of its own.
            Thing::Questions | Thing::Approvals | Thing::Rooms | Thing::Room(_) => match cursor {
                None => Some(Content::Resync),
                // A cursor that is far behind is too old for the service.
                Some(held) if held + 5 < truth => Some(Content::Resync),
                Some(held) => (held != truth).then_some(Content::Rows(truth)),
            },
            Thing::OwnProof
            | Thing::SenderKeys
            | Thing::NextBoard(_)
            | Thing::Details(_)
            | Thing::Permissions => {
                unreachable!("it has no watch")
            }
        }
    }

    /// The notice when a thing has changed.
    fn next_notice(&self, thing: Thing) -> Content {
        match thing {
            Thing::Places | Thing::Names => Content::Hint,
            Thing::Board(_) => Content::Version(self.truth(thing)),
            _ => Content::Rows(self.truth(thing)),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Content {
    /// Something has changed.
    Hint,
    /// This version is there now.
    Version(u64),
    /// The whole list has to be read.
    Resync,
    /// Brings the phone to this version.
    Rows(u64),
    Unreadable,
}

// ---------------------------------------------------------------------------------------------------------------------
// The phone

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SessionNo(u64);

struct Session {
    computer: ComputerId,
    link: LinkId,
    /// It still carries words.
    alive: bool,
    /// The phone has it for alive.
    known: bool,
    /// A service of the computer has said something in it.
    has_spoken: bool,
    /// Words arrive in the order in which they were sent.
    last_arrival: Millis,
    /// The long answers. They hold up no other word.
    arrivals: Arrivals<Word>,
    keys: KeysRead,
}

/// Whether the computer's keys for alerts may be read in a session.
#[derive(Clone, Copy, Debug)]
struct KeysRead {
    /// They haven't been read, or the caller has asked for the one more reading.
    owed: bool,
    /// The caller has asked for it while the first reading was under way.
    owed_after: bool,
    /// The caller has asked for it.
    again: bool,
    /// The computer has refused, so they aren't read any more unless it offers other operations.
    refused: bool,
}

struct Link {
    computer: ComputerId,
    session: Option<SessionNo>,
    dialing: bool,
}

struct OpenReading {
    computer: ComputerId,
    thing: Thing,
    session: SessionNo,
    /// The list had to be read when it began, so it has to be again if this one brings nothing.
    pays: bool,
    /// Runs since its last page was asked for.
    clock: Clock,
    /// How many pages were asked for.
    pages: u32,
}

/// What the phone holds of a thing.
#[derive(Clone, Debug, Default)]
struct Held {
    version: Option<u64>,
    /// Notices can't bring it up to date.
    must_read: bool,
    /// The session in which it was read last.
    read_in: Option<SessionNo>,
    /// A notice that asks for a reading, and none has begun since.
    hinted: bool,
    last_read: Option<Millis>,
    /// When it was last to be read and there was nothing to ask for.
    last_empty: Option<Millis>,
    /// The version was read, and no watch can go on from it.
    no_cursor: bool,
}

/// Where the app is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Front { since: Millis },
    Back { since: Millis },
}

/// How a computer has stood, by the actions and by what this world knows itself.
#[derive(Clone, Debug)]
struct Seen {
    standing: Option<Standing>,
    /// When something last came from it, or when the phone began to listen, whichever is later.
    heard: Millis,
    /// When the phone last lost a session with it.
    lost: Millis,
    /// When it has announced a restart, and whether there was a new session since.
    restart: Option<(Millis, bool)>,
}

/// What the keeper has asked for.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    pub watches: BTreeMap<Thing, u32>,
    pub readings: BTreeMap<Thing, u32>,
    pub pages: u32,
    /// The readings for which there was nothing to ask. They aren't among `readings`.
    pub empty: u32,
    pub checks: u32,
    pub links: u32,
    /// How often the account connection was opened, and how often it was checked.
    pub accounts: u32,
    pub account_checks: u32,
}

impl Tally {
    /// Everything that costs a round trip to a computer in a session.
    pub fn requests(&self) -> u32 {
        self.watches.values().sum::<u32>() + self.readings.values().sum::<u32>() + self.pages
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The world

enum Happening {
    Dialed(LinkId),
    AtComputer(SessionNo, Request),
    AtPhone(SessionNo, Word),
    /// The long answer that is arriving in this session may be there as a whole.
    Whole(SessionNo),
    /// The patience of this page of a reading may be used up.
    Deadline(ReadingId, u32),
}

#[derive(Clone, Copy, Debug)]
enum Request {
    Watch(WatchId, Thing, Option<u64>),
    EndWatch(WatchId, WatchEnd),
    Read(ReadingId, Thing),
    /// The answer has been made. It can be older than what a notice has said meanwhile.
    Answer(ReadingId, Thing, u64, u32),
    Check,
}

#[derive(Clone, Copy, Debug)]
enum Word {
    SessionDown,
    Restarting,
    Alive,
    OperationsChanged,
    Notice(WatchId, Content),
    WatchEnded(WatchId, WatchEnd),
    Answer(ReadingId, Thing, u64, u32),
    Refused(ReadingId, Refusal),
    Failed(ReadingId),
    TooSlow(ReadingId),
}

pub struct World {
    pub now: Millis,
    pub random: Random,
    keeper: Keeper,

    agenda: BTreeMap<(Millis, u64), Happening>,
    last_number: u64,
    /// How long a check takes to find out that a session is dead.
    pub check_takes: Millis,
    network: bool,
    machines: BTreeMap<ComputerId, Machine>,

    pub place: Place,
    /// Android has stopped the app: nothing is handled and no timer runs.
    stopped: bool,
    /// When it last went on.
    went_on: Millis,
    inbox: Vec<(SessionNo, Word)>,
    /// What has become of the network while the app was stopped.
    missed: Option<Event>,
    /// Since when the phone knows that it has no network.
    gone_since: Option<Millis>,
    /// The keeper has said so, too.
    offline: bool,
    /// What the phone tells the keeper after it has done all actions.
    answers: Vec<Event>,
    signed_in: bool,
    /// The connection to the account's service is open.
    account: bool,
    /// The phone may show notifications.
    pub alerts: bool,
    links: BTreeMap<LinkId, Link>,
    sessions: BTreeMap<SessionNo, Session>,
    watches: BTreeMap<WatchId, (Key, SessionNo)>,
    readings: BTreeMap<ReadingId, OpenReading>,
    held: BTreeMap<Key, Held>,
    /// The computers about whose places nobody can ask yet, because no names are there.
    nameless: BTreeSet<ComputerId>,
    paired: Vec<ComputerId>,
    keep: Vec<ComputerId>,
    list: Vec<Wanted>,
    /// When a screen last needed a thing that isn't on the list any more.
    left: BTreeMap<Key, Millis>,
    seen: BTreeMap<ComputerId, Seen>,

    pub tally: Tally,
    pub told: Vec<(Millis, ComputerId, Standing)>,
    pub offline_told: Vec<bool>,
    pub saves: u32,
    /// How many events the keeper has handled.
    pub handled: u64,
    /// All actions in their order, for a failing test.
    pub log: Vec<(Millis, Action)>,
}

impl World {
    /// A world with this many computers, all well and a tenth of a second away. The app has just been started, has the
    /// account and the computers from the disk and nothing else, and is not in front yet.
    pub fn new(computers: u32, seed: u64) -> Self {
        let mut world = Self {
            now: 1_000_000,
            random: Random::new(seed),
            keeper: Keeper::new(seed),
            agenda: BTreeMap::new(),
            last_number: 0,
            check_takes: 0,
            network: true,
            machines: BTreeMap::new(),
            place: Place::Back { since: 1_000_000 },
            stopped: false,
            went_on: 1_000_000,
            inbox: Vec::new(),
            missed: None,
            gone_since: None,
            offline: false,
            answers: Vec::new(),
            signed_in: false,
            account: false,
            alerts: false,
            links: BTreeMap::new(),
            sessions: BTreeMap::new(),
            watches: BTreeMap::new(),
            readings: BTreeMap::new(),
            held: BTreeMap::new(),
            nameless: BTreeSet::new(),
            paired: Vec::new(),
            keep: Vec::new(),
            list: Vec::new(),
            left: BTreeMap::new(),
            seen: BTreeMap::new(),
            tally: Tally::default(),
            told: Vec::new(),
            offline_told: Vec::new(),
            saves: 0,
            handled: 0,
            log: Vec::new(),
        };
        world.sign_in(true);
        world.pair((1..=computers).map(ComputerId).collect());
        world
    }

    /// A world with one computer in which the app is open, everything has been read, and nothing happens.
    pub fn at_rest() -> Self {
        let mut world = Self::new(1, 1);
        world.front();
        world.run(2 * MINUTE);
        assert_eq!(world.keeper.wake_at(), None);
        world.forget_the_past();
        world
    }

    /// Begins to count anew.
    pub fn forget_the_past(&mut self) {
        self.tally = Tally::default();
        self.told.clear();
        self.offline_told.clear();
        self.log.clear();
        self.saves = 0;
    }

    // The person

    /// The phone belongs to an account from now on, or doesn't any more.
    pub fn sign_in(&mut self, signed_in: bool) {
        self.signed_in = signed_in;
        self.tell(Event::SignedIn(signed_in));
    }

    pub fn connect_anew(&mut self, computer: ComputerId) {
        self.tell(Event::ConnectAnew(computer));
    }

    /// The phone may show notifications from now on, or mayn't any more.
    pub fn may_alert(&mut self, alerts: bool) {
        self.alerts = alerts;
        self.tell(Event::Alerts(alerts));
    }

    /// The person has tapped something for which this has to be read at once.
    pub fn must_read(&mut self, computer: ComputerId, thing: Thing) {
        self.held.entry((computer, thing)).or_default().must_read = true;
        self.tell(Event::MustRead(computer, thing));
    }

    /// The computer has other keys by now than those that the phone says it has.
    pub fn has_other_keys(&mut self, computer: ComputerId) {
        let is_read = self.is_read((computer, Thing::SenderKeys));
        if let Some(number) = self.known_session(computer) {
            let keys = &mut self.session(number).keys;
            let is_new = !keys.refused && !keys.again;
            if is_read && is_new {
                keys.again = true;
                keys.owed_after = true;
            } else if !keys.owed && is_new {
                keys.again = true;
                keys.owed = true;
            }
        }
        self.tell(Event::MustRead(computer, Thing::SenderKeys));
    }

    /// A reading of the keys has ended. `None` when there was no answer.
    fn keys_were_read(&mut self, number: SessionNo, thing: Thing, refused: Option<bool>) {
        if thing != Thing::SenderKeys {
            return;
        }
        let keys = &mut self.session(number).keys;
        let owed_after = std::mem::take(&mut keys.owed_after);
        match refused {
            None => {}
            Some(false) => keys.owed = owed_after,
            Some(true) => {
                keys.owed = false;
                keys.refused = true;
            }
        }
    }

    pub fn is_signed_in(&self) -> bool {
        self.signed_in
    }

    pub fn pair(&mut self, computers: Vec<ComputerId>) {
        for id in &computers {
            self.machines.entry(*id).or_insert_with(|| Machine {
                reachable: true,
                delay: 100,
                conduct: GOOD,
                especially: BTreeMap::new(),
                truth: BTreeMap::new(),
                served: BTreeMap::new(),
                hanging: Vec::new(),
                owes_operations: false,
                owes_session: false,
            });
            if !self.paired.contains(id) {
                self.seen.insert(
                    *id,
                    Seen {
                        standing: None,
                        heard: self.now,
                        lost: self.now,
                        restart: None,
                    },
                );
            }
        }
        self.held.retain(|(id, _), _| computers.contains(id));
        self.left.retain(|(id, _), _| computers.contains(id));
        self.seen.retain(|id, _| computers.contains(id));
        self.paired.clone_from(&computers);
        self.tell(Event::Paired(computers));
    }

    pub fn paired(&self) -> &[ComputerId] {
        &self.paired
    }

    /// Opens a page that needs these things, instead of the page before.
    pub fn show(&mut self, list: Vec<Wanted>) {
        for old in &self.list {
            if !list.iter().any(|new| same(new, old)) {
                self.left.insert((old.computer, old.thing), self.now);
            }
        }
        self.list.clone_from(&list);
        self.tell(Event::Wanted(list));
    }

    /// The page of the permissions is left. Everything else stays.
    pub fn leave_the_permissions(&mut self) {
        let mut list = self.list.clone();
        list.retain(|wanted| wanted.thing != Thing::Permissions);
        self.show(list);
    }

    pub fn front(&mut self) {
        if matches!(self.place, Place::Front { .. }) {
            return;
        }
        let was_open = self.is_open();
        self.place = Place::Front { since: self.now };
        self.keep.clear();
        if !was_open {
            // Everything was closed, so nothing is left over from the pages of last time.
            self.left.clear();
        }
        self.grace();
        self.tell(Event::Front);
    }

    pub fn back(&mut self) {
        self.back_with(Vec::new());
    }

    pub fn back_with(&mut self, keep: Vec<ComputerId>) {
        if matches!(self.place, Place::Front { .. }) {
            self.place = Place::Back { since: self.now };
        }
        self.keep.clone_from(&keep);
        let find = Vec::new();
        self.tell(Event::Back { keep, find });
    }

    /// Android stops the app. The computers and the network go on.
    pub fn stop(&mut self) {
        self.stopped = true;
    }

    /// Android lets the app go on. Everything that has come meanwhile is handled in the order in which it came, and
    /// the timers after `timer_after` of it. If the person has come back, that is the news after `front_after`.
    pub fn go_on(&mut self, front_after: Option<usize>, timer_after: usize) {
        self.stopped = false;
        self.went_on = self.now;
        if let Some(event) = self.missed.take() {
            self.tell(event);
        }
        let waiting = std::mem::take(&mut self.inbox);
        let count = waiting.len();
        for (index, (session, word)) in waiting.into_iter().enumerate() {
            if index == timer_after {
                self.tell(Event::Tick);
            }
            if Some(index) == front_after {
                self.front();
            }
            self.arrive(session, word);
        }
        if timer_after >= count {
            self.tell(Event::Tick);
        }
        if front_after.is_some() {
            self.front();
        }
        self.dial_all();
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped
    }

    pub fn waiting_in_the_inbox(&self) -> usize {
        self.inbox.len()
    }

    /// The names of this computer are gone or were never there, so nobody can ask for its places.
    pub fn knows_no_names(&mut self, computer: ComputerId) {
        self.nameless.insert(computer);
    }

    /// The names are there, and the places have to be read because of them.
    pub fn learns_names(&mut self, computer: ComputerId) {
        if self.nameless.remove(&computer) {
            let held = self.held.entry((computer, Thing::Places)).or_default();
            held.must_read = true;
            self.tell(Event::MustRead(computer, Thing::Places));
        }
    }

    // The network

    /// The phone moves to another network. The sessions are dead, and it takes a moment until the phone knows.
    pub fn change_network(&mut self, takes: Millis) {
        self.network = true;
        self.break_sessions(takes);
        self.tell(Event::NetworkChanged);
        self.dial_all();
    }

    /// The phone has another network beside the one before, and the sessions go on.
    pub fn gain_network(&mut self) {
        self.tell(Event::NetworkChanged);
    }

    pub fn lose_network(&mut self) {
        self.network = false;
        self.break_sessions(0);
        self.tell(Event::NetworkGone);
    }

    pub fn has_network(&self) -> bool {
        self.network
    }

    /// Everything that is on its way is lost, and the phone learns it after a while.
    pub fn break_sessions(&mut self, known_after: Millis) {
        for computer in self.paired.clone() {
            self.break_session(computer, known_after);
        }
    }

    pub fn break_session(&mut self, computer: ComputerId, known_after: Millis) {
        if let Some(number) = self.living_session(computer) {
            self.end_session(number);
            self.put(
                self.now + known_after,
                Happening::AtPhone(number, Word::SessionDown),
            );
        }
    }

    // The computers

    pub fn vanish(&mut self, computer: ComputerId, known_after: Millis) {
        self.machine(computer).reachable = false;
        self.break_session(computer, known_after);
    }

    /// The computer says that it restarts. That alone doesn't end the session.
    pub fn announce_restart(&mut self, computer: ComputerId, known_after: Millis) {
        if let Some(number) = self.living_session(computer) {
            let at = self.now + known_after;
            self.put(at, Happening::AtPhone(number, Word::Restarting));
        }
    }

    /// The computer restarts, and is away until it comes back. The phone hears first of the restart or first of the end
    /// of the session, as it happens.
    pub fn restart(&mut self, computer: ComputerId, known_after: Millis) {
        let number = self.living_session(computer);
        if self.random.once_in(2) {
            let sooner = self.random.between(0, known_after);
            self.announce_restart(computer, sooner);
            self.vanish(computer, known_after);
        } else {
            self.vanish(computer, known_after);
            if let Some(number) = number {
                let at = self.now + known_after;
                self.put(at, Happening::AtPhone(number, Word::Restarting));
            }
        }
    }

    pub fn come_back(&mut self, computer: ComputerId) {
        self.machine(computer).reachable = true;
        self.dial_all();
    }

    pub fn delay(&mut self, computer: ComputerId, delay: Millis) {
        self.machine(computer).delay = delay;
    }

    pub fn behave(&mut self, computer: ComputerId, conduct: Conduct) {
        let machine = self.machine(computer);
        machine.conduct = conduct;
        machine.especially.clear();
        self.release(computer);
    }

    pub fn behave_for(&mut self, computer: ComputerId, thing: Thing, conduct: Conduct) {
        self.machine(computer).especially.insert(thing, conduct);
        self.release(computer);
    }

    /// Ends the open watch of a thing with this word.
    pub fn end_watch(&mut self, computer: ComputerId, thing: Thing, end: WatchEnd) {
        let served = &self.machine(computer).served;
        let watch = served.iter().find(|(_, served)| **served == thing);
        if let Some((&watch, _)) = watch {
            self.end_served(computer, watch, end);
        }
    }

    /// The computer refuses the phone for good.
    pub fn refuse_for_good(&mut self, computer: ComputerId) {
        let link = self
            .links
            .iter()
            .find(|(_, link)| link.computer == computer);
        if let Some((&link, _)) = link {
            self.seen.get_mut(&computer).expect("it's paired").restart = None;
            self.tell(Event::LinkRefused(link));
        }
    }

    /// The computer offers other operations now.
    pub fn offer(&mut self, computer: ComputerId) {
        self.machine(computer).owes_operations = false;
        if let Some(number) = self.living_session(computer) {
            self.send(number, Word::OperationsChanged);
        }
    }

    /// A thing changes on its computer.
    pub fn change(&mut self, computer: ComputerId, thing: Thing) {
        let machine = self.machine(computer);
        let version = machine.truth(thing) + 1;
        machine.truth.insert(thing, version);
        let garbled = machine.conduct(thing).garbled;
        let notice = if garbled {
            Content::Unreadable
        } else {
            machine.next_notice(thing)
        };
        let watches: Vec<WatchId> = machine
            .served
            .iter()
            .filter(|(_, served)| **served == thing)
            .map(|(watch, _)| *watch)
            .collect();
        if let Some(number) = self.living_session(computer) {
            for watch in watches {
                self.send(number, Word::Notice(watch, notice));
            }
        }
    }

    /// From now on everything works: the network, the computers, and the app, which is in front.
    pub fn is_well(&mut self) {
        if !self.network {
            self.change_network(0);
        }
        for computer in self.paired.clone() {
            self.delay(computer, 100);
            self.behave(computer, GOOD);
            self.come_back(computer);
            if std::mem::take(&mut self.machine(computer).owes_session) {
                self.break_session(computer, 0);
            }
            if self.machine(computer).owes_operations {
                self.offer(computer);
            }
        }
        if self.stopped {
            self.go_on(Some(0), usize::MAX);
        }
        self.front();
        self.sign_in(true);
        for computer in self.nameless.clone() {
            self.learns_names(computer);
        }
        // A computer that has refused the phone for good can only be paired anew.
        let paired = self.paired.clone();
        let welcome = paired.iter().copied();
        let welcome = welcome.filter(|id| self.seen[id].standing != Some(Standing::Refused));
        self.pair(welcome.collect());
        self.pair(paired);
    }

    /// What the keeper has asked for, a line for each action.
    pub fn story(&self) -> String {
        let lines = self.log.iter();
        lines
            .map(|(at, action)| format!("\n{at} {action:?}"))
            .collect()
    }

    // What a test asks

    pub fn wake_at(&self) -> Option<Millis> {
        self.keeper.wake_at()
    }

    pub fn standing(&self, computer: ComputerId) -> Standing {
        let seen = &self.seen[&computer];
        seen.standing.expect("it has been told")
    }

    pub fn open_readings(&self) -> Vec<Thing> {
        self.readings
            .values()
            .map(|reading| reading.thing)
            .collect()
    }

    /// When the oldest question was asked that has no answer yet.
    pub fn open_since(&self) -> Option<Millis> {
        self.readings.values().map(|open| open.clock.asked).min()
    }

    /// When the long answers will be there that are arriving now.
    pub fn arriving_until(&self) -> Option<Millis> {
        let sessions = self.sessions.values().filter(|session| session.known);
        sessions
            .filter_map(|session| session.arrivals.over_at())
            .max()
    }

    pub fn open_watches(&self) -> Vec<Thing> {
        let mut things: Vec<Thing> = self
            .watches
            .values()
            .map(|((_, thing), _)| *thing)
            .collect();
        things.sort();
        things
    }

    pub fn has_account(&self) -> bool {
        self.account
    }

    pub fn links(&self) -> usize {
        self.links.len()
    }

    /// The wanted things that aren't up to date.
    pub fn behind(&self) -> Vec<Key> {
        let listed = self
            .list
            .iter()
            .map(|wanted| (wanted.computer, wanted.thing));
        let mut keys: BTreeSet<Key> = listed
            .filter(|(computer, _)| self.paired.contains(computer))
            .collect();
        // A page can't make them any more urgent than they are, and without notifications nobody needs them.
        keys.retain(|(_, thing)| *thing != Thing::SenderKeys);
        for computer in &self.paired {
            keys.extend(ALWAYS.map(|thing| (*computer, thing)));
            if self.alerts {
                keys.insert((*computer, Thing::SenderKeys));
            }
        }
        keys.into_iter()
            .filter(|key| !self.is_up_to_date(*key))
            .collect()
    }

    fn is_up_to_date(&self, key: Key) -> bool {
        let (computer, thing) = key;
        let session = self.living_session(computer);
        if thing == Thing::SenderKeys {
            return session.is_some_and(|number| !self.sessions[&number].keys.owed);
        }
        let Some(held) = self.held.get(&key) else {
            return false;
        };
        if matches!(thing, Thing::OwnProof | Thing::NextBoard(_)) {
            return session.is_some() && held.read_in == session;
        }
        held.version == Some(self.machines[&computer].truth(thing))
            && !held.must_read
            && !held.hinted
    }

    // The time

    /// Lets this much time pass.
    pub fn run(&mut self, time: Millis) {
        let end = self.now + time;
        loop {
            let happening = self.agenda.keys().next().map(|(at, _)| *at);
            let timer = self.keeper.wake_at().filter(|_| !self.stopped);
            let Some(next) = happening.into_iter().chain(timer).min() else {
                break;
            };
            if next > end {
                break;
            }
            self.now = self.now.max(next);
            // When a timer and something else fall together, chance decides which comes first.
            if timer == Some(next) && (happening != Some(next) || self.random.once_in(2)) {
                self.tell(Event::Tick);
            } else {
                let (_, happening) = self.agenda.pop_first().expect("there is one");
                self.happen(happening);
            }
        }
        self.now = end;
    }

    fn put(&mut self, at: Millis, happening: Happening) {
        self.last_number += 1;
        self.agenda.insert((at, self.last_number), happening);
    }

    fn happen(&mut self, happening: Happening) {
        match happening {
            Happening::Dialed(link) => self.dialed(link),
            Happening::AtComputer(session, request) => {
                if self.sessions[&session].alive {
                    self.serve(session, request);
                }
            }
            Happening::AtPhone(session, word) => {
                if self.stopped {
                    self.inbox.push((session, word));
                } else {
                    self.arrive(session, word);
                }
            }
            Happening::Whole(session) => {
                let now = self.now;
                let arrivals = &mut self.session(session).arrivals;
                if let Some(word) = arrivals.take(now) {
                    self.await_the_next(session);
                    self.happen(Happening::AtPhone(session, word));
                }
            }
            Happening::Deadline(reading, page) => self.look_at_the_clock(reading, page),
        }
    }

    fn session(&mut self, number: SessionNo) -> &mut Session {
        self.sessions.get_mut(&number).expect("it exists")
    }

    fn await_the_next(&mut self, session: SessionNo) {
        if let Some(at) = self.session(session).arrivals.next_at() {
            self.put(at, Happening::Whole(session));
        }
    }

    /// Ends a reading whose patience is used up, or looks again when it can be at the earliest.
    fn look_at_the_clock(&mut self, reading: ReadingId, page: u32) {
        let open = self.readings.get(&reading);
        let Some(open) = open.filter(|open| open.pages == page) else {
            return;
        };
        let session = open.session;
        let left = open.clock.left(&self.sessions[&session].arrivals, self.now);
        if left > 0 {
            self.put(self.now + left, Happening::Deadline(reading, page));
        } else {
            self.happen(Happening::AtPhone(session, Word::TooSlow(reading)));
        }
    }

    /// The library asks the computer to stop with the answer of a reading that is over.
    fn cancel(&mut self, session: SessionNo, reading: ReadingId) {
        let is_it = |word: &Word| matches!(word, Word::Answer(its, ..) if *its == reading);
        let now = self.now;
        self.session(session).arrivals.cancel(is_it, now);
        self.await_the_next(session);
    }

    // On the computer

    fn machine(&mut self, computer: ComputerId) -> &mut Machine {
        self.machines.get_mut(&computer).expect("it exists")
    }

    fn living_session(&self, computer: ComputerId) -> Option<SessionNo> {
        self.known_session(computer)
            .filter(|number| self.sessions[number].alive)
    }

    /// Sends a word to the phone.
    fn send(&mut self, number: SessionNo, word: Word) {
        let session = self.sessions.get_mut(&number).expect("it exists");
        let delay = self.machines[&session.computer].delay;
        session.last_arrival = session.last_arrival.max(self.now + delay);
        let at = session.last_arrival;
        self.put(at, Happening::AtPhone(number, word));
    }

    fn serve(&mut self, number: SessionNo, request: Request) {
        let computer = self.sessions[&number].computer;
        let machine = self.machines.get_mut(&computer).expect("it exists");
        match request {
            Request::Watch(watch, thing, cursor) => {
                let conduct = machine.conduct(thing);
                match conduct.watch {
                    OnWatch::Refuse(end) => {
                        machine.remember(end == WatchEnd::NotAllowed, end == WatchEnd::TooLarge);
                        return self.send(number, Word::WatchEnded(watch, end));
                    }
                    OnWatch::Hang => return machine.hanging.push((number, watch)),
                    OnWatch::EndAfter(time, end) => {
                        let request = Request::EndWatch(watch, end);
                        self.put(self.now + time, Happening::AtComputer(number, request));
                    }
                    OnWatch::Serve => {}
                }
                let machine = self.machine(computer);
                machine.served.insert(watch, thing);
                if let Some(mut content) = machine.first_notice(thing, cursor) {
                    if conduct.garbled {
                        content = Content::Unreadable;
                    }
                    self.send(number, Word::Notice(watch, content));
                }
            }
            Request::EndWatch(watch, end) => {
                // It may behave better by now.
                let thing = machine.served.get(&watch);
                let conduct = thing.map(|thing| machine.conduct(*thing).watch);
                if matches!(conduct, Some(OnWatch::EndAfter(..))) {
                    self.end_served(computer, watch, end);
                }
            }
            Request::Read(reading, thing) => {
                let version = machine.truth(thing);
                let conduct = machine.conduct(thing);
                match conduct.read {
                    OnRead::Answer(time) => {
                        let answer = Request::Answer(reading, thing, version, conduct.pages - 1);
                        self.put(self.now + time, Happening::AtComputer(number, answer));
                    }
                    OnRead::Refuse(refusal) => {
                        machine
                            .remember(refusal == Refusal::NotAllowed, refusal == Refusal::TooLarge);
                        self.send(number, Word::Refused(reading, refusal));
                    }
                    OnRead::Fail => self.send(number, Word::Failed(reading)),
                    OnRead::Hang => {}
                }
            }
            Request::Answer(reading, thing, version, pages) => {
                let takes = machine.conduct(thing).arrives;
                let answer = Word::Answer(reading, thing, version, pages);
                if takes == 0 {
                    self.send(number, answer);
                } else if self.readings.contains_key(&reading) {
                    let now = self.now;
                    self.session(number).arrivals.push(answer, takes, now);
                    self.await_the_next(number);
                }
            }
            Request::Check => self.send(number, Word::Alive),
        }
    }

    fn end_served(&mut self, computer: ComputerId, watch: WatchId, end: WatchEnd) {
        let machine = self.machine(computer);
        machine.remember(end == WatchEnd::NotAllowed, end == WatchEnd::TooLarge);
        if machine.served.remove(&watch).is_some()
            && let Some(number) = self.living_session(computer)
        {
            self.send(number, Word::WatchEnded(watch, end));
        }
    }

    /// The watches that hung in a service end when it behaves differently, as if it had been started anew.
    fn release(&mut self, computer: ComputerId) {
        for (number, watch) in std::mem::take(&mut self.machine(computer).hanging) {
            if self.sessions[&number].alive {
                self.send(number, Word::WatchEnded(watch, WatchEnd::Restarted));
            }
        }
    }

    // Between the phone and the computer

    fn dial_all(&mut self) {
        for link in self.links.keys().copied().collect::<Vec<_>>() {
            self.dial(link);
        }
    }

    /// The library makes a session by itself whenever there is none.
    fn dial(&mut self, id: LinkId) {
        let Some(link) = self.links.get_mut(&id) else {
            return;
        };
        let machine = &self.machines[&link.computer];
        if self.network && machine.reachable && link.session.is_none() && !link.dialing {
            link.dialing = true;
            let at = self.now + 3 * machine.delay;
            self.put(at, Happening::Dialed(id));
        }
    }

    fn dialed(&mut self, id: LinkId) {
        let Some(link) = self.links.get_mut(&id) else {
            return;
        };
        link.dialing = false;
        if !self.network || !self.machines[&link.computer].reachable || self.stopped {
            return;
        }
        self.last_number += 1;
        let number = SessionNo(self.last_number);
        link.session = Some(number);
        let seen = self.seen.get_mut(&link.computer).expect("it's paired");
        if let Some((_, is_back)) = &mut seen.restart {
            *is_back = true;
        }
        let session = Session {
            computer: link.computer,
            link: id,
            alive: true,
            known: true,
            has_spoken: false,
            last_arrival: self.now,
            arrivals: Arrivals::new(),
            keys: KeysRead {
                owed: true,
                owed_after: false,
                again: false,
                refused: false,
            },
        };
        self.sessions.insert(number, session);
        self.tell(Event::SessionUp(id));
    }

    fn end_session(&mut self, number: SessionNo) {
        let now = self.now;
        let session = self.session(number);
        session.alive = false;
        session.arrivals.stall(now);
        let computer = session.computer;
        self.machine(computer).served.clear();
    }

    // On the phone

    /// Takes something that has arrived.
    fn arrive(&mut self, number: SessionNo, word: Word) {
        if let Word::Restarting = word {
            return self.restarts(number);
        }
        if !self.sessions[&number].known {
            // The phone has given the session up. What the library had already handed over still comes, now and then.
            if self.random.once_in(2) {
                self.arrive_late(number, word);
            }
            return;
        }
        let Session { computer, link, .. } = self.sessions[&number];
        match word {
            Word::SessionDown => {
                // Now and then a watch notices it first.
                let mut watches = self.watches.iter();
                let watch = watches.find(|(_, (_, session))| *session == number);
                let watch = watch.map(|(watch, _)| *watch);
                self.forget_session(number);
                if let Some(watch) = watch
                    && self.random.once_in(3)
                {
                    self.tell(Event::WatchEnded(watch, WatchEnd::SessionGone));
                }
                self.tell(Event::SessionDown(link));
                self.dial(link);
            }
            Word::Restarting => unreachable!("it's taken above"),
            Word::Alive => {
                if self.sessions[&number].has_spoken {
                    self.heard(computer);
                } else {
                    // The computer is there. That says nothing about its services, and a restart isn't over with it.
                    self.seen.get_mut(&computer).expect("it's paired").heard = self.now;
                }
                self.tell(Event::LinkAlive(link));
            }
            Word::OperationsChanged => {
                let keys = &mut self.session(number).keys;
                keys.owed |= std::mem::take(&mut keys.refused);
                self.tell(Event::OperationsChanged(link));
            }
            Word::Notice(watch, content) => self.notice(watch, content, number),
            Word::WatchEnded(watch, end) => {
                if self.watches.remove(&watch).is_none() {
                    return self.arrive_late(number, word);
                }
                if end != WatchEnd::NotSent {
                    self.heard(computer);
                }
                self.tell(Event::WatchEnded(watch, end));
            }
            Word::Answer(reading, thing, version, pages) => {
                if !self.readings.contains_key(&reading) {
                    return self.arrive_late(number, word);
                }
                self.heard(computer);
                if pages > 0 {
                    return self.tell_page(reading, number, thing, version, pages);
                }
                self.readings.remove(&reading);
                let held = self.held.entry((computer, thing)).or_default();
                held.version = held.version.max(Some(version));
                held.read_in = Some(number);
                held.no_cursor = thing == Thing::Fleet;
                self.keys_were_read(number, thing, Some(false));
                self.tell(Event::Answered(reading));
            }
            Word::Refused(reading, _) | Word::Failed(reading) | Word::TooSlow(reading) => {
                let Some(open) = self.readings.remove(&reading) else {
                    return self.arrive_late(number, word);
                };
                self.brought_nothing(&open);
                let refused = match word {
                    // It will be there again, in a moment or in some hours, and is asked then.
                    Word::Refused(_, Refusal::Updating | Refusal::Restoring) => None,
                    Word::Refused(..) => Some(true),
                    _ => None,
                };
                self.keys_were_read(number, open.thing, refused);
                match word {
                    Word::Refused(_, refusal) => {
                        self.heard(computer);
                        self.tell(Event::Refused(reading, refusal));
                    }
                    Word::TooSlow(_) => {
                        self.cancel(number, reading);
                        self.tell(Event::TooSlow(reading));
                    }
                    _ => self.tell(Event::Failed(reading)),
                }
            }
        }
    }

    /// The announcement of a restart belongs to the link. It can come after the end of the session in which it was said.
    fn restarts(&mut self, number: SessionNo) {
        let Session { computer, link, .. } = self.sessions[&number];
        match self.links.get(&link).map(|link| link.session) {
            None => return self.arrive_late(number, Word::Restarting),
            // A driver never announces a restart after the session that followed it.
            Some(Some(current)) if current != number => return,
            Some(_) => {}
        }
        let seen = self.seen.get_mut(&computer).expect("it's paired");
        let before = seen.restart.map(|(since, _)| since);
        let since = before.filter(|since| self.now - since < 2 * MINUTE);
        seen.restart = Some((since.unwrap_or(self.now), false));
        self.tell(Event::Restarting(link));
    }

    fn tell_page(
        &mut self,
        reading: ReadingId,
        number: SessionNo,
        thing: Thing,
        version: u64,
        pages: u32,
    ) {
        let was_the_last = self.readings[&reading].pages == 50;
        let before = self.tally.pages;
        self.tell(Event::AnsweredInPart(reading));
        if was_the_last {
            assert_eq!(self.tally.pages, before, "that would be one too many");
            assert!(!self.readings.contains_key(&reading), "it's given up");
            return;
        }
        assert_eq!(self.tally.pages, before + 1, "the next page is asked for");
        let delay = self.machines[&self.sessions[&number].computer].delay;
        let next = Request::Answer(reading, thing, version, pages - 1);
        self.put(self.now + delay, Happening::AtComputer(number, next));
    }

    fn notice(&mut self, watch: WatchId, content: Content, number: SessionNo) {
        let Some((key, _)) = self.watches.get(&watch).copied() else {
            return self.arrive_late(number, Word::Notice(watch, content));
        };
        self.heard(key.0);
        // The fleet's watch brings everything itself, so no notice asks for a reading.
        let can_be_read = key.1 != Thing::Fleet;
        let held = self.held.entry(key).or_default();
        match content {
            Content::Hint => {
                held.hinted = true;
                self.tell(Event::Notice(watch));
            }
            Content::Version(version) if held.version == Some(version) => {
                held.hinted = false;
                held.must_read = false;
                self.tell(Event::NothingNew(watch));
                assert!(
                    !self.is_read(key),
                    "the answer could be older than the notice"
                );
                // The reading that was given up owes nothing either.
                self.held.entry(key).or_default().must_read = false;
            }
            Content::Version(_) => {
                held.hinted = true;
                self.tell(Event::Notice(watch));
            }
            Content::Rows(version) => {
                held.version = held.version.max(Some(version));
                held.no_cursor = false;
                self.tell(Event::Notice(watch));
                if !can_be_read {
                    // The answer of an older reading would bring the old rows back, and what it should have brought
                    // has come.
                    assert!(!self.is_read(key), "an old answer counts");
                    self.held.entry(key).or_default().must_read = false;
                }
            }
            Content::Resync => {
                held.must_read = true;
                held.hinted = true;
                self.tell(Event::Notice(watch));
                self.tell(Event::MustRead(key.0, key.1));
            }
            Content::Unreadable => {
                held.must_read = true;
                held.hinted = can_be_read;
                self.tell(Event::UnreadableNotice(watch));
            }
        }
    }

    /// Something about a link, a watch or a reading that is over. The keeper must not care.
    fn arrive_late(&mut self, number: SessionNo, word: Word) {
        let event = match word {
            Word::SessionDown => Event::SessionDown(self.sessions[&number].link),
            Word::Restarting => Event::Restarting(self.sessions[&number].link),
            Word::Alive | Word::OperationsChanged => return,
            Word::Notice(watch, Content::Unreadable) => Event::UnreadableNotice(watch),
            Word::Notice(watch, Content::Version(_)) => Event::NothingNew(watch),
            Word::Notice(watch, _) => Event::Notice(watch),
            Word::WatchEnded(watch, end) => Event::WatchEnded(watch, end),
            Word::Answer(reading, _, _, 0) => Event::Answered(reading),
            Word::Answer(reading, ..) => Event::AnsweredInPart(reading),
            Word::Refused(reading, refusal) => Event::Refused(reading, refusal),
            Word::Failed(reading) => Event::Failed(reading),
            Word::TooSlow(reading) => Event::TooSlow(reading),
        };
        let link = self.links.get(&self.sessions[&number].link);
        if matches!(event, Event::SessionDown(_)) && link.is_some() {
            // The same link has a new session by now, and the library doesn't mix up its sessions.
            return;
        }
        self.tell(Event::Tick);
        let actions = self.log.len();
        let wake = self.keeper.wake_at();
        self.tell(event.clone());
        assert_eq!(self.log.len(), actions, "{event:?} led to something");
        assert_eq!(
            self.keeper.wake_at(),
            wake,
            "{event:?} changed a wait at {}: {}",
            self.now,
            self.story()
        );
    }

    /// A service of this computer has said something.
    fn heard(&mut self, computer: ComputerId) {
        if let Some(number) = self.known_session(computer) {
            self.session(number).has_spoken = true;
        }
        if let Some(seen) = self.seen.get_mut(&computer) {
            seen.heard = self.now;
            seen.restart = seen.restart.filter(|(_, is_back)| !is_back);
        }
    }

    /// No computer can be silent yet, because the phone itself was away.
    fn grace(&mut self) {
        for seen in self.seen.values_mut() {
            seen.heard = self.now;
        }
    }

    /// Forgets what was open in a session.
    fn forget_session(&mut self, number: SessionNo) {
        let session = self.sessions.get_mut(&number).expect("it exists");
        session.known = false;
        let computer = session.computer;
        if let Some(seen) = self.seen.get_mut(&computer) {
            seen.lost = self.now;
        }
        if let Some(link) = self.links.get_mut(&session.link) {
            link.session = None;
        }
        self.watches.retain(|_, (_, session)| *session != number);
        let (over, open) = std::mem::take(&mut self.readings)
            .into_iter()
            .partition(|(_, reading)| reading.session == number);
        self.readings = open;
        for reading in BTreeMap::values(&over) {
            self.brought_nothing(reading);
        }
        for ((id, _), held) in &mut self.held {
            if *id == computer {
                held.last_read = None;
                held.last_empty = None;
            }
        }
    }

    fn brought_nothing(&mut self, reading: &OpenReading) {
        if reading.pays
            && let Some(held) = self.held.get_mut(&(reading.computer, reading.thing))
        {
            held.must_read = true;
        }
    }

    pub fn tell(&mut self, event: Event) {
        if self.stopped {
            assert!(matches!(event, Event::NetworkChanged | Event::NetworkGone));
            self.missed = Some(event);
            return;
        }
        match event {
            Event::NetworkChanged => {
                self.gone_since = None;
                if std::mem::take(&mut self.offline) {
                    self.grace();
                }
            }
            Event::NetworkGone => {
                self.gone_since.get_or_insert(self.now);
            }
            _ => {}
        }
        self.handled += 1;
        let actions = self.keeper.handle(event, self.now);
        for action in actions {
            self.log.push((self.now, action.clone()));
            self.perform(action);
        }
        self.check();
        // What the phone has to say about the actions comes after all of them are done.
        for event in std::mem::take(&mut self.answers) {
            self.tell(event);
        }
    }

    fn is_watched(&self, key: Key) -> bool {
        self.watches.values().any(|(open, _)| *open == key)
    }

    fn is_read(&self, key: Key) -> bool {
        let mut readings = self.readings.values();
        readings.any(|open| (open.computer, open.thing) == key)
    }

    /// The session that the phone has for alive.
    fn known_session(&self, computer: ComputerId) -> Option<SessionNo> {
        let mut links = self.links.values();
        links.find(|link| link.computer == computer)?.session
    }

    fn ask(&mut self, number: SessionNo, request: Request) {
        let delay = self.machines[&self.sessions[&number].computer].delay;
        self.put(self.now + delay, Happening::AtComputer(number, request));
    }

    fn perform(&mut self, action: Action) {
        match action {
            Action::Account(open) => {
                assert_ne!(self.account, open, "it's told twice");
                assert!(self.links.is_empty(), "first in and last out");
                self.account = open;
                self.tally.accounts += u32::from(open);
            }
            Action::CheckAccount => {
                assert!(self.account, "there's nothing to check");
                self.tally.account_checks += 1;
            }
            Action::Connect(computer, id) => {
                assert!(self.account, "a link needs the account");
                assert!(self.links.values().all(|link| link.computer != computer));
                self.tally.links += 1;
                let link = Link {
                    computer,
                    session: None,
                    dialing: false,
                };
                self.links.insert(id, link);
                self.dial(id);
            }
            Action::Disconnect(id) => {
                let link = self.links.remove(&id).expect("the link is open");
                if let Some(number) = link.session {
                    self.end_session(number);
                    self.forget_session(number);
                }
            }
            Action::Check(id) => {
                self.tally.checks += 1;
                let session = self.links[&id].session;
                match session {
                    Some(number) if self.sessions[&number].alive => {
                        self.ask(number, Request::Check)
                    }
                    Some(number) => {
                        let at = self.now + self.check_takes;
                        self.put(at, Happening::AtPhone(number, Word::SessionDown));
                    }
                    None => self.dial(id),
                }
            }
            Action::OpenWatch {
                watch,
                computer,
                thing,
                from_nothing,
            } => {
                let number = self.known_session(computer).expect("there is a session");
                let key = (computer, thing);
                assert!(!self.is_watched(key), "{key:?} is watched twice");
                self.watches.insert(watch, (key, number));
                *self.tally.watches.entry(thing).or_default() += 1;
                let held = self.held.entry(key).or_default();
                let has_all = thing != Thing::Fleet || !(held.no_cursor || held.must_read);
                assert!(from_nothing || has_all, "{key:?} can't go on from there");
                let cursor = held
                    .version
                    .filter(|_| !from_nothing && thing != Thing::Places)
                    .filter(|_| !matches!(thing, Thing::Board(_)));
                if from_nothing {
                    held.must_read = false;
                }
                let must_read = cursor.is_some() && held.must_read && thing != Thing::Fleet;
                self.ask(number, Request::Watch(watch, thing, cursor));
                if must_read {
                    self.answers.push(Event::MustRead(computer, thing));
                }
            }
            Action::CloseWatch(watch) => {
                let (key, number) = self.watches.remove(&watch).expect("the watch is open");
                if self.sessions[&number].alive {
                    self.machine(key.0).served.remove(&watch);
                }
            }
            Action::Read {
                reading,
                computer,
                thing,
                patience,
            } => {
                let number = self.known_session(computer).expect("there is a session");
                if thing == Thing::Places && self.nameless.contains(&computer) {
                    self.tally.empty += 1;
                    let held = self.held.entry((computer, thing)).or_default();
                    // Only something new, or half a minute, may lead to the next one.
                    let is_news = held.hinted || held.must_read;
                    assert!(
                        is_news
                            || held
                                .last_empty
                                .is_none_or(|at| self.now - at >= 30 * SECOND),
                        "it goes round in a circle"
                    );
                    held.hinted = false;
                    held.must_read = false;
                    held.last_read = None;
                    held.last_empty = Some(self.now);
                    self.answers.push(Event::NothingToRead(reading));
                    return;
                }
                *self.tally.readings.entry(thing).or_default() += 1;
                assert!(
                    thing != Thing::Fleet || !self.is_watched((computer, thing)),
                    "its watch brings everything"
                );
                if thing == Thing::SenderKeys {
                    assert!(self.alerts, "no alert can be shown");
                    assert!(
                        matches!(self.place, Place::Front { .. }),
                        "it's in the back"
                    );
                    assert!(self.sessions[&number].keys.owed, "once is enough");
                }
                let held = self.held.entry((computer, thing)).or_default();
                // Each reading of a room asks for something else than the one before.
                let needs_distance = !matches!(thing, Thing::Room(_));
                // The person has asked for it, and mustn't wait.
                let is_at_once = thing == Thing::Permissions && held.must_read;
                assert!(
                    !needs_distance
                        || is_at_once
                        || held.last_read.is_none_or(|at| self.now - at >= 2 * SECOND),
                    "{thing:?} is read too often"
                );
                held.last_read = Some(self.now);
                held.hinted = false;
                let pays = std::mem::take(&mut held.must_read);
                let open = OpenReading {
                    computer,
                    thing,
                    session: number,
                    pays,
                    clock: Clock::new(&self.sessions[&number].arrivals, patience, self.now),
                    pages: 1,
                };
                self.readings.insert(reading, open);
                self.put(self.now + patience, Happening::Deadline(reading, 1));
                self.ask(number, Request::Read(reading, thing));
            }
            Action::ReadNextPage { reading, patience } => {
                let open = self.readings.get_mut(&reading).expect("it's open");
                let arrivals = &self.sessions[&open.session].arrivals;
                open.clock = Clock::new(arrivals, patience, self.now);
                open.pages += 1;
                let deadline = Happening::Deadline(reading, open.pages);
                self.put(self.now + patience, deadline);
                self.tally.pages += 1;
            }
            Action::ForgetReading(reading) => {
                let open = self.readings.remove(&reading).expect("it's open");
                self.cancel(open.session, reading);
                self.keys_were_read(open.session, open.thing, None);
                self.brought_nothing(&open);
            }
            Action::Stands(computer, standing) => {
                let is_front = matches!(self.place, Place::Front { .. });
                let session = self.known_session(computer);
                let has_spoken = session.is_some_and(|number| self.sessions[&number].has_spoken);
                if let Some(seen) = self.seen.get_mut(&computer) {
                    assert_ne!(seen.standing, Some(standing), "it's told twice");
                    let before = seen.standing.replace(standing);
                    assert!(
                        standing != Standing::Answering
                            || has_spoken
                            || before == Some(Standing::Updating),
                        "{computer:?} answers, and nobody there has said anything"
                    );
                    if standing == Standing::Silent {
                        // When an update ends, only what had been found out before shows.
                        assert!(
                            is_front || before == Some(Standing::Updating),
                            "nobody listens in the back"
                        );
                        assert!(
                            self.now - seen.heard >= 10 * SECOND
                                || before == Some(Standing::Updating),
                            "{computer:?} is called silent too early"
                        );
                        let mut open = self.readings.values();
                        assert!(
                            before == Some(Standing::Updating)
                                || open.all(|reading| reading.computer != computer),
                            "{computer:?} is called silent while it may still answer"
                        );
                    }
                }
                self.told.push((self.now, computer, standing));
            }
            Action::Offline(offline) => {
                if offline {
                    let is_gone = self.gone_since.is_some_and(|at| self.now >= at + SECOND);
                    assert!(is_gone, "the phone had a network within this second");
                    self.offline = true;
                }
                self.offline_told.push(offline);
            }
            Action::WereFound { .. } => panic!("nobody has asked where the Fonsos are"),
            Action::Save => self.saves += 1,
        }
    }

    // The rules

    /// What has to be true after every event.
    fn check(&mut self) {
        // The keeper has done everything that was due, and knows when to look again.
        assert!(self.keeper.wake_at().is_none_or(|at| at > self.now));
        let mut again = self.keeper.clone();
        assert_eq!(again.handle(Event::Tick, self.now), []);
        assert_eq!(again.wake_at(), self.keeper.wake_at());

        // The pages know that the network is gone, but not from a moment between two networks.
        if let Some(at) = self.gone_since {
            assert_eq!(self.offline, self.now >= at + SECOND);
        }

        // Never more than four readings of a computer, and never two of the same.
        for computer in &self.paired {
            let readings = self.readings.values();
            let things: Vec<Thing> = readings
                .filter(|reading| reading.computer == *computer)
                .map(|reading| reading.thing)
                .collect();
            assert!(things.len() <= 4, "{things:?} are read at once");
            let different: BTreeSet<&Thing> = things.iter().collect();
            assert_eq!(different.len(), things.len(), "{things:?}");
        }

        // Nothing is open that nobody needs any more.
        let watched = self.watches.values().map(|(key, _)| *key);
        let read = self
            .readings
            .values()
            .map(|open| (open.computer, open.thing));
        for key in watched.chain(read) {
            assert!(self.is_needed(key), "{key:?} is open for nobody");
        }
        for link in self.links.values() {
            assert!(self.may_be_linked(link.computer), "a link is left over");
        }

        // The account connection is open whenever somebody may need it, also without any computer, and never otherwise.
        if self.account {
            assert!(self.signed_in, "nobody is signed in");
            assert!(
                self.is_open() || !self.links.is_empty(),
                "it's open for nobody"
            );
        } else {
            assert!(self.links.is_empty(), "a link without the account");
            let is_front = matches!(self.place, Place::Front { .. });
            assert!(!(is_front && self.signed_in), "it isn't open");
        }

        // When everything is closed, nothing is due. Only a change of the network is still looked at, a second later.
        if !self.is_open() {
            let wake_at = self.keeper.wake_at();
            assert!(wake_at.is_none_or(|at| at <= self.now + SECOND));
        }

        // A computer without a session doesn't look as if it answered for longer than ten seconds.
        if matches!(self.place, Place::Front { .. }) {
            for (computer, seen) in &self.seen {
                if let Some((since, _)) = seen.restart
                    && (2 * SECOND..2 * MINUTE).contains(&(self.now - since))
                {
                    assert_eq!(seen.standing, Some(Standing::Updating), "{computer:?}");
                }
                let has_session = self.known_session(*computer).is_some();
                if !has_session && self.now - seen.heard.max(seen.lost) >= 10 * SECOND {
                    let standing = seen.standing.expect("it has been told");
                    let honest = [Standing::Silent, Standing::Updating, Standing::Refused];
                    assert!(honest.contains(&standing), "{computer:?} is {standing:?}");
                }
            }
        }
    }

    /// Whether the app may have anything open now apart from the links it keeps.
    fn is_open(&self) -> bool {
        match self.place {
            Place::Front { .. } => true,
            Place::Back { since } => {
                self.now < since + 30 * SECOND || self.now < self.went_on + SECOND
            }
        }
    }

    fn may_be_linked(&self, computer: ComputerId) -> bool {
        self.paired.contains(&computer) && (self.is_open() || self.keep.contains(&computer))
    }

    fn is_needed(&self, key: Key) -> bool {
        let (computer, thing) = key;
        let listed = self
            .list
            .iter()
            .any(|wanted| (wanted.computer, wanted.thing) == key);
        let stays = match thing {
            Thing::Board(_)
            | Thing::NextBoard(_)
            | Thing::Details(_)
            | Thing::Room(_)
            | Thing::Permissions => {
                let left = self.left.get(&key);
                listed || left.is_some_and(|left| self.now < left + 15 * SECOND)
            }
            Thing::SenderKeys => self.alerts,
            _ => true,
        };
        stays && self.is_open() && self.paired.contains(&computer)
    }
}

impl Machine {
    fn remember(&mut self, operations: bool, session: bool) {
        self.owes_operations |= operations;
        self.owes_session |= session;
    }
}

fn same(one: &Wanted, other: &Wanted) -> bool {
    (one.computer, one.thing) == (other.computer, other.thing)
}

/// The board of a Fonso, as the page about one of them needs it.
pub fn board(fonso: u32) -> Thing {
    Thing::Board(FonsoNumber(fonso))
}

/// A line of the list: what a page shows of this computer.
pub fn on_screen(computer: ComputerId, thing: Thing) -> Wanted {
    Wanted {
        computer,
        thing,
        rank: Rank::OnScreen,
    }
}
