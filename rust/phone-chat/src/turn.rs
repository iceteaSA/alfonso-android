//! What every part of a chat needs while one event is handled: the time, how the computers stand, and the way out.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_link::Patience;

use crate::events::{Address, ComputerId, Life, Millis, Now, Number, Output, Service, Session};

pub(crate) const SECOND: Millis = 1_000;

/// A request that is open for so long shows, and asks for a look at the link, and again after as long.
pub(crate) const LONG: Millis = 10 * SECOND;

/// The wait after a failure: one second, then twice as long each time, up to a minute.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pause(Millis);

impl Default for Pause {
    fn default() -> Self {
        Self(SECOND)
    }
}

impl Pause {
    pub fn next(&mut self) -> Millis {
        let now = self.0;
        self.0 = (self.0 * 2).min(60 * SECOND);
        now
    }
}

/// A computer, as far as chats care.
#[derive(Debug, Default)]
pub(crate) struct Computer {
    /// What the phone calls it. `None` until somebody has said it.
    pub name: Option<Arc<str>>,
    pub session: Option<Session>,
    pub answers: bool,
    pub refuses_phone: bool,
    pub retry_available: bool,
    /// Whether it gives files to this phone.
    pub files: phone_display::FileReader,
    patience: BTreeMap<Service, Patience>,
    /// When something last came from it.
    pub heard: Millis,
    /// When its link was last looked at because of a reply that stood still.
    pub looked: Millis,
}

impl Computer {
    pub fn set_session(&mut self, session: Option<Session>) {
        self.session = session;
        self.retry_available = false;
        self.be_quick();
    }

    /// Every service gets as little time as at first.
    pub fn be_quick(&mut self) {
        self.patience.clear();
    }

    /// How long a service may take. The chat and the pages beside it learn it together.
    pub fn patience(&mut self, service: Service) -> &mut Patience {
        self.patience.entry(service).or_default()
    }
}

/// One event being handled.
pub(crate) struct Turn<'a> {
    pub now: Now,
    pub computers: &'a mut BTreeMap<ComputerId, Computer>,
    pub last_number: &'a mut u64,
    pub out: &'a mut Output,
}

impl Turn<'_> {
    pub fn number(&mut self) -> Number {
        *self.last_number += 1;
        Number(*self.last_number)
    }

    pub fn session(&self, at: Option<&Address>) -> Option<(ComputerId, Session)> {
        let computer = at?.computer?;
        Some((computer, self.computers.get(&computer)?.session?))
    }

    pub fn heard(&mut self, at: Option<&Address>) {
        if let Some(id) = at.and_then(|at| at.computer) {
            self.heard_of(id);
        }
    }

    /// Something has come from this computer.
    pub fn heard_of(&mut self, id: ComputerId) {
        let now = self.now.display;
        if let Some(computer) = self.computers.get_mut(&id) {
            computer.heard = now;
            self.sign(Life::Heard(id));
        }
    }

    pub fn sign(&mut self, sign: Life) {
        if !self.out.signs.contains(&sign) {
            self.out.signs.push(sign);
        }
    }
}
