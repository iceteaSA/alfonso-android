//! The one report of the end of a call.
//!
//! A computer that doesn't hear of it keeps the call open, and an open call costs money. So the line is on the storage before the
//! token is asked for, and it's deleted only when the computer has taken the end or never will.
//!
//! It can go as often as it takes. The computer knows the call by its id, ends it once, and answers the same each time. It also
//! takes the end of a call that it has never heard of, and then refuses a token that comes later.
//!
//! The end of a call with Google's voices carries what the computer hasn't been told yet about the cost and the words. That is only
//! in memory, never in the line, and it goes as long as the last pass holds. Afterwards the end goes without it, and the computer
//! notes that its count isn't whole.

use crate::errand::Errand;
use crate::events::{Action, Answer, AskId, CallNumber, ComputerId, EndLine, How, Millis, Outcome};
use crate::google::Last;
use crate::limits::{END_LIFE, FIRST_END_PAUSE, LONGEST_END_PAUSE, SEND, growing};
use crate::turn::Turn;
use crate::wire::{self, Refusal};

#[derive(Debug)]
pub(crate) struct Owed {
    pub call: CallNumber,
    pub computer: ComputerId,
    /// How long the camera was on. `None` when nobody knows it any more, because the app has ended in the middle of the call.
    video: Option<Millis>,
    /// What the computer still has to be told about a call with Google's voices.
    last: Option<Last>,
    /// When its line was first written, by the time of day.
    since: Millis,
    /// It isn't sent any more after this moment.
    until: Millis,
    vain: u32,
    errand: Errand,
}

/// What an answer to the end means.
pub(crate) enum Heard {
    /// The computer has ended the call, or had ended it before, perhaps for a reason that the phone hasn't heard yet.
    Taken(Option<Refusal>),
    /// The computer will never take it.
    Refused,
    /// It's still owed.
    NotYet,
}

impl Owed {
    /// A call has ended just now, and its line is there.
    pub fn new(
        call: CallNumber,
        computer: ComputerId,
        video: Millis,
        since: Millis,
        turn: &mut Turn,
    ) -> Self {
        let owed = Self {
            call,
            computer,
            video: Some(video),
            last: None,
            since,
            until: turn.after(END_LIFE),
            vain: 0,
            errand: Errand::default(),
        };
        // From now on the time of the camera is known, also after a start.
        turn.act(Action::StoreLine(owed.line()));
        owed
    }

    /// The same for a call with Google's voices. Google counts the camera itself, and its line has said all there is to say from the
    /// beginning.
    pub fn with_google(
        call: CallNumber,
        computer: ComputerId,
        last: Option<Last>,
        since: Millis,
        turn: &Turn,
    ) -> Self {
        Self {
            call,
            computer,
            video: None,
            last,
            since,
            until: turn.after(END_LIFE),
            vain: 0,
            errand: Errand::default(),
        }
    }

    /// Takes over a line from before the start.
    pub fn found(line: &EndLine, turn: &Turn) -> Self {
        // Somebody may have set the clock back meanwhile. So what is left is never more than there was at first.
        let age = turn.now.real.saturating_sub(line.since).max(0);
        Self {
            call: line.call,
            computer: line.computer,
            video: wire::read_line_content(&line.content),
            last: None,
            since: line.since,
            until: turn.after(END_LIFE.saturating_sub(age)),
            vain: 0,
            errand: Errand::default(),
        }
    }

    fn line(&self) -> EndLine {
        EndLine {
            call: self.call,
            computer: self.computer,
            content: wire::line_content(self.video),
            since: self.since,
        }
    }

    /// Sends it if it can go. Says whether it's still owed.
    pub fn go_on(&mut self, is_here: bool, turn: &mut Turn) -> bool {
        if let Some(ask) = self.errand.is_lost(turn) {
            self.ended(ask, &Outcome::Unknown, turn);
        }
        if self.errand.is_out() {
            return true;
        }
        if turn.has_come(self.until) {
            return false;
        }
        self.last.take_if(|last| turn.has_come(last.until));
        let id = self.call.id();
        if let Some(last) = self
            .last
            .as_mut()
            .filter(|last| !last.reports.fit_the_end())
        {
            // The end can't carry that many. The oldest go first, each by itself.
            (last.reports).go_on(&id, self.computer, is_here, turn);
            return true;
        }
        if is_here && self.errand.is_due(turn) {
            let request = match &mut self.last {
                Some(last) => last.reports.in_the_end(&id),
                None => wire::call_ended(&id, self.video),
            };
            self.errand
                .send(self.computer, request, How::Change, SEND, turn);
        }
        true
    }

    /// Takes the end of a send. `None` if it isn't this one's.
    pub fn ended(&mut self, ask: AskId, outcome: &Outcome, turn: &mut Turn) -> Option<Heard> {
        if let Some(last) = &mut self.last
            && let Some(taken) = last.reports.ended(ask, outcome)
        {
            if taken.is_err() {
                self.last = None;
            }
            return Some(Heard::NotYet);
        }
        self.errand.ended(ask)?;
        let mut wait = 0;
        match outcome {
            Outcome::Ran(Answer::Body(bytes)) => {
                if let Some(failure) = wire::read_ended(bytes, &self.call.id()) {
                    return Some(Heard::Taken(failure));
                }
            }
            Outcome::LeftOut => return Some(Heard::Taken(None)),
            Outcome::Ran(Answer::Refused { code, detail }) => {
                let refusal = Refusal::read(code.clone(), detail.as_deref());
                if refusal.is_about_the_video() && self.video.is_some() {
                    // It has ended nothing. Without the time it will.
                    self.video = None;
                    turn.act(Action::StoreLine(self.line()));
                    return Some(Heard::NotYet);
                }
                if refusal.is_for_good() && self.last.is_some() {
                    // Something in the reports is wrong. That ends nothing, and without them the end can still be taken.
                    self.last = None;
                    return Some(Heard::NotYet);
                }
                if !refusal.passes() {
                    return Some(Heard::Refused);
                }
                wait = refusal.wait.unwrap_or(0).min(LONGEST_END_PAUSE);
            }
            Outcome::DidNotRun | Outcome::Unknown => {}
        }
        self.vain += 1;
        let pause = growing(FIRST_END_PAUSE, LONGEST_END_PAUSE, self.vain);
        self.errand.rests_until(turn.after(pause.max(wait)));
        Some(Heard::NotYet)
    }

    /// There's a new session.
    pub fn try_again(&mut self) {
        self.vain = 0;
        self.errand.needs_no_pause();
        if let Some(last) = &mut self.last {
            last.reports.try_again();
        }
    }
}
