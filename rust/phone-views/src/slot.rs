//! Which reading of a part counts, and whether another one is needed.

/// The readings of one part of one computer.
///
/// A need is remembered as the moment it came up, counted in readings begun. Only a reading that began later settles it:
/// an older one may have been answered from what the computer knew before.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Slot {
    /// The last reading begun, while its answer is awaited.
    open: Option<u64>,
    /// All readings up to this number are too old.
    needed_after: Option<u64>,
    /// The caller has begun with this part, by a reading or by a watch.
    started: bool,
    /// The computer has answered it since the app was started.
    answered: bool,
}

impl Slot {
    /// `number` is that of the reading, and higher than all before.
    pub(crate) fn begin(&mut self, number: u64) {
        self.open = Some(number);
        self.started = true;
    }

    pub(crate) fn watched(&mut self) {
        self.started = true;
    }

    pub(crate) fn awaits(&self, number: u64) -> bool {
        self.open == Some(number)
    }

    /// The reading awaited was begun after the one with this number.
    pub(crate) fn awaits_later(&self, number: u64) -> bool {
        self.open.is_some_and(|open| open > number)
    }

    pub(crate) fn open(&self) -> bool {
        self.open.is_some()
    }

    /// The reading awaited has been answered, as a whole.
    pub(crate) fn settle(&mut self) {
        if let Some(number) = self.open.take()
            && self.needed_after.is_some_and(|after| number > after)
        {
            self.needed_after = None;
        }
        self.answered = true;
    }

    /// The whole part has come by itself, over its watch.
    pub(crate) fn settle_by_watch(&mut self) {
        self.needed_after = None;
        self.answered = true;
    }

    /// The reading awaited will not be answered, so what it was for is still needed. `last` is the number of the last
    /// reading begun anywhere.
    pub(crate) fn fail(&mut self, last: u64) {
        self.open = None;
        self.need(last);
    }

    /// What is held isn't enough from now on.
    pub(crate) fn need(&mut self, last: u64) {
        self.needed_after = Some(last);
    }

    /// Whether a reading is needed and none that will do is under way.
    pub(crate) fn is_needed(&self) -> bool {
        self.needed_after
            .is_some_and(|after| self.open.is_none_or(|open| open <= after))
    }

    pub(crate) fn started(&self) -> bool {
        self.started
    }

    pub(crate) fn answered(&self) -> bool {
        self.answered
    }
}
