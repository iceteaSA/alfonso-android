//! What goes in and what comes out.

use std::fmt;

use phone_approval::{Millis, SignEnd, SigningHere};

use crate::sheet::SheetId;

/// One signature, from [`Action::Sign`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignId(pub(crate) u64);

/// One sending of an answer, from [`Action::Send`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnswerId(pub(crate) u64);

/// One question for how a request stands, from [`Action::AskStatus`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StatusId(pub(crate) u64);

/// Something that has happened. A computer is always named by its public key, in 64 hex digits, as the pairing has it.
///
/// What comes for a sheet, a number or a watch that is over changes nothing, so the caller needn't sort it out.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A session with a computer has begun, and its app proof is on the way.
    SessionUp {
        /// Which computer.
        computer: String,
        /// The connection's number, which changes when this computer reconnects.
        session: u64,
        /// What it lists in the hello of this session. This crate knows the names that count.
        features: Vec<String>,
        /// It offers the watch to this phone.
        offers_watch: bool,
    },
    /// It offers the watch now, or doesn't any more.
    Offers {
        /// Which computer.
        computer: String,
        /// Whether it does.
        watch: bool,
    },
    /// The session has ended.
    SessionDown(String),
    /// A change from this phone has left on this session and may ask one of these questions.
    Expects {
        /// Which computer the change was sent to.
        computer: String,
        /// The connection on which the change was sent.
        session: u64,
        /// The caller's unique number for this change.
        call: u64,
        /// Module and code of each question the change may ask.
        questions: &'static [(&'static str, &'static str)],
    },
    /// The change is no longer waiting for an answer. Silence doesn't prove it has stopped asking.
    ExpectsNoMore {
        /// Which computer the change was sent to.
        computer: String,
        /// The connection on which the change was sent.
        session: u64,
        /// The number used in [`Self::Expects`].
        call: u64,
        /// The computer answered the change, possibly with a refusal.
        answered: bool,
    },
    /// The phone isn't paired with this computer any more. Everything of it goes.
    Unpaired(String),
    /// Whether this phone may sign for this computer in this session, and with what. To be said after each
    /// [`SessionUp`](Self::SessionUp) and whenever it changes. A yes here goes to the computer itself and never to a vault, so the
    /// vault's part of a registration doesn't count.
    Key(String, SigningHere),
    /// What this computer says about whether approvals from the phone count.
    Standing(String, approval_standing::Standing),
    /// By how much the clock of this computer is ahead of [`Now::steady`](phone_approval::Now::steady). It stays known without
    /// a session.
    Clock(String, Millis),

    /// The watch that [`Verify::watch`](crate::Verify::watch) has asked for was opened, with its number.
    WatchOpened(String, u64),
    /// It has ended, for whatever reason.
    WatchEnded(String, u64),
    /// It has sent something. The whole body. After its end nothing of it may be passed on any more, not even what had arrived
    /// before: it would count as sent by the next watch.
    Notice(String, u64, Body),

    /// The person has touched the sheet with this number.
    Tap(SheetId, Touch),
    /// The end of the review on this sheet was on the screen.
    WasRead(SheetId),
    /// Android's check for a signature has ended. **Every [`Action::Sign`] needs an end,** unless [`Action::EndSign`] has
    /// closed it.
    Signed(SignId, SignEnd),
    /// A sending has ended. **Every [`Action::Send`] needs an end,** also a late one.
    Answered(AnswerId, AnswerEnd),
    /// A question for how a request stands has ended. **Every [`Action::AskStatus`] needs an end.**
    Status(StatusId, StatusEnd),

    /// Whether the app is in front. Without a word it is. Android's own check over the app isn't the back, and the lock
    /// screen is [`Locked`](Self::Locked).
    InFront(bool),
    /// Whether the phone is locked.
    Locked(bool),
    /// Android's check is open for something else, for example a card.
    CheckElsewhere(bool),
    /// Another feature has an Android check open. Only an automatic check has to wait for it.
    AutomaticCheckBusy(bool),

    /// The person has tapped "A confirmation is waiting". The app is in front by then.
    AlertTapped {
        /// The computer that asks.
        computer: String,
        /// What it calls the request.
        reference: String,
        /// Until when, by its clock.
        expires_at_ms: Millis,
    },
    /// The computer has taken such an alert back.
    AlertEnded {
        /// The computer.
        computer: String,
        /// What it calls the request.
        reference: String,
    },

    /// Nothing but the time. To be sent when [`Verify::wake_at`](crate::Verify::wake_at) has come, and only when no other
    /// event waits: it ends the wait for what may stand in the queue.
    Tick,
}

/// The body of a notice or a reply.
#[derive(Clone, PartialEq, Eq)]
pub struct Body(pub Vec<u8>);

/// Only its size: what the person is asked belongs into no record.
impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Body({} bytes)", self.0.len())
    }
}

/// What the person does with a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// "Approve".
    Approve,
    /// "Decline".
    Decline,
    /// "Close without answering", or "Close".
    Close,
    /// A finished gesture to go back. Not the way to the back of the whole app, and not one that belongs to Android's check.
    Back,
    /// A tap beside the sheet.
    Beside,
}

/// The end of one sending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerEnd {
    /// The computer has replied.
    Replied(Body),
    /// The computer has refused it.
    Refused {
        /// The code.
        code: String,
        /// The detail beside it, as JSON.
        detail: Option<Vec<u8>>,
    },
    /// It surely wasn't sent. Also when the phone was locked before a signature had left it.
    NotSent,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// The end of a question for how a request stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatusEnd {
    /// The computer has replied.
    Replied(Body),
    /// It has refused the question, or there was no answer.
    NoAnswer,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Have these bytes signed with the approval key, for which Android checks the person. Answered with [`Event::Signed`].
    Sign(Sign),
    /// Close Android's check. What was to be signed isn't wanted any more.
    EndSign(SignId),
    /// Send an answer, as a question and not as a change. Answered with [`Event::Answered`]. The same bytes can be given
    /// again and again, each time with a new number.
    Send {
        /// The number of this sending.
        id: AnswerId,
        /// The call.
        call: Call,
        /// It may leave only before this moment on the steady clock.
        until: Millis,
    },
    /// Ask the computer how a request stands. Answered with [`Event::Status`].
    AskStatus(StatusId, Call),
    /// Keep this list in the place of the last one. It's taken in with [`Verify::new`](crate::Verify::new) when the app starts.
    Remember(Vec<Closed>),
    /// Tell the person something about a sheet that has just closed, or about a tapped alert.
    Say {
        /// The computer that it's about.
        computer: String,
        /// What.
        what: Said,
    },
}

/// Bytes to be signed.
#[derive(Clone, PartialEq, Eq)]
pub struct Sign {
    /// The one call that could ask this question, if there was no touch.
    pub(crate) expected_call: Option<u64>,
    /// The number.
    pub id: SignId,
    /// The sheet on which it was asked for. Everything that the person signs stands there.
    pub sheet: SheetId,
    /// Exactly what is signed, with ECDSA on P-256 and SHA-256.
    pub bytes: Vec<u8>,
}

/// Without the bytes, which are a permission together with their signature.
impl fmt::Debug for Sign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sign({:?} for {:?})", self.id, self.sheet)
    }
}

/// A call of a computer.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// Which computer.
    pub computer: String,
    /// The service.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters, as JSON.
    pub params: String,
}

/// Without the parameters, which can hold a signature.
impl fmt::Debug for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Call({} at {})", self.operation, self.computer)
    }
}

/// A request that the person has closed without an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closed {
    /// Names the request and what it says, as a digest. No word of it can be read from it.
    pub id: String,
    /// Until when it has to be remembered, by the phone's time of day. There's nothing else that goes on without the app.
    pub until: Millis,
}

/// What the person is told. The sentences are the screen's, and "studio" in them stands for the computer's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Said {
    /// "The request expired."
    Expired,
    /// "The request expired, and studio didn't say whether your answer arrived."
    ExpiredWithoutAWord,
    /// "The request was withdrawn."
    Withdrawn,
    /// "This request is no longer open."
    NoLongerOpen,
    /// "This request was already answered or is no longer open."
    AnsweredOrNoLongerOpen,
    /// "This request is no longer waiting." After a tap on an alert.
    AlertIsOver,
    /// "Couldn't check this confirmation." After a tap on an alert.
    AlertNotChecked,
}
