//! A phone, its storage, a person and several computers over a bad network. The world knows what has really happened, and
//! looks after each step whether the crate has kept its promises.

use std::collections::{BTreeMap, BTreeSet};

mod approving;

use phone_changes::{
    Action, AllRead, Answer, Call, Card, ChangeId, Changes, Command, CommandId, ComputerId, End,
    Event, Found, FoundLine, Given, Gone, HereHeard, HowRead, KeysHeard, Kind, LookId, Millis,
    NotBrought, Now, Order, Outcome, Owed, OwedLine, PersonIs, Photo, Progress, Runs,
    StorageTrouble, Tap, Ticket, VaultLine, Whom, Why, WhyNot,
};

use serde_json::Value;

use crate::server::{Of, Server, TRAVELLER};
use crate::support::{DAY, HOUR, MINUTE, REAL, Random, SECOND};
pub use approving::card_has_heard;
use approving::{Shown, Yes};

/// What becomes of a send.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fate {
    /// It's done and answered.
    Good,
    /// It's done, and the answer is lost.
    AnswerLost,
    /// It never arrives, and nobody knows that.
    Lost,
    /// Nobody knows what became of it, and it's done after that.
    DoneLate,
    /// It surely didn't run.
    DidNotRun,
    /// It's done, and the answer can't be read.
    Nonsense,
    /// It's done, and the answer is longer than the phone takes.
    LeftOut,
    /// The service refuses it before it looks at anything.
    Refused(&'static str),
    /// The service refuses it for the moment.
    Busy(Millis),
}

pub const FATES: [Fate; 13] = [
    Fate::Good,
    Fate::Good,
    Fate::Good,
    Fate::AnswerLost,
    Fate::Lost,
    Fate::DoneLate,
    Fate::DidNotRun,
    Fate::Nonsense,
    Fate::LeftOut,
    Fate::Refused("name_unknown"),
    Fate::Refused("provider_unavailable"),
    // For a command it says that nothing ran, and that a repeat is safe.
    Fate::Refused("unavailable"),
    Fate::Busy(400),
];

#[derive(Debug)]
struct Computer {
    is_paired: bool,
    is_up: bool,
    /// The crate has heard that there is a session. While the app is stopped it hears nothing.
    is_said_to_be_up: bool,
    is_updating: bool,
    server: Server,
    /// What always becomes of a send. By chance if there is nothing.
    fate: Option<Fate>,
    /// Until when the library lets the changes of each order wait for the earlier ones.
    busy: BTreeMap<Order, Millis>,
    /// The keys for alerts that it has to hear of in this session, until it has answered.
    keys: Option<Owed>,
    /// Where the person is, by the newest word for this session, until something has become of it.
    here: Option<PersonIs>,
}

/// Something that is on its way.
#[derive(Clone, Debug)]
enum Flight {
    /// A computer does what a send says.
    Do(SendId),
    /// The phone hears the end of a send.
    End(SendId, Told),
    /// The phone hears the end of a look. It reads what is there at this moment.
    LookEnd(LookId, OnLook),
    /// The storage has written a line, or hasn't.
    Line(CommandId, Option<StorageTrouble>),
    /// The storage has written the end of a command.
    LineEnd(CommandId, End),
    /// The lists say where the Fonso of a command runs.
    Where(CommandId),
    /// The photos of a command have arrived at a computer, or couldn't be brought.
    Brought(CommandId, ComputerId, Result<usize, NotBrought>),
    /// The storage has written the line of a yes, or hasn't.
    StoreVault(CommandId, VaultLine, Option<StorageTrouble>),
    /// The storage has deleted the line of a card, or hasn't.
    DeleteVault(Card, bool),
    /// The phone has tried to register at a vault.
    Register(ComputerId, bool),
    /// The key is open, and the store gives the lines of every yes.
    VaultFound,
}

#[derive(Clone, Debug)]
enum Told {
    /// What the computer has answered.
    Answer,
    Ready(Outcome),
}

#[derive(Clone, Copy, Debug)]
enum OnLook {
    Answer,
    Nothing,
    Nonsense,
}

/// The place of a send in the list of all. The crate begins to count anew with each core.
type SendId = usize;

#[derive(Debug)]
struct Sent {
    change: ChangeId,
    computer: ComputerId,
    command: Option<CommandId>,
    /// The yes that it brings to a vault, by its place in the list of all.
    yes: Option<usize>,
    call: Call,
    answer: Option<Answer>,
}

#[derive(Debug)]
struct Line {
    kind: Kind,
    computer: ComputerId,
    end: Option<End>,
}

/// A command as the person and the screens know it.
#[derive(Debug)]
struct Tapped {
    computer: ComputerId,
    tap: Tap,
    /// When the core that has it now got it.
    since: Millis,
    /// The app was stopped or the process ended meanwhile, so its time says nothing.
    was_stopped: bool,
    /// Nobody waits for the reply any more, because the app has ended.
    is_forgotten: bool,
    reply: Option<End>,
    call: Option<Call>,
    /// The computer that it goes to by now.
    goes_to: ComputerId,
    progress: Progress,
    /// How often a computer has done it.
    ran: usize,
    /// Things were as it wants them at some moment since the tap.
    was_true: bool,
    /// This core knows that it has run, and that its answer can't come.
    has_run_unheard: bool,
}

pub struct World {
    pub now: Millis,
    pub random: Random,
    changes: Changes,
    /// How many events the crate has got.
    pub handled: u64,
    /// The core ends when it has got so many.
    pub ends_at: Option<u64>,
    computers: BTreeMap<ComputerId, Computer>,
    /// The computer that the travelling Fonso is on, and how often it has moved.
    traveller: (ComputerId, i64),
    flights: Vec<(Millis, Flight)>,
    sent: Vec<Sent>,
    /// The looks that are out, by number, with what they read.
    looks: BTreeMap<LookId, (ComputerId, Call)>,
    lines: BTreeMap<CommandId, Line>,
    owed: BTreeMap<(ComputerId, String), OwedLine>,
    /// What the person has done, as long as the computer has to hear of it.
    wishes: Vec<(Millis, ComputerId, Owed)>,
    commands: BTreeMap<CommandId, Tapped>,
    waiting: BTreeMap<Ticket, ComputerId>,
    last_number: u64,
    untold: BTreeSet<CommandId>,
    told: BTreeSet<CommandId>,
    /// What has come while Android had stopped the app.
    inbox: Option<Vec<Event>>,
    pub log: Vec<String>,

    /// The cards that wait for a vault, also those that are over.
    shown: Vec<Shown>,
    yeses: Vec<Yes>,
    /// The yes that a card is about now, by its place in the list of all.
    current: BTreeMap<Card, usize>,
    vault_lines: BTreeMap<Card, VaultLine>,
    /// The storage has done everything of a yes by then that it was asked for.
    storage_free: Millis,
    /// The computers that the store has forgotten.
    forgotten: BTreeSet<ComputerId>,
    /// How many cores there were before this one.
    core: u32,
    /// This core knows the lines from before.
    are_found: bool,
    /// How yeses have ended, with the kind of vault: whether it remembers its answer until the end.
    pub yes_ends: BTreeSet<(bool, &'static str)>,
}

impl World {
    pub fn new(computers: u32, seed: u64) -> Self {
        let (changes, _) = Changes::start(Found::default(), at(0));
        let mut world = Self {
            now: 0,
            random: Random::new(seed),
            changes,
            handled: 0,
            ends_at: None,
            computers: BTreeMap::new(),
            traveller: (ComputerId(1), 1),
            flights: Vec::new(),
            sent: Vec::new(),
            looks: BTreeMap::new(),
            lines: BTreeMap::new(),
            owed: BTreeMap::new(),
            wishes: Vec::new(),
            commands: BTreeMap::new(),
            waiting: BTreeMap::new(),
            last_number: 0,
            untold: BTreeSet::new(),
            told: BTreeSet::new(),
            inbox: None,
            log: Vec::new(),
            shown: Vec::new(),
            yeses: Vec::new(),
            current: BTreeMap::new(),
            vault_lines: BTreeMap::new(),
            storage_free: 0,
            forgotten: BTreeSet::new(),
            core: 0,
            are_found: false,
            yes_ends: BTreeSet::new(),
        };
        for _ in 0..computers {
            world.pair();
        }
        world.vault_is_found();
        world
    }

    pub fn story(&self) -> String {
        self.log.join("\n")
    }

    fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }

    // The computers

    pub fn pair(&mut self) {
        let id = ComputerId(self.computers.len() as u32 + 1);
        let mut server = Server::default();
        server.mutes.extend(0..40);
        server.vault.remembers = id.0.is_multiple_of(2);
        server.vault.knows_the_phone = true;
        server.number = id.0;
        server.has_traveller = id == self.traveller.0;
        let computer = Computer {
            is_paired: true,
            is_up: false,
            is_said_to_be_up: false,
            is_updating: false,
            server,
            fate: None,
            busy: BTreeMap::new(),
            keys: None,
            here: None,
        };
        self.computers.insert(id, computer);
    }

    pub fn unpair(&mut self, id: ComputerId) {
        let computer = self.computer(id);
        computer.is_paired = false;
        computer.is_up = false;
        computer.busy.clear();
        self.wishes.retain(|(_, computer, _)| *computer != id);
        self.end_looks(id);
        self.tell(Event::Unpaired(id));
    }

    pub fn paired(&self) -> Vec<ComputerId> {
        let paired = self.computers.iter().filter(|(_, it)| it.is_paired);
        paired.map(|(id, _)| *id).collect()
    }

    pub fn computer_server(&mut self, id: ComputerId) -> &mut Server {
        &mut self.computer(id).server
    }

    fn computer(&mut self, id: ComputerId) -> &mut Computer {
        self.computers.get_mut(&id).expect("there is one")
    }

    pub fn behave(&mut self, id: ComputerId, fate: Option<Fate>) {
        self.computer(id).fate = fate;
    }

    pub fn up(&mut self, id: ComputerId) {
        self.end_looks(id);
        self.computer(id).is_up = true;
        self.tell(Event::SessionUp(id));
    }

    pub fn down(&mut self, id: ComputerId) {
        self.end_looks(id);
        self.computer(id).is_up = false;
        self.tell(Event::SessionDown(id));
    }

    pub fn update(&mut self, id: ComputerId, is_updating: bool) {
        self.computer(id).is_updating = is_updating;
        self.tell(Event::Updating(id, is_updating));
    }

    fn end_looks(&mut self, id: ComputerId) {
        self.looks.retain(|_, (computer, _)| *computer != id);
    }

    /// Something has changed at a computer.
    pub fn look_whether_it_is_true(&mut self) {
        for (id, command) in &mut self.commands {
            // What a question or a Fonso is about is wherever that one is by now.
            let its = |computer: &&Computer| match question_of(&command.tap) {
                Some(question) => computer.server.questions.contains_key(question),
                None => is_about_the_traveller(&command.tap) && computer.server.has_traveller,
            };
            let there = self.computers.values().find(its);
            let there = there.unwrap_or(&self.computers[&command.computer]);
            let send = send_id(*id);
            command.was_true |= (there.server).is_as_wished(&command.tap, &send, command.ran);
        }
    }

    // The person

    pub fn tap(&mut self, computer: ComputerId, tap: impl FnOnce(u64) -> Tap) {
        let number = self.number();
        let id = CommandId(number);
        let tap = tap(number);
        let command = Tapped {
            computer,
            tap: tap.clone(),
            since: self.now,
            was_stopped: self.inbox.is_some(),
            is_forgotten: false,
            reply: None,
            call: None,
            goes_to: computer,
            progress: Progress::default(),
            ran: 0,
            was_true: false,
            has_run_unheard: false,
        };
        self.commands.insert(id, command);
        self.look_whether_it_is_true();
        self.tell(Event::Tap(Command {
            id,
            computer,
            given: Given::First,
            tap,
            until: None,
        }));
    }

    pub fn owe(&mut self, computer: ComputerId, owed: Owed) {
        self.wishes.push((self.now, computer, owed.clone()));
        self.tell(Event::Owe(computer, owed));
    }

    /// The phone has read a computer's keys for alerts, and which of them it has. They are others each time.
    pub fn has_new_keys_of(&mut self, computer: ComputerId) {
        let ids = vec![format!("{:016x}", self.number())];
        let seal_key = (self.random.below(2) == 0).then(|| format!("{:064x}", self.number()));
        let secret = (self.random.below(2) == 0).then(|| format!("{:016x}", self.number()));
        let secret_ids = secret.map(|secret| (ids[0].clone(), secret));
        let owed = Owed::SenderKeys {
            ids,
            seal_key,
            secret_ids: secret_ids.into_iter().collect(),
        };
        self.tell(Event::Owe(computer, owed));
    }

    /// The person opens another chat. The number in its id says which word is the newer one.
    pub fn person_moves(&mut self, computer: ComputerId) -> PersonIs {
        let (core, number) = (self.core, self.number());
        let chat_of = format!("agent-{core}-{number}");
        let person = PersonIs::InFront {
            chat_of: Some(chat_of),
        };
        let here = Owed::Here {
            person: person.clone(),
        };
        self.tell(Event::Owe(computer, here));
        person
    }

    pub fn queue(&mut self, computer: ComputerId) {
        let ticket = Ticket(self.number());
        self.waiting.insert(ticket, computer);
        self.tell(Event::Queue { ticket, computer });
    }

    pub fn read_what_is_told(&mut self) {
        if self.inbox.is_some() {
            return;
        }
        if let Some(id) = self.untold.first().copied() {
            self.told.insert(id);
            self.tell(Event::Told(id));
        }
    }

    // The Fonso that moves

    /// Its move begins, comes to its end, or is given up.
    pub fn the_traveller_goes_on(&mut self) {
        let (from, epoch) = self.traveller;
        if !self.computer(from).server.is_frozen {
            self.computer(from).server.is_frozen = true;
        } else if self.random.once_in(3) {
            self.computer(from).server.is_frozen = false;
        } else {
            // Now and then to a computer that the phone isn't paired with any more.
            let all: Vec<ComputerId> = self.computers.keys().copied().collect();
            let to = self.random.one_of(&all);
            if to == from {
                self.computer(from).server.is_frozen = false;
            } else {
                let mut old = self.computers.remove(&from).expect("it's there");
                old.server.hands_over(&mut self.computer(to).server);
                self.computers.insert(from, old);
                self.traveller = (to, epoch + 1);
            }
        }
        self.log.push(format!(
            "{} --- the traveller: {:?}",
            self.now, self.traveller
        ));
        // The lists hear of it, and whoever waits for a move is told.
        let waits = self.commands.iter().filter(|(_, command)| {
            command.progress.is_moving && command.reply.is_none() && !command.is_forgotten
        });
        let waits: Vec<CommandId> = waits.map(|(id, _)| *id).collect();
        for id in waits {
            if self.random.once_in(2) {
                let after = self.random.between(0, 3 * SECOND);
                self.fly(after, Flight::Where(id));
            }
        }
    }

    /// Where the Fonso of this command runs.
    fn runs(&self, tap: &Tap) -> Runs {
        let at_home = question_of(tap).and_then(|question| {
            let mut computers = self.computers.iter();
            computers.find_map(|(id, computer)| {
                let its = computer.server.questions.get(question)?;
                (its.of == Of::AtHome).then_some(*id)
            })
        });
        let (computer, moves) = match at_home {
            Some(computer) => (computer, None),
            None => (self.traveller.0, Some(self.traveller.1)),
        };
        let it = &self.computers[&computer];
        if !it.is_paired {
            Runs::NotPaired
        } else if moves.is_some() && it.server.is_frozen {
            Runs::Moving
        } else {
            Runs::On { computer, moves }
        }
    }

    /// Something happens to the first Fonso of a computer: another plan, a plan that is taken over, a step of its move to
    /// another harness, or a restart that it sleeps through.
    pub fn a_program_goes_on(&mut self, id: ComputerId) {
        let what = self.random.below(6);
        let server = self.computer_server(id);
        match what {
            0 | 1 => server.plan.another(),
            2 => server.plan.is_applied(),
            3 => {
                server.restarts.insert(crate::server::fonso(0));
            }
            _ => {
                if let Some(switch) = &mut server.switch {
                    switch.goes_on();
                }
            }
        }
        self.look_whether_it_is_true();
    }

    pub fn takes_something_back(&mut self) {
        let open = self.commands.iter().filter(|(_, command)| {
            command.reply.is_none() && !command.is_forgotten && question_of(&command.tap).is_some()
        });
        let open: Vec<CommandId> = open.map(|(id, _)| *id).collect();
        if open.is_empty() {
            return;
        }
        let id = self.random.one_of(&open);
        let can = self.commands[&id].progress.can_be_taken_back;
        self.tell(Event::TakeBack(id));
        let reply = &self.commands[&id].reply;
        if can && self.ends_at.is_none() {
            assert_eq!(*reply, Some(End::TakenBack), "{}", self.story());
        }
    }

    // The app

    /// Android stops the app. The world goes on.
    pub fn stop(&mut self) {
        self.inbox.get_or_insert_default();
        self.was_stopped();
    }

    fn was_stopped(&mut self) {
        for yes in &mut self.yeses {
            yes.was_stopped = true;
        }
        for command in self.commands.values_mut() {
            command.was_stopped = true;
        }
    }

    pub fn is_stopped(&self) -> bool {
        self.inbox.is_some()
    }

    /// The app goes on: first everything that waits, and the time last.
    pub fn go_on(&mut self) {
        for event in self.inbox.take().unwrap_or_default() {
            self.tell(event);
        }
        self.was_stopped();
        self.tick();
    }

    fn tick(&mut self) {
        if self.changes.wake_at().is_some_and(|at| at <= self.now) {
            self.tell(Event::Tick);
        }
    }

    /// The core ends at any moment, and another one begins with what is stored. The screens can have ended, too.
    pub fn start_anew(&mut self) {
        self.log.push(format!("{} --- a new core", self.now));
        self.inbox = None;
        let is_new_process = self.random.once_in(2);
        let mut of_vaults = Vec::new();
        for (_, flight) in std::mem::take(&mut self.flights) {
            match flight {
                Flight::StoreVault(..) | Flight::DeleteVault(..) => of_vaults.push(flight),
                Flight::Do(_) => {
                    let due = self.now + self.random.between(0, MINUTE);
                    self.flights.push((due, flight));
                }
                // What was just being written may be on the storage or not.
                Flight::Line(id, None) if self.random.once_in(2) => self.write_line(id),
                Flight::LineEnd(id, end) if self.random.once_in(2) => self.write_end(id, end),
                _ => {}
            }
        }
        self.ends_in_the_middle(of_vaults);
        self.looks.clear();
        self.waiting.clear();
        for computer in self.computers.values_mut() {
            computer.is_up = false;
            computer.is_said_to_be_up = false;
            computer.busy.clear();
            computer.keys = None;
            computer.here = None;
        }
        let open = self.lines.iter().filter(|(_, line)| line.end.is_none());
        let lines: Vec<_> = (open.clone())
            .map(|(id, line)| FoundLine {
                id: *id,
                kind: line.kind.word().into(),
                computer: Some(line.computer).filter(|id| self.computers[id].is_paired),
            })
            .collect();
        let has_to_be_told: BTreeSet<_> = open
            .filter(|(_, line)| matches!(line.kind, Kind::RunCommand | Kind::Approve))
            .map(|(id, _)| *id)
            .collect();
        // The store forgets a computer in one step, and may have done so after the crate has said it.
        let computers = &self.computers;
        self.owed.retain(|(id, _), _| computers[id].is_paired);
        // What the last core hadn't written yet is lost, and the person sees it as it was.
        let (stored, computers) = (&self.owed, &self.computers);
        self.wishes.retain(|(_, id, wish)| {
            let mut lines = stored.iter().filter(|((computer, _), _)| computer == id);
            let is_stored = lines.any(|((_, key), line)| {
                if is_of_a_reset(key) {
                    return false;
                }
                let line = serde_json::from_str::<Owed>(&line.content).expect("it's readable");
                stands_for(&line, wish)
            });
            is_stored || computers[id].server.has(wish)
        });
        let owed = self.owed.iter();
        let found = Found {
            lines,
            owed: owed.map(|((id, _), line)| (*id, line.clone())).collect(),
        };
        let (changes, said) = Changes::start(found, at(self.now));
        self.changes = changes;
        self.untold.clear();
        // The next one begins to count here, because the first thing it says is already about a yes.
        self.core += 1;
        for action in said {
            self.act(action);
        }
        assert_eq!(self.untold, has_to_be_told, "{}", self.story());
        let again: Vec<_> = (self.commands.iter())
            .filter(|(_, command)| command.reply.is_none() && !command.is_forgotten)
            .map(|(id, _)| *id)
            .collect();
        for id in again {
            let command = self.commands.get_mut(&id).expect("it was just there");
            command.since = self.now;
            command.was_stopped = false;
            command.has_run_unheard = false;
            command.goes_to = command.computer;
            command.progress = Progress::default();
            command.call = None;
            if is_new_process {
                command.is_forgotten = true;
                continue;
            }
            let (computer, tap) = (command.computer, command.tap.clone());
            let line = self.lines.get(&id);
            let given = match line {
                Some(Line { end: Some(end), .. }) => {
                    // The store has the reply already.
                    let end = end.clone();
                    self.reply(id, end);
                    continue;
                }
                Some(_) => Given::AgainStarted,
                None => Given::AgainWithoutLine,
            };
            self.tell(Event::Tap(Command {
                id,
                computer,
                given,
                tap,
                until: None,
            }));
        }
        self.give_the_yeses_again(is_new_process);
    }

    // The storage

    fn write_line(&mut self, id: CommandId) {
        let command = &self.commands[&id];
        let line = Line {
            kind: command.tap.kind(),
            computer: command.computer,
            end: None,
        };
        assert!(self.lines.insert(id, line).is_none(), "written twice");
    }

    fn write_end(&mut self, id: CommandId, end: End) {
        if let Some(line) = self.lines.get_mut(&id) {
            line.end.get_or_insert(end);
        }
    }

    // What happens

    fn tell(&mut self, event: Event) {
        if let Some(inbox) = &mut self.inbox {
            return inbox.push(event);
        }
        self.log.push(format!("{} {event:?}", self.now));
        self.handled += 1;
        match &event {
            Event::SessionUp(id) => {
                let computer = self.computer(*id);
                computer.is_said_to_be_up = true;
                computer.keys = None;
                computer.here = None;
            }
            Event::SessionDown(id) | Event::Unpaired(id) => {
                if matches!(event, Event::Unpaired(_)) {
                    self.yeses_without(*id);
                }
                let computer = self.computer(*id);
                computer.is_said_to_be_up = false;
                computer.keys = None;
                computer.here = None;
            }
            Event::Owe(id, owed @ Owed::SenderKeys { .. }) => {
                let computer = self.computer(*id);
                computer.keys = computer.is_said_to_be_up.then(|| owed.clone());
            }
            Event::Owe(id, Owed::Here { person }) => {
                let computer = self.computer(*id);
                computer.here = computer.is_said_to_be_up.then(|| person.clone());
            }
            _ => {}
        }
        let ends = self.ends_at == Some(self.handled);
        let mut said = self.changes.handle(event, at(self.now));
        if ends {
            // It ends in the middle of doing what was said.
            said.truncate(self.random.below(said.len() + 1));
        }
        for action in said {
            self.act(action);
        }
        if ends {
            return self.start_anew();
        }
        self.check();
        self.the_page_names_the_notices();
    }

    /// The page of the notices is always open here, and no notice ever changes. So all that a computer needs numbers for may go.
    fn the_page_names_the_notices(&mut self) {
        for id in self.paired() {
            let all = self.changes.owed(id).find_map(|owed| match owed {
                Owed::NoticesRead(all) if all.how == HowRead::NeedsNumbers => Some(all.clone()),
                _ => None,
            });
            if let Some(all) = all {
                let how = HowRead::OneByOne;
                let all = AllRead { how, ..all };
                return self.tell(Event::Owe(id, Owed::NoticesRead(all)));
            }
        }
    }

    fn fly(&mut self, after: Millis, flight: Flight) {
        self.flights.push((self.now + after, flight));
    }

    fn act(&mut self, action: Action) {
        self.log.push(format!("{}     {action:?}", self.now));
        match action {
            Action::StoreLine { id, kind, computer } => {
                let command = &self.commands[&id];
                assert_eq!((kind, computer), (command.tap.kind(), command.computer));
                let trouble = self.random.once_in(40).then_some(StorageTrouble::Full);
                let after = match self.random.below(20) {
                    0 => self.random.between(0, 40 * SECOND),
                    _ => self.random.between(0, 50),
                };
                self.fly(after, Flight::Line(id, trouble));
            }
            Action::WhereIs(id) => {
                let after = self.random.between(0, 4 * SECOND);
                self.fly(after, Flight::Where(id));
            }
            Action::Progress(id, progress) => {
                let command = self.commands.get_mut(&id).expect("somebody has tapped");
                assert_ne!(command.progress, progress, "nothing new");
                command.progress = progress;
            }
            Action::Goes { id, computer } => {
                assert!(self.computers[&computer].is_paired);
                let command = self.commands.get_mut(&id).expect("somebody has tapped");
                assert_ne!(command.goes_to, computer);
                command.goes_to = computer;
            }
            Action::Bring {
                id,
                computer,
                photos,
            } => {
                let after = match self.random.below(12) {
                    0 => return,
                    1 => self.random.between(0, 8 * MINUTE),
                    _ => self.random.between(0, 20 * SECOND),
                };
                let brought = match self.random.below(12) {
                    0 => Err(NotBrought::NotPossible),
                    1 => Err(NotBrought::Code("quota".into())),
                    _ => Ok(photos.len()),
                };
                self.fly(after, Flight::Brought(id, computer, brought));
            }
            Action::EndLine(id, end) => self.write_end(id, end),
            Action::Reply(reply) => {
                if self.yes_replied(reply.id, &reply.end) {
                    return;
                }
                self.reply(reply.id, reply.end.clone());
                // It goes along with the next write, after a line that is still being written.
                let line = self.flights.iter().find_map(|(due, flight)| match flight {
                    Flight::Line(id, _) if *id == reply.id => Some(*due),
                    _ => None,
                });
                let after = line.map_or(0, |due| due - self.now) + self.random.between(0, SECOND);
                self.fly(after, Flight::LineEnd(reply.id, reply.end));
            }
            Action::Send {
                change,
                command,
                computer,
                order,
                call,
                time,
            } => self.send(change, command, computer, order, call, time),
            Action::Look {
                look,
                computer,
                call,
                time,
            } => {
                let computer_now = &self.computers[&computer];
                assert!(computer_now.is_said_to_be_up);
                if !computer_now.is_up {
                    // It's thrown away, and the news of the end of the session is on its way.
                    return;
                }
                self.looks.insert(look, (computer, call));
                let after = self.random.between(0, 2 * SECOND);
                let on_look = match self.random.below(8) {
                    // It hangs.
                    0 => return,
                    1 => OnLook::Nothing,
                    2 => OnLook::Nonsense,
                    _ => OnLook::Answer,
                };
                self.fly(after.min(time), Flight::LookEnd(look, on_look));
            }
            Action::ForgetLook(look) => {
                self.looks.remove(&look);
            }
            Action::Untold(untold) => {
                self.untold = untold.iter().map(|untold| untold.id).collect();
                let twice = self.untold.intersection(&self.told).next();
                assert_eq!(twice, None, "told again: {}", self.story());
            }
            Action::YourTurn(ticket) => {
                let computer = self.waiting.remove(&ticket).expect("it waited");
                assert!(self.computers[&computer].is_said_to_be_up);
            }
            Action::DidNotGo(ticket) => {
                let computer = self.waiting.remove(&ticket).expect("it waited");
                assert!(!self.computers[&computer].is_said_to_be_up);
            }
            Action::KeysHeard(id, heard) => {
                let keys = self.computer(id).keys.take();
                let keys = keys.unwrap_or_else(|| panic!("nobody waits for it: {}", self.story()));
                let Owed::SenderKeys {
                    ids,
                    seal_key: ours,
                    secret_ids: its_secrets,
                } = keys
                else {
                    unreachable!("only keys stand there");
                };
                if let KeysHeard::Taken {
                    seal_with: Some(key),
                    seal_key,
                    secret_ids,
                } = heard
                {
                    let story = self.story();
                    assert_eq!(key, ids[0], "the answer to another one: {story}");
                    assert_eq!(seal_key, ours, "the answer to another one: {story}");
                    assert_eq!(
                        secret_ids, its_secrets,
                        "the answer to another one: {story}"
                    );
                }
            }
            Action::HereHeard(id, heard) => {
                let person = self.computer(id).here.take();
                assert_ne!(person, None, "nobody waits for it: {}", self.story());
                if heard == HereHeard::Taken {
                    let there = self.computers[&id].server.person.clone();
                    assert_eq!(there, person, "the answer to another one: {}", self.story());
                }
            }
            Action::StoreRecords(_) | Action::DeleteRecords(..) | Action::Records { .. } => {
                panic!("nobody signs records here")
            }
            Action::StoreVault(command, line) => self.store_vault(command, line),
            Action::DeleteVault(card) => self.delete_vault(card),
            Action::Vault(card, state) => self.hears_of(card, state),
            Action::Register(computer) => self.register(computer),
            Action::StoreHire { .. }
            | Action::KeepHire(_)
            | Action::DeleteHire(_)
            | Action::Hire { .. } => unreachable!("`hiring_world` has the hires"),
            Action::StoreOwed(computer, line) => {
                self.owed.insert((computer, line.key.clone()), line);
            }
            Action::DeleteOwed {
                computer,
                key,
                gone,
            } => {
                let line = self.owed.remove(&(computer, key));
                let line = line.expect("it was stored");
                self.computer(computer).server.now = REAL + self.now;
                let server = &self.computers[&computer].server;
                match gone {
                    // It has refused the moment, and can have refused some of the numbers, too. Tests of their own follow that.
                    Gone::Done(owed @ Owed::NoticesRead(_)) if server.knows_only_numbers() => {
                        self.forget(computer, &owed);
                    }
                    Gone::Done(owed) => assert!(server.has(&owed), "{}", self.story()),
                    Gone::TooOld(Owed::CardAllowed { until, .. }) => {
                        assert!(REAL + self.now >= until + HOUR, "too soon");
                    }
                    Gone::Refused(owed, _) => self.forget(computer, &owed),
                    Gone::TooOld(owed) => {
                        let age = REAL + self.now - line.since;
                        assert!(age >= 24 * 60 * MINUTE, "too soon");
                        self.forget(computer, &owed);
                    }
                    Gone::Unpaired(_) | Gone::ResetSettled => {}
                    Gone::Unreadable => panic!("it was just written"),
                }
            }
        }
    }

    /// The person's wish has come to nothing, with everything that it stands for.
    fn forget(&mut self, id: ComputerId, owed: &Owed) {
        self.wishes.retain(|(_, computer, wish)| {
            let is_one_thing = match (wish, owed) {
                (Owed::RoomRead { room, .. }, Owed::RoomRead { room: other, .. }) => room == other,
                (Owed::NoticeMuted { notice, .. }, Owed::NoticeMuted { notice: other, .. }) => {
                    notice == other
                }
                (
                    Owed::NoticeRead { notice } | Owed::NoticeDismissed { notice },
                    Owed::NoticeRead { notice: other } | Owed::NoticeDismissed { notice: other },
                ) => notice == other,
                (Owed::PostSettled { post, .. }, Owed::PostSettled { post: other, .. }) => {
                    post == other
                }
                (Owed::NoticesRead(_), Owed::NoticesRead(_)) => true,
                _ => false,
            };
            !(is_one_thing && *computer == id)
        });
    }

    fn send(
        &mut self,
        change: ChangeId,
        id: Option<CommandId>,
        computer: ComputerId,
        order: Order,
        call: Call,
        time: Millis,
    ) {
        assert!(self.computers[&computer].is_said_to_be_up);
        if call.operation == "push.sender_key_ack" {
            let params = match &self.computers[&computer].keys {
                Some(Owed::SenderKeys {
                    ids,
                    seal_key,
                    secret_ids,
                }) => phone_wire::acknowledged_keys(ids, seal_key.as_deref(), secret_ids),
                _ => None,
            };
            assert_eq!(
                params,
                Some(call.params.clone()),
                "of an earlier session, or replaced: {}",
                self.story()
            );
        }
        if call.operation == phone_wire::PRESENCE_REPORT {
            let person = self.computers[&computer].here.as_ref();
            assert_eq!(
                person.map(phone_wire::person_is),
                Some(call.params.clone()),
                "of an earlier session, or replaced: {}",
                self.story()
            );
        }
        // The computer may ask the person first, and waits for them. What is in doubt gets what is left of that time.
        let times = match call.operation {
            "permissions.revoke" => 300 * SECOND..=300 * SECOND,
            "fleet.record_publish" => 20 * SECOND..=20 * SECOND,
            "commands.run" => 5 * SECOND..=330 * SECOND,
            // The feature has said so.
            "feature.checked" => 120 * SECOND..=120 * SECOND,
            _ => 5 * SECOND..=30 * SECOND,
        };
        assert!(times.contains(&time), "{}: {time}", call.operation);
        if let Some(id) = id {
            let line = self.lines.get(&id).expect("a line comes first");
            assert_eq!(line.end, None, "it's over: {}", self.story());
            let command = self.commands.get_mut(&id).expect("somebody has tapped");
            assert_eq!(command.reply, None);
            assert!(!command.has_run_unheard, "it has run already");
            let first = command.call.get_or_insert_with(|| call.clone());
            assert_eq!(command.goes_to, computer);
            // Each computer has given the photos ids of its own.
            let without_ids = |call: &Call| {
                let mut params: Value = serde_json::from_str(&call.params).expect("it's JSON");
                let photos = params["attachments"].as_array_mut().into_iter().flatten();
                let mut count = 0;
                for photo in photos {
                    photo["attachment_id"] = Value::Null;
                    count += 1;
                }
                (call.operation, params, count)
            };
            let sent = without_ids(&call);
            assert_eq!(without_ids(first), sent, "a repeat is the same");
            let photos = photos_of(&command.tap).len();
            assert_eq!(sent.2, photos, "it goes without its photos");
        }
        let yes = match id {
            Some(_) => None,
            None => self.yes_goes_out(&call),
        };
        let send = self.sent.len();
        self.sent.push(Sent {
            change,
            computer,
            command: id,
            yes,
            call,
            answer: None,
        });
        let fate = self.computer(computer).fate;
        let fate = match fate {
            _ if !self.computers[&computer].is_up => Fate::DidNotRun,
            Some(fate) => fate,
            None => self.random.one_of(&FATES),
        };
        let now = self.now;
        let busy = &mut self.computer(computer).busy;
        let wait = busy.get(&order).map_or(0, |until| (until - now).max(0));
        self.log
            .push(format!("{now}         {fate:?} after {wait}"));
        if wait >= time {
            // Its time is over before its turn has come, so the library never sends it.
            let end = Outcome::DidNotRun(WhyNot::NotReady);
            return self.fly(time, Flight::End(send, Told::Ready(end)));
        }
        let soon = wait + self.random.between(0, 3 * SECOND);
        let way = self.random.between(0, SECOND);
        // The library asks what became of it for a while after the time is over. A session that breaks can also bring
        // the news sooner.
        let late = match self.random.below(3) {
            0 => soon + way,
            _ => time + soon,
        };
        let end = |outcome| Flight::End(send, Told::Ready(outcome));
        match fate {
            Fate::Good => {
                self.fly(soon, Flight::Do(send));
                self.fly(soon + way, Flight::End(send, Told::Answer));
            }
            Fate::AnswerLost => {
                self.fly(soon, Flight::Do(send));
                self.fly(late.max(soon), end(Outcome::Unknown));
            }
            Fate::LeftOut => {
                self.fly(soon, Flight::Do(send));
                self.fly(soon + way, end(Outcome::LeftOut));
            }
            Fate::Lost => self.fly(late, end(Outcome::Unknown)),
            Fate::DoneLate => {
                self.fly(late, end(Outcome::Unknown));
                let later = late + self.random.between(0, MINUTE);
                self.fly(later, Flight::Do(send));
            }
            Fate::DidNotRun => {
                let why = [
                    WhyNot::NotReady,
                    WhyNot::NotReady,
                    WhyNot::Updating,
                    WhyNot::Restoring,
                ];
                let why = self.random.one_of(&why);
                self.fly(soon, end(Outcome::DidNotRun(why)));
            }
            Fate::Nonsense => {
                self.fly(soon, Flight::Do(send));
                let nonsense = Answer::Body(b"{\"what\":1}".to_vec());
                self.fly(soon + way, end(Outcome::Ran(nonsense)));
            }
            Fate::Refused(code) => {
                let refused = Answer::Refused {
                    code: code.into(),
                    detail: None,
                    message: None,
                };
                self.fly(soon, end(Outcome::Ran(refused)));
            }
            Fate::Busy(wait) => {
                let refused = Answer::Refused {
                    code: "store_busy".into(),
                    detail: Some(format!(r#"{{"retry_after_ms":{wait}}}"#).into_bytes()),
                    message: None,
                };
                self.fly(soon, end(Outcome::Ran(refused)));
            }
        }
        // The library sends the next one of its order only when this one has really ended, also when it has told an unknown end before.
        if order != Order::Now {
            let is_its = |flight: &Flight| match flight {
                Flight::End(its, _) | Flight::Do(its) => *its == send,
                _ => false,
            };
            let its = self.flights.iter().filter(|(_, flight)| is_its(flight));
            let end = its.map(|(due, _)| *due).max().expect("each has an end");
            self.computer(computer).busy.insert(order, end);
        }
    }

    /// The person hears how a command has ended, and the world knows better.
    fn reply(&mut self, id: CommandId, end: End) {
        let is_on_its_way = self.flights.iter().any(|(_, flight)| match flight {
            Flight::Do(send) => self.sent[*send].command == Some(id),
            _ => false,
        });
        let command = self.commands.get_mut(&id).expect("somebody has tapped");
        let before = command.reply.replace(end.clone());
        let ran = command.ran;
        let was_true = command.was_true;
        let kind = command.tap.kind();
        assert_eq!(before, None, "{id:?} has two replies: {}", self.story());
        let surely_not = || ran == 0 && !is_on_its_way;
        let is_gone = || {
            let question = question_of(&command.tap).expect("only those can be gone");
            let mut computers = self.computers.values();
            !computers.any(|it| it.server.questions.contains_key(question))
        };
        let is_right = match end {
            End::Done(_) => was_true,
            End::NotSent | End::Restoring | End::TakenBack => surely_not(),
            End::Refused(ref refused)
                if matches!(refused.why, Why::Moving | Why::MovedAway | Why::Photos(_)) =>
            {
                surely_not()
            }
            // Only of something that is nowhere may anybody say that it isn't there.
            End::Refused(ref refused)
                if (refused.code()).is_some_and(|code| code.ends_with("not_found")) =>
            {
                is_gone()
            }
            // For the others the code says how things stand, and not who has done it.
            End::Refused(_) => match kind {
                Kind::RunCommand
                | Kind::Approve
                | Kind::Clarify
                | Kind::CreateRoom
                | Kind::Invite
                | Kind::Remove
                | Kind::Leave
                | Kind::EndRoom
                | Kind::AgreeToPost
                | Kind::ApplyPlan
                | Kind::StartMove
                | Kind::Revoke
                | Kind::PublishPermission
                | Kind::UseSavedReset
                | Kind::OfAFeature => surely_not(),
                _ => true,
            },
            End::MaybeArrived { .. } => true,
        };
        assert!(is_right, "{id:?} isn't {end:?}: {}", self.story());
    }

    fn land(&mut self, flight: Flight) {
        match flight {
            Flight::Do(send) => {
                let sent = &mut self.sent[send];
                let computer = self.computers.get_mut(&sent.computer).expect("it's there");
                computer.server.now = REAL + self.now;
                let runs = computer.server.runs.len();
                sent.answer = Some(computer.server.serve(&sent.call));
                // A command that has run gets the answer that was kept.
                let is_kept_answer =
                    sent.call.operation == "commands.run" && computer.server.runs.len() == runs;
                self.log
                    .push(format!("{}         {:?} is done", self.now, sent.change));
                let lines = |tap: &Tap| match tap {
                    Tap::Clarify(tap) => computer.server.lines(&tap.question, tap.text.as_str()),
                    _ => 0,
                };
                if let Some(id) = sent.command {
                    let command = self.commands.get_mut(&id).expect("somebody has tapped");
                    // A service that refuses has done nothing.
                    let is_done = match &sent.answer {
                        Some(Answer::Body(body)) => {
                            let body: Value = serde_json::from_slice(body).expect("it's JSON");
                            body["result"]["ok"] != false
                        }
                        _ => false,
                    };
                    command.ran += usize::from(is_done && !is_kept_answer);
                    let is_only_once = matches!(
                        command.tap.kind(),
                        Kind::RunCommand
                            | Kind::Approve
                            | Kind::Revoke
                            | Kind::PublishPermission
                            | Kind::ApplyPlan
                            | Kind::StartMove
                            | Kind::OfAFeature
                            | Kind::UseSavedReset
                    );
                    let is_twice = is_only_once && command.ran > 1 || lines(&command.tap) > 1;
                    let is_not_sent = is_done
                        && matches!(
                            command.reply,
                            Some(End::NotSent | End::Restoring | End::TakenBack)
                        );
                    assert!(!is_twice, "it's done twice: {}", self.story());
                    assert!(!is_not_sent, "it's done all the same: {}", self.story());
                }
                self.look_whether_it_is_true();
                self.yes_was_done(send);
            }
            Flight::End(send, told) => {
                let sent = &self.sent[send];
                let change = sent.change;
                let outcome = match told {
                    Told::Ready(outcome) => outcome,
                    Told::Answer => {
                        let answer = sent.answer.clone();
                        Outcome::Ran(answer.expect("it's done before it's answered"))
                    }
                };
                if let (Outcome::LeftOut, Some(id)) = (&outcome, sent.command)
                    && self.inbox.is_none()
                    && let Some(command) = self.commands.get_mut(&id)
                {
                    command.has_run_unheard = true;
                }
                let leaves_a_doubt = match &outcome {
                    Outcome::Unknown | Outcome::LeftOut => true,
                    Outcome::Ran(Answer::Body(body)) => body.starts_with(b"{\"what"),
                    _ => false,
                };
                if let Some(place) = sent.yes.filter(|_| leaves_a_doubt) {
                    self.yes_is_doubtful(place);
                }
                self.tell(Event::Ended(change, outcome));
            }
            Flight::LookEnd(look, on_look) => {
                // It's gone with its session, or given up.
                let Some((computer, call)) = self.looks.remove(&look) else {
                    return;
                };
                let answer = match on_look {
                    OnLook::Answer => Some(self.computer(computer).server.serve(&call)),
                    OnLook::Nonsense => Some(Answer::Body(b"[1".to_vec())),
                    OnLook::Nothing => None,
                };
                self.tell(Event::Looked(look, answer));
            }
            Flight::Line(id, trouble) => match trouble {
                Some(trouble) => self.tell(Event::LineNotStored(id, trouble)),
                None => {
                    self.write_line(id);
                    self.tell(Event::LineStored(id));
                }
            },
            Flight::LineEnd(id, end) => self.write_end(id, end),
            Flight::Where(id) => {
                let runs = match self.random.below(8) {
                    0 => Runs::Unknown,
                    _ => self.runs(&self.commands[&id].tap),
                };
                self.tell(Event::Runs(id, runs));
            }
            Flight::Brought(id, computer, brought) => {
                let brought = brought.map(|count| {
                    let ids = (0..count).map(|_| format!("upload {}", self.number()));
                    let ids: Vec<String> = ids.collect();
                    let server = &mut self.computer(computer).server;
                    server.uploads.extend(ids.iter().cloned());
                    ids
                });
                self.tell(Event::Brought(id, brought));
            }
            Flight::StoreVault(id, _, Some(trouble)) => {
                self.tell(Event::VaultNotStored(id, trouble));
            }
            Flight::StoreVault(id, line, None) => {
                self.write_vault(id, line);
                self.tell(Event::VaultStored(id));
            }
            Flight::DeleteVault(card, false) => self.tell(Event::VaultNotDeleted(card)),
            Flight::DeleteVault(card, true) => {
                self.vault_lines.remove(&card);
                self.tell(Event::VaultDeleted(card));
            }
            Flight::Register(id, works) => self.has_registered(id, works),
            Flight::VaultFound => self.vault_is_found(),
        }
    }

    /// Lets the time go on.
    pub fn run(&mut self, span: Millis) {
        let end = self.now + span;
        loop {
            let flight =
                (self.flights.iter().enumerate()).min_by_key(|(place, (due, _))| (*due, *place));
            let flight = flight.map(|(place, (due, _))| (*due, place));
            let wake = match self.inbox {
                Some(_) => None,
                None => self.changes.wake_at(),
            };
            match (flight, wake) {
                (Some((due, place)), wake) if due <= end && wake.is_none_or(|at| due <= at) => {
                    let (_, flight) = self.flights.remove(place);
                    self.now = self.now.max(due);
                    self.land(flight);
                }
                (_, Some(at)) if at <= end => {
                    self.now = self.now.max(at);
                    self.tell(Event::Tick);
                }
                _ => break,
            }
        }
        self.now = end;
    }

    /// The rules that hold at every moment.
    fn check(&mut self) {
        for id in self.computers.keys() {
            let stored = self.owed.iter().filter(|((of, _), _)| of == id);
            // The page of a card doesn't look there.
            let stored =
                stored.filter(|((_, key), _)| !key.starts_with("card:") && !is_of_a_reset(key));
            let stored = stored.map(|(_, line)| line.content.clone());
            let held = self.changes.owed(*id);
            let held = held.map(|owed| serde_json::to_string(owed).expect("it's plain"));
            let (stored, held): (BTreeSet<_>, BTreeSet<_>) = (stored.collect(), held.collect());
            assert_eq!(stored, held, "{}", self.story());
        }
        for (id, command) in &self.commands {
            if command.reply.is_some() || command.is_forgotten {
                continue;
            }
            // Two minutes of an update, or half a minute and what begins late.
            let age = self.now - command.since;
            // A revoke has its five minutes, and so has a command.
            let latest = match command.tap.kind() {
                Kind::Revoke | Kind::RunCommand | Kind::OfAFeature => 490 * SECOND,
                // It waits as long as the others, and then gets all of its own half minute.
                Kind::UseSavedReset => 190 * SECOND,
                Kind::PublishPermission => 170 * SECOND,
                // Ten minutes for the photos, and three for a move after each time that they were brought.
                Kind::Answer | Kind::Clarify if !photos_of(&command.tap).is_empty() => 30 * MINUTE,
                Kind::Answer | Kind::Clarify | Kind::KeepForLater | Kind::Dismiss => 270 * SECOND,
                Kind::SetDnd | Kind::ClearDnd => 270 * SECOND,
                _ => 160 * SECOND,
            };
            let is_late = age > latest && !command.was_stopped;
            assert!(!is_late, "{id:?} waits: {}", self.story());
        }
        for yes in &self.yeses {
            let age = self.now - yes.since;
            let waits = yes.reply.is_none() && !yes.is_forgotten && !yes.was_stopped;
            let is_late = waits && age > 160 * SECOND;
            assert!(!is_late, "{:?} waits: {}", yes.command, self.story());
        }
        let waits = (self.commands.values()).any(|it| it.reply.is_none() && !it.is_forgotten)
            || (self.yeses.iter()).any(|it| it.reply.is_none() && !it.is_forgotten);
        if waits && self.inbox.is_none() {
            let is_moving = !self.flights.is_empty() || self.changes.wake_at().is_some();
            assert!(is_moving, "it waits for nothing: {}", self.story());
        }
    }

    /// Everything works again, and after a while nothing is left.
    pub fn comes_to_rest(&mut self) {
        if self.inbox.is_some() {
            self.go_on();
        }
        for id in self.paired() {
            self.behave(id, Some(Fate::Good));
            self.update(id, false);
            self.up(id);
            let vault = &mut self.computer(id).server.vault;
            vault.trouble = None;
            vault.knows_the_phone = true;
        }
        self.ends_at = None;
        let (computer, _) = self.traveller;
        self.computer(computer).server.is_frozen = false;
        self.run(40 * MINUTE);
        for (id, command) in &self.commands {
            let has_ended = command.reply.is_some() || command.is_forgotten;
            assert!(has_ended, "{id:?} has no reply: {}", self.story());
        }
        assert!(self.waiting.is_empty(), "{}", self.story());
        // A use of a saved reset that nobody knows about waits for the person.
        let is_owed = |((_, key), _): (&(ComputerId, String), &OwedLine)| !is_of_a_reset(key);
        let still = self.owed.iter().any(is_owed);
        assert!(!still, "still owed: {}", self.story());
        self.yeses_are_at_rest();
        for computer in self.computers.values() {
            assert_eq!(computer.keys, None, "nobody has heard: {}", self.story());
        }
        for (_, computer, owed) in &self.wishes {
            let server = &self.computers[computer].server;
            assert!(server.has(owed), "{owed:?} is lost: {}", self.story());
        }
        for id in self.paired() {
            let person = self.person_moves(id);
            self.run(MINUTE);
            let there = self.computers[&id].server.person.clone();
            assert_eq!(there, Some(person), "{}", self.story());
            assert_eq!(self.computers[&id].here, None, "{}", self.story());
        }
        // A request for a saved reset that nobody asks about any more is dropped after a day.
        self.run(DAY);
        assert_eq!(self.changes.wake_at(), None, "{}", self.story());
        let handled = self.handled;
        self.run(60 * MINUTE);
        assert_eq!(self.handled, handled, "something happens at rest");
    }

    /// How the commands have ended.
    pub fn ends(&self) -> impl Iterator<Item = (Kind, &End)> {
        let commands = self.commands.values();
        commands.filter_map(|command| Some((command.tap.kind(), command.reply.as_ref()?)))
    }
}

/// Whether a line is about a use of a saved reset. Those aren't owed, they only lie beside what is.
fn is_of_a_reset(key: &str) -> bool {
    key.starts_with("reset:")
}

/// The question that a tap is about.
fn question_of(tap: &Tap) -> Option<&str> {
    match tap {
        Tap::Answer(tap) => Some(&tap.question),
        Tap::Clarify(tap) => Some(&tap.question),
        Tap::KeepForLater(tap) => Some(&tap.question),
        Tap::Dismiss(tap) => Some(&tap.question),
        _ => None,
    }
}

fn photos_of(tap: &Tap) -> &[Photo] {
    match tap {
        Tap::Answer(tap) => &tap.photos,
        Tap::Clarify(tap) => &tap.photos,
        _ => &[],
    }
}

fn is_about_the_traveller(tap: &Tap) -> bool {
    let whom = match tap {
        Tap::SetDnd(tap) => &tap.whom,
        Tap::ClearDnd(tap) => &tap.whom,
        _ => return false,
    };
    matches!(whom, Whom::Fonso(id) | Whom::Asleep(id) if id == TRAVELLER)
}

/// Whether a computer that has heard the one knows the other, too.
fn stands_for(line: &Owed, wish: &Owed) -> bool {
    match (line, wish) {
        (Owed::NoticeDismissed { notice }, Owed::NoticeRead { notice: other }) => notice == other,
        (
            Owed::RoomRead { room, through },
            Owed::RoomRead {
                room: other,
                through: up_to,
            },
        ) => room == other && through >= up_to,
        (Owed::NoticeMuted { notice, .. }, Owed::NoticeMuted { notice: other, .. }) => {
            notice == other
        }
        // A computer that is too old for the moment may have heard some of the numbers already.
        (Owed::NoticesRead(all), Owed::NoticesRead(wish)) => all.through >= wish.through,
        (line, wish) => line == wish,
    }
}

fn send_id(id: CommandId) -> String {
    format!("{:016x}", id.0)
}

fn at(now: Millis) -> Now {
    Now {
        steady: now,
        real: REAL + now,
        lasting: REAL + now,
    }
}
