//! Pausing, resuming and uninstalling: from the tap to the word of the computer.

use std::sync::Arc;

use phone_merge::{ApprovalId, ComputerKey, Millis};
use serde_json::json;

use crate::{
    answer::read_done,
    automations::{Automations, Call, CallId, Now, Offers},
    held::{Held, Off, Resume, State},
    json::{Members, Unexpected},
    lane::Lane,
    limits,
    rows::{Action, AutomationKey, Offer, Question, QuestionId, Reaches, Refusal, Tapped},
    words::is_code,
};

/// How a change has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it with this code.
    Refused(&'a str, Option<&'a [u8]>),
    /// The computer wasn't there in time, and surely nothing was sent.
    NotSent,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// What became of a tap.
#[derive(Clone, Debug)]
pub(crate) struct Tap {
    call: CallId,
    action: Action,
    state: TapState,
    /// Only a list that was asked for later than this surely knows of the end.
    after: u64,
    /// When it ended, on the steady clock.
    ended: Millis,
    /// No list that was asked for after the end has come yet.
    needs_list: bool,
    /// Once the overview shows a pending restore review or no row, this press cannot resume the automation later.
    resume_blocked: bool,
    /// A watch can show the request and its end before the reply to Resume arrives.
    resume_seen: Option<Resume>,
    reasons: Option<phone_causes::Reasons>,
    approval: Option<ApprovalId>,
}

/// A pending automation or an internal card number is not evidence that Approvals received a request.
fn filed_request(detail: &[u8]) -> Option<ApprovalId> {
    let fields = serde_json::from_slice::<Members<'_>>(detail).ok()?;
    if !fields.is_true("card_filed") {
        return None;
    }
    let id = fields.id("elicitation_id")?;
    (!id.chars().any(|c| c.is_whitespace() || c.is_control())).then(|| ApprovalId::from(&*id))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TapState {
    Sending,
    /// The computer has said that it's done, and this counts until a list says the same or something newer.
    Said,
    /// The computer has said that it's done, and a list says the same. That list may still be an older one, from before two
    /// other changes, so for a while the answer holds against a frame that says something else.
    Shown,
    /// The answer is lost, and a list will say what became of it.
    Checking,
    NotKnown,
    NotReached,
    Refused(Refusal),
}

/// Where a list comes from.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Evidence {
    /// It was asked for with this number.
    AskedFor(u64),
    /// A watch has sent it. It may have left the computer before something that has arrived earlier.
    Told,
}

/// The question before something is uninstalled.
#[derive(Clone, Debug)]
pub(crate) struct Press {
    pub question: Question,
}

impl Tap {
    /// Only the direct answer identifies the card. The list supplies the current state,
    /// including cancellation, when a previously seen request disappears.
    fn superseded(&self) -> bool {
        self.action == Action::Resume
            && matches!(self.state, TapState::Refused(_))
            && match self.resume_seen {
                None => false,
                Some(Resume::Card) => self.approval.is_none(),
                Some(Resume::Key | Resume::Declined | Resume::Ended) => true,
            }
    }

    pub(crate) fn is_under_way(&self) -> bool {
        matches!(
            self.state,
            TapState::Sending | TapState::Said | TapState::Checking
        )
    }

    /// If only a newer list can say how it stands: after which number that has to be asked for, and when the tap ended.
    pub(crate) fn wants_list(&self) -> Option<(u64, Millis)> {
        self.needs_list.then_some((self.after, self.ended))
    }

    /// The state that its computer has said beside the list. `None` if the row says the same.
    pub(crate) fn says(&self, row: &Held) -> Option<State> {
        // An earlier answer cannot put back a removed row or turn one on while restore review is pending.
        if self.is_so(row)
            || row.state == State::Removed
            || (self.action == Action::Resume && row.restore.is_some())
        {
            return None;
        }
        matches!(self.state, TapState::Said | TapState::Shown).then_some(match self.action {
            Action::Pause => State::Disabled,
            Action::Resume => State::Enabled,
            Action::Uninstall => State::Removed,
        })
    }

    pub(crate) fn shown(&self) -> Option<Tapped> {
        let action = self.action;
        Some(match &self.state {
            TapState::Sending | TapState::Checking => Tapped::UnderWay(action),
            // The card says it.
            TapState::Said | TapState::Shown => return None,
            TapState::NotKnown => Tapped::NotKnown(action),
            TapState::NotReached => Tapped::NotReached(action),
            TapState::Refused(why) => Tapped::Refused(action, why.clone()),
        })
    }

    /// Whether the list shows what was wanted. What isn't there doesn't run, and there is nothing left to resume either.
    fn is_done(&self, row: Option<&Arc<Held>>) -> bool {
        row.is_none_or(|row| self.is_so(row))
    }

    fn is_so(&self, row: &Held) -> bool {
        match self.action {
            Action::Pause => row.state == State::Disabled,
            Action::Resume => matches!(row.state, State::Enabled | State::NeedsReconciling),
            Action::Uninstall => row.state == State::Removed,
        }
    }
}

pub(crate) fn refusal(code: &str) -> Refusal {
    match code {
        "managed_by_core" => Refusal::ManagedByCore,
        "persona_off" => Refusal::PersonaOff,
        "agent_retired" => Refusal::FonsoRetired,
        "flow_removed" => Refusal::Removed,
        "not_found" => Refusal::NotFound,
        "not_permitted" => Refusal::NotPermitted,
        "operator_carrier_required" => Refusal::NotConfirmed,
        _ => Refusal::Other {
            code: is_code(code).then(|| code.into()),
        },
    }
}

fn operation(action: Action) -> &'static str {
    match action {
        Action::Pause => "flow.disable",
        Action::Resume => "flow.enable",
        Action::Uninstall => "flow.uninstall",
    }
}

/// What can be done with a row now: what its computer allows, as far as it has a call for it.
pub(crate) fn offer(lane: &Lane, row: &Held, tap: Option<&Tap>) -> Offer {
    if lane.is_refused() || tap.is_some_and(Tap::is_under_way) {
        return Offer::default();
    }
    let allowed = row.allowed.unwrap_or_else(|| row.allowed_before());
    // While there's no session nobody knows what it offers, and a tap waits for the session.
    let has = |of: fn(Offers) -> bool| !lane.is_here() || of(lane.offers());
    Offer {
        pause: allowed.pause && has(|offers| offers.disable),
        resume: row.restore.is_none() && allowed.resume && has(|offers| offers.enable),
        uninstall: allowed.uninstall && has(|offers| offers.uninstall),
    }
}

impl Automations {
    fn offer_of(&self, key: &AutomationKey) -> Offer {
        let row = self.lane(&key.computer).zip(self.row(key));
        row.map_or_else(Offer::default, |(lane, row)| {
            offer(lane, row, self.taps.get(key))
        })
    }

    /// The person has tapped a button. What comes back is to be sent once, and never again by itself. `None` if the button
    /// isn't offered any more, and for [`Action::Uninstall`], which asks first: then the [sheet](Self::sheet) has the
    /// question.
    #[must_use = "nothing changes before this is sent"]
    pub fn press(&mut self, key: &AutomationKey, action: Action) -> Option<Call> {
        self.press = None;
        if !self.offer_of(key).has(action) {
            return None;
        }
        if action != Action::Uninstall {
            return Some(self.send(key, action));
        }
        self.press = self.question(key).map(|mut question| {
            question.id = QuestionId(self.next_number());
            Press { question }
        });
        None
    }

    /// Whether a pending call may still leave the phone. A newer overview that shows a pending restore review or no row
    /// invalidates an ordinary Resume. Report a blocked call as [`End::NotSent`].
    pub fn may_dispatch(&self, call: CallId) -> bool {
        self.taps.iter().any(|(key, tap)| {
            tap.call == call
                && (tap.action != Action::Resume
                    || (tap.state == TapState::Sending
                        && !tap.resume_blocked
                        && (self.lane(&key.computer))
                            .and_then(|lane| lane.list.as_ref()?.rows.get(&key.id))
                            .is_some_and(|row| row.restore.is_none())))
        })
    }

    /// The person doesn't want to.
    pub fn dismiss(&mut self) {
        self.press = None;
    }

    /// The person has said yes to the question. `None` if it isn't the one that is asked any more.
    #[must_use = "nothing is uninstalled before this is sent"]
    pub fn confirm(&mut self, question: QuestionId) -> Option<Call> {
        let press = (self.press).take_if(|press| press.question.id == question)?;
        let key = press.question.key;
        (self.offer_of(&key).uninstall).then(|| self.send(&key, Action::Uninstall))
    }

    fn send(&mut self, key: &AutomationKey, action: Action) -> Call {
        let id = CallId(self.next_number());
        let tap = Tap {
            call: id,
            action,
            state: TapState::Sending,
            after: 0,
            ended: 0,
            needs_list: false,
            resume_blocked: false,
            resume_seen: None,
            reasons: None,
            approval: None,
        };
        self.taps.insert(key.clone(), tap);
        self.changed();
        Call {
            id,
            computer: key.computer.clone(),
            operation: operation(action),
            params: json!({"flow_id": *key.id}).to_string(),
        }
    }

    /// How a change has ended. After [`End::NotKnown`] it may come once more, when somebody has found out. Returns why the
    /// answer can't be read, for the record. It quotes nothing.
    pub fn ended(&mut self, call: CallId, end: End<'_>, now: Now) -> Option<Unexpected> {
        let after = self.last_number();
        let is_open = |tap: &Tap| {
            let is_waiting = matches!(
                tap.state,
                TapState::Sending | TapState::Checking | TapState::NotKnown
            );
            tap.call == call && is_waiting
        };
        let (key, mut tap) = (self.taps.iter())
            .find(|(_, tap)| is_open(tap))
            .map(|(key, tap)| (key.clone(), tap.clone()))?;
        let mut unexpected = None;
        tap.after = after;
        tap.ended = now.steady;
        (tap.state, tap.needs_list) = match end {
            End::Answer(body) => match read_done(body, &key.id, tap.action) {
                Ok(()) => (TapState::Said, true),
                Err(why) => {
                    unexpected = Some(why);
                    (TapState::Checking, true)
                }
            },
            End::Refused(code, detail) => {
                let why = refusal(code);
                if matches!(why, Refusal::Other { .. }) {
                    tap.reasons = detail.and_then(phone_causes::Reasons::of);
                    if tap.action == Action::Resume
                        && code == "waiting_for_card"
                        && !tap.resume_blocked
                    {
                        tap.approval = detail.and_then(filed_request);
                        if tap.approval.is_some() {
                            tap.reasons = phone_causes::Reasons::for_code("basal", code);
                        }
                    }
                }
                // Then the list is wrong, too.
                let is_gone = matches!(why, Refusal::NotFound | Refusal::Removed);
                (TapState::Refused(why), is_gone)
            }
            End::NotSent => (TapState::NotReached, false),
            End::NotKnown => (TapState::Checking, true),
        };
        let lane = self.lane(&key.computer);
        let is_here = lane.is_some_and(Lane::is_here);
        if tap.state == TapState::Checking && !is_here {
            // No list can be asked for.
            (tap.state, tap.needs_list) = (TapState::NotKnown, false);
        }
        let list = lane.and_then(|lane| lane.list.as_ref());
        let is_done = list.is_some_and(|list| tap.is_done(list.rows.get(&key.id)));
        if is_done && tap.state == TapState::Said {
            (tap.state, tap.needs_list) = (TapState::Shown, false);
        }
        if tap.superseded() || (is_done && tap.state != TapState::Shown) {
            self.taps.remove(&key);
        } else {
            self.taps.insert(key, tap);
        }
        self.changed();
        unexpected
    }

    /// The generic refusals still shown after a tap, with the computer that answered each one.
    pub fn refused_changes(
        &self,
    ) -> impl Iterator<Item = (&AutomationKey, &phone_causes::Reasons, Option<&ApprovalId>)> {
        self.taps
            .iter()
            .filter_map(|(key, tap)| Some((key, tap.reasons.as_ref()?, tap.approval.as_ref())))
    }

    /// Lets a list decide what became of the taps on its computer.
    pub(crate) fn settle(&mut self, index: usize, evidence: Evidence, now: Now) {
        let lane = &self.lanes[index];
        let Some(list) = &lane.list else {
            return;
        };
        self.taps.retain(|key, tap| {
            if key.computer != lane.computer.key {
                return true;
            }
            let row = list.rows.get(&key.id);
            if tap.action == Action::Resume {
                // A later card may belong to a different attempt. It cannot revive this link.
                if matches!(tap.resume_seen, None | Some(Resume::Card)) {
                    match row.map(|row| &row.off) {
                        Some(Off::Resume(status)) => tap.resume_seen = Some(*status),
                        _ if tap.resume_seen.is_some() => tap.resume_seen = Some(Resume::Ended),
                        _ => {}
                    }
                }
                if tap.superseded() {
                    return false;
                }
            }
            if row.is_none_or(|row| row.restore.is_some() || row.state == State::Removed) {
                tap.approval = None;
            }
            if tap.state == TapState::Sending {
                tap.resume_blocked |=
                    tap.action == Action::Resume && row.is_none_or(|row| row.restore.is_some());
                return true;
            }
            let is_done = tap.is_done(row);
            let is_newer = matches!(evidence, Evidence::AskedFor(number) if number > tap.after);
            if !is_newer && matches!(tap.state, TapState::Said | TapState::Shown) {
                // Everything that the computer sent before its answer has arrived by now.
                let is_over = now.steady - tap.ended >= limits::SENT_BEFORE;
                if is_over && tap.state == TapState::Shown {
                    return false;
                }
                tap.state = if is_done {
                    TapState::Shown
                } else {
                    TapState::Said
                };
                tap.needs_list = !is_done;
                return true;
            }
            if is_done {
                return false;
            }
            if !is_newer {
                return true;
            }
            tap.needs_list = false;
            match tap.state {
                // Somebody else has changed it since.
                TapState::Said | TapState::Shown => return false,
                TapState::Checking => tap.state = TapState::NotKnown,
                _ => {}
            }
            true
        });
    }

    /// What was asked for with this number, or anything before it, brings no list. So whatever waits for one stays unknown.
    pub(crate) fn give_up(&mut self, computer: &ComputerKey, number: u64) {
        for (key, tap) in &mut self.taps {
            let is_lost = tap.state == TapState::Checking && number > tap.after;
            if key.computer == *computer && is_lost {
                (tap.state, tap.needs_list) = (TapState::NotKnown, false);
            }
        }
    }

    fn question(&self, key: &AutomationKey) -> Option<Question> {
        let lane = self.lane(&key.computer)?;
        let row = self.row(key)?;
        Some(Question {
            id: QuestionId(0),
            key: key.clone(),
            name: self.name_of(lane, row),
            computer: lane.name.clone(),
            for_every_fonso: row.reaches == Reaches::EveryFonso,
        })
    }

    /// Looks whether the question can still be asked, and whether it's still the same one.
    pub(crate) fn look_at_press(&mut self) {
        let Some(press) = &self.press else {
            return;
        };
        let before = &press.question;
        let key = before.key.clone();
        let question = (self.question(&key)).filter(|_| self.offer_of(&key).uninstall);
        match question {
            None => self.press = None,
            Some(mut question) => {
                question.id = before.id;
                if question != *before {
                    question.id = QuestionId(self.next_number());
                    self.press = Some(Press { question });
                }
            }
        }
    }
}
