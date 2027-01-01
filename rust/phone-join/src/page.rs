//! What the page shows: one value, always whole. The sentences for it are Kotlin's.

use std::fmt;

use phone_causes::{Language, Reasons, Trouble as Explained, View};
use phone_merge::ComputerKey;

use crate::events::{LeftOut, Millis, OfferId, OfferState};
use crate::secret::Address;

/// What the app is waiting for, with everything a screen needs to know about it.
///
/// The caller compares it with the last one as a whole, and sends it on when it differs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    /// The person chooses a way to sign in.
    SignIn {
        /// The way that was chosen, while it's under way. The person may choose another one meanwhile.
        under_way: Option<Way>,
        /// The address that was typed last, for its field.
        address: Option<Address>,
        /// Why the person is here again, or why the last try came to nothing.
        trouble: Option<Trouble>,
        /// What the phone is called, as it goes out with the sign-in.
        phone_name: String,
        /// The person has changed the name to one with nothing in it to read: "Type a name." The old one stays. It's over with the next
        /// name, and when the person closes the field.
        name_is_empty: bool,
    },
    /// The person types the code from the mail.
    EmailCode {
        /// Where the mail went.
        address: Address,
        /// When another mail can be asked for, on the steady clock. It can be over already.
        send_again_at: Millis,
        /// Another mail is being asked for. A code can't be checked meanwhile.
        sending: bool,
        /// A code is being checked.
        checking: bool,
        /// Why the last code or the last mail came to nothing.
        trouble: Option<Trouble>,
    },
    /// The sign-in is done, and the phone joins the account.
    Joining {
        /// Why the phone couldn't join. The person can try again, or go back.
        trouble: Option<Trouble>,
    },
    /// Another device of the account has to approve this phone.
    WaitingForApproval {
        /// The code to compare with the other device.
        code: String,
        /// Since when the request waits, as the time of day in Unix milliseconds.
        since: Millis,
        /// Whether the person has stopped it.
        stopping: Stopping,
        /// The latest reply didn't prove that the account's signing key comes from CortexKit.
        account_key_unproven: bool,
    },
    /// The phone belongs to the account and has no computer yet.
    NoComputer {
        /// The person had stopped waiting for the approval, and somebody has given it all the same. The page says that this has just
        /// happened, and that the phone can be removed from the account. **The app never does that by itself.** Closing the page or
        /// scanning a code ends it.
        after_all: bool,
    },
    /// A computer is being paired.
    Pairing {
        /// Its name, as soon as it's sure.
        name: Option<String>,
        /// The computer was paired before, and this proves the phone to it again. Nobody is asked whether the computer
        /// accepted the words.
        proves_again: bool,
        /// How far it is.
        phase: Phase,
    },
    /// The computer is paired.
    Paired {
        /// Its name.
        name: String,
        /// What it says about the phone's proof.
        proof: Proof,
    },
    /// The pairing has ended with nothing.
    PairingEnded {
        /// The computer's name, if it was sure.
        name: Option<String>,
        /// Why.
        why: PairingEnd,
        /// What can be tried again.
        again: Again,
    },
    /// A computer is being paired by a code that the person compares with another computer.
    Confirming {
        /// The computer that the phone pairs with.
        computer: ComputerKey,
        /// Its name, from the account's list.
        name: String,
        /// How far it is.
        phase: ConfirmPhase,
    },
    /// That has ended without a new computer.
    ConfirmingEnded {
        /// The computer.
        computer: ComputerKey,
        /// Its name.
        name: String,
        /// The other computer, if it was known already.
        confirmer: Option<String>,
        /// Why.
        why: ConfirmEnd,
        /// The button.
        again: ConfirmAgain,
        /// The person has pressed "Check again", and the computer is being asked.
        is_checking: bool,
        /// More about [`ConfirmEnd::Failed`], if the library knows why.
        trouble: Option<Box<Explained>>,
    },
    /// Nothing of all this is open. The ordinary pages are there.
    Done,
}

/// How far a pairing is whose code is compared with another computer.
#[derive(Clone, PartialEq, Eq)]
pub enum ConfirmPhase {
    /// "Connecting to home-pc…"
    Connecting,
    /// It makes its proof.
    GettingReady,
    /// The person compares the codes.
    Compare {
        /// The code that this phone has computed: two groups of three digits. What the person says about it has to name it.
        code: String,
        /// The computer that has to show the same one.
        confirmer: String,
    },
    /// The person has said that the codes are the same: "Waiting for home-pc…", "Confirm on studio if you haven't."
    Waiting {
        /// The other computer.
        confirmer: String,
    },
}

/// Without the code. It's worth nothing alone, but a log is no place for it.
impl fmt::Debug for ConfirmPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Connecting => "Connecting",
            Self::GettingReady => "GettingReady",
            Self::Compare { .. } => "Compare",
            Self::Waiting { .. } => "Waiting",
        })
    }
}

/// Why comparing a code has ended without a new computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmEnd {
    /// The person has said that the codes differ: "Nothing was paired. The codes didn't match."
    DidntMatch,
    /// "The pairing was cancelled."
    Cancelled,
    /// "home-pc didn't add this phone. It was declined, ran out of time, or was cancelled."
    NotAdded,
    /// The computer never answered, nearly always because nobody has begun on the other one: "Start Add a phone or app on another
    /// computer first, then try again. If you already did, check that home-pc is on and reachable."
    NoConnection,
    /// "home-pc doesn't accept phones."
    PhonesNotAccepted,
    /// "home-pc refused to add this phone."
    Refused,
    /// "This phone couldn't save the pairing."
    NotSaved,
    /// "Pairing with home-pc failed. Nothing was saved."
    Failed,
    /// The person has stopped waiting after they had said that the codes are the same: "Stopped waiting for home-pc. It may still have
    /// added this phone."
    Stopped,
    /// They had said it, and no answer came: "home-pc didn't answer in time." It may have added this phone.
    NoAnswer,
    /// The phone has nothing left to ask the computer with, because a day has passed or the computer was removed from the account:
    /// "There's nothing left to check."
    NothingLeft,
}

/// The button of a [`ConfirmEnd`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmAgain {
    /// "Back".
    Back,
    /// "Try again", with the same computer.
    TryAgain,
    /// "Check again": the computer is asked what has become of it. Nothing is paired anew.
    CheckAgain,
}

impl ConfirmEnd {
    pub(crate) fn again(self) -> ConfirmAgain {
        match self {
            Self::DidntMatch | Self::PhonesNotAccepted | Self::Refused | Self::NothingLeft => {
                ConfirmAgain::Back
            }
            Self::Cancelled
            | Self::NotAdded
            | Self::NoConnection
            | Self::NotSaved
            | Self::Failed => ConfirmAgain::TryAgain,
            Self::Stopped | Self::NoAnswer => ConfirmAgain::CheckAgain,
        }
    }
}

/// The sheet of a computer that offers to pair this phone with others, too. It lies over whatever is open and takes nothing away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferSheet {
    /// The number of the offer. Every answer names it.
    pub id: OfferId,
    /// The computer that makes it.
    pub from: String,
    /// How far it is.
    pub step: OfferStep,
    /// The computers that can be paired, by their names in the account's list. **A yes counts only with exactly their keys.**
    pub computers: Vec<OfferRow>,
    /// Computers that were offered and that the account's list doesn't have. They're never paired.
    pub left_out: Vec<LeftOut>,
}

/// One computer of an offer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferRow {
    /// Its key.
    pub computer: ComputerKey,
    /// Its name in the account's list.
    pub name: String,
    /// How far it is. [`Waiting`](OfferState::Waiting) until the person has said yes.
    pub state: OfferState,
    /// More about [`WhyNotPaired::Failed`](crate::WhyNotPaired::Failed), if the library knows why.
    pub trouble: Option<Explained>,
}

/// Puts what the library knows about a failed pairing into words. `None` if the apps have no sentence for it: then the page says what it says
/// without a cause.
pub(crate) fn explained(
    reasons: &Reasons,
    computer: &ComputerKey,
    name: &str,
    language: Option<Language>,
) -> Option<Explained> {
    let view = View {
        module: CALLOSUM,
        computer: name,
        computer_id: Some(computer.as_str()),
        clock_ahead: None,
        // It stands only in the details of a cause without a sentence, and such a one isn't shown.
        app_version: "",
        language: language.unwrap_or_default(),
        names: &(),
        fonso: None,
        may_unlock: false,
        may_install: false,
        changes: false,
        same_again: false,
    };
    reasons.show(&view, None).filter(|its| its.code.is_none())
}

/// The part that connects the computers, and so the one that a pairing asks.
const CALLOSUM: &str = "callosum";

/// How far an offer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfferStep {
    /// "Pair with 2 more computers?"
    Asks,
    /// The person has said yes: "Keep Alfonso open until it finishes." It can't be closed.
    Pairs,
    /// "Paired with 1 of 2 computers", "Done".
    Over {
        /// So many of them are paired now.
        paired: usize,
    },
    /// It ended while the person was looking at it, before they had said anything: "This offer ended. Nothing was paired.", "Done".
    Ended,
    /// All that was offered was [left out](OfferSheet::left_out). Only that is said, and "Done".
    NothingToPair,
}

/// A way to sign in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A code by mail.
    Email,
    /// A passkey.
    Passkey,
    /// GitHub's page in the browser.
    GitHub,
    /// Android's button for Google.
    Google,
    /// Apple's page in the browser.
    Apple,
}

/// The ways that lead to an account, in the order in which the service has named them, each once. **It can be empty,** when this app knows
/// none of them.
#[derive(Clone, PartialEq, Eq)]
pub struct AccountWays(pub Vec<Way>);

/// Without the ways: how somebody gets into their account is nothing for a log.
impl fmt::Debug for AccountWays {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AccountWays(..)")
    }
}

/// Why the person has to do something again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The code from the mail is wrong.
    WrongCode,
    /// Too many wrong codes. This one can't be used any more.
    TooManyTries,
    /// It took too long.
    Expired,
    /// The service takes no more requests for a while.
    TooManyRequests {
        /// So many minutes.
        minutes: u32,
    },
    /// No account uses this passkey, or the phone has none.
    NoSuchPasskey,
    /// This way isn't switched on, or the phone doesn't have what it needs. Another way may work.
    WayNotThere(Way),
    /// It didn't work, and nobody can say more.
    DidntWork,
    /// The account couldn't be reached.
    NoConnection,
    /// The account's signing key couldn't be proven, so the phone didn't join.
    AccountKeyUnproven,
    /// The phone's network prevented it from reaching the account.
    Proxy(ProxyTrouble),
    /// The answer about the code from the mail was lost, and the second try found the code used up or too old. So it may have been
    /// right, and nobody knows. Only a new one helps.
    MaybeAccepted,
    /// The app was ended after the sign-in was used up and before it had led anywhere. Or the person has come back from the
    /// browser, and the sign-in that they had begun there isn't known any more.
    Interrupted,
    /// No mail can ever reach the address that was typed, so none was sent. It's still in its field: "We can't send email to this address.
    /// Check the spelling, or sign in another way."
    NoMailReachesIt,
    /// The person has proven an address that has an account already, and this way would have opened another one: "This address already has
    /// a CortexKit account. Sign in with GitHub, as you did before." Nothing was opened, and this sign-in is over. Beside these ways, the
    /// person can [open a second account all the same](crate::Event::SecondAccount).
    AddressHasAccount(AccountWays),
    /// The account has refused this phone.
    Refused(Refusal),
    /// The service takes no calls from an app this old any more: "This version of Alfonso is too old. Please update it."
    AppTooOld,
}

/// Why the phone can't reach the account through its network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProxyTrouble {
    /// It can't be reached or says nothing, or it can't be trusted itself.
    NoAnswer,
    /// It answers, and doesn't let the phone through to the account's service.
    Refuses,
    /// It wants a name and a password, and has none or not the right ones.
    WantsSignIn,
    /// The proxy address or protocol can't be used.
    CannotBeUsed,
    /// The phone doesn't trust the certificate it received.
    Untrusted,
    /// The certificate isn't valid at the time shown by the phone's clock.
    Expired,
    /// The certificate belongs to a different host.
    WrongHost,
}

/// Why the account doesn't take this phone, or doesn't keep it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Another device has declined the request, or it was withdrawn.
    Declined,
    /// The account isn't active.
    AccountNotActive,
    /// The account was deleted.
    AccountDeleted,
    /// The account is about to be deleted.
    AccountDeletionPending,
    /// The service doesn't know the request any more.
    RequestNotFound,
    /// The request was given up on this phone, and nobody knows how the account took it: it may still wait there, or may have been
    /// approved. Only the list of devices on another device says it.
    Unconfirmed,
    /// The phone was removed from the account's list.
    DeviceRemoved,
    /// This phone still belongs to another account, or waits there to be let in. Signing in again doesn't help: it has to be
    /// removed there first.
    InAnotherAccount,
    /// The account holds as many devices as it can. Signing in again helps only after one of them was removed.
    AccountFull,
    /// The last request from this phone was withdrawn or declined, and it may ask again only a day later. Trying again before that is useless.
    AskedBefore {
        /// When it may ask again, in Unix milliseconds. `None` when that isn't known.
        until: Option<Millis>,
    },
    /// The account has as many open requests as it takes. Waiting doesn't help: one of them has to be answered on another device first.
    TooManyWaiting,
    /// Too many tries within a short time.
    TooManyTries {
        /// When the next one is taken, in Unix milliseconds. `None` when that isn't known.
        until: Option<Millis>,
    },
    /// Any other no.
    Refused,
}

/// Whether a request that waits for approval is being withdrawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopping {
    /// No.
    No,
    /// Yes.
    UnderWay,
    /// It couldn't be withdrawn, nearly always because there is no connection. So it still waits on the other devices. The
    /// person can stop it again. Also after an end of the app in the middle of it, and when somebody has approved the phone already and
    /// the account can't let it in just now: then the app finishes the joining when it asks the account again.
    Failed,
    /// Somebody had approved it already, and what the account hands out can't be used here. The app goes on asking in case joining
    /// can still finish. The person can sign out to remove this phone from the account.
    AlreadyIn,
}

/// How far a pairing is.
#[derive(Clone, PartialEq, Eq)]
pub enum Phase {
    /// The phone looks at the code, and at the list of the account's devices.
    LookingAtTheCode,
    /// It connects to the computer.
    Connecting,
    /// It makes its proof.
    GettingReady,
    /// The person types these words on the computer.
    Words([String; 4]),
    /// Did the computer accept the words? Only a yes saves it.
    DidItAccept,
    /// The person has said yes, or the proof is there, and the first session begins.
    ConnectingAgain,
}

/// Without the words, as in [`Progress`](crate::Progress).
impl fmt::Debug for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LookingAtTheCode => "LookingAtTheCode",
            Self::Connecting => "Connecting",
            Self::GettingReady => "GettingReady",
            Self::Words(_) => "Words",
            Self::DidItAccept => "DidItAccept",
            Self::ConnectingAgain => "ConnectingAgain",
        })
    }
}

/// What a computer says about the phone's proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    /// It hasn't said anything yet.
    NotKnownYet,
    /// It trusts this phone.
    Accepted,
    /// It doesn't.
    NotAccepted(ProofReason),
}

/// Why a computer doesn't accept the phone's proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofReason {
    /// The phone's system protection is switched off.
    Unlocked,
    /// The phone has no secure hardware for this.
    NotHardware,
    /// Google had withdrawn the phone's key before the pairing.
    Revoked,
    /// Google has withdrawn the phone's key after the computer had accepted it.
    RevokedLater,
    /// The app isn't the released one.
    OtherApp,
    /// The computer couldn't ask Google yet. It checks again by itself.
    ListTooOld,
    /// The proof itself is wrong.
    Invalid,
    /// A reason that this version doesn't know, or none.
    Other,
}

impl ProofReason {
    /// The meaning of the computer's words. `state` is `refused` or `withdrawn`.
    pub fn from_words(state: &str, reason: Option<&str>) -> Self {
        match reason {
            Some("unlocked") => Self::Unlocked,
            Some("not_hardware") => Self::NotHardware,
            Some("revoked") if state == "withdrawn" => Self::RevokedLater,
            Some("revoked") => Self::Revoked,
            Some("other_app") => Self::OtherApp,
            Some("list_too_old") => Self::ListTooOld,
            Some("invalid") => Self::Invalid,
            _ => Self::Other,
        }
    }
}

/// Why the page is no longer waiting for a pairing to finish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairingEnd {
    /// The person's computer didn't accept the words. The code may be a fake.
    NotConfirmed,
    /// The code isn't from a computer of this account.
    NotInAccount,
    /// The account's list of devices isn't there, so the code couldn't be checked.
    NotReady,
    /// The computer didn't take this phone. Only the computer says why: somebody has declined, the words were others, or it couldn't
    /// do it. So the page points there and doesn't call the words wrong.
    Declined,
    /// The code was too old before there were any words.
    ExpiredBeforeWords {
        /// The phone judges the age of a code by its own clock, so a wrong clock can be the reason.
        clock: PhoneClock,
    },
    /// Nobody typed the words in time.
    ExpiredAfterWords,
    /// It broke off, and nobody can say more. Also when the app was ended in the middle of it.
    DidntFinish,
    /// The person said yes. The save hasn't given an answer yet and can still finish.
    StillSaving,
    /// The person was away from the app for too long in the middle of it.
    TookTooLong,
    /// The computer isn't connected to the account's service, and nothing has answered at its addresses. It can be off or asleep, or
    /// have no internet.
    ComputerOffline,
    /// The computer couldn't be reached, neither in the same network nor over the account's service.
    NoNetworkPath,
    /// The phone has no internet, so there was only the way through the local network, and Android doesn't allow that one.
    LocalNetworkNotAllowed,
    /// The text isn't one of our codes.
    NotAPairingCode,
    /// The code is from a newer version than this app understands.
    NewerVersion,
    /// The code was used before.
    AlreadyUsed,
    /// Another computer with this name is paired already.
    SameName,
}

/// Whether the phone's clock is right, by the time that the account service gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhoneClock {
    /// No answer with a time has come since the app was started.
    NotKnown,
    /// It's right, or nearly.
    Right,
    /// It's off by more than two minutes.
    Wrong,
}

/// What can be done from the page that says how a pairing stopped waiting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Again {
    /// The same code. No computer has seen it yet.
    ThisCode,
    /// Only a new code.
    NewCode,
    /// The person can say that it's another computer, and pair it, too.
    PairItToo,
    /// A code, after the app was updated.
    AfterUpdate,
    /// The save goes on without another press. The person can leave the page.
    Done,
}

impl PairingEnd {
    pub(crate) fn again(self) -> Again {
        match self {
            Self::NotReady
            | Self::ComputerOffline
            | Self::NoNetworkPath
            | Self::LocalNetworkNotAllowed => Again::ThisCode,
            Self::SameName => Again::PairItToo,
            Self::NewerVersion => Again::AfterUpdate,
            Self::StillSaving => Again::Done,
            Self::NotConfirmed
            | Self::NotInAccount
            | Self::Declined
            | Self::ExpiredBeforeWords { .. }
            | Self::ExpiredAfterWords
            | Self::DidntFinish
            | Self::TookTooLong
            | Self::NotAPairingCode
            | Self::AlreadyUsed => Again::NewCode,
        }
    }
}
