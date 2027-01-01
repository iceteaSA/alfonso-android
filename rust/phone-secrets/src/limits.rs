//! How much of anything is taken from outside, how long a field may be, and every span of time.

use phone_merge::Millis;

/// A whole answer in bytes. Nobody has a thousand secrets, and a thousand would be one megabyte.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;
/// The rows of one list, and the permissions of one row. What is over it is counted and said, never dropped without a word.
pub(crate) const ROWS: usize = 2_000;
/// An id in bytes.
pub(crate) const ID: usize = 1_024;
/// A text that the person reads, in characters.
pub(crate) const TEXT: usize = 500;
/// The methods of an automation's permission.
pub(crate) const METHODS: usize = 32;
/// The text of a search in characters, and its words.
pub(crate) const SEARCH: usize = 200;
pub(crate) const WORDS: usize = 16;
/// Secrets of which is remembered that they were kept on one computer. With more, the oldest are forgotten.
pub(crate) const KEPT: usize = 200;
/// Sentences on the page about something that has ended.
pub(crate) const SAID: usize = 20;

// The vault's own numbers, in bytes. Its contract has the same ones.

/// The name of a secret.
pub(crate) const NAME: usize = 64;
/// The name of a header or of a query parameter.
pub(crate) const PLACE_NAME: usize = 64;
/// The place in a JSON body.
pub(crate) const POINTER: usize = 256;
/// The user of "Sign in with this token".
pub(crate) const SIGN_IN_USER: usize = 128;
/// The user name of a login.
pub(crate) const USER: usize = 256;
/// A password.
pub(crate) const PASSWORD: usize = 1_024;
/// A key.
pub(crate) const KEY: usize = 8_192;
/// What is sealed, with the sixteen bytes that the seal adds.
pub(crate) const CIPHERTEXT: usize = 16_384;

/// **A rule for the person:** a computer that hasn't confirmed a "Revoke" for so long is named, and "Revoke" is there again.
pub(crate) const CONFIRMS: Millis = 10 * 60 * 1_000;
