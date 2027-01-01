//! What the page and its sheet show. Codes, names and numbers, and never a sentence.

use std::sync::Arc;

use phone_views::{ComputerName, FonsoId, Millis, Older};

use crate::events::Stamp;

/// A service of a computer, by the id that the computers use for it, such as `colliculus`. The screens have the names.
pub type Service = Arc<str>;

/// What stands in "Setup" about a move to another computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Whose page it is.
    pub fonso: FonsoId,
    /// The row "Move to another computer…". `None` when it isn't there.
    pub row: Option<Row>,
    /// How the last start stands, until a move has begun. A refusal stays until the page is left or the person starts again. When the sheet
    /// is closed, it stands at the row.
    pub start: Option<Start>,
    /// Why the last stop has come to nothing. It stays as a refusal of a start does.
    pub stop: Option<StopFailed>,
    /// The sheet, while it's open. It closes by itself when a move has begun.
    pub sheet: Option<Sheet>,
    /// The move that runs, or how the one has ended that the person has seen running.
    pub card: Option<Card>,
}

/// The row "Move to another computer…".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// It opens the sheet. Otherwise the Fonso's computer doesn't answer, and the row rests.
    pub can_open: bool,
}

/// A start and what has become of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    /// The computer that the Fonso lives on and that was asked.
    pub from: Option<Arc<ComputerName>>,
    /// Where it was to go. `None` for a computer with no name.
    pub to: Option<Arc<ComputerName>>,
    /// How it stands.
    pub state: StartState,
}

/// How a start stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartState {
    /// It's on its way, or the computer is asking the person whether it's them. The button turns.
    Underway,
    /// Its answer was lost, and the computer is asked what has become of it. The button turns, too. It can take minutes, because the
    /// computer may still be asking the person.
    InDoubt,
    /// "The move didn't start. Try again."
    DidntStart,
    /// It couldn't be written down on this phone, so it never left.
    NotStored {
        /// The storage is full.
        is_full: bool,
    },
    /// The computer has refused it.
    Refused(Refusal),
}

/// Why a computer doesn't start a move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `agent_busy`: the Fonso isn't idle.
    Busy(Busy),
    /// `not_holder`, `claim_integrity_failed`: it doesn't live on that computer any more.
    MovedAway,
    /// `unknown_member`: the target isn't one of the person's computers any more.
    TargetIsGone,
    /// `move_in_progress`: it's moving already. The page looks for that move.
    MovesAlready,
    /// `move_in_progress` with `late_import`: its last move has brought it to that computer, and this service there is still taking in the data
    /// that it keeps for the Fonso.
    /// Nothing can be followed, and a few minutes later it can move on. `None` when the service isn't named.
    StillArrives(Option<Service>),
    /// `move_cap`: four others are moving there.
    TooManyMoves,
    /// `participant_unavailable`: a service isn't ready. `None` when it isn't named.
    NotReady(Option<Service>),
    /// `receiver_format_unsupported`: the target can't read what this service keeps.
    TargetCannotRead(Option<Service>),
    /// `project_not_checked_out`: the target has no folder for the project with this name.
    NoProjectFolder(Option<Arc<str>>),
    /// `workspace_not_checked_out`: the same for a workspace.
    NoWorkspaceFolder(Option<Arc<str>>),
    /// `live_ref_cap`: it has too many chats.
    TooManyChats,
    /// `operator_declined`: the person has said no when they were asked whether it's them.
    Declined,
    /// `operator_presence_unavailable`: they couldn't be asked.
    CouldntAsk,
    /// `hub_not_ready`: the computers aren't connected to each other.
    NotConnected,
    /// `identity_log_disabled`: sharing between them is off.
    SharingIsOff,
    /// `unknown_agent`, `gone`: that computer doesn't have the Fonso.
    NotThere,
    /// Another code. The computer's own sentence is for "Details".
    Other(Option<Arc<str>>),
}

/// What keeps a Fonso busy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Busy {
    /// Its chat is writing a reply.
    Writing,
    /// One of its chats is still open.
    ChatIsOpen,
    /// The computer can't tell whether its chats are idle.
    CannotTell,
    /// This service is still working for it.
    With(Service),
    /// Something is.
    Something,
}

/// The sheet "Move Juniper to another computer".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// The computer that the Fonso would leave.
    pub from: Option<Arc<ComputerName>>,
    /// The computers.
    pub list: List,
    /// The chosen one. `None` when there's none that can be chosen.
    pub picked: Option<Picked>,
}

/// The computers that the Fonso could go to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum List {
    /// "Reading your computers…"
    Reading,
    /// At least one. **Room for everything that [`Target::costs`] can say of any of them has to be there from the beginning,** so that
    /// nothing moves when another one is chosen.
    Are(Arc<[Target]>),
    /// There's no other computer.
    NoOther,
    /// It isn't confirmed yet where the Fonso lives.
    NotConfirmed,
    /// It couldn't be read. With "Try again", as the one above.
    Failed,
}

/// One computer in the sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// Its id among the computers.
    pub member: Arc<str>,
    /// Its name. `None`: "A computer with no name".
    pub name: Option<Arc<ComputerName>>,
    /// What stands below the name.
    pub says: Says,
    /// What it costs the person to choose it.
    pub costs: Costs,
}

/// What stands below the name of a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// "Paired · can take it", or "Not paired with this phone · can take it".
    CanTake {
        /// This phone is paired with it, and it accepts the phone. **`None` when nobody can say it,** because a paired computer has never
        /// said by which id the others know it. Then neither word stands there.
        is_paired: Option<bool>,
    },
    /// It can take it, and doesn't answer. It can be chosen all the same.
    NotConnected {
        /// When it was last heard from, in Unix milliseconds.
        last_answer: Option<Millis>,
    },
    /// It can't read what Magic Context keeps. This one and all below it are grey and can't be chosen.
    CannotReadMemory,
    /// It can't read what this service keeps.
    CannotRead(Service),
    /// It doesn't run this service.
    DoesntRun(Service),
    /// It hasn't told what it can read, or it can't take it for another reason.
    CannotTakeIt,
}

impl Says {
    /// Whether the computer can be chosen.
    pub fn can_be_chosen(&self) -> bool {
        matches!(self, Self::CanTake { .. } | Self::NotConnected { .. })
    }
}

/// What a move to a computer costs the person. Each stands in amber above the button.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Costs {
    /// It isn't connected, and until it is, the Fonso can't answer.
    pub is_not_connected: bool,
    /// After the move the Fonso can't be reached from this phone.
    pub out_of_reach: Option<OutOfReach>,
    /// It doesn't run these services, and what they keep waits there until it does.
    pub waits_for: Arc<[Service]>,
}

/// Why this phone can't reach a Fonso on a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutOfReach {
    /// It isn't paired with it, or the computer doesn't accept this phone any more.
    NotPaired,
    /// It may not be paired with it: a paired computer has never said by which id the others know it, and it could be this one.
    MaybeNotPaired,
    /// The two can't talk to each other until this one is updated.
    TooOld(Older),
}

/// The chosen computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picked {
    /// Which one.
    pub member: Arc<str>,
    /// Goes back with the tap on the button. It stands for this computer and what is said about it on the screen.
    pub stamp: Stamp,
    /// The button works. It doesn't while a start is on its way, or while the computer of the Fonso can't be asked.
    pub can_start: bool,
}

/// The card of a move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// What the computers call it. "Stop the move" names it.
    pub cut: Arc<str>,
    /// The computer that the Fonso leaves.
    pub from: Option<Arc<ComputerName>>,
    /// The one that it goes to.
    pub to: Option<Arc<ComputerName>>,
    /// How it stands.
    pub state: CardState,
}

/// How a move stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardState {
    /// "Moving to home-pc".
    Moves {
        /// The five steps in their order. Empty as long as the computer that the Fonso leaves can't be asked.
        steps: Arc<[Step]>,
        /// It's stuck and waits for a repair.
        stuck: Option<Stuck>,
        /// What stands below the steps.
        stop: Stop,
    },
    /// The person has stopped it, and that is stuck. Only the computer itself can try it again.
    StopIsStuck {
        /// The service that wouldn't undo its part.
        service: Option<Service>,
    },
    /// The Fonso lives on the other computer now.
    Moved {
        /// This phone is paired with that computer, and it accepts the phone. When it isn't, the Fonso can't be reached from here any more, and
        /// only "Add a computer" helps. It changes as soon as the computer is paired, also while the card stands there. **`None` when nobody
        /// can say it,** as in [`Says::CanTake`].
        is_paired: Option<bool>,
        /// What didn't come along, added up by service and reason.
        losses: Arc<[Loss]>,
        /// The computer's own words for whoever runs the services. For "Details" only.
        warnings: Arc<[Arc<str>]>,
    },
    /// The move has stopped, and the Fonso stays where it was.
    Stopped {
        /// Why.
        why: WhyStopped,
        /// The computer's own words. For "Details" only.
        details: Option<Arc<str>>,
    },
}

/// One line of the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// What it says.
    pub what: StepIs,
    /// Its mark.
    pub mark: Mark,
    /// What stands below it.
    pub note: Option<StepNote>,
}

/// The five lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepIs {
    /// Pausing the Fonso and gathering what moves.
    Gathers,
    /// Sealing it for the trip.
    Seals,
    /// Waiting for the other computer to take it.
    Waits,
    /// Handing the Fonso over.
    HandsOver,
    /// Clearing the copy on the old computer.
    Clears,
}

/// How far a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Nothing is known about it: it hasn't begun, the app doesn't know the step, or nobody can say at this moment how far the move is.
    None,
    /// It's done.
    Done,
    /// It's under way.
    Runs,
    /// It waits for something, and the note says for what.
    Waits,
    /// "Didn't finish".
    Failed,
}

/// Why a step waits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepNote {
    /// The other computer isn't connected. The line is "Waiting for home-pc" then.
    NotConnected,
    /// This service gets ready.
    GetsReady(Service),
    /// It waits for this service.
    WaitsFor(Service),
    /// The other computer can't be reached.
    CannotReachIt,
    /// It waits.
    Waits,
}

/// Why a move is stuck.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stuck {
    /// This service on the other computer couldn't take the Fonso over.
    CouldntTakeOver(Service),
    /// This service has answered in a way it shouldn't.
    BrokeItsWord(Service),
    /// Nobody says which service it was.
    WaitsForRepair,
}

/// What stands below the steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Nothing. **Also when nobody knows at the moment where the Fonso is.**
    Nothing,
    /// "Stop the move".
    Offered,
    /// "Stopping the move…"
    Underway,
    /// It can't be stopped any more.
    TooLate,
}

/// Why a stop has come to nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopFailed {
    /// The computer that was asked.
    pub from: Option<Arc<ComputerName>>,
    /// Why.
    pub why: StopRefusal,
}

/// Why a computer doesn't stop a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopRefusal {
    /// `operator_declined`: the person has said no when they were asked whether it's them.
    Declined,
    /// `operator_presence_unavailable`: they couldn't be asked.
    CouldntAsk,
    /// `unknown_move`: the computer has no such move any more.
    NoSuchMove,
    /// Another code, or it surely never arrived.
    Failed,
}

/// Something that didn't come along.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    /// The service that keeps it.
    pub service: Service,
    /// What has happened.
    pub what: Lost,
}

/// What has happened to a part of a Fonso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lost {
    /// The new computer doesn't run the service, so its part stayed on the old one.
    StayedBehind,
    /// The service there couldn't carry this many things.
    NotCarried(u64),
}

/// Why a move has stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyStopped {
    /// The person has stopped it, on this device or another one.
    ByPerson,
    /// It couldn't finish.
    CouldntFinish,
    /// A service has refused it.
    ByService(Service, ServiceSaid),
}

/// Why a service has refused a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceSaid {
    /// The receiving computer has data for the Fonso that the arriving copy lacks. Neither copy is known to be newer.
    HasOtherData,
    /// It couldn't verify the data there.
    CouldntVerify,
    /// It couldn't prepare the data for the move.
    CouldntPrepare,
    /// Another reason.
    Refused,
}
