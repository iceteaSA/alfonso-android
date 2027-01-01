//! Every number.

use phone_merge::Millis;

/// So many rows of each list are asked for at once.
pub(crate) const PAGE: u32 = 50;

/// The lists are read again so long after the last reading has ended.
pub(crate) const AGAIN: Millis = 30_000;

/// Of so many reviews it's kept what the person has seen of them, and of so many documents that they were opened.
pub(crate) const SEEN: usize = 300;

/// Neither of the two lists takes more bytes than this. The ids are of different lengths, and a usual entry takes 80 bytes with all that
/// belongs to it. Both are read at each start of the app, so together they stay below 50 kB.
pub const ROOM: usize = 24 * 1_024;
