//! What goes in and what comes out.

use std::fmt;

use phone_causes::Reasons;
use phone_merge::ComputerKey;

use crate::page::{Proof, ProxyTrouble, Refusal};
use crate::record::Record;
use crate::secret::{Address, RandomBytes, Secret};
use crate::service::{Answer, Request};

/// A moment or a span in milliseconds.
pub type Millis = i64;

/// One moment on two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that only runs forward, also while the phone sleeps. On Android `CLOCK_BOOTTIME`. All waits run on it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It can jump. Only what has to outlive the app is measured with it.
    pub real: Millis,
}

/// A request to the account service, from [`Action::Send`] to its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RequestId(pub(crate) u64);

/// Something Android was asked for, from [`Action::Ask`] to its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// One call of the library's joining: beginning, asking again or withdrawing. Each call has a number of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JoinId(pub(crate) u64);

/// One look at a scanned code, from [`Action::LookAt`] to [`Event::CodeRead`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LookId(pub(crate) u64);

/// A pairing, from [`Action::Pair`] on. It stays the name of the computer in question while its page is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PairingId(pub(crate) u64);

/// An offer of a computer to pair this phone with others, too, from [`Event::Offered`] to [`Event::OfferEnded`]. Whoever hears the
/// computer gives the number out, and never twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OfferId(pub u64);

/// Something that has happened.
///
/// An event with the number of something that is over changes nothing, so the caller needn't sort them out. The same is
/// true for something that the person did on a page which has just changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The person has chosen a way to sign in. An attempt that was open is dropped.
    SignIn(SignInWith),
    /// "Open a second account anyway", on the page that says that the [address has an account already](crate::Trouble::AddressHasAccount).
    /// The way that has led there begins anew, for a mail with the same address. New random bytes each time; only the browser's ways
    /// use them. The word holds for this one attempt, and an end of the app takes it back. Anywhere else it does nothing.
    SecondAccount(RandomBytes),
    /// The person has typed the code from the mail. Spaces and dashes don't matter.
    EnterCode(Secret),
    /// The person wants another mail.
    SendAgain,
    /// The person wants to try again to join the account, after it couldn't be reached.
    TryAgain,
    /// The person doesn't want to wait for the approval any longer.
    StopWaiting,
    /// The person has scanned or pasted a text. It has to be unchanged.
    Scanned(Secret),
    /// The person knows that this is another computer with the name of a paired one, and wants to pair it, too.
    PairItToo,
    /// The person says whether the computer accepted the four words.
    Accepted(bool),
    /// The person wants to pair with this computer by comparing a code on another one that is paired with it. Also "Try again" on the
    /// page of such an end.
    Confirm {
        /// The computer.
        computer: ComputerKey,
        /// Its name in the account's list. `None` when it isn't there any more; then only a computer whose page is open can be tried
        /// again.
        name: Option<String>,
    },
    /// The person says whether the other computer shows the same code as the page.
    Compared {
        /// The code that stood on the page.
        code: String,
        /// "The codes match."
        same: bool,
    },
    /// "Cancel", while a pairing by comparing runs. Its page stays and says what that means.
    Stop,
    /// "Check again": a computer whose answer is missing is asked what has become of the pairing. From the page of its end, or from the
    /// list of [what isn't finished](crate::Joining::unfinished).
    LookAgain(ComputerKey),
    /// The person changes the phone's name. It counts only on the page for signing in.
    Rename(String),
    /// The person says yes to an offer.
    AcceptOffer {
        /// Its number.
        offer: OfferId,
        /// The keys of all computers that stood on the sheet, in their order.
        computers: Vec<ComputerKey>,
    },
    /// "Not now" or "Done", or the sheet was closed.
    CloseOffer(OfferId),
    /// The person closes the page or goes back.
    Close,
    /// The app has been in the back for so long that the connections are closed now. A pairing that still runs is given up
    /// with a reason, instead of dying from it. A yes that was given counts all the same.
    TookTooLong,

    /// Android has answered.
    Android(AskId, AndroidAnswer),
    /// The browser, or any other app, has opened the app's return address. This is the whole address.
    ///
    /// It has no number, because it may come to a new process of the app.
    Returned(Secret),

    /// The account service has answered.
    Answered(RequestId, Answer),
    /// There was no connection, or no answer came.
    NotAnswered(RequestId),
    /// The request could not get through the proxy.
    BlockedByProxy(RequestId, ProxyTrouble),

    /// The library says that this phone belongs to the account.
    Joined(JoinId),
    /// The library says that another device has to approve this phone.
    Pending(JoinId, Pending),
    /// The library says that a call has ended with nothing.
    NotJoined(JoinId, JoinFailure),
    /// The library has withdrawn the request.
    Withdrawn(JoinId),
    /// The phone doesn't belong to the account any more, because the person has signed out or the account has ended it.
    /// Then it says why.
    SignedOut(Option<Refusal>),

    /// The list of the account's devices is there. To be said again after each joining.
    ListThere,
    /// Whether any computer is paired now. To be said when that changes without a pairing by code.
    Computers {
        /// There is at least one.
        any: bool,
    },
    /// What the phone has found out about a scanned code by itself.
    CodeRead(LookId, CodeRead),
    /// The pairing goes on.
    Pairing(PairingId, Progress),
    /// The pairing has ended.
    PairingEnded(PairingId, PairingResult),
    /// The comparing of a code goes on.
    Confirming(PairingId, ConfirmProgress),
    /// It has ended. **Each [`Action::Confirm`] ends with one of these,** also after [`Action::CancelPairing`].
    ConfirmingEnded(PairingId, ConfirmResult),
    /// What has come of an [`Action::LookAgain`].
    LookedAgain(PairingId, Looked),
    /// The computers whose answer is missing after the person had said that the codes are the same. All of them, whenever that changes.
    Unfinished(Vec<Unfinished>),
    /// A computer offers to pair this phone with others, too.
    Offered(OfferId, Offer),
    /// The library goes on with an offer that has the person's yes. All its computers, or those that are news.
    OfferGoesOn(OfferId, Vec<(ComputerKey, OfferState)>),
    /// The offer is over, whatever has ended it, with how far each computer was. Nothing comes after it.
    OfferEnded(OfferId, Vec<(ComputerKey, OfferState)>),
    /// The first session with the computer is there, and this is what the computer says about the phone's proof. It can
    /// come again when the computer has found out more.
    ///
    /// After [`Action::ConnectAnew`] only the new session counts, because an older one knows nothing of the new proof.
    ProofRead(PairingId, Proof),

    /// The app has come to the front.
    Front,
    /// The app has gone to the back.
    Back,
    /// Nothing but the time. To be sent when [`Joining::wake_at`](crate::Joining::wake_at) has come, and only when no
    /// other event waits: it ends the wait for an answer.
    Tick,
}

/// A way to sign in, with what it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignInWith {
    /// A code by mail to this address.
    Email(Address),
    /// A passkey that the person already has.
    Passkey,
    /// GitHub's page in the browser. New random bytes each time.
    GitHub(RandomBytes),
    /// Android's button for Google.
    Google,
    /// Apple's page in the browser. New random bytes each time.
    Apple(RandomBytes),
}

/// What Android answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AndroidAnswer {
    /// The passkey's answer, as the JSON that Credential Manager gives.
    Passkey(Secret),
    /// The ID token of the Google account.
    Google(Secret),
    /// The person has closed Android's sheet or the browser.
    Cancelled,
    /// The phone can't do it. For a passkey it means that Android found none, and otherwise that there are no Google
    /// services, no Google account, or no browser.
    NotAvailable,
}

/// A request to join that waits for another device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    /// The code that the person compares with the other device.
    pub code: String,
    /// When the request was made, as the time of day in Unix milliseconds.
    pub since: Millis,
    /// The library may be asked again after so many seconds.
    pub retry_after_s: u64,
    /// The library's own count of failures in a row. It gets it back with the next [`Action::AskAgain`].
    pub errors: u32,
}

/// Why a call of the library's joining has ended with nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinFailure {
    /// The service couldn't be reached, or had a fault of its own (5xx, too many requests).
    NoConnection,
    /// The service is temporarily unavailable and named a minimum wait in milliseconds.
    ServiceBusy {
        /// Minimum delay before asking again, in milliseconds.
        wait: Millis,
    },
    /// The reply didn't prove that its account key comes from CortexKit.
    AccountKeyUnproven,
    /// The proxy prevented the call from reaching the account.
    Proxy(ProxyTrouble),
    /// The service takes no calls from an app this old any more. Nothing is lost: what waits there still waits, and the updated app
    /// goes on with it.
    AppTooOld,
    /// The service has said no. There is nothing left to go on with.
    Refused(Refusal),
    /// Something on this phone failed, for example its keys or its storage.
    Broken,
    /// A key that belongs to a half-saved sign-in is gone, so that sign-in can never be finished. The library has given it up, and
    /// the person signs in again.
    SignInLost,
    /// The person wanted to stop waiting, but somebody had approved the phone already, and what the account hands out can't be used
    /// here. So the phone is in the account without working in it. It can leave only if the person chooses to sign out. What the
    /// library keeps stays, so asking again can still finish joining.
    AlreadyIn,
}

/// What the phone has found out about a scanned code, without any connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodeRead {
    /// It isn't one of our codes.
    NotAPairingCode,
    /// It's from a newer version than this app understands.
    NewerVersion,
    /// It's too old, by the phone's clock.
    Expired,
    /// It can be tried.
    Code {
        /// Its digest, by which the phone recognizes it later.
        digest: CodeDigest,
        /// Its digest was noted by [`Action::NoteUsed`] before.
        used: bool,
        /// Which paired computer it has to do with.
        paired: PairedAlready,
    },
}

/// Which of the computers that are paired already a code has to do with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PairedAlready {
    /// None of them.
    No,
    /// It's a code of this very computer, with the same key. The computer shows it so that the phone can prove itself
    /// once more.
    SameComputer,
    /// It has the name of a paired computer, but another key.
    SameName(String),
}

/// The digest of a code. It says nothing about the code's content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CodeDigest(pub [u8; 32]);

/// How far a pairing is.
#[derive(Clone, PartialEq, Eq)]
pub enum Progress {
    /// The code belongs to a computer of the account, and the phone connects to it.
    Connecting {
        /// The computer's name from the account's list.
        name: String,
    },
    /// The computer has answered, and the phone makes its proof.
    GettingReady,
    /// The words that the person types on the computer.
    Words([String; 4]),
    /// The computer has granted the pairing. The library asks whether the person's computer really accepted the words,
    /// and waits for [`Action::AnswerPairing`].
    Granted,
}

/// Without the words: whoever reads them in a log in time could type them on the computer. The name says who the person is.
impl fmt::Debug for Progress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Connecting { .. } => "Connecting",
            Self::GettingReady => "GettingReady",
            Self::Words(_) => "Words",
            Self::Granted => "Granted",
        })
    }
}

/// How a pairing has ended, in the words of the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairingResult {
    /// The computer is saved.
    Paired,
    /// The computer was paired before, on both sides, and has granted again: it wanted a new proof, or the person has paired this phone
    /// a second time. Nothing new was saved, and it's as good an end as [`Paired`](Self::Paired). The computer ends the session that
    /// was open.
    Proved,
    /// The person's yes didn't come.
    NotConfirmed,
    /// The code isn't from a computer of this account.
    NotInAccount,
    /// The phone has no list of the account's devices yet.
    NotReady,
    /// Somebody declined on the computer, or typed other words. Or the words were right, and the computer couldn't pair this phone.
    /// Only the computer says which it was.
    Declined,
    /// The code is too old, or nobody typed the words in time.
    Expired,
    /// Something answered, but no pairing came of it.
    NoAnswer,
    /// The computer isn't connected to the account's service, and nothing has answered at its addresses. It can be off or asleep, or
    /// have no internet.
    ComputerOffline,
    /// There was no way to the computer: neither to one of its addresses nor over the account's relay.
    NoNetworkPath {
        /// Whether Android allows the app to connect to devices on the local network.
        local_network_allowed: bool,
        /// The phone was connected to the account's service at the end. So it had internet, and the relay was tried.
        account_reached: bool,
    },
    /// The text isn't one of our codes.
    NotAPairingCode,
    /// The code is from a newer version than this app understands.
    NewerVersion,
    /// It failed for a reason that the person can't influence.
    Failed,
}

/// How far the comparing of a code is.
#[derive(Clone, PartialEq, Eq)]
pub enum ConfirmProgress {
    /// The computer has answered, and the phone makes its proof.
    GettingReady,
    /// The library asks whether the codes are the same, and waits for [`Action::AnswerPairing`].
    Compare {
        /// The code that this phone has computed, as the person reads it.
        code: String,
        /// The name of the other computer, which the first one has vouched for.
        confirmer: String,
    },
}

/// Without the code and the name, as in [`Progress`].
impl fmt::Debug for ConfirmProgress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::GettingReady => "GettingReady",
            Self::Compare { .. } => "Compare",
        })
    }
}

/// How the comparing of a code has ended, in the words of the library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmResult {
    /// The computer is saved.
    Paired,
    /// Somebody has declined.
    Declined,
    /// The two minutes are over.
    Expired,
    /// The computer takes no phones.
    PhonesNotAccepted,
    /// The computer has said no, without a reason.
    Refused,
    /// The phone couldn't write it down.
    NotSaved,
    /// The connection has ended.
    NoConnection,
    /// It failed for another reason, with what the library knows about it.
    Failed(Option<Reasons>),
    /// It was cancelled before the person had said that the codes are the same.
    Cancelled,
    /// The person had said that the codes are the same, and there's no answer. The computer may have added this phone.
    NoAnswer,
}

/// What a computer says about a pairing whose answer was missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Looked {
    /// It has added this phone, and now it's saved here, too.
    Paired,
    /// It hasn't.
    NotAdded,
    /// It couldn't be asked, or it said nothing that can be trusted.
    NotKnown,
    /// The phone has nothing any more with which it could ask.
    NothingLeft,
}

/// A computer whose answer is missing. It may have added this phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unfinished {
    /// Its key.
    pub computer: ComputerKey,
    /// Its name in the account's list.
    pub name: String,
}

/// What a computer offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The name of the computer that offers.
    pub from: String,
    /// The computers that can be paired, by their names in the account's list.
    pub computers: Vec<(ComputerKey, String)>,
    /// Those that the account's list doesn't have.
    pub left_out: Vec<LeftOut>,
}

/// A computer that was offered and that the account's list doesn't have: "studio offered “attic” (key 1a2b3c4d), but your account's
/// list doesn't show that key, so it was left out."
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// What the computer that offers calls it. **That's only its claim.** `None` when the name could deceive somebody.
    pub claimed: Option<String>,
    /// The first eight characters of the fingerprint that this phone has computed from the key.
    pub fingerprint: String,
}

/// How far one computer of an offer is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OfferState {
    /// "Waiting".
    Waiting,
    /// "Pairing…".
    Pairing,
    /// "Paired".
    Paired,
    /// "Not paired", with the reason below it.
    NotPaired(WhyNotPaired),
    /// Its answer didn't arrive, so it may have added this phone. It's among [what isn't finished](crate::Joining::unfinished).
    NoAnswer,
}

/// Why a computer of an offer wasn't paired. In the sentences "studio" is the computer that offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyNotPaired {
    /// **The two sides saw different codes, so somebody may be in between.** It stands above everything as a warning: "The connection to
    /// attic may have been intercepted. It wasn't paired. Don't pair with it until you know why."
    Intercepted,
    /// "home-pc doesn't let studio add phones for it. On home-pc, turn on “Add phones” for studio in Computers, then try again."
    NotAllowed,
    /// "home-pc doesn't accept phones."
    PhonesNotAccepted,
    /// "studio couldn't reach home-pc."
    NotReached,
    /// "home-pc ran out of time. Start again on studio."
    RanOutOfTime,
    /// The account's list doesn't have it any more.
    NotInAccount,
    /// The phone had it already, since a moment ago, or its answer to an earlier pairing is missing.
    PairedAlready,
    /// "Pairing with home-pc failed. Nothing was saved." With what the library knows about it, which the row has in words as its
    /// [`trouble`](crate::OfferRow::trouble).
    Failed(Option<Reasons>),
}

/// Something to be done, in the order given.
///
/// [`Keep`](Self::Keep) and [`Forget`](Self::Forget) always come first, and have to be finished before the next action
/// begins: as soon as the browser opens, Android may end the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Keep this record, sealed, in the place of an earlier one.
    Keep(Record),
    /// Delete the record.
    Forget,
    /// Send a request to the account service.
    Send(Request),
    /// Ask Android for something.
    Ask(AskId, Ask),

    /// A sign-in is done. Keep the address with which the account's service has accepted it, sealed and beside the account, for "You're
    /// signed in as …". Another one that was kept before goes. Nobody has to wait for it.
    ///
    /// It doesn't say that the phone has joined, and another request that waits already can still bring it into another account. So the
    /// address counts only while the phone belongs to exactly this one.
    KeepAddress {
        /// The account that the sign-in is for.
        account_id: String,
        /// `None` when the person has signed in without a mail. Then nobody knows their address, and nothing may be left of one.
        address: Option<Address>,
    },
    /// Begin to join the account. The caller adds the phone's name and the platform.
    ///
    /// If the library still has a request that waits for approval, the answer is that one, as [`Event::Pending`].
    Join {
        /// The number of this call.
        join: JoinId,
        /// The account that the token is for.
        account_id: String,
        /// The token of the sign-in.
        token: Secret,
        /// The context of the sign-in, if there was one.
        context: Option<Secret>,
    },
    /// Ask whether the request to join has been approved.
    AskAgain {
        /// The number of this call.
        join: JoinId,
        /// The library's count of failures from the last [`Pending`].
        errors: u32,
    },
    /// Withdraw the request to join. If somebody has approved the phone meanwhile, the joining is finished instead, and the answer is
    /// [`Event::Joined`], [`Event::Pending`] when it can't be finished just now, or [`JoinFailure::AlreadyIn`] when it never can.
    Withdraw(JoinId),

    /// Find out what the phone knows about this code. Answered with [`Event::CodeRead`].
    LookAt(LookId, Secret),
    /// Begin to pair with the computer of this code.
    Pair {
        /// The number of the pairing.
        pairing: PairingId,
        /// The scanned text, unchanged.
        code: Secret,
    },
    /// Pair with this computer by comparing a code on another one. Ends with [`Event::ConfirmingEnded`].
    Confirm {
        /// The number of the pairing.
        pairing: PairingId,
        /// The computer.
        computer: ComputerKey,
    },
    /// Ask this computer what has become of a pairing whose answer is missing. Ends with [`Event::LookedAgain`]. Nothing is paired anew.
    LookAgain(PairingId, ComputerKey),
    /// Hear what the computers offer from now on, or don't. Without it nobody asks for offers.
    ListenForOffers(bool),
    /// Answer an offer: pair with these computers and no others. Without any, it's a "not now".
    AnswerOffer(OfferId, Vec<ComputerKey>),
    /// Give up an offer without an answer, or what still runs of it.
    DropOffer(OfferId),
    /// The phone has this name from now on. It has to be kept, and it goes out with the sign-in and with each connection.
    KeepName(String),
    /// End the pairing. Nothing may be saved, unless the person's yes was given before.
    CancelPairing(PairingId),
    /// Answer the library's question whether the person's computer accepted the words, or whether the codes are the same. **This is the only thing that may
    /// ever lead to a yes there.**
    AnswerPairing(PairingId, bool),
    /// Remember that this code was used. A computer takes each code only once.
    NoteUsed(CodeDigest),
    /// End the session with this computer and make a new one. An open one doesn't have the new proof.
    ConnectAnew(PairingId),
}

/// What Android is asked for. Each of them is a page over the app, at the person's pace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Sign in with a passkey.
    Passkey {
        /// The options as JSON, exactly as the service wrote them.
        options: Secret,
    },
    /// Sign in with Google.
    Google {
        /// It has to be in the ID token unchanged.
        nonce: Secret,
    },
    /// Open this address in the browser. The answer is [`Event::Returned`].
    OpenBrowser {
        /// The address.
        url: Secret,
    },
}
