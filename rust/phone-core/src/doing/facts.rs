//! What `Doing` hears about the computers and their lists. It asks nobody: whoever has it tells it, and a test writes these
//! facts by hand.

use std::collections::BTreeSet;
use std::sync::Arc;

use chat_outbox::RoomShows;
use phone_approval::phone_signed::OwnFonso;
use phone_notes::{Document, RunsOn};
use phone_rooms::MarkRead;
use phone_views::{
    Asker, ChatOf, ComputerKey, ComputerName, Face, FonsoId, Json, KnownFonso, ListedQuestion,
    Millis, NeedsKey, QuestionId, Reach, Runs,
};

use crate::driver::Carries;

/// The number of a computer. One that is paired anew gets a new one, so nothing old can reach it.
pub(crate) type Number = u32;

/// Something that has happened.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Fact {
    /// These are the paired computers now, all of them.
    Paired(Vec<(Number, ComputerKey)>),
    /// There's a new session with this computer.
    SessionUp(Number),
    /// The session is gone.
    SessionDown(Number),
    /// The computer has explicitly said that it no longer knows this phone.
    RefusesPhone(Number),
    /// The app is in the back, and this computer has said in this session where the Fonsos are. With `false` it hasn't, or only in part, and
    /// it won't.
    WereFound(Number, bool),
    /// The session with this computer carries no more bytes than this beside a call.
    Carries(Number, Carries),
    /// Whether the computer, or a service on it, is being updated.
    Updating(Number, bool),
    /// The computer has said in this session whether it takes this phone for one with the genuine app.
    Proved(Number, bool),
    /// What this session's own proof reading says for an ordinary command approval.
    AppProof(Number, phone_approval::AppProof),
    /// The computer offers other operations than before.
    OffersOthers(Number),
    /// The computer has said what time it is there, in an answer about approvals to something that was asked for at this moment, or
    /// in a notice.
    TimeIs {
        number: Number,
        served: Millis,
        asked: Option<Millis>,
    },
    /// A notice of the watch of the approvals was about this card, whether it still waits or not.
    Came(ComputerKey, Json),
    /// What a room shows of the posts in the outbox.
    RoomShows(RoomShows),
    /// The person has read a room up to here, and this computer has to hear it.
    Read(ComputerKey, MarkRead),
    /// The person has said yes to ending a permission or taking a refusal away, and this has to go to its computer, once. The
    /// answer is [`Do::Revoked`](super::Do::Revoked).
    Revoke(phone_permissions::Call),
    /// Send an acknowledgement of a restore notice, without asking for a signature.
    SeenWentBack(phone_permissions::SeenWentBack),
    /// A computer has to prepare what the person wants to sign on the page of the permissions. It changes nothing there. The
    /// answer is [`Do::Prepared`](super::Do::Prepared).
    Prepare(phone_permissions::Prepare),
    /// The page of the permissions shows something that is to be signed, which this computer has prepared, or nothing any more. As
    /// long as it does, it hears from [`Do::PermissionsSigner`](super::Do::PermissionsSigner) whether this phone may sign.
    SignsAt(Option<ComputerKey>),
    /// The person has said yes to that. The answer is [`Do::PermissionsSigned`](super::Do::PermissionsSigned).
    Sign(phone_permissions::ToSign),
    /// Nobody needs this signature any more.
    SignsNoMore(phone_permissions::SigningId),
    /// The person has signed it, and it has to reach this computer. Everything that becomes of it is a
    /// [`Do::Published`](super::Do::Published).
    Publish(phone_permissions::Publish),
}

/// A question whose page wants to know what the lists say of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WantedQuestion {
    pub id: QuestionId,
    /// The Fonso that its record names as asking.
    pub asked_by: Option<FonsoId>,
    /// The Fonso that answers it in the person's place.
    pub recipient: Option<FonsoId>,
}

/// What `Doing` wants to know of the lists.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Wants {
    /// The questions whose pages are open or not over yet.
    pub questions: Vec<WantedQuestion>,
    /// The computer whose approval is open.
    pub approvals: Option<ComputerKey>,
    /// The documents with notes, each with the Fonso that gets them, if it's known.
    pub notes: Vec<(Document, Option<FonsoId>)>,
    /// What was settled from here.
    pub settled: Vec<SettledThing>,
    /// The Fonso of the open question or approval. Its face stands in the head of the page.
    pub asker: Option<FonsoId>,
    /// The Fonsos for whom there are messages.
    pub chats: BTreeSet<FonsoId>,
    /// The Fonsos that something was tapped about, and that may be moving to another computer.
    pub movers: BTreeSet<FonsoId>,
    /// Where all Fonsos are. Somebody looks for a thing that has gone along with one of them, and nobody knows with which.
    pub places: bool,
    /// Who and what the open proposal is about.
    pub names: Option<NamesFor>,
}

/// What the page of a proposal to hire or to retire a Fonso needs to know of the lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NamesFor {
    /// The computer that has the question, as far as it's known.
    pub computer: Option<ComputerKey>,
    /// The Fonso that would be retired.
    pub retired: Option<FonsoId>,
}

/// Something that was settled from here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SettledThing {
    pub key: NeedsKey,
    /// The computer that has recorded it.
    pub computer: ComputerKey,
    /// The revision or the round. This one is settled, and all older ones.
    pub version: i64,
    /// When the answer had its end.
    pub ended: Millis,
}

/// How the lists stand now, as far as it was asked for.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Seen {
    /// The paired computers in the order of pairing.
    pub computers: Vec<SeenComputer>,
    /// One for each question that was asked for.
    pub questions: Vec<SeenQuestion>,
    /// The approvals of the computer that was asked for, once its list was read.
    pub approvals: Option<SeenApprovals>,
    /// This phone's own names for all Fonsos, while an approval is open. They're there before its list is.
    pub fonsos: Vec<OwnFonso>,
    /// Names for the text of the open approval.
    pub approval_places: phone_views::ApprovalPlaces,
    /// Settled things that no list has any more. The list of their computer was asked for after their end.
    pub forgotten: Vec<NeedsKey>,
    /// One for each document that was asked for.
    pub notes: Vec<SeenNotes>,
    /// All computers with a session have said where the Fonsos are, and the oldest of these answers was asked for at this
    /// moment. `None` while one of them hasn't said it.
    pub places_asked: Option<Millis>,
    /// The face of the [`asker`](Wants::asker), in the size of the head of its page.
    pub face: Option<Face>,
    /// One for each Fonso that was asked for.
    pub chats: Vec<SeenChat>,
    /// Where each Fonso of [`movers`](Wants::movers) runs.
    pub movers: Vec<(FonsoId, Runs)>,
    /// When the word of each computer about the places of the Fonsos was asked for, on the steady clock. Only the computers with
    /// a session are here, and only while there are [`movers`](Wants::movers).
    pub places_from: Vec<(ComputerKey, Option<Millis>)>,
    /// Where each Fonso is and how often it had moved when it came there, if [that was asked for](Wants::places).
    pub places: Option<Places>,
    /// If [that was asked for](Wants::names).
    pub names: Option<SeenNames>,
}

/// The Fonsos behind the ids of a proposal.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeenNames {
    /// All that some computer names.
    pub fonsos: Vec<KnownFonso>,
    /// The computer that has the question has said who is there. Until then one that is missing can still come.
    pub are_read: bool,
    /// The face of the one that would be retired, in the size of the head of a page.
    pub face: Face,
}

/// Each Fonso with its computer and the number of its moves.
pub(crate) type Places = Vec<(FonsoId, ComputerKey, Option<i64>)>;

/// Where the chat of a Fonso is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeenChat {
    pub fonso: FonsoId,
    pub chat: ChatOf,
    /// The outbox needs to distinguish an unknown place from startup with no news yet.
    pub place_was_read: bool,
    /// The paired computer that has the Fonso, also when nobody can say yet where on it its chat is.
    pub on: Option<ComputerKey>,
    /// Whether the Fonso is asleep, from the fleet list of this connection, not a kept copy.
    pub sleep: Sleep,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Sleep {
    #[default]
    Unknown,
    No,
    Person,
    Restart,
}

/// Where the notes on a document go.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeenNotes {
    pub document: Document,
    pub fonso: Option<FonsoId>,
    /// The paired computer that runs the Fonso, if anybody knows it.
    pub computer: Option<ComputerKey>,
    /// How often the Fonso had moved when it came there, if the computers count it.
    pub moves: Option<i64>,
    pub moving: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeenComputer {
    pub key: ComputerKey,
    pub name: Arc<ComputerName>,
    pub reach: Reach,
    pub reopen: bool,
    pub park_closed: bool,
    /// What its own machine is called, by its pairing. Signed permissions name it so. **What the computer says of itself isn't here at all:**
    /// nobody who sees this may take it for the machine that is signed for.
    pub machine: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeenQuestion {
    pub id: QuestionId,
    /// Its row, if any list has it.
    pub listed: Option<ListedQuestion>,
    /// All lists that could have it were read. Only then a missing row says that it's gone.
    pub all_read: bool,
    /// The Fonso that it counts for.
    pub fonso: Option<Asker>,
    /// The Fonso that answers it in the person's place, if a computer lists that one.
    pub recipient: Option<Asker>,
    /// Where the Fonso that asks runs, if it's on a paired computer.
    pub runs: Option<RunsOn>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeenApprovals {
    pub computer: ComputerKey,
    /// All cards that wait there, as they came.
    pub cards: Vec<Json>,
    /// When the list was asked for, or when the last notice came.
    pub asked: Millis,
}
