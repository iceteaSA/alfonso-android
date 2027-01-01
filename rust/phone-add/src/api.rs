use std::fmt;

use add_computer_page::{Find, PairingCode};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cortexkit_add_computer::{
    AboutNewComputer, Account, Approval, ApprovingDevice, PairedComputer,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use zeroize::Zeroizing;

use crate::{ButtonKey, Link, Network, Secret};
use add_computer_page::TheirName;

macro_rules! redacted {
    ($($name:ident),+ $(,)?) => {$(
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($name), "(redacted)"))
            }
        }
    )+};
}

/// Bytes that must not appear in debug output and are wiped when dropped.
#[derive(Clone, PartialEq, Eq)]
pub struct Bytes(Zeroizing<Vec<u8>>);

impl Bytes {
    /// Takes ownership of the bytes. Do not retain an unprotected copy.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Borrows the bytes for the operation that needs them.
    pub fn expose(&self) -> &[u8] {
        &self.0
    }
}

impl Serialize for Bytes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.encoded())
    }
}

impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let encoded = <&str>::deserialize(deserializer)?;
        URL_SAFE_NO_PAD
            .decode(encoded)
            .map(Self::new)
            .map_err(|_| serde::de::Error::custom("invalid encoded bytes"))
    }
}

impl Bytes {
    pub(crate) fn encoded(&self) -> Zeroizing<String> {
        Zeroizing::new(URL_SAFE_NO_PAD.encode(self.expose()))
    }
}

/// Both clocks are supplied by the adapter, never read by the machine.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    /// Milliseconds on a clock that includes sleep and cannot be set.
    pub steady: u64,
    /// Unique boot identifier. A receipt can never cross it.
    pub boot: u64,
    /// Unix milliseconds on the wall clock, which can move in either direction.
    pub wall: u64,
}

/// Account and phone identity already established by this device, not by an add reply.
#[derive(Clone, PartialEq, Eq)]
pub struct Identity {
    /// Account and verified account signing key for the encrypted exchange.
    pub account: Account,
    /// The installed phone's identity as seen by Connected Devices.
    pub phone: ApprovingDevice,
    /// Registered account approval key ID, also used to look up the hardware key.
    pub key_id: String,
    /// The registered approval key in SEC1 P-256 form, read from this device.
    pub public_key: Vec<u8>,
}

/// A computer from this phone's own bindings, not an account-list row.
#[derive(Clone, PartialEq, Eq)]
pub struct Binding {
    /// The name, machine ID and device key from this pairing.
    pub computer: PairedComputer,
    /// The exact pairing on which the computer knows this phone.
    pub pairing_id: String,
    /// The phone's local pairing number, never included in the signed text.
    pub local_pairing: i64,
    /// The approval key ID accepted on this pairing, if the phone can change anything there.
    pub approval_key: Option<String>,
    /// Whether a session for this exact binding is connected now.
    pub connected: bool,
}

/// A service refusal. This describes the reply, not the action the page should take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Refusal {
    BadRequest,
    FeatureUnavailable,
    AddNotFound,
    AddConflict,
    EnrollLimit,
    KeyLimit,
    AccountDeletionPending,
    DeviceApprovalRequired,
    ApprovalUnavailable,
    NetworkDiffers,
    EnrolledElsewhere,
    EnrollConflict,
    KeyRetired,
    AddLimit,
    ChallengeLimit,
    RateLimited,
    AuthFailed,
    DeviceTokenExpired,
    AccountNotActive,
    ActionKeyRequired,
    ApproverRemoved,
    ApproverChanged,
    ChallengeExpired,
    ChallengeSpent,
    SignatureInvalid,
    EnrollmentConflict,
    EnrollmentNotFound,
    EnrollmentCancelled,
    EnrollmentAlreadyActive,
    ActivationPending,
    SequenceExhausted,
    ClientTooOld,
    Other(u16),
}

/// Why a call did not leave the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum NotSent {
    InvalidInput,
    Unavailable,
    AlreadyReading,
}

/// Why the effect of a call could not be established.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Unknown {
    NoAnswer,
    InvalidReply,
}

/// The service's answer is not usable. In particular, `Unknown` does not mean a write failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallError {
    /// The call did not leave the phone.
    NotSent(NotSent),
    /// Nobody knows whether the call took effect.
    Unknown(Unknown),
    /// The service refused it, with its retry time when present.
    Refused(Refusal, Option<u64>),
    /// The driver rebuilt the challenge and found that the reply did not match.
    TranscriptMismatch,
}

/// A successful take, not yet authenticated by the encrypted exchange.
pub struct Taken {
    /// The request named in the reply.
    pub request: String,
    /// Exact inner message 0, after removing the service's wrapper.
    pub m0: Bytes,
    /// The service's deadline in Unix milliseconds.
    pub expires_at_ms: u64,
}

/// The service's exchange state, which cannot stand in for an authenticated receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum ExchangeState {
    Open,
    Taken,
    Declined,
    Approved,
    Ended,
}

/// Messages returned by one poll.
pub struct Messages {
    /// The request named in the reply.
    pub request: String,
    /// Whether the exchange has ended at the service.
    pub state: ExchangeState,
    /// The service's deadline in Unix milliseconds.
    pub expires_at_ms: u64,
    /// Message 2 or 4, with the original inner bytes.
    pub messages: Vec<(u8, Bytes)>,
    /// The service's network observation, not an authenticated detail of the computer.
    pub network: Option<Network>,
}

/// Authentic exchange facts used by the account driver to rebuild its challenge.
#[derive(Clone, Serialize, Deserialize)]
pub struct Facts {
    /// The request bound by the exchange.
    pub request: String,
    /// The account already verified by this phone.
    pub account: String,
    /// The exact inner bytes of the first message.
    pub m0: Bytes,
    /// The keys, name, platform and membership authenticated in message 2.
    pub computer: AboutNewComputer,
    /// False for the same network, true for all others.
    pub far: bool,
    /// The wait for the network classification at the press, either zero or ten minutes.
    pub wait_ms: u64,
    /// The phone's device key, used as the service actor ID.
    pub device_id: String,
    /// The phone's registered approval key ID.
    pub key_id: String,
}

/// An approval or cancellation challenge already compared by the account driver with its order.
#[derive(Clone)]
pub struct Challenge {
    /// The service's strictly validated challenge ID.
    pub id: String,
    /// The exact locally rebuilt text, not unverified text from a reply.
    pub text: Bytes,
    /// The service's deadline in Unix milliseconds.
    pub expires_at_ms: u64,
}

/// State in a readable row of the service's additions list.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[allow(missing_docs)]
pub enum AddState {
    Waiting,
    Ready,
    Joined,
    Cancelled,
    Expired,
}

/// By what the service knows this phone when it signs.
#[derive(Clone, PartialEq, Eq)]
pub struct Approver {
    /// Its device key.
    pub device_id: String,
    /// Its registered approval key.
    pub key_id: String,
}

/// A readable account addition returned by approve, cancel or list.
#[derive(Clone, Deserialize, Serialize)]
pub struct AddView {
    /// Its request ID.
    pub request: String,
    /// The account that holds the row.
    pub account: String,
    /// The new computer's X25519 public key.
    pub device_id: String,
    /// The name the service stored.
    pub name: String,
    /// The approved computer's platform.
    pub platform: cortexkit_add_computer::Platform,
    /// The network that was signed.
    pub far: bool,
    /// The approver had a proof of its own that both are on the same network. Only a computer can have one.
    #[serde(default)]
    pub same_proved: bool,
    /// Its current state at the service.
    pub state: AddState,
    /// Unix milliseconds at which the service accepted the approval.
    pub approved_at_ms: u64,
    /// Unix milliseconds at which the computer can join.
    pub works_at_ms: u64,
    /// The device key of the approver.
    pub approver_device_id: String,
    /// The name of the approving device.
    pub approver_name: String,
}

impl AddView {
    /// The network in the service's words, as it stands in the text to be signed.
    pub(crate) fn network(&self) -> &'static str {
        match (self.far, self.same_proved) {
            (true, _) => "other",
            (false, true) => "same_proved",
            (false, false) => "same",
        }
    }
}

/// One list row. An unreadable row never proves an approval is gone.
#[derive(Clone)]
pub enum ListedAdd {
    /// A usable account row.
    Readable(AddView),
    /// A row whose state or other fields could not be read, with its ID if known.
    Unreadable(Option<String>),
}

/// The account's list of additions.
pub struct Listing {
    /// In the service's order, the newest first.
    pub rows: Vec<ListedAdd>,
    /// What the service's clock said, in Unix milliseconds.
    pub service_ms: Option<u64>,
}

impl From<Vec<ListedAdd>> for Listing {
    fn from(rows: Vec<ListedAdd>) -> Self {
        Self {
            rows,
            service_ms: None,
        }
    }
}

/// A durable chance to make one exchange attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStart {
    /// It was written. Only this permits exchanging message 1.
    Started,
    /// This run was attempted already, independent of how the code was entered.
    AlreadyTried,
    /// The rolling limits refused the run, with milliseconds until they clear.
    Limited(u64),
    /// The store has not confirmed that this run was written.
    Failed,
}

/// What happened to a started run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunOutcome {
    /// An authenticated message 2 was read.
    Good,
    /// No message 2 was authenticated. This counts against the limits.
    WithoutResult,
}

/// The authenticated phase of a sealed row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Phase {
    /// A positive receipt has not been stored. Never approve from this phase.
    Deciding = 1,
    /// A positive receipt was authenticated and its outcome committed.
    Approving = 2,
    /// The account or statement route accepted the decision.
    Added = 3,
    /// The person started taking the decision back.
    Removing = 4,
}

/// A sealed row opened by the store for this account, with its compare-and-write guard.
pub struct Record {
    /// The phase supplied by the store, including versions this crate cannot read.
    pub phase: u32,
    /// The revision returned by the store.
    pub revision: i64,
    /// The opaque opened bytes, not for logging or interpretation by the adapter.
    pub content: Bytes,
}

/// The outcome of a compare-and-write operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    /// The new revision, from the write transaction itself.
    Row(i64),
    /// The row was deleted or was already absent, as expected by the compare.
    Deleted,
    /// The comparison failed. Read the current row rather than retrying the write.
    Conflict,
    /// The write was definitely not committed, such as a full disk.
    Failed,
    /// A commit cannot be ruled out. Read the actual row.
    Unknown,
}

/// Input to a compare-and-write operation on the one record for an account.
pub struct Write {
    /// The last observed revision. `None` requires that the row is absent.
    pub expected: Option<i64>,
    /// The replacement, or `None` to delete it.
    pub value: Option<(Phase, Bytes)>,
}

/// A pairing key whose certificate chain can attest that this phone runs a release build.
pub struct MadeProof {
    /// The local handle for the key used in subsequent sessions, never private key bytes.
    pub key: String,
    /// Leaf first, DER encoded. An empty chain means no build proof is sent.
    pub chain: Vec<Bytes>,
}

/// The result of the system's person check and, if requested, P-256 signature.
pub enum Checked {
    /// The check passed; the signature is DER when the order was `Sign`.
    Passed(Option<Bytes>),
    /// The person stopped the check.
    Cancelled,
    /// The check could not run, or the system ended it without a decision.
    Interrupted,
    /// The Android device has no configured screen lock.
    NoScreenLock,
}

/// What the system prompt must show about the decision the person made on the sheet.
#[derive(Clone, PartialEq, Eq)]
pub struct ConsentPrompt {
    /// The new computer's name, to be quoted using the same words as the page.
    pub name: TheirName,
    /// Whether the account service saw the computer on another network.
    pub from_other_network: bool,
    /// Whether the computer is already in this account.
    pub only_connects: bool,
}

/// Why the person is asked to authorize a signature.
#[derive(Clone, PartialEq, Eq)]
pub enum SignFor {
    /// The decision displayed by the addition page.
    Consent(ConsentPrompt),
    /// Taking back an addition, not letting a computer in.
    Cancel,
}

/// What the phone will need from the exact acknowledged exchange when pairing support is available.
#[derive(Clone, Deserialize, Serialize)]
pub struct Pairing {
    /// The request for which the new computer stored approval.
    pub request: String,
    /// The run authenticated by the exchange.
    pub run: [u8; 32],
    /// The new computer's authenticated identity.
    pub computer: AboutNewComputer,
    /// The exact approval it stored.
    pub approval: Approval,
    /// The local release-proof key, if one was made for this exchange.
    pub proof_key: Option<String>,
}

/// The exact transport destination of one statement delivery.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct Destination {
    /// Its device key as fixed at the press.
    pub device_key: String,
    /// Its pairing ID as fixed at the press. Never substitute a later pairing.
    pub pairing_id: String,
    /// The phone's local pairing number, required before a direct delivery.
    pub local_pairing: i64,
}

/// Events unrelated to an order, or the numbered answer to one.
#[allow(missing_docs)]
pub enum Event {
    Woke,
    Online,
    /// The client's previous read ended and released the poll slot.
    PollSlotFreed,
    Scanned(Secret),
    Typed(Secret),
    CameraForbidden,
    CameraAllowed,
    Pressed(ButtonKey),
    Closed,
    Identity(Identity),
    AccountGone,
    Paired(Vec<Binding>),
    Network {
        request: String,
        network: Network,
    },
    Connected {
        request: String,
        recipient: Option<Destination>,
        local_pairing: i64,
    },
    RemovedElsewhere {
        request: String,
        device_id: Option<String>,
    },
    Answer {
        number: u64,
        answer: Answer,
    },
}

/// Typed answers to the corresponding work. Mismatched and stale answers do nothing.
#[allow(missing_docs)]
pub enum Answer {
    Taken(Result<Taken, CallError>),
    RunStarted(RunStart),
    Messages(Result<Messages, CallError>),
    Sent(Result<(), CallError>),
    Challenge(Result<Challenge, CallError>),
    Proof(Option<MadeProof>),
    Checked(Checked),
    Written(Written),
    ReadRecord(Option<Record>),
    AddView(Result<AddView, CallError>),
    Listed(Result<Listing, CallError>),
    Delivered(Option<Link>),
    PairingStored(bool),
    /// Whether the storage has taken what [`Work::Remember`] has brought.
    Remembered(bool),
    /// Whether the page stands there that [`Work::OpenRemoval`] has asked for. Only [`Notices`](crate::Notices) waits for it.
    Opened(bool),
}

/// A unit of work. For a numbered answer, use the number on its containing order.
#[allow(missing_docs)]
pub enum Work {
    Take {
        find: Find,
    },
    BeginRun {
        digest: [u8; 32],
        wall_ms: u64,
    },
    FinishRun {
        digest: [u8; 32],
        outcome: RunOutcome,
    },
    SendMessage {
        request: String,
        body: Bytes,
    },
    ReadMessages {
        request: String,
        after: u8,
        wait_s: u8,
    },
    Challenge(Facts),
    MakeProof {
        device_key: String,
        challenge: [u8; 32],
    },
    Sign {
        key_id: String,
        text: Bytes,
        prompt: SignFor,
    },
    CheckPerson(ConsentPrompt),
    Write(Write),
    ReadRecord,
    Approve {
        request: String,
        body: Bytes,
    },
    LeaveStatement {
        request: String,
        body: Bytes,
    },
    Deliver {
        destination: Destination,
        array: Bytes,
    },
    StopDelivery {
        number: u64,
    },
    CancelChallenge {
        selected: AddView,
        approver: Approver,
        /// Only for an addition of this phone, which still has the exchange.
        facts: Option<Box<Facts>>,
    },
    Cancel {
        request: String,
        body: Bytes,
    },
    ListAdds {
        account: String,
    },
    Decline {
        request: String,
    },
    StorePairing(Box<Pairing>),
    EndPairing {
        request: String,
        device_id: Option<String>,
    },
    DropUnusedProof {
        key: String,
    },
    Close,
    OpenSettings,
    OpenComputers,
    OpenComputer {
        device_id: String,
    },
    OpenRemoval {
        device_id: String,
        /// The name of the device on which somebody allowed it, for a computer that another device has added.
        by: Option<String>,
    },
    SignIn,
    /// Close the page and hand this to the pairing, as if it had been read there: it's the code of a computer that has Alfonso already.
    PairInstead(PairingCode),
    /// Keep this about an addition, or forget it.
    Remember {
        request: String,
        content: Option<Bytes>,
    },
    /// The list was read. Additions up to `since` are older than this phone in its account, and the marks up to `marks` are done.
    KeepReading {
        since: u64,
        marks: u64,
    },
    /// No addition waits for the person, so the alerts about them that came before this steady time are over.
    ClearAlerts {
        before: u64,
    },
}

/// An order along with the number to return if it expects an answer.
#[derive(Debug)]
pub struct Order {
    /// Unique while this machine instance lives.
    pub number: u64,
    /// What to do, with the exact request bytes where applicable.
    pub work: Work,
}

redacted!(
    Bytes,
    Identity,
    Binding,
    Taken,
    Messages,
    Facts,
    Challenge,
    Approver,
    AddView,
    ListedAdd,
    Listing,
    Record,
    Write,
    MadeProof,
    Checked,
    ConsentPrompt,
    SignFor,
    Pairing,
    Destination,
    Event,
    Answer,
    Work,
);
