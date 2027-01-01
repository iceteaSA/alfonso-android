//! Which of the two files each thing belongs in.

use std::collections::BTreeSet;

use phone_merge::{ComputerKey, FonsoId, RoomId, SavedMemory};
use phone_views::{
    BellOrder, BoardSeen, FilterValue, KeptBoard, KeptRoom, Millis, Part, StoreAction,
};

use crate::library::SealedAddition;
use crate::words::Words;

/// Takes apart what one [`Output`](phone_views::Output) wants stored. What the person has chosen goes into `sent.db`, and
/// what can be read again from the computers into `cache.db`.
///
/// Write both. They go into two files on two threads, and neither waits for the other.
#[must_use = "what isn't written is gone, because the pages name each thing once"]
pub fn sort(actions: Vec<StoreAction>) -> (ForSent, ForCache) {
    let mut sent = ForSent::default();
    let mut cache = ForCache::default();
    for action in actions {
        match action {
            // The words that others wait for an answer to are never on the disk.
            StoreAction::Part {
                part: Part::Questions | Part::Approvals,
                ..
            } => {}
            StoreAction::Part {
                computer,
                part,
                body,
            } => cache.0.push(CacheAction::Part(computer, part, body)),
            StoreAction::LastAnswer { computer, at } => {
                cache.0.push(CacheAction::LastAnswer(computer, at));
            }
            StoreAction::Forget(computer) => {
                sent.forget.push(computer.clone());
                cache.0.push(CacheAction::Forget(computer));
            }
            StoreAction::Memory(memory) => cache.0.push(CacheAction::Memory(memory)),
            StoreAction::Board(kept) => cache.0.push(CacheAction::Board(kept)),
            StoreAction::BoardSeen {
                computer,
                fonso,
                seen,
            } => cache.0.push(CacheAction::BoardSeen(computer, fonso, seen)),
            StoreAction::ForgetBoard(fonso) => cache.0.push(CacheAction::ForgetBoard(fonso)),
            StoreAction::Room(kept) => cache.0.push(CacheAction::Room(kept)),
            StoreAction::RoomUsed { room, used } => {
                cache.0.push(CacheAction::RoomUsed(room, used));
            }
            StoreAction::ForgetRoom(room) => cache.0.push(CacheAction::ForgetRoom(room)),
            StoreAction::Dock { order, chosen } => sent.dock = Some((order, chosen)),
            StoreAction::BellOrder(order) => sent.bell_order = Some(order),
            StoreAction::DockFilter(filter) => sent.filter = Some(filter),
        }
    }
    (sent, cache)
}

/// What [`Sent::write_settings`](crate::Sent::write_settings) takes.
#[derive(Clone, Debug, Default, PartialEq)]
#[must_use = "the pages name each thing once"]
pub struct ForSent {
    pub(crate) dock: Option<(Vec<FonsoId>, Option<FonsoId>)>,
    pub(crate) bell_order: Option<BellOrder>,
    pub(crate) filter: Option<BTreeSet<FilterValue>>,
    pub(crate) forget: Vec<ComputerKey>,
    pub(crate) stays: Vec<(Words, ComputerKey)>,
    pub(crate) addition: Option<SealedAddition>,
}

impl ForSent {
    /// The same, and with the end of the pairing, in one step, the wish to take its addition to the account back.
    pub fn with_addition(mut self, addition: Option<SealedAddition>) -> Self {
        self.addition = addition;
        self
    }

    /// Whether there is nothing to write.
    pub fn is_empty(&self) -> bool {
        // Words that stay change nothing by themselves.
        self.dock.is_none()
            && self.bell_order.is_none()
            && self.filter.is_none()
            && self.forget.is_empty()
    }

    /// Keeps words that would go with an unpaired computer, because their Fonso, room or question is on another one now.
    ///
    /// Before writing a [`StoreAction::Forget`], ask [`Sent::words_on`](crate::Sent::words_on) what there is, and call this
    /// for each that has moved. It's written in the same transaction as the deletion. What isn't named here is deleted.
    pub fn stays(&mut self, words: Words, on: ComputerKey) {
        self.stays.push((words, on));
    }
}

/// What [`Cache::write`](crate::Cache::write) takes.
#[derive(Clone, Debug, Default, PartialEq)]
#[must_use = "the pages name each thing once"]
pub struct ForCache(pub(crate) Vec<CacheAction>);

impl ForCache {
    /// Whether there is nothing to write.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// One change of `cache.db`. They are done in their order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CacheAction {
    Part(ComputerKey, Part, Vec<u8>),
    LastAnswer(ComputerKey, Millis),
    Forget(ComputerKey),
    Memory(SavedMemory),
    Board(KeptBoard),
    BoardSeen(ComputerKey, FonsoId, BoardSeen),
    ForgetBoard(FonsoId),
    Room(KeptRoom),
    RoomUsed(RoomId, i64),
    ForgetRoom(RoomId),
}
