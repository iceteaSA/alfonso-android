//! What goes into the form and what comes out of it.

use std::fmt;
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, QuestionId};
use phone_pictures::{Creature, Fingerprint, Offered};
use phone_programs::ModelsWhy;
use phone_views::{Asker, ComputerName};
use zeroize::Zeroizing;

use crate::hire::{HireFacts, HireNow, HirePage, HireRequest};
use crate::places::{InWorkspace, Place};
use crate::proposal::{Change, Proposal};
use crate::wire::{From, PersonaChoice};
use crate::words::Words;

/// Everything that is known when the form opens.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    /// 32 new random bytes, which this form keeps for its whole life, also in Android's saved state. The keys of its hires are made out of
    /// them.
    pub id: [u8; 32],
    /// Where the new Fonso belongs, if that is known already.
    pub at: Where,
    /// The first creature.
    pub creature: Creature,
    /// "Change first…": the question, and what it proposes. Its place can't be changed.
    pub proposal: Option<(QuestionId, Proposal)>,
}

/// Where the new Fonso will belong, as far as the person has picked it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Where {
    /// Nothing is picked.
    #[default]
    Nowhere,
    /// Only a workspace, or that it shall be a project of none. Nobody can be hired before a project is picked, too.
    Workspace(InWorkspace),
    /// A project, or the head of a workspace, at one computer.
    Here(Box<Chosen>),
}

/// A place, and what there is at the computer that hires into it.
#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    /// The computer that hires.
    pub computer: ComputerKey,
    /// Its name.
    pub computer_name: Arc<ComputerName>,
    /// Where the new Fonso belongs.
    pub place: Place,
    /// The Fonso that a new workspace head reports to, when the person has begun at that one: "Hire under Tally…".
    pub reports_to: Option<FonsoId>,
    /// The names that are taken there.
    pub taken_names: Vec<Arc<str>>,
    /// The runners that can be chosen. The first one is chosen at the beginning.
    pub runners: Vec<Runner>,
}

/// A runner that can be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runner {
    /// The word that a hire has for it, such as `opencode2`.
    pub harness: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
}

/// A model of a runner, out of the list that the creature's panel shows, too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// Who offers it.
    pub provider: Arc<str>,
    /// The word for it.
    pub model: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
    /// The line below it.
    pub note: Option<Arc<str>>,
    /// It's never chosen by itself.
    pub only_by_hand: bool,
}

/// How much a persona is made of: "24 capabilities, 3 flows, 2 skills".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MadeOf {
    /// Its capabilities.
    pub capabilities: usize,
    /// Its flows.
    pub flows: usize,
    /// Its skills, only when the computer could read the whole inventory.
    pub skills: Option<usize>,
}

/// The selected persona for the read-only preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonaPreview {
    /// The selector already used for the row's configuration read.
    pub selector: Arc<str>,
    /// Display facts from the matching choice, not from its selector.
    pub info: Option<phone_wire::PersonaInfo>,
}

/// Something that has happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The person has picked another place, or the place that they came from is known by now. Nothing happens while a hire is under way, or
    /// when a proposal says where it is.
    Place(Where),
    /// The text in a field has changed.
    Typed {
        /// The field.
        field: Field,
        /// The number that the field had on the screen.
        number: u32,
        /// The whole text.
        text: Words,
    },
    /// The person has chosen this persona.
    Persona(String),
    /// The person has chosen the persona of the proposal again, with its changes. See [`FormPage::proposed_persona`].
    ProposedPersona,
    /// The person has chosen whom a workspace head reports to. `None` is the person.
    ReportsTo(Option<FonsoId>),
    /// The person has chosen this runner, by its word.
    Runner(Arc<str>),
    /// The person has chosen this model of the runner that is chosen.
    Model {
        /// Who offers it.
        provider: Arc<str>,
        /// The word for it.
        model: Arc<str>,
    },
    /// The person wants another creature of the same kind. The seed is 32 new random bytes.
    Another([u8; 32]),
    /// The person wants the creature in this kind, drawn from the same genome. It has to be one of [`Offers`](Self::Offers).
    Kind(Arc<str>),

    /// The person presses "Hire".
    Hire {
        /// The [number](FormPage::number) of the page that was pressed.
        page: u64,
    },
    /// The person presses "Try again".
    TryAgain,
    /// The registry answered a specific attempt. Only an open form may carry on without another press.
    Registered {
        /// The computer that answered.
        computer: ComputerKey,
        /// The key of the project request.
        key: String,
        /// What the answer establishes.
        answer: crate::ProjectAnswer,
        /// The person still has the form in front of them.
        continues: bool,
    },
    /// The person presses "Back".
    Back,
    /// The page has shown how the hire has ended.
    Seen,

    /// The answer to [`Action::ReadPersonas`].
    Personas {
        /// The computer that has answered.
        computer: ComputerKey,
        /// The body, or `None` without one.
        body: Option<Vec<u8>>,
    },
    /// The answer to [`Action::ReadModels`]. `None` if there's none.
    Models {
        /// The computer that has answered.
        computer: ComputerKey,
        /// The runner that was asked for.
        harness: Arc<str>,
        /// Its models.
        models: Option<Vec<Model>>,
        /// Why the computer has none, if it said a reason this version knows. It counts only with an empty `models`.
        why: Option<ModelsWhy>,
    },
    /// The answer to [`Action::ReadMadeOf`]. `None` if there's none.
    MadeOf {
        /// The computer that has answered.
        computer: ComputerKey,
        /// The persona that was asked for.
        persona: String,
        /// How much it's made of.
        made_of: Option<MadeOf>,
    },
    /// This picture is finished, or it can't be drawn.
    Picture {
        /// What it's known by.
        fingerprint: Fingerprint,
        /// Whether it's there.
        is_there: bool,
    },
    /// The hire with this key stands so. **Each one that is known goes to the form,** also one that it hasn't sent itself: Android can
    /// bring back a form from before the press, and it recognizes its hire by the words.
    Hired {
        /// Its key.
        key: String,
        /// The computer that hires.
        computer: ComputerKey,
        /// What it's about.
        facts: Arc<HireFacts>,
        /// How it stands.
        now: HireNow,
    },
    /// After a start of the app, every hire that was still written down has come in a [`Hired`](Self::Hired). A form that was
    /// [restored](crate::Hiring::restore) waits for this before anything can be sent.
    HiresAreKnown,
    /// The proposal once more, after [`NotYet::ProposalMissing`].
    Proposal(Proposal),
    /// The kinds of creatures that the drawing library of this version of the app offers. To be said once, right after the form was opened
    /// or [restored](crate::Hiring::restore): a form that comes back can have a kind that an update of the app has taken away.
    Offers {
        /// All of them, in the order of the library.
        kinds: Arc<[Offered]>,
        /// The kind and the version that a form begins with.
        usual: (Arc<str>, u32),
    },
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Read `agent.persona_choices`.
    ReadPersonas {
        /// The computer to ask.
        computer: ComputerKey,
    },
    /// Read the models that this runner can run there.
    ReadModels {
        /// The computer to ask.
        computer: ComputerKey,
        /// The runner.
        harness: Arc<str>,
    },
    /// Read how much this persona is made of, by `agent.configuration` with its `personaId`.
    ReadMadeOf {
        /// The computer to ask.
        computer: ComputerKey,
        /// The persona.
        persona: String,
    },
    /// Draw this creature for the form, and answer with [`Event::Picture`]. It takes the place of the one before.
    Draw(Creature),
    /// Send the project request once. If its answer is lost, only the person's next press can send it again.
    Register(crate::RegisterRequest),
    /// Write this hire down and send it.
    Hire(HireRequest),
    /// Send the hire with this key once more.
    TryAgain(String),
    /// The person has seen how the hire with this key has ended.
    Seen(String),
}

/// A field in which the person types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// "In charge of".
    Purpose,
    /// "Name".
    Name,
}

/// The page with the form, and the one of the hire over it.
#[derive(Clone, Debug, PartialEq)]
pub struct FormPage {
    /// It goes up each time the page has changed. "Hire" names it.
    pub number: u64,
    /// Where the new Fonso belongs. `None` as long as no project and no head of a workspace is picked.
    pub place: Option<Place>,
    /// The workspace, which can be picked before the project. `None` while nothing is picked.
    pub workspace: Option<InWorkspace>,
    /// The computer that hires. It comes and goes with the place.
    pub computer: Option<Arc<ComputerName>>,
    /// "What is it in charge of?"
    pub purpose: TextField,
    /// It has to be there: for everybody who reports to the head of a project. A head finds out itself.
    pub needs_purpose: bool,
    /// "Name".
    pub name: TextField,
    /// "Known as @issue-triage": the word that a proposal has for the Fonso beside its name. Only when it's another one.
    pub known_as: Option<Arc<str>>,
    /// The persona.
    pub persona: PersonaNow,
    /// All that can be chosen, the built-in ones first. Empty if there's nothing to choose.
    pub personas: Vec<PersonaRow>,
    /// The persona of the proposal, when it isn't among them: a row more in the choice.
    pub proposed_persona: Option<Arc<str>>,
    /// "24 capabilities, 3 flows, 2 skills".
    pub made_of: Option<MadeOf>,
    /// What opens the read-only page when the person taps the Made of row.
    pub preview: Option<PersonaPreview>,
    /// The changes that a proposal has made to the persona. They're facts and no fields, and they go when another persona is chosen.
    pub changes: Vec<Change>,
    /// Whom a workspace head reports to. `None` for a project.
    pub reports_to: Option<ReportsTo>,
    /// The runners. None without a place.
    pub runners: Vec<RunnerRow>,
    /// The models of the runner. Empty until they're known.
    pub models: Vec<ModelRow>,
    /// Why the chosen runner has no models to choose from. A program line uses the same words and button as a sign-in that needs
    /// it. For other reasons, the screen uses the name of the selected runner. `None` means there is no specific explanation.
    pub models_empty: Option<ModelsWhy>,
    /// The model that is chosen: its name, or the word for it. It can be one that isn't in the list.
    pub model: Option<Arc<str>>,
    /// The creature.
    pub creature: Fingerprint,
    /// Its picture is there.
    pub has_picture: bool,
    /// "Works in".
    pub folders: Vec<Arc<str>>,
    /// The form belongs to a proposal.
    pub is_proposed: bool,
    /// Whether "Hire" works.
    pub can: Result<(), NotYet>,
    /// The page of the hire, which stands in front of the form.
    pub hire: Option<HirePage>,
    /// How far the registry step of a press has got, if the form makes a project.
    pub register: Option<crate::RegisterStatus>,
}

/// A field in which the person types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextField {
    /// **The screen writes the text into its field only when this number has gone up.** Otherwise it's what the screen itself has
    /// reported, perhaps a moment late, and writing it back would take letters from under a finger.
    pub number: u32,
    /// The text.
    pub text: Words,
    /// So many Unicode scalars it may have, without the spaces around it.
    pub most: usize,
}

/// The persona that is chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonaNow {
    /// Its title, or its id. `None` for the one that every computer has: "Fonso". It's chosen as long as nobody knows the choices.
    pub title: Option<Arc<str>>,
    /// Where it comes from.
    pub from: Option<From>,
    /// It's the one that the proposal has.
    pub is_proposed: bool,
}

/// A persona in the choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonaRow {
    /// The persona.
    pub persona: PersonaChoice,
    /// It's the one that is chosen.
    pub is_chosen: bool,
}

/// Whom a workspace head reports to.
#[derive(Clone, Debug, PartialEq)]
pub struct ReportsTo {
    /// The Fonso. `None` is the person: "You".
    pub now: Option<FonsoId>,
    /// The heads that can be chosen beside the person.
    pub heads: Vec<Asker>,
}

/// A runner in the choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerRow {
    /// The runner.
    pub runner: Runner,
    /// It's the one that is chosen.
    pub is_chosen: bool,
}

/// A model in the choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelRow {
    /// The model.
    pub model: Model,
    /// It's the one that is chosen.
    pub is_chosen: bool,
}

/// Why "Hire" doesn't work yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotYet {
    /// No project and no head of a workspace is picked.
    PlaceMissing,
    /// There is no workspace for the new project yet.
    WorkspaceMissing,
    /// A name for the registry contains characters it doesn't accept.
    ProjectName,
    /// It has no name.
    NameMissing,
    /// The name has more than 24 characters.
    NameTooLong,
    /// Nobody has said what it's in charge of.
    PurposeMissing,
    /// No model is chosen.
    ModelMissing,
    /// The picture isn't drawn yet.
    PictureMissing,
    /// What the proposal says was too long for Android's saved state. It has to be read again, and [`Event::Proposal`] brings it.
    ProposalMissing,
    /// Nobody knows yet whether this form was sent before the app ended.
    Checking,
    /// A hire of this form is on its way, or its end is on the page.
    Hiring,
    /// What it is in charge of is longer than the service accepts.
    PurposeTooLong,
}

/// The form as Android keeps it when it ends the app. It holds the person's words, so it's wiped from memory when it's dropped.
#[derive(Clone, PartialEq, Eq)]
pub struct Saved(Zeroizing<Vec<u8>>);

impl Saved {
    /// What was kept.
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self(Zeroizing::new(bytes.into()))
    }

    /// What is to be kept: 64 KB at most.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Without the content.
impl fmt::Debug for Saved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Saved({} bytes)", self.0.len())
    }
}
