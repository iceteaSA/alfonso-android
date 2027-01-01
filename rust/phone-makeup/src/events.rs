//! What goes in and what comes out.

use std::{fmt, sync::Arc};

use phone_permissions::{
    QuestionId, SignEnd, SigningId,
    phone_signed::{Now, PublicKey},
};

use crate::{
    facts::{RunningFlows, SkillWish, Way},
    reading::AskId,
    save::{Do, End, StepId},
    sharing::SheetNames,
};

/// A moment in Unix milliseconds, or a span.
pub type Millis = i64;

/// The Fonso that the page is about, on the computer that is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// Its id.
    pub id: Arc<str>,
    /// What the caller knows its computer by. A draft counts only for this one.
    pub computer: Arc<str>,
    /// Its project.
    pub project: InProject,
    /// Its chat, if there is one.
    pub chat: Option<Chat>,
}

/// In which project a Fonso works.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InProject {
    /// Nobody has said it yet.
    NotKnown,
    /// In none.
    None,
    /// In the one with this id.
    One(Arc<str>),
}

/// A chat, as the services name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    /// The service that runs it.
    pub runner: Arc<str>,
    /// The program.
    pub harness: Arc<str>,
    /// Its id.
    pub session: Arc<str>,
}

/// The tabs, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tab {
    /// Its tools.
    Tools,
    /// Its flows.
    Flows,
    /// Its skills.
    Skills,
    /// The roles of its workers.
    Workers,
    /// The plugins that it may use.
    Plugins,
    /// What it may read on the computer.
    Abilities,
    /// The memory pack of its project.
    Memory,
}

impl Tab {
    /// All of them.
    pub const ALL: [Self; 7] = [
        Self::Tools,
        Self::Flows,
        Self::Skills,
        Self::Workers,
        Self::Plugins,
        Self::Abilities,
        Self::Memory,
    ];
}

/// Where the Fonso is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On the computer that is asked.
    Here,
    /// It's moving to another computer. Until that's over nothing can be changed.
    Moving,
    /// On another computer. That's the end of the draft, and this object stays as it is: for the other computer there's a new
    /// one.
    Elsewhere,
}

/// How a reading has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The service has refused it.
    Refused {
        /// The code.
        code: &'a str,
        /// The `detail` beside it, as JSON.
        detail: Option<&'a [u8]>,
    },
    /// There was no answer.
    NoAnswer,
}

/// What the person changes. None of it goes to the computer before [`Event::Save`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tap {
    /// The check box of a tool.
    Tool {
        /// Its tag.
        tag: Arc<str>,
        /// It's to be checked.
        on: bool,
    },
    /// How a tool gets to the Fonso.
    Way {
        /// Its tag.
        tag: Arc<str>,
        /// The way.
        way: Way,
    },
    /// Which service has a tool. The new one begins with its own single tools.
    ServedBy {
        /// Its tag.
        tag: Arc<str>,
        /// The service.
        service: Arc<str>,
    },
    /// The check box of a single tool.
    Single {
        /// The tag of its group.
        tag: Arc<str>,
        /// Its name.
        name: Arc<str>,
        /// It's to be checked.
        on: bool,
    },
    /// The check box of a flow.
    Flow {
        /// Its package.
        package: Arc<str>,
        /// It's to be on.
        on: bool,
    },
    /// The buttons of a skill.
    Skill {
        /// Its id.
        id: Arc<str>,
        /// What was chosen.
        wish: SkillWish,
        /// [`SkillRow::list`](crate::SkillRow::list) of the row that was on the screen.
        list: Arc<str>,
    },
    /// The check box of a plugin.
    Plugin {
        /// Its package.
        package: Arc<str>,
        /// It's to be on.
        on: bool,
    },
    /// The check box of an ability. Turning one on reads first what it may reach.
    Ability {
        /// Its id.
        id: Arc<str>,
        /// It's to be on.
        on: bool,
    },
    /// Whether a checked ability may also make changes.
    AbilityChanges {
        /// The ability whose access is being edited.
        id: Arc<str>,
        /// The person wants to allow changes in the places they chose.
        on: bool,
    },
    /// Something in a list of an ability.
    Pick {
        /// The ability.
        ability: Arc<str>,
        /// The list.
        section: Arc<str>,
        /// The choice.
        id: Arc<str>,
    },
}

/// Something that has happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event<'a> {
    /// Setup has rested in front, and its row "Made of" has to say something. The configuration is read if that was
    /// never done, or if its last reading has failed.
    SetupRests,
    /// The page opens with this tab.
    Opens(Tab),
    /// Another tab comes to the front.
    Shows(Tab),
    /// The page is closed. A save doesn't go on without it, and the draft stays.
    Closes,
    /// The page of a single tool opens, or closes with `None`.
    OpensTool(Option<Arc<str>>),
    /// Whether the app is in front. Android's own check and the sheet "Verify it's you" count as being in front.
    InFront(bool),
    /// There's a new session with the computer.
    SessionUp,
    /// A notice of `agent.configuration_watch`.
    Notice(&'a [u8]),
    /// While the page is in front, every 30 seconds. What has failed, and what nobody knows, is read once more.
    Again,
    /// Where the Fonso is, by the app's own list.
    Runs(Place),
    /// The Fonso's project or its chat has become known only now, or is another one than before.
    Belongs {
        /// As in [`Fonso::project`].
        project: InProject,
        /// As in [`Fonso::chat`].
        chat: Option<Chat>,
    },
    /// Which flows run for the Fonso, from the page of the automations.
    Running(RunningFlows),
    /// A reading has ended. Each [`Read`] gets exactly one of these.
    Heard(AskId, Came<'a>),
    /// The person changes something.
    Tap(Tap),
    /// The person opens or closes what an ability may reach.
    OpensAbility {
        /// Its id.
        id: Arc<str>,
        /// Whether it's open now.
        is_open: bool,
    },
    /// The person searches in a list of an ability.
    Searches {
        /// The ability.
        ability: Arc<str>,
        /// The list.
        section: Arc<str>,
        /// The text. An empty one shows everything.
        text: Arc<str>,
    },
    /// "Save". The number is drawn at random for each one, and the computer knows the requests of this save by it.
    Save {
        /// The random number.
        key: u128,
    },
    /// "Discard", after the question.
    Discard,
    /// A step of the save has ended. Each [`Order::Do`] gets exactly one of these.
    Ended(StepId, End<'a>),
    /// What the sheet for all computers calls things. It has to come once before a save, and again when any of it is another one.
    Names(SheetNames),
    /// "Allow" on the sheet with this id. Only when this phone may sign for the computer.
    Signs {
        /// Which sheet the person has read.
        sheet: QuestionId,
        /// The approval key of this phone.
        key: PublicKey,
        /// The time of the computer, or of this phone while that isn't known.
        now: Now,
    },
    /// Android's check has ended. Each [`Order::Sign`] gets exactly one of these, unless it was taken back.
    Signed(SigningId, SignEnd<'a>),
    /// The sheet with this id was closed.
    ClosesSheet(QuestionId),
    /// The time of an [`Order::Wait`] is over.
    Waited,
}

/// A question to a service on the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// For [`Event::Heard`].
    pub id: AskId,
    /// The service.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters, a JSON object.
    pub params: String,
    /// Nobody waits longer than this for the answer.
    pub time: Millis,
}

/// Something that the caller has to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Ask this, and answer with [`Event::Heard`].
    Read(Read),
    /// Have `agent.configuration_watch` open for this Fonso, or close it.
    Watch(bool),
    /// Read which flows run on this computer, and give it with [`Event::Running`].
    ReadFlows,
    /// Send this as a change that the person has ordered: written down before it goes, once, and in its lane. Answer with
    /// [`Event::Ended`].
    Do(StepId, Do),
    /// Have the person sign exactly these bytes, with ECDSA on P-256 and SHA-256, and answer with [`Event::Signed`].
    Sign(SigningId, Signs),
    /// Android's check for this signature has to close. Nobody waits for its end.
    EndSign(SigningId),
    /// Send [`Event::Waited`] after so long. There's one at most.
    Wait(Millis),
}

/// Bytes to be signed.
#[derive(Clone, PartialEq, Eq)]
pub struct Signs(pub Vec<u8>);

/// Without the bytes. With a signature they are a permission, and belong into no log.
impl fmt::Debug for Signs {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Signs(..)")
    }
}
