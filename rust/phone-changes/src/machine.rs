//! The state machine: takes an event, applies it, and then looks at what has to be done.

use std::collections::BTreeMap;

use signed_answers::{Action as SignedAction, Event as SignedEvent, SignedAnswers};

use crate::ends::{End, Reply};
use crate::events::{
    Action, ChangeId, Command, CommandId, ComputerId, Event, Given, Millis, Now, Outcome, Untold,
};
use crate::hire::Hires;
use crate::owed::{Debts, Owed, OwedLine};
use crate::resets::{self, OpenResets, Resets};
use crate::signed::{self, Batch};
use crate::table::{AfterADoubt, AfterAStart, Kind, Tap};
use crate::taps::OpenTap;
use crate::turn::Turn;

/// What the store has kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The lines of commands without a reply, of whatever kind.
    pub lines: Vec<FoundLine>,
    /// The owed things of the computers that are paired, the oldest first.
    pub owed: Vec<(ComputerId, OwedLine)>,
}

/// The line of a command without a reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundLine {
    /// The command.
    pub id: CommandId,
    /// What the line says that it does. One that isn't a [`Kind::word`] belongs to somebody else and is left alone.
    pub kind: String,
    /// The computer it went to. `None` if it isn't paired any more.
    pub computer: Option<ComputerId>,
}

/// Everything about one computer.
#[derive(Debug)]
struct Computer {
    /// There is a session.
    is_here: bool,
    refuses_phone: bool,
    is_updating: bool,
    /// The oldest first.
    taps: Vec<OpenTap>,
    debts: Debts,
}

/// Decides how a change gets to its computer, and what the person hears of it. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Changes {
    turn: Turn,
    computers: BTreeMap<ComputerId, Computer>,
    hires: Hires,
    /// The uses of saved resets whose end isn't known. They concern all computers, because several can have one account.
    resets: Resets,
    untold: Vec<Untold>,
    signed: SignedAnswers,
}

/// The end of a command that nobody waits for any more.
const NOBODY_KNOWS: End = End::MaybeArrived {
    looked: false,
    word: None,
};

impl Changes {
    /// Begins with what the store has kept. No computer counts as connected until the first
    /// [`SessionUp`](Event::SessionUp).
    pub fn start(found: Found, now: Now) -> (Self, Vec<Action>) {
        let mut changes = Self {
            turn: Turn::new(now),
            computers: BTreeMap::new(),
            hires: Hires::default(),
            resets: Resets::default(),
            untold: Vec::new(),
            signed: SignedAnswers::start(now.for_signed()),
        };
        for line in found.lines {
            let Some(kind) = Kind::from_word(&line.kind) else {
                continue;
            };
            if matches!(kind.rules().doubt, AfterADoubt::SaySo | AfterADoubt::Repeat) {
                changes.untold.push(Untold {
                    id: line.id,
                    kind,
                    computer: line.computer,
                });
            } else {
                // The page reads the thing when it's opened.
                changes.turn.act(Action::EndLine(line.id, NOBODY_KNOWS));
            }
        }
        if !changes.untold.is_empty() {
            changes.tell();
        }
        for (computer, line) in found.owed {
            let known = of(&mut changes.computers, computer);
            if line.key.starts_with(resets::KEY) {
                changes.resets.found(computer, line, &mut changes.turn);
                continue;
            }
            let owed = serde_json::from_str::<Owed>(&line.content).ok();
            match owed.map(|owed| signed::card_found(computer, line.since, owed)) {
                Some(Ok(card)) => {
                    let effects = changes
                        .signed
                        .handle(SignedEvent::CardFound(card), now.for_signed());
                    changes
                        .turn
                        .actions
                        .extend(effects.into_iter().filter_map(signed::action));
                }
                Some(Err(owed)) => known.debts.found(line, Some(owed), &mut changes.turn),
                None => known.debts.found(line, None, &mut changes.turn),
            }
        }
        changes.settle(BTreeMap::new());
        let actions = std::mem::take(&mut changes.turn.actions);
        (changes, actions)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
            lasting: now.lasting,
        };
        self.turn.wake = None;
        self.turn.is_tick = event == Event::Tick;
        // Before the event, because that can be a hold which was offered a moment too early or too late.
        self.resets.drop_the_old(&mut self.turn);
        let (ordinary, mut signed) = signed::apply(&mut self.signed, event, self.turn.now);
        if let Some(event) = ordinary {
            self.take(event, &mut signed);
        }
        apply_signed(
            &mut self.computers,
            std::mem::take(&mut signed.input),
            &mut self.turn,
        );
        apply_signed(&mut self.computers, signed.before_computers, &mut self.turn);
        self.settle(signed.computers);
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, on the steady clock, unless something else happens before. `None` if there is
    /// nothing to wait for. Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn
            .wake
            .into_iter()
            .chain(self.signed.wake_at())
            .min()
    }

    /// What this computer is still owed of what the person has done. The pages show all of it as done already.
    pub fn owed(&self, computer: ComputerId) -> impl Iterator<Item = &Owed> {
        (self.computers.get(&computer).into_iter()).flat_map(|computer| computer.debts.iter())
    }

    /// The computers that signed records still have to reach.
    pub fn publishes_to(&self) -> impl Iterator<Item = ComputerId> {
        self.signed.publishes_to()
    }

    /// Every use of a saved reset that isn't settled. It can change with every call of [`handle`](Self::handle), and the page needs it for
    /// its buttons.
    pub fn resets(&self) -> OpenResets {
        self.resets.open()
    }

    /// Only writes down what is true now. What follows from it is decided in [`settle`](Self::settle).
    fn take(&mut self, event: Event, signed: &mut Batch) {
        let turn = &mut self.turn;
        let computers = &mut self.computers;
        match event {
            // From here on it stands in the list.
            Event::Paired(id) => _ = of(computers, id),
            Event::SessionUp(id) => {
                let computer = of(computers, id);
                computer.session_down(turn);
                computer.is_here = true;
                computer.refuses_phone = false;
                computer.debts.session_up(turn);
                self.hires.session_up(id, turn);
            }
            Event::SessionDown(id) => of(computers, id).session_down(turn),
            Event::RefusesPhone(id) => of(computers, id).refuses_phone = true,
            Event::Updating(id, is_updating) => of(computers, id).is_updating = is_updating,
            Event::Unpaired(id) => {
                self.hires.unpaired(id, turn);
                let removed = computers.remove(&id);
                if let Some(mut computer) = removed {
                    computer.unpaired(turn);
                    apply_signed(computers, std::mem::take(&mut signed.input), turn);
                    computer.debts.unpaired(turn);
                }
                self.resets.hear(turn);
                self.resets.unpaired(id, turn);
            }

            Event::Tap(command) => self.tap(command),
            Event::LineStored(id) => match by_command(computers, id) {
                Some(tap) => tap.line_stored(),
                // It has got its reply while the storage was busy, so nothing of it has gone out.
                None => turn.act(Action::EndLine(id, End::NotSent)),
            },
            Event::LineNotStored(id, trouble) => {
                if let Some(tap) = by_command(computers, id) {
                    tap.line_not_stored(trouble);
                }
            }
            Event::Ended(change, outcome) => {
                for computer in computers.values_mut() {
                    computer.ended(change, &outcome, turn);
                }
                self.hires.ended(change, &outcome, turn);
            }
            Event::Looked(look, answer) => {
                let mut taps = computers.values_mut().flat_map(|it| &mut it.taps);
                if let Some(tap) = taps.find(|tap| tap.looks_as(look)) {
                    tap.has_looked(answer.as_ref(), turn);
                }
            }
            Event::Runs(id, runs) => {
                if let Some(tap) = by_command(computers, id) {
                    tap.hears_where(runs, turn);
                }
            }
            Event::Brought(id, brought) => {
                if let Some(tap) = by_command(computers, id) {
                    tap.has_brought(brought, turn);
                }
            }
            Event::TakeBack(id) => {
                if let Some(tap) = by_command(computers, id) {
                    tap.taken_back();
                }
            }
            Event::Told(id) => {
                if self.is_told(id) {
                    self.turn.act(Action::EndLine(id, NOBODY_KNOWS));
                }
            }

            Event::Queue { ticket, computer } => {
                turn.act(match of(computers, computer).is_here {
                    true => Action::YourTurn(ticket),
                    false => Action::DidNotGo(ticket),
                });
            }

            Event::VaultYes { .. }
            | Event::VaultFound(_)
            | Event::VaultStored(_)
            | Event::VaultNotStored(..)
            | Event::VaultDeleted(_)
            | Event::VaultNotDeleted(_)
            | Event::Registered(_)
            | Event::Locked
            | Event::Publish(_)
            | Event::RecordsFound(_)
            | Event::RecordsStored(..)
            | Event::RecordsNotStored(..) => {}

            Event::Hire { id, again, hire } => self.hires.hire(id, again, hire, turn),
            Event::HireAgain(key) => self.hires.try_again(&key, turn),
            Event::HireSeen(key) => self.hires.seen(&key, turn),
            Event::HiresFound(lines) => self.hires.found(lines, turn),
            Event::HireStored(id) => self.hires.stored(id, turn),
            Event::HireNotStored(id, trouble) => self.hires.not_stored(id, trouble, turn),
            Event::InFront(in_front) => self.hires.in_front(in_front),

            Event::Owe(id, owed) => {
                let computer = of(computers, id);
                if computer.is_here || !owed.is_only_true_now() {
                    computer.debts.owe(owed, turn);
                }
            }
            Event::ResetIsRead(reset) => self.resets.is_read(&reset, turn),
            Event::Tick => {}
        }
    }

    fn tap(&mut self, mut command: Command) {
        let id = command.id;
        if by_command(&mut self.computers, id).is_some() {
            return;
        }
        let asks = command.tap.kind().rules().after_a_start == AfterAStart::Asks;
        let end = match command.given {
            Given::AgainStarted => {
                // This reply is how the person hears of it.
                self.is_told(id);
                NOBODY_KNOWS
            }
            Given::AgainWithoutLine if asks => End::NotSent,
            Given::First | Given::AgainWithoutLine => {
                let computer = command.computer;
                let line = match &mut command.tap {
                    Tap::UseSavedReset(tap) => {
                        (self.resets.begin(id, computer, tap, &self.turn)).map(Some)
                    }
                    _ => Ok(None),
                };
                match line {
                    Ok(line) => {
                        let tap = OpenTap::new(command, &self.turn).with_line(line);
                        return of(&mut self.computers, computer).taps.push(tap);
                    }
                    // Another one for the same account isn't settled.
                    Err(()) => End::NotSent,
                }
            }
        };
        self.turn.act(Action::Reply(Reply { id, end }));
    }

    /// Takes a command from the list of those that the person hasn't heard of.
    fn is_told(&mut self, id: CommandId) -> bool {
        let before = self.untold.len();
        self.untold.retain(|untold| untold.id != id);
        let was_there = self.untold.len() < before;
        if was_there {
            self.tell();
        }
        was_there
    }

    fn tell(&mut self) {
        self.turn.act(Action::Untold(self.untold.clone()));
    }

    /// Looks at everything and does what is due. A second look at the same moment finds nothing.
    fn settle(&mut self, mut signed: BTreeMap<ComputerId, Vec<SignedAction>>) {
        for &id in signed.keys() {
            of(&mut self.computers, id);
        }
        loop {
            self.follow_their_fonsos();
            for (&id, computer) in &mut self.computers {
                computer.settle(signed.remove(&id).unwrap_or_default(), &mut self.turn);
            }
            // While it waits for a session, a tap can find out that it needs another one.
            let has_left = |(id, computer): (&ComputerId, &Computer)| {
                computer.taps.iter().any(|tap| tap.computer() != *id)
            };
            if !self.computers.iter().any(has_left) {
                break;
            }
        }
        let computers = &self.computers;
        let is_here = |id| computers.get(&id).is_some_and(|its| its.is_here);
        self.hires.go_on(is_here, &mut self.turn);
        self.resets.hear(&mut self.turn);
        (self.resets).go_on(self.computers.keys().copied(), &mut self.turn);
        for tap in self.computers.values_mut().flat_map(|it| &mut it.taps) {
            tap.tells(&mut self.turn);
        }
    }

    /// Puts each tap whose Fonso has moved among those of its new computer.
    fn follow_their_fonsos(&mut self) {
        let mut moved = Vec::new();
        for (id, computer) in &mut self.computers {
            moved.extend(computer.taps.extract_if(.., |tap| tap.computer() != *id));
        }
        for tap in moved {
            let (id, computer) = (tap.id, tap.computer());
            self.turn.act(Action::Goes { id, computer });
            of(&mut self.computers, computer).taps.push(tap);
        }
    }
}

impl Computer {
    fn new(id: ComputerId) -> Self {
        Self {
            is_here: false,
            refuses_phone: false,
            is_updating: false,
            taps: Vec::new(),
            debts: Debts::new(id),
        }
    }

    fn session_down(&mut self, turn: &mut Turn) {
        self.is_here = false;
        self.debts.session_down();
        for tap in &mut self.taps {
            tap.session_down(turn);
        }
    }

    fn unpaired(&mut self, turn: &mut Turn) {
        for tap in &mut self.taps {
            tap.unpaired(turn);
        }
        self.reply(turn);
    }

    /// A send has ended. Every number is given out once, so at most one of them has it.
    fn ended(&mut self, change: ChangeId, outcome: &Outcome, turn: &mut Turn) {
        if let Some(tap) = self.taps.iter_mut().find(|tap| tap.is_out_as(change)) {
            tap.ended(outcome, turn);
        }
        self.debts.ended(change, outcome, turn);
    }

    fn settle(&mut self, signed: Vec<SignedAction>, turn: &mut Turn) {
        for place in 0..self.taps.len() {
            let tap = &self.taps[place];
            let is_free = !self.taps.iter().any(|other| tap.waits_for(other));
            self.taps[place].go_on(
                self.is_here,
                self.is_updating,
                self.refuses_phone,
                is_free,
                turn,
            );
        }
        self.reply(turn);
        for effect in signed {
            match effect {
                SignedAction::CardHeard(_) => self.debts.heard_from_computer(),
                effect => turn.actions.extend(signed::action(effect)),
            }
        }
        self.debts.go_on(self.is_here, turn);
    }

    /// Gives every tap that is over its reply.
    fn reply(&mut self, turn: &mut Turn) {
        self.taps.retain(|tap| {
            let Some(end) = tap.end() else {
                return true;
            };
            turn.holds.extend(tap.hold_end());
            turn.act(Action::Reply(Reply {
                id: tap.id,
                end: end.clone(),
            }));
            false
        });
    }
}

fn of(computers: &mut BTreeMap<ComputerId, Computer>, id: ComputerId) -> &mut Computer {
    computers.entry(id).or_insert_with(|| Computer::new(id))
}

fn by_command(
    computers: &mut BTreeMap<ComputerId, Computer>,
    id: CommandId,
) -> Option<&mut OpenTap> {
    let mut taps = computers
        .values_mut()
        .flat_map(|computer| &mut computer.taps);
    taps.find(|tap| tap.id == id)
}

fn apply_signed(
    computers: &mut BTreeMap<ComputerId, Computer>,
    effects: Vec<SignedAction>,
    turn: &mut Turn,
) {
    for effect in effects {
        match effect {
            SignedAction::CardHeard(id) => of(computers, id).debts.heard_from_computer(),
            effect => turn.actions.extend(signed::action(effect)),
        }
    }
}
