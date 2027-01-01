//! The one loop. It waits for messages and gives them to [`Work`], and nobody waits for it.

use std::sync::Arc;
use std::sync::mpsc::Receiver;

use crate::clock::{Alarm, Clock, Moment};
use crate::shared::Shared;
use crate::work::{Message, Work};

/// So many messages are taken before the pages get their batches. A driver that has a lot to say mustn't keep the person
/// waiting for all of it.
const AT_ONCE: usize = 64;

pub(crate) struct WorkLoop {
    pub work: Work,
    pub messages: Receiver<Message>,
    pub shared: Arc<Shared>,
    pub clock: Arc<dyn Clock>,
    /// Rings when the time of a test has come.
    pub alarm: Arc<Alarm>,
}

impl WorkLoop {
    /// Works until the core ends.
    pub fn run(mut self) {
        // The first page says that the app is starting. That can't wait for the storage, which is what takes the time.
        self.turn(None);
        while !self.shared.has_ended() {
            let first = self.wait();
            self.turn(first);
        }
    }

    /// The next message. `None` when the time has come to look without one.
    fn wait(&self) -> Option<Message> {
        let until = self.work.wake_at().map(Moment::Steady);
        let sleep = until.and_then(|until| self.clock.sleep(until, &self.alarm));
        let message = match sleep {
            Some(sleep) => self.messages.recv_timeout(sleep).ok(),
            None => self.messages.recv().ok(),
        };
        self.clock.is_up(&self.alarm);
        message
    }

    /// Whether [`turn`](Self::turn) has something to do without a message.
    pub fn is_due(&self) -> bool {
        let now = self.clock.now().steady;
        self.work.wake_at().is_some_and(|at| at <= now)
    }

    /// One turn: takes everything that waits, and then hands out what has come of it, once. So a burst of notices makes
    /// one batch.
    pub fn turn(&mut self, mut first: Option<Message>) {
        let mut capped = true;
        for _ in 0..AT_ONCE {
            // The time before the look into the list. Android can stop the app between any two lines here, for an hour. If
            // the return of the person is what waits afterwards, it's found first, and a timer that is long over only
            // when nothing waits.
            let looked = self.clock.now();
            let message = first.take().or_else(|| self.messages.try_recv().ok());
            if self.shared.has_ended() {
                return;
            }
            let Some(message) = message else {
                capped = false;
                if self.work.wake_at().is_some_and(|at| at <= looked.steady) {
                    self.work.tick(looked);
                }
                break;
            };
            self.work.take(message, self.clock.now());
        }
        self.work.finish(capped);
        self.shared.ran(self.clock.now().awake);
    }
}
