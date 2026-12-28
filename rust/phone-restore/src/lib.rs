//! A computer's restore and its to-do list, for as long as that computer's page is open.

mod reading;
mod view;

use phone_causes::Reasons;
use phone_wire::restore as wire;

pub use view::{Bytes, Card, Notice, Part, PartState, Phase, Run, State, Task};

/// How the connected computer can keep the card up to date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// There is only a single reading on open or foreground.
    Read,
    /// The computer sends whole snapshots while watched.
    Watch,
}

/// What the page needs from its computer.
#[derive(Debug, PartialEq, Eq)]
pub enum Order {
    /// Ask for one snapshot.
    Read,
    /// Open the one status watch.
    Watch,
    /// Give up the current reading or watch.
    Stop,
    /// Submit the person's desired tick through the computer's lane of changes.
    Tick {
        /// Identifies this tap when it ends.
        number: u64,
        /// The row the person pressed.
        id: String,
        /// The tick to send.
        done: bool,
    },
}

/// What became of a submitted tick.
#[derive(Debug)]
pub enum End {
    /// The computer took the tick.
    Done,
    /// The tick never left.
    NotSent,
    /// There is no longer a matching row or run.
    Stale,
    /// The computer refused, with optional causes and diagnostic message.
    Refused(Option<Reasons>, Option<String>),
    /// The answer was lost and the tick may have arrived.
    MayHaveRun,
}

#[derive(Debug)]
enum Problem {
    NotSent,
    Refused(Option<Reasons>, Option<String>),
    MayHaveRun,
}

#[derive(Debug)]
struct Tick {
    number: u64,
    run: Option<String>,
    id: String,
    done: bool,
    flying: bool,
}

/// The rules of one open computer page. The caller cancels its reading when it closes the page.
#[derive(Debug, Default)]
pub struct Restore {
    source: Option<Source>,
    reading: Option<Source>,
    wake: Option<i64>,
    refresh: bool,
    read_through: u64,
    can_tick: bool,
    status: wire::Status,
    progress: Option<(String, Bytes)>,
    shown_bytes: Option<Bytes>,
    drop_retained: bool,
    ticks: Vec<Tick>,
    last_tick: u64,
    problem: Option<Problem>,
}

impl Restore {
    /// Orders a tick only for a row of this card, and only on a connection that offers the change.
    pub fn tick(&mut self, id: String, done: bool) -> Option<Order> {
        let todo = self.status.todo.as_ref()?;
        let mut rows = todo.rows.iter().filter(|row| row.id.as_ref() == Some(&id));
        let row = rows.next()?;
        // An ambiguous id can't say which row would change.
        if rows.next().is_some() || self.done(todo.run.as_deref(), row) == Some(done) {
            return None;
        }
        if self.source.is_none() || !self.can_tick {
            self.problem = Some(Problem::NotSent);
            return None;
        }
        self.problem = None;
        self.last_tick += 1;
        self.ticks.push(Tick {
            number: self.last_tick,
            run: todo.run.clone(),
            id: id.clone(),
            done,
            flying: true,
        });
        Some(Order::Tick {
            number: self.last_tick,
            id,
            done,
        })
    }

    /// Reconcile with a reading made after the last reply, not with a watch frame already on its way.
    pub fn tapped(&mut self, number: u64, end: End) -> Vec<Order> {
        let Some(index) = self
            .ticks
            .iter()
            .position(|tick| tick.number == number && tick.flying)
        else {
            return Vec::new();
        };
        let tick = &mut self.ticks[index];
        let still_here = self.status.todo.as_ref().is_some_and(|todo| {
            tick.run == todo.run
                && todo
                    .rows
                    .iter()
                    .any(|row| row.id.as_ref() == Some(&tick.id))
        });
        let latest = !self.ticks[index + 1..].iter().any(|later| {
            let tick = &self.ticks[index];
            later.run == tick.run && later.id == tick.id
        });
        if matches!(end, End::Done | End::MayHaveRun) {
            self.ticks[index].flying = false;
        } else {
            self.ticks.remove(index);
        }
        if still_here && latest {
            match end {
                End::Done => {}
                End::NotSent => self.problem = Some(Problem::NotSent),
                End::Stale => self.drop_retained = true,
                End::Refused(reasons, message) => {
                    self.problem = Some(Problem::Refused(reasons, message));
                }
                End::MayHaveRun => self.problem = Some(Problem::MayHaveRun),
            }
        }
        if self.ticks.iter().any(|tick| tick.flying) {
            return Vec::new();
        }
        self.reread()
    }

    fn done(&self, run: Option<&str>, row: &wire::Task) -> Option<bool> {
        self.ticks
            .iter()
            .rev()
            .find(|tick| tick.run.as_deref() == run && row.id.as_ref() == Some(&tick.id))
            .map(|tick| tick.done)
            .or(row.done)
    }
}
