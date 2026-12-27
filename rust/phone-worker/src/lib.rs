//! A single work sheet: what can be pressed, what stopping would lose, and which answers still count.

mod reply;

use std::sync::Arc;

use reply::{Reading, Refusal};

type Number = u64;
type Millis = i64;
const READ_AGAIN: Millis = 3_000;
const SILENT_FOR: Millis = 20_000;
const TRIES: u8 = 3;

/// A control named by the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Pause without a question.
    Pause,
    /// Resume without a question.
    Resume,
    /// Stop, after confirming the loss.
    Cancel,
}

impl Action {
    /// The word sent in `worker.control`.
    pub fn word(self) -> &'static str {
        match self {
            Self::Pause => "pause",
            Self::Resume => "resume",
            Self::Cancel => "cancel",
        }
    }

    fn read(word: &str) -> Option<Self> {
        match word {
            "pause" => Some(Self::Pause),
            "resume" => Some(Self::Resume),
            "cancel" => Some(Self::Cancel),
            _ => None,
        }
    }
}

/// The newer control state, where it adds to what the row says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The execution is at work.
    Running,
    /// The execution is paused, with no known owner.
    Paused,
    /// A person paused it.
    PausedByYou,
    /// Its Fonso paused it.
    PausedByFonso,
    /// It will continue when an account becomes free.
    WaitsForAccount,
    /// Resume was accepted and the runner hasn't started yet.
    Resuming,
    /// The row, not the control, says how it ended.
    Ended,
    /// This version doesn't know the state.
    Unknown,
}

/// What a stop takes off the worker's branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loss {
    /// How many commits are unique to this branch.
    pub commits: u32,
    /// Whether there are also uncommitted files.
    pub uncommitted: bool,
}

/// The question over the work sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question {
    /// What is lost, or `None` when the computer couldn't tell.
    pub loss: Option<Loss>,
    /// True after the new reading or after three seconds, if the stop can still go ahead.
    pub ready: bool,
    /// What reading the question shows. A press names it so it can't confirm another execution.
    pub mark: u64,
}

/// The app chooses its own sentence for each of these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The control stays busy after trying again.
    Busy,
    /// Only the Fonso can start the execution again.
    OnlyFonso,
    /// The execution's runner cannot pause.
    PauseUnsupported,
    /// This worker is no longer on the computer.
    NotFound,
    /// The device can read state but not change it.
    OnlyLooks,
    /// An execution in a larger plan cannot be controlled on its own.
    Campaign,
    /// A paused execution will continue when its plan is resumed.
    CampaignPaused,
    /// The computer refused a press. Only the code may be copied, never its message.
    Refused(String),
    /// Nothing was heard in time; read before pressing again.
    NoAnswer,
}

/// Everything the control adds to the work sheet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// Changes when the row names a different execution, so an old button cannot act on a new one.
    pub mark: u64,
    /// Make room for a row of controls even while they are being read.
    pub reserves: bool,
    /// A newer state than that of the work's row.
    pub state: Option<State>,
    /// Only supported actions explicitly named by the computer.
    pub actions: Vec<Action>,
    /// The action on its way, during which none can be pressed.
    pub sending: Option<Action>,
    /// A request to confirm a stop, if one is open.
    pub question: Option<Question>,
    /// What happened, or why there is no control.
    pub notice: Option<Notice>,
}

/// The end of one call. Bytes are the service result or the refusal's JSON detail, not the transport envelope.
#[derive(Debug)]
pub enum End<'a> {
    /// The service result.
    Answer(&'a [u8]),
    /// Only the code and detail are relevant to the rules.
    Refused(&'a str, Option<&'a [u8]>),
    /// No result is known.
    Lost,
}

/// Whether a refusal keeps changes unavailable for the rest of the session.
pub fn read_only_code(code: &str) -> bool {
    matches!(
        code,
        "operator_carrier_required" | "fed_not_exposed" | "fed_bad_call" | "fed_mutability_stale"
    )
}

/// Work for the caller to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Read the available actions and state for this execution.
    Ask(Number, Arc<str>),
    /// Nobody needs this reading any longer.
    Forget(Number),
    /// Apply this action once to this execution.
    Send(Number, Arc<str>, Action),
    /// Read the work row, which can say more than a control answer.
    ReadWork,
}

#[derive(Clone, Copy, Debug)]
struct Press {
    action: Action,
    attempt: u8,
    stage: Stage,
    shown_loss: Option<Loss>,
}

#[derive(Clone, Copy, Debug)]
enum Stage {
    Sent { number: Number, until: Millis },
    Retry(Millis),
    Doubt { number: Number, until: Millis },
    Late(Number),
}

#[derive(Clone, Copy, Debug)]
struct Confirm {
    mark: u64,
    waits_until: Option<Millis>,
}

/// A sheet's rules. New instances never inherit a press or a question.
#[derive(Debug, Default)]
pub struct Worker {
    execution: Option<Arc<str>>,
    mark: u64,
    next: Number,
    capable: bool,
    online: bool,
    read_only: bool,
    reserves: bool,
    state: Option<State>,
    actions: Vec<Action>,
    removed: Vec<Action>,
    loss: Option<Loss>,
    finished: bool,
    read: Option<Number>,
    read_at: Option<Millis>,
    press: Option<Press>,
    confirm: Option<Confirm>,
    notice: Option<Notice>,
    refusal: Option<Notice>,
}

impl Worker {
    /// What to draw now. A loss can still be shown while the new reading is under way.
    pub fn view(&self) -> View {
        View {
            mark: self.mark,
            reserves: self.reserves && self.capable,
            state: self.state,
            actions: if (self.online || self.sending().is_some()) && !self.read_only {
                self.actions.clone()
            } else {
                Vec::new()
            },
            sending: self.sending(),
            question: self.confirm.map(|confirm| Question {
                loss: self.loss,
                ready: confirm.waits_until.is_none() && self.offers(Action::Cancel),
                mark: confirm.mark,
            }),
            notice: self.notice.clone().or_else(|| self.refusal.clone()),
        }
    }

    /// The work's latest eligible execution and whether the row leaves space for controls. Call on changes to the row's state.
    pub fn row(&mut self, execution: Option<Arc<str>>, reserves: bool) -> Vec<Order> {
        let changed = self.execution != execution;
        self.execution = execution;
        self.reserves = reserves && self.execution.is_some();
        self.state = None;
        self.actions.clear();
        self.refusal = None;
        self.finished = false;
        if changed || self.execution.is_none() {
            self.mark = self.number();
            self.press = None;
            self.confirm = None;
            self.loss = None;
            self.removed.clear();
            self.notice = None;
        }
        let mut out = Vec::new();
        self.ask(&mut out);
        out
    }

    /// Whether this session offers worker control and can be reached. Session changes also invalidate their readings and rights.
    pub fn link(
        &mut self,
        capable: bool,
        online: bool,
        new_session: bool,
        only_looks: bool,
    ) -> Vec<Order> {
        let reads = new_session || capable != self.capable || (online && !self.online);
        self.capable = capable;
        self.online = online;
        if new_session {
            self.read_only = false;
            self.refusal = None;
            self.notice = self
                .notice
                .take()
                .filter(|notice| *notice != Notice::OnlyLooks);
        }
        self.read_only |= only_looks;
        if self.read_only && self.execution.is_some() && self.capable && !self.finished {
            self.notice = Some(Notice::OnlyLooks);
            self.confirm = None;
        }
        let mut out = Vec::new();
        if reads || !online || !capable {
            self.actions.clear();
            self.ask(&mut out);
        }
        out
    }

    /// Open the stop question, or send an offered pause or resume.
    pub fn press(&mut self, action: Action, now: Millis) -> Vec<Order> {
        let mut out = Vec::new();
        if !self.offers(action) || self.confirm.is_some() || self.sending().is_some() {
            return out;
        }
        if action == Action::Cancel {
            self.question(now, &mut out);
        } else {
            self.send(action, 1, None, now, &mut out);
        }
        out
    }

    /// Close the question without changing the execution.
    pub fn dismiss(&mut self) {
        self.confirm = None;
    }

    /// A yes names both the question and the loss shown when it was pressed.
    pub fn confirm(&mut self, mark: u64, shown: Option<Loss>, now: Millis) -> Vec<Order> {
        let mut out = Vec::new();
        let Some(confirm) = self.confirm else {
            return out;
        };
        if confirm.mark != mark || confirm.waits_until.is_some() || !self.offers(Action::Cancel) {
            return out;
        }
        if more_loss(shown, self.loss) {
            // The newer loss is already on its way to the sheet. It needs a press of its own.
            return out;
        }
        self.confirm = None;
        self.send(Action::Cancel, 1, shown, now, &mut out);
        out
    }

    /// Take an answer to a read or a press, if it still belongs to this execution and call.
    pub fn answered(&mut self, number: Number, end: End<'_>, now: Millis) -> Vec<Order> {
        let mut out = Vec::new();
        let Some(execution) = self.execution.clone() else {
            return out;
        };
        if self.read == Some(number) {
            self.read = None;
            match end {
                End::Answer(body) => {
                    if let Some(reading) = Reading::read(body, &execution) {
                        self.take_reading(reading, now, &mut out);
                    } else if self.state == Some(State::Resuming) {
                        self.read_at = Some(now.saturating_add(READ_AGAIN));
                    }
                }
                End::Refused(code, detail) => {
                    self.take_read_refusal(refusal(code, detail), now, &mut out);
                }
                End::Lost if self.state == Some(State::Resuming) => {
                    self.read_at = Some(now.saturating_add(READ_AGAIN));
                }
                End::Lost => (),
            }
        } else if let Some(press) = self.press
            && matches!(press.stage, Stage::Sent { number: sent, .. } | Stage::Late(sent) if sent == number)
        {
            match end {
                End::Answer(body) => {
                    if let Some(reading) = Reading::read(body, &execution) {
                        self.press = None;
                        self.notice = None;
                        self.state = Some(reading.state);
                        self.actions.clear();
                        out.push(Order::ReadWork);
                        self.ask(&mut out);
                    } else {
                        self.doubt(press, number, now, &mut out);
                    }
                }
                End::Refused(code, detail) => {
                    self.press = None;
                    self.take_press_refusal(press, refusal(code, detail), now, &mut out);
                }
                End::Lost => self.doubt(press, number, now, &mut out),
            }
        }
        out
    }

    /// The next time that can change something without an answer.
    pub fn wake_at(&self) -> Option<Millis> {
        let press = self.press.and_then(|press| match press.stage {
            Stage::Sent { until, .. } | Stage::Doubt { until, .. } => Some(until),
            Stage::Retry(at) => Some(at),
            Stage::Late(_) => None,
        });
        [
            press,
            self.read_at,
            self.confirm.and_then(|confirm| confirm.waits_until),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    /// Advance the rules using the caller's steady clock.
    pub fn tick(&mut self, now: Millis) -> Vec<Order> {
        let mut out = Vec::new();
        if let Some(confirm) = &mut self.confirm
            && confirm.waits_until.is_some_and(|at| now >= at)
        {
            confirm.waits_until = None;
            self.loss = None;
        }
        if let Some(press) = self.press {
            match press.stage {
                Stage::Sent { number, until } | Stage::Doubt { number, until } if now >= until => {
                    self.no_answer(press, number, &mut out);
                }
                Stage::Retry(at) if now >= at => {
                    self.press = None;
                    if !self.online || !self.capable {
                        self.press = Some(Press {
                            stage: Stage::Doubt {
                                number: 0,
                                until: now.saturating_add(SILENT_FOR),
                            },
                            ..press
                        });
                    } else if !self.read_only
                        && !self.finished
                        && self.actions.contains(&press.action)
                    {
                        if press.action == Action::Cancel && more_loss(press.shown_loss, self.loss)
                        {
                            self.question(now, &mut out);
                        } else {
                            self.send(
                                press.action,
                                press.attempt + 1,
                                press.shown_loss,
                                now,
                                &mut out,
                            );
                        }
                    }
                }
                _ => (),
            }
        }
        if self.read_at.is_some_and(|at| now >= at) {
            self.ask(&mut out);
        }
        out
    }

    fn number(&mut self) -> Number {
        self.next += 1;
        self.next
    }

    fn offers(&self, action: Action) -> bool {
        self.online
            && self.capable
            && !self.read_only
            && !self.finished
            && self.actions.contains(&action)
    }

    fn sending(&self) -> Option<Action> {
        self.press
            .filter(|press| !matches!(press.stage, Stage::Late(_)))
            .map(|press| press.action)
    }

    fn question(&mut self, now: Millis, out: &mut Vec<Order>) {
        self.confirm = Some(Confirm {
            mark: self.number(),
            waits_until: Some(now.saturating_add(READ_AGAIN)),
        });
        self.ask(out);
    }

    fn ask(&mut self, out: &mut Vec<Order>) {
        self.read_at = None;
        if let Some(read) = self.read.take() {
            out.push(Order::Forget(read));
        }
        if let Some(execution) = self.execution.clone()
            && self.capable
            && self.online
            && !self.finished
        {
            let number = self.number();
            self.read = Some(number);
            out.push(Order::Ask(number, execution));
        }
    }

    fn send(
        &mut self,
        action: Action,
        attempt: u8,
        shown_loss: Option<Loss>,
        now: Millis,
        out: &mut Vec<Order>,
    ) {
        let Some(execution) = self.execution.clone() else {
            return;
        };
        // A reading started before the press cannot say what the press did.
        self.read_at =
            (self.state == Some(State::Resuming)).then(|| now.saturating_add(READ_AGAIN));
        if let Some(read) = self.read.take() {
            out.push(Order::Forget(read));
        }
        let number = self.number();
        self.notice = None;
        self.refusal = None;
        self.press = Some(Press {
            action,
            attempt,
            stage: Stage::Sent {
                number,
                until: now.saturating_add(SILENT_FOR),
            },
            shown_loss,
        });
        out.push(Order::Send(number, execution, action));
    }

    fn doubt(&mut self, press: Press, number: Number, now: Millis, out: &mut Vec<Order>) {
        if let Stage::Sent { until, .. } = press.stage
            && now < until
        {
            self.press = Some(Press {
                stage: Stage::Doubt { number, until },
                ..press
            });
        } else {
            self.no_answer(press, number, out);
        }
    }

    fn no_answer(&mut self, press: Press, number: Number, out: &mut Vec<Order>) {
        self.notice = Some(Notice::NoAnswer);
        self.actions.clear();
        self.press = Some(Press {
            stage: Stage::Late(number),
            ..press
        });
        self.ask(out);
    }

    fn take_reading(&mut self, reading: Reading, now: Millis, out: &mut Vec<Order>) {
        self.state = Some(reading.state);
        if reading.state == State::Ended {
            self.finished(out);
            return;
        }
        self.actions = reading.actions;
        self.actions.retain(|action| !self.removed.contains(action));
        self.loss = reading.loss;
        self.refusal = None;
        if let Some(confirm) = &mut self.confirm {
            confirm.waits_until = None;
        }
        self.read_at = (reading.state == State::Resuming).then(|| now.saturating_add(READ_AGAIN));
        if let Some(refusal) = reading.refusal {
            self.take_read_refusal(refusal, now, out);
        }
    }

    fn take_read_refusal(&mut self, refusal: Refusal, now: Millis, out: &mut Vec<Order>) {
        self.actions.clear();
        self.refusal = match refusal {
            Refusal::Campaign
                if matches!(
                    self.state,
                    Some(
                        State::Paused
                            | State::PausedByYou
                            | State::PausedByFonso
                            | State::WaitsForAccount
                    )
                ) =>
            {
                Some(Notice::CampaignPaused)
            }
            Refusal::Campaign => Some(Notice::Campaign),
            Refusal::Busy(Some(delay)) => {
                self.read_at = Some(now.saturating_add(delay));
                None
            }
            Refusal::Busy(None) => Some(Notice::OnlyFonso),
            Refusal::Finished => {
                self.finished(out);
                None
            }
            Refusal::NotFound => {
                self.confirm = None;
                self.read_at = None;
                Some(Notice::NotFound)
            }
            Refusal::OnlyLooks => {
                self.only_looks();
                None
            }
            _ => None,
        };
    }

    fn take_press_refusal(
        &mut self,
        press: Press,
        refusal: Refusal,
        now: Millis,
        out: &mut Vec<Order>,
    ) {
        self.notice = match refusal {
            Refusal::Busy(Some(delay)) if press.attempt < TRIES => {
                self.press = Some(Press {
                    stage: Stage::Retry(now.saturating_add(delay)),
                    ..press
                });
                return;
            }
            Refusal::Busy(Some(_)) => Some(Notice::Busy),
            Refusal::Busy(None) => {
                self.remove(press.action);
                Some(Notice::OnlyFonso)
            }
            Refusal::PauseUnsupported => {
                self.remove(Action::Pause);
                Some(Notice::PauseUnsupported)
            }
            Refusal::Finished => {
                self.finished(out);
                return;
            }
            Refusal::NotFound => {
                self.actions.clear();
                Some(Notice::NotFound)
            }
            Refusal::OnlyLooks => {
                self.only_looks();
                self.ask(out);
                return;
            }
            Refusal::Campaign => Some(Notice::Refused("campaign_worker".into())),
            Refusal::Other(code) => Some(Notice::Refused(code)),
        };
        self.ask(out);
    }

    fn remove(&mut self, action: Action) {
        self.removed.push(action);
        self.actions.retain(|its| *its != action);
    }

    fn finished(&mut self, out: &mut Vec<Order>) {
        self.state = Some(State::Ended);
        self.finished = true;
        self.confirm = None;
        self.press = None;
        self.notice = None;
        self.refusal = None;
        self.actions.clear();
        self.read_at = None;
        out.push(Order::ReadWork);
    }

    fn only_looks(&mut self) {
        self.read_only = true;
        self.actions.clear();
        self.confirm = None;
        self.notice = Some(Notice::OnlyLooks);
    }
}

fn more_loss(shown: Option<Loss>, newest: Option<Loss>) -> bool {
    match (shown, newest) {
        (Some(old), Some(new)) => new.commits > old.commits || new.uncommitted && !old.uncommitted,
        (Some(_), None) => true,
        // The unknown warning already says that all work not handed over may be lost.
        (None, _) => false,
    }
}

fn refusal(code: &str, detail: Option<&[u8]>) -> Refusal {
    let detail = detail.and_then(|bytes| serde_json::from_slice(bytes).ok());
    Refusal::read(code, detail.as_ref().and_then(reply::delay))
}
