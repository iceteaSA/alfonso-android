//! What the answer to a change means, before it's known what is done about it.

use phone_wire::OnAMove;
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::ends::{Done, End, Refused};
use crate::events::Millis;

/// What an answer to a send means.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Read {
    Done(Done),
    Refused {
        refused: Refused,
        /// The computer says it about the thing itself, so it also holds for an earlier send whose answer was lost.
        /// Otherwise only this one was refused, and the earlier one may have been done all the same.
        settles: bool,
        /// The computer names a wait after which it may work. Then nothing was done, and nothing was kept under the id.
        wait: Option<Millis>,
    },
    /// It wasn't done, because of a move of the Fonso that it's about. The same request can go once more.
    OnAMove(OnAMove, Refused),
    /// It wasn't done, because the computer doesn't have its photos any more.
    WithoutPhotos(Refused),
    /// The service was asked and couldn't pass it on, so surely nothing has happened.
    DidNotRun,
    /// The service has passed it on and has lost the answer, so nobody knows whether it ran.
    Lost,
    /// The service knows the change by its id and can know more in a moment, so the same is asked again for a short while. This is what the
    /// answer means if it still says so then.
    AskAgain(Box<Self>),
    /// It can't be read, or its word isn't known. The computer has taken the change, and nobody knows what came of it.
    Unclear(Option<String>),
}

impl Read {
    /// A refusal that says something about the thing itself.
    pub fn settled(refused: Refused) -> Self {
        Self::Refused {
            refused,
            settles: true,
            wait: None,
        }
    }

    /// A refusal that says something about this send only.
    pub fn refused(refused: Refused) -> Self {
        Self::Refused {
            refused,
            settles: false,
            wait: None,
        }
    }
}

/// What a look has found.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Seen {
    /// It's done, or it can't be done any more.
    Settled(End),
    /// It isn't done.
    NotDone,
    /// The computer doesn't have the thing. It may have gone along with its Fonso.
    NotHere,
    /// The answer doesn't say it.
    Unclear,
}

/// The code of a service whose own runner isn't there. It has passed on nothing.
const NOT_THERE: &str = "provider_unavailable";

/// The codes for photos that have to be brought once more. They were never there as a whole, or for too long.
pub(crate) const PHOTOS_ARE_GONE: [&str; 3] = [
    "attachment_unknown",
    "attachment_expired",
    "attachment_incomplete",
];

/// The codes for a request that is wrong in itself, whenever it's sent.
const WRONG_IN_ITSELF: [&str; 2] = ["invalid_request", "invalid_params"];

/// Reads a refusal that came in place of an answer. `settles` are the codes of this kind of tap that hold for an
/// earlier send, too.
pub(crate) fn refusal(code: &str, detail: Option<&[u8]>, settles: &[&str]) -> Read {
    #[derive(Default, Deserialize)]
    struct Detail {
        retry_after_ms: Option<u64>,
    }
    if code == NOT_THERE {
        return Read::DidNotRun;
    }
    let detail: Detail = detail
        .and_then(|detail| serde_json::from_slice(detail).ok())
        .unwrap_or_default();
    Read::Refused {
        refused: Refused::with_code(code),
        settles: WRONG_IN_ITSELF.contains(&code) || settles.contains(&code),
        wait: detail
            .retry_after_ms
            .map(|wait| Millis::try_from(wait).unwrap_or(Millis::MAX)),
    }
}

/// The body of an answer, out of its `{"result": ...}` if it stands in one.
pub(crate) fn body(bytes: &[u8]) -> Option<&RawValue> {
    // A null in the envelope is an answer, too: there is no such thing. An optional member would lose it.
    #[derive(Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow)]
        result: &'a RawValue,
    }
    let whole: &RawValue = serde_json::from_slice(bytes).ok()?;
    if whole.get().starts_with('{')
        && let Ok(Envelope { result }) = serde_json::from_str(whole.get())
    {
        return Some(result);
    }
    Some(whole)
}

/// Reads a JSON object. A derived reader would also take an array and fill the fields by their position.
pub(crate) fn object<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Option<T> {
    if !raw.get().starts_with('{') {
        return None;
    }
    serde_json::from_str(raw.get()).ok()
}
