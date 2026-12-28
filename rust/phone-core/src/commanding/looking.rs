//! What became of a run that an earlier process of the app has sent.
//!
//! **Nothing is asked of a computer for it.** The client library writes each change down before it leaves, and finds out in the next
//! session what became of it, also after a start of the app. So the storage knows it, and here it's only read there, again and again as
//! long as a session can bring more. Which lines of the library belong to a run says [`phone_store::RunSends`], and what they mean
//! together says [`LastRun`].

use std::collections::BTreeMap;

use phone_changes::{Answer, LastRun, Outcome, WhyNot};
use phone_commands::{PressId, RunEnd};
use phone_store::{RunSends, SendIs};
use phone_views::{ComputerKey, Millis};
use serde::Deserialize;
use serde_json::value::RawValue;

/// So often the storage is asked while there's a session.
const AGAIN: Millis = 2_000;

/// The code with which a computer says that a change has run, and that its answer is longer than this phone takes.
const LEFT_OUT: &str = "fed_body_too_large";

/// The runs from before the start, and the computers that they were sent to. That can be another one than that of the chat, because the
/// chat can have moved since.
#[derive(Default)]
pub(crate) struct Looking {
    runs: BTreeMap<PressId, OneRun>,
}

struct OneRun {
    computer: ComputerKey,
    /// The crate wants to know it.
    is_wanted: bool,
    /// When the storage is asked once more. `None` while it's being asked, and as long as only a new session can bring something.
    again_at: Option<Millis>,
    /// Its last word was that it's still open, and there was no session.
    waits: bool,
}

impl Looking {
    pub fn is_from(&mut self, press: PressId, computer: ComputerKey) {
        let run = OneRun {
            computer,
            is_wanted: false,
            again_at: None,
            waits: false,
        };
        self.runs.insert(press, run);
    }

    pub fn begins(&mut self, press: PressId) {
        if let Some(run) = self.runs.get_mut(&press) {
            run.is_wanted = true;
        }
    }

    /// Only those for which somebody still waits stay.
    pub fn goes_on_with(&mut self, is_looked_for: impl Fn(PressId) -> bool) {
        self.runs
            .retain(|press, run| !run.is_wanted || is_looked_for(*press));
    }

    pub fn computer_of(&self, press: PressId) -> Option<ComputerKey> {
        self.runs.get(&press).map(|run| run.computer.clone())
    }

    /// A new session with this computer has begun.
    pub fn has_a_session(&mut self, computer: &ComputerKey, now: Millis) {
        for run in self.runs.values_mut() {
            if run.computer == *computer && std::mem::take(&mut run.waits) {
                run.again_at = Some(now.saturating_add(AGAIN));
            }
        }
    }

    pub fn is_still_open(&mut self, press: PressId, is_here: bool, now: Millis) {
        if let Some(run) = self.runs.get_mut(&press) {
            run.waits = !is_here;
            run.again_at = is_here.then(|| now.saturating_add(AGAIN));
        }
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.runs.values().filter_map(|run| run.again_at).min()
    }

    /// Those that are to be asked for now.
    pub fn is_due(&mut self, now: Millis) -> Vec<PressId> {
        let due = self.runs.iter_mut().filter_map(|(press, run)| {
            run.again_at.take_if(|at| *at <= now)?;
            Some(*press)
        });
        due.collect()
    }
}

/// What a computer has written as a refusal.
#[derive(Deserialize)]
struct Refused<'a> {
    code: String,
    #[serde(borrow)]
    detail: Option<&'a RawValue>,
}

/// What became of one send. `None` as long as nobody knows it.
fn outcome_of(send: SendIs) -> Option<Outcome> {
    Some(match send {
        SendIs::Open => return None,
        SendIs::NotSent => Outcome::DidNotRun(WhyNot::NotReady),
        SendIs::Unknown => Outcome::Unknown,
        SendIs::Answered {
            is_error: false,
            body,
        } => Outcome::Ran(Answer::Body(body)),
        SendIs::Answered { body, .. } => match serde_json::from_slice::<Refused>(&body) {
            Ok(refused) if refused.code == LEFT_OUT => Outcome::LeftOut,
            Ok(refused) => Outcome::Ran(Answer::Refused {
                detail: (refused.detail).map(|detail| detail.get().as_bytes().to_vec()),
                code: refused.code,
                message: None,
            }),
            Err(_) => Outcome::Unknown,
        },
    })
}

/// What became of a run, by what the storage has about it. `None` as long as that can still change.
///
/// "Nothing has run" comes out only when that's certain, because whoever reads it will perhaps run the command once more.
pub(crate) fn what_became_of(found: Option<RunSends>) -> Option<RunEnd> {
    let nobody_knows = RunEnd::Open { body: None };
    let Some(RunSends { sends, is_mixed }) = found else {
        return Some(nobody_knows);
    };
    if is_mixed {
        // One of these answers may be the one to another run.
        return Some(nobody_knows);
    }
    let sends: Vec<_> = sends.into_iter().map(outcome_of).collect();
    Some(match LastRun::of(&sends)? {
        LastRun::Answered(Answer::Body(body)) => RunEnd::Answered(body),
        LastRun::Answered(Answer::Refused { code, detail, .. }) => RunEnd::Refused { code, detail },
        LastRun::NotSent => RunEnd::NotSent,
        LastRun::Open(Some(Answer::Body(body))) => RunEnd::Open { body: Some(body) },
        LastRun::Open(_) => nobody_knows,
    })
}
