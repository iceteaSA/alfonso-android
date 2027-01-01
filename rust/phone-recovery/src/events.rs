//! What goes in and what comes out while a file is made.

use std::fmt;

use phone_approval::phone_signed::{Pairing, PublicKey};
use phone_approval::{Millis, NotHere, SignEnd};
use phone_wire::Json;

use crate::file::LockedFile;
use crate::kept::Kept;
use crate::page::{Facts, PageId};
use crate::passkey::{AskPasskey, PasskeyEnd, PasskeyId};

macro_rules! numbers {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        $($(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub(crate) u64);)*
    };
}

numbers! {
    /// One signature, from [`Action::Sign`] to its end.
    SignId,
    /// One sending, from [`Action::Send`] to its end.
    SendId,
    /// One writing into the store, from [`Action::Keep`] to its end.
    KeepId,
    /// One dialog for saving, from [`Action::Save`] to its end.
    SaveId,
}

/// Something that has happened. A computer is always named by its public key, in 64 hex digits, as the pairing has it.
///
/// What comes for a page or a number that is over changes nothing, so the caller needn't sort it out. An event can't be
/// copied, because one of them brings a secret.
#[derive(Debug)]
pub enum Event {
    /// The person opens the page of a card. Another page that was open stays as it is, but Android's own pages for it are
    /// closed.
    Open(Served),
    /// The person opens the page of a request from [`Making::unfinished`](crate::Making::unfinished). Its card may be gone by
    /// now.
    GoOn {
        /// The computer.
        computer: String,
        /// The card's id there.
        card: String,
    },
    /// A card has come by itself or with a list. To be said for each one of this kind, **also one that has ended.** It only
    /// counts for what this machine knows already.
    Came(Served),

    /// The page has gone without a touch on it: the screen has closed it, or something else has taken its place. **It answers nothing and
    /// gives nothing up,** so a file that isn't saved still waits. Android's own pages for it are closed, but for the one that may be
    /// writing.
    Closed,

    /// Whether this phone may sign for this computer's vault, and the time there. To be said when it's known, and whenever it
    /// changes. Without a session the word is [`NotHere::VaultIsAway`].
    Signs(String, Signs),
    /// Whether this phone has passkeys at all. Without a word it has. Without Google's services, for example, it hasn't.
    HasPasskeys(bool),
    /// A session with this computer has begun. What waits for it goes again at once.
    Connected(String),
    /// The phone isn't paired with this computer any more. Everything of it goes, but for a file that waits to be saved.
    Unpaired(String),

    /// The person has touched the page with this number.
    Tap(PageId, Touch),
    /// Android's page for a passkey has ended. **Every [`Action::AskPasskey`] needs an end,** also a late one after
    /// [`Action::EndPasskey`]: a passkey may have been made meanwhile, and the person has to hear of it.
    Passkey(PasskeyId, PasskeyEnd),
    /// Android's check for a signature has ended. **Every [`Action::Sign`] needs an end,** unless [`Action::EndSign`] has
    /// closed it.
    Signed(SignId, SignEnd),
    /// Whether the store has written a line. **Every [`Action::Keep`] needs an end.**
    Stored(KeepId, bool),
    /// A sending has ended. **Every [`Action::Send`] needs an end,** also a late one.
    Sent(SendId, SendEnd),
    /// The end of [`Action::Register`]: whether the vault of this computer has taken the key.
    Registered(String, bool),
    /// The dialog for saving has ended. **Every [`Action::Save`] needs an end.**
    Saved(SaveId, SaveEnd),

    /// Nothing but the time. To be sent when [`Making::wake_at`](crate::Making::wake_at) has come, and only when no other event
    /// waits: it ends the wait for what may stand in the queue.
    Tick,
}

/// A card of the kind `vault_recovery_passkey`, as a computer has served it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Served {
    /// The computer that has served it.
    pub computer: String,
    /// The id that the vault of this computer has: `fed-computer:` and the first 32 hex digits of the SHA-256 of its public
    /// key. **The caller works it out from the pairing and never takes it from the card.** When it isn't known, or when the
    /// statement is another vault's, the card can only be declined.
    pub vault: Option<String>,
    /// The card, exactly as it came.
    pub card: Json,
}

/// What is known about signing for one computer's vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signs {
    /// Whether this phone may.
    pub here: SigningHere,
    /// The time of day of this computer, less [`Now::steady`](phone_approval::Now::steady) at the same moment. `None` if it
    /// hasn't said any yet. Then the phone's own time stands in what is signed.
    pub clock: Option<Millis>,
}

/// Whether this phone may sign.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SigningHere {
    /// It may, with this.
    Ready {
        /// The public half of the approval key.
        key: PublicKey,
        /// The fingerprint under which the computer knows this phone.
        phone: Pairing,
    },
    /// It may not, or not yet.
    Not(NotHere),
}

/// What the person does with the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// "Make it with your fingerprint".
    Make,
    /// "Decline".
    Decline,
    /// "Try another password manager".
    AnotherManager,
    /// "Try again".
    TryAgain,
    /// "Save the file".
    Save,
    /// The cross, "Done", or going back.
    Close,
    /// "Leave", when the page asks whether to leave without saving.
    Leave,
    /// "Stay", on the same question.
    Stay,
}

/// The body of a reply.
#[derive(Clone, PartialEq, Eq)]
pub struct Body(pub Vec<u8>);

/// Only its size.
impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Body({} bytes)", self.0.len())
    }
}

/// The end of one sending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendEnd {
    /// The computer has replied. The whole body, which can still be a no.
    Replied(Body),
    /// The call itself was refused, with this code and any causes in its detail.
    Refused(String, Option<phone_causes::Reasons>),
    /// It surely wasn't sent.
    NotSent,
    /// The same, because the phone's storage couldn't write down what has to be written before it leaves. So it's in vain to send it
    /// again before that is written.
    NotStored,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// The end of the dialog for saving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveEnd {
    /// Every byte is written, and the file was closed without an error.
    Written,
    /// The person has closed the dialog.
    Closed,
    /// It couldn't be written. What was begun is deleted.
    Failed,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Ask Android for a passkey. Answered with [`Event::Passkey`].
    AskPasskey(AskPasskey),
    /// Close Android's page for this question.
    EndPasskey(PasskeyId),
    /// Have these bytes signed with the approval key, for which Android checks the person. Answered with [`Event::Signed`].
    Sign(Sign),
    /// Close Android's check. What was to be signed isn't wanted any more.
    EndSign(SignId),
    /// Write this line, in the place of the last one of the same request. Answered with [`Event::Stored`]. Lines are written
    /// and deleted in the order of the actions.
    Keep(KeepId, Kept),
    /// Delete the line of this request.
    Forget {
        /// The computer.
        computer: String,
        /// The vault's id of the request.
        request: String,
    },
    /// Register this phone's approval key anew, with the computer and with its vault. Answered with [`Event::Registered`].
    Register(String),
    /// Send a call. Answered with [`Event::Sent`]. The same bytes can be given again, each time with a new number.
    Send {
        /// The number of this sending.
        id: SendId,
        /// The call.
        call: Call,
        /// It may leave only before this moment on the steady clock. After that the end is [`SendEnd::NotSent`].
        until: Millis,
    },
    /// Open Android's dialog for a new file, and write these bytes. Answered with [`Event::Saved`].
    Save {
        /// The number of this dialog.
        id: SaveId,
        /// The name that the dialog begins with.
        name: String,
        /// What is written.
        file: LockedFile,
    },
}

/// Bytes to be signed.
#[derive(Clone, PartialEq, Eq)]
pub struct Sign {
    /// The number.
    pub id: SignId,
    /// The computer that has asked, for the words on Android's page.
    pub computer: String,
    /// What the card says, for the same.
    pub facts: Facts,
    /// Exactly what is signed, with ECDSA on P-256 and SHA-256.
    pub bytes: Vec<u8>,
}

/// Without the bytes, which are a permission together with their signature.
impl fmt::Debug for Sign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sign({:?} for {})", self.id, self.computer)
    }
}

/// A call of a computer. Both calls of this crate change something there.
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
