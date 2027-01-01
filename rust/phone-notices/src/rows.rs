//! What the page has. Every text in it was cleaned, and every word of the app itself is missing: the screens have the sentences.

use std::sync::Arc;

use phone_changes::{MuteScope, MuteTime};
use phone_views::{ComputerKey, ComputerName, FonsoId, Millis};

/// Names a notice. **Two computers count both from 1,** so the number alone names nothing.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NoticeKey {
    /// The computer that has it.
    pub computer: ComputerKey,
    /// Its number there.
    pub id: i64,
}

/// Names a mute, in the same way.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MuteKey {
    /// The computer that has it.
    pub computer: ComputerKey,
    /// Its number there.
    pub id: i64,
}

/// Who has sent a notice. A creature is the drawn picture by which a person knows a Fonso, one of their agents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// A Fonso, with its creature.
    Fonso {
        /// Which one.
        id: FonsoId,
        /// Its name on this phone, or the one that the computer has for it.
        name: Arc<str>,
    },
    /// An automation, with the creature of the Fonso that it's about.
    Automation {
        /// Its name.
        name: Arc<str>,
        /// That Fonso.
        about: Option<FonsoId>,
    },
    /// The computer itself. It speaks as the app: "Alfonso".
    App,
    /// Somebody else, such as a module.
    Other {
        /// The name.
        name: Arc<str>,
    },
}

impl Who {
    /// The Fonso whose creature stands beside it. Without one it's a small star, or nothing for an automation.
    pub fn creature(&self) -> Option<&FonsoId> {
        match self {
            Self::Fonso { id, .. } => Some(id),
            Self::Automation { about, .. } => about.as_ref(),
            Self::App | Self::Other { .. } => None,
        }
    }
}

/// A notice in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Which one.
    pub key: NoticeKey,
    /// Who has sent it.
    pub who: Who,
    /// Its title. `None` for a sentence that a Fonso has said: then [`text`](Self::text) has it.
    pub title: Option<Arc<str>>,
    /// The beginning of its body as one paragraph.
    pub text: Option<Arc<str>>,
    /// The title and body made from the service's phrases, if they could be read.
    pub read: Option<Arc<card_words::filed::NoticeText>>,
    /// The plain text falls back to English, not to the app's chosen language.
    pub filed_in_english: bool,
    /// It's a sentence that the Fonso has said in its chat. It has three lines in bold type, and everything else two.
    pub is_said: bool,
    /// It's urgent.
    pub is_urgent: bool,
    /// The person hasn't read it.
    pub is_unread: bool,
    /// The matter is settled.
    pub resolved: Option<Resolved>,
    /// What it brings along.
    pub attachments: Arc<[Attachment]>,
    /// When it has changed last, by the time of day.
    pub updated_at: Millis,
}

/// The matter of a notice is settled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// What its sender says to that.
    pub words: Option<Arc<str>>,
    /// The same made from the service's phrases, if there are some.
    pub read: Option<card_words::filed::Paragraphs>,
}

/// Something that a notice brings along.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    /// What it's called. `None` when nothing readable is known: "Attachment".
    pub title: Option<Arc<str>>,
    /// Where a tap leads.
    pub leads: LeadsTo,
    /// Its type, if the sender has said it.
    pub mime: Option<Arc<str>>,
}

/// Where an attachment leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeadsTo {
    /// An address of the web, which is `http` or `https`.
    Web(Arc<str>),
    /// Something that the computer keeps under an id.
    Artifact {
        /// The computer.
        computer: ComputerKey,
        /// The id.
        id: Arc<str>,
    },
    /// A file.
    File {
        /// The computer.
        computer: ComputerKey,
        /// The Fonso in whose folder a path without a beginning is looked for.
        fonso: Option<FonsoId>,
        /// The path.
        path: Arc<str>,
    },
    /// An address that this app doesn't open.
    Nowhere,
}

/// A notice in full.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Full {
    /// It as in the list.
    pub row: Arc<Row>,
    /// Its whole body, in plain text of several lines.
    pub body: Option<Arc<str>>,
    /// When it was made, by the time of day. `None` when the computer hasn't said it.
    pub created_at: Option<Millis>,
    /// Which notices like it can be muted. `None` without "Mute notices like this".
    pub mute: Option<CanMute>,
}

/// Which notices can be muted with one. At least one of the two is there, and the kind is chosen at first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanMute {
    /// All of its kind.
    pub kind: Option<NoticeKind>,
    /// All of its sender.
    pub sender: bool,
}

/// A kind of notices of one sender.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeKind {
    /// What it's about, as "stuck work". `None` when nobody has a readable name for it: "Some notices". **The computer's own key for it is
    /// never shown.**
    pub label: Option<Arc<str>>,
}

/// The notice that is open in the place of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opened {
    /// It's still being looked for.
    Looking,
    /// Its computer can't be read, so nobody knows whether it's there. It opens as soon as it's found.
    CantBeRead {
        /// The computer.
        computer: Arc<ComputerName>,
    },
    /// Here it is.
    Here(Arc<Full>),
}

/// Notices that the person doesn't want to see for a while.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Muted {
    /// Which mute.
    pub key: MuteKey,
    /// Whose notices.
    pub who: Who,
    /// Those of this kind, or `None` for all of them.
    pub kind: Option<NoticeKind>,
    /// Until when, by the time of day. `None` until the person takes it back.
    pub until: Option<Millis>,
    /// The person has taken it back, and the computer hasn't said so yet.
    pub is_ending: bool,
}

/// Something that the person has to be told. It stays until they do something else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// The notice isn't there any more.
    NotThere,
    /// Notices can't be muted with that choice.
    NotMuted,
    /// The computer has refused a change for some other reason.
    NotChanged,
    /// The computer couldn't be reached, so nothing was changed.
    NotSent {
        /// The computer.
        computer: Arc<ComputerName>,
    },
}

/// How far the notices of one computer are read with "Mark all read".
///
/// The page says it, and a tap on the words gives back what stood there when they were drawn. So a notice that comes while the finger is
/// still down stays unread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadUpTo {
    /// The computer.
    pub computer: ComputerKey,
    /// When the newest of all notices that it has served had changed last, by its own clock.
    pub through: Millis,
}

/// The page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The notices of all computers, the newest first.
    pub rows: Arc<[Arc<Row>]>,
    /// The first unread ones of them, three at most.
    pub first_unread: Arc<[Arc<Row>]>,
    /// What "Mark all read" stands for: one for each computer with an unread notice among the [`rows`](Self::rows). Empty without one.
    pub read_all: Arc<[ReadUpTo]>,
    /// There are older ones at a computer that can be asked.
    pub more: bool,
    /// A computer is being read for the first time, or older notices are on their way.
    pub loading: bool,
    /// The mutes of all computers.
    pub muted: Arc<[Muted]>,
    /// The computers whose list can't be read just now. What was read of them before stays.
    pub unread_from: Arc<[Arc<ComputerName>]>,
    /// Every computer that has notices at all was read, and there's none.
    pub empty: bool,
    /// The open one.
    pub open: Option<Opened>,
    /// What became of the last thing that the person did.
    pub told: Option<Told>,
}

/// What the person does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Does {
    /// They tap a notice, or an alert about it. It's looked for when the list doesn't have it.
    Open(NoticeKey),
    /// They go back to the list.
    Back,
    /// "Mark all read", with the [`Page::read_all`] that they saw.
    ReadAll(Vec<ReadUpTo>),
    /// "Dismiss".
    Dismiss(NoticeKey),
    /// "Mute", for the notices like this one.
    Mute {
        /// The notice.
        notice: NoticeKey,
        /// Which ones are like it.
        scope: MuteScope,
        /// For how long.
        time: MuteTime,
    },
    /// "Unmute".
    Unmute(MuteKey),
    /// "More notices".
    More,
}
