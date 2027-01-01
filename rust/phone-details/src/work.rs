//! One piece of work as a computer sends it, and what its members say together.

use std::sync::Arc;

use phone_board::OwnWords;
use phone_causes::Reasons;
use phone_merge::Millis;

use crate::{
    json::{Member, Members},
    model::ModelName,
    rows::{Doing, How, Score, Session, Transcript, WorkKey, WorkKind, WorkTime},
    worker::Worker,
};

/// A piece of work as it was in one answer. Its whole request isn't here, because that can come from another answer.
#[derive(Clone, Debug)]
pub(crate) struct Work {
    pub key: WorkKey,
    pub title: Option<OwnWords>,
    pub failure: Option<OwnWords>,
    pub causes: Option<Reasons>,
    pub launch_wait: Option<LaunchWait>,
    /// The work that has started it, with that one's title.
    pub parent: Option<(WorkKey, Option<OwnWords>)>,
    pub score: Option<Score>,
    pub sessions: Vec<Session>,
    /// Who does it. Its transcript is only there if it can be read.
    pub worker: Worker,
    /// By what else its workers are known: their sessions and executions, also those that can't be opened.
    pub worker_names: Vec<Arc<str>>,
    /// The last execution that worker controls can address, before checking whether the work has ended.
    pub execution: Option<Arc<str>>,
    status: Option<Arc<str>>,
}

#[derive(Clone, Debug)]
pub(crate) struct LaunchWait {
    pub since: Option<Millis>,
    pub next_try_at: Option<Millis>,
    pub causes: Option<Reasons>,
}

/// What an answer says about the text with which a piece of work was given away.
pub(crate) enum Told {
    Words(OwnWords),
    /// The member isn't there. What that means depends on what was asked.
    NotThere,
    Unreadable,
}

/// Whether the computer has just named a piece of work among those that run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Listed {
    /// It's among the running ones.
    Running,
    /// It's among the paused ones.
    Paused,
    /// It hasn't started and the computer named its wait for launch.
    Waiting,
    /// It isn't on top, and would be if it ran.
    No,
    /// It's in neither list, and that says nothing: the list was cut off, or only about other kinds. What the work says of
    /// itself comes from the same answer.
    CannotSay,
}

impl Work {
    /// `None` without what it's known by.
    pub(crate) fn read(from: &Members<'_>) -> Option<Self> {
        let mut worker = Worker::read(from);
        let (own_is_released, sessions) = sessions(from, worker.transcript.as_ref());
        worker.transcript.take_if(|_| own_is_released);
        let status = from.text("status");
        let failure = if status.as_deref().and_then(end_word) == Some(How::Failed) {
            from.text("failure").as_deref().and_then(failure_words)
        } else {
            None
        };
        Some(Self {
            key: key(from)?,
            title: from.trimmed("title").map(Into::into),
            failure,
            causes: from.read("causes").as_ref().and_then(Reasons::in_list),
            launch_wait: from.object("wait").map(|wait| LaunchWait {
                since: wait.read("since_ms"),
                next_try_at: wait.read("next_try_at_ms"),
                causes: wait.read("causes").as_ref().and_then(Reasons::in_list),
            }),
            parent: from.object("parent").and_then(|parent| {
                let title = parent.trimmed("title").map(OwnWords::from);
                Some((key(&parent)?, title))
            }),
            score: from.read("score").and_then(score),
            sessions,
            worker,
            worker_names: worker_names(from),
            execution: last_execution(from),
            status: status.map(Into::into),
        })
    }

    pub(crate) fn request(from: &Members<'_>) -> Told {
        match from.get("prompt") {
            Member::Absent => Told::NotThere,
            Member::Unclear => Told::Unreadable,
            Member::Value(raw) => match serde_json::from_str::<String>(raw.get()) {
                Ok(text) if text.trim().is_empty() => Told::NotThere,
                Ok(text) => Told::Words(text.trim().to_owned().into()),
                Err(_) => Told::Unreadable,
            },
        }
    }

    /// How it has ended, if there is no doubt that it has.
    pub(crate) fn how_ended(&self) -> Option<How> {
        let word = self.status.as_deref();
        let how = word.and_then(end_word);
        if self.worker.ended.is_none() {
            // What the worker does now counts more than the word for the whole.
            return how.filter(|_| self.worker.now().is_none());
        }
        match (how, self.status.clone()?) {
            (Some(how), _) => Some(how),
            // An end, and a word that says the opposite.
            (None, word) if matches!(&*word, "running" | "paused") || is_wait(&word) => None,
            (None, word) => Some(How::Other(word)),
        }
    }

    /// Whether it says of itself that it's at work or paused. Then it's in one of the two lists, as long as that is so.
    pub(crate) fn says_it_is_listed(&self) -> bool {
        self.how_ended().is_none()
            && (self.worker.now().is_some()
                || matches!(self.status.as_deref(), Some("running" | "paused")))
    }

    /// Whether the word for the whole work is this one, and nothing says that it's over.
    pub(crate) fn says_itself(&self, word: &str) -> bool {
        self.worker.ended.is_none() && self.status.as_deref() == Some(word)
    }

    /// How it stands. `listed` says what the computer's own lists say about it.
    pub(crate) fn doing(&self, listed: Listed) -> Doing {
        if listed == Listed::Waiting {
            return Doing::Waiting;
        }
        let is_listed = matches!(listed, Listed::Running | Listed::Paused);
        if let (false, Some(how)) = (is_listed, self.how_ended()) {
            return Doing::Ended(how);
        }
        let runs = match self.worker.now() {
            None => false,
            Some(Doing::Running) => true,
            Some(doing) => return doing,
        };
        let status = self.status.as_deref();
        if listed == Listed::Paused || status == Some("paused") {
            return self.worker.paused();
        }
        if listed == Listed::Running {
            return Doing::Running;
        }
        if runs || status == Some("running") {
            // Whether something runs is never taken from a row that the list of running work contradicts.
            return if listed == Listed::CannotSay {
                Doing::Running
            } else {
                Doing::Unknown
            };
        }
        match &self.status {
            Some(word) if is_wait(word) => Doing::Waiting,
            // It has an end, or a word for one, and something else speaks against it.
            Some(word) if self.worker.ended.is_none() && end_word(word).is_none() => {
                Doing::Other(word.clone())
            }
            _ => Doing::Unknown,
        }
    }

    /// The time that belongs to a state.
    pub(crate) fn time(&self, doing: &Doing) -> WorkTime {
        self.worker.time(doing)
    }

    pub(crate) fn can_open(&self) -> bool {
        self.worker.transcript.is_some() || self.sessions.iter().any(|one| one.transcript.is_some())
    }

    pub(crate) fn controls_execution(&self) -> Option<Arc<str>> {
        if self.worker.ended.is_some() || self.status.as_deref().and_then(end_word).is_some() {
            return None;
        }
        self.execution.clone()
    }
}

/// A computer's explanation for a failed work or step. Keep it on one line and bound the number of characters.
pub fn failure_words(words: &str) -> Option<OwnWords> {
    let mut chars = words.trim().chars();
    let mut one: String = chars.by_ref().take(600).map(|c| {
        if c.is_control() || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            ' '
        } else {
            c
        }
    }).collect();
    if one.trim().is_empty() {
        return None;
    }
    if chars.next().is_some() {
        one.pop();
        one.push('…');
    }
    Some(one.into())
}

fn key(from: &Members<'_>) -> Option<WorkKey> {
    Some(WorkKey {
        kind: WorkKind::of(&from.text("kind")?),
        id: from.text("id")?.into(),
    })
}

/// What a word for the whole work says about its end. `None` for all that aren't surely ends.
fn end_word(status: &str) -> Option<How> {
    Some(match status {
        "done" | "completed" | "settled" | "answered" | "delivered" | "accepted" | "merged"
        | "finished" => How::Done,
        "failed" | "error" | "errored" | "rejected" => How::Failed,
        "cancelled" | "canceled" | "discarded" | "stopped" | "expired" | "abandoned" => {
            How::Stopped
        }
        "superseded" => How::Other(status.into()),
        _ => return None,
    })
}

/// The words of the contract for work that is open and stands still: it waits for a free place, was never begun, or needs
/// a decision of the Fonso that has given it away.
fn is_wait(status: &str) -> bool {
    matches!(
        status,
        "pending"
            | "open"
            | "awaiting_owner"
            | "approval"
            | "clarify"
            | "mint_pending"
            | "awaiting_rulings"
            | "awaiting_approval"
            | "awaiting_decisions"
            | "ready"
            | "parked"
    )
}

fn score(value: f64) -> Option<Score> {
    let tenths = (value * 10.0).round();
    (0.0..=f64::from(u16::MAX))
        .contains(&tenths)
        .then_some(Score {
            tenths: tenths as u16,
        })
}

/// The sessions that have worked on it, and whether the work's own one, `own`, is released.
///
/// A computer names a session here before anybody can open it. It promises that only for the one that it gives to the whole
/// work, and for those of a Sidekick, whose member stays empty until then. All others are named without a way in, because a
/// button that leads nowhere is worse than none.
fn sessions(from: &Members<'_>, own: Option<&Transcript>) -> (bool, Vec<Session>) {
    let promised = from.text("kind").as_deref() == Some("sidekick");
    let mut own_is_released = false;
    let sent = from.list("executions").unwrap_or_default().into_iter();
    let sessions = sent
        .filter_map(Members::of)
        .map(|one| {
            let its = Transcript::read(&one);
            let is_own = its.is_some() && its.as_ref() == own;
            let is_released = one.is_true("released");
            own_is_released |= is_own && is_released;
            let route = one.object("route");
            let route = |name| route.as_ref().and_then(|route| route.text(name));
            Session {
                name: one.trimmed("label").map(Into::into),
                model: route("model").map(|model| {
                    let provider = route("provider").unwrap_or_default();
                    ModelName::of(&format!("{provider}/{model}"))
                }),
                effort: route("variant").map(Into::into),
                transcript: its.filter(|_| (is_own || promised) && !is_released),
            }
        })
        .collect();
    (own_is_released, sessions)
}

/// The names under which another service can know who has worked on it.
fn worker_names(from: &Members<'_>) -> Vec<Arc<str>> {
    let own = from.object("session").and_then(|own| own.text("session"));
    let runs = from.list("executions").unwrap_or_default().into_iter();
    let runs = runs
        .filter_map(Members::of)
        .flat_map(|run| ["executionId", "rawSession", "session"].map(|name| run.text(name)));
    let names = own.into_iter().chain(runs.flatten());
    names.map(Into::into).collect()
}

fn last_execution(from: &Members<'_>) -> Option<Arc<str>> {
    let runs = from.list("executions")?;
    runs.into_iter()
        .rev()
        .filter_map(Members::of)
        .find_map(|run| run.text("executionId"))
        .filter(|id| id.starts_with("bg_") && id.len() > 3)
        .map(Into::into)
}
