//! One request: what it asks, how much time is left, and how far its answer is.

use phone_approval::{Millis, NEW_BUTTONS_WAIT, Signer};
use serde_json::Value;

use crate::computer::Computer;
use crate::events::{AnswerId, SignId, StatusId};
use crate::limits::{LAST_WORD, LONGEST, SLOW};
use crate::read::Asked;
use crate::sheet::{Approve, Asks, Back, Close, Decline, Failure, Scope, Sheet, SheetId, Stage};

pub(crate) struct Request {
    /// Where it stands among the others. It's never used twice.
    pub number: u64,
    pub computer: String,
    /// What it asks. `None` while the app isn't in front: then no text stays, and only the answer that is out is still
    /// known.
    pub asked: Option<Asked>,
    pub id: String,
    pub mark: String,
    /// When it first came.
    pub came: Millis,
    pub time: Time,
    /// The open watch has sent it, or the computer has said that it's open.
    pub is_live: bool,
    /// The question whether it's still open, and until when an answer to it is waited for.
    pub status: Option<(StatusId, Millis)>,
    /// The person has tapped an alert about it.
    pub is_first: bool,
    /// The person has closed it. It stays here for a tap on its alert.
    pub is_closed: bool,
    /// The sheet that it has, and since when.
    pub sheet: Option<(SheetId, Millis)>,
    pub was_read: bool,
    pub progress: Progress,
    pub failure: Option<Failure>,
    /// Something has failed. From now on there's a way out without an answer, and going back takes it.
    ///
    /// It never becomes `false` again. Otherwise somebody who wants to leave would decline, only because the connection has come
    /// back in the same moment.
    pub leads_out: bool,
    /// No yes is possible any more.
    pub no_yes: bool,
    /// The computer doesn't take a no.
    pub no_no: bool,
    /// The signature that the computer has refused for a reason that this version doesn't know. One more is possible, but
    /// never the same.
    pub refused_signature: Option<Vec<u8>>,
}

pub(crate) enum Progress {
    /// It's the person's turn.
    Open,
    /// Android checks the person.
    Signing(Signing),
    Answering(Answer),
}

pub(crate) struct Signing {
    pub id: SignId,
    pub statement: Vec<u8>,
    /// With what the person began. With another one, what was made doesn't fit any more.
    pub signer: Signer,
}

/// An answer on its way. **It never becomes another one:** all that is ever sent for it are the same bytes.
pub(crate) struct Answer {
    pub is_yes: bool,
    pub params: String,
    /// For a yes: the signature, and with what it was made.
    pub signed: Option<(Vec<u8>, Signer)>,
    pub begun: Millis,
    /// Every sending so far. An end counts for the answer, whichever of them it belongs to.
    pub sent: Vec<AnswerId>,
    /// The one that is out, until when an end is waited for, and whether the phone was locked meanwhile.
    pub out: Option<(AnswerId, Millis, bool)>,
    /// Not before this moment is it sent again.
    pub next: Millis,
    /// One of them has left the phone, whatever became of it.
    pub has_left: bool,
    /// One of them may have arrived, and nobody knows what the computer has made of it.
    pub may_have_arrived: bool,
    /// The computer doesn't take these bytes, so they aren't sent any more.
    pub is_stopped: bool,
}

impl Answer {
    pub fn new(is_yes: bool, params: String, now: Millis) -> Self {
        Self {
            is_yes,
            params,
            signed: None,
            begun: now,
            sent: Vec::new(),
            out: None,
            next: now,
            has_left: false,
            may_have_arrived: false,
            is_stopped: false,
        }
    }

    /// A sending has no end, or none that says anything.
    pub fn is_lost(&mut self) {
        self.has_left = true;
        self.may_have_arrived = true;
    }

    /// The computer may have it.
    pub fn is_in_doubt(&self) -> bool {
        self.may_have_arrived || self.out.is_some()
    }
}

/// From where the end of a request is known. The later one is the better one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Source {
    /// The phone's time of day.
    Phone,
    /// The computer's clock, as far as it's known.
    Computer,
    /// The computer has said how much is left.
    Remaining,
}

/// When a request ends, on the steady clock.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Time {
    /// `None` if it would be over already, although the computer has just sent it. Then a clock is wrong.
    pub ends: Option<Millis>,
    pub source: Source,
}

/// Works out the end of a request that a watch has just sent, or whose computer's clock has just become known.
///
/// What is left by the computer's own word goes before every clock. The contract wants the earlier one of that and
/// `expires_at_ms`. But the phone can only tell the latter by a clock, and a wrong one would end a request that is open. The
/// computer checks the time of an answer itself, so nothing is allowed by that which it wouldn't allow anyway.
pub(crate) fn time(
    expires_at_ms: Option<Millis>,
    remaining_ms: Option<Millis>,
    ahead: Option<Millis>,
    came: Millis,
    (steady, real): (Millis, Millis),
) -> Time {
    let (ends, source) = match (remaining_ms, expires_at_ms, ahead) {
        (Some(left), ..) => (Some(steady.saturating_add(left)), Source::Remaining),
        (None, Some(at), Some(ahead)) => (Some(at.saturating_sub(ahead)), Source::Computer),
        (None, Some(at), None) => {
            let left = at.saturating_sub(real);
            (Some(steady.saturating_add(left)), Source::Phone)
        }
        (None, None, _) => (None, Source::Phone),
    };
    let ends = ends.map(|ends| ends.min(came.saturating_add(LONGEST)));
    Time {
        ends: ends.filter(|&ends| ends > steady),
        source,
    }
}

impl Request {
    /// Nothing new begins from this moment on.
    pub fn ends_at(&self) -> Millis {
        let longest = self.came.saturating_add(LONGEST);
        self.time.ends.unwrap_or(longest)
    }

    /// Nothing is waited for or sent from this moment on.
    pub fn is_given_up_at(&self) -> Millis {
        self.ends_at().saturating_add(LAST_WORD)
    }

    pub fn answer(&self) -> Option<&Answer> {
        match &self.progress {
            Progress::Answering(answer) => Some(answer),
            _ => None,
        }
    }

    pub fn answer_mut(&mut self) -> Option<&mut Answer> {
        match &mut self.progress {
            Progress::Answering(answer) => Some(answer),
            _ => None,
        }
    }

    /// Only the computer can say what became of the answer.
    pub fn is_in_doubt(&self) -> bool {
        self.answer().is_some_and(Answer::is_in_doubt)
    }

    pub fn fails(&mut self, failure: Failure) {
        self.failure = Some(failure);
        self.leads_out = true;
    }

    /// The computer couldn't check the answer. The request is still open there.
    ///
    /// The same bytes never go out again. For a reason that this version doesn't know, one new signature is possible.
    pub fn bad_statement(&mut self, detail: Option<&[u8]>) {
        let detail: Option<Value> = detail.and_then(|detail| serde_json::from_slice(detail).ok());
        let reason = detail.as_ref().and_then(|detail| detail["reason"].as_str());
        let is_known = matches!(
            reason,
            Some("members" | "value" | "canonical" | "signature")
        );
        self.fails(Failure::BadStatement);
        let Some(answer) = self.answer_mut() else {
            return;
        };
        if answer.is_in_doubt() {
            // With another key by now, the computer refuses the repeat of an answer that has counted.
            answer.is_stopped = true;
            return;
        }
        let signed = answer.signed.take();
        self.progress = Progress::Open;
        match signed {
            Some((signature, _)) => {
                self.no_yes |= is_known || self.refused_signature.is_some();
                self.refused_signature = Some(signature);
            }
            // A no has nothing that could be wrong. Whatever it is, the person can still leave.
            None => {
                self.no_no = true;
                self.no_yes = true;
            }
        }
    }

    /// The sheet as it is at this moment. `None` if the request has none.
    pub fn sheet(
        &self,
        computer: &Computer,
        is_checked_elsewhere: bool,
        now: Millis,
    ) -> Option<Sheet> {
        let (id, since) = self.sheet?;
        let asked = self.asked.as_ref()?;
        let stage = self.stage(now);
        let answer = self.answer();
        let is_out = answer.is_some_and(|its| now >= its.begun.saturating_add(SLOW));
        let has_way_out =
            self.leads_out || is_out || matches!(stage, Stage::Connecting | Stage::Over);
        let close = match answer {
            _ if stage == Stage::Checking || !has_way_out => None,
            Some(answer) if answer.is_yes && answer.is_in_doubt() => {
                Some(Close::AnswerMayHaveArrived)
            }
            _ => Some(Close::WithoutAnswering),
        };
        let decline = self.decline(stage);
        let back = match stage {
            Stage::Checking => Back::IsTheChecks,
            Stage::Open
                if !has_way_out
                    && asked.scope == Scope::ThisDevice
                    && decline == Decline::Works =>
            {
                Back::Declines
            }
            _ => Back::Closes,
        };
        Some(
            Sheet {
                id,
                computer: self.computer.clone(),
                asked_by: asked.asked_by.clone(),
                asks: asked.asks.clone(),
                scope: asked.scope,
                ends_at: self.time.ends,
                stage,
                key_note: None,
                approve: self.approve(asked, stage, computer, is_checked_elsewhere),
                decline,
                close,
                back,
                failure: self.failure.clone(),
                works_from: since.saturating_add(NEW_BUTTONS_WAIT),
            }
            .with_standing(computer.standing),
        )
    }

    fn stage(&self, now: Millis) -> Stage {
        match &self.progress {
            Progress::Signing(_) => Stage::Checking,
            Progress::Answering(answer) if answer.is_yes => Stage::Approving,
            Progress::Answering(_) => Stage::Declining,
            Progress::Open if now >= self.ends_at() => Stage::Over,
            Progress::Open if !self.is_live => Stage::Connecting,
            Progress::Open => Stage::Open,
        }
    }

    fn approve(
        &self,
        asked: &Asked,
        stage: Stage,
        computer: &Computer,
        is_checked_elsewhere: bool,
    ) -> Approve {
        if asked.signs.is_none() || self.no_yes || stage == Stage::Declining {
            return Approve::Not;
        }
        if stage != Stage::Open {
            return Approve::Waits;
        }
        if let Some(why) = computer.no_signer() {
            return Approve::NotHere(why.clone());
        }
        if computer.signer().is_none() {
            return Approve::GettingReady;
        }
        if matches!(asked.asks, Asks::Review(_)) && !self.was_read {
            return Approve::ReadFirst;
        }
        match is_checked_elsewhere {
            true => Approve::Waits,
            false => Approve::Works,
        }
    }

    fn decline(&self, stage: Stage) -> Decline {
        let is_yes_out = self
            .answer()
            .is_some_and(|its| its.is_yes && its.is_in_doubt());
        match stage {
            // After a yes that may have arrived there's no no any more.
            _ if self.no_no || is_yes_out => Decline::Not,
            Stage::Open => Decline::Works,
            _ => Decline::Waits,
        }
    }
}
