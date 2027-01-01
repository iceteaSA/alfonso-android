//! What talks to the computers, seen from the work loop: a trait, the orders it gets, and the reports it sends.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use chat_files::PieceForm;
use phone_changes::{Answer, Order as Sequence};
use phone_deletion::{Action as DeletingAction, Event as DeletingEvent};
use phone_devices::RosterDevice;
use phone_devices::account_removal::{
    Account as RemovalAccount, Correlation, DecisionEnd, DeviceRecordOffer, DeviceRecordRead,
    DriverRequest, GateRequest, PrepareEnd, RegistrationRevision,
};
use phone_devices::{Action as DevicesAction, CallId, Event as DevicesEvent, Private, SignerError};
use phone_documents::Rank;
use phone_feature::{Failure, Fetched, Offers};
use phone_join::{Account, Action as JoinAction, Event as JoinEvent, PairingId};
use phone_link::{Away, LinkId, Millis, ReadingId, Refusal, WatchEnd, WatchId};
use phone_permissions::Why;
use phone_store::{LibraryStore, Zeroizing};
use phone_views::{ComputerKey, Older};
use phone_wire::operations::{self, Kind};

use crate::calls::Call;
use crate::chatting::{ChatOrder, ChatReport};
use crate::content_reporting::ContentReportOrder;
use crate::kotlin::{CommandId, Membership, PhoneAddress, PhoneProxy, PushAddress, ReportStatus};
use crate::work::Message;

/// Knows how to talk to computers, and nothing else. It decides nothing and remembers nothing across a start.
///
/// What it owes the work loop:
///
/// - [`take`](Self::take) only notes the order and returns at once. The work itself happens on threads of its own, and
///   what comes of it is told with [`Reports`].
/// - The body of an answer or a notice is handed on as it came. The driver never looks into it.
/// - A refused reading is told with its code as it came, beside what the code means. No record of the driver may have it: it's a text
///   from outside.
/// - **Every order to read ends with a report:** answered, refused, failed, too slow, or the end of its session. The work
///   loop has no clock of its own for it, so a reading without an end would stay open for ever.
/// - The work loop says how long a computer may take, and the driver measures it, because only it knows whether a long
///   answer is arriving just then. That time counts against no call of the session. A call whose time is used up is
///   [`TooSlow`](Report::TooSlow) and never "failed", which would hide that the computer is only slow.
/// - When a session has ended, everything in it has. It isn't reported one by one: whoever hears "failed" for each reading
///   first takes the computer for one that nobody waited for, and calls it silent ten seconds later than it is.
/// - An order for a session that is over is thrown away without a report. The one about the end of the session is on its
///   way then, or a newer session is there already.
/// - Reports about something that the loop has given up are allowed. They cross the order on its way, and the loop throws
///   them away.
/// - **Each [`Order::Change`] gets exactly one [`Report::ChangeEnded`],** whatever happens to the session, the link or the
///   computer meanwhile. Whoever made the change waits for it, and holds back the next one until then.
/// - Each [`Order::Look`], [`Order::LookInSession`] and [`Order::Fetch`] gets one [`Report::Looked`], unless it was forgotten or a
///   pinned look gets [`Report::LookNotSent`] instead.
/// - A [`Report::ProofWanted`] waits for an [`Order::Proof`] only for a short while, because a new session waits for it, too.
///   One that comes too late is thrown away. For a [`Report::NewProofKeyWanted`] the while is longer.
/// - **The first report is [`Report::Standing`].** Whatever an end of the app has interrupted is finished before it.
/// - **What [`Order::Joining`] asks for ends once:** a request with `Answered` or `NotAnswered`; each call of the library's
///   joining with `Joined`, `Pending`, `NotJoined` or `Withdrawn`; a look at a code with `CodeRead`; a pairing with
///   `PairingEnded`, unless it was cancelled before the person's yes. Cancelled after it, the computer is saved all the
///   same, and the reports say so.
/// - A new [`Report::Membership`] comes before the event that follows from it. So whoever hears that a computer is paired
///   finds it there.
/// - A fresh [`Order::PrepareLeave`] gets one [`Report::LeavePrepared`]. Each [`Order::ConfirmLeave`] gets one [`Report::Left`].
///   A confirmation can ask for one [`Report::LeavingToSign`], answered with [`Order::SignLeaving`]. `Left` closes only the prompt
///   for that number.
/// - Each [`Order::Route`] gets one [`Report::Routed`]. There's never a second `Route` before the first has its end.
/// - **Before the first [`Order::Network`] nothing goes to the internet,** whatever else was ordered. Nobody knows until then whether the
///   network has a proxy, and past one nothing may go. A connection waits and is made by itself afterwards. A single request ends at once as
///   it does without a network. None of that is a trouble that anybody is told of.
/// - [`Order::Network`] never ends a session. A link that waits for its next attempt makes it at once when the networks are
///   others than before, because the same address can lead somewhere else now.
/// - After [`Order::MembersChanged`], a [`Report::Membership`] comes if the store says something else than was told last. So a
///   computer that is paired later is a new one, also when it was paired before.
/// - **When the last copy of its [`Reports`] is gone, it doesn't hold the store any more.** The work loop may be waiting to put a
///   new one in its place.
/// - **What [`Order::Devices`] asks for ends once:** `Read` with `Read`, `Renew` with `Renewed`, `Register` with
///   `Registered`, `Answer` with `Answered`, `CancelDeletion` with `DeletionAnswered`. That one is sent once, whatever happens. A call that was dropped with `Abandon` says nothing any more.
/// - **What [`Order::Removing`] asks for ends once:** an offer read with `Offered`, preparation with `Prepared`, and confirmation
///   or retry with `Decided`. An abandoned call, or one whose account or registration has ended, says nothing more.
/// - **What [`Order::Deleting`] asks for ends once:** `Send` with `Answered` or `NotAnswered`, `Request` with `Requested`, `Look` with
///   `Looked`. Each goes out once, whatever happens: when it's worth another try, the rules say so.
/// - **A signature reaches the account's service only by `GiveSignature`,** for a call that waits for one, and only after it
///   was checked with the public key of that call. A call asks for it once, with [`Report::SignatureWanted`]. When it
///   doesn't wait any more and nobody has dropped it, `SigningOver` says so.
/// - **A notice of the account waits for `Confirm`** and gets its receipt only when its mark is on the storage. The wait is
///   short, because the connection to the account's service does nothing else meanwhile. Without a word in time there's no
///   receipt, and the account sends the notice again with the next connection.
/// - `Connected` and `Names` of [`Report::Devices`] come without an order: when the connection to the account's service is
///   there, and when a list has other devices, keys or names than the last one that this driver has told.
/// - What an [`Order::Feature`] asks for ends as an [`Order::Chat`] does, with a [`Report::Feature`].
/// - Each [`Order::Web`] gets one [`Report::Web`], unless it was forgotten.
/// - Each [`Order::ReadSecrets`] gets one [`Report::Secrets`], unless its session ends. **The driver hands the answer on and keeps no copy.**
///   It's the only one whose body is in no record, in no error and in no `Debug`, and it's wiped when it's dropped.
/// - Each [`Order::Post`] is sent once at most and gets one [`Report::Posted`], whatever happens.
/// - Each session has a [`Report::Offers`] right behind its [`Report::SessionUp`].
/// - **A comparing of a code ends once,** with `ConfirmingEnded`, also when it was cancelled. A look at one whose answer is missing ends
///   with `LookedAgain`. Before the end of a pairing, whichever way it began, the new list of [`Unfinished`](phone_join::Unfinished) is told.
/// - **Offers are heard only after `ListenForOffers(true)`.** Each `Offered` gets one `OfferEnded`, whatever has ended it, and nothing is
///   told of it afterwards. One that was dropped without an answer comes again with a new number, if the computer still has it.
/// - [`Report::AccountComputers`] comes only when something in it is different. Before the first list of the account it doesn't come at
///   all.
/// - **Each [`Order::Depart`] gets exactly one [`Report::Departed`],** also when nothing waited or it was stopped. By then no attempt
///   runs any more, and what came of each is on the storage.
/// - When it's dropped, everything it has open ends, and no report follows.
pub trait Driver {
    /// Takes an order. It must not wait for anything.
    fn take(&mut self, order: Order);
}

/// Whether to tell a removed computer that this phone has left. The work loop and driver share the switch so Android only schedules
/// departure work that the driver can send.
pub const DEPARTS: bool = true;

/// Makes a driver, on the thread of the work loop, once the keys of the phone are open. It gets the only [`LibraryStore`] of the
/// open store.
pub type MakeDriver = Box<dyn FnMut(Reports, Arc<LibraryStore>) -> Box<dyn Driver> + Send>;

/// The number of a session. The driver gives it out and never uses one twice.
///
/// A session can end and another one begin while the work loop is busy or Android has stopped the app. An order that was
/// meant for the first one would do harm in the second: the loop will never close what is opened there, because it knows
/// that the session is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionId(pub u64);

/// The number of a change to a computer. The work loop gives it out and never uses one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChangeNumber(pub u64);

/// The number of a look: one call that reads something for which somebody waits. The work loop gives it out and never uses
/// one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LookNumber(pub u64);

/// The number of a question to the public catalog in the web. The work loop gives it out and never uses one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WebNumber(pub u64);

/// The number of something that is sent to a given address. The work loop gives it out and never uses one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PostNumber(pub u64);

/// The number of an occasion to tell removed computers that this phone has left. The work loop gives it out and never uses one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DepartureNumber(pub u64);

/// What a computer lets this phone do in a session.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Announced {
    /// The operations that it offers, of those that the app knows.
    pub offers: Offers,
    /// Its hello says that a phone may review what it asks the person for.
    pub reviews_presence: bool,
    /// Its hello says that it knows `marks` on the watch for these requests: how much time each has left, and when it has sent all that
    /// are open. One that doesn't say so takes that member for a mistake, and nothing comes over the watch that went to all devices.
    pub marks_presence: bool,
    /// Its hello says that it can send display words beside a presence question.
    pub words_presence: bool,
    /// The two have agreed on the keys of this session in a way that a quantum computer can't undo later. It's about this one session,
    /// and it stays the same as long as that lasts.
    pub is_quantum_safe: bool,
}

/// Identity facts for a single authenticated session and the local pairing used to open it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairingIdentity {
    /// The configured, full transport key, separate from the fingerprints on the page.
    pub peer: ComputerKey,
    /// The local pairing number used to open the link.
    pub pairing: i64,
    /// The computer's fingerprint from the authenticated handshake.
    pub computer: String,
    /// The fingerprint of the phone's identity used to authenticate the link.
    pub phone: String,
}

/// The number of a question for the proof that this is a genuine app. The driver gives it out and never uses one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProofNumber(pub u64);

/// Why the phone doesn't belong to its account any more. Nothing but signing in again brings it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountEnd {
    /// The phone was removed from the account.
    DeviceRemoved,
    /// The account is being deleted.
    AccountDeleted,
    /// The service signs with another key than the one that belongs to this account. Nothing that it says can be believed, so
    /// nothing on the phone is thrown away for it.
    OtherKey,
}

/// Why the phone can't get a connection to its account's service any more, although it still belongs to the account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountTrouble {
    /// The service doesn't take the phone's token any more and gives no new one. The person has to sign in again.
    SignInAgain,
    /// The account isn't active.
    NotActive,
    /// The service signs with another key than the one that belongs to this account, so nothing that it says can be believed,
    /// also not that the account is over. A driver tells this as [`AccountEnd::OtherKey`].
    OtherKey,
    /// The service and this app have no version of their protocol in common, or the service takes no calls from an app this old.
    /// With [`Older::ThisApp`]: "This version of Alfonso is too old. Please update it." With the other one nothing is shown,
    /// because the person can do nothing about it. **Everything on the phone stays, the sign-in included,** and it's over by
    /// itself.
    NoCommonVersion(Older),
    /// The network lets nobody out but over its proxy, and that one gives no connection. The phone doesn't try to get around it, so there's
    /// none to the account until this is over, and none to a computer that is somewhere else. One in the same network still answers.
    ///
    /// The person can use another network, or have the proxy put right. It's over by itself as soon as an attempt gets past the proxy.
    Proxy(ProxyTrouble),
}

pub use phone_join::ProxyTrouble;

/// How a change has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeEnd {
    /// The service has answered. A refusal is an answer, too.
    Ran(Answer),
    /// It surely didn't run.
    DidNotRun(NotRun),
    /// There is no answer, and nobody knows whether it ran, except with [`AnswerLeftOut`](UnknownCause::AnswerLeftOut). It mustn't be
    /// sent again as something new for any of the causes.
    Unknown(UnknownCause),
}

/// Why there is no answer to a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnknownCause {
    /// The computer hasn't answered in time, and it was connected at the end. **The change may still be running there.** The client
    /// library goes on asking, also after a start of the app, and lets the next one of the same sequence go only when this one has
    /// ended. But whoever sent it hears nothing more.
    DeadlinePassed,
    /// The connection ended first, and the next one hasn't brought the end in time. It may still be running, and the library goes on
    /// asking, as above.
    ConnectionEnded,
    /// The computer has no end of it and isn't working on it either. It may have run in full, in part or not at all, and nobody will
    /// find out any more: only a look at the effect helps. A computer with an older version says the same of one that is still running.
    NobodyKnows,
    /// The driver was being ended.
    Stopped,
    /// Something on this phone has failed, for example its storage.
    PhoneFailed,
    /// The answer is there, and it can't be read.
    NoReadableAnswer,
    /// **It has run,** and its answer isn't there. Whether it ended with an error isn't told either. There are two reasons:
    ///
    /// - The answer is longer than the phone takes, so the computer has left it out. Sent again, it would be as long.
    /// - The connection ended just when the answer was written down, and the store never keeps the words of this operation. That's only so
    ///   for `realtime.tool_call`. Its service gives the same answer once more to the same question with the same `tool_call_id`.
    ///
    /// Whoever has sent it knows by the operation which of the two it can be. **"Try again" is wrong for both.**
    AnswerLeftOut,
}

/// Why a change surely didn't run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotRun {
    /// The caller withdrew it before the driver handed it to the wire library.
    NotDispatched,
    /// There's no session, or it was gone before the change left.
    NoConnection,
    /// The computer, or the service on it, is being updated and will be back in a moment.
    Updating,
    /// The computer is being brought back from a backup and takes nothing until that's done, which can be hours. Only when it says so
    /// itself: a service that isn't there for any other reason is [`NotReady`](Self::NotReady).
    Restoring,
    /// The computer is there, and the service on it is starting, busy or gone.
    NotReady,
    /// It's larger than the library or the computer takes. The same one will never go.
    TooLarge,
    /// The computer doesn't offer this operation to this phone.
    NotOffered,
    /// The file of its [`FilePiece`] is gone, or it's shorter than it should be.
    NotReadable,
}

/// A piece of a file that goes along with a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilePiece {
    /// The file.
    pub path: PathBuf,
    /// Where the piece begins.
    pub offset: u64,
    /// So many bytes, and not one less.
    pub length: u64,
    /// Whether they go behind the parameters as they are, or as a text among them.
    pub form: PieceForm,
}

/// What the session with a computer carries in one call, by what the bytes are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carries {
    /// So many bytes of a file for a chat, with `upload.chunk`.
    FilesForChats(u64),
    /// So many bytes of a photo for a question, with `attachment.append`. `None` when the computer takes them only as base64 in
    /// the parameters.
    PhotosForQuestions(Option<u64>),
    /// The same for a recording of the person, with `media.upload_append`.
    Recordings(Option<u64>),
}

/// Something that a driver has to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Open the connection to the account's service, or close it. It brings the list of devices and the way over the
    /// relay. No link is open without it.
    Account(bool),
    /// Find out whether the connection to the account's service is still alive, and try at once if it isn't.
    CheckAccount,
    /// Make a link to this computer, and a session in it again and again whenever there is none.
    Connect {
        /// The number of the link.
        link: LinkId,
        /// The computer.
        computer: ComputerKey,
    },
    /// Say goodbye and end the link, with everything in it.
    Disconnect(LinkId),
    /// Find out whether the session of the link is still alive, and try at once if there is none.
    Check(LinkId),
    /// Open a watch.
    OpenWatch {
        /// Its number.
        watch: WatchId,
        /// The session it belongs to.
        session: SessionId,
        /// What to call.
        call: Call,
    },
    /// Close a watch.
    CloseWatch(WatchId),
    /// Make these calls, one after the other or at the same time, and report once: all answers in the order of the calls,
    /// or that one of them has failed, was refused or was too slow.
    Read {
        /// The number of the reading. The next page of an answer comes with the same number once more.
        reading: ReadingId,
        /// The session it belongs to.
        session: SessionId,
        /// What to call.
        calls: Vec<Call>,
        /// How long the computer may take for the answer to each call. The time in which a long answer arrives in this
        /// session doesn't count.
        patience: Millis,
    },
    /// Give up a reading. Its answer isn't needed any more.
    ForgetReading(ReadingId),
    /// Ask a vault for the secrets that it shares with this phone. **Only in a session that [is quantum-safe](Announced::is_quantum_safe),
    /// and only in exactly this one:** the next one may not be.
    ReadSecrets {
        /// The session.
        session: SessionId,
        /// What to call.
        call: Call,
        /// How long the computer may take.
        patience: Millis,
    },
    /// Change something on this computer, once. The library keeps the order that [`Sequence`] names. **The time that a change
    /// waits for its turn counts,** and one whose time is over before that was never sent: [`ChangeEnd::DidNotRun`].
    ///
    /// It goes through the library's record of changes, which finds out in the next session what became of one whose answer
    /// was lost. A session constraint applies to the initial send only. In the first seconds of a
    /// session, an operation that the computer doesn't offer yet is waited for.
    Change {
        /// When present, only this connection may issue the change. Receipt recovery can use a later connection.
        session: Option<SessionId>,
        /// Whether the tap needs to hear when the wire client takes the change.
        report_handoff: bool,
        /// Its number.
        change: ChangeNumber,
        /// The computer.
        computer: ComputerKey,
        /// Which other changes it has to wait for, if any.
        sequence: Sequence,
        /// What to call.
        call: Call,
        /// The bytes that go along. **They are read when everything before it in its sequence has ended,** and not before, because
        /// that can take a long time. All pieces go in one sequence, so there's one in memory for each computer, at most.
        piece: Option<FilePiece>,
        /// The library gives up after this time.
        time: Millis,
    },
    /// Withdraw this change if it has not been handed to the wire library. Its one end still comes.
    WithdrawChange(ChangeNumber),
    /// Read something now, or not at all.
    Look {
        /// Its number.
        look: LookNumber,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },
    /// Like [`Look`](Self::Look), but refuse it rather than using any other session of the computer.
    LookInSession {
        /// The number of the look.
        look: LookNumber,
        /// The computer to ask.
        computer: ComputerKey,
        /// The only session that may carry the call.
        session: SessionId,
        /// What to call.
        call: Call,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },
    /// The same for a link, a small picture, a piece of a document, or a button that depends on it. It ends as a [`Look`](Self::Look)
    /// does, and it's given up like one, but it waits for its turn: what the person has opened in line with the calls of an open chat, and
    /// everything else behind the lists.
    Fetch {
        /// Its number, out of the same row as those of the looks.
        look: LookNumber,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
        /// After this time the answer isn't needed any more. The wait for its turn counts.
        time: Millis,
        /// How it waits.
        rank: Rank,
    },
    /// Give up a look or a fetch.
    ForgetLook(LookNumber),
    /// The answer to a [`Report::ProofWanted`] or a [`Report::NewProofKeyWanted`].
    Proof {
        /// The number of the question.
        proof: ProofNumber,
        /// What Android gives, or `None` when there is nothing. The session or the pairing goes on without it, and only what
        /// needs the proof isn't offered then.
        answer: Option<ProofAnswer>,
    },
    /// Something that `phone-join` wants from the account service, the library or a computer: a request, a step of joining the
    /// account, a look at a scanned code, a step of a pairing. Its other actions are for the store, for Android or for the
    /// keeper, and never come here.
    Joining(JoinAction),
    /// Something that `phone-devices` wants from the account's service: what waits, the renewal of the token, a registration, an
    /// answer, a signature for one of them, cancelling the deletion of the account, and the word about a notice. Its other actions are for the store,
    /// for Android or for the screens, and never come here.
    Devices(DevicesAction),
    /// Ask the account service about removing another device, without contacting the device itself.
    Removing(RemovingOrder),
    /// What an addition asks of the driver, scoped to this signed-in account.
    Adding(crate::adding::AddingOrder),
    /// Something for asking for the deletion of the account: a request of the sign-in for it, the wish itself, or a look at how it
    /// stands. Its other actions are for the store, for Android or for the screens, and never come here. **The token and the proof in it
    /// aren't the phone's own,** and stand in no record.
    Deleting(DeletingAction),
    /// Send this report once, using the phone's token only while the order's permit is valid.
    ReportContent(ContentReportOrder),
    /// Tell the account's service at which address of Google's the alerts for this phone arrive, or, with `None`, that it has none.
    /// The service gets the fingerprint of the phone's key for alerts with it, as the store has the key at that moment.
    Route(Option<PushAddress>),
    /// Ask about taking this phone off its account without signing or removing it. Only a fresh nonzero review is answered.
    PrepareLeave(u64),
    /// Discard this review if it is still the prepared one.
    ForgetLeave(u64),
    /// Spend this review to take the phone off its account. Registration must not run at the same time.
    ConfirmLeave(u64),
    /// The answer to a [`Report::LeavingToSign`] for this review.
    SignLeaving(u64, Private<Result<Vec<u8>, SignerError>>),
    /// Something for an open chat.
    Chat(ChatOrder),
    /// The same for a page that the work loop doesn't know. It has numbers of its own, beside those of the chat, and waits for its place
    /// behind the chat and the lists. The work loop sees to it that a computer has no more than three such calls and four such watches at
    /// the same time.
    Feature(ChatOrder),
    /// Ask the public catalog for this path: a plain GET over HTTPS to the one host that the driver knows. **Nothing in it may say who
    /// asks:** no account, no cookie, no name of the app or the phone. A redirect isn't followed, and nothing is kept between two of them.
    Web {
        /// Its number.
        number: WebNumber,
        /// The path with everything behind it, from its first `/` on.
        path: String,
        /// How long all of it may take.
        patience: Millis,
    },
    /// Give up such a question.
    ForgetWeb(WebNumber),
    /// Send this to exactly this address: one POST over HTTPS, with this JSON. **Never a second time,** also not when the connection
    /// breaks in the middle, and nowhere else: a redirect isn't followed. Whoever has the address can do what it allows, so it's in no
    /// record and in no text of an error, and neither is anything of the two bodies. Nothing says who sends it.
    Post {
        /// Its number.
        post: PostNumber,
        /// The whole address.
        address: Private<String>,
        /// A JSON text.
        body: Private<Vec<u8>>,
    },
    /// What the phone is called. It comes before everything that names the phone to somebody: the first one right after the driver was
    /// made, and another one when the person changes it, which they can only do before they sign in.
    Named(String),
    /// What the app says of its own version everywhere, the number of the build included: `1.1 (553)`. It comes right after the driver was
    /// made. A computer shows it beside this phone. When it's in another form than that, no computer is told a version, and nothing else happens
    /// because of it.
    AppVersion(String),
    /// The network that the phone is in, whole. It comes before the first link and after each change. While the phone has no network, none
    /// comes and the last one goes on counting: nothing can be reached anyway.
    Network {
        /// The phone's own addresses in it and in the ones below it. They say which addresses of a computer lead to it from here.
        addresses: Vec<PhoneAddress>,
        /// Its proxy. **`None` says that it has none,** and that's a word, too.
        proxy: Option<PhoneProxy>,
    },
    /// Somebody else has changed who is paired: the work loop has removed a computer. Read it from the store again.
    MembersChanged,
    /// In a job of Android's: tell the computers that were removed on this phone that it has left, each once at most. Whom, the store
    /// knows. While the app is open, the driver finds its occasions itself. No connection to the account's service is opened for it.
    Depart(DepartureNumber),
    /// The time for it is over. Whatever attempt runs is ended and waited for, and then comes the [`Report::Departed`]. For one that has
    /// had its report nothing happens.
    StopDeparting(DepartureNumber),
}

impl Order {
    /// Whether each of its calls is what the services say that it is, see [`operations`]. A question may go as a change, too, when
    /// its place among the changes matters. The other way round, no real computer would ever get it.
    pub(crate) fn calls_as_listed(&self) -> bool {
        let is = |call: &Call| operations::kind_of(call.service, call.operation);
        let is_question = |call: &Call| is(call) == Some(Kind::Question);
        match self {
            Self::Read { calls, .. } => calls.iter().all(is_question),
            Self::Look { call, .. }
            | Self::LookInSession { call, .. }
            | Self::Fetch { call, .. }
            | Self::ReadSecrets { call, .. }
            | Self::Chat(ChatOrder::Call { call, .. })
            | Self::Feature(ChatOrder::Call { call, .. }) => is_question(call),
            Self::OpenWatch { call, .. }
            | Self::Chat(ChatOrder::Watch { call, .. })
            | Self::Feature(ChatOrder::Watch { call, .. }) => is(call) == Some(Kind::Watch),
            Self::Change { call, .. } => {
                matches!(is(call), Some(Kind::Question | Kind::Change))
            }
            _ => true,
        }
    }
}

/// What Android gives for a proof.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofAnswer {
    /// A signature, as Android's Keystore makes it.
    Signature(Vec<u8>),
    /// The certificates of a new key in Android's order, the key's own first. Not a byte of them may be changed.
    Chain(Vec<Vec<u8>>),
}

/// How [`Order::Route`] has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteEnd {
    /// The service has taken it.
    Done,
    /// The phone doesn't have the key for alerts any more with which it has joined, so nobody could open what the service hands on.
    /// **The driver has taken the address off and tried it once more by itself,** because a wrong fingerprint that was sent once keeps
    /// the alerts switched off until then. This is the second refusal, and only joining again with a new key helps.
    OtherKey,
    /// The service has said no, and the same will be refused again.
    NotTaken(NotTaken),
    /// Nobody has answered, or the service didn't take the phone's token just then. The next occasion tries again.
    NoAnswer,
}

/// Why the service hasn't taken an address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// It has no access to Google yet, or not any more.
    NoWayToGoogle,
    /// It doesn't take this text for an address. That's a mistake in this app.
    NotAnAddress,
    /// The phone has no key for alerts, so there was nothing to tell. That can't be in a phone that has joined.
    NoKey,
    /// Something else, with this HTTP code.
    Other(u16),
}

/// Why a removal review could not be prepared. No removal was sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeavePreparationFailure {
    /// The driver couldn't establish whether the phone can be removed.
    NotConfirmed,
    /// A refusal code or a word from the driver.
    Refused(String),
}

/// How [`Order::ConfirmLeave`] has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Leaving {
    /// The person has closed the prompt for the signature. Nothing has changed, and that's no failure.
    Cancelled,
    /// Nothing was removed, and this review is spent.
    Stale,
    /// The phone isn't on the account's list any more.
    Gone,
    /// Nothing has changed, for this reason: a word of the service, or one of the driver when it didn't get as far, such as
    /// `cancelled`, `key_lost` or `not_signed` for the signature of the approval key.
    Refused(String),
    /// Nobody knows: there was no connection, no answer came, or the service doesn't know such a phone. The phone may still be on
    /// the list.
    NotConfirmed,
}

/// The account's part of removing another device. The work loop owns the review and the prompt.
#[derive(Clone, Debug, PartialEq)]
pub enum RemovingOrder {
    /// Bind the removal client to this sign-in and interactive approval registration. A replacement drops all old handles.
    Start {
        /// The work loop's revision of the saved interactive approval key.
        registration: RegistrationRevision,
        /// The verified account, with the work loop's sign-in lifetime.
        account: RemovalAccount,
    },
    /// Drop the client, the unsigned reviews, and any signed decisions held for retry.
    End,
    /// Tell the verified registry once more, although nothing in it is different. Nothing is asked of the service for it, and no
    /// client, review or decision is dropped. Before the first list of a connection nothing is told, because that list is told anyway.
    TellRegistry,
    /// Read the feature header on the device record once, without keeping the record or polling.
    ReadOffer(DeviceRecordRead),
    /// Carry out one request. A confirmation must pass both gates in order; a retry never asks for a signature.
    Do(DriverRequest),
    /// The answer to `ToSign`. A late or unrelated signature is thrown away.
    Sign(Correlation, Private<Result<Vec<u8>, SignerError>>),
}

/// The account service's answers. The driver never promotes an uncertain decision to a confirmed removal.
#[derive(Clone, Debug, PartialEq)]
pub enum RemovingReport {
    /// A shared device-feature read observed the account's removal offer.
    OfferObserved(Private<String>, DeviceRecordOffer),
    /// The answer to the named device-record read.
    Offered(DeviceRecordRead, DeviceRecordOffer),
    /// The verified account id and its changed registry, before filtering for pairing.
    Registry(Private<String>, Private<Vec<RosterDevice>>),
    /// The SDK's checked challenge, or why there isn't one.
    Prepared(PrepareEnd),
    /// The confirmation cannot proceed past this gate without a matching answer.
    Gate(GateRequest),
    /// After the first gate, ask Android to sign once with the interactive approval key.
    ToSign(Correlation, Private<Vec<u8>>),
    /// The confirmation or retry is over. Any retry handle may be used only once and only on request.
    Decided(DecisionEnd),
}

/// Something that has happened, with the number of the order it belongs to.
#[derive(Clone, Debug, PartialEq)]
pub enum Report {
    /// There is a session, and it's a new one.
    SessionUp(LinkId, SessionId),
    /// The authenticated session's pairing identity, if established by the driver.
    PairingIdentity(SessionId, PairingIdentity),
    /// The session is gone, with everything in it.
    SessionDown(LinkId),
    /// The session of this link carries no more bytes than this with one piece of a file. Told after the beginning of the
    /// session, once for each kind, and again when it changes. Not told for a kind that the computer doesn't take.
    Carries(LinkId, Carries),
    /// The computer has announced that it restarts. Told once for each restart, before or after the end of the session
    /// that it leads to, but never after the beginning of the next one.
    Restarting(LinkId),
    /// A check has found the session alive.
    LinkAlive(LinkId),
    /// The computer has refused this phone for good.
    LinkRefused(LinkId),
    /// What a link knows about why it has no session. `None` clears the previous reason.
    LinkAway(LinkId, Option<Away>),
    /// This computer and the app have no version of their protocol in common. The link goes on trying, and the next
    /// [`SessionUp`](Self::SessionUp) says that it's over.
    NoCommonVersion(LinkId, Older),
    /// The computer offers other operations than before.
    OperationsChanged(LinkId),
    /// A watch has brought something.
    Notice(WatchId, Vec<u8>),
    /// A watch has ended or wasn't opened.
    WatchEnded(WatchId, WatchEnd),
    /// All answers of a reading, in the order of its calls.
    Answered(ReadingId, Vec<Vec<u8>>),
    /// The computer has refused a call of this reading: what that means, and the code in its own words. The code is empty when there
    /// was none that could be read. Beside it stands the reason in its `detail`, unread, if there's one.
    Refused(ReadingId, Refusal, String, Option<Why>),
    /// The end of an [`Order::ReadSecrets`]: the answer of the vault, or `None` when there is none, for whatever reason.
    Secrets(SessionId, Option<Private<Zeroizing<Vec<u8>>>>),
    /// A call of this reading has ended without an answer.
    Failed(ReadingId),
    /// A call of this reading has used up its patience.
    TooSlow(ReadingId),
    /// What has come of an [`Order::Chat`].
    Chat(ChatReport),
    /// What has come of an [`Order::Feature`].
    Feature(ChatReport),
    /// What the computer lets this phone do in this session. Told right after the beginning of the session and again when it's something
    /// else. **At first the services of a computer may still be starting,** and then what is missing may still come; a later report says
    /// that the list is settled.
    Offers(SessionId, Announced),
    /// What each service provides. The first one comes before the `SessionUp` of its session, so that a message that has waited can go
    /// by it. Without one, no service of that session provides anything that this app knows. Told again whenever it's something else.
    ServiceWords(SessionId, phone_wire::services::ServiceWords),
    /// The end of an [`Order::Web`]: any answer of the web, or why there is none. Only [`Failure::TooSlow`] and [`Failure::Lost`] come.
    Web(WebNumber, Result<Fetched, Failure>),
    /// The end of an [`Order::Post`]: the body of an answer with a status from 200 to 299 and 65,536 bytes at most, as it came, or
    /// `None` for everything else.
    Posted(PostNumber, Option<Private<Vec<u8>>>),
    /// The account or the paired computers are others now.
    Membership(Membership),
    /// The bytes of this change's piece were read, and it leaves just now. Only for a change with a piece, and before its end.
    ChangeLeaves(ChangeNumber),
    /// The driver has given the wire client a change on this session. The client may still wait for its turn.
    ChangeHandedOver(ChangeNumber, SessionId),
    /// A change has ended.
    ChangeEnded(ChangeNumber, ChangeEnd),
    /// The answer to a look and the session that supplied it, if known. Without a session the answer cannot identify a pairing.
    Looked(LookNumber, Option<Answer>, Option<SessionId>),
    /// A look pinned to a session stopped before it could be handed to the wire.
    LookNotSent(LookNumber),
    /// A new session waits for the proof that this is a genuine app. The answer is an [`Order::Proof`].
    ProofWanted {
        /// Its number.
        proof: ProofNumber,
        /// The name of the key that signs, in Android's Keystore.
        key: String,
        /// What has to be signed, with `SHA256withECDSA`.
        challenge: [u8; 32],
    },
    /// The phone pairs with a computer, and the computer wants to know that this is a genuine app. Android has to make a new
    /// key, and the answer is an [`Order::Proof`] with its chain. The pairing waits up to 15 seconds for it.
    NewProofKeyWanted {
        /// Its number.
        proof: ProofNumber,
        /// The name that the new key gets in Android's Keystore. Should there be one with it already, it's replaced.
        key: String,
        /// The attestation challenge of the key, unchanged.
        challenge: [u8; 32],
    },
    /// The end of an [`Order::Depart`]. It says nothing about whether any computer has heard it.
    Departed(DepartureNumber),
    /// A round not serving an Android job has ended and may have changed what still waits.
    DepartureRoundEnded,
    /// The store has names of keys that Android may delete.
    ProofKeysAreOver,
    /// How the phone stands with its account. The first report of each driver, and the only one of its kind.
    Standing(Account),
    /// What has come of an [`Order::Joining`]. Also `ListThere`, which nobody orders: it comes each time a list of the
    /// account's devices was taken in.
    Joining(JoinEvent),
    /// What has come of an [`Order::Devices`], and the news about devices that nobody orders: `Notice`, `Connected` and
    /// `Names`.
    Devices(DevicesEvent),
    /// An answer or a question from the account service about removing another device.
    Removing(RemovingReport),
    /// An answer or change for the account and life of an addition.
    Adding(crate::adding::AddingReport),
    /// What has come of an [`Order::Deleting`].
    Deleting(DeletingEvent),
    /// Ends an [`Order::ReportContent`] without any of the request or answer text.
    ContentReported(CommandId, ReportStatus),
    /// This call of [`Order::Devices`] needs a signature of the approval key. The work loop tells the rules with
    /// `AskedToSign` and keeps the message for Android's prompt. The answer is `GiveSignature`.
    SignatureWanted {
        /// The number of the call.
        call: CallId,
        /// What has to be signed, unchanged, with `SHA256withECDSA`. It has ids and keys in it and nothing to show.
        message: Private<Vec<u8>>,
    },
    /// The code of this pairing belongs to this computer of the account. Before the pairing's first progress.
    PairingWith(PairingId, ComputerKey),
    /// The computers of the account that accept phones and that this one isn't paired with, by their names.
    AccountComputers(Vec<AccountComputer>),
    /// What the signed list of the account calls this phone, when it has a name for it.
    OwnName(String),
    /// The answer to an [`Order::Route`].
    Routed(RouteEnd),
    /// The answer to [`Order::PrepareLeave`]: whether the service warns about removing the last approver, or why the review failed.
    LeavePrepared(u64, Result<bool, LeavePreparationFailure>),
    /// The phone has an approval key, and only a signature of that one takes it off its account. **The person is asked for it
    /// once,** with Android's prompt. The answer is [`Order::SignLeaving`].
    LeavingToSign(u64, Private<Vec<u8>>),
    /// The answer to [`Order::ConfirmLeave`].
    Left(u64, Leaving),
    /// The phone doesn't belong to its account any more. Told once.
    AccountEnded(AccountEnd),
    /// Something is between the phone and its account's service for this reason, and waiting alone doesn't help. `None` when
    /// that's over. The links, the computers and the records stay as they are: at home, a computer still answers.
    AccountTrouble(Option<AccountTrouble>),
}

/// A computer of the account that isn't paired. **It's the service's word:** nothing is ever paired because of it, and it allows nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountComputer {
    /// Its key.
    pub key: ComputerKey,
    /// Its name, with something in it to read.
    pub name: String,
    /// Its whole fingerprint. A command names it by that, because a name could mean something to a shell.
    pub fingerprint: String,
    /// It's connected to the account's service now.
    pub is_online: bool,
}

/// The way of a driver to the work loop.
///
/// Give it to the thread that talks to the computers, and keep no copy anywhere else. When the last copy is gone while the
/// core still runs, the driver has died, and the core stops. A silent network would look the same on every page.
#[derive(Clone, Debug)]
pub struct Reports(Arc<Way>);

#[derive(Debug)]
struct Way(Sender<Message>);

impl Drop for Way {
    fn drop(&mut self) {
        let _ = self.0.send(Message::DriverGone);
    }
}

impl Reports {
    pub(crate) fn new(inbox: Sender<Message>) -> Self {
        Self(Arc::new(Way(inbox)))
    }

    /// For the tests of a driver: a way without a work loop behind it, and what arrives there.
    #[doc(hidden)]
    pub fn heard() -> (Self, Heard) {
        let (inbox, messages) = channel();
        (Self::new(inbox), Heard(messages))
    }

    /// Tells the work loop. It never waits, and after the end of the core nothing happens.
    pub fn send(&self, report: Report) {
        let _ = self.0.0.send(Message::Report(report));
    }
}

/// What a driver has told, see [`Reports::heard`].
#[doc(hidden)]
#[derive(Debug)]
pub struct Heard(Receiver<Message>);

/// One thing that a driver has told.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "only the tests of a driver have it, one at a time"
)]
pub enum Told {
    Report(Report),
    /// The last copy of its `Reports` is gone.
    DriverGone,
}

impl Heard {
    /// The next one, or `None` when nothing has come for this long.
    pub fn next(&self, limit: Duration) -> Option<Told> {
        match self.0.recv_timeout(limit).ok()? {
            Message::Report(report) => Some(Told::Report(report)),
            Message::DriverGone => Some(Told::DriverGone),
            _ => unreachable!("a driver tells nothing else"),
        }
    }
}
