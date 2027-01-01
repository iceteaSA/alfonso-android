//! Requests that aren't shown any more, each as a digest and a moment. No word of a request is in here.

use phone_approval::{Millis, Now};

use crate::events::Closed;
use crate::limits::CLOSED;
use crate::turn::Turn;

/// Until when each of them is remembered, on the steady clock.
#[derive(Debug, Default)]
pub(crate) struct Marks(Vec<(String, Millis)>);

impl Marks {
    /// Takes in what the last run of the app has left. The time of day is all that goes on between two runs. If it has jumped
    /// back, nothing is remembered for longer than it could be right.
    pub fn new(closed: Vec<Closed>, now: Now) -> Self {
        // One whose time is over stays until the first event. Then a list without it is given out, and it's gone for good.
        let its = closed.into_iter().map(|one| {
            let left = one.until.saturating_sub(now.real).clamp(0, CLOSED);
            (one.id, now.steady.saturating_add(left))
        });
        Self(its.collect())
    }

    pub fn add(&mut self, mark: &str, until: Millis) {
        match self.0.iter_mut().find(|(there, _)| there == mark) {
            Some((_, its)) => *its = until.max(*its),
            None => self.0.push((mark.to_owned(), until)),
        }
    }

    pub fn has(&self, mark: &str) -> bool {
        self.0.iter().any(|(there, _)| there == mark)
    }

    /// Removes expired marks without scheduling a wake-up to remove them.
    pub fn forget_at(&mut self, now: Millis) {
        self.0.retain(|(_, until)| now < *until);
    }

    pub fn remove(&mut self, mark: &str) -> bool {
        let before = self.0.len();
        self.0.retain(|(there, _)| there != mark);
        self.0.len() != before
    }

    /// Forgets those whose time has come. Returns whether there was one.
    pub fn settle(&mut self, turn: &mut Turn) -> bool {
        let before = self.0.len();
        self.0.retain(|(_, until)| !turn.has_come(*until));
        self.0.len() != before
    }

    /// As it's kept while the app doesn't run.
    pub fn to_keep(&self, now: Now) -> Vec<Closed> {
        let its = self.0.iter().map(|(mark, until)| Closed {
            id: mark.clone(),
            until: now.real.saturating_add(until.saturating_sub(now.steady)),
        });
        its.collect()
    }
}
