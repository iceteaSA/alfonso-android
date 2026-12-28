//! What goes in and what comes out.

use phone_changes::{ComputerId, OpenResets, SavedReset, UseSavedReset};
use phone_merge::{ComputerKey, Millis};

use crate::rows::{AccountKey, ResetKind};

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// Its number in `phone-changes`.
    pub number: ComputerId,
    /// There is a session with it.
    pub is_here: bool,
    /// What it can do, by its list of operations. `None` as long as that isn't known.
    pub offers: Option<Offers>,
}

/// Which operations of Usage Limits a computer has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offers {
    /// `usage.get`.
    pub reading: bool,
    /// `usage.watch`.
    pub watch: bool,
    /// `usage.use_saved_reset`.
    pub reset: bool,
}

/// One reading, from [`Order::Read`] to [`Event::Read`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadId(pub(crate) u64);

/// One watch, from [`Order::Watch`] to [`Event::WatchEnded`] or [`Order::Unwatch`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WatchId(pub(crate) u64);

/// One hold, from [`Order::UseReset`] to [`Event::ResetEnded`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HoldId(pub(crate) u64);

/// Something that has happened. One about a reading, a watch or a hold that is over changes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The paired computers in the order of pairing, whenever something about one of them has changed. One that isn't among them any more
    /// takes its numbers with it.
    Computers(Vec<Computer>),
    /// Whether the person sees the page or the one of an account. Nothing is read or watched while they don't.
    InFront(bool),
    /// Whether a finger is on the page. Then nothing jumps.
    Touched(bool),
    /// The person has opened the page of this account.
    Open(AccountKey),
    /// The page of the account is closed.
    Close,
    /// The person wants everything read now.
    Refresh,
    /// How a reading has ended. Each [`Order::Read`] gets exactly one end.
    Read(ReadId, Came),
    /// A watch has told that something has changed. What it says doesn't matter.
    Noticed(WatchId),
    /// A watch has ended by itself, or couldn't be opened.
    WatchEnded(WatchId),
    /// The person has held the button of this saved reset for as long as it takes.
    Held {
        /// The account.
        account: AccountKey,
        /// The kind of the row. `None` for a row without one.
        kind: Option<ResetKind>,
    },
    /// All uses of saved resets that aren't settled, by [`Changes::resets`](phone_changes::Changes::resets). At the start, and whenever
    /// they have changed.
    Resets(OpenResets),
    /// How a hold has ended. Each [`Order::UseReset`] gets exactly one end.
    HoldEnded {
        /// The hold.
        id: HoldId,
        /// Its end.
        end: HoldEnd,
        /// What isn't settled after it.
        open: OpenResets,
    },
    /// Nothing but the time. To be sent when [`Quotas::wake_at`](crate::Quotas::wake_at) has come, after everything else that waits.
    Tick,
}

/// How a reading has ended.
#[derive(Clone, PartialEq, Eq)]
pub enum Came {
    /// With this answer.
    Answer(Vec<u8>),
    /// There is none, or the computer has refused.
    NoAnswer,
}

/// How a hold has ended.
#[derive(Clone, PartialEq, Eq)]
pub enum HoldEnd {
    /// The computer has given this answer.
    Answer(Vec<u8>),
    /// The computer has refused.
    Refused {
        /// Its code.
        code: String,
        /// The detail beside it, as JSON.
        detail: Option<Vec<u8>>,
        /// The computer's message, for diagnostics when the app has only general words.
        message: Option<String>,
    },
    /// Surely nothing of this hold has reached the computer.
    NotSent,
    /// The storage couldn't write its line, so nothing was sent.
    NotStored {
        /// The storage is full.
        is_full: bool,
    },
    /// Nobody knows what became of it.
    NotKnown,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Call `usage.get` of this computer, without parameters. It answers from its memory.
    Read {
        /// The number of this reading.
        id: ReadId,
        /// The computer.
        computer: ComputerKey,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },
    /// Open `usage.watch` at this computer, without parameters.
    Watch {
        /// The number of this watch.
        id: WatchId,
        /// The computer.
        computer: ComputerKey,
    },
    /// Close this watch. Nothing is to be reported of it any more. It may have ended with its session already.
    Unwatch(WatchId),
    /// Give this tap to `phone-changes`, with a command of its own for each hold.
    UseReset {
        /// The number of this hold.
        id: HoldId,
        /// The computer.
        computer: ComputerKey,
        /// The tap.
        tap: UseSavedReset,
    },
    /// The person has read [`NobodyKnows`](crate::ResetOutcome::NobodyKnows) of this one. Give it to `phone-changes` as
    /// [`ResetIsRead`](phone_changes::Event::ResetIsRead), or it's said again after the next start.
    ResetIsRead(SavedReset),
}

/// Without the answer, which has names in it.
impl std::fmt::Debug for Came {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Answer(body) => write!(f, "Answer({} bytes)", body.len()),
            Self::NoAnswer => f.write_str("NoAnswer"),
        }
    }
}

/// Without the answer and the detail, which can have the provider's words in them.
impl std::fmt::Debug for HoldEnd {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Answer(body) => write!(f, "Answer({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::NotSent => f.write_str("NotSent"),
            Self::NotStored { is_full } => write!(f, "NotStored(full: {is_full})"),
            Self::NotKnown => f.write_str("NotKnown"),
        }
    }
}
