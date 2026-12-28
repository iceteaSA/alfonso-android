//! What goes in and what comes out beside the page.

use std::fmt;
use std::sync::Arc;

use phone_causes::Reasons;
use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_programs::ModelsWhy;
use phone_wire::FleetRow;
use serde::Deserialize;

use crate::json::Unexpected;
use crate::quiet::{QuietKind, Until};
use crate::zone::Zone;

/// One moment on two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that never jumps and goes on while the phone sleeps. On Android `CLOCK_BOOTTIME`. All waits count on it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. "For 1 hour" counts from it.
    pub real: Millis,
}

/// A reading, from [`Order::Read`] to [`Event::Read`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadId(pub(crate) u64);

/// A watch, from [`Order::Watch`] to [`Event::WatchEnded`] or [`Order::EndWatch`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WatchId(pub(crate) u64);

/// A tap that goes to a computer, from [`Order::Tap`] to [`Event::Ended`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TapId(pub(crate) u64);

/// The question "Move Juniper to Claude Code?" as it stood on the screen. When its words change, or when it was answered, it
/// becomes another one. **A screen only gives it back:** the number means nothing outside of this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuestionId(pub u64);

/// A model, as the computers name it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Model {
    /// Who offers it.
    pub provider: Arc<str>,
    /// Its id there.
    pub model: Arc<str>,
    /// A variant of it.
    #[serde(default)]
    pub variant: Option<Arc<str>>,
    /// How it's paid for. It can change without the model.
    #[serde(default)]
    pub service_tier: Option<Arc<str>>,
}

/// Which list of models a harness has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runner {
    /// The service that runs it.
    pub module: Arc<str>,
    /// The harness.
    pub harness: Arc<str>,
}

/// One Fonso in the common list of all computers.
#[derive(Clone, Debug, PartialEq)]
pub struct Fonso {
    /// Its id.
    pub id: FonsoId,
    /// Its name.
    pub name: Option<Arc<str>>,
    /// The computer that it runs on. `None` while it moves to another one, or if nobody knows it.
    pub on: Option<ComputerKey>,
    /// Its row in that computer's `fleet.status`. The same row has to be the same `Arc`, or at least equal: a row that is different
    /// is a reason to read.
    pub row: Option<Arc<FleetRow>>,
    /// A computer says that it's moving to another computer. As long as that goes on, it can't move to another harness.
    pub is_leaving: bool,
}

/// What of the app is before the person's eyes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Front {
    /// The Fonso.
    pub fonso: FonsoId,
    /// Which of its pages.
    pub place: Place,
}

/// A page of a Fonso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The page behind the chat, with the tab "Team".
    Team,
    /// The same with the tab "Setup".
    Setup,
    /// The same with the tab "Context". That one reads for itself. Only the page's head, with the model, comes from here.
    Context,
    /// The chat. It only wants to know how a move goes on.
    Chat,
    /// The small panel beside the message field, with the row "New plan". It wants to know which plan waits and what the Fonso runs on, and
    /// nothing that only a tab shows.
    Panel,
}

/// How a computer stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    /// There is a session. To be said for each new one, also when there was one before, because the computer can have been updated in
    /// between.
    Here {
        /// Those of [`OPERATIONS`](crate::OPERATIONS) that it doesn't offer.
        lacks: Vec<String>,
    },
    /// There is none. All readings and watches of that session are over, and nothing has to be said about them.
    Away,
}

/// Something that has happened.
///
/// An event about something that is over changes nothing, and neither does a tap on something that the page doesn't offer.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// How this computer stands now.
    Computer(ComputerKey, Standing),
    /// The list of all Fonsos as it is now, whole. To be said whenever something in it is different.
    Fonsos(Arc<[Fonso]>),
    /// The phone's time zone. To be said at the start, when the zone changes, and once a day because of its next changes. Without it
    /// "Until 08:00" isn't offered.
    Zone(Zone),
    /// What is before the person's eyes now. `None` also when the app isn't in front.
    Front(Option<Front>),
    /// The person wants it read again now.
    ReadAnew,

    /// A reading has ended. **Every [`Order::Read`] needs one end,** as long as it isn't ended by [`Order::Forget`] or with its
    /// session.
    Read(ReadId, Came),
    /// A notice of a watch: the whole body.
    Notice(WatchId, Vec<u8>),
    /// A watch has ended, or its computer doesn't offer it.
    WatchEnded(WatchId),
    /// What has become of a tap. **Every [`Order::Tap`] needs exactly one end,** also when the page is closed.
    Ended(TapId, End),

    /// The person opens the sheet "New plan".
    OpenPlan,
    /// The sheet is closed.
    ClosePlan,
    /// The person taps one of the plan's buttons.
    Apply {
        /// The number of the plan that was on the screen ([`Plan::generation`](crate::Plan::generation)).
        generation: u64,
        /// What the button asks for.
        when: When,
    },

    /// The person taps "Move to another harness…".
    OpenMove,
    /// The sheet is closed.
    CloseMove,
    /// The person chooses a harness.
    ChooseHarness(Arc<str>),
    /// The list of models that the reading [`Order::ReadModels`] with this number has brought. **An answer to a reading that was
    /// forgotten or that isn't the sheet's current one changes nothing.**
    Models(ReadId, ModelList),
    /// The person chooses a model.
    ChooseModel(Model),
    /// The person goes one page back in the sheet.
    BackInMove,
    /// **The computer's notice was on the screen,** all of it, under this question. Without this word there's no yes to a move that
    /// has one.
    NoticeShown(QuestionId),
    /// The person says yes: "Move to Claude Code".
    Confirm(QuestionId),
    /// The person taps "Try again" at a move that is stuck. It's named by its [`MoveCard::switch`](crate::MoveCard::switch).
    TryAgain(Arc<str>),
    /// The person taps "Stop the move".
    StopMove(Arc<str>),

    /// The person turns on "Do not disturb" or puts the Fonso to sleep.
    Quieten(QuietKind, Until),
    /// The person ends one of the two.
    EndQuiet(QuietKind),

    /// Nothing but the time. To be sent when [`Setup::wake_at`](crate::Setup::wake_at) has come, after everything else that waits.
    Tick,
}

/// When a waiting plan is taken over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// With the next message.
    Now,
    /// When the Fonso's history is shortened next.
    NextReduction,
}

/// How a reading has ended.
#[derive(Clone, PartialEq, Eq)]
pub enum Came {
    /// The computer has answered: the whole body.
    Answer(Vec<u8>),
    /// The computer doesn't offer this. It isn't asked again in this session.
    NotOffered,
    /// It has refused, or nothing has come.
    Nothing,
}

/// Without the body, which holds words of a Fonso.
impl fmt::Debug for Came {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(f, "Answer({} bytes)", body.len()),
            Self::NotOffered => f.write_str("NotOffered"),
            Self::Nothing => f.write_str("Nothing"),
        }
    }
}

/// A list of models from outside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelList {
    /// These can be chosen. Also an empty list when there's nothing to choose and the computer gives no reason this version
    /// knows (or the program has no name for people): the page then says what it says for any empty list.
    Models {
        /// In the computer's order.
        models: Arc<[Model]>,
    },
    /// The computer has no models for the chosen program and says why. The sentence stands on the screen, which also has the
    /// program's name (on the sheet) and the computer's name (on the page).
    NothingToChoose(ModelsWhy),
    /// "The models could not be read yet."
    Failed,
}

/// What has become of a tap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// The computer has taken it.
    Done {
        /// The id of the move that has begun, if it was one.
        switch: Option<Arc<str>>,
    },
    /// It surely wasn't done.
    Refused(Refusal),
    /// It surely never left. The person may try again.
    NotSent,
    /// Nobody can say whether it was done.
    NotKnown,
}

/// Why something wasn't done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The Fonso is moving to another computer, or has moved away.
    FonsoMoves,
    /// The phone's storage has refused.
    Storage,
    /// The computer's code. For one that the screen has no words for, it has a general sentence.
    Code {
        /// The code.
        code: Arc<str>,
        /// What the computer says about it, for a code that the screen has no words for.
        reasons: Option<Reasons>,
    },
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Read something. Answered with [`Event::Read`].
    Read {
        /// Its number.
        id: ReadId,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
        /// After this time the answer isn't waited for any more.
        time: Millis,
    },
    /// The answer to this reading isn't needed any more. Works for [`Order::Read`] and [`Order::ReadModels`].
    Forget(ReadId),
    /// Open a watch. Its notices come as [`Event::Notice`].
    Watch {
        /// Its number.
        id: WatchId,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
    },
    /// Close this watch.
    EndWatch(WatchId),
    /// Read the models of this runner (`route.head_choices`), and answer with [`Event::Models`] under this `id`.
    ReadModels {
        /// For [`Event::Models`] and [`Order::Forget`].
        id: ReadId,
        /// The computer.
        computer: ComputerKey,
        /// The service and program whose models are asked for.
        runner: Runner,
    },
    /// Send a tap **once**. Answered with [`Event::Ended`].
    Tap {
        /// Its number.
        id: TapId,
        /// The computer that the page has shown. If the Fonso is on another one by now, only a [`Tap::Quieten`] or a
        /// [`Tap::EndQuiet`] may follow it.
        computer: ComputerKey,
        /// What to do.
        tap: Tap,
    },
    /// An answer couldn't be read. For the app's record: it quotes nothing.
    Unreadable(&'static str, Unexpected),
}

/// One call to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// The service.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

/// What the person has tapped, with everything that was on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tap {
    /// Have the Fonso take over the plan that waits.
    ApplyPlan {
        /// The Fonso.
        fonso: FonsoId,
        /// The number of that plan.
        generation: u64,
        /// When.
        when: When,
    },
    /// Move the Fonso to another harness.
    StartMove {
        /// The Fonso.
        fonso: FonsoId,
        /// The harness.
        harness: Arc<str>,
        /// The model that it has there.
        model: Model,
        /// The computer's notice was on the screen.
        notice_shown: bool,
        /// The last move that the page knew before this one, and whether that one was stuck.
        before: Option<(Arc<str>, bool)>,
    },
    /// Stop the move.
    StopMove {
        /// The Fonso.
        fonso: FonsoId,
        /// The move.
        switch: Arc<str>,
    },
    /// Turn on "Do not disturb", or put the Fonso to sleep.
    Quieten {
        /// The Fonso.
        fonso: FonsoId,
        /// Which of the two.
        kind: QuietKind,
        /// Until this moment, or until the person ends it.
        until: Option<Millis>,
    },
    /// End one of the two.
    EndQuiet {
        /// The Fonso.
        fonso: FonsoId,
        /// Which of the two.
        kind: QuietKind,
    },
}
