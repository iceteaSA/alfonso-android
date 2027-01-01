use std::fmt;

use phone_wire::Json;
use serde_json::value::RawValue;

use crate::ends::Done;
use crate::reading::Read;

/// Shares a signed permission as part of a save that the page has accepted.
#[derive(Clone, PartialEq, Eq)]
pub struct PublishPermission {
    /// Opaque call parameters: the signed containers and the names of their subjects come from the page.
    pub params: Json,
}

impl fmt::Debug for PublishPermission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PublishPermission(..)")
    }
}

impl PublishPermission {
    pub(crate) fn read(&self, _: &RawValue) -> Read {
        // The page checks which of its records the computer accepted.
        Read::Done(Done::Plain)
    }
}
