//! The actions available after a question has ended, and what the next opening remembers.

use std::sync::Arc;

use phone_merge::Millis;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    events::{Command, Field},
    limits::NOTE,
    machine::Question,
    page::{Notice, RecordedWhole, Round, TextField, What, Why},
    record::{Record, text, whole},
};

/// What to do with a closed question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgainAction {
    /// Ask for a new answer now.
    Open,
    /// Reopen and put aside for later, together.
    Park,
}

impl AgainAction {
    pub(crate) fn what(self) -> What {
        match self {
            Self::Open => What::OpenAgain,
            Self::Park => What::ParkAgain,
        }
    }
}

/// What the page offers below the outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosedActions {
    /// Why the question cannot be opened again.
    Blocked(AgainBlocked),
    /// The actions supported by the computer. Only the chosen action shows the optional note field.
    Offered {
        /// It can be opened again.
        open: bool,
        /// It can be opened again and parked.
        park: bool,
        /// Whether another tap can be taken now.
        ready: bool,
        /// Whether the note fits in a request.
        note_fits: bool,
        /// The row whose note field is open.
        editing: Option<AgainAction>,
        /// The note being edited.
        note: Option<TextField>,
    },
}

/// Why an ended question cannot be opened again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgainBlocked {
    /// A decision about a Fonso.
    Fonso,
    /// A decision about planned work.
    Work,
    /// A permission decision.
    Permission,
    /// A verdict on a review.
    Review,
    /// The asker is no longer there.
    AskerGone,
    /// Another reason, including a reason this version does not know.
    Other,
}

impl AgainBlocked {
    /// Reads the computer's reason without making an unknown word look like a known one.
    pub fn read(word: &str) -> Self {
        match word {
            "hire" => Self::Fonso,
            "campaign" => Self::Work,
            "permission" | "consent" => Self::Permission,
            "review" => Self::Review,
            "asker_gone" => Self::AskerGone,
            _ => Self::Other,
        }
    }
}

/// What an open question says about the last time it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Previous {
    /// Who brought the question back, if the record says so.
    pub by: Option<ReopenedBy>,
    /// When it was brought back, not when the earlier outcome happened.
    pub at: Option<Millis>,
    /// What was said on bringing it back.
    pub note: Option<Arc<str>>,
    /// How it had ended.
    pub outcome: EarlierOutcome,
}

/// Who brought back a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReopenedBy {
    /// The person did.
    Person,
    /// The one that had asked did.
    Asker,
}

/// The earlier outcome, using the same presentation values as a closed question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EarlierOutcome {
    /// The person answered it.
    Answered(Option<RecordedWhole>),
    /// The Fonso went ahead without an answer.
    Defaulted(Option<RecordedWhole>),
    /// It ended without an answer or default.
    Dismissed,
    /// The computer did not say how it ended in a form this phone knows.
    Unknown,
}

impl Previous {
    pub(crate) fn read(value: &Value, round: Option<i64>, rounds: &[Round]) -> Option<Self> {
        if !value.is_object() {
            return None;
        }
        let earlier_whole = || {
            text(value, "answer")
                .map(|answer| RecordedWhole::Words(answer.into()))
                .or_else(|| {
                    value.get("answers")?.as_object()?;
                    let earlier = rounds.iter().rev().find(|one| Some(one.round) < round)?;
                    Some(RecordedWhole::Rounds(Arc::from([earlier.clone()])))
                })
        };
        Some(Self {
            by: match value.get("reopened_by").and_then(Value::as_str) {
                Some("person") => Some(ReopenedBy::Person),
                Some("asker") => Some(ReopenedBy::Asker),
                _ => None,
            },
            at: whole(value, "reopened_at_ms").filter(|at| *at > 0),
            note: text(value, "note").map(Into::into),
            outcome: match value.get("outcome").and_then(Value::as_str) {
                Some("answered") => EarlierOutcome::Answered(earlier_whole()),
                Some("default") => EarlierOutcome::Defaulted(earlier_whole()),
                Some("dismissed") => EarlierOutcome::Dismissed,
                _ => EarlierOutcome::Unknown,
            },
        })
    }

    pub(crate) fn opening(&self) -> Reopening {
        Reopening {
            at: self.at,
            by: self.by,
        }
    }

    pub(crate) fn earlier_round(&self) -> Option<i64> {
        match &self.outcome {
            EarlierOutcome::Answered(Some(RecordedWhole::Rounds(rounds)))
            | EarlierOutcome::Defaulted(Some(RecordedWhole::Rounds(rounds))) => {
                rounds.last().map(|round| round.round)
            }
            _ => None,
        }
    }
}

/// A draft written in this opening should survive ordinary revisions of the same question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Reopening {
    at: Option<Millis>,
    by: Option<ReopenedBy>,
}

/// A lost reply must be checked, not sent again, even when the phone was closed before it arrived.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PendingAgain {
    pub revision: u64,
    pub action: AgainAction,
}

impl Question {
    pub(crate) fn closed_actions(&self) -> Option<ClosedActions> {
        let record = self.record.as_ref()?;
        if record.is_open() || record.recipient.is_some() || self.gone {
            return None;
        }
        if let Some(reason) = record.reopen_blocked {
            return Some(ClosedActions::Blocked(reason));
        }
        if !record.reopenable || record.revision.is_none() {
            return None;
        }
        let offers = self.offers();
        let (open, park) = (offers.reopen, offers.park_closed);
        if !(open || park) {
            return None;
        }
        let editing = self.half.again_editing.filter(|action| match action {
            AgainAction::Open => open,
            AgainAction::Park => park,
        });
        Some(ClosedActions::Offered {
            open,
            park,
            ready: matches!(
                self.nothing_is_in_the_way(),
                Ok(()) | Err(crate::NotYet::Moving)
            ) && self.half.pending_again.is_none(),
            note_fits: self.half.again_note.trim().chars().take(NOTE + 1).count() <= NOTE,
            editing,
            note: editing.map(|_| self.field(&Field::AgainNote)),
        })
    }

    pub(crate) fn can_edit_again(&self) -> bool {
        self.tap.is_none()
            && self.half.pending_again.is_none()
            && self.half.again_editing.is_some()
            && self
                .record
                .as_ref()
                .is_some_and(|record| !record.is_open() && !self.gone)
    }

    pub(crate) fn start_again(&mut self, page: u64, action: AgainAction, confirm: bool) {
        if page != self.page().number {
            return;
        }
        let Some(ClosedActions::Offered {
            open,
            park,
            editing,
            note_fits,
            ..
        }) = self.closed_actions()
        else {
            return;
        };
        if !(match action {
            AgainAction::Open => open,
            AgainAction::Park => park,
        }) || self.tap.is_some()
            || self.checking
            || self.half.pending_again.is_some()
        {
            return;
        }
        if !confirm {
            self.half.again_editing = Some(action);
            self.notice = None;
            self.saves_now();
            return;
        }
        if editing != Some(action) || !note_fits {
            return;
        }
        if let Err(why) = self.nothing_is_in_the_way() {
            if why == crate::NotYet::Moving {
                self.notice = Some(Notice::NotDone(action.what(), Why::Moving));
            }
            return;
        }
        let Some(revision) = self.record.as_ref().and_then(|record| record.revision) else {
            return;
        };
        let note = self.half.again_note.trim();
        let note = (!note.is_empty()).then(|| note.to_owned());
        self.half.pending_again = Some(PendingAgain { revision, action });
        self.sends(
            action.what(),
            Command::Again {
                question: self.id.clone(),
                revision,
                action,
                note,
            },
        );
    }

    pub(crate) fn cancel_again(&mut self, page: u64) {
        if page == self.page().number && self.can_edit_again() {
            self.clear_again_note();
            self.notice = None;
            self.saves_now();
        }
    }

    fn clear_again_note(&mut self) {
        self.half.again_editing = None;
        self.half.again_note.clear();
        if let Some((number, shown)) = self.screen.get_mut(&Field::AgainNote) {
            *number += 1;
            *shown = Arc::default();
        }
    }

    /// A newer record is authoritative, regardless of which device changed it.
    pub(crate) fn sees_again(&mut self) {
        let Some(record) = self.record.as_ref() else {
            return;
        };
        if let Some(pending) = self.half.pending_again
            && record
                .revision
                .is_some_and(|revision| revision > pending.revision)
        {
            let opened = record.is_open();
            let did_it = opened
                && match pending.action {
                    AgainAction::Open => true,
                    AgainAction::Park => record.kept.is_some(),
                };
            self.finish_again(None);
            self.notice = (!did_it).then_some(Notice::Updated);
        }
        if self.record.as_ref().is_some_and(Record::is_open) && self.half.again_editing.is_some() {
            self.clear_again_note();
            self.saves_now();
        }
    }

    /// Only a read requested after an uncertain action can restore the buttons on the same closed revision.
    pub(crate) fn decides_again(&mut self, read: &Record) {
        let Some(pending) = self.half.pending_again else {
            return;
        };
        if self.tap.as_ref().is_some_and(|tap| !tap.in_doubt) {
            return;
        }
        if read.revision < Some(pending.revision) || read.is_open() {
            return self.looks_for_certainty(Some(self.turn.after(crate::limits::UNWATCHED)));
        }
        self.finish_again(None);
    }

    pub(crate) fn finish_again(&mut self, why: Option<Why>) {
        if let Some(pending) = self.half.pending_again.take() {
            self.tap = self
                .tap
                .take()
                .filter(|tap| tap.what != pending.action.what());
            self.notice = why.map(|why| Notice::NotDone(pending.action.what(), why));
            self.saves_now();
        }
    }
}
