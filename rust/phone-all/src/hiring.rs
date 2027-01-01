//! Joins [`phone_hiring`] to the core: the form for a new Fonso with the lists in which its place is picked, and the form for a changed
//! proposal. The page of a hire stands over the form that it came from, and hires from before have a row on each form.
//!
//! **The form is open before anybody knows where a Fonso can be hired.** Each computer is asked for its projects and workspaces, and what the
//! first one has said stands in the lists while the others are still read. What stands there, in which order and with which words is decided by
//! [`new_fonso`], and what of it leads to a hire by [`places`].
//!
//! **Nothing here writes a hire down or sends it.** The feature can send the project request first. The form says what to hire, and the core has it from then on: `phone-changes` keeps
//! the request on the phone's storage, sends the same bytes again when an answer was lost, and says in the facts how each hire stands.
//! So one press never hires two Fonsos, whatever becomes of this page.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use new_fonso::{Abilities, Head, List, Lists, Pick, Project, Space, Step, Workspace, above, rows};

use phone_feature::causes::{self, Reasons, Trouble, Wanted};
use phone_feature::{
    Call, Computer, ComputerKey, ComputerName, Event, Face, Facts, Failure, Feature, FonsoId,
    Millis, Now, Number, Numbers, Offer, OpenHire, Order, PageNumber, Patience, Portrait,
    PortraitSize, QuestionId, Random, Reach, Session, SpokenField, Whose,
};
use phone_hiring::Said;
use phone_hiring::{
    Action, Around, Ask, CannotHire, Chosen, ComputerThere, Creature, Elsewhere, Ended,
    Event as Its, Field, FormPage, HirePage, HireRequest, Hiring as Form, InWorkspace, Inventory,
    Listed, LookOf, MadeOf, Member, Model, Names, NotYet, Offer as OfferedPlace, Opening, Place,
    PlaceKind, Places, ProjectToPick, Proposal, Proposed, RUNNERS, Runner, Saved, Where, Words,
    places, read_elsewhere, read_inventory, read_personas,
};
use phone_programs::{ModelsWhy, Program};
use phone_views::Asker;
use phone_wire::WhyEmpty;
use phone_wire::ask_get;
use phone_wire::services::{ENTORHINAL, OCCIPITAL, PREFRONTAL};
use sentences::Sentence;
use serde_json::{Value, json};

use crate::faces::{FaceOf, faces_of, row};
use crate::models::{self, Choice};

mod register;
use phone_hiring::{NewProject, NewWorkspace, RegisterRequest, RegisterStatus};
pub use register::RegisterWords;

type Orders = Vec<Order<OpenHiring, HiringPage>>;
const PURPOSE: &str = "purpose";

/// The pause before something that couldn't be read is asked for once more. Each further one is twice as long, as often as `DOUBLED`
/// says.
const PAUSE: Millis = 5_000;
const DOUBLED: u32 = 5;

/// How long the models of a program that is still starting are waited for before they are asked for once more.
const MODELS_PENDING: Millis = 10_000;

/// Opens one of the pages of hiring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenHiring {
    /// The form for a new Fonso. The Fonso here is the one at which the person has begun: its project is chosen, or the workspace that it
    /// leads, and there the new one reports to it. Without it nothing is chosen.
    New(Option<FonsoId>),
    /// "Change first…" on the page of a question that proposes a hire.
    ChangeFirst {
        /// The computer whose question it is. It hires, too.
        computer: ComputerKey,
        /// The question.
        question: QuestionId,
    },
    /// The form once more as it was, after Android has ended the app.
    Again {
        /// What the page has given to be kept.
        saved: Saved,
    },
}

/// What the person does on these pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnHiring {
    /// They open one of the lists of the form, or close it.
    Look(Option<Picker>),
    /// They type above the open list.
    Search {
        /// The whole text.
        text: Arc<str>,
    },
    /// They pick this project. It has to be one that the list has had.
    Project {
        /// Its id.
        id: Arc<str>,
    },
    /// They pick a workspace, and with that no project yet. The one of the chosen project changes nothing.
    Workspace {
        /// Its id. `None` is for the projects that belong to no workspace.
        id: Option<Arc<str>>,
    },
    /// They pick a workspace's own head in place of a project.
    WorkspaceHead {
        /// The id of the workspace.
        id: Arc<str>,
    },
    /// Choose a project or workspace to make with the final press.
    Make(PlaceToMake),
    /// They pick another one of the computers that can hire there.
    Computer {
        /// The computer.
        key: ComputerKey,
    },

    /// The text in a field has changed.
    Typed {
        /// The field.
        field: Field,
        /// The number that it had on the screen.
        number: u32,
        /// The whole text.
        text: Words,
    },
    /// They choose a persona, by its id.
    Persona {
        /// Its id.
        id: Arc<str>,
    },
    /// They choose the persona of the proposal again.
    ProposedPersona,
    /// They choose whom a workspace head reports to. `None` is the person.
    ReportsTo(Option<FonsoId>),
    /// They choose a runner.
    Runner {
        /// Its id.
        id: Arc<str>,
    },
    /// They choose a model.
    Model {
        /// Who offers it.
        provider: Arc<str>,
        /// The word for it.
        model: Arc<str>,
    },
    /// They want another creature of the same kind.
    Another,
    /// They open the page on which the look of the new Fonso is picked, or close it.
    Looks {
        /// Whether it's open from now on.
        open: bool,
    },
    /// They pick a kind of creature on that page. It counts at once, and the page stays open.
    Kind {
        /// It as [`LookRow::kind`] has it.
        kind: Arc<str>,
    },
    /// They press "Hire" on the page with this [number](FormPage::number).
    Hire {
        /// The number.
        page: u64,
    },

    /// They press "Try again" on the page of the form's own hire.
    TryAgain,
    /// They press "Back" to the form.
    Back,
    /// The page has shown how the hire has ended. **To be said once it has:** the phone keeps a hire until then.
    Seen,
    /// "Try again" for one of [`HiringPage::hires`], which came from another form.
    TryAgainOf {
        /// Its key.
        key: Arc<str>,
    },
    /// The same as [`Seen`](Self::Seen) for one of these.
    SeenOf {
        /// Its key.
        key: Arc<str>,
    },
}

/// A list of the form in which the person picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picker {
    /// The projects of all workspaces.
    Project,
    /// The workspaces.
    Workspace,
}

/// The page that is open.
#[derive(Clone, Debug, PartialEq)]
pub struct HiringPage {
    /// Which one, and all that is on it.
    pub at: HiringAt,
    /// Every hire that the person hasn't seen the end of. Each has a row on the form, which opens its page.
    pub hires: Arc<[HireOf]>,
    /// The pictures of all Fonsos that the page names, in the size of a row. The places and the form have them, too.
    pub faces: Arc<[FaceOf]>,
    /// More about the hire over the form, where its page says only that it couldn't be made and the computer has said
    /// why.
    pub refused: Option<Box<Trouble>>,
}

/// One of the pages.
#[derive(Clone, Debug, PartialEq)]
pub enum HiringAt {
    /// "Change first…", before its form can open.
    Proposal(ProposalNow),
    /// The form, with the page of its hire over it.
    Form {
        /// All of the form.
        form: Arc<FormPage>,
        /// Identifies the purpose field while its form lives, even when the computer changes.
        purpose_form: String,
        /// The rows for its place.
        place: Box<PlaceRows>,
        /// The list that is open over the form.
        picker: Option<Arc<PickerPage>>,
        /// The picture of the new creature.
        creature: Face,
        /// The page on which its look is picked, while that is open over the form.
        looks: Option<Box<LooksPage>>,
        /// How far the models of the runner are. Stays [`ReadNow::Yes`] during a repeat of a list that is still starting,
        /// because that list and its reason stay on the page meanwhile.
        models: ReadNow,
        /// Why the computer has no models to offer.
        models_trouble: Option<Box<Trouble>>,
        /// The computer that hires. `None` without a place.
        computer: Option<ComputerKey>,
        /// **To be given to Android's saved state,** each time the newest. With it [`OpenHiring::Again`] opens the form as it was.
        saved: Saved,
    },
}

/// The page on which the person picks how the new Fonso looks.
#[derive(Clone, Debug, PartialEq)]
pub struct LooksPage {
    /// The chosen creature, large. Until that picture is drawn, a small one of the same creature stands in for it.
    pub creature: Face,
    /// Every kind that the drawing library offers for new Fonsos, in its order.
    pub kinds: Vec<LookRow>,
}

/// The new Fonso in one of the kinds.
#[derive(Clone, Debug, PartialEq)]
pub struct LookRow {
    /// The kind, as the computers call it: `creature.small-robots`. A newer library can have one that the app has no word for.
    pub kind: Arc<str>,
    /// What this creature is known by. With another genome it's another one, so a picture of the one before is never taken for it.
    pub of: Arc<str>,
    /// Its picture. All kinds are drawn from one genome.
    pub creature: Face,
    /// It's the one that is hired.
    pub is_chosen: bool,
}

/// What the rows "Project", "Workspace" and "Computer" of the form need beside [`FormPage::place`].
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceRows {
    /// The person can pick. In a form that changes a proposal the place is a fact.
    pub can_change: bool,
    /// The workspace, as [`FormPage::workspace`] has it, or as the computers have said it since.
    pub workspace: Option<InWorkspace>,
    /// There's a row for the computer: the phone has more than one, and the place is known.
    pub shows_computer: bool,
    /// The computers that can hire there. With one alone there's nothing to pick.
    pub computers: Vec<ComputerToPick>,
    /// The label for a named project that has not been made yet, such as “Garden (new)”.
    pub new_project: Option<Sentence>,
    /// The label for a workspace that has not been made yet, such as “Harbour (new)”.
    pub new_workspace: Option<Sentence>,
    /// Words for the current registry step, when the form has one.
    pub register: Option<RegisterWords>,
    /// What Hire will make when the form says “No project”, so the verification prompt isn't a surprise.
    pub project_note: Option<Sentence>,
}

/// A computer that can hire into the chosen place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerToPick {
    /// Its key.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// It's the one that is chosen.
    pub is_chosen: bool,
}

/// A list in which the person picks the project or the workspace.
#[derive(Clone, Debug, PartialEq)]
pub struct PickerPage {
    /// Which one.
    pub picker: Picker,
    /// What is typed above it. **The rows are those for this text,** and the field can be some letters ahead.
    pub typed: Arc<str>,
    /// The words in the empty field.
    pub hint: Sentence,
    /// In place of the rows: that they're still read, or can't be.
    pub line: Option<Sentence>,
    /// The rows. Without any and without a [`line`](Self::line), nothing fits what is typed, or there's nothing.
    pub sections: Vec<PickerSection>,
    /// How far each paired computer is. While one is still being read, its projects are missing.
    pub computers: Vec<ComputerOfPlaces>,
}

/// Rows that belong together.
#[derive(Clone, Debug, PartialEq)]
pub struct PickerSection {
    /// Their heading.
    pub title: Option<Sentence>,
    /// The rows.
    pub rows: Vec<PickerRow>,
}

/// A row in one of the lists.
#[derive(Clone, Debug, PartialEq)]
pub struct PickerRow {
    /// What it is.
    pub title: Sentence,
    /// Small, below the title.
    pub detail: Option<Sentence>,
    /// Whether the detail is seen. In a list of hundreds of projects it would say nearly the same in each row, so there only a
    /// screen reader says it. A search shows it, and so do two projects of one name, because nothing else tells them apart.
    pub shows_detail: bool,
    /// It's what the form has now.
    pub is_chosen: bool,
    /// What a tap on it picks.
    pub picks: Picks,
    /// The Fonso that leads the project, for its picture at the end of the row.
    pub head: Option<FonsoId>,
}

/// What a tap on a row picks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picks {
    /// [`OnHiring::Project`].
    Project {
        /// Its id.
        id: Arc<str>,
    },
    /// [`OnHiring::Workspace`].
    Workspace {
        /// Its id. `None` is for the projects that belong to no workspace.
        id: Option<Arc<str>>,
    },
    /// [`OnHiring::WorkspaceHead`].
    WorkspaceHead {
        /// The id of the workspace.
        id: Arc<str>,
    },
    /// Place the caret in the field for a project or workspace name.
    Name,
    /// Choose a project or workspace to make with the final press.
    Make(PlaceToMake),
}

/// A choice in the project or workspace picker that does not write anything yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaceToMake {
    /// Make a project called like the Fonso.
    LikeTheFonso,
    /// Make a project with this exact name.
    Project(Arc<str>),
    /// Make a workspace with this exact name, together with the project.
    Workspace(Arc<str>),
}

/// A computer behind these lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerOfPlaces {
    /// Its key.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// How far the reading of its places is.
    pub read: ReadNow,
    /// It surely lets nobody hire from a phone, so nothing of it stands there.
    pub cannot_hire: bool,
}

/// How far something is that has to be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadNow {
    /// It's here.
    Yes,
    /// It's on its way, or the services of the computer are still starting.
    NotYet,
    /// It couldn't be read. That is tried again.
    NotRead,
    /// The computer doesn't offer it.
    NotOffered,
    /// The computer doesn't answer.
    Away,
}

/// Why there's no form for a proposal, or not yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProposalNow {
    /// It has to be read first. It's never `Yes`.
    Reading(ReadNow),
    /// Somebody has answered it already.
    Over(Ended),
    /// Its page has no "Change first…" either.
    Cannot(CannotHire),
    /// This version can't read it as a proposal to hire.
    NotAHire,
}

/// A hire and its page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HireOf {
    /// Its key.
    pub key: Arc<str>,
    /// The computer that hires.
    pub on: Arc<ComputerName>,
    /// The page.
    pub page: HirePage,
}

/// Something that is read.
#[derive(Clone, Debug, PartialEq)]
enum What {
    Places,
    Elsewhere,
    Personas,
    Models(Arc<str>),
    ModelStatus(Arc<str>, Option<WhyEmpty>, Option<Reasons>),
    MadeOf(Arc<str>),
    Question(QuestionId),
}

/// What a number of ours stands for.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Reading(What, ComputerKey),
    Names,
    Register(RegisterRequest),
}

#[derive(Debug)]
struct Reading {
    what: What,
    computer: ComputerKey,
    state: State,
    in_vain: u32,
}

#[derive(Clone, Copy, Debug)]
enum State {
    Due,
    Out(Number),
    /// It has brought nothing in this session, and until then it isn't asked again there.
    Rests(Session, Millis),
}

/// What a computer has said about the places of all.
#[derive(Debug, Default)]
struct SaidOfPlaces {
    inventory: Option<Inventory>,
    elsewhere: Option<Elsewhere>,
}

/// Which page is open, and what belongs only to that one.
#[derive(Debug, Default)]
enum At {
    #[default]
    Nowhere,
    Question {
        computer: ComputerKey,
        question: QuestionId,
        /// The inner `None` stands for a question that isn't a proposal to hire.
        proposal: Option<Option<Proposal>>,
    },
    Form(Box<FormHere>),
}

#[derive(Debug)]
struct FormHere {
    form: Form,
    /// Where the person has begun, until it's known which place that is or they have picked one.
    begun_at: Option<FonsoId>,
    /// The form can pick its first place once the computers answer, unless the person has already chosen a place.
    unpicked: bool,
    /// The open list, and what is typed above it.
    picker: Option<(Picker, Arc<str>)>,
    creature: Option<Creature>,
    has_picture: bool,
    /// The page on which the look is picked is open.
    picks_look: bool,
    /// The models of the runner that was asked for last, without their names, and the computer that has them.
    choices: Option<(ComputerKey, Arc<str>, Vec<Choice>)>,
    /// Why the last answer for `choices` had no models, even for programs the form cannot name.
    models_why: Option<ModelsWhy>,
    models_reasons: Option<Reasons>,
    /// When the last models question for this runner left, on the steady clock.
    models_asked_at: Option<Millis>,
    /// The hires as the form has heard of them last. `None` until it has heard of all that were there at the start.
    told: Option<Arc<[OpenHire]>>,
    /// The hires that the person has pressed for since then. The form believes that each of them goes, so it has to hear how it stands
    /// also when that's the same as before.
    pressed: Vec<String>,
    register: Option<Number>,
}

/// The rules of the open page, and what they needn't know: numbers, readings, the computers as the core has them, and pictures.
#[derive(Debug)]
pub struct Hiring {
    random: Random,
    numbers: Numbers<Ordered>,
    page: Option<PageNumber>,
    at: At,
    readings: Vec<Reading>,
    /// Since when each question is out.
    since: BTreeMap<Number, Millis>,
    patience: BTreeMap<&'static str, Patience>,
    said: BTreeMap<ComputerKey, SaidOfPlaces>,
    /// Everything that can be picked by that and by the facts.
    places: Places,
    /// The facts out of which `places` was made. `None` when a computer has said something since.
    places_are_of: Option<Arc<Facts>>,
    /// The sessions in which the places were asked for last.
    sessions: BTreeMap<ComputerKey, Session>,
    was_in_front: bool,
    names: models::Names,
    installations: models::Installations,
    portraits: Vec<Portrait>,
    speech: Vec<SpokenField>,
    shown: Option<HiringPage>,
    /// When the open form asks for models that are still starting once more. Computed from the facts on every event, for
    /// `wake_at`, which gets no facts.
    models_wake: Option<Millis>,
}

// What the rules need to know of the facts

fn picture_of(creature: &Creature) -> Portrait {
    Portrait {
        of: Whose::Creature(creature.clone()),
        size: PortraitSize::Head,
    }
}

/// The page on which the look is picked, and the pictures that it needs beside the one of the form.
///
/// They're drawn one after the other in this order: first those of the kinds, because the person compares them, and the large one last. It has
/// a small one to stand in for it. The form's own picture is asked for already, and nothing may be asked for twice.
fn looks_page(form: &Form, chosen: &Creature, facts: &Facts) -> (LooksPage, Vec<Portrait>) {
    let looks = form.looks();
    let large = Portrait {
        size: PortraitSize::Large,
        ..picture_of(chosen)
    };
    let row = |its: &LookOf| LookRow {
        kind: its.creature.kind.clone(),
        of: its.creature.fingerprint(),
        creature: facts.face(&picture_of(&its.creature)),
        is_chosen: its.is_chosen,
    };
    let page = LooksPage {
        creature: facts.face(&large),
        kinds: looks.iter().map(row).collect(),
    };
    let others = looks.iter().filter(|its| !its.is_chosen);
    let mut portraits: Vec<_> = others.map(|its| picture_of(&its.creature)).collect();
    portraits.push(large);
    (page, portraits)
}

fn asker(facts: &Facts, fonso: &phone_feature::Fonso) -> Asker {
    Asker {
        fonso: fonso.id.clone(),
        name: fonso.name.clone(),
        face: facts.face(&row(&fonso.id)),
    }
}

fn answers(computer: &Computer) -> bool {
    computer.session.is_some() && computer.reach == Reach::Answering
}

fn offers_hiring(computer: &Computer) -> Offer {
    computer
        .offers
        .of(HireRequest::SERVICE, HireRequest::OPERATION)
}

fn runners() -> Vec<Runner> {
    let runner = |harness: &str| Runner {
        name: Program::named(harness).name().unwrap_or(harness).into(),
        harness: harness.into(),
    };
    RUNNERS.map(runner).into()
}

/// The service that runs this harness. One that a proposal brings can be a new one, and the newer ones all run under the same service.
fn module_of(harness: &str) -> &'static str {
    Program::named(harness)
        .module()
        .unwrap_or("thalamus-harness")
}

/// A partial skill inventory doesn't hide the rest of the persona's summary.
fn read_made_of(persona: &str, bytes: &[u8]) -> Result<MadeOf, phone_makeup::PreviewError> {
    let summary = phone_makeup::Preview::read(persona, bytes)?.summary();
    Ok(MadeOf {
        capabilities: summary.tools,
        flows: summary.flows,
        skills: summary.skills,
    })
}

/// `None` if it isn't this question. The inner one stands for a question that proposes nothing, or nothing that this version knows.
fn read_proposal(bytes: &[u8], question: &QuestionId) -> Option<Option<Proposal>> {
    let record = models::body(bytes)?;
    let is_it = record.get("requestID").and_then(Value::as_str) == Some(question.as_str());
    is_it.then(|| Proposal::read(&record))
}

impl What {
    fn call(&self) -> Call {
        let (service, operation, params) = match self {
            Self::Places => return models::call(Ask::places()),
            Self::Elsewhere => (ENTORHINAL, "project.computers", json!({})),
            Self::Personas => (PREFRONTAL, "agent.persona_choices", json!({})),
            Self::Models(harness) => return models::choices(module_of(harness), harness),
            Self::ModelStatus(..) => return models::status_call(),
            Self::MadeOf(persona) => {
                return Call {
                    service: PREFRONTAL,
                    operation: phone_makeup::Preview::OPERATION,
                    params: phone_makeup::Preview::params(persona),
                };
            }
            Self::Question(question) => (PREFRONTAL, "ask.get", ask_get(question.as_str())),
        };
        Call {
            service,
            operation,
            params: params.to_string(),
        }
    }

    /// Whether only the newer one of these two at a computer is worth an answer.
    fn replaces(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

impl FormHere {
    fn new(form: Form, begun_at: Option<FonsoId>) -> Self {
        Self {
            form,
            begun_at,
            unpicked: false,
            picker: None,
            creature: None,
            has_picture: false,
            picks_look: false,
            choices: None,
            models_why: None,
            models_reasons: None,
            models_asked_at: None,
            told: None,
            pressed: Vec::new(),
            register: None,
        }
    }
}

impl Hiring {
    // Reading

    /// Something has to be read, or read once more.
    fn wants(&mut self, what: What, computer: &ComputerKey) -> Orders {
        let mut orders = Vec::new();
        let is_old = |its: &mut Reading| its.computer == *computer && what.replaces(&its.what);
        for old in self.readings.extract_if(.., is_old).collect::<Vec<_>>() {
            orders.extend(self.lets_go_of(&old));
        }
        self.readings.push(Reading {
            what,
            computer: computer.clone(),
            state: State::Due,
            in_vain: 0,
        });
        orders
    }

    fn lets_go_of(&mut self, reading: &Reading) -> Option<Order<OpenHiring, HiringPage>> {
        let State::Out(number) = reading.state else {
            return None;
        };
        self.numbers.take(number);
        self.since.remove(&number);
        Some(Order::Forget(number))
    }

    fn drops_all_readings(&mut self) -> Orders {
        let readings = std::mem::take(&mut self.readings);
        readings
            .iter()
            .filter_map(|its| self.lets_go_of(its))
            .collect()
    }

    /// Asks for everything that is due where a computer can be asked.
    fn asks(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        for reading in &mut self.readings {
            let computer = facts.computer_with_key(&reading.computer);
            let session = computer.and_then(|its| its.session);
            if let State::Rests(its, until) = reading.state
                && (until <= now.steady || session.is_some_and(|session| session != its))
            {
                reading.state = State::Due;
            }
            let (State::Due, Some(computer), Some(session)) = (reading.state, computer, session)
            else {
                continue;
            };
            let call = reading.what.call();
            if computer.offers.of(call.service, call.operation) != Offer::Yes
                && !matches!(reading.what, What::ModelStatus(..))
            {
                continue;
            }
            let its = Ordered::Reading(reading.what.clone(), reading.computer.clone());
            let number = self.numbers.give(its);
            reading.state = State::Out(number);
            self.since.insert(number, now.steady);
            if matches!(reading.what, What::Models(_))
                && let At::Form(here) = &mut self.at
            {
                here.models_asked_at = Some(now.steady);
            }
            let patience = self.patience.entry(call.operation).or_default().millis();
            orders.push(Order::Ask {
                number,
                session,
                call,
                patience,
            });
        }
        orders
    }

    /// Asks one computer for the names of the models on the page that nobody has said yet.
    fn asks_for_names(&mut self, facts: &Facts, now: Now) -> Option<Order<OpenHiring, HiringPage>> {
        self.page?;
        let mut ids: Vec<Arc<str>> = Vec::new();
        if let At::Form(here) = &self.at
            && let Some((_, _, choices)) = &here.choices
        {
            ids.extend(
                choices
                    .iter()
                    .map(|its| models::id(&its.provider, &its.model)),
            );
        }
        let hires = facts.hires.iter().flat_map(|its| its.iter());
        let named = hires.filter(|its| !its.facts.model.is_empty());
        ids.extend(named.map(|its| its.facts.model.clone()));
        let mut computers = facts.computers.iter();
        let (session, _) = computers.find_map(|its| {
            let offer = its.offers.of(OCCIPITAL, "display.model_names");
            its.session.zip((offer == Offer::Yes).then_some(()))
        })?;
        let call = self.names.asks(ids)?;
        let number = self.numbers.give(Ordered::Names);
        self.since.insert(number, now.steady);
        let patience = self.patience.entry(call.operation).or_default().millis();
        Some(Order::Ask {
            number,
            session,
            call,
            patience,
        })
    }

    fn answered(
        &mut self,
        number: Number,
        result: Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        let Some(its) = self.numbers.take(number) else {
            return Vec::new();
        };
        let since = self.since.remove(&number).unwrap_or(now.steady);
        let operation = match &its {
            Ordered::Reading(what, _) => what.call().operation,
            Ordered::Names => "display.model_names",
            Ordered::Register(_) => return Vec::new(),
        };
        let patience = self.patience.entry(operation).or_default();
        match &result {
            Ok(_) | Err(Failure::Refused { .. }) => patience.learn(since, now.steady),
            Err(Failure::TooSlow) => patience.was_too_short(),
            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
        }
        let (what, computer) = match its {
            Ordered::Reading(what, computer) => (what, computer),
            Ordered::Names => {
                self.names.heard(&result, now.steady);
                return self.tells_of_the_models(facts, now);
            }
            Ordered::Register(_) => return Vec::new(),
        };
        let is_it = |its: &Reading| matches!(its.state, State::Out(out) if out == number);
        if !self.readings.iter().any(&is_it) {
            return Vec::new();
        }
        if let What::ModelStatus(harness, original, reasons) = what {
            self.readings.retain(|its| !is_it(its));
            let why = self.installations.reason(
                computer.clone(),
                &harness,
                original,
                result.as_deref().ok(),
                facts,
                now.steady,
            );
            return self.takes_models((computer, harness), Vec::new(), (why, reasons), facts, now);
        }
        if let What::Models(harness) = &what {
            let is_repeat = self.repeats(harness);
            if let Some((choices, why, reasons)) = result.as_ref().ok().and_then(|body| {
                Some((
                    models::read_choices(body)?,
                    models::read_empty(body),
                    models::empty_reasons(body),
                ))
            }) {
                self.readings.retain(|its| !is_it(its));
                if choices.is_empty() {
                    let call = models::status_call();
                    if facts.computer_with_key(&computer).is_some_and(|its| {
                        its.session.is_some()
                            && its.offers.of(call.service, call.operation) == Offer::Yes
                    }) {
                        return self
                            .wants(What::ModelStatus(harness.clone(), why, reasons), &computer);
                    }
                }
                let why = self.installations.reason(
                    computer.clone(),
                    harness,
                    why,
                    None,
                    facts,
                    now.steady,
                );
                let of = (computer, harness.clone());
                return self.takes_models(of, choices, (why, reasons), facts, now);
            }
            if is_repeat {
                self.readings.retain(|its| !is_it(its));
                // A repeat that couldn't be read keeps what the form shows, and is tried again at the next ten seconds.
                return Vec::new();
            }
        }
        let brought = result.ok();
        let brought = brought.and_then(|body| self.takes(&what, &computer, body, facts, now));
        match brought {
            Some(orders) => {
                self.readings.retain(|its| !is_it(its));
                orders
            }
            None => {
                let session = facts
                    .computer_with_key(&computer)
                    .and_then(|its| its.session);
                if let Some(reading) = self.readings.iter_mut().find(|its| is_it(its)) {
                    let pause = PAUSE << reading.in_vain.min(DOUBLED);
                    reading.in_vain += 1;
                    reading.state = match session {
                        Some(session) => State::Rests(session, now.steady + pause),
                        None => State::Due,
                    };
                }
                Vec::new()
            }
        }
    }

    /// The models of this runner are here, and they're only asked for once more because its program was still starting.
    fn repeats(&self, harness: &Arc<str>) -> bool {
        matches!(&self.at, At::Form(here)
            if here.models_why.as_ref().is_some_and(ModelsWhy::looks_again)
                && here.choices.as_ref().is_some_and(|(_, held, _)| held == harness))
    }

    /// Takes an answer in. `None` if it can't be read, and then it's asked for once more.
    fn takes(
        &mut self,
        what: &What,
        computer: &ComputerKey,
        body: Vec<u8>,
        facts: &Facts,
        now: Now,
    ) -> Option<Orders> {
        let said = self.said.entry(computer.clone()).or_default();
        Some(match what {
            What::Places => {
                said.inventory = Some(read_inventory(&body)?);
                self.places_are_of = None;
                Vec::new()
            }
            What::Elsewhere => {
                said.elsewhere = Some(read_elsewhere(&body)?);
                self.places_are_of = None;
                Vec::new()
            }
            What::Personas => {
                read_personas(&body)?;
                let its = Its::Personas {
                    computer: computer.clone(),
                    body: Some(body),
                };
                self.form_hears(its, facts, now)
            }
            What::Models(_) | What::ModelStatus(..) => return None,
            What::MadeOf(persona) => {
                let made_of = match read_made_of(persona, &body) {
                    Ok(summary) => Some(summary),
                    // A legacy computer can ignore the selector. Reading that same answer again won't help.
                    Err(phone_makeup::PreviewError::DifferentPersona) => None,
                    Err(phone_makeup::PreviewError::Unreadable) => return None,
                };
                let its = Its::MadeOf {
                    computer: computer.clone(),
                    persona: persona.to_string(),
                    made_of,
                };
                self.form_hears(its, facts, now)
            }
            What::Question(question) => {
                let its = read_proposal(&body, question)?;
                match &mut self.at {
                    At::Question { proposal, .. } => {
                        *proposal = Some(its);
                        Vec::new()
                    }
                    At::Form(_) => match its {
                        Some(its) => self.form_hears(Its::Proposal(its), facts, now),
                        None => Vec::new(),
                    },
                    At::Nowhere => Vec::new(),
                }
            }
        })
    }

    /// How far this reading is. One that isn't wanted any more has brought its answer.
    fn read_now(&self, what: &What, computer: &Computer) -> ReadNow {
        let its = |its: &&Reading| its.computer == computer.key && what.replaces(&its.what);
        let Some(reading) = self.readings.iter().find(its) else {
            return ReadNow::Yes;
        };
        if computer.session.is_none() {
            return ReadNow::Away;
        }
        let call = what.call();
        let is_pending_repeat = matches!(what, What::Models(harness) if self.repeats(harness));
        match computer.offers.of(call.service, call.operation) {
            Offer::No => ReadNow::NotOffered,
            Offer::NotKnownYet => ReadNow::NotYet,
            Offer::Yes if is_pending_repeat => ReadNow::Yes,
            Offer::Yes if reading.in_vain > 0 => ReadNow::NotRead,
            Offer::Yes => ReadNow::NotYet,
        }
    }

    // The form

    /// Gives an event to the form, and does what it wants.
    fn form_hears(&mut self, event: Its, facts: &Facts, now: Now) -> Orders {
        let At::Form(here) = &mut self.at else {
            return Vec::new();
        };
        let before = here.form.computer().cloned();
        let actions = here.form.handle(event).actions;
        let mut orders = Vec::new();
        if here.form.computer() != before.as_ref() {
            (here.choices, here.models_why) = (None, None);
            (here.models_reasons, here.models_asked_at) = (None, None);
            orders.extend(before.iter().flat_map(|its| self.has_left(its)));
        }
        orders.extend(self.does(actions, facts, now));
        orders
    }

    /// The form has gone to another computer, and what it still asks this one for would lead to nothing. Its places are still wanted.
    fn has_left(&mut self, computer: &ComputerKey) -> Orders {
        let is_of_the_form = |its: &mut Reading| {
            its.computer == *computer
                && matches!(
                    its.what,
                    What::Personas | What::Models(_) | What::ModelStatus(..) | What::MadeOf(_)
                )
        };
        let old: Vec<_> = self.readings.extract_if(.., is_of_the_form).collect();
        old.iter().filter_map(|its| self.lets_go_of(its)).collect()
    }

    fn does(&mut self, actions: Vec<Action>, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        for action in actions {
            let At::Form(here) = &mut self.at else {
                break;
            };
            match action {
                Action::ReadPersonas { computer } => {
                    orders.extend(self.wants(What::Personas, &computer));
                }
                Action::ReadModels { computer, harness } => {
                    here.choices = None;
                    here.models_why = None;
                    here.models_reasons = None;
                    here.models_asked_at = None;
                    if let Some(at) = self
                        .readings
                        .iter()
                        .position(|its| matches!(its.what, What::ModelStatus(..)))
                    {
                        let old = self.readings.remove(at);
                        orders.extend(self.lets_go_of(&old));
                    }
                    orders.extend(self.wants(What::Models(harness), &computer));
                }
                Action::ReadMadeOf { computer, persona } => {
                    orders.extend(self.wants(What::MadeOf(persona.into()), &computer));
                }
                Action::Draw(creature) => {
                    here.creature = Some(creature);
                    here.has_picture = false;
                    orders.extend(self.looks_at_the_picture(facts, now));
                }
                Action::Register(request) => {
                    here.picks_look = false;
                    orders.extend(self.sends_register(request, facts, now))
                }
                Action::Hire(request) => {
                    here.picks_look = false;
                    here.pressed.push(request.key.clone());
                    orders.push(Order::Hire(request));
                }
                Action::TryAgain(key) => {
                    here.pressed.push(key.clone());
                    orders.push(Order::HireAgain(key));
                }
                Action::Seen(key) => orders.push(Order::HireSeen(key)),
            }
        }
        orders
    }

    fn takes_models(
        &mut self,
        (computer, harness): (ComputerKey, Arc<str>),
        choices: Vec<Choice>,
        empty: (Option<ModelsWhy>, Option<Reasons>),
        facts: &Facts,
        now: Now,
    ) -> Orders {
        if let At::Form(here) = &mut self.at
            && here.form.computer() == Some(&computer)
        {
            here.choices = Some((computer, harness, choices));
            (here.models_why, here.models_reasons) = empty;
        }
        self.tells_of_the_models(facts, now)
    }

    /// The names of models can come after the models, and then the same models come once more.
    fn tells_of_the_models(&mut self, facts: &Facts, now: Now) -> Orders {
        let At::Form(here) = &self.at else {
            return Vec::new();
        };
        let Some((computer, harness, choices)) = &here.choices else {
            return Vec::new();
        };
        let names = &self.names.known;
        let model = |its: &Choice| Model {
            name: (names.get(&models::id(&its.provider, &its.model)))
                .unwrap_or(&its.model)
                .clone(),
            provider: its.provider.clone(),
            model: its.model.clone(),
            note: None,
            only_by_hand: its.only_by_hand,
        };
        let event = Its::Models {
            computer: computer.clone(),
            harness: harness.clone(),
            models: Some(choices.iter().map(model).collect()),
            why: here.models_why.clone(),
        };
        self.form_hears(event, facts, now)
    }

    /// When the models of the open form are asked for once more because its program is still starting. `Some` only while the form
    /// itself is seen (not covered by the hire's status, another page, or the app being in the back), no models question is out, and
    /// the computer has a session and offers the question.
    fn pending_models_at(&self, facts: &Facts) -> Option<(Millis, Arc<str>)> {
        let page = self.page?;
        if !facts.is_seen(page) {
            return None;
        }
        let At::Form(here) = &self.at else {
            return None;
        };
        if here.form.page().hire.is_some()
            || !here.models_why.as_ref().is_some_and(ModelsWhy::looks_again)
        {
            return None;
        }
        if self
            .readings
            .iter()
            .any(|its| matches!(its.what, What::Models(_) | What::ModelStatus(..)))
        {
            return None;
        }
        let (computer, harness, _) = here.choices.as_ref()?;
        let computer = facts.computer_with_key(computer)?;
        computer.session?;
        let call = What::Models(harness.clone()).call();
        if computer.offers.of(call.service, call.operation) != Offer::Yes {
            return None;
        }
        Some((here.models_asked_at? + MODELS_PENDING, harness.clone()))
    }

    /// The form hears when the picture of its creature is drawn. One that never is leaves "Hire" off, and the person takes another one.
    fn looks_at_the_picture(&mut self, facts: &Facts, now: Now) -> Orders {
        let At::Form(here) = &mut self.at else {
            return Vec::new();
        };
        let Some(creature) = &here.creature else {
            return Vec::new();
        };
        let is_there = facts.face(&picture_of(creature)).file.is_some();
        if here.has_picture == is_there {
            return Vec::new();
        }
        here.has_picture = is_there;
        let event = Its::Picture {
            fingerprint: creature.fingerprint(),
            is_there,
        };
        self.form_hears(event, facts, now)
    }

    /// The form hears how each hire stands, also those that it hasn't sent itself: it recognizes its own by the words.
    fn looks_at_the_hires(&mut self, facts: &Facts, now: Now) -> Orders {
        let (At::Form(here), Some(hires)) = (&mut self.at, &facts.hires) else {
            return Vec::new();
        };
        // What was pressed in this very moment isn't in the facts yet. They still have the end of the last send, and with that the form
        // would believe that nothing is on its way.
        if (here.told.as_ref()).is_some_and(|told| Arc::ptr_eq(told, hires)) {
            return Vec::new();
        }
        let told = here.told.replace(hires.clone());
        let pressed = std::mem::take(&mut here.pressed);
        let mut orders = Vec::new();
        for its in hires.iter() {
            let is_told = told.as_ref().is_some_and(|told| told.contains(its));
            if is_told && !pressed.iter().any(|key| **key == *its.key) {
                continue;
            }
            let event = Its::Hired {
                key: its.key.to_string(),
                computer: its.computer.clone(),
                facts: its.facts.clone(),
                now: its.now.clone(),
            };
            orders.extend(self.form_hears(event, facts, now));
        }
        if told.is_none() {
            orders.extend(self.form_hears(Its::HiresAreKnown, facts, now));
        }
        orders
    }

    fn opens_a_form(
        &mut self,
        opening: Opening,
        begun_at: Option<FonsoId>,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        let (form, output) = Form::open(opening);
        self.shows_the_form(form, begun_at, output.actions, facts, now)
    }

    /// Every form that opens, also one that Android has kept, hears first what the library offers.
    fn shows_the_form(
        &mut self,
        form: Form,
        begun_at: Option<FonsoId>,
        actions: Vec<Action>,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        self.at = At::Form(Box::new(FormHere::new(form, begun_at)));
        let mut orders = self.does(actions, facts, now);
        let offers = Its::Offers {
            kinds: facts.creatures.clone(),
            usual: facts.new_creature.clone(),
        };
        orders.extend(self.form_hears(offers, facts, now));
        orders
    }

    /// What every form begins with, wherever it comes from.
    fn opening(&mut self, at: Where, facts: &Facts) -> Opening {
        let (kind, version) = facts.new_creature.clone();
        Opening {
            id: self.random.bytes(),
            at,
            creature: Creature {
                kind,
                version,
                seed: self.random.bytes(),
            },
            proposal: None,
        }
    }

    // The places

    fn around(&self, facts: &Facts) -> Around {
        let computer = |its: &Computer| {
            let said = self.said.get(&its.key);
            let here = facts.fonsos.iter().filter(|fonso| fonso.on == Some(its.id));
            ComputerThere {
                key: its.key.clone(),
                name: its.name.clone(),
                machine: its.machine.as_deref().map(str::to_owned),
                answers: answers(its),
                can_hire: offers_hiring(its) == Offer::Yes,
                members: here
                    .filter_map(|its| its.row.as_deref().map(Member::of))
                    .collect(),
                inventory: said.and_then(|said| said.inventory.clone()),
                elsewhere: said.and_then(|said| said.elsewhere.clone()),
            }
        };
        let holder = |its: &phone_feature::Fonso| {
            let computer = facts.computer(its.on?)?;
            Some((its.id.clone(), computer.key.clone()))
        };
        let known = |its: &phone_feature::Fonso| (its.id.clone(), asker(facts, its));
        let leading = facts.fonsos.iter().filter(|its| its.leads);
        let led: BTreeSet<_> = leading
            .filter_map(|its| its.project_id.as_deref().map(str::to_owned))
            .collect();
        Around {
            computers: facts.computers.iter().map(computer).collect(),
            holders: facts.fonsos.iter().filter_map(holder).collect(),
            fonsos: facts.fonsos.iter().map(known).collect(),
            led,
        }
    }

    /// Works out what can be picked, but only when something about it can have changed: with hundreds of projects it's too much for every
    /// letter that is typed.
    fn looks_at_the_places(&mut self, facts: &Arc<Facts>) {
        let is_known = |its: &Arc<Facts>| Arc::ptr_eq(its, facts);
        if self.places_are_of.as_ref().is_some_and(is_known) {
            return;
        }
        self.places = places(&self.around(facts));
        self.places_are_of = Some(facts.clone());
    }

    fn computers_of_places(&self, facts: &Facts) -> Vec<ComputerOfPlaces> {
        let computer = |its: &Computer| {
            let has_said = self.said.get(&its.key);
            let has_said = has_said.is_some_and(|its| its.inventory.is_some());
            ComputerOfPlaces {
                key: its.key.clone(),
                name: its.name.clone(),
                read: match answers(its) {
                    false => ReadNow::Away,
                    // While it's asked once more, what it has said before stands there.
                    true if has_said => ReadNow::Yes,
                    true => self.read_now(&What::Places, its),
                },
                cannot_hire: offers_hiring(its) == Offer::No,
            }
        };
        facts.computers.iter().map(computer).collect()
    }

    /// Reads the places of these computers, and what they know of each other.
    fn reads_places(&mut self, computers: impl IntoIterator<Item = ComputerKey>) -> Orders {
        let mut orders = Vec::new();
        for computer in computers {
            orders.extend(self.wants(What::Places, &computer));
            orders.extend(self.wants(What::Elsewhere, &computer));
        }
        orders
    }

    /// Each new session is a reason to read the places there: the computer may have been away for days.
    fn looks_for_sessions(&mut self, facts: &Facts) -> Orders {
        let is_paired = |key: &ComputerKey| facts.computer_with_key(key).is_some();
        self.said.retain(|key, _| is_paired(key));
        self.sessions.retain(|key, _| is_paired(key));
        self.readings.retain(|its| is_paired(&its.computer));
        if !self.can_pick() {
            return Vec::new();
        }
        let mut new = Vec::new();
        for (computer, session) in
            (facts.computers.iter()).filter_map(|its| Some((its, its.session?)))
        {
            if self.sessions.insert(computer.key.clone(), session) != Some(session) {
                new.push(computer.key.clone());
            }
        }
        self.reads_places(new)
    }

    /// A form is open whose place the person can change.
    fn can_pick(&self) -> bool {
        matches!(&self.at, At::Form(here) if here.form.question().is_none())
    }

    /// The person looks at a list, so each computer that has nothing on its way is asked for the newest.
    fn reads_the_newest(&mut self, facts: &Facts) -> Orders {
        let mut rested = Vec::new();
        for computer in facts.computers.iter() {
            let is_its =
                |its: &&Reading| its.computer == computer.key && matches!(its.what, What::Places);
            let its = self.readings.iter().find(is_its);
            if its.is_none_or(|its| matches!(its.state, State::Rests(..))) {
                rested.push(computer.key.clone());
            }
        }
        self.reads_places(rested)
    }

    /// The place with everything that the form has to know of its computer.
    fn chosen(&self, offer: &OfferedPlace, reports_to: Option<FonsoId>, facts: &Facts) -> Where {
        Where::Here(Box::new(Chosen {
            computer: offer.computer.clone(),
            computer_name: offer.computer_name.clone(),
            place: offer.place.clone(),
            reports_to,
            taken_names: taken_names(facts),
            runners: runners(),
        }))
    }

    /// Everything that can be picked in the place of this one, each on another computer.
    fn offers_of(&self, place: &Place) -> &[OfferedPlace] {
        let its = match &place.kind {
            PlaceKind::Project { id, .. } => self.places.project(id).map(|its| &its.offers),
            PlaceKind::Workspace { id, .. } => self.places.workspace(id).map(|its| &its.offers),
            PlaceKind::New { .. } => None,
        };
        its.map(Vec::as_slice).unwrap_or_default()
    }

    /// The workspace that the form has now. It can come back from Android or out of a proposal without one, and the computers know it.
    fn workspace_now(&self) -> Option<InWorkspace> {
        let At::Form(here) = &self.at else {
            return None;
        };
        match here.form.at() {
            Where::Nowhere => None,
            Where::Workspace(its) => Some(its.clone()),
            Where::Here(chosen)
                if matches!(
                    chosen.place.kind,
                    PlaceKind::New {
                        workspace: NewWorkspace::Missing | NewWorkspace::Named(_),
                        ..
                    }
                ) =>
            {
                None
            }
            Where::Here(chosen) => Some(match &chosen.place.workspace {
                InWorkspace::Unknown => (self.offers_of(&chosen.place).first())
                    .map(|offer| offer.place.workspace.clone())
                    .unwrap_or_default(),
                known => known.clone(),
            }),
        }
    }

    /// The person has picked something. Everything they can pick was in what the computers have said, so what isn't there any more does
    /// nothing, and the list shows it.
    fn picks(&mut self, to: Option<Where>, facts: &Facts, now: Now) -> Orders {
        if !self.can_choose_place() {
            return Vec::new();
        }
        let (At::Form(here), Some(to)) = (&mut self.at, to) else {
            return Vec::new();
        };
        here.begun_at = None;
        here.unpicked = false;
        self.form_hears(Its::Place(to), facts, now)
    }

    fn picks_a_workspace(&self, id: Option<&str>, facts: &Facts) -> Option<Where> {
        let to = match id {
            None => InWorkspace::Nowhere,
            Some(id) => {
                let its = self.places.workspace(id)?;
                InWorkspace::In {
                    id: its.id.clone(),
                    name: its.name.clone(),
                }
            }
        };
        let At::Form(here) = &self.at else {
            return None;
        };
        // It's the one of the chosen project already. For the head of a workspace it's another choice: a project there.
        let is_there = matches!(here.form.at(), Where::Here(chosen) if !chosen.place.is_workspace())
            && self.workspace_now().is_some_and(|its| its.is(&to));
        if !is_there
            && let Some((project, _)) = self.new_place()
            && let InWorkspace::In { id, name } = &to
            && let Some(draft) = self.chooses_new(
                project.clone(),
                NewWorkspace::There {
                    id: id.clone(),
                    name: name.clone(),
                },
                facts,
            )
        {
            return Some(draft);
        }
        (!is_there).then_some(Where::Workspace(to))
    }

    fn picks_a_computer(&self, computer: &ComputerKey, facts: &Facts) -> Option<Where> {
        let At::Form(here) = &self.at else {
            return None;
        };
        let place = here.form.page().place.as_ref()?;
        if let PlaceKind::New { project, workspace } = &place.kind {
            let listed = self.register_computers(facts, workspace);
            let computer = listed.into_iter().find(|its| its.key == *computer)?;
            return Some(self.new_at(project.clone(), workspace.clone(), computer, facts));
        }
        let mut offers = self.offers_of(place).iter();
        let offer = offers.find(|offer| offer.computer == *computer)?;
        let reports_to = here.form.page().reports_to.as_ref();
        let reports_to = reports_to.and_then(|its| its.now.clone());
        let is_there = |id: &FonsoId| heads_of(&offer.place).iter().any(|head| head.fonso == *id);
        Some(self.chosen(offer, reports_to.filter(is_there), facts))
    }

    /// Chooses the place at which the person has begun, as soon as it's known.
    fn begins_there(&mut self, facts: &Facts, now: Now) -> Orders {
        let At::Form(here) = &self.at else {
            return Vec::new();
        };
        let Some(fonso) = here.begun_at.as_ref().and_then(|id| facts.fonso(id)) else {
            return Vec::new();
        };
        let member = fonso.row.as_deref().map(Member::of);
        let leads = member.as_ref().and_then(|its| its.leads.clone());
        let project = (member.and_then(|its| its.project))
            .or_else(|| fonso.project_id.as_deref().map(str::to_owned));
        let home = fonso.on.and_then(|on| facts.computer(on));
        let to = match (&leads, &project) {
            (Some(workspace), _) => {
                let its = self.places.workspace(workspace);
                let mut offers = its.iter().flat_map(|its| &its.offers);
                // Its own computer first, because there it can be the one that the new head reports to.
                let at_home =
                    |offer: &&OfferedPlace| home.is_some_and(|it| it.key == offer.computer);
                let offer = offers.clone().find(at_home).or_else(|| offers.next());
                offer.map(|offer| {
                    let is_there = heads_of(&offer.place).iter().any(|it| it.fonso == fonso.id);
                    self.chosen(offer, is_there.then(|| fonso.id.clone()), facts)
                })
            }
            (None, Some(project)) => (self.places.project(project))
                .and_then(|its| its.offers.first())
                .map(|offer| self.chosen(offer, None, facts)),
            (None, None) => None,
        };
        if to.is_some() {
            return self.picks(to, facts, now);
        }
        let is_read = |its: &ComputerOfPlaces| its.read != ReadNow::NotYet;
        if self.computers_of_places(facts).iter().all(is_read) {
            // Nobody can be hired there. The workspace is still the right one to begin with.
            if let Some(workspace) = leads.as_ref().and_then(|id| self.places.workspace(id))
                && let Some(to) = self.chooses_new(
                    NewProject::LikeTheFonso,
                    NewWorkspace::There {
                        id: workspace.id.clone(),
                        name: workspace.name.clone(),
                    },
                    facts,
                )
            {
                return self.picks(Some(to), facts, now);
            }
            let to = leads.and_then(|id| self.picks_a_workspace(Some(&id), facts));
            if to.is_some() {
                return self.picks(to, facts, now);
            }
        }
        Vec::new()
    }

    /// The names, the workspace and the folder of the chosen place can be newer ones than at the moment when it was picked. **Who leads the
    /// project isn't renewed:** the person has picked it under that head, or without one, and after a crash the same form has to say the same
    /// again.
    fn renews_the_place(&mut self, facts: &Facts, now: Now) -> Orders {
        let At::Form(here) = &self.at else {
            return Vec::new();
        };
        let Where::Here(chosen) = here.form.at() else {
            return Vec::new();
        };
        if here.form.question().is_some() || here.form.page().hire.is_some() {
            return Vec::new();
        }
        let mut offers = self.offers_of(&chosen.place).iter();
        let offer = offers.find(|offer| offer.computer == chosen.computer);
        let same = offer.filter(|offer| offer.place != chosen.place && is_same(offer, chosen));
        let Some(offer) = same else {
            return Vec::new();
        };
        let to = Where::Here(Box::new(Chosen {
            place: offer.place.clone(),
            ..(**chosen).clone()
        }));
        self.form_hears(Its::Place(to), facts, now)
    }

    fn place_rows(&self, facts: &Facts) -> PlaceRows {
        let At::Form(here) = &self.at else {
            return PlaceRows {
                can_change: false,
                workspace: None,
                shows_computer: false,
                computers: Vec::new(),
                new_project: None,
                new_workspace: None,
                register: None,
                project_note: None,
            };
        };
        let place = here.form.page().place.as_ref();
        let now = here.form.computer();
        let offers = place.map(|place| self.offers_of(place)).unwrap_or_default();
        let computers = if let Some((_, workspace)) = self.new_place() {
            self.register_computers(facts, workspace)
                .into_iter()
                .map(|its| ComputerToPick {
                    key: its.key.clone(),
                    name: its.name.clone(),
                    is_chosen: Some(&its.key) == now,
                })
                .collect()
        } else {
            offers
                .iter()
                .map(|offer| ComputerToPick {
                    key: offer.computer.clone(),
                    name: offer.computer_name.clone(),
                    is_chosen: Some(&offer.computer) == now,
                })
                .collect()
        };
        let language = facts.language;
        let new_project = self.new_place().and_then(|(project, _)| match project {
            NewProject::Named(name) => new_fonso::Spot::NewProject {
                name: name.to_string(),
                folder: None,
            }
            .crumb(language),
            NewProject::LikeTheFonso => None,
        });
        let new_workspace = self.new_place().and_then(|(_, workspace)| match workspace {
            NewWorkspace::Named(name) => Some(
                Space::New {
                    name: name.to_string(),
                }
                .crumb(language),
            ),
            _ => None,
        });
        let project_note = matches!(self.new_place(), Some((NewProject::LikeTheFonso, _)))
            && now
                .and_then(|key| facts.computer_with_key(key))
                .is_some_and(register::offers_register);
        PlaceRows {
            can_change: self.can_choose_place(),
            workspace: self.workspace_now(),
            shows_computer: facts.computers.len() > 1 && place.is_some(),
            computers,
            new_project,
            new_workspace,
            register: self.register_words(facts),
            project_note: project_note
                .then(|| new_fonso::own_project(here.form.page().name.text.as_str(), language)),
        }
    }

    /// The open list, in the words and the order of [`new_fonso`].
    fn picker_page(&self, facts: &Facts) -> Option<PickerPage> {
        let At::Form(here) = &self.at else {
            return None;
        };
        let (picker, typed) = here.picker.clone()?;
        let computers = self.computers_of_places(facts);
        let can_make_workspace = !self
            .register_computers(facts, &NewWorkspace::Missing)
            .is_empty();
        let lists = self.lists(&computers, can_make_workspace);
        let now = self.workspace_now();
        let is_new_workspace = matches!(self.new_place(), Some((_, NewWorkspace::Named(_))));
        let chosen = match (&now, self.new_place()) {
            (_, Some((_, NewWorkspace::Named(name)))) => Some(Space::New {
                name: name.to_string(),
            }),
            (Some(InWorkspace::In { id, name }), _) => Some(Space::Listed {
                id: id.clone(),
                name: name.to_string(),
            }),
            (Some(InWorkspace::Nowhere), _) => Some(Space::Unassigned),
            (Some(InWorkspace::Unknown) | None, _) => None,
        };
        let its_id = match &now {
            Some(InWorkspace::In { id, .. }) => Some(Arc::<str>::from(id.as_str())),
            _ => None,
        };
        let its = its_id.as_ref().and_then(|id| self.places.workspace(id));
        let can_make_project = match picker {
            Picker::Workspace => can_make_workspace,
            Picker::Project => !self
                .register_computers(
                    facts,
                    &self
                        .workspace_for_register()
                        .unwrap_or(NewWorkspace::Missing),
                )
                .is_empty(),
        };
        let abilities = Abilities {
            workspace_head: its.is_some_and(|its| !its.offers.is_empty()),
            can_make_project,
            can_make_workspace,
            without_project: can_make_project,
            ..Abilities::default()
        };
        let step = match picker {
            Picker::Project if is_new_workspace => Step::Project(chosen.clone()?),
            Picker::Project => Step::AnyProject { chosen },
            Picker::Workspace => Step::AnyWorkspace { chosen },
        };
        let place = here.form.page().place.as_ref();
        let is_head = place.is_some_and(Place::is_workspace);
        let mut names: BTreeMap<String, usize> = BTreeMap::new();
        for its in self.places.projects.iter().filter_map(ProjectToPick::first) {
            *names.entry(its.name.to_lowercase()).or_default() += 1;
        }
        let row = |row: new_fonso::Row| {
            let (picks, is_chosen, head) = match row.pick {
                Pick::Project { id, .. } if !is_new_workspace => {
                    let is_it = |place: &Place| matches!(&place.kind, PlaceKind::Project { id: one, .. } if *one == id);
                    let is_chosen = place.is_some_and(is_it);
                    let its = self.places.project(&id).and_then(|its| its.first());
                    let head = its.and_then(|its| heads_of(its).first());
                    let head = head.map(|head| head.fonso.clone());
                    let picks = Picks::Project { id: id.into() };
                    (picks, is_chosen, head)
                }
                Pick::Space(Space::Listed { id, .. }) => {
                    let is_it = !is_head && its_id.as_deref() == Some(id.as_str());
                    let picks = Picks::Workspace {
                        id: Some(id.into()),
                    };
                    (picks, is_it, None)
                }
                Pick::Space(Space::Unassigned) => {
                    let is_it = now == Some(InWorkspace::Nowhere);
                    (Picks::Workspace { id: None }, is_it, None)
                }
                Pick::WorkspaceHead => (
                    Picks::WorkspaceHead {
                        id: its_id.clone()?,
                    },
                    is_head,
                    None,
                ),
                Pick::Space(Space::New { name }) => {
                    let is_it = matches!(self.new_place(), Some((_, NewWorkspace::Named(one))) if **one == name);
                    (
                        Picks::Make(PlaceToMake::Workspace(name.into())),
                        is_it,
                        None,
                    )
                }
                Pick::NameWorkspace | Pick::NameProject => (Picks::Name, false, None),
                Pick::WithoutFolder { name } => {
                    let is_it = matches!(self.new_place(), Some((NewProject::Named(one), _)) if **one == name);
                    (Picks::Make(PlaceToMake::Project(name.into())), is_it, None)
                }
                Pick::NoProject(_) => (
                    Picks::Make(PlaceToMake::LikeTheFonso),
                    matches!(self.new_place(), Some((NewProject::LikeTheFonso, _))),
                    None,
                ),
                Pick::Project { .. } | Pick::FromFolder | Pick::AnotherComputer => return None,
            };
            let is_twin = |name: &str| names.get(name).is_some_and(|times| *times > 1);
            Some(PickerRow {
                shows_detail: !matches!(picks, Picks::Name)
                    && (picker == Picker::Workspace
                        || !typed.trim().is_empty()
                        || is_twin(&sentences::text(&row.title).to_lowercase())),
                title: row.title,
                detail: row.detail,
                is_chosen,
                picks,
                head,
            })
        };
        let mut sections = rows(&lists, abilities, &step, &typed, facts.language);
        if typed.trim().is_empty() {
            sections.sort_by_key(|section| section.kind != new_fonso::SectionKind::New);
        }
        let above = above(&lists, abilities, &step, facts.language);
        Some(PickerPage {
            picker,
            typed: typed.clone(),
            hint: above.search,
            line: above.line,
            sections: sections
                .into_iter()
                .map(|section| PickerSection {
                    title: section
                        .title
                        .filter(|_| section.kind != new_fonso::SectionKind::New),
                    rows: section.rows.into_iter().filter_map(row).collect(),
                })
                .filter(|section| !section.rows.is_empty())
                .collect(),
            computers,
        })
    }

    /// What is known, as [`new_fonso`] takes it. A computer that says nothing has a line of its own below the list, so the list only counts as
    /// read or unread when nobody has said anything.
    fn lists(&self, computers: &[ComputerOfPlaces], can_make_workspace: bool) -> Lists {
        let asked = || computers.iter().filter(|its| !its.cannot_hire);
        let is_reading = asked().any(|its| its.read == ReadNow::NotYet);
        let has_failed = asked().any(|its| its.read == ReadNow::NotRead);
        let is_empty = self.places == Places::default();
        fn list<T>(its: Vec<T>, is_empty: bool, is_reading: bool, has_failed: bool) -> List<T> {
            match (is_empty, is_reading, has_failed) {
                (true, true, _) => List::Reading,
                (true, false, true) => List::Unread,
                _ => List::Read(its),
            }
        }
        let mut counts: BTreeMap<Option<String>, u64> = BTreeMap::new();
        let mut projects = Vec::new();
        for its in &self.places.projects {
            let Some(place) = its.first() else { continue };
            let workspace = match &place.workspace {
                InWorkspace::In { id, .. } => Some(id.clone()),
                InWorkspace::Nowhere => None,
                // `None` would say that it belongs to none. No workspace has an empty name for an id, so this one is just not known.
                InWorkspace::Unknown => Some("?".to_owned()),
            };
            *counts.entry(workspace.clone()).or_default() += 1;
            projects.push(Project {
                id: its.id.clone(),
                workspace,
                name: place.name.to_string(),
                head: match heads_of(place).first() {
                    Some(head) => Head::Named(head.name.as_deref().unwrap_or_default().to_owned()),
                    None => Head::None,
                },
            });
        }
        // What tells two workspaces with the same name apart: who works there, or what is in there when nobody does.
        let known_by = |id: &str| {
            let here = || {
                projects
                    .iter()
                    .filter(|one| one.workspace.as_deref() == Some(id))
            };
            let heads: Vec<String> = here()
                .filter_map(|one| match &one.head {
                    Head::Named(name) if !name.is_empty() => Some(name.clone()),
                    _ => None,
                })
                .collect();
            if heads.is_empty() {
                here().map(|one| one.name.clone()).collect()
            } else {
                heads
            }
        };
        // While a computer is still read, there can be more of them.
        let count = |id: Option<String>| {
            (!is_reading).then(|| counts.get(&id).copied().unwrap_or_default())
        };
        let listed = self.places.workspaces.iter().map(|its| Workspace {
            id: Some(its.id.clone()),
            name: its.name.to_string(),
            projects: count(Some(its.id.clone())),
            fonsos: None,
            known_by: known_by(&its.id),
        });
        let unassigned = Workspace {
            id: None,
            name: String::new(),
            projects: count(None),
            fonsos: None,
            known_by: Vec::new(),
        };
        let show_unassigned = !can_make_workspace
            || (!self.places.workspaces.is_empty()
                && counts.get(&None).is_some_and(|count| *count > 0));
        let workspaces = listed
            .chain(show_unassigned.then_some(unassigned))
            .collect();
        Lists {
            workspaces: list(workspaces, is_empty, is_reading, has_failed),
            projects: list(projects, is_empty, is_reading, has_failed),
            computers: Vec::new(),
        }
    }

    // The proposal

    /// The names behind the ids of a hire, out of what is known just now.
    fn names(&self, facts: &Facts) -> Names {
        let fonsos = facts.fonsos.iter().map(|its| Listed {
            asker: asker(facts, its),
            project_id: its.project_id.as_deref(),
            project: its.project.as_ref(),
            leads: its.leads,
            row: its.row.as_deref(),
        });
        let said = self.said.values();
        let inventories = said.filter_map(|said| said.inventory.as_ref());
        Names::gather(fonsos, inventories, &self.names.known)
    }

    /// Why the form of the proposal doesn't open, or what it opens with.
    fn proposed(&self, facts: &Facts) -> Result<(QuestionId, Proposal, Place), ProposalNow> {
        let not_yet = Err(ProposalNow::Reading(ReadNow::NotYet));
        let At::Question {
            computer,
            question,
            proposal,
        } = &self.at
        else {
            return not_yet;
        };
        let Some(there) = facts.computer_with_key(computer) else {
            return not_yet;
        };
        let Some(proposal) = proposal else {
            let how = self.read_now(&What::Question(question.clone()), there);
            return Err(ProposalNow::Reading(how));
        };
        let Some(proposal) = proposal else {
            return Err(ProposalNow::NotAHire);
        };
        let names = self.names(facts);
        let page = proposal.page(&names);
        let Proposed::Hire(hire) = page.proposed else {
            return Err(ProposalNow::NotAHire);
        };
        if let Some(ended) = page.ended {
            return Err(ProposalNow::Over(ended));
        }
        let place = Place::of_proposal(proposal, &names);
        match (hire.can_hire, place) {
            (Ok(()), Some(place)) => Ok((question.clone(), proposal.clone(), place)),
            // Perhaps only a name is missing, and the list of places brings it.
            (Err(CannotHire::NotAllShown) | Ok(()), _) => {
                Err(match self.read_now(&What::Places, there) {
                    ReadNow::Yes => ProposalNow::Cannot(CannotHire::NotAllShown),
                    how => ProposalNow::Reading(how),
                })
            }
            (Err(why), _) => Err(ProposalNow::Cannot(why)),
        }
    }

    fn opens_the_proposal(&mut self, facts: &Facts, now: Now) -> Orders {
        let At::Question { computer, .. } = &self.at else {
            return Vec::new();
        };
        let there = facts.computer_with_key(computer);
        let Some((there, (question, proposal, place))) = there.zip(self.proposed(facts).ok())
        else {
            return Vec::new();
        };
        let at = Where::Here(Box::new(Chosen {
            computer: there.key.clone(),
            computer_name: there.name.clone(),
            place,
            reports_to: None,
            taken_names: taken_names(facts),
            runners: runners(),
        }));
        let opening = Opening {
            proposal: Some((question, proposal)),
            ..self.opening(at, facts)
        };
        let mut orders = self.drops_all_readings();
        orders.extend(self.opens_a_form(opening, None, facts, now));
        orders
    }

    // The page

    fn opens(&mut self, open: OpenHiring, facts: &Facts, now: Now) -> Orders {
        match open {
            OpenHiring::New(begun_at) => {
                let opening = self.opening(Where::Nowhere, facts);
                let orders = self.opens_a_form(opening, begun_at, facts, now);
                if let At::Form(here) = &mut self.at {
                    here.unpicked = true;
                }
                orders
            }
            OpenHiring::ChangeFirst { computer, question } => {
                self.at = At::Question {
                    computer: computer.clone(),
                    question: question.clone(),
                    proposal: None,
                };
                let mut orders = self.wants(What::Question(question), &computer);
                orders.extend(self.wants(What::Places, &computer));
                orders
            }
            OpenHiring::Again { saved } => {
                let Some((form, output)) = Form::restore(&saved) else {
                    // It's of another version of the app, and the person begins anew.
                    return self.opens(OpenHiring::New(None), facts, now);
                };
                // Its long parts weren't kept. The form takes them only if it lacks them.
                let question = form.question().cloned().zip(form.computer().cloned());
                let mut orders = self.shows_the_form(form, None, output.actions, facts, now);
                if let Some((question, computer)) = question {
                    orders.extend(self.wants(What::Question(question), &computer));
                }
                orders
            }
        }
    }

    /// Nobody can hire at a computer that isn't paired any more, and a page about it has nothing left to say.
    fn is_over(&self, facts: &Facts) -> bool {
        let computer = match &self.at {
            At::Question { computer, .. } => Some(computer),
            At::Form(here) => here.form.computer(),
            At::Nowhere => None,
        };
        computer.is_some_and(|its| facts.computer_with_key(its).is_none())
    }

    fn is_left(&mut self) -> Orders {
        let register = self.withdraws_register();
        self.page = None;
        self.models_wake = None;
        self.at = At::Nowhere;
        self.sessions.clear();
        self.said.clear();
        (self.places, self.places_are_of) = (Places::default(), None);
        self.names.lets_go();
        let mut orders = self.drops_all_readings();
        orders.extend(register);
        orders.extend(self.numbers.take_its(&Ordered::Names).map(Order::Forget));
        self.since.clear();
        orders
    }

    /// Everything that follows from the facts and from what has just happened.
    fn looks_around(&mut self, facts: &Arc<Facts>, now: Now) -> Orders {
        if self.page.is_none() {
            return Vec::new();
        }
        let mut orders = self.looks_for_sessions(facts);
        let comes_to_front = facts.in_front && !self.was_in_front;
        let has_a_list = matches!(&self.at, At::Form(here) if here.picker.is_some());
        if comes_to_front && has_a_list {
            orders.extend(self.reads_the_newest(facts));
        }
        self.was_in_front = facts.in_front;
        self.looks_at_the_places(facts);
        orders.extend(self.opens_the_proposal(facts, now));
        orders.extend(self.begins_there(facts, now));
        orders.extend(self.defaults_to_a_new_project(facts, now));
        orders.extend(self.renews_the_place(facts, now));
        orders.extend(self.looks_at_the_picture(facts, now));
        orders.extend(self.looks_at_the_hires(facts, now));
        orders
    }

    fn hire_pages(&self, facts: &Facts, names: &Names) -> Vec<HireOf> {
        let hires = facts.hires.iter().flat_map(|its| its.iter());
        let page = |its: &OpenHire| {
            Some(HireOf {
                key: its.key.clone(),
                on: facts.computer_with_key(&its.computer)?.name.clone(),
                page: HirePage::of(&its.facts, &its.now, names),
            })
        };
        hires.filter_map(page).collect()
    }

    /// One of the hires that have a row on the form.
    fn hire(&self, key: &str, facts: &Facts) -> Option<HireOf> {
        let hires = self.hire_pages(facts, &self.names(facts));
        hires.into_iter().find(|its| *its.key == *key)
    }

    /// The pictures and the page go behind everything else, and only when they are others.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some(number) = self.page else {
            return orders;
        };
        let names = self.names(facts);
        let hires = self.hire_pages(facts, &names);
        let mut portraits = Vec::new();
        let mut speech = Vec::new();
        let mut fonsos: Vec<FonsoId> = Vec::new();
        let at = match &self.at {
            At::Nowhere => return orders,
            At::Question { .. } => {
                let why = self.proposed(facts).err();
                HiringAt::Proposal(why.unwrap_or(ProposalNow::Reading(ReadNow::NotYet)))
            }
            At::Form(here) => {
                portraits.extend(here.creature.as_ref().map(picture_of));
                let mut form = here.form.page().clone();
                if !form.is_proposed {
                    // A proposal's folder stands there whole, because the person allows it.
                    for folder in &mut form.folders {
                        *folder = alfonso_chat::rows::tools::home(folder).into();
                    }
                }
                if let Some(ModelsWhy::Program(line)) = &mut form.models_empty {
                    line.explanation = self.installations.explains(line, facts);
                }
                if facts.hires.is_none() && form.can.is_ok() {
                    // Also a new form has to wait: a hire with the same words can have been sent before the app was started.
                    form.can = Err(NotYet::Checking);
                }
                if form.can.is_ok() && !self.can_send_register(facts) {
                    form.can = Err(NotYet::PlaceMissing);
                }
                for head in askers_in(&mut form) {
                    head.face = facts.face(&row(&head.fonso));
                    fonsos.push(head.fonso.clone());
                }
                let picker = self.picker_page(facts).map(Arc::new);
                for section in picker.iter().flat_map(|its| &its.sections) {
                    fonsos.extend(section.rows.iter().filter_map(|row| row.head.clone()));
                }
                let computer = here.form.computer().cloned();
                let purpose_form = here.form.id();
                if !here.form.purpose_is_done() {
                    let speaker = computer
                        .as_ref()
                        .filter(|_| {
                            form.hire.is_none()
                                && self.can_edit_place()
                                && !here.form.purpose_is_too_long()
                        })
                        .and_then(|key| {
                            let computer = facts.computer_with_key(key)?;
                            let fonso = here.form.dictation_head().or_else(|| {
                                facts
                                    .fonsos
                                    .iter()
                                    .find(|its| its.on == Some(computer.id))
                                    .map(|its| &its.id)
                            })?;
                            Some((key.clone(), fonso.clone()))
                        });
                    speech.push(SpokenField {
                        name: PURPOSE.into(),
                        form: purpose_form.clone(),
                        speaker,
                        edition: form.purpose.number,
                    });
                }
                let harness = here.choices.as_ref().map(|(_, harness, _)| harness.clone());
                let models = self
                    .readings
                    .iter()
                    .find(|its| {
                        Some(&its.computer) == computer.as_ref()
                            && matches!(its.what, What::ModelStatus(..))
                    })
                    .map_or_else(
                        || What::Models(harness.unwrap_or_default()),
                        |its| its.what.clone(),
                    );
                let there = computer.as_ref().map(|its| facts.computer_with_key(its));
                let creature = (portraits.first())
                    .map(|its| facts.face(its))
                    .unwrap_or_default();
                let mut looks = None;
                if let Some(chosen) = &here.creature
                    && here.picks_look
                    && here.form.can_change_its_look()
                {
                    let (page, more) = looks_page(&here.form, chosen, facts);
                    portraits.extend(more);
                    looks = Some(Box::new(page));
                }
                HiringAt::Form {
                    form: Arc::new(form),
                    purpose_form,
                    place: Box::new(self.place_rows(facts)),
                    picker,
                    creature,
                    looks,
                    models: match there {
                        // Without a place nobody is asked for models, and so none are missing.
                        None => ReadNow::Yes,
                        Some(None) => ReadNow::Away,
                        Some(Some(there)) => self.read_now(&models, there),
                    },
                    models_trouble: (here.models_reasons.as_ref().zip(computer.as_ref()))
                        .and_then(|(reasons, its)| models::trouble(facts, its, reasons)),
                    computer,
                    saved: here.form.save(),
                }
            }
        };
        if self.speech != speech {
            self.speech.clone_from(&speech);
            orders.push(Order::Dictates(number, speech));
        }
        let (shown, on) = match &at {
            HiringAt::Form { form, computer, .. } => (form.hire.as_ref(), computer.as_ref()),
            HiringAt::Proposal(_) => (None, None),
        };
        let why = shown.and_then(|page| match &page.said {
            Some(Said::Reason(why)) => why.unknown(),
            _ => None,
        });
        let refused = on.zip(why).and_then(|(computer, reasons)| {
            causes::say(facts, computer, PREFRONTAL, Wanted::Change, reasons).map(Box::new)
        });
        for page in hires.iter().map(|its| &its.page).chain(shown) {
            fonsos.extend(page.head.iter().map(|head| FonsoId::from(&*head.id)));
            fonsos.extend(page.offers.open.clone());
        }
        let (rows, faces) = faces_of(fonsos, facts);
        portraits.extend(rows);
        if self.portraits != portraits {
            self.portraits.clone_from(&portraits);
            orders.push(Order::Portraits(number, portraits));
        }
        let page = HiringPage {
            refused,
            at,
            hires: hires.into(),
            faces: faces.into(),
        };
        if self.shown.as_ref() != Some(&page) {
            orders.push(Order::Shows(number, page.clone()));
            self.shown = Some(page);
        }
        orders
    }

    fn input(&mut self, did: OnHiring, facts: &Facts, now: Now) -> Orders {
        let its = match did {
            OnHiring::Look(picker) => {
                if !self.can_choose_place() && picker.is_some() {
                    return Vec::new();
                }
                if let At::Form(here) = &mut self.at {
                    here.picker = picker.map(|picker| (picker, "".into()));
                }
                return match picker {
                    Some(_) => self.reads_the_newest(facts),
                    None => Vec::new(),
                };
            }
            OnHiring::Search { text } => {
                if let At::Form(here) = &mut self.at
                    && let Some((_, typed)) = &mut here.picker
                {
                    *typed = text;
                }
                return Vec::new();
            }
            OnHiring::Project { id } => {
                if matches!(self.new_place(), Some((_, NewWorkspace::Named(_)))) {
                    return Vec::new();
                }
                let its = self.places.project(&id).and_then(|its| its.offers.first());
                let to = its.map(|offer| self.chosen(offer, None, facts));
                return self.picks(to, facts, now);
            }
            OnHiring::Workspace { id } => {
                let to = self.picks_a_workspace(id.as_deref(), facts);
                return self.picks(to, facts, now);
            }
            OnHiring::Make(choice) => return self.picks_something_new(choice, facts, now),
            OnHiring::WorkspaceHead { id } => {
                let its = self
                    .places
                    .workspace(&id)
                    .and_then(|its| its.offers.first());
                let to = its.map(|offer| self.chosen(offer, None, facts));
                return self.picks(to, facts, now);
            }
            OnHiring::Computer { key } => {
                let to = self.picks_a_computer(&key, facts);
                return self.picks(to, facts, now);
            }
            OnHiring::Typed {
                field,
                number,
                text,
            } => Its::Typed {
                field,
                number,
                text,
            },
            OnHiring::Persona { id } => Its::Persona(id.to_string()),
            OnHiring::ProposedPersona => Its::ProposedPersona,
            OnHiring::ReportsTo(head) => Its::ReportsTo(head),
            OnHiring::Runner { id: harness } => Its::Runner(harness),
            OnHiring::Model { provider, model } => Its::Model { provider, model },
            OnHiring::Another => Its::Another(self.random.bytes()),
            OnHiring::Looks { open } => {
                if let At::Form(here) = &mut self.at {
                    here.picks_look = open && here.form.can_change_its_look();
                }
                return Vec::new();
            }
            OnHiring::Kind { kind } => Its::Kind(kind),
            OnHiring::Hire { .. } if facts.hires.is_none() || !self.can_send_register(facts) => {
                return Vec::new();
            }
            OnHiring::Hire { page } => Its::Hire { page },
            OnHiring::TryAgain if self.can_send_register(facts) => Its::TryAgain,
            OnHiring::TryAgain => return Vec::new(),
            OnHiring::Back => Its::Back,
            OnHiring::Seen => Its::Seen,
            OnHiring::TryAgainOf { key } => {
                let its = self.hire(&key, facts);
                let can = its.is_some_and(|its| its.page.offers.try_again);
                let again = can.then(|| Order::HireAgain(key.to_string()));
                return again.into_iter().collect();
            }
            OnHiring::SeenOf { key } => {
                let is_over = self.hire(&key, facts).is_some_and(|its| its.page.rests);
                let seen = is_over.then(|| Order::HireSeen(key.to_string()));
                return seen.into_iter().collect();
            }
        };
        self.form_hears(its, facts, now)
    }
}

/// The names of all workspaces, because nobody says in which one a Fonso stands. A number too many does no harm.
fn taken_names(facts: &Facts) -> Vec<Arc<str>> {
    let all = facts.fonsos.iter();
    all.filter_map(|its| its.name.clone()).collect()
}

fn heads_of(place: &Place) -> &[Asker] {
    match &place.kind {
        PlaceKind::Project { head, .. } => head.as_slice(),
        PlaceKind::Workspace { heads, .. } => heads,
        PlaceKind::New { .. } => &[],
    }
}

/// Whether the person has picked just this place: under the same head, if it's a project.
fn is_same(offer: &OfferedPlace, chosen: &Chosen) -> bool {
    let head = |place: &Place| heads_of(place).first().map(|head| head.fonso.clone());
    offer.place.is_workspace() || head(&offer.place) == head(&chosen.place)
}

/// The Fonsos on the form. They were put into it when it was opened, and their pictures can be others by now.
fn askers_in(form: &mut FormPage) -> impl Iterator<Item = &mut Asker> {
    let place = match form.place.as_mut().map(|place| &mut place.kind) {
        Some(PlaceKind::Project { head, .. }) => head.as_mut_slice(),
        Some(PlaceKind::Workspace { heads, .. }) => &mut heads[..],
        Some(PlaceKind::New { .. }) | None => &mut [],
    };
    let heads = form.reports_to.iter_mut().flat_map(|its| &mut its.heads);
    place.iter_mut().chain(heads)
}

impl Feature for Hiring {
    const NAME: &'static str = "hiring";
    // The core sends the hires itself, see the head of this file.
    const CHANGES: &'static [(&'static str, &'static str)] =
        &[(RegisterRequest::SERVICE, RegisterRequest::OPERATION)];
    // An old list of projects would lead to computers that are away, and the form is kept by Android.
    const KEEPS: usize = 0;
    type Open = OpenHiring;
    type Input = OnHiring;
    type Page = HiringPage;

    /// `random` is for the id of each form, out of which the keys of its hires are made, and for the creatures.
    fn new(random: Random) -> Self {
        Self {
            random,
            numbers: Numbers::default(),
            page: None,
            at: At::Nowhere,
            readings: Vec::new(),
            since: BTreeMap::new(),
            patience: BTreeMap::new(),
            said: BTreeMap::new(),
            places: Places::default(),
            places_are_of: None,
            sessions: BTreeMap::new(),
            was_in_front: false,
            names: models::Names::default(),
            installations: models::Installations::default(),
            portraits: Vec::new(),
            speech: Vec::new(),
            shown: None,
            models_wake: None,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenHiring, OnHiring>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        // The facts can be newer than the last word about them, so they come before everything else.
        let mut orders = self.looks_around(facts, now);
        if let At::Form(here) = &mut self.at {
            here.form
                .waits_for_purpose(facts.speaking(&here.form.id(), PURPOSE));
        }
        match event {
            Event::Opened(number, open) => {
                orders.extend(self.withdraws_register());
                self.page = Some(number);
                (self.shown, self.portraits) = (None, Vec::new());
                self.speech.clear();
                self.was_in_front = facts.in_front;
                orders.extend(self.opens(open, facts, now));
            }
            Event::Closed(number) if self.page == Some(number) => orders.extend(self.is_left()),
            Event::Closed(_) => {}
            Event::Input(_, did) => orders.extend(self.input(did, facts, now)),
            Event::Said(page, name, said) => {
                if self.page == Some(page)
                    && name == PURPOSE
                    && let At::Form(here) = &mut self.at
                {
                    here.form
                        .spoken_purpose(said.recording, &said.words, said.cursor);
                }
            }
            Event::Answered(number, result) => {
                orders.extend(self.answered(number, result, facts, now));
            }
            Event::Tapped(number, end) => {
                orders.extend(self.heard_register(number, end, facts, now))
            }
            Event::Wakes => self.names.looks_at_the_time(now.steady),
            // What the person types here is no secret, and the core has every hire that was pressed.
            Event::Facts
            | Event::Locked
            | Event::WatchStands(_)
            | Event::Frame(..)
            | Event::WatchEnded(..)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Found(..)
            | Event::Fetched(..) => {}
        }
        if let Some(number) = self.page
            && self.is_over(facts)
        {
            orders.extend(self.is_left());
            orders.push(Order::Ends(number, None));
            return orders;
        }
        orders.extend(self.looks_around(facts, now));
        let due = self
            .pending_models_at(facts)
            .filter(|(at, _)| *at <= now.steady);
        if let (Some((_, harness)), At::Form(here)) = (due, &self.at)
            && let Some(computer) = here.form.computer().cloned()
        {
            orders.extend(self.wants(What::Models(harness), &computer));
        }
        orders.extend(self.asks(facts, now));
        self.models_wake = self
            .pending_models_at(facts)
            .map(|(at, _)| at)
            .filter(|at| *at > now.steady);
        orders.extend(self.asks_for_names(facts, now));
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        let rests = self.readings.iter().filter_map(|its| match its.state {
            State::Rests(_, until) => Some(until),
            State::Due | State::Out(_) => None,
        });
        rests
            .chain(self.names.wake_at())
            .chain(self.models_wake)
            .min()
    }
}

#[cfg(test)]
mod made_of_tests {
    use super::*;

    #[test]
    fn made_of_keeps_counts_when_some_skill_sources_are_unavailable() {
        let file = include_str!("../../phone-makeup/fixtures/agent-configuration-v1/samples.json");
        let samples: Value = serde_json::from_str(file).expect("recorded configuration");
        let reply = samples["ability_flow"]["reply"].to_string();
        let summary = read_made_of("@cortexkit/persona-swe-head", reply.as_bytes())
            .expect("a summary even with unavailable skill sources");
        assert!(summary.capabilities > 0);
        assert!(summary.flows > 0);
        assert_eq!(summary.skills, None);
    }
}
