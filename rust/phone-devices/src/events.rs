//! What goes in and what comes out.

use cortexkit_fed_client::account_deletion::{DeletionError, DeletionView};
use cortexkit_fed_client::approvals::{
    Answer, ApprovalError, Card, Outcome, P256PublicKey, PendingCards, PhoneRegistration,
    SignerError,
};
use cortexkit_fed_client::renewal::TerminalReason;

use crate::facts::{CardId, Version};
use crate::notices::{Mark, Notice};
use crate::private::{Private, Typed};

/// A moment or a span in milliseconds.
pub type Millis = i64;

/// One moment on two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that only runs forward, also while the phone sleeps. On Android `CLOCK_BOOTTIME`. All waits run on it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It can be wrong, and it can jump.
    pub real: Millis,
}

/// A reading of the lists, from [`Action::Read`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadId(pub(crate) u64);

/// A call that needs a signature of the approval key: an answer, or the setting up of the key itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// Something that has happened.
///
/// What comes for a page, a number or a version that is over changes nothing, so the caller needn't sort it out.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    // ---- The account and the app ----
    /// This phone belongs to an account, and the store is open. To be said once at each start, and after joining.
    SignedIn(Member),
    /// This phone has left the account. Everything is forgotten.
    SignedOut,
    /// The app is in front. To be said after [`SignedIn`](Self::SignedIn), too, if it is by then.
    Front,
    /// The app isn't in front any more. **Not to be said while a prompt is open:** Android's page takes the app out of the
    /// front, and that isn't leaving.
    Back,
    /// The account's connection is there (again).
    Connected,
    /// The devices of the account, whole, from its signed list. Only a replaced device is looked up in it, for its name.
    Names(Vec<Device>),

    // ---- News, which are only a reason to read ----
    /// A signed notice has come over the account's connection. Answered at once with [`Action::Confirm`].
    Notice(Notice),
    /// An alert of the account has come, whether it's shown or not.
    AlertCame,
    /// The person has tapped an alert of the account. It names nothing, so the lists say what it was about.
    AlertTapped,
    /// An account alert was tapped before pairing, where the bell is not available.
    SetupAlertTapped,
    /// The person returned to setup after leaving the app. A list from before the return isn't enough to open a request.
    SetupReturned,

    // ---- What the person does ----
    /// The bell is opened.
    BellOpened,
    /// The page of a card is opened from the bell.
    Open(CardId),
    /// The page of a card, or the one after a tapped alert, is left. **A prompt that is open for it is taken back.** An answer
    /// that is signed already goes on.
    Close,
    /// "Try again" or "Check again". It reads at once.
    LookAgain,
    /// A tap on the no or the yes.
    Tap(Tap),
    /// The field for the code is closed without an answer.
    CloseField,
    /// What stands in the field for the code now, whole.
    Typed(Version, Typed),
    /// The button below the field. It answers yes if the code is right.
    Confirm(Version),
    /// "Set up approvals".
    SetUp,
    /// Set up approvals for a removal, even when the account didn't recognize a previously registered key.
    SetUpForRemoval(crate::account_removal::Correlation, bool),
    /// The visit no longer needs key setup.
    LeaveRemovalSetup(crate::account_removal::Correlation),
    /// "Cancel deletion", on its page or in the bell. One tap is enough: whoever cancels it by mistake can ask for it again. It has to
    /// name the deletion that was on the screen.
    CancelDeletion(CardId),
    /// The person has asked for the deletion on this phone, and this is what the account has said to it. So it's shown at once.
    DeletionAsked(Box<DeletionView>),
    /// A deletion that offered the Apple step is no longer pending. The account may name the last cancellation.
    DeletionNoLongerPending(String, Option<Box<DeletionView>>),
    /// The person has left the pages that show the deletion, or has just come to them. So how the last one has ended isn't shown any
    /// more.
    DeletionSeen,
    /// The page with "Set up approvals" is left, if it isn't the page of a card. For that one [`Close`](Self::Close) is enough.
    LeaveSetUp,

    // ---- What has become of the actions ----
    /// A reading has ended. **Every [`Action::Read`] needs an end.** It has two halves: the lists, and the deletion of the account. One
    /// can fail without the other.
    Read(
        ReadId,
        Private<Result<PendingCards, ApprovalError>>,
        Box<Result<Option<DeletionView>, DeletionError>>,
    ),
    /// The cancelling of [`Action::CancelDeletion`] has ended.
    DeletionAnswered(CallId, Result<DeletionView, DeletionError>),
    /// The renewal of [`Action::Renew`] has ended: with a new token, or without one.
    Renewed(bool),
    /// What Android says about the approval key.
    KeyLooked(KeyLook),
    /// The end of [`Action::MakeKey`].
    KeyMade(CallId, Result<P256PublicKey, NoKey>),
    /// The library asks for the signature of this call.
    AskedToSign(CallId),
    /// The library doesn't wait for the signature any more, because the challenge is over. It has dropped its question.
    SigningOver(CallId),
    /// Android's prompt has ended, with the signature in the binary form in which Android gives it (DER), or without one.
    Signed(CallId, Private<Result<Vec<u8>, SignerError>>),
    /// An answer has ended. **Every [`Action::Answer`] needs exactly one end,** also when its page was closed meanwhile, unless
    /// [`Action::Abandon`] has ended it.
    Answered(CallId, Private<Box<Result<Outcome, ApprovalError>>>),
    /// The registration of [`Action::Register`] has ended.
    Registered(CallId, Result<Box<PhoneRegistration>, ApprovalError>),

    /// Nothing but the time. To be sent when [`Devices::wake_at`](crate::Devices::wake_at) has come, and only when no other
    /// event waits: it ends the wait for an answer.
    Tick,
}

/// This phone in its account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// This phone's own device id: its X25519 key in lowercase hex.
    pub own_device: String,
    /// The registration of its approval key, if the store has one.
    pub registration: Option<PhoneRegistration>,
    /// The notices that the store has confirmed, as [`Action::Confirm`] named them.
    pub seen: Vec<Mark>,
    /// The deletion that the store has, as [`Action::KeepDeletion`] has given it.
    pub deletion: Option<Box<KeptDeletion>>,
}

/// A deletion that waits, as the store has it. It's the one thing that waits that is written down: a person who opens the app without a
/// connection has to be told that their account is about to be deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptDeletion {
    /// What the account has said about it.
    pub view: DeletionView,
    /// The account was asked how it stands. Otherwise it's from a notice, which has the time of the beginning.
    pub is_read: bool,
}

/// A device in the account's signed list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// Its X25519 key in lowercase hex.
    pub x25519_hex: String,
    /// Its Ed25519 key in lowercase hex. The name counts only for the device with both keys.
    pub ed25519_hex: String,
    /// Its name.
    pub name: String,
}

/// A tap on one of the two answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tap {
    /// The version of the page that was on the screen.
    pub version: Version,
    /// Which one.
    pub button: Button,
}

/// The two answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Refuses the new device, keeps the one that is to be removed, or stops the linking of two accounts. It answers with this
    /// one tap.
    No,
    /// Opens the field for the code. It never answers by itself.
    Yes,
}

/// What Android says about the approval key, without a prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyLook {
    /// It's there and can be used.
    There(P256PublicKey),
    /// There's none, or it can't be used any more, and a new one could be made.
    Gone,
    /// There's none, and none can be made, because the phone has no screen lock.
    NoScreenLock,
    /// Android 10 has a screen lock but no fingerprint or face is enrolled.
    NoFinger,
    /// Android 10 has a screen lock but no sensor for the check.
    NoSensor,
    /// Android couldn't say it. It's asked again at the next return to the front.
    NotKnown,
}

/// Why there's no key after [`Action::MakeKey`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoKey {
    /// The person closed the check.
    Stopped,
    /// The phone has no screen lock.
    NoScreenLock,
    /// Android 10 has a screen lock but no fingerprint or face is enrolled.
    NoFinger,
    /// Android 10 has a screen lock but no sensor for the check.
    NoSensor,
    /// Android couldn't make one for another reason.
    Failed,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Read the lists, and how it stands with the deletion of the account. Answered with one [`Event::Read`].
    Read(ReadId),
    /// Have the library renew the account's token. Answered with [`Event::Renewed`]. There's one of them at a time.
    Renew,

    /// Look whether Android has the approval key, without a prompt. Answered with [`Event::KeyLooked`].
    LookAtKey,
    /// Make the approval key **if there's none yet**, and give its public half. Answered with [`Event::KeyMade`].
    MakeKey(CallId),
    /// Register this key with the account. Answered with [`Event::Registered`].
    Register(CallId, P256PublicKey),
    /// Write the registration into the store.
    KeepRegistration(Box<PhoneRegistration>),
    /// The setup this removal was waiting for has ended.
    RemovalKeyed(crate::account_removal::Correlation, remove_computer::Keyed),
    /// Remove the registration from the store. The key stays: the account may take it again.
    ForgetRegistration,
    /// Remove the registration from the store and the key from Android. The phone has left the account.
    ForgetKey,

    /// Cancel the deletion of the account, with the phone's own token for the account. Send it once. Answered with [`Event::DeletionAnswered`].
    CancelDeletion(CallId),
    /// Keep this in the store in place of what is there, or remove it from there with `None`.
    KeepDeletion(Option<Box<KeptDeletion>>),

    /// Answer a card. **An answer leaves this crate only here.** Answered with [`Event::Answered`].
    Answer(Box<ToAnswer>),
    /// Show Android's prompt for this call and have the message signed that the library has given. Answered with
    /// [`Event::Signed`]. There's never more than one.
    OpenPrompt(CallId, PromptFor),
    /// Close Android's prompt. What it was asked for is over. No [`Event::Signed`] is needed for it any more.
    ClosePrompt(CallId),
    /// Hand this to the library as the end of its question. **A signature reaches the library only this way,** so none does
    /// after the person has left the page.
    GiveSignature(CallId, Private<Result<Vec<u8>, SignerError>>),
    /// Drop the library's call. Nothing was signed for it, so nothing was sent that counts. No end is needed for it any more.
    Abandon(CallId),

    /// Keep this mark in the store, and then give the notice its receipt. In this order: a receipt says "stored".
    Confirm(Mark),
    /// Go there. It's the end of a tap on an alert, or on a row that wasn't there any more.
    Show(Place),
    /// Remove the account's alerts from the screen: nothing waits any more.
    ClearAlerts,
    /// The account is over, by the word of its service. What follows is the same as if the connection had said it.
    AccountEnded(TerminalReason),
}

/// What [`Action::Answer`] has to be done with: the four things that the library's `decide` takes.
#[derive(Clone, Debug, PartialEq)]
pub struct ToAnswer {
    /// Its number.
    pub call: CallId,
    /// The registration of the approval key.
    pub registration: PhoneRegistration,
    /// The card that was on the screen.
    pub card: Private<Card>,
    /// The person's answer.
    pub answer: Answer,
}

/// What Android's prompt is for. The screen has a fixed sentence for each, and **nothing that came from outside may stand in
/// the prompt,** least of all the name that a device has given itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptFor {
    /// "Set up approvals on this phone"
    SetUp,
    /// "Approve the new device"
    ApproveDevice,
    /// "Cancel the device request"
    CancelDevice,
    /// "Remove the device now"
    RemoveDevice,
    /// "Replace the device's access token"
    ReplaceToken,
    /// "Cancel the device removal"
    CancelRemoval,
    /// "Stop the account merge"
    StopLink,
    /// The person signs out. A phone that has registered an approval key leaves its account only with a signature of that key. These
    /// rules never ask for it, but the one who shows Android's prompt needs all reasons in one place.
    ///
    /// Title: "Verify it's you to sign out". Text: "This phone leaves your CortexKit account."
    Leave,
    /// The person removes another computer from the account. As with `Leave`, these rules never ask for it.
    ///
    /// Title: "Verify it's you to remove this computer". Text: "It loses its place in your CortexKit account."
    RemoveComputer,
    /// The same for a single entry of the account, of which nobody can say that it's a whole computer.
    ///
    /// Title: "Verify it's you to remove this entry", with the same text.
    RemoveEntry,
}

/// Where to go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// The page of this card. It's open already.
    Page(CardId),
    /// The bell, at the section of the account.
    Bell,
    /// The new-device page reached from the alert over setup, in place of its checking page.
    SetupRequest(CardId),
}
