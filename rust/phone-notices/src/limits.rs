//! How much is taken from outside, and how long is waited.

use phone_views::Millis;

/// A list is read again when its watch has said nothing for so long. A quiet watch doesn't show that its service hangs.
pub(crate) const QUIET: Millis = 60_000;

/// The pause after a failure, and the longest one. It doubles with each failure.
pub(crate) const FIRST_PAUSE: Millis = 5_000;
pub(crate) const LONGEST_PAUSE: Millis = 60_000;

/// A watch that has stood for so long was fine, whatever has ended it.
pub(crate) const STOOD: Millis = 60_000;

/// A whole answer in bytes.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;

/// An id, a key, a cursor, an address or a path in bytes. They are only compared and sent back, so one that is longer is none.
pub(crate) const ID: usize = 4_096;

/// So many notices of one page count. It's the most that a computer sends.
pub(crate) const ROWS: usize = 200;

/// So many unread notices of one computer are named when the person has read all of them. An older one has to hear each by itself.
pub(crate) const NAMED: usize = ROWS;

/// So many mutes of one computer.
pub(crate) const MUTES: usize = 200;

/// So many older notices are held of each computer beside its newest page.
pub(crate) const OLDER: usize = 200;

/// The search for one notice gives up after so many pages, whatever their cursors say.
pub(crate) const PAGES: u32 = 200;

/// The attachments of one notice.
pub(crate) const ATTACHMENTS: usize = 20;

/// A title, and what somebody says about the end of a thing, in characters.
pub(crate) const TITLE: usize = 1_000;

/// A body in characters.
pub(crate) const BODY: usize = 20_000;

/// What the list shows of a body, in characters. It has two or three lines for it.
pub(crate) const EXCERPT: usize = 500;

/// A name in characters.
pub(crate) const NAME: usize = 200;

/// So many unread notices stand above the rest of the bell.
pub(crate) const FIRST_UNREAD: usize = 3;
