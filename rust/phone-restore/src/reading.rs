use phone_wire::restore as wire;

use crate::{Bytes, Order, Problem, Restore, Source};

const PAUSE: i64 = 5_000;

impl Restore {
    /// The connection or its offered operations changed. An unknown catalog does not erase the last reading.
    pub fn connection(
        &mut self,
        source: Option<Source>,
        read_withdrawn: bool,
        can_tick: bool,
        new_session: bool,
    ) -> Vec<Order> {
        self.can_tick = can_tick;
        if read_withdrawn {
            self.status = wire::Status::default();
            self.progress = None;
            self.shown_bytes = None;
            self.ticks.clear();
            self.problem = None;
            self.refresh = false;
            self.drop_retained = false;
        }
        if self.source == source && !new_session {
            return Vec::new();
        }
        self.source = source;
        self.wake = None;
        let mut orders = self.stop();
        orders.extend(self.start());
        orders
    }

    /// The next retry, if the watch ended or an authoritative rereading failed.
    pub fn wake_at(&self) -> Option<i64> {
        self.wake
    }

    /// Retry a reading or reopen the watch after its pause.
    pub fn wake(&mut self, now: i64) -> Option<Order> {
        if self.wake.is_some_and(|at| at <= now) {
            self.wake = None;
            return self.start();
        }
        None
    }

    /// Pause after an ended watch rather than immediately opening another that may also fail.
    pub fn watch_ended(&mut self, now: i64) {
        self.reading = None;
        self.wake = Some(now.saturating_add(PAUSE));
    }

    /// Apply a whole status received from the current watch.
    pub fn frame(&mut self, bytes: &[u8]) {
        if let Ok(status) = wire::read(bytes)
            && status.is_snapshot
        {
            self.snapshot(status, None);
        }
    }

    /// Apply a reading, which may be the fresh snapshot needed to settle a tick.
    pub fn answered(&mut self, bytes: Option<&[u8]>, now: i64) -> Option<Order> {
        self.reading = None;
        let status = bytes
            .and_then(|bytes| wire::read(bytes).ok())
            .filter(|status| status.is_snapshot);
        if let Some(status) = status {
            self.snapshot(status, self.refresh.then_some(self.read_through));
            self.refresh = false;
            if self.source == Some(Source::Watch) {
                return self.start();
            }
        } else if self.refresh {
            self.wake = Some(now.saturating_add(PAUSE));
        }
        None
    }

    /// A tap from an earlier opening of the same computer can finish after this page starts reading.
    pub fn reread(&mut self) -> Vec<Order> {
        self.refresh = true;
        self.wake = None;
        let mut orders = self.stop();
        orders.extend(self.start());
        orders
    }

    fn start(&mut self) -> Option<Order> {
        let source = self.source?;
        let source = if self.refresh {
            // Only settle intents whose answer could already be reflected in this read.
            self.read_through = self
                .ticks
                .iter()
                .find(|tick| tick.flying)
                .map_or(self.last_tick, |tick| tick.number - 1);
            Source::Read
        } else {
            source
        };
        self.reading = Some(source);
        Some(match source {
            Source::Read => Order::Read,
            Source::Watch => Order::Watch,
        })
    }

    fn stop(&mut self) -> Vec<Order> {
        self.reading
            .take()
            .map(|_| Order::Stop)
            .into_iter()
            .collect()
    }

    fn snapshot(&mut self, mut status: wire::Status, through: Option<u64>) {
        let run = status.run.as_ref().and_then(|run| run.id.as_ref());
        self.shown_bytes = status.run.as_ref().and_then(Bytes::sum);
        if let Some(run) = run {
            if self.progress.as_ref().is_some_and(|(id, _)| id != run) {
                self.progress = None;
            }
            if let Some(bytes) = self.shown_bytes {
                let old = self.progress.as_ref().map_or(bytes, |(_, old)| *old);
                let bytes = Bytes {
                    done: old.done.max(bytes.done),
                    total: old.total.max(bytes.total),
                };
                self.progress = Some((run.clone(), bytes));
                self.shown_bytes = Some(bytes);
            }
        }

        let same_todo = self.status.todo.as_ref().is_some_and(|old| {
            run.is_none_or(|run| {
                old.run
                    .as_ref()
                    .or_else(|| self.status.run.as_ref().and_then(|run| run.id.as_ref()))
                    == Some(run)
            })
        });
        if status.todo.is_none() && same_todo && !(self.drop_retained && through.is_some()) {
            // A completed list no longer comes from the computer; keep it only for this opening.
            status.todo = self.status.todo.take().map(|mut todo| {
                if through.is_some() || !self.ticks.iter().any(|tick| tick.run == todo.run) {
                    for row in &mut todo.rows {
                        row.done = Some(true);
                    }
                }
                todo
            });
        }
        if let Some(through) = through {
            self.ticks
                .retain(|tick| tick.flying || tick.number > through);
            self.drop_retained = false;
            // This reading says what became of the tick whose answer was lost.
            if matches!(self.problem, Some(Problem::MayHaveRun)) {
                self.problem = None;
            }
        }
        self.status = status;
    }
}
