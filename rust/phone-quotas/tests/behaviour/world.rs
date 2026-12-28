//! A phone with its storage, a person, several computers and the providers behind them, over a bad network. The holds go through the real
//! `phone-changes`. The world knows what has really happened, and looks after each step whether the promises are kept.

use std::collections::{BTreeMap, BTreeSet};

use phone_changes::{
    Action, Answer, ChangeId, Changes, Command, CommandId, End, Event as Change, Found, FoundLine,
    Given, Kind, Outcome, OwedLine, Tap, Why, WhyNot,
};
use phone_quotas::{
    AccountKey, Blocked, Button, Came, Computer, ComputerId, ComputerKey, Event, HoldEnd, HoldId,
    Millis, Offers, Order, Page, PageState, Quotas, ReadId, ResetKind, ResetOutcome, ResetState,
    Shows, Standing, Tone, WatchId,
};
use serde_json::{Value, json};

use crate::support::{ALL, MINUTE, REAL, Random, SECOND, at, moment};

/// The accounts that have saved resets, as the providers know them: two people of one ChatGPT workspace, and two of Claude.
const ACCOUNTS: [(&str, &str, Option<&str>); 4] = [
    ("codex", "ws", Some("ada")),
    ("codex", "ws", Some("bob")),
    ("claude", "one@example.com", None),
    ("claude", "two@example.com", None),
];

/// What the provider knows of an account.
#[derive(Debug)]
struct Truth {
    used: [f64; 2],
    /// How many resets are left: of the first kind, and for Claude also of a second.
    saved: [u32; 2],
    /// The requests that have used one.
    uses: Vec<String>,
}

/// What a computer remembers of an account.
#[derive(Clone, Debug)]
struct Seen {
    used: [f64; 2],
    saved: [u32; 2],
    fetched_at: Millis,
    is_stale: bool,
}

#[derive(Debug)]
struct Server {
    is_paired: bool,
    is_here: bool,
    offers: Offers,
    has_new_causes: bool,
    /// The accounts that are signed in there.
    seen: BTreeMap<usize, Seen>,
    /// It doesn't know the people of the workspace.
    is_merged: bool,
    /// Its vault doesn't answer, so it can't say who is signed in there.
    is_locked: bool,
    /// What it remembers of an earlier day, for a start after which it has nothing newer.
    older: BTreeMap<usize, Seen>,
    /// The end of each request, by its id.
    journal: BTreeMap<String, Value>,
    /// The requests that it remembers, with the sign-in of the first try. A repeat never goes with another one.
    tried_with: BTreeMap<String, usize>,
    last_reset: BTreeMap<usize, Millis>,
    mood: Mood,
    watches: BTreeSet<WatchId>,
}

/// How the way to a computer and its providers behave.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mood {
    Good,
    /// Everything can happen.
    Any,
}

/// What becomes of a request on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fate {
    Good,
    AnswerLost,
    Lost,
    /// Nobody knows what became of it, and it's done after that.
    DoneLate,
    DidNotRun,
    Nonsense,
    /// The service refuses before it has looked at anything.
    Refused(&'static str),
    /// The provider has done it or not, and doesn't answer the computer.
    ProviderSilent {
        done: bool,
    },
    ProviderRefuses,
}

const FATES: [Fate; 13] = [
    Fate::Good,
    Fate::Good,
    Fate::Good,
    Fate::AnswerLost,
    Fate::AnswerLost,
    Fate::Lost,
    Fate::DoneLate,
    Fate::DidNotRun,
    Fate::Nonsense,
    Fate::Refused("a_new_code"),
    Fate::ProviderSilent { done: true },
    Fate::ProviderSilent { done: false },
    Fate::ProviderRefuses,
];

#[derive(Clone, Debug)]
enum Flight {
    ReadEnds(ReadId, usize, Option<Value>),
    Notice(usize, WatchId),
    WatchEnds(WatchId),
    /// The storage has written a line, with everything that waited for a write.
    Line(CommandId),
    Tidy,
    Does(usize),
    Ends(usize, Outcome),
    Answers(usize),
}

/// A request that has left the phone.
#[derive(Debug)]
struct Sent {
    at: Millis,
    change: ChangeId,
    computer: ComputerId,
    params: Value,
    fate: Fate,
    answer: Option<Answer>,
}

/// What nobody but the world knows: a request whose end the phone hasn't heard. It's kept by rules that are written down here once more.
#[derive(Clone, Debug)]
struct Unsettled {
    request: String,
    params: Value,
    /// The one that knows it. Number 0 is none.
    computer: ComputerId,
    first_held_at: Millis,
    /// The last send that may have arrived.
    last_sent_at: Millis,
    /// One that is out. It may turn out that it has never left.
    out_since: Option<Millis>,
    /// It's over at its computer, and only the others wait.
    is_guard: bool,
    /// An earlier send of it has got no end.
    in_doubt: bool,
}

/// A hold without an end.
struct Held {
    id: HoldId,
    /// The age of the numbers beside the button.
    read_at: Option<Millis>,
    at: Millis,
}

/// So long a request is repeated.
const DAY: Millis = 24 * 60 * MINUTE;

/// A line is written up to half a minute before its request leaves, and the phone counts from the line after a start. Where it matters, the
/// world is less strict than the phone by this.
const LEEWAY: Millis = MINUTE;

pub struct World {
    pub now: Millis,
    pub random: Random,
    quotas: Quotas,
    changes: Changes,
    /// How many cores there were before this one. What an old one has said is nobody's any more.
    core: u32,
    /// How many events both have got, and when the app ends.
    pub handled: u64,
    pub ends_at: Option<u64>,
    truth: Vec<Truth>,
    servers: Vec<Server>,
    flights: Vec<(Millis, Flight)>,
    sent: Vec<Sent>,
    /// Every account in every answer that has reached the phone.
    came: Vec<(ComputerKey, Value)>,
    is_in_front: bool,
    is_touched: bool,
    /// The holds of this core by their command.
    holds: BTreeMap<CommandId, Held>,
    /// The button that is being held offers a new use, and not to ask about an old one.
    is_new: bool,
    commands: u64,
    /// The lines of commands without an end, and what else is on the storage.
    lines: BTreeSet<CommandId>,
    owed: BTreeMap<(ComputerId, String), OwedLine>,
    /// What waits for the next write.
    waiting: Vec<((ComputerId, String), Option<OwedLine>)>,
    unsettled: Vec<Unsettled>,
    /// When each request was held first. Only a button for a new use makes one.
    first_held: BTreeMap<String, Millis>,
    /// Requests that have used a second reset, because their computer had forgotten them.
    pub forgotten: usize,
    /// How holds have ended, for the test that every end was seen.
    pub outcomes: BTreeSet<&'static str>,
    pub log: Vec<String>,
}

fn key_of(number: ComputerId) -> ComputerKey {
    format!("computer {}", number.0).as_str().into()
}

fn of_one_account(one: &Value, other: &Value) -> bool {
    let person = |of: &Value| of["person_id"].as_str().map(ToOwned::to_owned);
    let is_one = match (person(one), person(other)) {
        (Some(one), Some(other)) => one == other,
        _ => true,
    };
    one["provider"] == other["provider"] && one["account"] == other["account"] && is_one
}

impl World {
    pub fn new(computers: usize, seed: u64) -> Self {
        let mut random = Random::new(seed);
        let truth = ACCOUNTS.map(|_| Truth {
            used: [100.0, 40.0],
            saved: [1 + random.below(3) as u32, random.below(3) as u32],
            uses: Vec::new(),
        });
        let mut world = Self {
            now: 0,
            random,
            quotas: Quotas::new(at(0)),
            changes: Changes::start(Found::default(), at(0)).0,
            core: 0,
            handled: 0,
            ends_at: None,
            truth: truth.into(),
            servers: Vec::new(),
            flights: Vec::new(),
            sent: Vec::new(),
            came: Vec::new(),
            is_in_front: false,
            is_touched: false,
            holds: BTreeMap::new(),
            is_new: false,
            commands: 0,
            lines: BTreeSet::new(),
            owed: BTreeMap::new(),
            waiting: Vec::new(),
            unsettled: Vec::new(),
            first_held: BTreeMap::new(),
            forgotten: 0,
            outcomes: BTreeSet::new(),
            log: Vec::new(),
        };
        for _ in 0..computers {
            world.pair();
        }
        world.show(true);
        world
    }

    pub fn story(&self) -> String {
        self.log.join("\n")
    }

    // The computers

    pub fn pair(&mut self) {
        let mut server = Server {
            is_paired: true,
            is_here: true,
            offers: ALL,
            has_new_causes: false,
            seen: BTreeMap::new(),
            is_merged: self.random.once_in(3),
            is_locked: self.random.once_in(6),
            older: BTreeMap::new(),
            journal: BTreeMap::new(),
            tried_with: BTreeMap::new(),
            last_reset: BTreeMap::new(),
            mood: Mood::Any,
            watches: BTreeSet::new(),
        };
        for account in 0..ACCOUNTS.len() {
            if !self.random.once_in(4) {
                server
                    .seen
                    .insert(account, self.truth[account].seen(self.now));
            }
        }
        self.servers.push(server);
        self.tell_computers();
        self.change(Change::SessionUp(ComputerId(self.servers.len() as u32)));
    }

    /// The paired ones, by their place.
    pub fn paired(&self) -> Vec<usize> {
        let servers = self.servers.iter().enumerate();
        let paired = servers.filter(|(_, server)| server.is_paired);
        paired.map(|(place, _)| place).collect()
    }

    pub fn unpair(&mut self, place: usize) {
        let number = ComputerId(place as u32 + 1);
        self.servers[place].is_paired = false;
        self.sessions_end(place);
        // What nobody can ask about any more keeps the others waiting.
        for open in &mut self.unsettled {
            if open.computer == number {
                open.is_guard = true;
                open.last_sent_at = open.out_since.unwrap_or(open.last_sent_at);
            }
        }
        self.owed.retain(|(computer, _), _| *computer != number);
        self.tell_computers();
        self.change(Change::Unpaired(number));
    }

    fn sessions_end(&mut self, place: usize) {
        self.servers[place].is_here = false;
        self.servers[place].watches.clear();
        for (_, flight) in &mut self.flights {
            if let Flight::ReadEnds(_, its, answer) = flight
                && *its == place
            {
                *answer = None;
            }
        }
    }

    pub fn goes_away(&mut self, place: usize) {
        if self.servers[place].is_here {
            self.sessions_end(place);
            self.tell_computers();
            self.change(Change::SessionDown(ComputerId(place as u32 + 1)));
        }
    }

    pub fn comes_back(&mut self, place: usize) {
        if !self.servers[place].is_here {
            self.servers[place].is_here = true;
            if self.random.once_in(3) {
                // It was off, and has only what it has written down some time ago.
                let older = self.servers[place].older.clone();
                self.servers[place].seen = older;
            }
            self.tell_computers();
            self.change(Change::SessionUp(ComputerId(place as u32 + 1)));
        }
    }

    pub fn updates(&mut self, place: usize) {
        self.goes_away(place);
        self.servers[place].has_new_causes = true;
        self.comes_back(place);
    }

    fn tell_computers(&mut self) {
        let servers = (1..).zip(&self.servers);
        let paired = servers.filter(|(_, server)| server.is_paired);
        let computers = paired.map(|(number, server)| Computer {
            key: key_of(ComputerId(number)),
            number: ComputerId(number),
            is_here: server.is_here,
            offers: Some(server.offers),
        });
        let computers = computers.collect();
        self.event(Event::Computers(computers));
    }

    /// The computer gets back an old backup, or is set up anew. It knows none of the requests any more.
    pub fn forgets(&mut self, place: usize) {
        self.log.push(format!("{}     {place} forgets", self.now));
        let server = &mut self.servers[place];
        server.journal.clear();
        server.tried_with.clear();
        server.last_reset.clear();
    }

    /// The computer reads the provider, for one account or for all.
    pub fn is_read_anew(&mut self, place: usize) {
        let account = self.random.below(ACCOUNTS.len() + 1);
        if self.random.once_in(3) {
            self.servers[place].older = self.servers[place].seen.clone();
        }
        let now = self.now;
        let fails = self.random.once_in(4);
        let server = &mut self.servers[place];
        for (its, seen) in &mut server.seen {
            if account == ACCOUNTS.len() || *its == account {
                match fails {
                    true => seen.is_stale = true,
                    false => *seen = self.truth[*its].seen(now),
                }
            }
        }
        self.notice(place);
    }

    /// Somebody signs in or out there, or it learns who the people of the workspace are, or forgets it.
    pub fn has_other_accounts(&mut self, place: usize) {
        let account = self.random.below(ACCOUNTS.len());
        let server = &mut self.servers[place];
        if self.random.once_in(2) {
            server.is_merged = !server.is_merged;
        } else if server.seen.remove(&account).is_none() {
            server
                .seen
                .insert(account, self.truth[account].seen(self.now));
        }
        self.notice(place);
    }

    /// Its vault is locked or opened. Meanwhile it tells only what it knows without the vault.
    pub fn is_locked_or_opened(&mut self, place: usize) {
        let server = &mut self.servers[place];
        server.is_locked = !server.is_locked;
        self.notice(place);
    }

    /// Work uses up what is left, or a limit starts over.
    pub fn somebody_works(&mut self) {
        let account = self.random.below(ACCOUNTS.len());
        let used = self.random.below(1_050) as f64 / 10.0;
        let which = self.random.below(2);
        self.truth[account].used[which] = used;
        if self.random.once_in(6) {
            self.truth[account].saved[which] += 1;
        }
    }

    fn notice(&mut self, place: usize) {
        let watches: Vec<_> = self.servers[place].watches.iter().copied().collect();
        for watch in watches {
            let after = self.random.between(0, 2 * SECOND);
            self.fly(after, Flight::Notice(place, watch));
        }
    }

    pub fn a_watch_breaks(&mut self, place: usize) {
        let watch = self.servers[place].watches.pop_first();
        if let Some(watch) = watch {
            self.fly(0, Flight::WatchEnds(watch));
        }
    }

    // The person

    pub fn show(&mut self, is_in_front: bool) {
        self.is_in_front = is_in_front;
        self.is_touched &= is_in_front;
        self.event(Event::InFront(is_in_front));
    }

    pub fn touch(&mut self, is_touched: bool) {
        self.is_touched = is_touched && self.is_in_front;
        self.event(Event::Touched(is_touched));
    }

    pub fn open_or_close(&mut self) {
        if !self.is_in_front {
            return;
        }
        let page = self.quotas.page();
        let keys = page.cards.iter().flat_map(|card| &card.accounts);
        let keys: Vec<AccountKey> = keys.map(|row| row.key.clone()).collect();
        if keys.is_empty() || self.random.once_in(4) {
            return self.event(Event::Close);
        }
        let key = keys[self.random.below(keys.len())].clone();
        self.event(Event::Open(key));
    }

    /// Holds a button on the page of the open account. Gives back whether there was one.
    pub fn holds_a_button(&mut self, only_again: bool) -> bool {
        if !self.is_in_front {
            return false;
        }
        let Some(page) = self.quotas.account() else {
            return false;
        };
        let rows = page.resets.into_iter().flat_map(|resets| resets.rows);
        let rows = rows.filter(|row| match &row.button {
            Some(Button::Hold) => !only_again,
            Some(Button::HoldAgain { .. }) => true,
            _ => false,
        });
        let kinds: Vec<(Option<ResetKind>, bool)> = rows
            .map(|row| (row.kind, row.button == Some(Button::Hold)))
            .collect();
        if kinds.is_empty() {
            return false;
        }
        let (kind, is_new) = kinds[self.random.below(kinds.len())].clone();
        self.is_new = is_new;
        let before = self.holds.len();
        let core = self.core;
        self.event(Event::Held {
            account: page.row.key,
            kind,
        });
        // A button that is there works, unless the app has ended just then.
        let goes = self.core != core || self.holds.len() > before;
        assert!(goes, "{}", self.story());
        true
    }

    /// Goes through all accounts for a button that asks about a hold, and holds it. Gives back the place of its computer.
    pub fn asks_again(&mut self) -> Option<usize> {
        let page = self.quotas.page();
        let keys = page.cards.iter().flat_map(|card| &card.accounts);
        let keys: Vec<_> = keys.map(|row| row.key.clone()).collect();
        for key in keys {
            if !self.is_in_front {
                return None;
            }
            self.event(Event::Open(key));
            let sent = self.sent.len();
            if self.holds_a_button(true) {
                self.run(SECOND);
                let sent = self.sent.get(sent)?;
                return Some(sent.computer.0 as usize - 1);
            }
        }
        None
    }

    pub fn signs_everybody_out(&mut self, place: usize) {
        self.servers[place].seen.clear();
        self.notice(place);
    }

    // The app

    /// The app is closed for so long. What has left before goes its way meanwhile.
    pub fn is_closed_for(&mut self, span: Millis) {
        let end = self.now + span;
        let mut left: Vec<(Millis, Flight)> = self
            .flights
            .extract_if(.., |(due, flight)| {
                *due <= end && matches!(flight, Flight::Does(_))
            })
            .collect();
        left.sort_by_key(|(due, _)| *due);
        for (due, flight) in left {
            self.now = self.now.max(due);
            self.land(flight);
        }
        self.now = end;
        self.start_anew();
    }

    /// The app ends at any moment and begins with what is on the storage.
    pub fn start_anew(&mut self) {
        self.log.push(format!("{} --- a new start", self.now));
        self.ends_at = None;
        self.core += 1;
        if self.random.once_in(2) {
            self.writes();
        }
        self.waiting.clear();
        // Unpairing a computer makes the other computers wait for its open requests, and that is written within a second. If the app ends
        // before that, nobody knows of those requests any more. So the world forgets them here, too.
        self.only_the_storage_knows();
        self.holds.clear();
        self.is_touched = false;
        for server in &mut self.servers {
            server.is_here = false;
            server.watches.clear();
        }
        self.flights.retain(|(_, flight)| match flight {
            // What has left goes its way.
            Flight::Does(_) => true,
            _ => false,
        });
        let lines = self.lines.iter().map(|id| FoundLine {
            id: *id,
            kind: Kind::UseSavedReset.word().into(),
            computer: None,
        });
        let owed = self.owed.iter();
        let found = Found {
            lines: lines.collect(),
            owed: owed
                .map(|((computer, _), line)| (*computer, line.clone()))
                .collect(),
        };
        self.quotas = Quotas::new(at(self.now));
        let (changes, said) = Changes::start(found, at(self.now));
        self.changes = changes;
        self.does(said, None);
        self.lines.clear();
        self.event(Event::Resets(self.changes.resets()));
        self.tell_computers();
        self.show(true);
        for place in self.paired() {
            self.comes_back(place);
        }
    }

    /// Whatever was on its way may have arrived, and what the last core hadn't written yet it has never known.
    fn only_the_storage_knows(&mut self) {
        self.unsettled.clear();
        let content_of =
            |line: &OwedLine| -> Value { serde_json::from_str(&line.content).expect("it's JSON") };
        for ((_, key), line) in &self.owed {
            let content = content_of(line);
            let request = content["request"].as_str().expect("an id");
            if self.unsettled.iter().any(|open| open.request == request) {
                continue;
            }
            // Nobody can ask any more if no line says whom.
            let its = (self.owed.iter())
                .find(|((_, its), line)| its == key && content_of(line)["is_its"] == true);
            let its = its.map_or(ComputerId(0), |((computer, _), _)| *computer);
            // The world knows what has left, whatever the line says.
            let sent = self.sent.iter().filter(|sent| {
                sent.params["request_id"] == request && sent.fate != Fate::DidNotRun
            });
            let last_sent = sent.map(|sent| sent.at).max();
            let is_written = last_sent.is_none_or(|at| line.since >= at - LEEWAY);
            assert!(is_written, "{request} has left again: {}", self.story());
            let first_held_at = self.first_held.get(request).copied();
            let reset: phone_quotas::SavedReset =
                serde_json::from_value(content["reset"].clone()).expect("a reset");
            self.unsettled.push(Unsettled {
                request: request.to_owned(),
                params: serde_json::from_str(&reset.params(request)).expect("it's JSON"),
                computer: its,
                first_held_at: first_held_at.unwrap_or(line.since),
                last_sent_at: line.since,
                out_since: None,
                is_guard: content["guard"] == true,
                in_doubt: true,
            });
        }
    }

    fn writes(&mut self) {
        for (place, line) in std::mem::take(&mut self.waiting) {
            let is_paired = self.servers[place.0.0 as usize - 1].is_paired;
            match line {
                Some(line) if is_paired => _ = self.owed.insert(place, line),
                _ => _ = self.owed.remove(&place),
            }
        }
    }

    // What happens

    fn fly(&mut self, after: Millis, flight: Flight) {
        self.flights.push((self.now + after, flight));
    }

    /// Whether the app ends with this event.
    fn is_the_last(&mut self) -> bool {
        self.handled += 1;
        self.ends_at == Some(self.handled)
    }

    fn event(&mut self, event: Event) {
        self.log.push(format!("{} {event:?}", self.now));
        let ends = self.is_the_last();
        let mut orders = self.quotas.handle(event, at(self.now));
        if ends {
            orders.truncate(self.random.below(orders.len() + 1));
        }
        let core = self.core;
        for order in orders {
            self.log.push(format!("{}     {order:?}", self.now));
            self.is_ordered(order);
            if self.core != core {
                return;
            }
        }
        if ends {
            return self.start_anew();
        }
        self.check();
    }

    fn is_ordered(&mut self, order: Order) {
        assert!(
            self.is_in_front || matches!(order, Order::Unwatch(_)),
            "nobody sees the page: {}",
            self.story()
        );
        let place = |key: &ComputerKey| {
            let keys = (1..=self.servers.len() as u32).map(|number| key_of(ComputerId(number)));
            keys.into_iter()
                .position(|its| its == *key)
                .expect("it's there")
        };
        match order {
            Order::Read { id, computer, time } => {
                let place = place(&computer);
                assert!(self.servers[place].is_here && self.servers[place].is_paired);
                let good = self.servers[place].mood == Mood::Good;
                let (after, answer) = match self.random.below(10) {
                    0 if !good => (self.random.between(0, 2 * time), None),
                    1 if !good => (self.random.between(0, 2 * time), Some(json!({"what": 1}))),
                    // The answer is made now and can come late, after a newer one.
                    2 if !good => (self.random.between(0, 2 * time), Some(self.usage(place))),
                    _ => (self.random.between(0, 500), Some(self.usage(place))),
                };
                self.fly(after, Flight::ReadEnds(id, place, answer));
            }
            Order::Watch { id, computer } => {
                let place = place(&computer);
                assert!(self.servers[place].is_here);
                assert!(self.servers[place].watches.is_empty(), "one is enough");
                if self.servers[place].mood == Mood::Any && self.random.once_in(6) {
                    self.fly(100, Flight::WatchEnds(id));
                } else {
                    self.servers[place].watches.insert(id);
                }
            }
            Order::Unwatch(id) => {
                for server in &mut self.servers {
                    server.watches.remove(&id);
                }
            }
            Order::ResetIsRead(reset) => self.change(Change::ResetIsRead(reset)),
            Order::UseReset { id, computer, tap } => {
                let computer = ComputerId(place(&computer) as u32 + 1);
                self.commands += 1;
                let command = CommandId(self.commands);
                let held = Held {
                    id,
                    read_at: self.quotas.account().and_then(|page| page.read_at),
                    at: REAL + self.now,
                };
                self.holds.insert(command, held);
                if self.is_new {
                    // A new request is named after its command.
                    (self.first_held).insert(format!("{:016x}", command.0), REAL + self.now);
                }
                self.change(Change::Tap(Command {
                    id: command,
                    computer,
                    given: Given::First,
                    tap: Tap::UseSavedReset(tap),
                    until: None,
                }));
            }
        }
    }

    /// Something for `phone-changes`, and what the work loop does with it.
    fn change(&mut self, event: Change) {
        self.log.push(format!("{} {event:?}", self.now));
        let answer = match &event {
            Change::Ended(_, Outcome::Ran(answer)) => Some(answer.clone()),
            _ => None,
        };
        let ends = self.is_the_last();
        let before = self.changes.resets();
        let mut said = self.changes.handle(event, at(self.now));
        if ends {
            said.truncate(self.random.below(said.len() + 1));
        }
        let core = self.core;
        if !ends && self.changes.resets() != before {
            self.event(Event::Resets(self.changes.resets()));
            if self.core != core {
                return;
            }
        }
        self.does(said, answer.as_ref());
        if ends {
            self.start_anew();
        }
    }

    fn does(&mut self, said: Vec<Action>, answer: Option<&Answer>) {
        for action in said {
            self.log.push(format!("{}     {action:?}", self.now));
            match action {
                Action::StoreOwed(computer, line) => {
                    let place = (computer, line.key.clone());
                    self.waiting.push((place, Some(line)));
                    self.fly(SECOND, Flight::Tidy);
                }
                Action::DeleteOwed { computer, key, .. } => {
                    self.waiting.push(((computer, key), None));
                    self.fly(SECOND, Flight::Tidy);
                }
                Action::StoreLine { id, .. } => {
                    let after = self.random.between(0, 50);
                    self.fly(after, Flight::Line(id));
                }
                Action::Send {
                    change,
                    command,
                    computer,
                    call,
                    ..
                } => {
                    let command = command.expect("it's a hold");
                    assert!(self.lines.contains(&command), "a line comes first");
                    let params = serde_json::from_str(&call.params).expect("it's JSON");
                    self.send(change, command, computer, params);
                }
                Action::Reply(reply) => {
                    self.lines.remove(&reply.id);
                    let Some(Held { id, .. }) = self.holds.remove(&reply.id) else {
                        continue;
                    };
                    let end = hold_end(&reply.end, answer);
                    let open = self.changes.resets();
                    let core = self.core;
                    self.event(Event::HoldEnded { id, end, open });
                    if self.core != core {
                        return;
                    }
                }
                Action::EndLine(id, _) => _ = self.lines.remove(&id),
                Action::Progress(..) => {}
                action => panic!("nobody has asked for it: {action:?}"),
            }
        }
    }

    /// The promise that everything here is about: while nobody knows what became of a request, nothing else goes for its account.
    fn send(&mut self, change: ChangeId, command: CommandId, computer: ComputerId, params: Value) {
        let place = computer.0 as usize - 1;
        assert!(self.servers[place].is_paired && self.servers[place].is_here);
        let request = params["request_id"].as_str().expect("an id").to_owned();
        let held = &self.holds[&command];
        let (read_at, held_at) = (held.read_at, held.at);
        let now = REAL + self.now;
        // No request leaves that wasn't offered as a new one, now or before. And a computer that has forgotten one would use a second
        // reset, so that can be for one day at most.
        let first = self.first_held.get(&request).copied();
        let first_held_at =
            first.unwrap_or_else(|| panic!("nobody has offered {request}: {}", self.story()));
        let is_in_time = held_at < first_held_at + DAY;
        assert!(is_in_time, "{request} is too old: {}", self.story());
        let is_known = self.unsettled.iter().any(|open| open.request == request);
        for open in &self.unsettled {
            if open.request == request {
                assert_eq!((&open.params, open.computer), (&params, computer));
                assert!(!open.is_guard, "it's over: {}", self.story());
            } else if of_one_account(&open.params, &params) {
                let is_over = now >= open.last_sent_at + 30 * MINUTE
                    && read_at.is_some_and(|at| at > open.last_sent_at);
                // A repeat has kept that wait before it went for the first time, and it can't use a second one.
                let may = match open.is_guard {
                    true => open.computer == computer || is_over || is_known,
                    false => open.is_old(now) && (is_over || is_known),
                };
                assert!(may, "{request} beside {open:?}: {}", self.story());
            }
        }
        if is_known {
            let mut unsettled = self.unsettled.iter_mut();
            let open = unsettled.find(|open| open.request == request);
            open.expect("it's known").out_since = Some(now);
        } else {
            self.unsettled.push(Unsettled {
                request,
                params: params.clone(),
                computer,
                first_held_at,
                last_sent_at: now,
                out_since: Some(now),
                is_guard: false,
                in_doubt: false,
            });
        }
        let fate = match self.servers[place].mood {
            Mood::Good => Fate::Good,
            Mood::Any => FATES[self.random.below(FATES.len())],
        };
        self.log.push(format!("{}         {fate:?}", self.now));
        let send = self.sent.len();
        self.sent.push(Sent {
            at: now,
            change,
            computer,
            params,
            fate,
            answer: None,
        });
        let soon = self.random.between(0, 3 * SECOND);
        let late = 30 * SECOND + self.random.between(0, 2 * SECOND);
        match fate {
            Fate::Good | Fate::Refused(_) | Fate::ProviderSilent { .. } | Fate::ProviderRefuses => {
                self.fly(soon, Flight::Does(send));
                self.fly(soon + 100, Flight::Answers(send));
            }
            Fate::AnswerLost => {
                self.fly(soon, Flight::Does(send));
                self.fly(late, Flight::Ends(send, Outcome::Unknown));
            }
            Fate::Nonsense => {
                self.fly(soon, Flight::Does(send));
                let nonsense = Answer::Body(b"{\"what\":1}".to_vec());
                self.fly(soon + 100, Flight::Ends(send, Outcome::Ran(nonsense)));
            }
            Fate::Lost => self.fly(late, Flight::Ends(send, Outcome::Unknown)),
            Fate::DoneLate => {
                self.fly(late, Flight::Ends(send, Outcome::Unknown));
                let later = late + self.random.between(0, MINUTE);
                self.fly(later, Flight::Does(send));
            }
            Fate::DidNotRun => {
                let end = Outcome::DidNotRun(WhyNot::NotReady);
                self.fly(soon, Flight::Ends(send, end));
            }
        }
    }

    /// What the phone may think of a request after this end, by the rules once more.
    fn has_heard(&mut self, send: usize, outcome: &Outcome) {
        let sent = &self.sent[send];
        let request = sent.params["request_id"].clone();
        let Some(place) = (self.unsettled.iter()).position(|open| request == open.request) else {
            return;
        };
        let open = &mut self.unsettled[place];
        let out_since = open.out_since.take();
        if open.is_guard {
            return;
        }
        if !matches!(outcome, Outcome::DidNotRun(_)) {
            open.last_sent_at = out_since.unwrap_or(open.last_sent_at);
        }
        let is_over = match outcome {
            Outcome::DidNotRun(_) => !open.in_doubt,
            Outcome::Unknown | Outcome::LeftOut => false,
            Outcome::Ran(Answer::Body(body)) => {
                let body: Value = serde_json::from_slice(body).expect("it's JSON");
                let echo = &body["result"]["person_id"];
                body["result"]["outcome"].is_string() && *echo == sent.params["person_id"]
            }
            Outcome::Ran(Answer::Refused { code, .. }) => match code.as_str() {
                "recently_reset" | "provider_refused" => true,
                "provider_unavailable" => false,
                _ if open.in_doubt => {
                    open.is_guard = true;
                    return;
                }
                _ => true,
            },
        };
        if is_over {
            self.unsettled.remove(place);
        } else {
            open.in_doubt = true;
        }
    }

    fn land(&mut self, flight: Flight) {
        match flight {
            Flight::ReadEnds(id, place, answer) => {
                if let Some(answer) = &answer {
                    let accounts = answer["result"].as_array().into_iter().flatten();
                    let key = key_of(ComputerId(place as u32 + 1));
                    for account in accounts.map(|account| (key.clone(), account.clone())) {
                        if !self.came.contains(&account) {
                            self.came.push(account);
                        }
                    }
                }
                let came = match answer {
                    Some(answer) => Came::Answer(answer.to_string().into_bytes()),
                    None => Came::NoAnswer,
                };
                self.event(Event::Read(id, came));
            }
            Flight::Notice(place, watch) => {
                if self.servers[place].watches.contains(&watch) {
                    self.event(Event::Noticed(watch));
                }
            }
            Flight::WatchEnds(watch) => self.event(Event::WatchEnded(watch)),
            Flight::Line(id) => {
                self.lines.insert(id);
                self.writes();
                self.change(Change::LineStored(id));
            }
            Flight::Tidy => self.writes(),
            Flight::Does(send) => {
                let sent = &self.sent[send];
                let (place, fate) = (sent.computer.0 as usize - 1, sent.fate);
                let params = sent.params.clone();
                let answer = self.uses_a_reset(place, &params, fate);
                self.log
                    .push(format!("{}         done: {answer:?}", self.now));
                self.sent[send].answer = Some(answer);
                self.look_at_the_uses();
            }
            Flight::Answers(send) => {
                let answer = self.sent[send].answer.clone().expect("it was done");
                self.land(Flight::Ends(send, Outcome::Ran(answer)));
            }
            Flight::Ends(send, outcome) => {
                self.has_heard(send, &outcome);
                self.change(Change::Ended(self.sent[send].change, outcome));
            }
        }
    }

    /// Lets the time go on.
    pub fn run(&mut self, span: Millis) {
        let end = self.now + span;
        loop {
            let next = (self.flights.iter().enumerate())
                .map(|(place, (due, _))| (*due, place))
                .min();
            let quotas = self.quotas.wake_at();
            let changes = self.changes.wake_at();
            let wake = quotas.into_iter().chain(changes).min();
            match (next, wake) {
                (Some((due, place)), wake) if due <= end && wake.is_none_or(|at| due <= at) => {
                    let (_, flight) = self.flights.remove(place);
                    self.now = self.now.max(due);
                    self.land(flight);
                }
                (_, Some(at)) if at <= end => {
                    self.now = self.now.max(at);
                    if changes == Some(at) {
                        self.change(Change::Tick);
                    } else {
                        self.event(Event::Tick);
                    }
                }
                _ => break,
            }
        }
        self.now = end;
    }

    // The service

    fn usage(&self, place: usize) -> Value {
        let server = &self.servers[place];
        // What can't be compared with anything.
        let read_at = moment(REAL);
        let mut accounts = vec![
            json!({"provider": "openrouter", "credentialRef": "key", "fetchedAt": read_at,
            "usage": {"primary": {"usedPercent": 10 + place, "windowMinutes": 1_440}}}),
        ];
        if server.is_locked {
            return json!({"completeProviders": [], "result": accounts});
        }
        for (account, seen) in &server.seen {
            let (provider, id, person) = ACCOUNTS[*account];
            let mut person = person;
            if server.is_merged && person.is_some() {
                let first = server.seen.keys().next();
                if first != Some(account) {
                    continue;
                }
                person = None;
            }
            let mut row = seen.json(provider, id, person);
            if seen.is_stale {
                row["causes"] = if server.has_new_causes {
                    json!([{"code":"new_provider_limit","group":"new_group"}])
                } else if (*account + place).is_multiple_of(3) {
                    json!([{"code":"provider_has_a_fault","group":"provider","values":{"provider":{"id":provider}}}])
                } else if (*account + place).is_multiple_of(2) {
                    json!([false])
                } else {
                    json!([{"code":"future_code","group":"provider"}])
                };
            }
            accounts.push(row);
        }
        // What isn't shown, and what has no number.
        accounts.push(json!({"provider": "jetbrains", "errorClass": "no_quota_reported"}));
        accounts.push(
            json!({"provider": "antigravity", "account": "m@example.com", "fetchedAt": read_at,
            "usage": {"unmeteredPools": [{"id": "g", "charge": "included"}]}}),
        );
        // A key without a name is never among them.
        let complete = ["codex", "claude", "jetbrains", "antigravity"];
        json!({"completeProviders": complete, "result": accounts})
    }

    fn uses_a_reset(&mut self, place: usize, params: &Value, fate: Fate) -> Answer {
        let refuse = |code: &str, detail: Option<Value>| Answer::Refused {
            code: code.into(),
            detail: detail.map(|detail| detail.to_string().into_bytes()),
            message: None,
        };
        let answer =
            |body: &Value| Answer::Body(json!({ "result": body }).to_string().into_bytes());
        if let Fate::Refused(code) = fate {
            return refuse(code, None);
        }
        let server = &mut self.servers[place];
        let request = params["request_id"].as_str().expect("an id");
        if let Some(end) = server.journal.get(request) {
            return answer(end);
        }
        let person = params["person_id"].as_str();
        let mut its = server.seen.keys().copied().filter(|account| {
            let (provider, id, _) = ACCOUNTS[*account];
            params["provider"] == provider && params["account"] == id
        });
        let account = match (person, server.is_merged) {
            (Some(_), true) => None,
            (Some(person), false) => its.find(|account| ACCOUNTS[*account].2 == Some(person)),
            (None, is_merged) => {
                let first = its.next();
                if !is_merged && first.is_some_and(|account| ACCOUNTS[account].2.is_some()) {
                    return refuse("person_required", None);
                }
                first
            }
        };
        // The provider doesn't know a request either. Only the computer can say that it was done.
        let first = server.tried_with.get(request).copied();
        let account = match first {
            Some(first) => Some(first).filter(|first| server.seen.contains_key(first)),
            None => account,
        };
        let Some(account) = account else {
            return refuse("unknown_account", None);
        };
        server.tried_with.insert(request.to_owned(), account);
        // One without a person can have been for another one of its people before it was forgotten.
        let was_used = (self.truth.iter()).any(|truth| truth.uses.iter().any(|it| it == request));
        let (now, truth) = (REAL + self.now, &mut self.truth[account]);
        let has_used = first.is_some() && was_used;
        let last = server.last_reset.get(&account).copied();
        if let Some(last) = last.filter(|last| now - last < 30 * MINUTE && !has_used) {
            return refuse(
                "recently_reset",
                Some(json!({"last_reset_at": moment(last)})),
            );
        }
        let which = usize::from(params["kind"] == "session");
        let mut use_one = || {
            if has_used {
                return "already_redeemed";
            }
            if truth.saved[which] == 0 {
                return "no_credit";
            }
            truth.saved[which] -= 1;
            truth.used = [0.0, truth.used[1]];
            truth.uses.push(request.to_owned());
            self.forgotten += usize::from(was_used);
            "reset"
        };
        match fate {
            Fate::ProviderSilent { done } => {
                if done {
                    use_one();
                }
                return refuse("provider_unavailable", None);
            }
            Fate::ProviderRefuses => return refuse("provider_refused", None),
            _ => {}
        }
        let outcome = use_one();
        let mut end =
            json!({"outcome": outcome, "request_id": request, "redeemed_at": moment(now)});
        if let Some(person) = person {
            end["person_id"] = person.into();
        }
        if outcome != "no_credit" {
            server.last_reset.insert(account, now);
        }
        server.journal.insert(request.to_owned(), end.clone());
        self.notice(place);
        answer(&end)
    }

    // The promises

    /// One hold uses at most one reset, at whichever computer. Only a computer that has forgotten a request within its day can break that,
    /// and the phone can't know of it.
    fn look_at_the_uses(&self) {
        let uses: Vec<&String> = self.truth.iter().flat_map(|it| &it.uses).collect();
        let different: BTreeSet<_> = uses.iter().collect();
        let second = uses.len() - different.len();
        assert_eq!(second, self.forgotten, "two for one: {}", self.story());
    }

    fn check(&self) {
        let page = self.quotas.page();
        self.each_number_has_come(&page);
        self.no_account_stands_twice(&page);
        // What the page offers and what would be sent is the same.
        let Some(open) = self.quotas.account() else {
            return;
        };
        let key = &open.row.key;
        let is_on_the_page =
            (page.cards.iter().flat_map(|card| &card.accounts)).any(|row| row.key == *key);
        if open.standing == Standing::Here {
            assert!(is_on_the_page, "{}", self.story());
        }
        for row in open.resets.iter().flat_map(|resets| &resets.rows) {
            let is_running = self
                .changes
                .resets()
                .0
                .iter()
                .any(|it| it.state == ResetState::Running);
            match &row.button {
                Some(Button::Working | Button::Blocked(Blocked::ByAnother)) => {
                    assert!(
                        is_running || !self.unsettled.is_empty() || !self.holds.is_empty(),
                        "it waits for nothing: {}",
                        self.story()
                    );
                }
                Some(Button::HoldAgain { computer }) => {
                    let now = REAL + self.now;
                    let is_its = |open: &Unsettled| {
                        !open.is_guard
                            && now < open.first_held_at + DAY
                            && key_of(open.computer) == *computer
                    };
                    assert!(self.unsettled.iter().any(is_its), "{}", self.story());
                }
                _ => {}
            }
            if row.outcome == Some(ResetOutcome::NobodyKnows) {
                let now = REAL + self.now;
                let is_its = |open: &Unsettled| {
                    open.is_old(now)
                        && open.in_doubt
                        && open.params["account"] == account_of(key)
                        && open.params["kind"].as_str() == row.kind.as_ref().map(word)
                };
                assert!(self.unsettled.iter().any(is_its), "{}", self.story());
            }
            // "Nothing was used" is only said of what has surely not been used.
            let is_shared = matches!(key, AccountKey::Shared { .. });
            if is_shared && row.outcome == Some(ResetOutcome::NotReached) {
                let in_doubt = self.unsettled.iter().any(|open| {
                    !open.is_guard
                        && !open.is_old(REAL + self.now)
                        && open.in_doubt
                        && open.params["account"] == account_of(key)
                        && open.params["kind"].as_str() == row.kind.as_ref().map(word)
                        && self.is_of(key, &open.params)
                });
                assert!(!in_doubt, "{}", self.story());
            }
        }
    }

    fn is_of(&self, key: &AccountKey, params: &Value) -> bool {
        match key {
            AccountKey::Shared { person, .. } | AccountKey::Own { person, .. } => {
                person.as_deref() == params["person_id"].as_str()
            }
            AccountKey::SameKey { .. } => false,
        }
    }

    fn each_number_has_come(&self, page: &Page) {
        for card in &page.cards {
            let mut full = 0;
            for row in &card.accounts {
                let (computer, id, person) = match &row.key {
                    AccountKey::SameKey { .. } => panic!("no computer here names its keys"),
                    AccountKey::Shared {
                        account, person, ..
                    } => (None, Some(account), person),
                    AccountKey::Own {
                        computer,
                        account,
                        person,
                        ..
                    } => (Some(computer), account.as_ref(), person),
                };
                let is_it = |(from, came): &(ComputerKey, Value)| {
                    computer.is_none_or(|computer| computer == from)
                        && came["provider"] == *card.provider
                        && came["account"].as_str() == id.map(|id| &**id)
                        && came["personId"].as_str() == person.as_deref()
                        && came["savedResets"]["availableCount"].as_u64().unwrap_or(0)
                            == u64::from(row.saved_resets)
                        && percents(came).eq(row.limits.iter().map(|limit| limit.used_percent))
                };
                // One whole answer has all of it.
                assert!(self.came.iter().any(is_it), "{row:?}: {}", self.story());
                for limit in &row.limits {
                    let is_used_up = limit.used_percent >= 100.0;
                    assert_eq!(limit.tone == Tone::UsedUp, is_used_up, "{}", self.story());
                    full += usize::from(is_used_up);
                }
            }
            for together in &card.together {
                if together.tone == Tone::UsedUp {
                    assert!(full >= together.accounts as usize, "{}", self.story());
                }
            }
        }
    }

    fn no_account_stands_twice(&self, page: &Page) {
        let mut seen = BTreeSet::new();
        for row in page.cards.iter().flat_map(|card| &card.accounts) {
            assert!(seen.insert(row.key.clone()), "{}", self.story());
        }
        let providers: BTreeSet<_> = page.cards.iter().map(|card| &card.provider).collect();
        assert_eq!(providers.len(), page.cards.len());
    }

    /// Everything works again. After a while the page says what the computers say, and nobody waits for a reset.
    pub fn comes_to_rest(&mut self) {
        self.ends_at = None;
        self.touch(false);
        for place in self.paired() {
            self.servers[place].mood = Mood::Good;
            self.servers[place].is_locked = false;
            self.comes_back(place);
            // Everybody is signed in everywhere, because what became of a request can only be asked from the page of its account.
            for account in 0..ACCOUNTS.len() {
                let seen = self.truth[account].seen(self.now);
                self.servers[place].seen.insert(account, seen);
            }
            self.notice(place);
        }
        if !self.is_in_front {
            self.show(true);
        }
        self.run(5 * MINUTE);
        // The person asks about everything that is still in doubt.
        for _ in 0..20 {
            let page = self.quotas.page();
            let keys = page.cards.iter().flat_map(|card| &card.accounts);
            let keys: Vec<_> = keys.map(|row| row.key.clone()).collect();
            for key in keys {
                self.event(Event::Open(key));
                if self.holds_a_button(true) {
                    self.run(MINUTE);
                }
            }
        }
        let is_open = |state| matches!(state, ResetState::Guarded { .. });
        let left = self.changes.resets();
        assert!(
            left.0.iter().all(|open| is_open(open.state)),
            "{left:?}: {}",
            self.story()
        );
        let now = REAL + self.now;
        let mine = (self.unsettled.iter()).filter(|open| !open.is_guard && !open.is_old(now));
        assert_eq!(mine.count(), 0, "{}", self.story());

        // Every computer reads its providers, and tells it.
        for place in self.paired() {
            let now = self.now + 1;
            let server = &mut self.servers[place];
            for (account, seen) in &mut server.seen {
                *seen = self.truth[*account].seen(now);
            }
            self.notice(place);
        }
        self.run(2 * MINUTE);
        self.says_what_the_computers_say();
    }

    fn says_what_the_computers_say(&self) {
        let page = self.quotas.page();
        assert_eq!(page.state, PageState::Ready);
        assert!(!page.refresh_failed, "{}", self.story());
        // Each account of the world once, with the computers that have it. A workspace without people belongs to its computer alone.
        let mut expected = BTreeSet::new();
        for place in self.paired() {
            let server = &self.servers[place];
            let mut has_nobody = false;
            for account in server.seen.keys() {
                let (_, id, person) = ACCOUNTS[*account];
                let truth = &self.truth[*account];
                let own = match (person, server.is_merged) {
                    (Some(_), true) if has_nobody => continue,
                    (Some(_), true) => {
                        has_nobody = true;
                        Some(place)
                    }
                    _ => None,
                };
                let person = person.filter(|_| own.is_none());
                expected.insert((
                    own,
                    id,
                    person,
                    format!("{:?}", truth.used),
                    truth.count(*account),
                ));
            }
        }
        let rows = page
            .cards
            .iter()
            .filter(|card| ["codex", "claude"].contains(&&*card.provider));
        let rows = rows.flat_map(|card| &card.accounts);
        let shown: Vec<_> = rows
            .map(|row| {
                let (own, person) = match &row.key {
                    AccountKey::SameKey { .. } => panic!("no computer here names its keys"),
                    AccountKey::Shared { person, .. } => (None, person),
                    AccountKey::Own {
                        computer, person, ..
                    } => {
                        let mut servers = 0..self.servers.len();
                        let is_it =
                            |place: &usize| key_of(ComputerId(*place as u32 + 1)) == *computer;
                        (servers.find(is_it), person)
                    }
                };
                let used: Vec<f64> = row.limits.iter().map(|limit| limit.used_percent).collect();
                (
                    own,
                    account_of(&row.key),
                    person.as_deref().map(ToOwned::to_owned),
                    format!("{used:?}"),
                    row.saved_resets,
                )
            })
            .collect();
        let expected: BTreeSet<_> = expected
            .into_iter()
            .map(|(own, id, person, used, count)| {
                (
                    own,
                    id.to_owned(),
                    person.map(ToOwned::to_owned),
                    used,
                    count,
                )
            })
            .collect();
        assert_eq!(
            shown.len(),
            expected.len(),
            "{shown:?}\n{expected:?}\n{}",
            self.story()
        );
        let shown: BTreeSet<_> = shown.into_iter().collect();
        assert_eq!(shown, expected, "{}", self.story());

        let keys = page
            .cards
            .iter()
            .find(|card| &*card.provider == "openrouter");
        assert_eq!(
            keys.map(|card| card.accounts.len()),
            Some(self.paired().len())
        );
        assert!(page.cards.iter().all(|card| &*card.provider != "jetbrains"));
        let last = page.tiles.last().expect("a tile");
        assert_eq!(
            (&*last.provider, &last.shows),
            ("antigravity", &Shows::QuotaUnknown)
        );
        let left = page.tiles.iter().filter_map(|tile| match tile.shows {
            Shows::Limit { left, .. } => Some(left),
            _ => None,
        });
        assert!(left.is_sorted(), "the one that ends first comes first");
    }

    pub fn notes_the_outcomes(&mut self) {
        let page = self.quotas.account().and_then(|page| page.resets);
        for row in page.into_iter().flat_map(|resets| resets.rows) {
            let name = match row.outcome {
                None => continue,
                Some(ResetOutcome::Reset) => "reset",
                Some(ResetOutcome::AnEarlierOne { .. }) => "earlier",
                Some(ResetOutcome::NoneLeft) => "none left",
                Some(ResetOutcome::RecentlyReset { .. }) => "recently",
                Some(ResetOutcome::ProviderRefused { .. }) => "provider refused",
                Some(ResetOutcome::ProviderSilent) => "provider silent",
                Some(ResetOutcome::AccountGone) => "account gone",
                Some(ResetOutcome::PersonNeeded) => "person needed",
                Some(ResetOutcome::Refused { .. }) => "refused",
                Some(ResetOutcome::NotReached) => "not reached",
                Some(ResetOutcome::NotConfirmed) => "not confirmed",
                Some(ResetOutcome::NobodyKnows) => "nobody knows",
                Some(outcome) => panic!("nobody has said it: {outcome:?}"),
            };
            self.outcomes.insert(name);
        }
    }

    pub fn uses(&self) -> usize {
        self.truth.iter().map(|truth| truth.uses.len()).sum()
    }
}

impl Unsettled {
    /// Whether its day is over, so that it's dropped.
    fn is_old(&self, now: Millis) -> bool {
        now >= self.first_held_at + DAY - LEEWAY
    }
}

impl Truth {
    fn seen(&self, now: Millis) -> Seen {
        Seen {
            used: self.used,
            saved: self.saved,
            fetched_at: REAL + now,
            is_stale: false,
        }
    }

    fn count(&self, account: usize) -> u32 {
        match ACCOUNTS[account].0 {
            "claude" => self.saved[0] + self.saved[1],
            _ => self.saved[0],
        }
    }
}

impl Seen {
    fn json(&self, provider: &str, account: &str, person: Option<&str>) -> Value {
        let mut json = json!({"provider": provider, "account": account, "credentialRef": "its own",
            "accountInfo": {"email": "ada@example.com"}, "fetchedAt": moment(self.fetched_at),
            "usage": {"primary": {"usedPercent": self.used[0], "windowMinutes": 300},
                "secondary": {"usedPercent": self.used[1], "windowMinutes": 10_080}}});
        if let Some(person) = person {
            json["personId"] = person.into();
        }
        let [weekly, session] = self.saved;
        json["savedResets"] = match provider {
            "claude" => json!({"availableCount": weekly + session, "kinds": [
                {"kind": "weekly", "availableCount": weekly},
                {"kind": "session", "availableCount": session}]}),
            _ => json!({"availableCount": weekly}),
        };
        if self.is_stale {
            json["stale"] = json!({"class": "upstream_failed"});
        }
        json
    }
}

fn percents(account: &Value) -> impl Iterator<Item = f64> + '_ {
    let windows = ["primary", "secondary"].into_iter();
    windows.filter_map(|name| account["usage"][name]["usedPercent"].as_f64())
}

fn account_of(key: &AccountKey) -> String {
    match key {
        AccountKey::Shared { account, .. } => account.to_string(),
        AccountKey::SameKey { key, .. } => key.to_string(),
        AccountKey::Own { account, .. } => account.as_deref().unwrap_or_default().to_owned(),
    }
}

fn word(kind: &ResetKind) -> &str {
    match kind {
        ResetKind::Session => "session",
        ResetKind::Weekly => "weekly",
        _ => "another",
    }
}

/// What the work loop makes of the end of a tap.
fn hold_end(end: &End, answer: Option<&Answer>) -> HoldEnd {
    match (end, answer) {
        (End::NotSent | End::Restoring | End::TakenBack, _) => HoldEnd::NotSent,
        (_, Some(Answer::Body(body))) => HoldEnd::Answer(body.clone()),
        (
            _,
            Some(Answer::Refused {
                code,
                detail,
                message,
                ..
            }),
        ) => HoldEnd::Refused {
            code: code.clone(),
            detail: detail.clone(),
            message: message.clone(),
        },
        (End::Refused(refused), None) => HoldEnd::NotStored {
            is_full: refused.why == Why::StorageFull,
        },
        (End::Done(_) | End::MaybeArrived { .. }, None) => HoldEnd::NotKnown,
    }
}
