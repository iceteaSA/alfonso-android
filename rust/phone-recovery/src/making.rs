//! The state machine that makes a file: takes an event, keeps every request that was seen, and says what is to be done.

use std::collections::BTreeMap;
use std::mem::{Discriminant, discriminant};

use cortexkit_recovery_file::{SealAnswerError, envelope_bytes, seal_answer};
use phone_approval::{Millis, NEW_BUTTONS_WAIT, NoCheck, NotHere, Now, SignEnd};

use crate::attempt::{Approving, At, Attempt, Out, Step, Unsaved};
use crate::card::{self, Card, State};
use crate::events::{
    Action, Event, KeepId, SaveEnd, SaveId, SendEnd, SendId, Served, Sign, SignId, SigningHere,
    Signs, Touch,
};
use crate::file::LockedFile;
use crate::kept::Found;
use crate::limits::{NO_END, PAUSES, REGISTERING, SEND, SIGNING, STORE_AGAIN, STORING, UNSAVED};
use crate::page::{End, Facts, Line, Make, Page, PageId, Stage};
use crate::passkey::{AskPasskey, Gave, PasskeyEnd, PasskeyId, Which};
use crate::secrets::LockingValue;
use crate::turn::Turn;
use crate::wire::{self, Code, Means, No, Refusal, Reply};

/// Every request for a recovery file, of all computers. See the [crate] for how it's used.
pub struct Making {
    turn: Turn<Action>,
    computers: BTreeMap<String, Signs>,
    attempts: Vec<Attempt>,
    open: Option<Open>,
    has_passkeys: bool,
    /// The clock for ages less the steady clock.
    lasting_offset: Millis,
}

/// The page that is on the screen.
struct Open {
    /// The number of its request.
    attempt: u64,
    page: PageId,
    asks_to_leave: bool,
    /// What can be tapped, and since when.
    buttons: Option<Buttons>,
    since: Millis,
}

/// When one of these changes, another button may lie under a finger.
#[derive(PartialEq)]
struct Buttons {
    stage: Discriminant<Stage>,
    makes: bool,
    declines: bool,
    asks_to_leave: bool,
}

/// A request that isn't at its end: it waits for the vault, or its file isn't saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unfinished {
    /// The computer that has asked.
    pub computer: String,
    /// The card's id there.
    pub card: String,
    /// What the card said.
    pub facts: Option<Facts>,
    /// The file is on this phone, and only has to be saved, perhaps after one question for the passkey.
    pub has_file: bool,
}

impl Making {
    /// Begins with every line that is in the store, before the first card is opened. Without them the phone could approve a
    /// card for a second time. One of these is enough for the whole life of the app, and there mustn't be more.
    ///
    /// `lasting` is this moment on a clock that goes on over the end of the app and that nobody can set. The age of a file that
    /// waits to be saved goes by it, so that a date that is put right doesn't delete the file.
    pub fn new(found: &[Found], now: Now, lasting: Millis) -> Self {
        let mut turn = Turn::new(now);
        let attempts: Vec<Attempt> = (found.iter())
            .map(|found| Attempt::restored(turn.number(), found, now, lasting))
            .collect();
        if !attempts.is_empty() {
            turn.wake = Some(now.steady);
        }
        Self {
            turn,
            computers: BTreeMap::new(),
            attempts,
            open: None,
            has_passkeys: true,
            lasting_offset: lasting.saturating_sub(now.steady),
        }
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.turn.begins(now, matches!(event, Event::Tick));
        // What comes after the end of a request finds it over.
        self.end_late_pages();
        self.take(event);
        self.turn.wake = None;
        self.settle();
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. Every call of [`handle`](Self::handle) can
    /// change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// The page that is open now.
    pub fn page(&self) -> Option<Page> {
        let open = self.open.as_ref()?;
        let its = self
            .attempts
            .iter()
            .find(|its| its.number == open.attempt)?;
        let signs = self.computers.get(&its.computer);
        let ends_at = its.ends_at(signs);
        let is_waiting = matches!(
            its.at,
            At::Asked | At::Passkey(..) | At::CannotLock | At::Approval(_)
        );
        Some(Page {
            id: open.page,
            computer: its.computer.clone(),
            card: its.card.clone(),
            facts: its.facts(),
            ends_at: (is_waiting && its.asked.is_some() && self.now() < ends_at).then_some(ends_at),
            stage: its.stage(),
            make: its.make(signs, self.has_passkeys, self.now()),
            declines: its.declines(signs, self.now()),
            line: its.line.clone(),
            passkey_is_left: its.passkey_is_left(),
            may_exist: its.may_exist(),
            asks_to_leave: open.asks_to_leave,
            works_from: open.since.saturating_add(NEW_BUTTONS_WAIT),
        })
    }

    /// Why the file couldn't be made, only when the page has no specific refusal sentence of its own.
    pub fn explanation(&self, view: &phone_causes::View<'_>) -> Option<phone_causes::Trouble> {
        let open = self.open.as_ref()?;
        let its = self
            .attempts
            .iter()
            .find(|its| its.number == open.attempt)?;
        let At::Over(End::Refused(refusal)) = &its.at else {
            return None;
        };
        if refusal.code.has_own_sentence() {
            return None;
        }
        its.end_reasons.as_ref()?.show_explanation(view, None)
    }

    /// Every request that was approved here and isn't at its end. After a restart the vault has often taken the card back
    /// already, so nothing else on the phone leads to them.
    pub fn unfinished(&self) -> Vec<Unfinished> {
        let waiting = self
            .attempts
            .iter()
            .filter(|its| its.has_something_to_lose());
        waiting
            .map(|its| Unfinished {
                computer: its.computer.clone(),
                card: its.card.clone(),
                facts: its.facts(),
                has_file: match &its.at {
                    At::File(_) => true,
                    At::Out(out) => out.file.is_some(),
                    _ => false,
                },
            })
            .collect()
    }

    fn now(&self) -> Millis {
        self.turn.now.steady
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Open(served) => {
                if let Some(place) = self.meets(&served, true) {
                    self.opens(place);
                }
            }
            Event::GoOn { computer, card } => {
                let is_it = |its: &Attempt| {
                    its.has_something_to_lose() && its.computer == computer && its.card == card
                };
                if let Some(place) = self.attempts.iter().position(is_it) {
                    self.opens(place);
                }
            }
            Event::Came(served) => {
                self.meets(&served, false);
            }
            Event::Closed => self.is_closed(),
            Event::Signs(computer, signs) => self.signs(computer, signs),
            Event::HasPasskeys(has) => self.has_passkeys = has,
            Event::Connected(computer) => self.connected(&computer),
            Event::Unpaired(computer) => self.unpaired(&computer),
            Event::Tap(page, touch) => self.tap(page, touch),
            Event::Passkey(id, end) => self.passkey(id, end),
            Event::Signed(id, end) => self.signed(id, end),
            Event::Stored(id, is_written) => self.stored(id, is_written),
            Event::Sent(id, end) => self.sent(id, end),
            Event::Registered(computer, is_done) => self.registered(&computer, is_done),
            Event::Saved(id, end) => self.saved(id, end),
            Event::Tick => {}
        }
    }

    // The cards

    /// The request of this card. With `is_new` one that nobody knows yet is taken in.
    fn meets(&mut self, served: &Served, is_new: bool) -> Option<usize> {
        let card = card::read(&served.card, served.vault.as_deref())?;
        let is_here = |its: &Attempt| its.computer == served.computer;
        // The vault's id of the request goes before the card's: a request that was approved once stays approved, whatever card
        // asks for it.
        let request = card.asked.as_ref().map(|asked| &asked.request);
        let same = self.attempts.iter().position(|its| {
            let known = its.asked.as_ref().map(|asked| &asked.request);
            is_here(its) && request.is_some() && known == request
        });
        // The newest one: an approved request can stand beside a later one under the same id.
        let under_its_id = |its: &Attempt| is_here(its) && its.card == card.id;
        let Some(place) = same.or_else(|| self.attempts.iter().rposition(under_its_id)) else {
            return is_new.then(|| self.takes_in(&served.computer, card));
        };
        let its = &mut self.attempts[place];
        let is_known = match &card.asked {
            Some(asked) => its.is_asked_by(asked),
            // The word about an ended card can come without its statement.
            None => card.state != State::Pending || its.asked.is_none(),
        };
        if is_known || same.is_some() && its.is_signed() {
            // What was approved stays what it was, also when the same request comes with other words.
            its.card = card.id;
            self.stands(place, card.state);
            return Some(place);
        }
        // Another statement is another request. What was begun for the old one ends, unless it's approved already: then both
        // stand side by side.
        if its.is_signed() {
            return is_new.then(|| self.takes_in(&served.computer, card));
        }
        self.stop_android(place);
        let old = self.attempts.remove(place);
        let new = self.takes_in(&served.computer, card);
        if (self.open.as_ref()).is_some_and(|open| open.attempt == old.number) {
            self.open = None;
            self.opens(new);
        }
        Some(new)
    }

    fn takes_in(&mut self, computer: &str, card: Card) -> usize {
        let number = self.turn.number();
        let its = Attempt::new(number, computer, &card.id, card.asked, self.turn.now);
        self.attempts.push(its);
        let place = self.attempts.len() - 1;
        self.stands(place, card.state);
        place
    }

    /// The computer has said how the card stands.
    ///
    /// Once the request may have reached the vault, the card's end means nothing: the vault takes the card back as soon as it
    /// has the request.
    fn stands(&mut self, place: usize, state: State) {
        let its = &mut self.attempts[place];
        its.is_pending = state == State::Pending;
        let has_declined = its.no.out.is_some() || its.no.doubt;
        let end = match state {
            State::Pending => return,
            State::Answered { is_yes: false } if has_declined => End::Declined,
            State::Answered { .. } => End::AnsweredElsewhere,
            State::Withdrawn => End::Withdrawn,
            State::Expired => End::Expired,
            State::Other => End::NoLongerOpen,
        };
        its.is_answered_elsewhere |= end == End::AnsweredElsewhere;
        let ends = match &its.at {
            At::Asked | At::Passkey(..) | At::CannotLock | At::Approval(_) => true,
            At::Out(out) => out.has_never_left(),
            At::File(_) | At::Saved(_) | At::Over(_) => false,
        };
        if ends {
            self.goes_over(place, end);
        }
    }

    // The page

    fn opens(&mut self, place: usize) {
        let attempt = self.attempts[place].number;
        if (self.open.as_ref()).is_some_and(|open| open.attempt == attempt) {
            return;
        }
        self.is_closed();
        self.open = Some(Open {
            attempt,
            page: PageId(self.turn.number()),
            asks_to_leave: false,
            buttons: None,
            since: self.now(),
        });
    }

    fn is_closed(&mut self) {
        let Some(open) = self.open.take() else {
            return;
        };
        let is_it = |its: &Attempt| its.number == open.attempt;
        if let Some(place) = self.attempts.iter().position(is_it) {
            self.leaves_the_screen(place);
        }
    }

    /// Android's pages belong to the page below them. The one for saving stays: it may be writing.
    fn leaves_the_screen(&mut self, place: usize) {
        self.stop_android(place);
        if let At::Out(out) = &mut self.attempts[place].at {
            out.is_wanted = false;
        }
    }

    fn is_open(&self, place: usize) -> bool {
        (self.open.as_ref()).is_some_and(|open| open.attempt == self.attempts[place].number)
    }

    /// What is on the page decides what a touch does, so nothing can be tapped that isn't offered.
    fn tap(&mut self, id: PageId, touch: Touch) {
        let Some(page) = self.page().filter(|page| page.id == id) else {
            return;
        };
        let number = self.open.as_ref().map(|open| open.attempt);
        let Some(place) = (self.attempts.iter()).position(|its| Some(its.number) == number) else {
            return;
        };
        if self.now() < page.works_from {
            return;
        }
        if page.asks_to_leave {
            match touch {
                Touch::Leave => self.leaves(place),
                Touch::Stay | Touch::Close => self.asks_to_leave(false),
                _ => {}
            }
            return;
        }
        match touch {
            Touch::Make if page.stage == Stage::Asked && page.make == Make::Works => {
                self.asks_android(place, Step::Look);
            }
            Touch::AnotherManager
                if page.stage == Stage::CannotLock && page.make == Make::Works =>
            {
                // Whoever looks for one now would find the one that can't.
                self.asks_android(place, Step::New);
            }
            Touch::Decline if page.declines => self.declines(place),
            Touch::TryAgain if matches!(page.stage, Stage::Again | Stage::NeedsPasskey) => {
                self.tries_again(place);
            }
            Touch::Save => self.saves(place),
            Touch::Close => self.closes(place, &page),
            _ => {}
        }
    }

    fn asks_to_leave(&mut self, asks: bool) {
        if let Some(open) = &mut self.open {
            open.asks_to_leave = asks;
        }
    }

    fn closes(&mut self, place: usize, page: &Page) {
        match page.stage {
            // Android's dialog lies over the page, and may be writing.
            Stage::Saving { .. } => {}
            Stage::Sealing | Stage::Again | Stage::NeedsPasskey | Stage::Unsaved { .. } => {
                self.asks_to_leave(true);
            }
            // Closing a page never answers anything. Whoever can't lock a file here may set up another password manager and
            // come back.
            _ => {
                self.stop_android(place);
                self.open = None;
            }
        }
    }

    /// The file is given up, and so is the request for it.
    fn leaves(&mut self, place: usize) {
        self.asks_to_leave(false);
        if self.attempts[place].has_something_to_lose() {
            self.goes_over(place, End::Left);
        }
        self.open = None;
    }

    // The passkey

    /// Asks for a passkey, if everything else is there. Otherwise there would be a passkey for nothing.
    fn asks_android(&mut self, place: usize, step: Step) {
        let its = &self.attempts[place];
        let signs = self.computers.get(&its.computer);
        let asked =
            (its.asked.as_ref()).and_then(|asked| asked.statement.as_ref().zip(its.facts()));
        let may = its.no_make(signs, self.has_passkeys, self.now()).is_none();
        let Some((statement, facts)) = asked.filter(|_| may) else {
            // The page says why.
            let its = &mut self.attempts[place];
            its.at = its.without_a_passkey();
            return;
        };
        let input = statement.input;
        let which = match &step {
            Step::Look => Which::AnyHere,
            Step::New => Which::New {
                shown_as: facts.passkey(),
            },
            Step::Once(credential) => Which::This {
                credential: credential.clone(),
                only_here: true,
            },
        };
        let id = PasskeyId(self.turn.number());
        let its = &mut self.attempts[place];
        if matches!(step, Step::New) {
            its.asked_for_new.push(id);
        }
        its.line = None;
        its.at = At::Passkey(id, step);
        self.turn
            .act(Action::AskPasskey(AskPasskey { id, which, input }));
    }

    fn passkey(&mut self, id: PasskeyId, end: PasskeyEnd) {
        if matches!(end, PasskeyEnd::NotOnThisPhone) {
            self.has_passkeys = false;
        }
        // Android can fail after the password manager has made one, and nothing tells the two apart.
        let may_be_there = matches!(end, PasskeyEnd::Passkey { .. } | PasskeyEnd::Failed);
        for its in &mut self.attempts {
            // Also when nobody waits for it any more: it's in the password manager now.
            its.may_have_made |= may_be_there && its.asked_for_new.contains(&id);
        }
        let is_opening = |its: &Attempt| matches!(&its.at, At::Out(out) if out.opening == Some(id));
        if let Some(place) = self.attempts.iter().position(is_opening) {
            return self.gave_for_the_file(place, end);
        }
        let is_it = |its: &Attempt| matches!(its.at, At::Passkey(asked, _) if asked == id);
        let Some(place) = self.attempts.iter().position(is_it) else {
            return;
        };
        let its = &mut self.attempts[place];
        let without = its.without_a_passkey();
        let At::Passkey(_, step) = std::mem::replace(&mut its.at, without) else {
            return;
        };
        match (end, step) {
            (PasskeyEnd::Passkey { credential, gave }, step) => {
                let is_the_same = match &step {
                    Step::Once(asked) => *asked == credential,
                    _ => true,
                };
                match (gave.checked(), step) {
                    (Gave::Value(value), _) if is_the_same => self.locks(place, credential, value),
                    // A new one often says only that it can. Then exactly this one is asked for the value.
                    (Gave::Nothing, Step::New) => {
                        self.asks_android(place, Step::Once(credential));
                    }
                    _ => self.cannot_lock(place),
                }
            }
            (PasskeyEnd::NoneThere, Step::Look) => self.asks_android(place, Step::New),
            (PasskeyEnd::NoneThere, Step::Once(_)) => self.cannot_lock(place),
            // The card stays as it was.
            (PasskeyEnd::Cancelled | PasskeyEnd::NotOnThisPhone, _) => {}
            (PasskeyEnd::NoneThere | PasskeyEnd::Failed, _) => its.line = Some(Line::PasskeyFailed),
        }
    }

    fn cannot_lock(&mut self, place: usize) {
        let its = &mut self.attempts[place];
        its.cannot_lock = true;
        its.at = At::CannotLock;
    }

    /// The passkey has given its value. It's locked for the vault at once, and the person approves exactly that.
    fn locks(&mut self, place: usize, credential: Vec<u8>, value: LockingValue) {
        let now = self.now();
        let its = &self.attempts[place];
        let signs = self.computers.get(&its.computer);
        if its.no_make(signs, self.has_passkeys, now).is_some() {
            // The page says why, and the value goes away here.
            return;
        }
        let Some((asked, facts)) = its.asked.as_ref().zip(its.facts()) else {
            return;
        };
        let Some(statement) = &asked.statement else {
            return;
        };
        let Some(SigningHere::Ready { key, phone }) = signs.map(|signs| &signs.here) else {
            return;
        };
        let answer = match seal_answer(&statement.bytes, &credential, value.bytes()) {
            Ok(answer) => answer,
            Err(why) => {
                match why {
                    SealAnswerError::InvalidPrfOutput | SealAnswerError::InvalidCredentialId => {
                        self.cannot_lock(place);
                    }
                    _ => self.attempts[place].line = Some(Line::CouldNotLock),
                }
                return;
            }
        };
        // Two clocks never agree to the millisecond, and the vault takes no time from before its statement.
        let time = its
            .time_there(signs, now)
            .clamp(asked.issued, asked.expires - 1);
        let time = u64::try_from(time).unwrap_or_default();
        let Ok(bytes) = envelope_bytes(&statement.bytes, &answer, phone.as_str(), time) else {
            self.attempts[place].line = Some(Line::CouldNotLock);
            return;
        };
        let (key, computer) = (key.clone(), its.computer.clone());
        let id = SignId(self.turn.number());
        self.attempts[place].cannot_lock = false;
        self.attempts[place].at = At::Approval(Box::new(Approving {
            id,
            bytes: bytes.clone(),
            answer,
            value,
            key,
            until: self.turn.after(SIGNING),
        }));
        self.turn.act(Action::Sign(Sign {
            id,
            computer,
            facts,
            bytes,
        }));
    }

    /// Closes Android's page for this request, if one is open that isn't for saving. What the passkey has given goes with it.
    fn stop_android(&mut self, place: usize) {
        let its = &mut self.attempts[place];
        match &mut its.at {
            At::Passkey(id, _) => self.turn.act(Action::EndPasskey(*id)),
            At::Approval(approving) => self.turn.act(Action::EndSign(approving.id)),
            At::Out(out) => {
                if let Some(id) = out.opening.take() {
                    self.turn.act(Action::EndPasskey(id));
                }
                return;
            }
            _ => return,
        }
        its.at = its.without_a_passkey();
    }

    // The approval

    fn signs(&mut self, computer: String, signs: Signs) {
        for place in 0..self.attempts.len() {
            let its = &self.attempts[place];
            if its.computer == computer
                && let At::Approval(approving) = &its.at
                && !matches!(&signs.here, SigningHere::Ready { key, .. } if *key == approving.key)
            {
                self.stop_android(place);
                self.attempts[place].line = Some(Line::WrongSignature);
            }
        }
        self.computers.insert(computer, signs);
    }

    fn signed(&mut self, id: SignId, end: SignEnd) {
        let now = self.now();
        let is_it =
            |its: &Attempt| matches!(&its.at, At::Approval(approving) if approving.id == id);
        let Some(place) = self.attempts.iter().position(is_it) else {
            return;
        };
        let its = &mut self.attempts[place];
        let At::Approval(approving) = std::mem::replace(&mut its.at, At::Asked) else {
            return;
        };
        let signature = match end {
            SignEnd::Signature(signature) => signature,
            SignEnd::Cancelled => return its.line = Some(Line::NotApproved),
            SignEnd::NotPossible(why) => return its.line = Some(Line::NoCheck(why)),
            SignEnd::KeyGone => {
                its.line = Some(Line::NoCheck(NoCheck::KeyGone));
                // Another one is made and registered. Until that is said, there's none.
                if let Some(signs) = self.computers.get_mut(&its.computer) {
                    signs.here = SigningHere::Not(NotHere::Preparing);
                }
                return;
            }
        };
        if !approving.key.has_signed(&approving.bytes, &signature) {
            return its.line = Some(Line::WrongSignature);
        }
        let params = wire::params(&approving.bytes, &signature, &approving.answer);
        let mut out = Out::new(params, approving.answer.credential_id().to_vec(), now);
        out.value = Some(approving.value);
        out.is_wanted = true;
        its.at = At::Out(Box::new(out));
        // It's written down before anything of it leaves. Otherwise an app that ends now would ask for a second signature.
        self.keeps(place);
    }

    // The store

    fn keeps(&mut self, place: usize) {
        let now = self.turn.now.steady;
        let lasting = now.saturating_add(self.lasting_offset);
        let its = &mut self.attempts[place];
        let kept = its.to_keep(self.computers.get(&its.computer), now, lasting);
        let Some(kept) = kept else {
            return;
        };
        let id = KeepId(self.turn.number());
        let until = self.turn.after(STORING);
        // Only to be woken then.
        self.turn.has_come(until);
        its.keeps = Some((id, until));
        its.keeps_again = None;
        its.is_in_store = true;
        self.turn.act(Action::Keep(id, kept));
    }

    fn stored(&mut self, id: KeepId, is_written: bool) {
        let is_it = |its: &Attempt| its.keeps.is_some_and(|(keeps, _)| keeps == id);
        let Some(place) = self.attempts.iter().position(is_it) else {
            return;
        };
        let again = self.turn.after(STORE_AGAIN);
        let its = &mut self.attempts[place];
        its.keeps = None;
        match &mut its.at {
            At::Out(out) if !out.is_stored => {
                out.is_stored = is_written;
                if !is_written {
                    its.line = Some(Line::NotStored);
                }
            }
            _ if !is_written => its.keeps_again = Some(again),
            _ => {}
        }
    }

    // On the way to the vault

    fn connected(&mut self, computer: &str) {
        let now = self.now();
        for its in self
            .attempts
            .iter_mut()
            .filter(|its| its.computer == computer)
        {
            if let At::Out(out) = &mut its.at
                && out.file.is_none()
            {
                out.next = Some(now);
                out.tries = 0;
                if out.is_stored {
                    its.line = None;
                }
            }
        }
    }

    fn unpaired(&mut self, computer: &str) {
        self.computers.remove(computer);
        for place in (0..self.attempts.len()).rev() {
            if self.attempts[place].computer != computer {
                continue;
            }
            self.attempts[place].is_pending = false;
            if let At::File(_) = self.attempts[place].at {
                // It opens without the computer.
                continue;
            }
            if self.is_open(place) {
                self.open = None;
            }
            self.stop_android(place);
            if self.attempts[place].has_something_to_lose() {
                self.goes_over(place, End::Left);
            } else if !self.attempts[place].is_in_store {
                self.attempts.remove(place);
            }
        }
    }

    fn sends(&mut self, place: usize) {
        let now = self.now();
        let id = SendId(self.turn.number());
        let its = &mut self.attempts[place];
        let stops = its.stops_at(self.computers.get(&its.computer));
        let At::Out(out) = &mut its.at else {
            return;
        };
        out.sent.push(id);
        out.out = Some((id, now.saturating_add(NO_END)));
        // Only to be woken then.
        self.turn.has_come(now.saturating_add(NO_END));
        out.next = None;
        self.turn.act(Action::Send {
            id,
            call: wire::seal(&its.computer, &out.params),
            until: now.saturating_add(SEND).min(stops),
        });
    }

    fn tries_again(&mut self, place: usize) {
        let now = self.now();
        let its = &mut self.attempts[place];
        its.line = None;
        let At::Out(out) = &mut its.at else {
            return;
        };
        out.is_wanted = true;
        out.tries = 0;
        out.next = Some(now);
        let (is_stored, has_file) = (out.is_stored, out.file.is_some());
        if !is_stored {
            self.keeps(place);
        } else if has_file {
            self.asks_for_the_file(place);
        }
    }

    fn sent(&mut self, id: SendId, end: SendEnd) {
        if let Some(place) = (self.attempts.iter()).position(|its| its.no.sent.contains(&id)) {
            return self.no_was_sent(place, id, end);
        }
        let is_it = |its: &Attempt| matches!(&its.at, At::Out(out) if out.sent.contains(&id));
        let Some(place) = self.attempts.iter().position(is_it) else {
            return;
        };
        let At::Out(out) = &mut self.attempts[place].at else {
            return;
        };
        if out.file.is_some() {
            return;
        }
        let was_out = out.out.take_if(|(its, _)| *its == id).is_some();
        match end {
            // One that had no end in time may turn out not to have left. Then the doubt stays, which costs nothing.
            SendEnd::NotSent if was_out => self.waits(place),
            SendEnd::NotStored if was_out => self.was_not_stored(place),
            SendEnd::NotSent | SendEnd::NotStored => {}
            SendEnd::NotKnown => self.is_lost(place, was_out),
            SendEnd::Refused(code, reasons) => {
                let refusal = Refusal {
                    code: code.as_str().into(),
                    remedy: None,
                };
                self.refused(place, refusal, reasons, was_out);
            }
            SendEnd::Replied(body) => match wire::read_reply(&body.0) {
                Reply::File { file, name, key } => self.gets(place, file, name, &key),
                Reply::Refused(refusal, reasons) => self.refused(place, refusal, reasons, was_out),
                Reply::Unreadable => self.goes_over(place, End::WrongFile),
            },
        }
    }

    /// It went out as written down, and only now it's known that it wasn't.
    fn was_not_stored(&mut self, place: usize) {
        let its = &mut self.attempts[place];
        let At::Out(out) = &mut its.at else {
            return;
        };
        if !out.has_never_left() {
            // The page would say that nothing was sent, and an earlier sending was.
            return self.waits(place);
        }
        out.is_stored = false;
        out.next = None;
        its.line = Some(Line::NotStored);
    }

    fn is_lost(&mut self, place: usize, was_out: bool) {
        if let At::Out(out) = &mut self.attempts[place].at {
            out.doubt = true;
        }
        if was_out {
            self.waits(place);
        }
    }

    /// The same bytes go again after a pause, and after the last one when the person says so.
    fn waits(&mut self, place: usize) {
        let now = self.now();
        let its = &mut self.attempts[place];
        let At::Out(out) = &mut its.at else {
            return;
        };
        out.next = PAUSES
            .get(out.tries)
            .map(|pause| now.saturating_add(*pause));
        out.tries += 1;
        if out.next.is_none() {
            its.line = Some(Line::NoFileYet(out.said.clone()));
        }
    }

    fn rests(&mut self, place: usize) {
        let its = &mut self.attempts[place];
        if let At::Out(out) = &mut its.at {
            out.next = None;
            its.line = Some(Line::NoFileYet(out.said.clone()));
        }
    }

    fn refused(
        &mut self,
        place: usize,
        refusal: Refusal,
        reasons: Option<phone_causes::Reasons>,
        was_out: bool,
    ) {
        let its = &mut self.attempts[place];
        let At::Out(out) = &mut its.at else {
            return;
        };
        let said = out.said.replace(refusal.clone());
        let prior_reasons = std::mem::replace(&mut out.said_reasons, reasons);
        match refusal.code.means() {
            Means::IsBeingMade | Means::Lost => self.is_lost(place, was_out),
            // Of an earlier sending. The later one says how it stands.
            _ if !was_out && refusal.code.means() != Means::Failed => {}
            Means::NotNow => self.waits(place),
            Means::Register if !out.registered => {
                out.registered = true;
                let computer = its.computer.clone();
                let is_under_way = self.registers_at(&computer);
                if let At::Out(out) = &mut self.attempts[place].at {
                    out.registers = Some(self.turn.after(REGISTERING));
                }
                if !is_under_way {
                    self.turn.act(Action::Register(computer));
                }
            }
            Means::Register | Means::AtTheDoor if out.doubt => self.rests(place),
            Means::Failed => {
                // The vault says that it had the request and has made nothing.
                out.doubt = false;
                let reasons = out.said_reasons.take();
                self.goes_over(place, End::Refused(refusal));
                self.attempts[place].end_reasons = reasons;
            }
            Means::Register | Means::AtTheDoor | Means::Over => {
                let is_unknown = refusal.code == Code::RequestUnknown;
                let (end, reasons) = match said {
                    _ if is_unknown && !out.doubt && its.is_answered_elsewhere => {
                        (End::AnsweredElsewhere, None)
                    }
                    // It had taken the request and failed. Now it only says that the request is over.
                    Some(said) if is_unknown && !out.doubt && said.code == Code::StoreError => {
                        (End::Refused(said), prior_reasons)
                    }
                    _ => (End::Refused(refusal), out.said_reasons.take()),
                };
                self.goes_over(place, end);
                self.attempts[place].end_reasons = reasons;
            }
        }
    }

    fn registers_at(&self, computer: &str) -> bool {
        let mut there = self.attempts.iter().filter(|its| its.computer == computer);
        there.any(|its| matches!(&its.at, At::Out(out) if out.registers.is_some()))
    }

    fn registered(&mut self, computer: &str, is_done: bool) {
        let now = self.now();
        for place in 0..self.attempts.len() {
            let its = &mut self.attempts[place];
            if its.computer == computer
                && let At::Out(out) = &mut its.at
                && out.registers.take().is_some()
            {
                match is_done {
                    true => out.next = Some(now),
                    false => self.rests(place),
                }
            }
        }
    }

    // The file

    fn gets(&mut self, place: usize, file: LockedFile, name: String, key: &str) {
        let until = self.turn.after(UNSAVED);
        let its = &mut self.attempts[place];
        let (At::Out(out), Some(asked)) = (&mut its.at, &its.asked) else {
            return;
        };
        let input = asked.statement.as_ref().map(|statement| &statement.input);
        // A line that couldn't be read whole doesn't bring the key's id. Such a request isn't sent, so there's always one here.
        let is_it = key == asked.key && file.is_for(&out.credential, input, &asked.key);
        if !is_it {
            return self.goes_over(place, End::WrongFile);
        }
        let name = wire::file_name(name, &asked.key);
        out.file = Some((file, name));
        out.file_until = until;
        (out.out, out.next, out.registers) = (None, None, None);
        its.line = None;
        if let Some(value) = out.value.take() {
            return self.opens_the_file(place, &value);
        }
        let is_wanted = out.is_wanted;
        self.keeps(place);
        if is_wanted && self.is_open(place) {
            self.asks_for_the_file(place);
        }
    }

    /// Only a restart has made this necessary: what the passkey gave was never written down.
    fn asks_for_the_file(&mut self, place: usize) {
        let id = PasskeyId(self.turn.number());
        let its = &mut self.attempts[place];
        let At::Out(out) = &mut its.at else {
            return;
        };
        let file = out.file.as_ref().and_then(|(file, _)| file.read());
        let Some(file) = file else {
            return;
        };
        if !self.has_passkeys {
            its.line = Some(Line::PasskeyFailed);
            return;
        }
        out.opening = Some(id);
        out.next = None;
        self.turn.act(Action::AskPasskey(AskPasskey {
            id,
            which: Which::This {
                credential: out.credential.clone(),
                only_here: true,
            },
            input: *file.prf_input(),
        }));
    }

    fn gave_for_the_file(&mut self, place: usize, end: PasskeyEnd) {
        let its = &mut self.attempts[place];
        let At::Out(out) = &mut its.at else {
            return;
        };
        out.opening = None;
        match end {
            PasskeyEnd::Passkey { credential, gave } if credential == out.credential => {
                if let Gave::Value(value) = gave.checked() {
                    return self.opens_the_file(place, &value);
                }
            }
            PasskeyEnd::Cancelled => return,
            _ => {}
        }
        its.line = Some(Line::PasskeyFailed);
    }

    /// This phone opens the file before it offers it. After that, the key in it and what the passkey gave are both gone.
    fn opens_the_file(&mut self, place: usize, value: &LockingValue) {
        let its = &mut self.attempts[place];
        let (At::Out(out), Some(asked)) = (&mut its.at, &its.asked) else {
            return;
        };
        let Some((file, name)) = out.file.take() else {
            return;
        };
        if !file.opens(value, &asked.key) {
            return self.goes_over(place, End::WrongFile);
        }
        its.line = None;
        its.at = At::File(Box::new(Unsaved {
            file,
            name,
            credential: std::mem::take(&mut out.credential),
            saving: None,
            was_closed: false,
            until: out.file_until,
        }));
        self.keeps(place);
    }

    fn saves(&mut self, place: usize) {
        let id = SaveId(self.turn.number());
        let At::File(its) = &mut self.attempts[place].at else {
            return;
        };
        if its.saving.is_some() {
            return;
        }
        its.saving = Some(id);
        self.turn.act(Action::Save {
            id,
            name: its.name.clone(),
            file: its.file.clone(),
        });
    }

    fn saved(&mut self, id: SaveId, end: SaveEnd) {
        let is_it = |its: &Attempt| matches!(&its.at, At::File(file) if file.saving == Some(id));
        let Some(place) = self.attempts.iter().position(is_it) else {
            return;
        };
        let its = &mut self.attempts[place];
        let At::File(file) = &mut its.at else {
            return;
        };
        if end == SaveEnd::Written {
            its.at = At::Saved(std::mem::take(&mut file.name));
            self.keeps(place);
        } else {
            file.saving = None;
            file.was_closed = true;
        }
    }

    // The no

    fn declines(&mut self, place: usize) {
        let id = SendId(self.turn.number());
        let (until, waits) = (self.turn.after(SEND), self.turn.after(NO_END));
        let its = &mut self.attempts[place];
        its.line = None;
        its.no.sent.push(id);
        its.no.out = Some((id, waits));
        let call = wire::decline(&its.computer, &its.card);
        self.turn.act(Action::Send { id, call, until });
    }

    fn no_was_sent(&mut self, place: usize, id: SendId, end: SendEnd) {
        let its = &mut self.attempts[place];
        let was_out = its.no.out.take_if(|(its, _)| *its == id).is_some();
        let no = match end {
            SendEnd::Replied(body) => wire::read_no(&body.0),
            SendEnd::Refused(code, _) => wire::no_refused(&code),
            SendEnd::NotSent | SendEnd::NotStored => No::Refused,
            SendEnd::NotKnown => No::NotKnown,
        };
        match no {
            No::Taken => self.goes_over(place, End::Declined),
            No::WasOver(state) => {
                its.no.doubt = true;
                self.stands(place, state);
            }
            No::NotThere => self.goes_over(place, End::NoLongerOpen),
            No::Refused | No::NotKnown => {
                its.no.doubt |= no == No::NotKnown;
                if was_out {
                    its.line = Some(Line::NotDeclined);
                }
            }
        }
    }

    // What the time does

    /// Nothing more comes of it. Its secrets, its bytes and its file go away here, and only that it was approved stays.
    fn goes_over(&mut self, place: usize, end: End) {
        self.stop_android(place);
        let its = &mut self.attempts[place];
        let was_signed = its.is_signed();
        its.was_in_doubt |= matches!(&its.at, At::Out(out) if out.doubt);
        its.line = None;
        its.no.out = None;
        its.end_reasons = None;
        its.at = At::Over(end);
        if was_signed {
            self.keeps(place);
        }
        if self.is_open(place) {
            self.asks_to_leave(false);
        }
    }

    /// Android's pages close with the time of their request.
    fn end_late_pages(&mut self) {
        for place in 0..self.attempts.len() {
            let its = &self.attempts[place];
            let ends = its.ends_at(self.computers.get(&its.computer));
            let until = match &its.at {
                At::Passkey(..) => ends,
                At::Approval(approving) => ends.min(approving.until),
                _ => continue,
            };
            if !self.turn.has_come(until) {
                continue;
            }
            let was_slow = matches!(its.at, At::Approval(_)) && self.now() < ends;
            self.stop_android(place);
            if was_slow {
                self.attempts[place].line = Some(Line::NotApproved);
            }
        }
    }

    fn settle(&mut self) {
        self.end_late_pages();
        for place in 0..self.attempts.len() {
            self.waits_no_longer(place);
            self.goes_on(place);
            self.writes_again(place);
        }
        self.forgets();
        self.notes_the_buttons();
    }

    /// The guards: what has no end in time counts as lost.
    fn waits_no_longer(&mut self, place: usize) {
        let its = &mut self.attempts[place];
        if let Some((_, until)) = its.no.out
            && self.turn.is_overdue(until)
        {
            its.no.out = None;
            its.no.doubt = true;
            its.line = Some(Line::NotDeclined);
        }
        if let Some((id, until)) = its.keeps
            && self.turn.is_overdue(until)
        {
            self.stored(id, false);
        }
        if let At::Out(out) = &mut self.attempts[place].at {
            if out
                .registers
                .is_some_and(|until| self.turn.is_overdue(until))
            {
                out.registers = None;
                out.next = Some(self.turn.now.steady);
            }
            if out
                .out
                .is_some_and(|(_, until)| self.turn.is_overdue(until))
            {
                out.out = None;
                self.is_lost(place, true);
            }
        }
    }

    fn goes_on(&mut self, place: usize) {
        let its = &self.attempts[place];
        let signs = self.computers.get(&its.computer);
        match &its.at {
            At::Asked | At::CannotLock => {
                // Only to be woken then: the page says that the time is over.
                self.turn.has_come(its.ends_at(signs));
            }
            At::File(file) if file.saving.is_none() && self.turn.has_come(file.until) => {
                self.goes_over(place, End::Left);
            }
            At::Out(out) if out.file.is_some() => {
                if out.opening.is_none() && self.turn.has_come(out.file_until) {
                    self.goes_over(place, End::Left);
                }
            }
            At::Out(out) => {
                let stops = its.stops_at(signs);
                if out.out.is_some() {
                    // Its end counts, also when the time is over meanwhile.
                } else if self.turn.has_come(stops) {
                    self.goes_over(place, End::NoAnswer);
                } else if out.is_stored
                    && out.registers.is_none()
                    && out.next.is_some_and(|next| self.turn.has_come(next))
                {
                    self.sends(place);
                }
            }
            _ => {}
        }
    }

    fn writes_again(&mut self, place: usize) {
        let again = self.attempts[place].keeps_again;
        if again.is_some_and(|again| self.turn.has_come(again)) {
            self.keeps(place);
        }
    }

    fn forgets(&mut self) {
        for place in (0..self.attempts.len()).rev() {
            let its = &self.attempts[place];
            let is_needed = self.is_open(place)
                || its.is_with_android()
                || its.has_something_to_lose()
                || its.no.out.is_some();
            if is_needed || !self.turn.has_come(its.is_forgotten_at()) {
                continue;
            }
            let its = self.attempts.remove(place);
            if let Some(asked) = its.asked.filter(|_| its.is_in_store) {
                self.turn.act(Action::Forget {
                    computer: its.computer,
                    request: asked.request,
                });
            }
        }
    }

    /// When something else can be tapped than before, the wait for new buttons begins again.
    fn notes_the_buttons(&mut self) {
        let Some(page) = self.page() else {
            self.open = None;
            return;
        };
        let now = self.now();
        let buttons = Buttons {
            stage: discriminant(&page.stage),
            makes: page.make == Make::Works,
            declines: page.declines,
            asks_to_leave: page.asks_to_leave,
        };
        if let Some(open) = &mut self.open
            && open.buttons.as_ref() != Some(&buttons)
        {
            open.buttons = Some(buttons);
            open.since = now;
        }
    }
}
