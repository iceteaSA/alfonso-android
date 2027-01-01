//! The calls that need a signature of the approval key: the answers, and the setting up of the key.
//!
//! Each goes the same way: the library asks the account what has to be signed, asks for the signature, and sends it. **Until
//! the signature is handed over, everything can be taken back, and nothing has happened. From then on nothing can.** So the
//! signature goes through here, too, and not around.

use cortexkit_fed_client::approvals::{
    Answer, ApprovalError, Card, CardNow, Outcome, P256PublicKey, PhoneRegistration, SignerError,
};
use cortexkit_fed_client::renewal::TerminalReason;
use remove_computer::{Keyed, Lock, Refusal};

use crate::account_removal::Correlation;
use crate::cards;
use crate::events::{Action, CallId, Millis, NoKey, PromptFor, ToAnswer};
use crate::facts::{CardId, Ended, How, Key, Line, SetUpLine, Step};
use crate::failures::{self, Failure};
use crate::limits::SENDING;
use crate::machine::{End, Held, Known, Unsure};
use crate::private::Private;
use crate::turn::Turn;

/// How far a call is.
#[derive(Debug, PartialEq)]
pub(crate) enum Phase {
    /// The library asks the account what has to be signed.
    Preparing,
    /// Android's prompt is open.
    Prompt,
    /// No signature comes any more. The library is about to say how that ends.
    Late,
    /// The signature was handed over. An end that isn't there by then doesn't come.
    Signed { until: Millis },
}

impl Phase {
    fn is_signed(&self) -> bool {
        matches!(self, Self::Signed { .. })
    }

    /// How far an answer in this phase is, for the page.
    pub fn step(&self) -> Step {
        match self {
            Self::Preparing | Self::Late => Step::Preparing,
            Self::Prompt => Step::Asking,
            Self::Signed { .. } => Step::Sending,
        }
    }

    /// Drops the call, which nobody has signed for.
    fn drop_call(&self, call: CallId, turn: &mut Turn) {
        if *self == Self::Prompt {
            turn.act(Action::ClosePrompt(call));
        }
        turn.act(Action::Abandon(call));
    }
}

/// An answer without an end. It can outlive its page.
pub(crate) struct Call {
    pub number: CallId,
    pub id: CardId,
    /// The card that was on the screen.
    pub card: Card,
    pub answer: Answer,
    pub phase: Phase,
}

/// The setting up of the key.
pub(crate) struct SetUp {
    number: CallId,
    /// The key, once Android has made it.
    key: Option<P256PublicKey>,
    /// Whether a devices page needs this call, and whether it is the page of a card.
    is_on_page: Option<bool>,
    removal: Option<Correlation>,
    phase: Phase,
}

impl SetUp {
    pub fn removal_waiting_for(&self, call: CallId) -> Option<Correlation> {
        self.removal.filter(|_| self.number == call)
    }

    fn tells_removal(&self, keyed: Keyed, turn: &mut Turn) {
        if let Some(removal) = self.removal {
            turn.act(Action::RemovalKeyed(removal, keyed));
        }
    }
}

impl Known {
    // ---- Answering ----

    /// Sends an answer. The one place from which one goes out, and only a tap on the no and the button below a right code come
    /// here.
    pub fn answer(&mut self, answer: Answer, turn: &mut Turn) {
        // One card has at most one, and that one can't be here: its page would stand still. This is about another card, or the
        // key. Two of them would open two prompts.
        let has_unsigned = (self.calls.iter().map(|call| &call.phase))
            .chain(self.set_up.iter().map(|set_up| &set_up.phase))
            .any(|phase| !phase.is_signed());
        let (Some(open), Some(registration), Key::Ready, false) =
            (&mut self.open, &self.registration, self.key, has_unsigned)
        else {
            return;
        };
        open.line = None;
        let number = CallId(turn.number());
        turn.act(Action::Answer(Box::new(ToAnswer {
            call: number,
            registration: registration.clone(),
            card: Private(open.card.clone()),
            answer,
        })));
        self.calls.push(Call {
            number,
            id: open.id.clone(),
            card: open.card.clone(),
            answer,
            phase: Phase::Preparing,
        });
    }

    /// Takes back an answer to this card that nobody has signed yet.
    pub fn withdraw(&mut self, id: &CardId, turn: &mut Turn) {
        self.calls.retain(|call| {
            let stays = call.id != *id || call.phase.is_signed();
            if !stays {
                call.phase.drop_call(call.number, turn);
            }
            stays
        });
    }

    // ---- The signature ----

    fn call(&mut self, number: CallId) -> Option<(&mut Phase, PromptFor)> {
        let answer = (self.calls.iter_mut())
            .find(|call| call.number == number)
            .map(|call| (&mut call.phase, cards::prompt(&call.card, call.answer)));
        let set_up = self
            .set_up
            .as_mut()
            .filter(|set_up| set_up.number == number && set_up.key.is_some());
        answer.or(set_up.map(|set_up| (&mut set_up.phase, PromptFor::SetUp)))
    }

    pub fn asked_to_sign(&mut self, number: CallId, is_front: bool, turn: &mut Turn) {
        let Some((phase, what)) = self.call(number) else {
            return;
        };
        if *phase != Phase::Preparing {
            return;
        }
        if is_front {
            *phase = Phase::Prompt;
            turn.act(Action::OpenPrompt(number, what));
        } else {
            // The person has left the app meanwhile. A prompt would come up over something else, or not at all.
            *phase = Phase::Late;
            let end = Err(SignerError::Cancelled);
            turn.act(Action::GiveSignature(number, Private(end)));
        }
    }

    pub fn signing_over(&mut self, number: CallId, turn: &mut Turn) {
        let Some((phase, _)) = self.call(number) else {
            return;
        };
        match phase {
            Phase::Prompt => {
                turn.act(Action::ClosePrompt(number));
                *phase = Phase::Late;
            }
            Phase::Preparing => *phase = Phase::Late,
            Phase::Late | Phase::Signed { .. } => {}
        }
    }

    pub fn signed(&mut self, number: CallId, end: Result<Vec<u8>, SignerError>, turn: &mut Turn) {
        let until = turn.after(SENDING);
        // A signature for a call that was taken back, or whose challenge is over, ends here.
        let Some((phase @ Phase::Prompt, _)) = self.call(number) else {
            return;
        };
        *phase = if end.is_ok() {
            Phase::Signed { until }
        } else {
            Phase::Late
        };
        turn.act(Action::GiveSignature(number, Private(end)));
    }

    /// Gives up the signed calls whose end doesn't come.
    pub fn end_overdue_calls(&mut self, turn: &mut Turn) {
        let mut is_overdue = |phase: &Phase| match phase {
            Phase::Signed { until } => turn.is_overdue(*until),
            _ => false,
        };
        let (overdue, rest) = std::mem::take(&mut self.calls)
            .into_iter()
            .partition(|call| is_overdue(&call.phase));
        self.calls = rest;
        if let Some(set_up) = self.set_up.take_if(|set_up| is_overdue(&set_up.phase)) {
            self.set_up_line = Some(SetUpLine::MayNotHaveFinished);
            set_up.tells_removal(Keyed::Unreached, turn);
        }
        let overdue: Vec<Call> = overdue;
        for call in overdue {
            self.is_unsure(&call, Unsure::MayHaveArrived, turn);
            self.settle(&call, turn);
            self.reads.want(true);
        }
    }

    // ---- The end of an answer ----

    pub fn answered(
        &mut self,
        number: CallId,
        end: Result<Outcome, ApprovalError>,
        turn: &mut Turn,
    ) {
        // The first end counts. One that comes again finds nothing.
        let Some(place) = self.calls.iter().position(|call| call.number == number) else {
            return;
        };
        let call = self.calls.remove(place);
        if call.phase == Phase::Prompt {
            turn.act(Action::ClosePrompt(number));
        }
        let was_unsigned = matches!(
            end,
            Err(ApprovalError::Signer(_) | ApprovalError::WrongSignature)
        );
        if !was_unsigned {
            self.reads.want(true);
        }
        match end {
            Ok(Outcome::DeviceDecided(view)) => {
                self.is_decided(&call, &view.state, &view.state_version, turn);
            }
            Ok(Outcome::RemovalDecided(view)) => {
                self.is_decided(&call, &view.state, &view.state_version, turn);
            }
            Ok(Outcome::LinkStopped(view)) => {
                self.is_decided(&call, &view.state, &view.state_version, turn);
            }
            Ok(Outcome::Changed { now }) => match now {
                CardNow::NotWaiting { state } => {
                    let how = self.how_it_ended(&call, state.as_deref());
                    self.has_ended(&call, Ended::Before(how), 0, turn);
                }
                CardNow::Waiting(card) => {
                    // The same card comes when only the time for the signature was over.
                    let line = Line::TookTooLong;
                    self.still_waits(&call, *card, line, turn);
                }
                CardNow::Unknown(error) => {
                    self.is_unsure(&call, Unsure::TookTooLong, turn);
                    self.account_said(&error, turn);
                }
            },
            Ok(Outcome::Unconfirmed { now, cause }) => {
                let is_stored = matches!(&cause, ApprovalError::Refused(refusal) if refusal.code == "removal_conflict");
                match now {
                    CardNow::NotWaiting { state } => {
                        let how = self.how_it_ended(&call, state.as_deref());
                        self.has_ended(&call, Ended::Over(how), 0, turn);
                    }
                    CardNow::Waiting(card) => {
                        let line = if is_stored {
                            Line::RemovalNotFinished
                        } else {
                            Line::NotArrived
                        };
                        self.still_waits(&call, *card, line, turn);
                    }
                    CardNow::Unknown(error) => {
                        let unsure = if is_stored {
                            Unsure::IsStored
                        } else {
                            Unsure::MayHaveArrived
                        };
                        self.is_unsure(&call, unsure, turn);
                        self.account_said(&error, turn);
                    }
                }
                self.account_said(&cause, turn);
            }
            Err(error) => {
                let line = self.failed(&error, turn);
                self.say(&call.id, line);
            }
        }
        self.settle(&call, turn);
    }

    /// The account has confirmed the answer.
    fn is_decided(&mut self, call: &Call, state: &str, version: &str, turn: &mut Turn) {
        match cards::how(cards::about(&call.card), state) {
            Some(how) => {
                let version = version.parse().unwrap_or(0);
                self.has_ended(call, Ended::ByThisPhone(how), version, turn);
            }
            // The library lets only an end through. If it ever doesn't, nothing is claimed.
            None => self.is_unsure(call, Unsure::MayHaveArrived, turn),
        }
    }

    fn how_it_ended(&self, call: &Call, state: Option<&str>) -> Option<How> {
        let about = cards::about(&call.card);
        state
            .and_then(|state| cards::how(about, state))
            .or_else(|| self.how(&call.id, about))
    }

    fn has_ended(&mut self, call: &Call, ended: Ended, version: u64, turn: &Turn) {
        self.held.retain(|held| held.id != call.id);
        self.ends.insert(
            call.id.clone(),
            End {
                as_of: turn.count,
                version: version.max(cards::version(&call.card)),
            },
        );
        if self.open.as_ref().is_some_and(|open| open.id == call.id) {
            self.end_page(ended);
        }
    }

    /// The card still waits, by a list that the library has read after the answer.
    fn still_waits(&mut self, call: &Call, card: Card, line: Line, turn: &mut Turn) {
        self.say(&call.id, Some(line));
        self.show_newest(&card, turn);
        self.hold(&call.id, card, None, turn);
    }

    /// Nobody knows how the card stands. Until a list has said it, it can't be answered again.
    fn is_unsure(&mut self, call: &Call, unsure: Unsure, turn: &Turn) {
        let held = self.held(&call.id).map(|held| held.card.clone());
        let card = held.unwrap_or_else(|| call.card.clone());
        self.hold(&call.id, card, Some((unsure, turn.count)), turn);
    }

    fn hold(&mut self, id: &CardId, card: Card, doubt: Option<(Unsure, u64)>, turn: &Turn) {
        let before = self.held(id).and_then(|held| held.was_read_for);
        self.held.retain(|held| held.id != *id);
        self.held.push(Held {
            id: id.clone(),
            card,
            as_of: turn.count,
            doubt,
            was_read_for: before,
        });
        self.sort();
    }

    /// Makes the page right that has stood still during the answer: the lists may have lost its card meanwhile.
    fn settle(&mut self, call: &Call, turn: &Turn) {
        let is_open = (self.open.as_ref())
            .is_some_and(|open| open.id == call.id && open.ended.is_none() && !open.is_unreadable);
        if is_open && self.held(&call.id).is_none() {
            self.is_gone(turn);
        }
    }

    fn say(&mut self, id: &CardId, line: Option<Line>) {
        if let Some(open) = &mut self.open
            && open.id == *id
            && line.is_some()
            // "It has changed" came while the page stood still, and it's what the person has to know first.
            && open.line != Some(Line::RequestChanged)
        {
            open.line = line;
        }
    }

    /// Takes in what an error says about the key and the account, and gives the sentence that is left.
    fn failed(&mut self, error: &ApprovalError, turn: &mut Turn) -> Option<Line> {
        match failures::read(error) {
            Failure::Cancelled => None,
            Failure::KeyLost => {
                self.key = Key::Elsewhere;
                None
            }
            Failure::NotRegistered => {
                self.registration = None;
                self.key = Key::ToSetUp;
                turn.act(Action::ForgetRegistration);
                Some(Line::SetUpFirst)
            }
            Failure::Renew => {
                self.reads.renew(turn);
                Some(Line::TookTooLong)
            }
            Failure::AccountEnded(reason) => {
                account_ended(reason, turn);
                None
            }
            Failure::Say(line) => Some(line),
        }
    }

    /// Takes in what the second error of an answer says about the token and the account. The page has its sentence already.
    fn account_said(&mut self, error: &ApprovalError, turn: &mut Turn) {
        match error {
            ApprovalError::RenewToken => self.reads.renew(turn),
            ApprovalError::Terminal(reason) => account_ended(reason.clone(), turn),
            _ => {}
        }
    }

    // ---- Setting up ----

    pub fn begin_set_up(&mut self, turn: &mut Turn) {
        let has_unsigned = self.calls.iter().any(|call| !call.phase.is_signed());
        // Never when the account knows another key: it would be refused, and there must be no way that looks like one.
        if self.key != Key::ToSetUp || self.set_up.is_some() || has_unsigned {
            return;
        }
        self.start_set_up(Some(self.open.is_some()), None, turn);
    }

    pub fn begin_removal_set_up(
        &mut self,
        correlation: Correlation,
        register_again: bool,
        turn: &mut Turn,
    ) {
        if let Some(set_up) = &mut self.set_up {
            set_up.removal = Some(correlation);
        } else if self.key == Key::Ready && !register_again {
            turn.act(Action::RemovalKeyed(correlation, Keyed::Made));
        } else if self.key == Key::Elsewhere
            || (self.registration.is_some() && self.key != Key::Ready)
        {
            turn.act(Action::RemovalKeyed(
                correlation,
                Keyed::Refused(Refusal::NoKey),
            ));
        } else if self.calls.iter().any(|call| !call.phase.is_signed()) {
            turn.act(Action::RemovalKeyed(correlation, Keyed::Stopped));
        } else {
            self.start_set_up(None, Some(correlation), turn);
        }
    }

    fn start_set_up(
        &mut self,
        is_on_page: Option<bool>,
        removal: Option<Correlation>,
        turn: &mut Turn,
    ) {
        let number = CallId(turn.number());
        self.set_up_line = None;
        // Android checks that a key it finds was made for this membership. Removal can reuse
        // a public key from an earlier setup or one that matches the active registration.
        let key = removal.and_then(|_| self.approval_public.clone());
        turn.act(match &key {
            Some(key) => Action::Register(number, key.clone()),
            None => Action::MakeKey(number),
        });
        self.set_up = Some(SetUp {
            number,
            key,
            is_on_page,
            removal,
            phase: Phase::Preparing,
        });
    }

    /// The page on which it was begun is left.
    pub fn leave_set_up(&mut self, is_page_of_a_card: bool, turn: &mut Turn) {
        self.set_up_line = None;
        if let Some(set_up) = &mut self.set_up
            && set_up
                .is_on_page
                .is_some_and(|is_on_page| is_on_page || !is_page_of_a_card)
        {
            set_up.is_on_page = None;
            self.drop_unobserved_set_up(turn);
        }
    }

    pub fn leave_removal_set_up(&mut self, correlation: Correlation, turn: &mut Turn) {
        if let Some(set_up) = &mut self.set_up
            && set_up.removal == Some(correlation)
        {
            set_up.removal = None;
            self.drop_unobserved_set_up(turn);
        }
    }

    fn drop_unobserved_set_up(&mut self, turn: &mut Turn) {
        if self
            .set_up
            .as_ref()
            .is_some_and(|set_up| set_up.removal.is_none() && set_up.is_on_page.is_none())
        {
            self.drop_unsigned_set_up(turn);
        }
    }

    pub fn drop_unsigned_set_up(&mut self, turn: &mut Turn) {
        // After the signature leaves the phone, keep a confirmed registration even if the page closes.
        if let Some(set_up) = self.set_up.take_if(|set_up| !set_up.phase.is_signed()) {
            set_up.phase.drop_call(set_up.number, turn);
        }
    }

    pub fn key_made(&mut self, number: CallId, end: Result<P256PublicKey, NoKey>, turn: &mut Turn) {
        let Some(set_up) = &mut self.set_up else {
            return;
        };
        if set_up.number != number || set_up.key.is_some() {
            return;
        }
        match end {
            Ok(key) => {
                self.approval_public = Some(key.clone());
                turn.act(Action::Register(number, key.clone()));
                set_up.key = Some(key);
            }
            Err(why) => {
                let set_up = self.set_up.take().unwrap();
                let keyed = match why {
                    NoKey::Stopped => Keyed::Stopped,
                    NoKey::NoScreenLock | NoKey::NoFinger | NoKey::NoSensor => {
                        Keyed::NoLock(Lock::ScreenLock)
                    }
                    NoKey::Failed => Keyed::Refused(Refusal::NoKey),
                };
                set_up.tells_removal(keyed, turn);
                match why {
                    NoKey::Stopped => {}
                    NoKey::NoScreenLock => self.key = Key::NoScreenLock,
                    NoKey::NoFinger => self.key = Key::NoFinger,
                    NoKey::NoSensor => self.key = Key::NoSensor,
                    NoKey::Failed => self.set_up_line = Some(SetUpLine::NoKey),
                }
            }
        }
    }

    pub fn registered(
        &mut self,
        number: CallId,
        end: Result<Box<PhoneRegistration>, ApprovalError>,
        turn: &mut Turn,
    ) {
        let is_it = |set_up: &mut SetUp| set_up.number == number;
        let Some(set_up) = self.set_up.take_if(is_it) else {
            return;
        };
        if set_up.phase == Phase::Prompt {
            turn.act(Action::ClosePrompt(number));
        }
        let is_ours = |registration: &PhoneRegistration| {
            registration.device_id == self.own_device
                && (set_up.key.as_ref())
                    .is_some_and(|key| key.to_hex() == registration.p256_pubkey_hex)
        };
        let keyed = match &end {
            Ok(registration) if is_ours(registration) => Keyed::Made,
            Ok(_) => Keyed::Refused(Refusal::NoKey),
            Err(error) => key_failure(error),
        };
        self.set_up_line = match end {
            Ok(registration) if is_ours(&registration) => {
                self.registration = Some((*registration).clone());
                self.key = Key::Ready;
                turn.act(Action::KeepRegistration(registration));
                None
            }
            Ok(_) | Err(ApprovalError::ChallengeMismatch | ApprovalError::AccountMismatch) => {
                Some(SetUpLine::Mismatch)
            }
            Err(ApprovalError::RegistrationUnconfirmed) => Some(SetUpLine::MayNotHaveFinished),
            // A retry can only register the same key; the service may already have it.
            Err(ApprovalError::Signer(SignerError::KeyLost)) => Some(SetUpLine::NoKey),
            Err(error) => match self.failed(&error, turn) {
                Some(Line::CouldNotSign) => Some(SetUpLine::NoKey),
                line => line.map(SetUpLine::Same),
            },
        };
        set_up.tells_removal(keyed, turn);
    }
}

fn key_failure(error: &ApprovalError) -> Keyed {
    match error {
        ApprovalError::Signer(SignerError::Cancelled) => Keyed::Stopped,
        ApprovalError::Signer(_)
        | ApprovalError::WrongSignature
        | ApprovalError::DeviceKey
        | ApprovalError::InvalidRegistration
        | ApprovalError::AccountMismatch => Keyed::Refused(Refusal::NoKey),
        ApprovalError::Refused(no) if no.code == "phone_action_key_conflict" => {
            Keyed::Refused(Refusal::NoKey)
        }
        ApprovalError::Refused(no) => Keyed::Refused(Refusal::of(no.status, no.code)),
        ApprovalError::Terminal(TerminalReason::DeviceRemoved) => {
            Keyed::Refused(Refusal::PhoneRemoved)
        }
        ApprovalError::TooLate => Keyed::Refused(Refusal::TooLate),
        ApprovalError::Transport
        | ApprovalError::RegistrationUnconfirmed
        | ApprovalError::InvalidReply => Keyed::Unreached,
        _ => Keyed::Refused(Refusal::Other),
    }
}

pub(crate) fn account_ended(reason: TerminalReason, turn: &mut Turn) {
    turn.act(Action::AccountEnded(reason));
}
