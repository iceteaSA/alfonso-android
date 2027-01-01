//! What a feature hears, and what it can order.

use std::fmt;
use std::sync::Arc;

use phone_approval::phone_signed::ChoiceGrant;
pub use phone_approval::{Checked, NoCheck, SignEnd};
use phone_causes::Reasons;
pub use phone_changes::Call;
use phone_changes::{Owed, SavedReset};
use phone_hiring::HireRequest;
use phone_link::ComputerId;
use phone_views::{ComputerKey, ComputerName, FonsoId, Millis, QuestionId, RoomId};
use zeroize::Zeroizing;

use crate::android::{AndroidEnd, AskAndroid};
use crate::facts::Portrait;
use crate::owed::SawNotices;
use crate::told::Told;

/// Names one opening of a page. It's never the same again, also not in another core.
pub type PageNumber = u64;

/// A session with a computer, by the number that the driver has given it. No two sessions have the same, whatever their computers are.
pub type Session = u64;

/// Something that the feature has ordered: a question, a watch, a tap, a signature and so on. **The feature gives the numbers, and all
/// of these share them. It never uses one twice.** [`Numbers`](crate::Numbers) does that for a crate with ids of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(pub u64);

/// Something that has happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Event<O, I> {
    /// The [facts](crate::Facts) aren't those of the last call any more. It's also the first event of all.
    Facts,

    /// The page was opened. Lay it ready with [`Order::Shows`] at once, because the person sees nothing until then. If one was open, it
    /// has got its [`Closed`](Self::Closed) before.
    Opened(PageNumber, O),
    /// The person has done something on the open page.
    Input(PageNumber, I),
    /// A durable transcript for this form. It can be replayed after Android restores an older snapshot; insert each recording only once.
    Said(PageNumber, String, Said),
    /// The page was closed: by the person, by another one of this feature, or by [`Order::Ends`]. What was asked for it is still under
    /// way, and it's up to the feature to [forget](Order::Forget) it.
    Closed(PageNumber),

    /// The end of an [`Order::Ask`]: the body of the answer, or why there is none.
    Answered(Number, Result<Vec<u8>, Failure>),
    /// The computer has opened this watch. It can come long after the order, when others have to end before.
    WatchStands(Number),
    /// The watch has brought something.
    Frame(Number, Vec<u8>),
    /// The watch is over or was refused. It can be opened again with a new number.
    WatchEnded(Number, Result<(), Failure>),
    /// The end of an [`Order::Fetch`]: what the web has answered, or why nothing has come.
    Fetched(Number, Result<Fetched, Failure>),
    /// The end of an [`Order::Tap`]. It comes also when the page was closed long ago.
    Tapped(Number, TapEnd),
    /// A tap has gone to the wire client on this session and may ask one of these questions.
    Expects(ComputerKey, Session, u64, ExpectedQuestions),
    /// That tap no longer waits for an answer. The last member says whether an answer came from the computer.
    ExpectsNoMore(ComputerKey, Session, u64, bool),
    /// The end of an [`Order::Sign`].
    Signed(Number, SignEnd),
    /// The end of an [`Order::Check`]. **Only [`Checked::Verified`] is a yes.**
    Checked(Number, Checked),
    /// The end of an [`Order::Register`]: the vault knows this phone's keys now, or with which code it has refused them. `Err(None)` when
    /// there was no answer, or no session.
    Registered(Number, Result<(), Option<String>>),
    /// The end of an [`Order::DepositKey`]. `None` when the phone has none, or when the page isn't uppermost any more.
    DepositKey(Number, Option<DepositSecret>),
    /// The answer to an [`Order::Find`].
    Found(Key, Found),
    /// The end of an [`Order::Android`]. **It comes in any case, once,** also when the order was [forgotten](Order::Forget) and when the page
    /// is gone: somebody may have made a passkey or written a file before Android's page has closed.
    Android(Number, AndroidEnd),

    /// The phone's screen lock has closed, and whoever opens it may be somebody else. **Drop what was typed and must stay secret, and
    /// every yes that hasn't left yet.** A signature or a check that was asked for ends as cancelled right behind this. Neither Android's
    /// prompt for one of them nor the app going to the back says it.
    Locked,
    /// The moment has come that [`wake_at`](crate::Feature::wake_at) has named.
    Wakes,
}

/// Spoken words, without their audio. A restored form receives no cursor and inserts at the end of the field.
#[derive(Clone, PartialEq, Eq)]
pub struct Said {
    /// The stable recording ID, for remembering which words are already in the snapshot.
    pub recording: String,
    /// The transcript.
    pub words: String,
    /// A position in UTF-16 units, only in the core that recorded it.
    pub cursor: Option<usize>,
}

impl fmt::Debug for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Said").finish_non_exhaustive()
    }
}

/// One field owned by a form, even when there is no computer yet to take its speech.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpokenField {
    /// A name chosen by the feature that stays the same across app versions.
    pub name: String,
    /// The random ID of the form, the same in every snapshot of it.
    pub form: String,
    /// The computer and Fonso for a new recording. Existing recordings keep their original computer.
    pub speaker: Option<(ComputerKey, FonsoId)>,
    /// The field's text number, not its cursor or selection.
    pub edition: u32,
}

/// What was kept under a key.
#[derive(Clone, PartialEq, Eq)]
pub enum Found {
    /// Nothing.
    Nothing,
    /// This.
    Value(Vec<u8>),
    /// Something is there, and nobody can open it any more. Only for a [sealed](Place::Sealed) key. **It isn't the same as nothing:** what was
    /// done and written down there was done.
    Unreadable,
}

impl Found {
    /// The value, for a feature to which something unreadable is as good as nothing.
    pub fn value(self) -> Option<Vec<u8>> {
        match self {
            Self::Value(value) => Some(value),
            Self::Nothing | Self::Unreadable => None,
        }
    }
}

/// For whoever has it in its hands and can't fail to open it.
impl From<Option<Vec<u8>>> for Found {
    fn from(value: Option<Vec<u8>>) -> Self {
        value.map_or(Self::Nothing, Self::Value)
    }
}

/// Only the size of the value.
impl fmt::Debug for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nothing => f.write_str("Nothing"),
            Self::Value(value) => write!(f, "Value({} bytes)", value.len()),
            Self::Unreadable => f.write_str("Unreadable"),
        }
    }
}

/// The private half of the key with which this phone seals what the person types for a vault. The vault knows the other half, and takes
/// nothing that was sealed with another one.
///
/// **Seal with it at once, and keep it nowhere.** All copies of the event share one place in memory, and the last one overwrites it.
#[derive(Clone, PartialEq, Eq)]
pub struct DepositSecret(Arc<Zeroizing<[u8; 32]>>);

impl DepositSecret {
    /// Takes the raw X25519 key over.
    pub fn new(key: Zeroizing<[u8; 32]>) -> Self {
        Self(Arc::new(key))
    }

    /// A copy that overwrites itself.
    pub fn bytes(&self) -> Zeroizing<[u8; 32]> {
        Zeroizing::clone(&self.0)
    }
}

/// Without the key.
impl fmt::Debug for DepositSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DepositSecret(..)")
    }
}

/// What the web has answered.
#[derive(Clone, PartialEq, Eq)]
pub struct Fetched {
    /// The status of HTTP, whatever it is. A redirect isn't followed and comes as its status.
    pub status: u16,
    /// The body, whole.
    pub body: Vec<u8>,
}

/// Only its size.
impl fmt::Debug for Fetched {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Fetched({}, {} bytes)", self.status, self.body.len())
    }
}

/// Why a question or a watch brought nothing.
#[derive(Clone, PartialEq, Eq)]
pub enum Failure {
    /// The service or the computer has refused it.
    Refused {
        /// The code.
        code: String,
        /// What belongs to it, as JSON.
        detail: Option<Vec<u8>>,
        /// The computer's sentence. **Never shown by itself:** the screens have the sentences, by the code. For the few refusals whose
        /// sentence says something that stands nowhere else.
        message: Option<String>,
    },
    /// The patience of the order is used up.
    TooSlow,
    /// The session has ended, or it was over when it was ordered. The same without a session's end when the way to the service was lost,
    /// as when it restarts, and for a watch that had to give its place to the uppermost page.
    Lost,
    /// The computer is there and says that the service can't be reached, with the reasons for it. **It counts like [`Lost`](Self::Lost),**
    /// and only a page that has nothing better to say puts the reasons into words.
    NotThere(Reasons),
    /// The question has surely never left the phone, because it was [taken back](Order::TakeBack) in time.
    NotSent,
}

impl Failure {
    /// What is said about why it brought nothing, by the service or by the way to it.
    pub fn reasons(&self) -> Option<Reasons> {
        match self {
            Self::Refused { detail, .. } => Reasons::of(detail.as_deref()?),
            Self::NotThere(reasons) => Some(reasons.clone()),
            Self::TooSlow | Self::Lost | Self::NotSent => None,
        }
    }
}

/// Without the detail and the sentence, which can hold names.
impl fmt::Debug for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::TooSlow => f.write_str("TooSlow"),
            Self::Lost => f.write_str("Lost"),
            Self::NotThere(_) => f.write_str("NotThere"),
            Self::NotSent => f.write_str("NotSent"),
        }
    }
}

/// What became of a tap.
#[derive(Clone, PartialEq, Eq)]
pub enum TapEnd {
    /// The service has answered. The whole body. It's empty for a [known](Change::Known) tap whose answer was lost, when a look has shown
    /// that it's done.
    Done(Vec<u8>),
    /// It wasn't done.
    Refused {
        /// The code.
        code: String,
        /// What belongs to it, as JSON.
        detail: Option<Vec<u8>>,
        /// The computer's sentence, as in [`Failure::Refused`].
        message: Option<String>,
    },
    /// Surely nothing has happened. The person may try again.
    NotSent,
    /// The phone's storage couldn't write it down, and without that nothing leaves. The computer has nothing to do with it.
    NotStored {
        /// The storage is full. Otherwise it has refused for another reason.
        is_full: bool,
    },
    /// Nobody knows whether it was done. **It never goes again by itself.** Read how it stands, and show that.
    MayHaveRun,
}

/// Without the body, which can hold names.
impl fmt::Debug for TapEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Done(body) => write!(f, "Done({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::NotSent => f.write_str("NotSent"),
            Self::NotStored { is_full } => write!(f, "NotStored(full: {is_full})"),
            Self::MayHaveRun => f.write_str("MayHaveRun"),
        }
    }
}

/// A checked grant for one tap. Its rows and the bytes behind them aren't for the record.
#[derive(Clone, PartialEq, Eq)]
pub struct TapGrant(Box<ChoiceGrant>);

impl TapGrant {
    /// Carry one checked choice without exposing it through the order's debug output.
    pub fn new(grant: Box<ChoiceGrant>) -> Self {
        Self(grant)
    }

    /// The checked choice. The signer still checks that a tap is enough and that it can sign now.
    pub fn grant(&self) -> &ChoiceGrant {
        &self.0
    }
}

impl fmt::Debug for TapGrant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TapGrant(..)")
    }
}

/// Something to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Order<O, P> {
    /// Ask a computer something. The operation has to stand as a question in [`phone_wire::operations`].
    Ask {
        /// For the answer.
        number: Number,
        /// In which session, from the [facts](crate::Computer::session).
        session: Session,
        /// What.
        call: Call,
        /// How long the service may take. It counts from the moment at which the question leaves, and not while it waits for a place.
        /// [`phone_link::Patience`] learns it for each kind of question.
        patience: Millis,
    },
    /// Open a watch. The operation has to stand as a watch in the table.
    Watch {
        /// For what it brings.
        number: Number,
        /// In which session.
        session: Session,
        /// What.
        call: Call,
    },
    /// Ask the public catalog in the web for this path, with everything behind it that belongs to the address. Only for a feature that
    /// [`FETCHES`](crate::Feature::FETCHES). It's a plain GET to `https://catalog.cortexkit.io`: without an account, a cookie or anything
    /// else that says who asks, and nothing is kept between two of them. **So nothing about the person may stand in the path either,** such
    /// as what they search for. An answer has at most 1 MB, and three are fetched at the same time.
    Fetch {
        /// For the answer.
        number: Number,
        /// The path, from its first `/` on.
        path: String,
        /// How long all of it may take, from the moment at which it leaves.
        patience: Millis,
    },
    /// Nobody waits for this question any more, this watch has to close, or this signature or check isn't wanted: Android's prompt closes. A tap
    /// can't be taken back, and forgetting it does nothing. For a [page of Android's](Self::Android) this only closes it, and its end still
    /// comes.
    Forget(Number),
    /// Withdraw a question or a [`TapOnce`](Self::TapOnce) that hasn't left yet. It still gets its end, as not sent if withdrawn.
    TakeBack(Number),

    /// Change something on a computer, because the person has tapped.
    Tap(Tap),
    /// Make one attempt at a feature's own change. Any further attempt must come from another tap.
    TapOnce(Tap),
    /// Have the person sign with the approval key. Only for a page that is open and in front.
    Sign {
        /// For the signature.
        number: Number,
        /// Exactly what is signed, with ECDSA on P-256 and SHA-256.
        bytes: Vec<u8>,
        /// What Android's prompt says. Nothing in it comes from outside.
        sentence: Sentence,
    },
    /// Sign one everyday permission for the visible page using a second key already registered in this session.
    /// Ends with [`Event::Signed`]. It never introduces a key or falls back to [`Self::Sign`].
    SignByTap {
        /// For the signature.
        number: Number,
        /// The computer where the person allows the permission.
        computer: ComputerId,
        /// The session with that computer at the press.
        session: Session,
        /// The checked choice that the person saw.
        grant: TapGrant,
    },
    /// Tell the vault of this computer this phone's keys once more, after it has said `phone_not_registered`. The core does it by itself in
    /// each session, so nobody needs this before a vault has said that.
    Register {
        /// For the end.
        number: Number,
        /// The computer. Without a session it ends at once.
        computer: ComputerId,
    },
    /// Give the key with which something is sealed for a vault. Only for the feature that [`SEALS`](crate::Feature::SEALS), and only while
    /// its page lies uppermost. Order it when everything else for the seal is there.
    DepositKey(Number),

    /// Have Android find out whether it's the person, without a signature: for something that nobody else may do who holds the phone for a
    /// moment. Everything else is as for [`Sign`](Self::Sign).
    Check {
        /// For the end.
        number: Number,
        /// What the check is for.
        what: CheckFor,
    },

    /// Open one of Android's own pages. Only for a page that is open and in front, and only one at a time, as for [`Sign`](Self::Sign):
    /// otherwise it ends as [`Cancelled`](AndroidEnd::Cancelled) at once. The person takes as long as they like.
    ///
    /// **It always has its end,** unlike everything else that can be [forgotten](Self::Forget): that only closes Android's page.
    Android {
        /// For the end.
        number: Number,
        /// Which page.
        what: AskAndroid,
    },

    /// Keep this in the place of what is kept under the key, or with `None` nothing any more.
    Keep {
        /// The key.
        key: Key,
        /// The computer that it's about. Then it goes when that is unpaired. Its [`ComputerId`] is another one in each core: a key or
        /// a value that has to name a computer names its [key](crate::Computer::key).
        about: Option<ComputerId>,
        /// The value.
        value: Option<Vec<u8>>,
    },
    /// Say what is kept under this key.
    Find(Key),

    /// This is the page now. The screen gets the newest one and skips those between.
    Shows(PageNumber, P),
    /// This page shows these pictures: always the whole list, and an empty one for none. It ends with the page. They are fetched and drawn
    /// in this order, before those of the pages below, and come in the facts, see [`Facts::face`](crate::Facts::face). So give the list again when the
    /// page shows others, and not with each page.
    Portraits(PageNumber, Vec<Portrait>),
    /// The whole list of dictation fields on this page. Removing one (or ending the page) deletes its recordings.
    /// Declare the fields when a restored form opens, even if no computer is known yet. The core will then know which recordings to keep.
    Dictates(PageNumber, Vec<SpokenField>),
    /// The page is over, for a reason that lies in the thing itself. It can have a last word for the screen, as a page. When the person
    /// can still read something on it, don't end it: they close it.
    Ends(PageNumber, Option<P>),
    /// Open the page of this feature by itself, over whatever is there. **Only for what can't wait until the person comes to it.** The
    /// screen opens it as if the person had, so an [`Event::Opened`] follows a moment later. While the app isn't in front this does
    /// nothing. Order it again when the facts say that it is.
    Calls(O),
    /// Go to another page of the app.
    GoTo(GoTo),

    /// The person has read that nobody knows whether this saved reset was used. See
    /// [`Facts::saved_resets`](crate::Facts::saved_resets).
    ResetIsRead(SavedReset),

    /// The person hires a Fonso. It's no tap: it's written down with all its words, and goes out again with the same bytes until the computer
    /// has said what became of it, also at the next start of the app. How it stands is in [`Facts::hires`](crate::Facts::hires), from the
    /// moment at which it's written down. **Only with a touch, and never before the facts have hires at all.**
    Hire(HireRequest),
    /// The person wants this hire to go out once more, by its key.
    HireAgain(String),
    /// The person has seen how this hire has ended. It leaves the facts, but not as long as somebody may have been hired without the phone
    /// knowing it.
    HireSeen(String),
    /// This computer has to hear some time that the person has read a notice, has put it away, or wants none like it for a while. **No page
    /// waits for it:** it's written down, goes when the computer is there, also after the next start, and twice does no harm. The newest one
    /// about a notice takes the place of the older one. It stands in [`Facts::owed`](crate::Facts::owed) at once, and a refusal in
    /// [`Facts::not_owed`](crate::Facts::not_owed).
    ///
    /// The person can also have put away what a room [has refused](Owed::PostSettled). That stands in no facts, and the room lists it until it
    /// has heard this, so show it as gone from here on.
    ///
    /// Only for these four kinds of [`Owed`]. Any other one is a mistake of the feature, and leads to a line in the record.
    Owes(ComputerId, Owed),
    /// The person sees this list of a computer's notices, and it has just been read. The alerts about notices that don't wait there any more
    /// go from the phone's screen: somebody has read them on another device, and the message that takes the alert away was lost. **Only
    /// while the page is open and the app is in front,** because the alert that sums up several of this computer goes, too: the person sees
    /// what it's about.
    SawNotices(SawNotices),
    /// Something small that the whole app has to know. It stands in the [facts](crate::Facts::told) until this feature says something else of
    /// the same kind, or until the core ends, also while no page is open. Only a kind that the feature has
    /// [named](crate::Feature::TELLS) is taken.
    Tells(Told),

    /// Which approval-key surface this page shows. The core forgets it when the page closes.
    ApprovalKeyFront(PageNumber, Option<(ComputerKey, approval_standing::Front)>),

    /// The person tapped "Ask again" on this computer's page.
    AskApprovalKeyAgain(PageNumber, ComputerKey),

    /// The person tapped "Try again" on a vault hold card. Read this computer's own-proof answer again.
    ReadVaultHold(PageNumber, ComputerKey),

    /// While this page is open, say in [`Facts::service_rules`](crate::Facts::service_rules) which rules of Service Connections on this
    /// computer can be removed. The core reads that computer's permissions for it, for as long as the app is in front. Ordering it again
    /// names another computer, or none as soon as the page doesn't show them any more. It also ends with the page.
    ServiceRules(PageNumber, Option<ComputerKey>),

    /// Something that this feature has changed can stand among the permissions of this computer. While their page is open, or another one
    /// shows them, they're read at once and not only with the next half minute. Otherwise it does nothing.
    PermissionsMayDiffer(ComputerKey),
    /// Read the room whose page is open once more: who is in it, and how it stands. The number is higher each time, and
    /// [`OpenRoom::looked`](crate::OpenRoom::looked) in the [facts](crate::Facts::open_room) has it as soon as an answer is here that was asked
    /// for after this. When another room is open by then, nothing happens.
    ReadsRoom(RoomId, u64),
    /// Read the details of this work again, but only if its card is still open.
    ReadsWork(FonsoId, phone_views::WorkKey),
    /// Share the artifacts feature's immutable read history with the question projections.
    ReviewSeen(std::sync::Arc<phone_views::ReviewSeen>),

    /// A line for the app's record. Never a name, a word of an answer or anything else that is private.
    Note(String),
}

/// A change that the person wants.
#[derive(Clone, Debug, PartialEq)]
pub struct Tap {
    /// For its end.
    pub number: Number,
    /// The computer. It needn't have a session: the tap waits half a minute for one.
    pub computer: ComputerId,
    /// What.
    pub change: Change,
    /// On the steady clock: at this moment or after it, no try to send it begins any more.
    pub until: Option<Millis>,
}

/// What a tap changes.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// Something that only the feature knows. **It's sent once, and after a doubt never again by itself.** The operation has to stand in
    /// [`CHANGES`](crate::Feature::CHANGES), and as a change in the table.
    Call {
        /// The call. It goes byte for byte.
        call: Call,
        /// Which other taps it waits for.
        lane: Lane,
        /// How long the answer may take when the computer asks its owner first, or when the work takes long by itself, such as hiring a
        /// Fonso. At most [`LONGEST_CHECK`]. Without it the answer has to come within 20 seconds.
        check: Option<Millis>,
        /// Which presence questions this call may ask. An empty list leaves them all to the person.
        expects: ExpectedQuestions,
    },
    /// A tap that `phone-changes` knows by itself. It has its own lane, its own time, and its own rule for a doubt. Its end says the same
    /// as any other, with the computer's answer.
    Known(Box<phone_changes::Tap>),
}

/// Module and code of each question a call may ask. The computer sets the module from the service that filed the question.
pub type ExpectedQuestions = &'static [(&'static str, &'static str)];

/// No tap waits longer than this for its answer.
pub const LONGEST_CHECK: Millis = 300_000;

/// Which taps of a feature for one computer wait for each other. Those of two features never do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lane {
    /// None. For what stays right whenever it arrives.
    Free,
    /// Those with the same name, in their order. It never leaves the phone.
    InTurn(String),
}

/// A place in the app, outside of the feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoTo {
    /// The page of a Fonso.
    Fonso(FonsoId),
    /// The chat with a Fonso.
    Chat(FonsoId),
    /// A question that waits for the person.
    Question(QuestionId),
    /// An approval that waits for them. See [`Facts::waiting`](crate::Facts::waiting).
    Approval {
        /// The computer that asks.
        computer: ComputerKey,
        /// The card there.
        card: Arc<str>,
    },
    /// The question before a rule of Service Connections is removed. The page of the permissions asks it, on a sheet over the page that has
    /// led there, and does everything after it. [`Facts::service_rules`](crate::Facts::service_rules) says what became of it.
    Removal {
        /// The computer that has the rule.
        computer: ComputerKey,
        /// The module that keeps it, as the permissions name it.
        module: Arc<str>,
        /// The id of the rule there.
        id: Arc<str>,
    },
    /// The sign-in or key whose payment basis the person wants to see.
    SignIn {
        /// The computer whose spending status named it, preferred if its vault lists the id.
        computer: ComputerKey,
        /// The credential's id in a vault.
        id: Arc<str>,
    },
    /// A connection reached from the sign-in that uses it.
    Connection {
        /// The computer that keeps the connection.
        computer: ComputerKey,
        /// The connection's id there.
        id: Arc<str>,
        /// The identity check from the row, so a replacement at the same id doesn't open.
        seen: [u8; 16],
    },
    /// An address of the web, in the browser. **Only one that the person has seen.**
    Web(String),
}

/// What Android's prompt for a signature is about. The screens have a fixed sentence for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sentence {
    /// A computer wants to know that it's really the person.
    ItsYou,
    /// A permission is given for several computers. The words are those of "Confirm…" on the page of the permissions, and the page behind
    /// the prompt says which one it is.
    ConfirmsPermission,
    /// A package is installed, and what the person has ticked for it gives permissions for several computers. Which ones stand on the page
    /// behind the prompt.
    InstallsWithPermissions,
    /// "Delete this saved key". Which one stands on the page behind the prompt.
    DeletesSavedKey,
    /// "Make the recovery file". For which computer stands on the page behind the prompt.
    MakesRecoveryFile,
}

/// What Android's check of the person is for. The screens have a fixed sentence for each, with the names that stand here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckFor {
    /// The history of answers on this computer is deleted.
    DeleteHistory(Arc<ComputerName>),
}

/// What a feature calls something that it keeps. Each feature has its own keys.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    /// Where it lies. The same name in the other place is another thing.
    pub place: Place,
    /// Its name.
    pub name: String,
}

impl Key {
    /// Something that only saves a moment.
    pub fn passing(name: impl Into<String>) -> Self {
        let (place, name) = (Place::Passing, name.into());
        Self { place, name }
    }

    /// Something that must outlive a new version of the app.
    pub fn lasting(name: impl Into<String>) -> Self {
        let (place, name) = (Place::Lasting, name.into());
        Self { place, name }
    }

    /// The same, and nobody but this phone can read it.
    pub fn sealed(name: impl Into<String>) -> Self {
        let (place, name) = (Place::Sealed, name.into());
        Self { place, name }
    }
}

/// Where something is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// With what the computers said last. **It can be gone at any start,** and surely is after an update of the app. Up to
    /// [`KEEPS`](crate::Feature::KEEPS) bytes.
    Passing,
    /// With what the person has written: for their choices, and for what a computer was asked to do and hasn't said the end of. It's all
    /// read at each start of the app, and it isn't sealed: **never keep a secret here.** All of it together takes up to
    /// [`LASTS`](crate::Feature::LASTS) bytes, names included. **More is refused and not cut,** and then a tap behind it in the same
    /// answer doesn't leave.
    Lasting,
    /// Like [`Lasting`](Self::Lasting) and within the same limit, but sealed with the key of the phone's store, for what holds a signature or
    /// the person's words. **The name isn't sealed.** That key opens a moment after the start of the app, and a [`Find`](Order::Find)
    /// waits for it. Until then nothing can be kept here either.
    Sealed,
}
