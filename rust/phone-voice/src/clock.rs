//! The time, and when somebody has to wake us.

use chat_outbox::{Millis, Now};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Clock {
    pub now: Now,
    /// The next moment at which something is due.
    pub wake: Option<Millis>,
    /// Nothing else has happened than that time has passed.
    pub is_tick: bool,
}

impl Clock {
    pub fn new(now: Now) -> Self {
        Self {
            now,
            // There can be something to do from the first moment on.
            wake: Some(now.steady),
            is_tick: false,
        }
    }

    /// Whether this moment has come. If it hasn't, somebody has to wake us then.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// The same for the end of something that can still get its answer. Android can stop the app for a while, and then the
    /// answer and the end of the wait for it come together. So only a tick, which comes last, says that it's over.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            self.wake = Some(until);
        }
        self.is_tick
    }

    /// Whether there is no pause any more.
    pub fn is_free(&mut self, pause: upload_pieces::Pause) -> bool {
        let until = pause.until(self.now.steady);
        until.is_none_or(|until| self.has_come(until))
    }
}
