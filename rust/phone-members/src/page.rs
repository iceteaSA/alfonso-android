//! What the screens show. There are codes and facts here, and no sentences.

use std::sync::Arc;

use phone_changes::Words;
use phone_merge::{ComputerKey, FonsoId, RoomId};
use phone_rooms::{HubTrouble, RoomKind, RoomState, Rsvp};

/// The page that is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    /// The sheet "New room".
    NewRoom(NewRoomPage),
    /// The room is made, or its computer holds the wish and brings it to the others by itself. The sheet closes.
    Made(Made),
    /// Everything about changing the open room.
    Room(RoomPage),
}

/// A room that was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// The room.
    pub room: RoomId,
    /// The computer that has made it.
    pub computer: ComputerKey,
    /// It's there, and its page can be opened. Otherwise it's on its way, and the list of rooms has it on top until then.
    pub is_there: bool,
}

/// Everything that the person has put into the sheet "New room". The page gives it to be kept, and [`Open::NewRoom`](crate::Open::NewRoom)
/// takes it back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    /// The title as it was typed. **The field on the screen takes it only when it opens:** while somebody types, this can be a letter
    /// behind.
    pub title: Option<Words>,
    /// Who can join.
    pub joins: Joins,
    /// Who comes along from the beginning, in the order in which they were chosen.
    pub fonsos: Vec<Named>,
    /// The computer that makes it. `None` as long as none has answered and the person has chosen none.
    pub computer: Option<ComputerKey>,
}

/// Who can join a room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Joins {
    /// "Invite only"
    #[default]
    InviteOnly,
    /// "Open"
    Open,
}

/// A Fonso by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// Which one. `None` when the computer says only the name.
    pub fonso: Option<FonsoId>,
    /// Its name. `None` when nobody knows it.
    pub name: Option<Arc<str>>,
}

/// The sheet "New room".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewRoomPage {
    /// What the person has put in.
    pub draft: Draft,
    /// What is wrong with the title. Only after the first try to create it.
    pub title_is: Option<TitleIs>,
    /// The computer that makes it now. It's the one of the draft, or the first one as long as none has answered. `None` when none is
    /// paired.
    pub computer: Option<ComputerKey>,
    /// The computers that can be chosen, in the order of pairing. With one, there's nothing to choose.
    pub computers: Vec<ComputerChoice>,
    /// The Fonsos that fit the search, by their names.
    pub fonsos: Vec<Choice>,
    /// The phone knows no Fonso by name, whatever the search says.
    pub knows_nobody: bool,
    /// It's on its way: "Creating…". Nothing can be changed.
    pub is_creating: bool,
    /// "Create room" can be pressed. It can also when the title is wrong, and then it says so. It's pale while the room is on its way, and
    /// for as long as the computer has said that it isn't ready or lets nobody make one from a phone.
    pub can_create: bool,
    /// What has become of the last try, until the next one.
    pub ended: Option<NotMade>,
}

/// What is wrong with a title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleIs {
    /// There is none.
    Empty,
    /// It has more than 120 characters.
    TooLong,
}

/// A computer that can make the room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerChoice {
    /// Which one.
    pub key: ComputerKey,
    /// It answers now.
    pub answers: bool,
    /// It surely lets nobody make a room from a phone.
    pub cannot: bool,
}

/// A Fonso that can be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// Which one.
    pub fonso: FonsoId,
    /// Its name.
    pub name: Arc<str>,
    /// It's chosen. Always `false` where a tap on one invites it.
    pub is_chosen: bool,
}

/// Why there's no room after a try.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotMade {
    /// Surely nothing was made. Another try is a new tap.
    Refused {
        /// Why.
        why: Refusal,
        /// Which Fonso the computer means, when that's certain. The computer itself never says it.
        whom: Option<Named>,
    },
    /// Nobody knows whether it was made. If it was, the list of rooms shows it.
    NotKnown,
}

/// Why something wasn't done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `title_empty`
    TitleEmpty,
    /// `title_too_long`
    TitleTooLong,
    /// `invalid_state` with a time, for a new room: the computer isn't connected to the hub of the shared rooms yet.
    NotReady,
    /// `name_unknown`, `agent_unknown`: the computer doesn't know this Fonso.
    NotKnownThere,
    /// `remote_invite_unavailable`
    NotRightNow,
    /// `remote_invite_requires_shared_room`: the Fonso lives on another computer, and the room is only on this one.
    NeedsSharedRoom,
    /// `forbidden`
    NotAllowed,
    /// `terminal`
    HasEnded,
    /// `invalid_state` without a time
    RoomCannot,
    /// Any other code.
    Other,
    /// The computer couldn't be reached, so nothing was changed.
    NotSent,
    /// The phone couldn't write it down, so nothing was changed. The computer has nothing to do with it.
    NotStored {
        /// The phone's storage is full.
        is_full: bool,
    },
}

impl Refusal {
    /// Whether the screen can say only that it didn't work. A sentence about one Fonso needs its name, and without it this is the one that is
    /// left.
    pub(crate) fn has_no_words(self, whom: Option<&Named>) -> bool {
        match self {
            Self::Other => true,
            Self::NotKnownThere | Self::NotRightNow => whom.is_none_or(|its| its.name.is_none()),
            _ => false,
        }
    }
}

/// Which sheet is open over the page of a room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Look {
    /// None.
    #[default]
    Nothing,
    /// The members, with "Room actions" below them.
    Members,
    /// The Fonsos that aren't in it, to invite one. A tap on one leads back to the members by itself.
    Invite,
}

/// Everything about changing a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomPage {
    /// The room.
    pub room: RoomId,
    /// The computer that it's read from, and to which every change goes. `None` as long as nobody has said anything of the room.
    pub computer: Option<ComputerKey>,
    /// Its title.
    pub title: Option<Arc<str>>,
    /// What kind of room it is.
    pub kind: RoomKind,
    /// How it stands.
    pub state: RoomState,
    /// The sheet over it.
    pub look: Look,
    /// Everybody in it, as the room says it: the chair first, then by name, the person last. `None` until all of them are known. **They may never
    /// be,** when the computer doesn't answer or doesn't offer its rooms, and whoever shows this says why instead of waiting.
    pub members: Option<Vec<MemberRow>>,
    /// Whom the person has invited and who isn't in it yet, by name. They stand above the members.
    pub inviting: Vec<Inviting>,
    /// The person's changes that were refused, with "Dismiss". They stand there, too.
    pub refused: Vec<RefusedChange>,
    /// Somebody can be invited.
    pub may_invite: bool,
    /// Those who can be invited and fit the search, by name. Empty as long as [`Look::Invite`] isn't open.
    pub candidates: Vec<Choice>,
    /// Everybody whom the phone knows is in it, whatever the search says.
    pub everybody_is_in: bool,
    /// "Leave room".
    pub leave: Act,
    /// "Adjourn room".
    pub end: Act,
    /// What has become of the last tap here. The one about a repair stands in [`repair`](Self::repair).
    pub note: Option<Note>,
    /// The repair of the room, for its own page.
    pub repair: Repair,
}

/// Whether something can be done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Act {
    /// It isn't offered.
    #[default]
    No,
    /// It is.
    Offered,
    /// It's on its way, so it can't be tapped a second time.
    UnderWay,
}

/// Somebody in the room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberRow {
    /// The same for the same member, and never the same for two.
    pub key: Arc<str>,
    /// Which Fonso it is. `None` for a person, and for somebody whom the phone doesn't know.
    pub fonso: Option<FonsoId>,
    /// The name.
    pub name: Option<Arc<str>>,
    /// It's the person: "You".
    pub is_you: bool,
    /// "Chair"
    pub is_chair: bool,
    /// "Invited" or "Declined".
    pub rsvp: Rsvp,
    /// They are there. Whoever has left is still a member.
    pub is_present: bool,
    /// "Remove". One at a time.
    pub remove: Act,
}

/// Somebody who was invited and isn't in it yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inviting {
    /// Who.
    pub whom: Named,
    /// What it waits for, if that isn't only the next moment.
    pub waits_for: Option<HubTrouble>,
}

/// A change that was refused. The computer lists it for a day, or until the person dismisses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedChange {
    /// The id under which it was sent, for [`Did::Dismiss`](crate::Did::Dismiss). Without one it can't be dismissed.
    pub send_id: Option<Arc<str>>,
    /// What the person wanted: [`Deed::Invite`] or [`Deed::Leave`].
    pub deed: Deed,
    /// Whom it was about.
    pub whom: Option<Named>,
    /// Why not.
    pub why: Refusal,
}

/// What the person does with a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Deed {
    /// Somebody is invited.
    Invite,
    /// Somebody is removed.
    Remove,
    /// The person leaves.
    Leave,
    /// The room ends for everybody.
    End,
}

/// What has become of a tap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// What the person wanted.
    pub deed: Deed,
    /// Whom it was about.
    pub whom: Option<Named>,
    /// How it went.
    pub how: How,
}

/// How a tap went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// It's done. In a [meeting](RoomKind::Meeting) somebody was invited, and in any other room added.
    Done,
    /// It was so already: they are a member, they aren't in it any more, or the room has ended.
    Already,
    /// It wasn't done.
    Refused(Refusal),
    /// Nobody knows it yet. It goes as soon as the room has said how it stands, whichever way that is.
    NotKnown,
}

/// The repair of a room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Repair {
    /// "Repair", beside the line that the room has stopped syncing.
    pub act: Act,
    /// Its computer is copying the room again, as far as anybody knows. The room can be gone from the list meanwhile, and its page stays as
    /// it is. After two minutes with the fault, "Repair" is there again instead.
    pub is_rebuilding: bool,
    /// What has become of the last tap.
    pub ended: Option<RepairEnd>,
}

/// What has become of a repair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairEnd {
    /// The room lives only on its computer now, for good.
    KeptLocal,
    /// The room doesn't need one.
    NotNeeded,
    /// One is running already.
    AlreadyRunning,
    /// It wasn't done.
    Refused(Refusal),
    /// Nobody knows it yet, as with [`How::NotKnown`]. **Nothing went out a second time.**
    NotKnown,
}
