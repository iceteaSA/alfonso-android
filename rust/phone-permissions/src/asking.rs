//! From the tap on "Revoke" or "Allow again" to what became of it.

use std::sync::Arc;

use phone_merge::ComputerKey;

use crate::{
    held::{Held, HeldKept, Kind, SERVICES, Stop, Text},
    join::{Copy, Group},
    json::Unexpected,
    limits,
    list::HeldModule,
    permissions::{Ask, AskId, Call, CallId, CopyKey, Ids, Lane, Permissions, Tap, Trouble},
    revoke::{Outcome, Target, read_outcome, refusal},
    rows::{
        ComputerName, Effect, Elsewhere, HolderKey, HolderRow, Mail, Module, Offer, OtherRow,
        RowKey, Said, SignedState, TheirWords,
    },
    sheet::Sheet,
    signed::{LeftOut, Pressed, Signs},
    tap::TapState,
};

/// With this code a computer refuses to take a refusal away that counts on several computers.
const LIFT_REQUIRED: &str = "lift_required";

/// Where the question stands that comes before a permission or a refusal is removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asking {
    /// The lists are being read, because only what was read a moment ago can be removed.
    Reading,
    /// The person can answer.
    Ask(Box<Question>),
    /// The person can sign.
    Sign(Box<Sheet>),
    /// Nothing of what they wanted to sign can be signed now, and this is why for each row. It's empty if nothing waits any
    /// more. If a module doesn't answer, or a refusal isn't signed yet, [`again`](Permissions::again) can help.
    NothingLeft(Vec<LeftOut>),
    /// This version of the app can't sign that. It can be done on a computer.
    CantSign,
    /// The row is gone already.
    Over,
    /// Only after [`press_id`](Permissions::press_id): the list that was just read has no row with this id. Whoever has
    /// named it has to read its own list again.
    NotHere,
    /// Only after [`press_id`](Permissions::press_id) and for what needs a signature: the computer doesn't answer.
    /// [`again`](Permissions::again) asks it once more.
    NoAnswer {
        /// The computer.
        computer: Arc<ComputerName>,
    },
    /// Only after [`press_id`](Permissions::press_id) and for what needs a signature: the computer doesn't show its
    /// permissions to this phone.
    NotAllowed {
        /// The computer.
        computer: Arc<ComputerName>,
    },
    /// The computer can't say whether the row is still there.
    CantRead {
        /// The computer.
        computer: Arc<ComputerName>,
        /// The module that couldn't be read.
        module: Arc<Module>,
    },
}

impl Asking {
    /// Whether nothing follows by itself any more.
    pub(crate) fn is_an_end(&self) -> bool {
        !matches!(self, Self::Reading | Self::Ask(_) | Self::Sign(_))
    }
}

/// Which question an answer is for. A question whose words change becomes another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QuestionId(pub u64);

/// What a yes to a question does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Change {
    /// It ends a permission. Less is allowed then.
    Revoke,
    /// It takes a refusal away. **More is allowed then,** and the computer asks the person who they are before it does it.
    AllowAgain,
}

/// The question before a permission or a refusal is removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// For [`Permissions::confirm`].
    pub id: QuestionId,
    /// What a yes does.
    pub change: Change,
    /// The row that it's about.
    pub row: RowKey,
    /// Who holds it.
    pub holder: HolderKey,
    /// As in [`HolderRow::name`].
    pub holder_name: Option<Arc<str>>,
    /// As in [`HolderRow::needs_id`].
    pub needs_id: bool,
    /// As in [`Row::held_by`](crate::Row::held_by).
    pub held_by: Option<TheirWords>,
    /// What it covers. Of a refusal, what it forbids.
    pub subject: TheirWords,
    /// The computer's own sentence about it.
    pub sentence: Option<TheirWords>,
    /// For a rule about mail, whom it's about.
    pub mail: Option<Mail>,
    /// What the module says about the time afterwards, to be shown word for word.
    pub removal_note: Option<TheirWords>,
    /// The Fonso will ask the next time. For a service, a program or an automation nobody does. It isn't said either when it
    /// wouldn't be true: when a refusal stays in force, or when an earlier permission counts again.
    pub asks_again: bool,
    /// The permissions that this refusal keeps from counting, in the order of the page. They count again without it, unless
    /// another refusal covers them, too: a computer names only one for each.
    pub counts_again: Vec<OtherRow>,
    /// What can be chosen. The first one is chosen at first.
    pub choices: Vec<Choice>,
    /// Computers of the row that don't answer. It stays in force there, whatever is chosen.
    pub silent: Vec<Arc<ComputerName>>,
    /// As in [`Row::elsewhere`](crate::Row::elsewhere): it stays in force there, too.
    pub elsewhere: Vec<Elsewhere>,
}

/// Where a row is to be removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// On all computers that have it. Only offered when it can be removed on several now and on each that has it, or when a
    /// removal is to be asked for once more that is done on its own computer and not confirmed for the others. Those stand in
    /// [`Kept::Failed`](crate::Kept::Failed).
    Everywhere,
    /// On each computer where it can be removed now. It's offered in place of [`Everywhere`](Self::Everywhere) while it stays
    /// in force on another one: on one that is [`silent`](Question::silent), or [`elsewhere`](Question::elsewhere).
    These {
        /// These are at least two, in the order of the row.
        computers: Vec<Arc<ComputerName>>,
    },
    /// Only on this one.
    Only(Arc<ComputerName>),
}

impl Question {
    /// The choice that means more than one computer, if there is one.
    pub fn on_several(&self) -> Option<&Choice> {
        (self.choices.iter()).find(|choice| !matches!(choice, Choice::Only(_)))
    }
}

/// How a call of `permissions.revoke` has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused the whole call with this code.
    Refused(&'a str),
    /// The computer didn't answer in time, and surely nothing was sent.
    NotSent,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// What follows from the end of a revoke.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ended {
    /// The list has to be read now. It's the one that decides how the permission stands.
    pub ask: Option<Ask>,
    /// Why the answer couldn't be read, for the record. It quotes nothing.
    pub unexpected: Option<Unexpected>,
}

/// Whether a row can be removed, for a page that shows the same rule and hands the removal over to this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Removable {
    /// Not from this phone, or not while the newest list doesn't have it.
    NotOffered,
    /// [`Permissions::press_id`] leads to the question. It's the same after a removal that has come to nothing, and while
    /// nobody knows whether one has got through.
    Offered {
        /// The computer will want to know who asks, as before the removal of every refusal.
        asks_the_person: bool,
    },
    /// The removal is on its way.
    Underway,
    /// The computer keeps the removal until the module can do it. The rule is still in force.
    Pending,
    /// The computer has said that it's gone.
    Removed,
}

/// A tap on "Revoke" or "Allow again" that isn't answered yet.
#[derive(Debug)]
pub(crate) struct Press {
    /// Another page has named this row. It may be one that nobody has read yet.
    pub named: Option<CopyKey>,
    pub copies: Vec<CopyKey>,
    /// Which reading each computer has to answer, and whether it was silent before.
    pub waits: Vec<(ComputerKey, AskId, bool)>,
    /// What a yes would end, as it stands on the screen.
    targets: Vec<(CopyKey, Target)>,
    pub asking: Asking,
    /// It needs a signature. For a refusal that's only known when the list was read.
    pub signs: Option<Signs>,
    /// What stood in [`signs`](Self::signs) at first.
    pub first_pressed: Vec<Pressed>,
    /// A computer has said that this refusal needs a signature, although the list didn't say so.
    needs_a_lift: bool,
}

/// What has become of a press after a reading.
#[allow(
    clippy::large_enum_variant,
    reason = "it lives for the length of one call"
)]
pub(crate) enum Next {
    Shows(Asking, Vec<(CopyKey, Target)>),
    /// A computer has to prepare this.
    Prepares(Box<Signs>),
    /// Nothing has changed.
    Stays,
    /// The row says the rest.
    Closes(Vec<(CopyKey, TapState)>),
}

impl Permissions {
    /// The person has tapped "Revoke" or "Allow again" on a row. The computers that have it are read first, all at once, and
    /// then [`asking`](Self::asking) has the question. Empty if the row doesn't offer it or isn't there any more.
    ///
    /// A computer without a session is waited for like for every tap, and then its reading ends with
    /// [`Came::NoAnswer`](crate::Came::NoAnswer).
    #[must_use = "the computers have to be asked"]
    pub fn press(&mut self, row: &RowKey) -> Vec<Ask> {
        self.press = None;
        let copies =
            (self.group(row)).map_or_else(Vec::new, |(_, group)| self.removable_copies(group));
        self.begin(copies, None)
    }

    /// The person has tapped "Remove…" on another page that shows the same row: the one with this id in this module on this
    /// computer. It needn't have been read yet. From here on it's the same as after [`press`](Self::press), but because
    /// that other page has no place for what this one would say on the row, [`asking`](Self::asking) says it:
    /// [`NotHere`](Asking::NotHere), [`NoAnswer`](Asking::NoAnswer), [`NotAllowed`](Asking::NotAllowed). If nothing is asked
    /// then, something has become of the row meanwhile that [`service_rules`](Self::service_rules) says.
    ///
    /// Empty while it's being removed, and if the computer isn't paired.
    #[must_use = "the computers have to be asked"]
    pub fn press_id(&mut self, computer: &ComputerKey, module: &str, id: &str) -> Vec<Ask> {
        self.press = None;
        let named = CopyKey {
            computer: computer.clone(),
            module: module.into(),
            id: id.into(),
        };
        if self.lane(computer).is_none() || !self.is_free(&named) {
            return Vec::new();
        }
        let mut copies = (self.group_of(&named))
            .map_or_else(Vec::new, |(_, group)| self.removable_copies(group));
        if !copies.contains(&named) {
            copies.push(named.clone());
        }
        self.begin(copies, Some(named))
    }

    /// The rules of Service Connections on this computer, each by its id with whether it can be removed. It's what the newest
    /// list says, and an older one if there's no other. For a page that shows the same rules, and to be told to it as a whole
    /// after each change here.
    pub fn service_rules(&self, computer: &ComputerKey) -> Vec<(Arc<str>, Removable)> {
        let module = self.lane(computer).and_then(|lane| lane.module(SERVICES));
        let Some(module) = module else {
            return Vec::new();
        };
        let old = module.carried.iter().map(|old| (&old.row, true));
        let all = module.rows.iter().map(|row| (row, false)).chain(old);
        all.filter(|(row, _)| row.text.kind == Kind::ServiceRule)
            .map(|(row, is_old)| {
                let key = CopyKey {
                    computer: computer.clone(),
                    module: module.id.clone(),
                    id: row.id.clone(),
                };
                (row.id.clone(), self.removable(&key, row, is_old))
            })
            .collect()
    }

    fn removable(&self, key: &CopyKey, row: &Held, is_old: bool) -> Removable {
        let group = self.group_of(key).filter(|_| row.needs_a_lift);
        let given = group.and_then(|(_, group)| self.given(&group.copies[0]));
        match given.map(|given| given.state) {
            Some(SignedState::UnderWay | SignedState::Unsure) => return Removable::Underway,
            Some(SignedState::Telling) => return Removable::Pending,
            _ => {}
        }
        match (self.taps.get(key).map(|tap| &tap.state), &row.kept) {
            (Some(TapState::Sending), _) => Removable::Underway,
            (_, Some(HeldKept::Unreadable)) => Removable::NotOffered,
            (_, Some(_)) | (Some(TapState::Revoked { .. }), _) => Removable::Removed,
            (Some(TapState::Pending { .. }), _) => Removable::Pending,
            _ if row.pending.is_some() => Removable::Pending,
            _ if is_old || !row.is_revocable() => Removable::NotOffered,
            _ => Removable::Offered {
                asks_the_person: row.text.effect != Effect::Allowed,
            },
        }
    }

    fn removable_copies(&self, group: &Group) -> Vec<CopyKey> {
        (group.copies.iter())
            .filter(|copy| self.can_revoke(copy))
            .map(|copy| self.copy_key(copy))
            .collect()
    }

    /// Reads the lists for a question.
    pub(crate) fn begin(&mut self, copies: Vec<CopyKey>, named: Option<CopyKey>) -> Vec<Ask> {
        if copies.is_empty() {
            return Vec::new();
        }
        for copy in &copies {
            // The person has read why the last try came to nothing. A doubt stays: only a list ends it.
            let is_read =
                |tap: &Tap| matches!(tap.state, TapState::NotReached | TapState::NotRevoked(_));
            if self.taps.get(copy).is_some_and(is_read) {
                self.taps.remove(copy);
            }
        }
        let groups: Vec<Group> = (copies.iter())
            .filter(|_| !self.given.is_empty())
            .filter_map(|copy| Some(self.group_of(copy)?.1.clone()))
            .collect();
        self.forget_what_was_read(&groups);
        let mut asks = Vec::with_capacity(copies.len());
        let mut waits = Vec::with_capacity(copies.len());
        for copy in &copies {
            let was_silent = self
                .lane(&copy.computer)
                .is_some_and(|lane| lane.trouble.is_some());
            if let Some(ask) = self.ask(&copy.computer) {
                waits.push((copy.computer.clone(), ask.id, was_silent));
                asks.push(ask);
            }
        }
        self.press = Some(Press {
            named,
            copies,
            waits,
            targets: Vec::new(),
            asking: Asking::Reading,
            signs: None,
            first_pressed: Vec::new(),
            needs_a_lift: false,
        });
        asks
    }

    /// The person doesn't want to, or has read that there's nothing to ask.
    pub fn dismiss(&mut self) {
        self.press = None;
    }

    /// The person has said yes. Each call goes to its computer once, and never again by itself. Empty if the question isn't
    /// the one that is asked any more, or doesn't offer this.
    #[must_use = "nothing changes before this is sent"]
    pub fn confirm(&mut self, question: QuestionId, choice: &Choice) -> Vec<Call> {
        let Some(press) = self.press.take_if(|press| match &press.asking {
            Asking::Ask(asked) => asked.id == question && asked.choices.contains(choice),
            _ => false,
        }) else {
            return Vec::new();
        };
        let mut calls = Vec::new();
        for (copy, target) in press.targets {
            let is_chosen = match choice {
                Choice::Everywhere | Choice::These { .. } => true,
                Choice::Only(computer) => computer.key == copy.computer,
            };
            if !is_chosen {
                continue;
            }
            let id = CallId(self.next_number());
            calls.push(Call {
                id,
                computer: copy.computer.clone(),
                params: target.params(),
            });
            let tap = Tap {
                call: id,
                target,
                state: TapState::Sending,
                after: 0,
                is_named: press.named.is_some(),
            };
            self.taps.insert(copy, tap);
        }
        if let (Asking::Ask(asked), Choice::Everywhere | Choice::These { .. }) =
            (press.asking, choice)
        {
            for silent in asked.silent {
                let copies: Vec<CopyKey> = (press.copies.iter())
                    .filter(|copy| copy.computer == silent.key)
                    .cloned()
                    .collect();
                for copy in copies {
                    self.mark(copy, TapState::NotReached);
                }
            }
        }
        calls
    }

    /// How a revoke has ended. After [`End::NotKnown`] it may come once more, when somebody has found out.
    pub fn ended(&mut self, call: CallId, end: End<'_>) -> Ended {
        let mut ended = Ended::default();
        let after = self.number;
        let is_open = |tap: &Tap| {
            tap.call == call && matches!(tap.state, TapState::Sending | TapState::NotKnown)
        };
        let Some((copy, tap)) = self.taps.iter_mut().find(|(_, tap)| is_open(tap)) else {
            return ended;
        };
        let outcome = match end {
            End::NotSent => {
                tap.state = TapState::NotReached;
                tap.after = after;
                return ended;
            }
            End::NotKnown => Outcome::NotKnown,
            End::Refused(code) => Outcome::NotRevoked(refusal(Some(code))),
            End::Answer(body) => read_outcome(body, &tap.target).unwrap_or_else(|unexpected| {
                ended.unexpected = Some(unexpected);
                Outcome::NotKnown
            }),
        };
        if outcome == Outcome::NotRevoked(refusal(Some(LIFT_REQUIRED)))
            && tap.target.row.text.effect == Effect::Refused
        {
            let (copy, is_named) = (copy.clone(), tap.is_named);
            if let Some(ask) = self.asks_for_a_lift(call, copy, is_named) {
                ended.ask = Some(ask);
                return ended;
            }
        }
        let Some((copy, tap)) = self.taps.iter_mut().find(|(_, tap)| tap.call == call) else {
            return ended;
        };
        let mut says = None;
        tap.after = after;
        tap.state = match outcome {
            Outcome::Revoked { stopping, message } => {
                says = message.map(|message| (tap.target.row.text.subject.clone(), message));
                TapState::Revoked { stopping }
            }
            Outcome::Pending { message } => TapState::Pending { message },
            Outcome::NotKnown => TapState::NotKnown,
            Outcome::NotRevoked(why) => TapState::NotRevoked(why),
        };
        let computer = copy.computer.clone();
        if let Some((subject, message)) = says {
            let id = self.next_number();
            if self.said.len() == limits::SAID {
                self.said.remove(0);
            }
            if let Some(lane) = self.lane(&computer) {
                let computer = lane.name.clone();
                self.said.push(Said {
                    id,
                    computer,
                    subject,
                    message,
                });
            }
        }
        ended.ask = self.read_whole(&computer);
        // After a doubt the person may have pressed again already, and now it's known that there's nothing left to ask.
        self.look_at_press();
        ended
    }

    /// The refusal counts on several computers and goes only with a signature. The list that stood on the screen didn't say so,
    /// because it was one from before the computer could. So the list is read anew, and the question opens again with the way that
    /// signs, as long as the person still looks at the page and nothing else is asked.
    fn asks_for_a_lift(&mut self, call: CallId, copy: CopyKey, is_named: bool) -> Option<Ask> {
        let is_open = call.0 > self.closed_at;
        let is_asked = self.press.as_ref().is_some_and(|press| press.needs_a_lift);
        if is_open && self.press.is_some() && !is_asked {
            return None;
        }
        self.taps.remove(&copy);
        self.needs_whole(&copy.computer);
        if !is_open || is_asked {
            return self.ask(&copy.computer);
        }
        let named = is_named.then(|| copy.clone());
        let ask = self.begin(vec![copy], named).pop();
        if let Some(press) = &mut self.press {
            press.needs_a_lift = true;
        }
        ask
    }

    /// Looks whether the question can be asked now, and whether it's still the right one.
    pub(crate) fn look_at_press(&mut self) {
        let Some(press) = &self.press else {
            return;
        };
        match self.next(press) {
            Next::Shows(mut asking, targets) => {
                let press = self.press.as_ref().expect("it was there");
                if let Asking::Ask(question) = &mut asking {
                    if let Asking::Ask(before) = &press.asking {
                        question.id = before.id;
                    }
                    if asking == press.asking && targets == press.targets {
                        return;
                    }
                }
                if let Asking::Ask(question) = &mut asking {
                    question.id = QuestionId(self.next_number());
                }
                let press = self.press.as_mut().expect("it was there");
                press.asking = asking;
                press.targets = targets;
            }
            Next::Prepares(signs) => self.prepares(*signs),
            Next::Stays => {}
            Next::Closes(states) => {
                self.press = None;
                for (copy, state) in states {
                    self.mark(copy, state);
                }
            }
        }
    }

    fn next(&self, press: &Press) -> Next {
        // A computer that was unpaired meanwhile isn't there any more.
        let waits: Vec<(&Lane, bool, bool)> = (press.waits.iter())
            .filter_map(|(key, ask, was_silent)| {
                let lane = self.lane(key)?;
                Some((lane, lane.heard >= ask.0, *was_silent))
            })
            .collect();
        let answered =
            (waits.iter()).any(|(lane, has_ended, _)| *has_ended && lane.trouble.is_none());
        // Once one has answered, nobody waits for those that were silent before.
        let is_named = |lane: &Lane| {
            let named = press.named.as_ref();
            named.is_some_and(|named| named.computer == lane.computer.key)
        };
        let is_ready = (waits.iter())
            .all(|(lane, has_ended, silent)| *has_ended || answered && *silent && !is_named(lane));
        let is_there = |lane: &Lane| {
            lane.is_read
                && lane.trouble.is_none()
                && (waits.iter())
                    .all(|(one, has_ended, _)| one.computer.key != lane.computer.key || *has_ended)
        };
        if let Some(signs) = &press.signs {
            return self.next_signed(press, signs, is_ready, &is_there);
        }
        if !is_ready {
            return Next::Shows(Asking::Reading, Vec::new());
        }
        if let Some(named) = &press.named {
            return match self.find_named(named, &is_there) {
                Ok((holder, group)) => self.question(press, holder, group, &is_there),
                Err(next) => next,
            };
        }
        let mut unreached = Vec::new();
        let mut unread = None;
        let mut has_other_state = false;
        let mut group = None;
        for copy in &press.copies {
            let Some(lane) = self.lane(&copy.computer) else {
                continue;
            };
            let found = lane.find(&copy.module, &copy.id);
            if !is_there(lane) {
                if found.is_some() {
                    let why = match lane.trouble {
                        Some(Trouble::NotAllowed) => {
                            TapState::NotRevoked(refusal(Some("permissions_operator_required")))
                        }
                        _ => TapState::NotReached,
                    };
                    unreached.push((copy.clone(), why));
                }
                continue;
            }
            match found {
                None => {}
                Some((_, true)) => {
                    unread = unread
                        .or_else(|| Some((lane.name.clone(), lane.module_name(&copy.module))));
                }
                Some((row, false)) if row.is_revocable() => {
                    group = group.or_else(|| self.group_of(copy));
                }
                Some(_) => has_other_state = true,
            }
        }
        if let Some((holder, group)) = group {
            return self.question(press, holder, group, &is_there);
        }
        // Something on the row has changed so that there's nothing to ask, and the row says what.
        if has_other_state || !unreached.is_empty() {
            return Next::Closes(unreached);
        }
        let asking = match unread {
            Some((computer, module)) => Asking::CantRead { computer, module },
            None => Asking::Over,
        };
        Next::Shows(asking, Vec::new())
    }

    /// The row that another page has named, if it can be asked about now.
    fn find_named(
        &self,
        named: &CopyKey,
        is_there: &dyn Fn(&Lane) -> bool,
    ) -> Result<(&HolderRow, &Group), Next> {
        let nothing = || Next::Closes(Vec::new());
        let Some(lane) = self.lane(&named.computer) else {
            return Err(nothing());
        };
        let computer = lane.name.clone();
        let says = |asking| Err(Next::Shows(asking, Vec::new()));
        if !is_there(lane) {
            return says(match lane.trouble {
                Some(Trouble::NotAllowed) => Asking::NotAllowed { computer },
                _ => Asking::NoAnswer { computer },
            });
        }
        match lane.find(&named.module, &named.id) {
            Some((_, false)) => (self.group_of(named))
                .filter(|(_, group)| self.removable_copies(group).contains(named))
                .ok_or_else(nothing),
            None if lane.module(&named.module).is_some_and(HeldModule::is_proof) => {
                says(Asking::NotHere)
            }
            _ => says(Asking::CantRead {
                computer,
                module: lane.module_name(&named.module),
            }),
        }
    }

    /// The question about a row that is there. The row says it if there's nothing to ask.
    fn question(
        &self,
        press: &Press,
        holder: &HolderRow,
        group: &Group,
        is_there: &dyn Fn(&Lane) -> bool,
    ) -> Next {
        if group.first().needs_a_lift {
            return self.lifts(&holder.key, group, is_there);
        }
        if press.needs_a_lift {
            // The computer wants a signature and still doesn't say for what. Another question would only lead here again.
            let state = TapState::NotRevoked(refusal(Some(LIFT_REQUIRED)));
            let copies = press.copies.iter().cloned();
            return Next::Closes(copies.map(|copy| (copy, state.clone())).collect());
        }
        let mut targets = Vec::new();
        let mut choices = Vec::new();
        let mut silent = Vec::new();
        let mut computers = Vec::new();
        let mut has_repeat = false;
        for copy in &group.copies {
            if !self.can_revoke(copy) {
                continue;
            }
            let lane = &self.lanes[copy.lane];
            if !is_there(lane) {
                silent.push(lane.name.clone());
                continue;
            }
            let target = Target {
                module: copy.module.id.clone(),
                row: copy.row.clone(),
            };
            targets.push((self.copy_key(copy), target));
            computers.push(lane.name.clone());
            if copy.row.is_repeatable() {
                // "Only on this one" is done already.
                has_repeat = true;
            } else {
                choices.push(Choice::Only(lane.name.clone()));
            }
        }
        if targets.is_empty() {
            return Next::Closes(Vec::new());
        }
        // It's always empty for "Allow again": a refusal of several computers needs a signature, and has a sheet instead.
        let elsewhere = self.elsewhere(group);
        let is_all = silent.is_empty() && elsewhere.is_empty();
        if computers.len() > 1 && !is_all {
            choices.insert(0, Choice::These { computers });
        } else if has_repeat || computers.len() > 1 {
            // A repeat asks its computer to have it removed on all of them, so alone it's never for some.
            choices.insert(0, Choice::Everywhere);
        }
        let Text {
            held_by,
            subject,
            sentence,
            effect,
            removal_note,
            holder: held,
            ..
        } = &group.first().text;
        let change = match effect {
            Effect::Refused => Change::AllowAgain,
            Effect::Allowed | Effect::Unknown => Change::Revoke,
        };
        // A yes to "Allow again" allows more. After "Revoke" less is allowed, and there the lists say best where it's still in force.
        let ids = match change {
            Change::AllowAgain => Ids::OfThePairing,
            Change::Revoke => Ids::OfTheList,
        };
        let counts_again = self.counts_again(group, ids);
        let question = Question {
            id: QuestionId(0),
            change,
            row: group.key.clone(),
            holder: holder.key.clone(),
            holder_name: holder.name.clone(),
            needs_id: holder.needs_id,
            held_by: held_by.clone(),
            subject: subject.clone(),
            sentence: sentence.clone(),
            mail: self.mail(group, ids),
            removal_note: removal_note.clone(),
            asks_again: held.is_a_fonso() && self.counts(group) && counts_again.is_empty(),
            counts_again,
            choices,
            silent,
            elsewhere,
        };
        Next::Shows(Asking::Ask(Box::new(question)), targets)
    }

    /// What this row keeps from counting. Also what the newest list doesn't have: nobody knows that it's gone.
    pub(crate) fn counts_again(&self, group: &Group, ids: Ids) -> Vec<OtherRow> {
        if group.first().text.effect != Effect::Refused {
            return Vec::new();
        }
        let is_stopped_by_it = |other: &Copy| {
            let Some(Stop::By(id)) = &other.row.stop else {
                return false;
            };
            other.row.kept.is_none()
                && (group.copies.iter()).any(|copy| {
                    copy.lane == other.lane
                        && copy.row.id == *id
                        && copy.module.id == other.module.id
                })
        };
        let stopped = self.holders.iter().flat_map(|holder| {
            let its = holder.groups.iter();
            let its = its.filter(|other| other.copies.iter().any(is_stopped_by_it));
            its.map(|other| self.other_row(&holder.row.key, other, ids))
        });
        stopped.collect()
    }

    /// Says on a row what became of a tap that has never left.
    fn mark(&mut self, copy: CopyKey, state: TapState) {
        // "Nothing has changed there" would be too much after a revoke that may have got through.
        let is_in_doubt = |tap: &Tap| tap.state == TapState::NotKnown;
        if self.taps.get(&copy).is_some_and(is_in_doubt) {
            return;
        }
        let Some((row, _)) =
            (self.lane(&copy.computer)).and_then(|lane| lane.find(&copy.module, &copy.id))
        else {
            return;
        };
        let target = Target {
            module: copy.module.clone(),
            row: row.clone(),
        };
        let tap = Tap {
            call: CallId(self.next_number()),
            target,
            state,
            after: self.number,
            is_named: false,
        };
        self.taps.insert(copy, tap);
    }

    pub(crate) fn copy_key(&self, copy: &Copy) -> CopyKey {
        CopyKey {
            computer: self.lanes[copy.lane].computer.key.clone(),
            module: copy.module.id.clone(),
            id: copy.row.id.clone(),
        }
    }

    pub(crate) fn tap(&self, copy: &Copy) -> Option<&Tap> {
        // There are never many, and mostly none.
        if self.taps.is_empty() {
            return None;
        }
        self.taps.get(&self.copy_key(copy))
    }

    /// Whether nothing is under way for this row, and nothing is done.
    fn is_free(&self, key: &CopyKey) -> bool {
        self.taps.get(key).is_none_or(Tap::is_free)
    }

    /// Whether a row can be removed on this computer. One that the newest list doesn't have can't: the computer would
    /// ask who is there before it says that it knows nothing about it.
    pub(crate) fn can_revoke(&self, copy: &Copy) -> bool {
        copy.carried.is_none()
            && copy.row.is_revocable()
            && self.tap(copy).is_none_or(Tap::is_free)
            // What is being confirmed can still be revoked. A refusal that is being lifted has nothing left to press on.
            && !(copy.row.needs_a_lift && self.is_given(copy))
    }

    pub(crate) fn offer(&self, group: &Group) -> Offer {
        let first = group.first();
        if group.copies.iter().any(|copy| self.can_revoke(copy)) {
            match first.text.effect {
                Effect::Refused => Offer::AllowAgain,
                Effect::Allowed | Effect::Unknown => Offer::Revoke,
            }
        } else if !first.is_for_the_phone()
            && (group.copies.iter())
                .any(|copy| copy.row.kept.is_none() && copy.row.pending.is_none())
        {
            Offer::OnComputer
        } else {
            Offer::Nothing
        }
    }

    pub(crate) fn group(&self, key: &RowKey) -> Option<(&HolderRow, &Group)> {
        self.find_group(|group| group.key == *key)
    }

    fn group_of(&self, copy: &CopyKey) -> Option<(&HolderRow, &Group)> {
        self.find_group(|group| {
            (group.copies.iter()).any(|one| {
                one.row.id == copy.id
                    && one.module.id == copy.module
                    && self.lanes[one.lane].computer.key == copy.computer
            })
        })
    }

    fn find_group(&self, is_it: impl Fn(&Group) -> bool) -> Option<(&HolderRow, &Group)> {
        self.holders.iter().find_map(|holder| {
            let group = holder.groups.iter().find(|group| is_it(group))?;
            Some((&holder.row, group))
        })
    }
}
