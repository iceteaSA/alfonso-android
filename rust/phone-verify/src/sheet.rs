//! What the sheet shows. All of it is facts and codes: the sentences are the screen's, and "studio" in them stands for the
//! computer's name.

use std::fmt;
use std::sync::Arc;

use phone_approval::{Millis, NoCheck, NotHere, Paragraph};

/// One sheet. The original question never changes: another question is another sheet, with another number.
/// A screen only gives it back, and never makes one up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SheetId(pub u64);

/// "Verify it's you", as it stands now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// Its number. Each touch names it.
    pub id: SheetId,
    /// The computer that asks, by its public key. The name beside it is this phone's own, never one from the request.
    pub computer: String,
    /// The part of the computer that asks, on one line. `None` if that can't be read.
    pub asked_by: Option<String>,
    /// What it asks.
    pub asks: Asks,
    /// Who can answer, for the line at the foot.
    pub scope: Scope,
    /// When it ends, on the steady clock. `None` if a clock is wrong: then no time is shown, and the computer decides.
    pub ends_at: Option<Millis>,
    /// How far it is.
    pub stage: Stage,
    /// Why an approval from this phone wouldn't count on this computer.
    pub key_note: Option<approval_words::Heading>,
    /// "Approve".
    pub approve: Approve,
    /// "Decline".
    pub decline: Decline,
    /// The button that leads out without an answer. `None`: there's no button.
    pub close: Option<Close>,
    /// What going back does now.
    pub back: Back,
    /// What has gone wrong last.
    pub failure: Option<Failure>,
    /// No touch counts before this moment on the steady clock, going back included.
    pub works_from: Millis,
}

impl Sheet {
    pub(crate) fn with_standing(mut self, standing: approval_standing::Standing) -> Self {
        if !approval_standing::verify(standing).may_say_yes {
            self.approve = Approve::Not;
            self.decline = Decline::Not;
            self.close = Some(Close::WithoutAnswering);
            self.back = Back::Closes;
        }
        self
    }
}

/// What a request asks.
#[derive(Clone, PartialEq, Eq)]
pub enum Asks {
    /// A text, word for word. It's to be shown whole, however long it is.
    Text(Arc<Vec<Paragraph>>),
    /// The same question reworded for the person, with the language and pieces for display only.
    Words(Arc<Vec<card_words::Paragraph>>),
    /// A review.
    Review(Arc<Review>),
    /// "This phone can't show this request. Approve it on studio."
    CannotBeShown,
}

/// Without a word of it.
impl fmt::Debug for Asks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Text(_) => "Text(..)",
            Self::Words(_) => "Words(..)",
            Self::Review(_) => "Review(..)",
            Self::CannotBeShown => "CannotBeShown",
        })
    }
}

/// A full review of what would change.
#[derive(Clone, PartialEq, Eq)]
pub struct Review {
    /// Who has opened it.
    pub opened_by: String,
    /// The title.
    pub title: String,
    /// Its parts, in their order.
    pub sections: Vec<Section>,
    /// "3FA-91C". The computer shows the same.
    pub check_code: String,
}

/// One part of a review.
#[derive(Clone, PartialEq, Eq)]
pub struct Section {
    /// Its heading.
    pub heading: String,
    /// What stands below it. It can be nothing.
    pub entries: Vec<Entry>,
}

/// One entry of a review.
#[derive(Clone, PartialEq, Eq)]
pub struct Entry {
    /// What it's about.
    pub label: String,
    /// More about it.
    pub detail: Option<String>,
}

/// Who can answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// "Only this phone can answer this request."
    ThisDevice,
    /// "Declining ends the request on all devices. Closing it here leaves it open on the others."
    AllDevices,
}

impl Scope {
    /// As Connected Devices writes it, in a review and in what is signed for one.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::ThisDevice => "device",
            Self::AllDevices => "any",
        }
    }
}

/// How far a sheet is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The person can answer.
    Open,
    /// "Connecting…". It isn't certain that the computer still asks.
    Connecting,
    /// Android's check is open.
    Checking,
    /// "Approving…"
    Approving,
    /// "Declining…"
    Declining,
    /// Its time is over, and the computer's last word is waited for.
    Over,
}

/// The button "Approve".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Approve {
    /// It works.
    Works,
    /// It stands there and doesn't work now. The stage says why, or Android's check is open for something else.
    Waits,
    /// "Getting this phone ready…"
    GettingReady,
    /// "Scroll to the end to approve."
    ReadFirst,
    /// This phone can't sign, for this reason. The words are those of the approvals that are answered with a signature.
    NotHere(NotHere),
    /// There's no such button.
    Not,
}

/// The button "Decline". It works without a key and without a check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decline {
    /// It works.
    Works,
    /// It stands there and doesn't work now.
    Waits,
    /// There's no such button.
    Not,
}

/// The button that leads out. It sends nothing, and it stops an answer from being sent again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Close {
    /// "Close without answering".
    WithoutAnswering,
    /// "Close", with "Your answer may have arrived. Closing won't cancel it."
    AnswerMayHaveArrived,
}

/// What going back does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Back {
    /// The same as "Decline".
    Declines,
    /// It closes the sheet and sends nothing.
    Closes,
    /// It belongs to Android's check.
    IsTheChecks,
}

/// What has gone wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// "Verifying it's you didn't complete."
    NotVerified,
    /// Android can't check the person, for this reason.
    CheckNotPossible(NoCheck),
    /// "This phone couldn't check this request, so it sent nothing."
    CouldNotCheckRequest,
    /// The signature isn't one of these bytes, or the key has changed meanwhile. Nothing was sent.
    NothingSent,
    /// The answer hasn't got through yet, and goes on trying.
    NotThroughYet,
    /// "studio couldn't check this phone's answer."
    BadStatement,
    /// The computer has refused the answer, with this code.
    Refused(String),
}
