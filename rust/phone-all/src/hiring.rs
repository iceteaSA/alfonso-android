//! Joins [`phone_hiring`] to the core: where a new Fonso can belong, the form for it, the form for a changed proposal, and the page of a
//! hire.
//!
//! **Nothing here writes a hire down or sends it.** The form says what to hire, and the core has it from then on: `phone-changes` keeps
//! the request on the phone's storage, sends the same bytes again when an answer was lost, and says in the facts how each hire stands.
//! So one press never hires two Fonsos, whatever becomes of this page.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_feature::causes::{self, Reasons, Trouble, Wanted};
use phone_feature::{
    Call, Computer, ComputerKey, ComputerName, Event, Face, Facts, Failure, Feature, FonsoId,
    Millis, Now, Number, Numbers, Offer, OpenHire, Order, PageNumber, Patience, Portrait,
    PortraitSize, QuestionId, Random, Reach, Session, Whose,
};
use phone_hiring::Said;
use phone_hiring::{
    Action, Around, Ask, CannotHire, ComputerThere, Creature, Elsewhere, Ended, Event as Its,
    Field, FormPage, HirePage, HireRequest, Hiring as Form, Inventory, Listed, MadeOf, Member,
    Model, Names, NotYet, Opening, Place, PlaceKind, PlaceRow, Proposal, Proposed, RUNNERS, Runner,
    Saved, Words, places, read_elsewhere, read_inventory, read_personas,
};
use phone_programs::{ModelsWhy, Program};
use phone_views::Asker;
use phone_wire::WhyEmpty;
use phone_wire::ask_get;
use phone_wire::services::{ENTORHINAL, OCCIPITAL, PREFRONTAL};
use serde_json::{Value, json};

use crate::faces::{FaceOf, faces_of, row};
use crate::models::{self, Choice};

type Orders = Vec<Order<OpenHiring, HiringPage>>;

/// The pause before something that couldn't be read is asked for once more. Each further one is twice as long, as often as `DOUBLED`
/// says.
const PAUSE: Millis = 5_000;
const DOUBLED: u32 = 5;

/// How long the models of a program that is still starting are waited for before they are asked for once more.
const MODELS_PENDING: Millis = 10_000;

/// Opens one of the pages of hiring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenHiring {
    /// "Hire a Fonso…": where the new one belongs. The Fonso is the one at which the person has begun, for "Hire under Tally…".
    Places(Option<FonsoId>),
    /// "Change first…" on the page of a question that proposes a hire.
    ChangeFirst {
        /// The computer whose question it is. It hires, too.
        computer: ComputerKey,
        /// The question.
        question: QuestionId,
    },
    /// The page of a hire without its form, by the hire's key.
    Hire {
        /// The key.
        key: Arc<str>,
    },
    /// The form once more as it was, after Android has ended the app.
    Again {
        /// The computer that hires, see [`HiringAt::Form`].
        computer: ComputerKey,
        /// What the page has given to be kept.
        saved: Saved,
    },
}

/// What the person does on these pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnHiring {
    /// They want the list of places once more.
    Look,
    /// They choose a place from the list, and its form opens.
    Choose {
        /// The computer of the row.
        computer: ComputerKey,
        /// It's a workspace.
        is_workspace: bool,
        /// The id of the project or of the workspace.
        place: Arc<str>,
    },
    /// They go back from the form to the list of places. What was typed is gone then.
    ToPlaces,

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
    /// They want another creature.
    Another,
    /// They press "Hire" on the page with this [number](FormPage::number).
    Hire {
        /// The number.
        page: u64,
    },

    /// They press "Try again", on the form or on the page of a hire.
    TryAgain,
    /// They press "Back" to the form.
    Back,
    /// The page has shown how the hire has ended. **To be said once it has:** the phone keeps a hire until then.
    Seen,
}

/// The page that is open.
#[derive(Clone, Debug, PartialEq)]
pub struct HiringPage {
    /// Which one, and all that is on it.
    pub at: HiringAt,
    /// Every hire that the person hasn't seen the end of, for the end of the row "Hire a Fonso…".
    pub hires: Arc<[HireOf]>,
    /// The pictures of all Fonsos that the page names, in the size of a row. The places and the form have them, too.
    pub faces: Arc<[FaceOf]>,
    /// More about the open hire, also about the one over the form, where its page says only that it couldn't be made and the computer has said
    /// why.
    pub refused: Option<Box<Trouble>>,
}

/// One of the pages.
#[derive(Clone, Debug, PartialEq)]
pub enum HiringAt {
    /// Where the new Fonso belongs.
    Places(Arc<PlacesPage>),
    /// "Change first…", before its form can open.
    Proposal(ProposalNow),
    /// The form, with the page of its hire over it.
    Form {
        /// All of the form.
        form: Arc<FormPage>,
        /// The picture of the new creature.
        creature: Face,
        /// How far the models of the runner are. Stays [`ReadNow::Yes`] during a repeat of a list that is still starting,
        /// because that list and its reason stay on the page meanwhile.
        models: ReadNow,
        /// Why the computer has no models to offer.
        models_trouble: Option<Box<Trouble>>,
        /// The computer that hires.
        computer: ComputerKey,
        /// **To be given to Android's saved state,** each time the newest. With it [`OpenHiring::Again`] opens the form as it was.
        saved: Saved,
    },
    /// A hire without its form. `None` when nobody knows of it any more, or doesn't yet, right after the start.
    Hire(Option<HireOf>),
}

/// The list of places.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacesPage {
    /// The projects first, and then the workspaces.
    pub rows: Vec<PlaceRow>,
    /// How far each paired computer is. While one is still being read, its places are missing.
    pub computers: Vec<ComputerOfPlaces>,
}

/// A computer behind the list of places.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerOfPlaces {
    /// Its key.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// How far the reading of its places is.
    pub read: ReadNow,
    /// It surely lets nobody hire from a phone, so it has no row.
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
    Places,
    Question {
        computer: ComputerKey,
        question: QuestionId,
        /// The inner `None` stands for a question that isn't a proposal to hire.
        proposal: Option<Option<Proposal>>,
    },
    Form(Box<FormHere>),
    Hire {
        key: Arc<str>,
        /// The page stays when the hire is over and the phone has forgotten it.
        last: Option<HireOf>,
    },
}

#[derive(Debug)]
struct FormHere {
    form: Form,
    computer: ComputerKey,
    /// The form was opened from the list of places.
    from_places: bool,
    creature: Option<Creature>,
    has_picture: bool,
    /// The models of the runner that was asked for last, without their names.
    choices: Option<(Arc<str>, Vec<Choice>)>,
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
}

/// The rules of the open page, and what they needn't know: numbers, readings, the computers as the core has them, and pictures.
#[derive(Debug)]
pub struct Hiring {
    random: Random,
    numbers: Numbers<Ordered>,
    page: Option<PageNumber>,
    /// Where the person has begun: "Hire under Tally…".
    under: Option<FonsoId>,
    at: At,
    readings: Vec<Reading>,
    /// Since when each question is out.
    since: BTreeMap<Number, Millis>,
    patience: BTreeMap<&'static str, Patience>,
    said: BTreeMap<ComputerKey, SaidOfPlaces>,
    /// The sessions in which the places were asked for last.
    sessions: BTreeMap<ComputerKey, Session>,
    was_in_front: bool,
    names: models::Names,
    installations: models::Installations,
    portraits: Vec<Portrait>,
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
    fn new(form: Form, computer: ComputerKey, from_places: bool) -> Self {
        Self {
            form,
            computer,
            from_places,
            creature: None,
            has_picture: false,
            choices: None,
            models_why: None,
            models_reasons: None,
            models_asked_at: None,
            told: None,
            pressed: Vec::new(),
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
            && let Some((_, choices)) = &here.choices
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
        };
        let is_it = |its: &Reading| matches!(its.state, State::Out(out) if out == number);
        if !self.readings.iter().any(&is_it) {
            return Vec::new();
        }
        if let What::ModelStatus(harness, original, reasons) = what {
            self.readings.retain(|its| !is_it(its));
            let why = self.installations.reason(
                computer,
                &harness,
                original,
                result.as_deref().ok(),
                facts,
                now.steady,
            );
            return self.takes_models(harness, Vec::new(), (why, reasons), facts, now);
        }
        if let What::Models(harness) = &what {
            let is_repeat = matches!(&self.at, At::Form(here)
                if here.models_why.as_ref().is_some_and(ModelsWhy::looks_again)
                    && here.choices.as_ref().is_some_and(|(held, _)| held == harness));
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
                let why = self
                    .installations
                    .reason(computer, harness, why, None, facts, now.steady);
                return self.takes_models(harness.clone(), choices, (why, reasons), facts, now);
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
                Vec::new()
            }
            What::Elsewhere => {
                said.elsewhere = Some(read_elsewhere(&body)?);
                Vec::new()
            }
            What::Personas => {
                read_personas(&body)?;
                self.form_hears(Its::Personas(Some(body)), facts, now)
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
                    At::Nowhere | At::Places | At::Hire { .. } => Vec::new(),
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
        let is_pending_repeat = matches!(what, What::Models(harness)
            if matches!(&self.at, At::Form(here)
                if here.models_why.as_ref().is_some_and(ModelsWhy::looks_again)
                    && here.choices.as_ref().is_some_and(|(held, _)| held == harness)));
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
        let actions = here.form.handle(event).actions;
        self.does(actions, facts, now)
    }

    fn does(&mut self, actions: Vec<Action>, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        for action in actions {
            let At::Form(here) = &mut self.at else {
                break;
            };
            let computer = here.computer.clone();
            match action {
                Action::ReadPersonas => orders.extend(self.wants(What::Personas, &computer)),
                Action::ReadModels { harness } => {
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
                Action::ReadMadeOf { persona } => {
                    orders.extend(self.wants(What::MadeOf(persona.into()), &computer));
                }
                Action::Draw(creature) => {
                    here.creature = Some(creature);
                    here.has_picture = false;
                    orders.extend(self.looks_at_the_picture(facts, now));
                }
                Action::Hire(request) => {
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
        harness: Arc<str>,
        choices: Vec<Choice>,
        empty: (Option<ModelsWhy>, Option<Reasons>),
        facts: &Facts,
        now: Now,
    ) -> Orders {
        if let At::Form(here) = &mut self.at {
            here.choices = Some((harness, choices));
            (here.models_why, here.models_reasons) = empty;
        }
        self.tells_of_the_models(facts, now)
    }

    /// The names of models can come after the models, and then the same models come once more.
    fn tells_of_the_models(&mut self, facts: &Facts, now: Now) -> Orders {
        let At::Form(here) = &self.at else {
            return Vec::new();
        };
        let Some((harness, choices)) = &here.choices else {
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
        let (harness, _) = here.choices.as_ref()?;
        let computer = facts.computer_with_key(&here.computer)?;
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
        from_places: bool,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        let computer = opening.computer.clone();
        let (form, output) = Form::open(opening);
        self.at = At::Form(Box::new(FormHere::new(form, computer, from_places)));
        self.does(output.actions, facts, now)
    }

    /// What every form begins with, wherever it comes from.
    fn opening(&mut self, computer: &Computer, place: Place, facts: &Facts) -> Opening {
        let (kind, version) = facts.new_creature.clone();
        Opening {
            id: self.random.bytes(),
            computer: computer.key.clone(),
            computer_name: computer.name.clone(),
            place,
            reports_to: None,
            // Those of all workspaces, because nobody says in which one a Fonso stands. A number too many does no harm.
            taken_names: (facts.fonsos.iter())
                .filter_map(|its| its.name.clone())
                .collect(),
            runners: runners(),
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
        Around {
            computers: facts.computers.iter().map(computer).collect(),
            holders: facts.fonsos.iter().filter_map(holder).collect(),
            fonsos: facts.fonsos.iter().map(known).collect(),
        }
    }

    fn places_page(&self, facts: &Facts) -> PlacesPage {
        let computer = |its: &Computer| ComputerOfPlaces {
            key: its.key.clone(),
            name: its.name.clone(),
            read: match answers(its) {
                true => self.read_now(&What::Places, its),
                false => ReadNow::Away,
            },
            cannot_hire: offers_hiring(its) == Offer::No,
        };
        PlacesPage {
            rows: places(&self.around(facts)),
            computers: facts.computers.iter().map(computer).collect(),
        }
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
        let At::Places = self.at else {
            return Vec::new();
        };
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

    fn chooses(
        &mut self,
        (computer, is_workspace, place): (&ComputerKey, bool, &str),
        facts: &Facts,
        now: Now,
    ) -> Orders {
        let is_it = |its: &PlaceRow| {
            let (workspace, id) = match &its.place.kind {
                PlaceKind::Project { id, .. } => (false, id),
                PlaceKind::Workspace { id, .. } => (true, id),
            };
            its.can_be_chosen
                && its.computer == *computer
                && (workspace, id.as_str()) == (is_workspace, place)
        };
        let At::Places = self.at else {
            return Vec::new();
        };
        let rows = places(&self.around(facts));
        let row = rows.into_iter().find(is_it);
        let Some((row, there)) = row.zip(facts.computer_with_key(computer)) else {
            return Vec::new();
        };
        let under = self.under.clone().filter(|under| {
            let heads = match &row.place.kind {
                PlaceKind::Workspace { heads, .. } => &heads[..],
                PlaceKind::Project { .. } => &[],
            };
            heads.iter().any(|head| head.fonso == *under)
        });
        let opening = Opening {
            reports_to: under,
            ..self.opening(there, row.place, facts)
        };
        let mut orders = self.drops_all_readings();
        self.sessions.clear();
        orders.extend(self.opens_a_form(opening, true, facts, now));
        orders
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
        let opening = Opening {
            proposal: Some((question, proposal)),
            ..self.opening(there, place, facts)
        };
        let mut orders = self.drops_all_readings();
        orders.extend(self.opens_a_form(opening, false, facts, now));
        orders
    }

    // The page

    fn opens(&mut self, open: OpenHiring, facts: &Facts, now: Now) -> Orders {
        match open {
            OpenHiring::Places(under) => {
                self.under = under;
                self.at = At::Places;
                Vec::new()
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
            OpenHiring::Hire { key } => {
                self.at = At::Hire { key, last: None };
                Vec::new()
            }
            OpenHiring::Again { computer, saved } => {
                let Some((form, output)) = Form::restore(&saved) else {
                    // It's of another version of the app, and the person begins anew.
                    self.at = At::Places;
                    return Vec::new();
                };
                // Its long parts weren't kept. The form takes them only if it lacks them.
                let question = form.question().cloned();
                let from_places = form.question().is_none();
                let here = FormHere::new(form, computer.clone(), from_places);
                self.at = At::Form(Box::new(here));
                let mut orders = self.does(output.actions, facts, now);
                if let Some(question) = question {
                    orders.extend(self.wants(What::Question(question), &computer));
                }
                orders
            }
        }
    }

    /// Nobody can hire at a computer that isn't paired any more, and a page about it has nothing left to say.
    fn is_over(&self, facts: &Facts) -> bool {
        let computer = match &self.at {
            At::Question { computer, .. } => computer,
            At::Form(here) => &here.computer,
            At::Nowhere | At::Places | At::Hire { .. } => return false,
        };
        facts.computer_with_key(computer).is_none()
    }

    fn is_left(&mut self) -> Orders {
        self.page = None;
        self.models_wake = None;
        self.at = At::Nowhere;
        self.under = None;
        self.sessions.clear();
        self.said.clear();
        self.names.lets_go();
        let mut orders = self.drops_all_readings();
        orders.extend(self.numbers.take_its(&Ordered::Names).map(Order::Forget));
        self.since.clear();
        orders
    }

    /// Everything that follows from the facts and from what has just happened.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        if self.page.is_none() {
            return Vec::new();
        }
        let mut orders = self.looks_for_sessions(facts);
        let comes_to_front = facts.in_front && !self.was_in_front;
        if comes_to_front && let At::Places = self.at {
            let paired = facts.computers.iter().map(|its| its.key.clone());
            orders.extend(self.reads_places(paired));
        }
        self.was_in_front = facts.in_front;
        orders.extend(self.opens_the_proposal(facts, now));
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

    /// The pictures and the page go behind everything else, and only when they are others.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some(number) = self.page else {
            return orders;
        };
        let names = self.names(facts);
        let hires = self.hire_pages(facts, &names);
        if let At::Hire { key, last } = &mut self.at {
            match hires.iter().find(|its| its.key == *key) {
                Some(its) => *last = Some(its.clone()),
                // The phone has forgotten this hire. How it has ended stays on the page, but it can't be sent again.
                None => {
                    last.take_if(|its| !its.page.rests);
                    if let Some(its) = last {
                        its.page.offers.try_again = false;
                    }
                }
            }
        }
        let mut portraits = Vec::new();
        let mut fonsos: Vec<FonsoId> = Vec::new();
        let at = match &self.at {
            At::Nowhere => return orders,
            At::Places => {
                let page = self.places_page(facts);
                for row in &page.rows {
                    fonsos.extend(heads_of(&row.place).iter().map(|head| head.fonso.clone()));
                }
                HiringAt::Places(Arc::new(page))
            }
            At::Question { .. } => {
                let why = self.proposed(facts).err();
                HiringAt::Proposal(why.unwrap_or(ProposalNow::Reading(ReadNow::NotYet)))
            }
            At::Form(here) => {
                portraits.extend(here.creature.as_ref().map(picture_of));
                let mut form = here.form.page().clone();
                if facts.hires.is_none() && form.can.is_ok() {
                    // Also a new form has to wait: a hire with the same words can have been sent before the app was started.
                    form.can = Err(NotYet::Checking);
                }
                for head in askers_in(&mut form) {
                    head.face = facts.face(&row(&head.fonso));
                    fonsos.push(head.fonso.clone());
                }
                let harness = here.choices.as_ref().map(|(harness, _)| harness.clone());
                let models = self
                    .readings
                    .iter()
                    .find(|its| {
                        its.computer == here.computer && matches!(its.what, What::ModelStatus(..))
                    })
                    .map_or_else(
                        || What::Models(harness.unwrap_or_default()),
                        |its| its.what.clone(),
                    );
                let there = facts.computer_with_key(&here.computer);
                HiringAt::Form {
                    form: Arc::new(form),
                    creature: (portraits.first())
                        .map(|its| facts.face(its))
                        .unwrap_or_default(),
                    models: there.map_or(ReadNow::Away, |there| self.read_now(&models, there)),
                    models_trouble: here
                        .models_reasons
                        .as_ref()
                        .and_then(|reasons| models::trouble(facts, &here.computer, reasons)),
                    computer: here.computer.clone(),
                    saved: here.form.save(),
                }
            }
            At::Hire { last, .. } => HiringAt::Hire(last.clone()),
        };
        let shown = match &at {
            HiringAt::Hire(Some(its)) => Some(&its.page),
            HiringAt::Form { form, .. } => form.hire.as_ref(),
            _ => None,
        };
        let on = match &at {
            HiringAt::Form { computer, .. } => Some(computer),
            HiringAt::Hire(Some(its)) => (facts.computers.iter())
                .find(|computer| computer.name == its.on)
                .map(|computer| &computer.key),
            _ => None,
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
        if let At::Hire { last, .. } = &self.at {
            // Without a form there's nobody else to ask.
            let order = last.as_ref().and_then(|its| match did {
                OnHiring::Seen if its.page.rests => Some(Order::HireSeen(its.key.to_string())),
                OnHiring::TryAgain if its.page.offers.try_again => {
                    Some(Order::HireAgain(its.key.to_string()))
                }
                _ => None,
            });
            return order.into_iter().collect();
        }
        let its = match did {
            OnHiring::Look => {
                let At::Places = self.at else {
                    return Vec::new();
                };
                let paired = facts.computers.iter().map(|its| its.key.clone());
                return self.reads_places(paired);
            }
            OnHiring::Choose {
                computer,
                is_workspace,
                place,
            } => return self.chooses((&computer, is_workspace, &place), facts, now),
            OnHiring::ToPlaces => {
                let At::Form(here) = &self.at else {
                    return Vec::new();
                };
                if !here.from_places {
                    return Vec::new();
                }
                let orders = self.drops_all_readings();
                self.at = At::Places;
                return orders;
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
            OnHiring::Hire { .. } if facts.hires.is_none() => return Vec::new(),
            OnHiring::Hire { page } => Its::Hire { page },
            OnHiring::TryAgain => Its::TryAgain,
            OnHiring::Back => Its::Back,
            OnHiring::Seen => Its::Seen,
        };
        self.form_hears(its, facts, now)
    }
}

fn heads_of(place: &Place) -> &[Asker] {
    match &place.kind {
        PlaceKind::Project { head, .. } => std::slice::from_ref(head),
        PlaceKind::Workspace { heads, .. } => heads,
    }
}

/// The Fonsos on the form. They were put into it when it was opened, and their pictures can be others by now.
fn askers_in(form: &mut FormPage) -> impl Iterator<Item = &mut Asker> {
    let place = match &mut form.place.kind {
        PlaceKind::Project { head, .. } => std::slice::from_mut(head),
        PlaceKind::Workspace { heads, .. } => &mut heads[..],
    };
    let heads = form.reports_to.iter_mut().flat_map(|its| &mut its.heads);
    place.iter_mut().chain(heads)
}

impl Feature for Hiring {
    const NAME: &'static str = "hiring";
    // The core sends the hires itself, see the head of this file.
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    // An old list of places would lead to computers that are away, and the form is kept by Android.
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
            under: None,
            at: At::Nowhere,
            readings: Vec::new(),
            since: BTreeMap::new(),
            patience: BTreeMap::new(),
            said: BTreeMap::new(),
            sessions: BTreeMap::new(),
            was_in_front: false,
            names: models::Names::default(),
            installations: models::Installations::default(),
            portraits: Vec::new(),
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
        match event {
            Event::Opened(number, open) => {
                self.page = Some(number);
                (self.shown, self.portraits) = (None, Vec::new());
                self.was_in_front = facts.in_front;
                orders.extend(self.opens(open, facts, now));
            }
            Event::Closed(_) => orders.extend(self.is_left()),
            Event::Input(_, did) => orders.extend(self.input(did, facts, now)),
            Event::Answered(number, result) => {
                orders.extend(self.answered(number, result, facts, now));
            }
            Event::Wakes => self.names.looks_at_the_time(now.steady),
            // What the person types here is no secret, and the core has every hire that was pressed.
            Event::Facts
            | Event::Locked
            | Event::Tapped(..)
            | Event::WatchStands(_)
            | Event::Frame(..)
            | Event::WatchEnded(..)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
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
        if let (Some((_, harness)), At::Form(here)) = (due, &self.at) {
            let computer = here.computer.clone();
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
