//! What an open chat wants from a driver, and what it hears back.
//!
//! These calls and watches have numbers of their own, because the keeper knows nothing of them. The commands of a chat take theirs from
//! far above those of the chats, see `commanding`. They end with their session
//! like everything else in it, without a report for each.

use phone_chat::Number;
use phone_feature::causes::Reasons;
use phone_link::Millis;
use phone_views::ComputerKey;
use serde_json::Value;

use crate::calls::Call;
use crate::driver::SessionId;

/// Something that a chat wants from a driver.
#[derive(Clone, Debug, PartialEq)]
pub enum ChatOrder {
    /// Make this call. It doesn't wait behind the readings of the keeper: the person looks at this page.
    Call {
        /// Its number.
        number: Number,
        /// The computer.
        computer: ComputerKey,
        /// The session that it's for. When that is over, nothing is reported.
        session: SessionId,
        /// What to call.
        call: Call,
        /// How long the computer may take for the answer. The time in which a long answer arrives in this session doesn't
        /// count.
        patience: Millis,
    },
    /// Give up a call. Nobody waits for its answer, and it must not keep its place.
    Forget(Number),
    /// This call mustn't leave any more. While it waits for its place it ends with [`ChatReport::DidNotRun`]. Later nothing happens, and it
    /// ends like every other one.
    TakeBack(Number),
    /// Open a watch.
    Watch {
        /// Its number.
        number: Number,
        /// The computer.
        computer: ComputerKey,
        /// The session that it's for.
        session: SessionId,
        /// What to call.
        call: Call,
    },
    /// Close a watch.
    Close(Number),
}

/// What has come of a [`ChatOrder`].
#[derive(Clone, Debug, PartialEq)]
pub enum ChatReport {
    /// A call has ended.
    Answered(Number, Result<Vec<u8>, ChatRefusal>),
    /// A call has used up its patience.
    TooSlow(Number),
    /// A call has surely never reached the service: one that changes something, or one that was taken back in time.
    DidNotRun(Number),
    /// The computer has opened a watch.
    WatchStands(Number),
    /// A watch has brought something.
    Notice(Number, Vec<u8>),
    /// A watch has ended or was refused.
    WatchEnded(Number, Result<(), ChatRefusal>),
}

impl ChatReport {
    /// The number of the call or the watch that it's about.
    pub(crate) fn number(&self) -> Number {
        match self {
            Self::Answered(number, _)
            | Self::TooSlow(number)
            | Self::DidNotRun(number)
            | Self::WatchStands(number)
            | Self::Notice(number, _)
            | Self::WatchEnded(number, _) => *number,
        }
    }
}

/// Why a call or a watch brought nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum ChatRefusal {
    /// The service has said so, in its own words.
    Service {
        /// The code.
        code: String,
        /// Its sentence.
        message: String,
        /// What else it has said.
        detail: Option<Value>,
    },
    /// The way to the service was lost, or there was none. With a few words for the record.
    WayLost(String),
    /// The computer itself says that the service can't be reached just now. It counts like [`WayLost`](Self::WayLost), and there are
    /// reasons for it that a page can put into words.
    NotThere {
        /// The computer's code, for the record.
        code: String,
        /// What else the computer has said, as it came.
        detail: Option<Box<Value>>,
        /// Why.
        reasons: Reasons,
    },
}
