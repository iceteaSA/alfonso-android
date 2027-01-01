//! A change of a page that this app has beside its core. Nobody here knows what it does.
//!
//! What its call says and what an answer means is known to that page alone. Here it only goes its way like every other tap: with a
//! line, in its lane, and once.

use serde_json::Value;
use serde_json::value::RawValue;

use crate::ends::Done;
use crate::events::{Call, Millis};
use crate::lanes::Order;
use crate::limits::{LONGEST_CHECK, SECOND};
use crate::reading::Read;
use crate::table::Stamp;

/// Changes something as such a page wants it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfAFeature {
    /// The call. It goes as it is.
    pub call: Call,
    /// Which other changes it has to wait for.
    pub order: Order,
    /// So long the computer waits for its owner, when it asks them before it answers. Never more than five minutes.
    pub check: Option<Millis>,
    /// The feature needs a new tap for every attempt, even if this one never reaches the computer.
    pub once: bool,
}

impl OfAFeature {
    /// One send gets at most this much time.
    pub(crate) fn send(&self) -> Millis {
        let check = self.check.unwrap_or(20 * SECOND);
        check.clamp(SECOND, LONGEST_CHECK)
    }

    /// Never used, because the call goes as it is.
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        Value::Null
    }

    /// The computer has answered, and that is all that has to be known here. The page reads the answer itself.
    pub(crate) fn read(&self, _: &RawValue) -> Read {
        Read::Done(Done::Plain)
    }
}
