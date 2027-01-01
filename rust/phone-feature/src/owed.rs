//! Small things that a computer only has to hear some time, for a feature whose page shows them as done at once.

use std::sync::Arc;

use phone_changes::Owed;
use phone_link::ComputerId;
use phone_views::{ComputerKey, Millis};

/// Something small that the person has done, for a page to lay over what the computer has said.
///
/// **The page decides for how long.** A sender can bring back a notice under the same id: it's unread once more, also after the person has
/// put it away. So what the computer has heard counts only for what it knew then, and [`is_heard`](Self::is_heard) says from when on that is.
/// What it hasn't heard counts for everything. That goes for a notice that was brought back meanwhile, too: the tap names no version, so the
/// computer puts it away once more as soon as it arrives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwedThere {
    /// The computer.
    pub computer: ComputerKey,
    /// What.
    pub what: Owed,
    /// The computer has it. Its list may not say so yet.
    pub is_heard: bool,
}

/// A computer has refused such a thing. Nothing of it counts any more, and the page shows what the computer said last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotOwed {
    /// Rises by one with each refusal since the start of the core, so that two of them that say the same are told apart.
    pub nth: u64,
    /// The computer.
    pub computer: ComputerKey,
    /// What it has refused.
    pub what: Owed,
    /// With which code.
    pub code: Arc<str>,
}

/// So many refusals stand in the [facts](crate::Facts::not_owed), the newest ones.
pub const REFUSALS_KEPT: usize = 16;

/// Whether a feature may [order](crate::Order::Owes) this. The rest of what a computer is owed is the core's own.
pub fn may_be_ordered(what: &Owed) -> bool {
    is_about_a_notice(what) || matches!(what, Owed::PostSettled { .. })
}

/// Whether it stands in the [facts](crate::Facts::owed) until the computer's list says the same.
pub fn is_about_a_notice(what: &Owed) -> bool {
    matches!(
        what,
        Owed::NoticeRead { .. }
            | Owed::NoticesRead(_)
            | Owed::NoticeDismissed { .. }
            | Owed::NoticeMuted { .. }
    )
}

/// What a computer's list of notices says about those that have come as alerts. See [`Order::SawNotices`](crate::Order::SawNotices).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SawNotices {
    /// The computer.
    pub computer: ComputerId,
    /// When the list was asked for, on the steady clock. It may be too early, and never too late.
    pub asked: Millis,
    /// Those in it that don't wait for the person any more.
    pub settled: Vec<i64>,
    /// Those in it that wait, and those of which nobody can say it.
    pub waiting: Vec<i64>,
    /// A notice that has changed at this moment or later, by the computer's clock, would stand in it. [`Millis::MIN`] when no older page
    /// follows. `None` when something in it can't be read, so that nobody can say what is missing.
    pub back_to: Option<Millis>,
}
