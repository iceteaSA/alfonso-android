//! The state machine of the form: takes an event, applies it, and then says what is due.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, QuestionId};
use phone_pictures::{Creature, Offered};
use phone_programs::ModelsWhy;
use phone_views::Asker;
use phone_voice::{RecordingId, Spoken};
use serde_json::{Value, json};

use crate::answer::Heard;
use crate::form::{
    Action, Chosen, Event, Field, FormPage, MadeOf, Model, ModelRow, NotYet, Opening, PersonaNow,
    PersonaPreview, PersonaRow, ReportsTo, Runner, RunnerRow, TextField, Where,
};
use crate::hire::{HireFacts, HireNow, HirePage, HireRequest, Stage};
use crate::key::{Standing, hex, key_of};
use crate::limits::{NAME, PURPOSE};
use crate::names::Names;
use crate::places::{InWorkspace, NewProject, NewWorkspace, Place, PlaceKind};
use crate::proposal::{Persona, Proposal};
use crate::register::{
    ProjectAnswer, ProjectProblem, RegisterRequest, RegisterStatus, project_name, valid_name,
};
use crate::wire::{PersonaChoice, read_personas};
use crate::words::Words;

/// The persona that every computer has. It's used as long as nobody knows the choices.
const EVERYWHERE: &str = "swe-head";

/// The form for a new Fonso. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Hiring {
    /// Its own random id. With it, two forms with the same words hire two Fonsos, and the same form only one.
    pub(crate) id: [u8; 32],
    pub(crate) at: Where,
    pub(crate) proposal: Option<Proposed>,

    pub(crate) purpose: TextField,
    /// Kept with the text, even when the person edits it. Android can restore a snapshot taken before or after an insertion.
    pub(crate) said: Vec<String>,
    purpose_is_waiting: bool,
    pub(crate) name: TextField,
    /// The name that this form has made itself for the place. As long as it stands in the field, another place gets another one.
    pub(crate) made_name: Option<String>,
    pub(crate) persona: Pick,
    pub(crate) harness: Arc<str>,
    /// Who offers the model, and the word for it.
    pub(crate) model: Option<(Arc<str>, Arc<str>)>,
    pub(crate) reports_to: Option<FonsoId>,
    pub(crate) creature: Creature,
    /// The kinds that the person can pick for it. Empty until somebody has said them.
    offered: Arc<[Offered]>,
    /// The kind and the version in place of one that isn't offered any more.
    usual: Option<(Arc<str>, u32)>,
    /// What was chosen before the computer changed, for the lists of the new one.
    pub(crate) wish: Wish,

    has_picture: bool,
    personas: Vec<PersonaChoice>,
    models: Vec<Model>,
    /// Why the last list of models for the chosen runner was empty, for the page to say.
    models_empty: Option<ModelsWhy>,
    made_of: Option<MadeOf>,

    pub(crate) last: Option<Last>,
    /// The page of the hire stands in front of the form.
    pub(crate) is_hiring: bool,
    pub(crate) now: Option<HireNow>,
    pub(crate) register: Option<RegisterStatus>,
    /// Only the answer to the in-flight request can resolve this press.
    registering: Option<RegisterRequest>,
    /// Every hire that somebody has spoken of, by its key. Android can bring back a form from before a press, or from before the
    /// last letter. The person then fills it in once more, and with the same words it's still the same hire.
    known: BTreeMap<String, Known>,
    /// Android has brought the form back, and the hires from before aren't known yet.
    pub(crate) is_checking: bool,
    /// Android has brought the form back, perhaps from before a press that nobody remembers.
    pub(crate) is_restored: bool,
    /// How often a computer has refused for good what this form has said, for each text that it has sent there. A text is known by the number
    /// that `print` makes of it. The next key needs it.
    pub(crate) refusals: BTreeMap<(ComputerKey, u64), u32>,
    /// What the last hire is about.
    facts: Arc<HireFacts>,

    page: FormPage,
    /// Something that a hire would carry has changed, and it wasn't the person.
    has_changed_by_itself: bool,
    /// The number of the first page that shows all values as they are now, but for what the person has typed or chosen since.
    values_since: u64,
    actions: Vec<Action>,
}

/// The proposal that the form changes.
#[derive(Clone, Debug)]
pub(crate) struct Proposed {
    pub question: QuestionId,
    pub proposal: Proposal,
    /// The persona and the changes were too long for the saved state, and this is a print of them. Until they come back, nothing
    /// can be sent.
    pub missing: Option<u64>,
}

/// A hire that somebody has spoken of.
#[derive(Clone, Debug)]
struct Known {
    computer: ComputerKey,
    facts: Arc<HireFacts>,
    now: HireNow,
    /// Whoever sends the hires still has this hire. If not, only what is known about its key is left.
    is_there: bool,
}

/// Which persona is chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    /// Nobody has chosen yet, and the choices aren't known.
    Everywhere,
    /// The one of the proposal, with all that the proposal has changed about it.
    Proposed,
    /// One of the choices.
    Chosen(String),
}

/// What the person had on the form when they left a computer. The next one's lists can lack it, and then something else is chosen there. The
/// wish stays all the same until the person chooses anew: when they come back, the form says the same as before, and so it has the same key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Wish {
    pub persona: Option<String>,
    pub harness: Option<Arc<str>>,
    /// A model, after its runner and the one who offers it.
    pub model: Option<(Arc<str>, Arc<str>, Arc<str>)>,
    pub reports_to: Option<FonsoId>,
}

/// The last hire of this form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Last {
    pub key: String,
    /// The computer that it went to.
    pub computer: ComputerKey,
    /// A print of everything that it carried beside the key.
    pub print: u64,
    /// The refusals for good before it, out of which its key was made.
    pub refusals: u32,
    pub standing: Standing,
    /// The hire whose line it takes the place of, until its own is written.
    pub instead_of: Option<String>,
}

/// How the new Fonso looks in one of the kinds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookOf {
    /// The creature in this kind. All of them come from one genome.
    pub creature: Creature,
    /// It's the one that is hired.
    pub is_chosen: bool,
}

/// What to do after an event.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    /// To be done in this order.
    pub actions: Vec<Action>,
    /// The page is another one, and the screen has to draw it. A text that the person types is no change by itself.
    pub has_changed: bool,
}

impl Hiring {
    /// Opens the form.
    pub fn open(opening: Opening) -> (Self, Output) {
        let Opening {
            id,
            at,
            creature,
            proposal,
        } = opening;
        let proposed = proposal.as_ref().map(|(_, proposal)| proposal);
        let (name, made_name) = match proposed {
            Some(proposal) => (proposal.name().into(), None),
            None => {
                let made = made_name(&at);
                (made.clone(), Some(made))
            }
        };
        let purpose = proposed.and_then(Proposal::purpose).unwrap_or_default();
        let harness = proposed.and_then(Proposal::harness).map(Arc::from);
        let first = || Some(runners_at(&at).first()?.harness.clone());
        let model = proposed.and_then(Proposal::model);
        let its_head = proposed
            .and_then(Proposal::placement)
            .and_then(|place| place.reports_to.as_deref().map(FonsoId::from));
        let begun_at = chosen_at(&at).and_then(|chosen| chosen.reports_to.clone());
        let form = Self::with(Parts {
            id,
            purpose: purpose.into(),
            name: name.as_str().into(),
            made_name,
            persona: match proposed {
                Some(_) => Pick::Proposed,
                None => Pick::Everywhere,
            },
            harness: harness.or_else(first).unwrap_or_default(),
            model: model.map(|its| (its.provider.as_str().into(), its.model.as_str().into())),
            reports_to: its_head.or(begun_at),
            creature,
            wish: Wish::default(),
            last: None,
            refusals: BTreeMap::new(),
            is_hiring: false,
            now: None,
            proposal: proposal.map(|(question, proposal)| Proposed {
                question,
                proposal,
                missing: None,
            }),
            at,
        });
        form.begins()
    }

    pub(crate) fn begins(mut self) -> (Self, Output) {
        if self.is_hiring {
            let words = self.words_of_the_hire().unwrap_or_default();
            self.facts = Arc::new(HireFacts::read(&words.to_string()));
        }
        self.reads_the_personas();
        self.reads_the_models();
        self.actions.push(Action::Draw(self.creature.clone()));
        self.reads_what_its_made_of();
        let output = self.finish();
        (self, output)
    }

    pub(crate) fn with(parts: Parts) -> Self {
        let field = |text: Words, most| TextField {
            number: 1,
            text,
            most,
        };
        let page = FormPage {
            number: 0,
            place: None,
            workspace: None,
            computer: None,
            purpose: TextField::default(),
            needs_purpose: false,
            name: TextField::default(),
            known_as: None,
            persona: PersonaNow {
                title: None,
                from: None,
                is_proposed: false,
            },
            personas: Vec::new(),
            proposed_persona: None,
            made_of: None,
            preview: None,
            changes: Vec::new(),
            reports_to: None,
            runners: Vec::new(),
            models: Vec::new(),
            model: None,
            models_empty: None,
            creature: parts.creature.fingerprint(),
            has_picture: false,
            folders: Vec::new(),
            is_proposed: false,
            can: Ok(()),
            hire: None,
            register: None,
        };
        Self {
            id: parts.id,
            at: parts.at,
            proposal: parts.proposal,
            purpose: field(parts.purpose, PURPOSE),
            said: Vec::new(),
            purpose_is_waiting: false,
            name: field(parts.name, NAME),
            made_name: parts.made_name,
            persona: parts.persona,
            harness: parts.harness,
            model: parts.model,
            reports_to: parts.reports_to,
            creature: parts.creature,
            offered: Arc::new([]),
            usual: None,
            wish: parts.wish,
            has_picture: false,
            personas: Vec::new(),
            models: Vec::new(),
            models_empty: None,
            made_of: None,
            last: parts.last,
            is_hiring: parts.is_hiring,
            now: parts.now,
            register: None,
            registering: None,
            known: BTreeMap::new(),
            is_checking: false,
            is_restored: false,
            refusals: parts.refusals,
            facts: Arc::default(),
            page,
            has_changed_by_itself: true,
            values_since: 0,
            actions: Vec::new(),
        }
    }

    /// Takes one event and says what to do now.
    pub fn handle(&mut self, event: Event) -> Output {
        self.take(event);
        self.finish()
    }

    /// What the page shows now.
    pub fn page(&self) -> &FormPage {
        &self.page
    }

    /// Every kind that can be picked, in the order of the library.
    ///
    /// The chosen one has the version that the form has, which can be an older one in a form that has come back: what the person has seen is
    /// what is hired. All others have the version that they would get.
    pub fn looks(&self) -> Vec<LookOf> {
        let look = |its: &Offered| {
            let is_chosen = its.kind == self.creature.kind;
            let creature = if is_chosen {
                self.creature.clone()
            } else {
                Creature {
                    kind: its.kind.clone(),
                    version: its.version,
                    seed: self.creature.seed,
                }
            };
            LookOf {
                creature,
                is_chosen,
            }
        };
        self.offered.iter().map(look).collect()
    }

    /// Whether the creature can be changed now. While a hire or its project is on the way, it can't, like everything else on the form.
    pub fn can_change_its_look(&self) -> bool {
        self.is_free()
    }

    /// The form's identity in a recording, independent of which computer will hire.
    pub fn id(&self) -> String {
        hex(&self.id)
    }

    /// The project head, or the workspace head the form reports to.
    pub fn dictation_head(&self) -> Option<&FonsoId> {
        match self.place().map(|place| &place.kind)? {
            PlaceKind::Project { head, .. } => head.as_ref().map(|head| &head.fonso),
            PlaceKind::Workspace { heads, .. } => self
                .reports_to
                .as_ref()
                .or_else(|| heads.first().map(|head| &head.fonso)),
            PlaceKind::New { .. } => None,
        }
    }

    /// A successfully hired form no longer owns recordings. A refused hire can be edited and tried again.
    pub fn purpose_is_done(&self) -> bool {
        self.now
            .as_ref()
            .is_some_and(|now| matches!(now.stage, Stage::Rests(Heard::Started { .. })))
    }

    /// Count characters as the service does, without charging for the surrounding space it doesn't receive.
    pub fn purpose_is_too_long(&self) -> bool {
        purpose_length(&self.purpose.text) > PURPOSE
    }

    /// Until the recording is resolved, a hire must not go with only part of its purpose.
    pub fn waits_for_purpose(&mut self, waiting: bool) -> Output {
        if self.purpose_is_waiting == waiting {
            return Output {
                actions: Vec::new(),
                has_changed: false,
            };
        }
        self.purpose_is_waiting = waiting;
        self.finish()
    }

    /// A replay has no cursor and appends. A later edit doesn't undo the fact that the recording has already been inserted.
    pub fn spoken_purpose(
        &mut self,
        recording: String,
        words: &str,
        cursor: Option<usize>,
    ) -> Output {
        if self.purpose_is_done() || self.register_is_pending() || self.said.contains(&recording) {
            return self.finish();
        }
        let text = self.purpose.text.as_str();
        let cursor = cursor.unwrap_or_else(|| text.encode_utf16().count());
        let id = RecordingId::new(&recording);
        if let Some(insertion) = Spoken::default().insert(&id, words, text, cursor) {
            self.purpose.text = insertion.put_into(text).into();
            self.purpose.number += 1;
            self.has_changed_by_itself = true;
        }
        self.said.push(recording);
        if self.is_restored && !self.is_checking && !self.is_hiring {
            // The older snapshot might only identify a hire already sent once its spoken purpose is replayed.
            self.take(Event::HiresAreKnown);
        }
        self.finish()
    }

    /// The question of the proposal that this form changes.
    pub fn question(&self) -> Option<&QuestionId> {
        self.proposal.as_ref().map(|proposed| &proposed.question)
    }

    /// The key of the last hire of this form, by which it's found again after a start of the app.
    pub fn key(&self) -> Option<&str> {
        self.last.as_ref().map(|last| last.key.as_str())
    }

    /// Where the new Fonso will belong.
    pub fn at(&self) -> &Where {
        &self.at
    }

    /// The computer that hires, once there's a place.
    pub fn computer(&self) -> Option<&ComputerKey> {
        self.chosen().map(|chosen| &chosen.computer)
    }

    fn chosen(&self) -> Option<&Chosen> {
        chosen_at(&self.at)
    }

    fn place(&self) -> Option<&Place> {
        self.chosen().map(|chosen| &chosen.place)
    }

    fn is_for_a_workspace(&self) -> bool {
        self.place().is_some_and(Place::is_workspace)
    }

    /// Whether this answer comes from the computer that is chosen now.
    fn is_from(&self, computer: &ComputerKey) -> bool {
        self.computer() == Some(computer)
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Place(at) => self.goes_to(at),
            Event::Typed {
                field,
                number,
                text,
            } => self.typed(field, number, text),
            Event::Persona(id) => {
                let is_the_proposed = self.proposed_persona_id() == Some(&id);
                let mut choices = self.personas.iter();
                if is_the_proposed {
                    self.picks(Pick::Proposed);
                } else if choices.any(|choice| choice.id == id && choice.can_be_chosen) {
                    self.picks(Pick::Chosen(id));
                }
            }
            Event::ProposedPersona => {
                if self.proposal.is_some() {
                    self.picks(Pick::Proposed);
                }
            }
            Event::ReportsTo(head) => {
                let is_one = |id: &FonsoId| self.heads().iter().any(|head| head.fonso == *id);
                if self.is_free() && self.is_for_a_workspace() && head.as_ref().is_none_or(is_one) {
                    self.reports_to = head;
                    self.wish.reports_to = None;
                }
            }
            Event::Runner(harness) => {
                let mut runners = runners_at(&self.at).iter();
                let is_one = runners.any(|runner| runner.harness == harness);
                if self.is_free() && is_one && self.harness != harness {
                    self.harness = harness;
                    self.model = None;
                    (self.wish.harness, self.wish.model) = (None, None);
                    self.reads_the_models();
                }
            }
            Event::Model { provider, model } => {
                let mut models = self.models.iter();
                if self.is_free()
                    && models.any(|one| (&one.provider, &one.model) == (&provider, &model))
                {
                    self.model = Some((provider, model));
                    self.wish.model = None;
                }
            }
            Event::Another(seed) => {
                if self.is_free() {
                    // A form from before an update can have an older version. Nobody has seen the new creature yet, so it gets today's.
                    let version = self.offer(&self.creature.kind).map(|its| its.version);
                    self.looks_like(Creature {
                        kind: self.creature.kind.clone(),
                        version: version.unwrap_or(self.creature.version),
                        seed,
                    });
                }
            }
            Event::Kind(kind) => {
                if self.is_free()
                    && kind != self.creature.kind
                    && let Some(version) = self.offer(&kind).map(|its| its.version)
                {
                    self.looks_like(Creature {
                        kind,
                        version,
                        seed: self.creature.seed,
                    });
                }
            }

            Event::Hire { page } => {
                if page >= self.values_since && self.can().is_ok() {
                    if self.new_place().is_some() {
                        self.registers();
                    } else {
                        self.hires();
                    }
                }
            }
            Event::TryAgain => {
                if self.register == Some(RegisterStatus::Unknown) && !self.is_checking {
                    return self.registers();
                }
                let page = self.hire_page();
                if page.is_some_and(|page| page.offers.try_again)
                    && let Some(last) = &self.last
                {
                    self.actions.push(Action::TryAgain(last.key.clone()));
                    self.now = Some(under_way(&last.standing));
                }
            }
            Event::Registered {
                computer,
                key,
                answer,
                continues,
            } => {
                self.hears_of_the_project(&computer, &key, answer, continues);
            }
            Event::Back => self.goes_back(),
            Event::Seen => {
                if self.now.as_ref().is_some_and(HireNow::rests)
                    && let Some(key) = self.key().map(str::to_owned)
                {
                    self.has_seen(&key);
                }
            }

            Event::Personas { computer, body } => {
                if self.is_from(&computer)
                    && let Some(personas) = body.and_then(|body| read_personas(&body))
                {
                    self.has_the_personas(personas);
                }
            }
            Event::Models {
                computer,
                harness,
                models,
                why,
            } => {
                let is_asked = self.is_from(&computer) && harness == self.harness;
                if let Some(models) = models.filter(|_| is_asked) {
                    self.models = models;
                    let is_named = runners_at(&self.at).iter().any(|runner| {
                        runner.harness == self.harness && !runner.name.trim().is_empty()
                    });
                    self.models_empty = why.filter(|why| {
                        self.models.is_empty() && (is_named || matches!(why, ModelsWhy::Program(_)))
                    });
                    let wished = self.models.iter().find(|its| {
                        self.wish.model.as_ref().is_some_and(|wish| {
                            *wish == (harness.clone(), its.provider.clone(), its.model.clone())
                        })
                    });
                    let mut models = self.models.iter();
                    if self.model.is_none()
                        && self.is_free()
                        && let Some(first) =
                            wished.or_else(|| models.find(|model| !model.only_by_hand))
                    {
                        self.model = Some((first.provider.clone(), first.model.clone()));
                        self.has_changed_by_itself = true;
                    }
                }
            }
            Event::MadeOf {
                computer,
                persona,
                made_of,
            } => {
                if self.is_from(&computer) && self.persona_id().as_deref() == Some(&persona) {
                    self.made_of = made_of;
                }
            }
            Event::Picture {
                fingerprint,
                is_there,
            } => {
                if fingerprint == self.creature.fingerprint() {
                    self.has_picture = is_there;
                }
            }
            Event::Hired {
                key,
                computer,
                facts,
                now,
            } => {
                let known = Known {
                    computer,
                    facts,
                    is_there: !matches!(now.stage, Stage::NotStored { .. }),
                    now,
                };
                self.hears_of_a_hire(key, known);
            }
            Event::HiresAreKnown => {
                self.is_checking = false;
                let print = self
                    .words_of_the_hire()
                    .map(|words| print(&words.to_string()));
                if let Some(key) = print.and_then(|print| self.same_hire(print)) {
                    self.shows_the_hire(&key);
                } else if self.is_hiring && self.now.is_none() {
                    // Perhaps it was sent all the same, and only the page of its end was kept too late. The key is still the right
                    // one for the same words.
                    if let Some(last) = self
                        .last
                        .as_mut()
                        .filter(|last| last.standing == Standing::Free)
                    {
                        last.standing = Standing::MayHaveHired;
                    }
                    self.is_hiring = false;
                }
            }
            Event::Proposal(proposal) => self.has_the_proposal_again(&proposal),
            Event::Offers { kinds, usual } => {
                self.offered = kinds;
                self.usual = Some(usual);
            }
        }
    }

    fn offer(&self, kind: &str) -> Option<&Offered> {
        self.offered.iter().find(|its| *its.kind == *kind)
    }

    fn looks_like(&mut self, creature: Creature) {
        self.creature = creature;
        self.has_picture = false;
        // Only a page that shows this creature can hire it.
        self.has_changed_by_itself = true;
        self.actions.push(Action::Draw(self.creature.clone()));
    }

    /// What the creature has to become because this version of the app can't draw it: the usual kind if the library doesn't offer its kind any
    /// more, or its own kind in the version of today. `None` if it can stay, and as long as nobody has said what is offered.
    fn replacement(&self) -> Option<Creature> {
        let usual = self.usual.as_ref()?;
        let its = self.offer(&self.creature.kind);
        if its.is_some_and(|its| its.versions.contains(&self.creature.version)) {
            return None;
        }
        let (kind, version) = its.map_or(usual.clone(), |its| (its.kind.clone(), its.version));
        let seed = self.creature.seed;
        let creature = Creature {
            kind,
            version,
            seed,
        };
        (creature != self.creature).then_some(creature)
    }

    /// The replacement waits until the form stands free: one that has come back can have been sent already, and it recognizes its hire by the
    /// words, with the creature among them.
    fn replaces_a_kind_that_has_gone(&mut self) {
        if self.is_free()
            && !self.is_checking
            && let Some(creature) = self.replacement()
        {
            self.looks_like(creature);
        }
    }

    /// The person has picked another place. What they have written stays, and what they have chosen stays as far as the new computer has it.
    /// Everything that was read from the old one goes.
    fn goes_to(&mut self, at: Where) {
        if !self.is_free() || self.proposal.is_some() {
            return;
        }
        let is_same_computer = self.computer() == chosen_at(&at).map(|chosen| &chosen.computer);
        let is_same = match (&self.at, &at) {
            (Where::Here(one), Where::Here(other)) => {
                is_same_computer && one.place.is(&other.place)
            }
            (Where::Workspace(one), Where::Workspace(other)) => one.is(other),
            (one, other) => one == other,
        };
        // Whoever presses "Hire" has to have seen this place, also when it was the person who has picked it a moment ago.
        self.has_changed_by_itself = true;
        if is_same {
            self.at = at;
            return;
        }
        self.register = None;
        if self.is_for_a_workspace() {
            let wish = self.reports_to.take();
            self.wish.reports_to = wish.or(self.wish.reports_to.take());
        }
        self.reports_to = None;
        if !is_same_computer {
            self.leaves_the_computer();
        }
        self.at = at;
        self.gets_a_name();
        if self.is_for_a_workspace() {
            let begun_at = self.chosen().and_then(|chosen| chosen.reports_to.clone());
            let wish = self.wish.reports_to.as_ref();
            let is_there = |its: &&FonsoId| self.heads().iter().any(|head| head.fonso == **its);
            let wished = wish.filter(is_there).cloned();
            self.reports_to = begun_at.or(wished);
        }
        if !is_same_computer {
            let runners = runners_at(&self.at);
            let is_wished = |its: &&Runner| self.wish.harness.as_ref() == Some(&its.harness);
            let runner = (runners.iter().find(is_wished)).or_else(|| runners.first());
            self.harness = runner.map(|its| its.harness.clone()).unwrap_or_default();
            self.reads_the_personas();
            self.reads_the_models();
            self.reads_what_its_made_of();
        }
    }

    fn leaves_the_computer(&mut self) {
        if self.computer().is_some() {
            let wish = &mut self.wish;
            if let Pick::Chosen(persona) = &self.persona {
                wish.persona.get_or_insert_with(|| persona.clone());
            }
            wish.harness.get_or_insert_with(|| self.harness.clone());
            if let Some((provider, model)) = self.model.take() {
                let model = (self.harness.clone(), provider, model);
                wish.model.get_or_insert(model);
            }
        }
        self.persona = Pick::Everywhere;
        self.model = None;
        self.personas.clear();
        self.models.clear();
        self.models_empty = None;
        self.made_of = None;
    }

    /// A name of the form's own is made anew. One that the person has written stays.
    fn gets_a_name(&mut self) {
        let name = self.name.text.as_str().trim();
        if !name.is_empty() && self.made_name.as_deref() != Some(name) {
            return;
        }
        let made = made_name(&self.at);
        if made != name {
            self.name.text = made.as_str().into();
            self.name.number += 1;
        }
        self.made_name = Some(made);
    }

    /// The person can change something. While a hire is on its way, the form stands still.
    fn is_free(&self) -> bool {
        !self.is_hiring && !self.register_is_pending()
    }

    fn register_is_pending(&self) -> bool {
        matches!(
            self.register,
            Some(RegisterStatus::Making { .. } | RegisterStatus::Unknown)
        )
    }

    fn typed(&mut self, field: Field, number: u32, text: Words) {
        let is_free = self.is_free();
        if field == Field::Purpose && !self.said.is_empty() && number < self.purpose.number {
            // This edit was made over the text before the transcript was inserted.
            return;
        }
        let its = match field {
            Field::Purpose => &mut self.purpose,
            Field::Name => &mut self.name,
        };
        let is_too_much = match field {
            // One that is too long already can get shorter step by step.
            Field::Purpose => {
                let length = purpose_length(&text);
                length > PURPOSE && length >= purpose_length(&its.text)
            }
            Field::Name => text.as_str().trim().contains(is_line_break),
        };
        if !is_free || is_too_much {
            // The screen writes back what was there.
            its.number = its.number.max(number) + 1;
            return;
        }
        if number != its.number {
            // The field was written anew at the same moment. What was typed counts, and the screen has to be told.
            its.number = its.number.max(number) + 1;
        }
        let changed = its.text.as_str().trim() != text.as_str().trim();
        its.text = text;
        if changed
            && field == Field::Name
            && matches!(self.new_place(), Some((NewProject::LikeTheFonso, _)))
            && matches!(
                self.register,
                Some(RegisterStatus::Problem(
                    ProjectProblem::ProjectTaken | ProjectProblem::InvalidName { workspace: false }
                ))
            )
        {
            self.register = None;
        }
    }

    fn picks(&mut self, persona: Pick) {
        if self.is_free() && persona != self.persona {
            self.persona = persona;
            self.wish.persona = None;
            self.reads_what_its_made_of();
        }
    }

    fn has_the_personas(&mut self, personas: Vec<PersonaChoice>) {
        self.personas = personas;
        if self.persona != Pick::Everywhere || !self.is_free() {
            return;
        }
        let choices = (self.personas.iter()).filter(|choice| choice.can_be_chosen);
        let is_wished = |its: &&PersonaChoice| self.wish.persona.as_ref() == Some(&its.id);
        let wished = choices.clone().find(is_wished);
        let default = choices.clone().find(|choice| choice.is_default);
        if let Some(choice) = wished.or(default).or(choices.clone().next()) {
            self.persona = Pick::Chosen(choice.id.clone());
            self.has_changed_by_itself = true;
            self.reads_what_its_made_of();
        }
    }

    fn has_the_proposal_again(&mut self, proposal: &Proposal) {
        if let Some(proposed) = &mut self.proposal
            && let Some(missing) = proposed.missing
            && print_of_the_long_parts(proposal.decision()) == missing
        {
            proposed.proposal = proposal.clone();
            proposed.missing = None;
        }
    }

    fn reads_the_models(&mut self) {
        self.models.clear();
        self.models_empty = None;
        if let Some(computer) = self.computer().cloned() {
            self.actions.push(Action::ReadModels {
                computer,
                harness: self.harness.clone(),
            });
        }
    }

    fn reads_the_personas(&mut self) {
        if let Some(computer) = self.computer().cloned() {
            self.actions.push(Action::ReadPersonas { computer });
        }
    }

    fn reads_what_its_made_of(&mut self) {
        self.made_of = None;
        if let Some((computer, persona)) = self.computer().cloned().zip(self.persona_id()) {
            self.actions.push(Action::ReadMadeOf { computer, persona });
        }
    }

    // The hire.

    fn new_place(&self) -> Option<(&NewProject, &NewWorkspace)> {
        match &self.place()?.kind {
            PlaceKind::New { project, workspace } => Some((project, workspace)),
            _ => None,
        }
    }

    fn registers(&mut self) {
        let Some((project, workspace)) = self.new_place() else {
            return;
        };
        let Some(computer) = self.computer().cloned() else {
            return;
        };
        let name = project_name(project, self.name.text.as_str().trim());
        let Some(request) = RegisterRequest::new(&self.id, computer, name, workspace) else {
            return;
        };
        self.register = Some(RegisterStatus::Making {
            with_workspace: matches!(workspace, NewWorkspace::Named(_)),
            retrying: self.register == Some(RegisterStatus::Unknown),
        });
        self.registering = Some(request.clone());
        self.has_changed_by_itself = true;
        self.actions.push(Action::Register(request));
    }

    fn hears_of_the_project(
        &mut self,
        computer: &ComputerKey,
        key: &str,
        answer: ProjectAnswer,
        continues: bool,
    ) {
        if !self.is_from(computer)
            || !self
                .registering
                .as_ref()
                .is_some_and(|request| request.computer == *computer && request.key == key)
        {
            return;
        }
        self.registering = None;
        self.has_changed_by_itself = true;
        match answer {
            ProjectAnswer::Made {
                project,
                workspace,
                name,
            } => {
                if !self.has_the_project(project, workspace, name) {
                    self.register = Some(RegisterStatus::Unknown);
                } else if continues && self.replacement().is_none() {
                    // With a creature that has to be replaced, the person sees the new one first and presses once more.
                    self.hires();
                }
            }
            ProjectAnswer::Unknown => self.register = Some(RegisterStatus::Unknown),
            ProjectAnswer::NotMade(ProjectProblem::NotSent)
                if matches!(
                    self.register,
                    Some(RegisterStatus::Making { retrying: true, .. })
                ) =>
            {
                // A failed send says nothing about an earlier one whose answer was lost.
                self.register = Some(RegisterStatus::Unknown);
            }
            ProjectAnswer::NotMade(problem) => {
                self.register = Some(RegisterStatus::Problem(problem))
            }
        }
    }

    fn has_the_project(&mut self, id: String, workspace_id: String, name: Option<String>) -> bool {
        let Where::Here(chosen) = &mut self.at else {
            return false;
        };
        let PlaceKind::New { project, workspace } = &chosen.place.kind else {
            return false;
        };
        let workspace_name = match workspace {
            NewWorkspace::There { id, name } if *id == workspace_id => name.clone(),
            NewWorkspace::Named(name) => name.clone(),
            NewWorkspace::There { .. } | NewWorkspace::Missing => return false,
        };
        let name: Arc<str> = name.map_or_else(
            || project_name(project, self.name.text.as_str().trim()).into(),
            Arc::from,
        );
        // Change just the placement. Re-selecting it through the picker could reset choices the person already confirmed.
        chosen.place = Place {
            kind: PlaceKind::Project { id, head: None },
            name: name.clone(),
            workspace: InWorkspace::In {
                id: workspace_id,
                name: workspace_name,
            },
            folders: Vec::new(),
            has_own_folder: true,
        };
        self.register = Some(RegisterStatus::Made(name));
        true
    }

    fn hires(&mut self) {
        let Some((computer, words)) = self.computer().cloned().zip(self.words_of_the_hire()) else {
            return;
        };
        let text = words.to_string();
        let print = print(&text);
        let same = self
            .same_hire(print)
            .filter(|same| self.key() != Some(same));
        let is_there = |key: &String| self.known.get(key).is_some_and(|known| known.is_there);
        if let Some(same) = same.as_ref().filter(|same| is_there(same)) {
            // This very form was sent already, and the person doesn't know it.
            return self.shows_the_hire(same);
        }
        let mut refusals = self.refusals_at(&computer, print);
        let mut key = key_of(&self.id, &computer, &text, refusals);
        // A form from before a refusal walks past the keys that are used up as far as somebody has told it of them. The others it tries
        // again, and the computer repeats the refusal.
        while (self.known.get(&key)).is_some_and(|known| known.now.is_refused_for_good()) {
            refusals += 1;
            key = key_of(&self.id, &computer, &text, refusals);
        }
        let last = self.last.take();
        // The person can have changed something and changed it back. Then it's the old key once more, with all that is known about it.
        let standing = (self.known.get(&key).map(|known| &known.now.standing)).or(last
            .as_ref()
            .filter(|last| last.key == key)
            .map(|last| &last.standing));
        let standing = match standing.cloned().unwrap_or_default() {
            // The app can have sent it after the moment out of which the form has come back.
            Standing::Free if self.is_restored => Standing::MayHaveHired,
            standing => standing,
        };
        let instead_of = last.and_then(|last| match last.key == key {
            true => last.instead_of,
            // If the last hire was never written down, the line of the hire before that one is still there.
            false => Some(last.instead_of.unwrap_or(last.key)),
        });
        // It can have its own old key again, and nothing takes the place of itself.
        let instead_of = instead_of.filter(|old| *old != key);
        if let Some(old) = instead_of.as_ref().and_then(|old| self.known.get_mut(old)) {
            old.is_there = false;
        }
        let mut params = json!({ "request_key": key });
        if let (Some(params), Value::Object(words)) = (params.as_object_mut(), words) {
            params.extend(words);
        }
        let params = params.to_string();
        self.facts = Arc::new(HireFacts::read(&params));
        self.now = Some(under_way(&standing));
        self.last = Some(Last {
            key: key.clone(),
            computer: computer.clone(),
            print,
            refusals,
            standing: standing.clone(),
            instead_of: instead_of.clone(),
        });
        self.is_hiring = true;
        self.actions.push(Action::Hire(HireRequest {
            key,
            computer,
            params,
            standing,
            instead_of,
        }));
    }

    fn refusals_at(&self, computer: &ComputerKey, print: u64) -> u32 {
        let its = self.refusals.get(&(computer.clone(), print));
        its.copied().unwrap_or_default()
    }

    /// Everything that the hire carries, but for the key. `None` if something is missing.
    ///
    /// The computer compares a repeated request with the first one. So the same form has to give the same words each time.
    pub(crate) fn words_of_the_hire(&self) -> Option<Value> {
        let (provider, model) = self.model.as_ref()?;
        let proposed = self.proposal.as_ref().map(|proposed| &proposed.proposal);
        let name = self.name.text.as_str().trim();
        let purpose = self.purpose.text.as_str().trim();
        let mut words = json!({
            "name": name,
            "tag": proposed.and_then(Proposal::tag).unwrap_or(name),
            "placement": self.placement(proposed)?,
            "persona": self.persona_as_sent(proposed)?,
            "harness": &*self.harness,
            "model": { "provider": &**provider, "model": &**model },
            "purpose": (!purpose.is_empty()).then_some(purpose),
            "avatar": {
                "type": &*self.creature.kind,
                "version": self.creature.version,
                "genome": hex(&self.creature.genome()),
            },
        });
        if let Some(Proposed {
            question, proposal, ..
        }) = &self.proposal
        {
            words["proposal"] = question.as_str().into();
            if let Some(folder) = proposal.starts_in() {
                words["start_folder"] = (&**folder).into();
            }
            if self.persona == Pick::Proposed {
                if let Some(changes) = proposal.configuration() {
                    words["configuration"] = changes;
                }
                // Without it the computer would take whatever has this name by now. A written persona is in the request itself.
                if let (Some(Persona::Package { .. }), Some(digest)) = (
                    proposal.persona(),
                    proposal
                        .decision()
                        .get("persona_digest")
                        .and_then(Value::as_str),
                ) {
                    words["persona_digest"] = digest.into();
                }
            }
        }
        Some(words)
    }

    fn placement(&self, proposed: Option<&Proposal>) -> Option<Value> {
        let place = self.place()?;
        if matches!(place.kind, PlaceKind::New { .. }) {
            return None;
        }
        let of_the_proposal = proposed.and_then(|its| its.decision().get("placement").cloned());
        let mut placement = of_the_proposal.unwrap_or_else(|| match &place.kind {
            PlaceKind::Project { id, head: Some(_) } => json!({ "project_id": id, "hire": true }),
            // With `hire` the computer looks for a head. Without it, the new one becomes the head.
            PlaceKind::Project { id, head: None } => json!({ "project_id": id }),
            PlaceKind::Workspace { id, .. } => {
                json!({ "role": "workspace_head", "workspace_id": id })
            }
            PlaceKind::New { .. } => Value::Null,
        });
        if let Some(members) = placement.as_object_mut().filter(|_| place.is_workspace()) {
            match &self.reports_to {
                Some(head) => members.insert("reports_to".into(), head.as_str().into()),
                None => members.shift_remove("reports_to"),
            };
        }
        Some(placement)
    }

    fn persona_as_sent(&self, proposed: Option<&Proposal>) -> Option<Value> {
        Some(match &self.persona {
            Pick::Everywhere => EVERYWHERE.into(),
            Pick::Chosen(id) => id.as_str().into(),
            Pick::Proposed => proposed?.decision().get("persona")?.clone(),
        })
    }

    fn hears_of_a_hire(&mut self, key: String, known: Known) {
        let now = &known.now;
        if let Some(last) = self.last.as_mut().filter(|last| last.key == key) {
            last.standing = now.standing.clone();
            if known.is_there {
                last.instead_of = None;
            }
            if now.is_refused_for_good() {
                let at = (last.computer.clone(), last.print);
                let refusals = self.refusals.entry(at).or_default();
                *refusals = (*refusals).max(last.refusals + 1);
            }
            self.now = Some(now.clone());
        }
        self.known.insert(key, known);
    }

    /// The hire that came from a form with just these words for this computer, if it can go on, or if it has ended and may have left a Fonso behind.
    /// One that the computer has refused for good is none.
    fn same_hire(&self, print: u64) -> Option<String> {
        let is_it = |known: &Known| {
            let is_over = matches!(
                known.now.stage,
                Stage::Rests(Heard::Started { .. } | Heard::Abandoned { .. })
            );
            self.is_from(&known.computer)
                && known.facts.print == print
                && (is_over || !known.now.standing.needs_another_key())
        };
        let own = self.key().and_then(|key| self.known.get_key_value(key));
        let mut all = own.into_iter().chain(&self.known);
        let (key, _) = all.find(|(_, known)| is_it(known))?;
        Some(key.clone())
    }

    /// This hire is the one of the form, and its page stands in front from now on.
    fn shows_the_hire(&mut self, key: &str) {
        let Some(known) = self.known.get(key).cloned() else {
            return;
        };
        let Known {
            computer,
            facts,
            now,
            ..
        } = known;
        self.last = Some(Last {
            key: key.to_owned(),
            print: facts.print,
            refusals: self.refusals_at(&computer, facts.print),
            computer,
            standing: now.standing.clone(),
            instead_of: None,
        });
        self.facts = facts;
        self.now = Some(now);
        self.is_hiring = true;
    }

    /// The person has seen how this hire has ended. Its line goes, unless only its key can find out whether somebody was hired.
    fn has_seen(&mut self, key: &str) {
        self.actions.push(Action::Seen(key.to_owned()));
        if let Some(known) = self.known.get_mut(key) {
            known.is_there &= !matches!(known.now.standing, Standing::Free | Standing::Settled);
        }
    }

    fn goes_back(&mut self) {
        let page = self.hire_page().filter(|page| page.offers.back);
        let (Some(_), Some(key)) = (page, self.key().map(str::to_owned)) else {
            return;
        };
        self.has_seen(&key);
        self.is_hiring = false;
        if let Some(HireNow {
            stage: Stage::Rests(Heard::Refused { why, .. }),
            ..
        }) = self.now.take()
            && why.is("model_not_offered")
        {
            self.reads_the_models();
        }
    }

    // The page.

    fn heads(&self) -> &[Asker] {
        match self.place().map(|place| &place.kind) {
            Some(PlaceKind::Workspace { heads, .. }) => heads,
            Some(PlaceKind::Project { .. } | PlaceKind::New { .. }) | None => &[],
        }
    }

    fn proposed_persona_id(&self) -> Option<&str> {
        self.proposal.as_ref()?.proposal.persona()?.id()
    }

    fn persona_id(&self) -> Option<String> {
        match &self.persona {
            Pick::Everywhere => Some(EVERYWHERE.to_owned()),
            Pick::Chosen(id) => Some(id.clone()),
            Pick::Proposed => self.proposed_persona_id().map(str::to_owned),
        }
    }

    fn can(&self) -> Result<(), NotYet> {
        let name = self.name.text.as_str().trim();
        let is_missing = |proposed: &Proposed| proposed.missing.is_some();
        if !self.is_free() {
            Err(NotYet::Hiring)
        } else if self.is_checking || self.purpose_is_waiting {
            Err(NotYet::Checking)
        } else if self.purpose_is_too_long() {
            Err(NotYet::PurposeTooLong)
        } else if self.place().is_none() {
            Err(NotYet::PlaceMissing)
        } else if matches!(self.new_place(), Some((_, NewWorkspace::Missing))) {
            Err(NotYet::WorkspaceMissing)
        } else if self.persona == Pick::Proposed && self.proposal.as_ref().is_some_and(is_missing) {
            Err(NotYet::ProposalMissing)
        } else if name.is_empty() {
            Err(NotYet::NameMissing)
        } else if name.chars().count() > NAME {
            Err(NotYet::NameTooLong)
        } else if self.new_place().is_some_and(|(project, workspace)| {
            !valid_name(project_name(project, name))
                || matches!(workspace, NewWorkspace::Named(name) if !valid_name(name))
        }) {
            Err(NotYet::ProjectName)
        } else if self.needs_purpose() && self.purpose.text.as_str().trim().is_empty() {
            Err(NotYet::PurposeMissing)
        } else if self.model.is_none() {
            Err(NotYet::ModelMissing)
        } else if !self.has_picture {
            Err(NotYet::PictureMissing)
        } else {
            Ok(())
        }
    }

    /// Only whoever is put under the head of a project has to be told what for.
    fn needs_purpose(&self) -> bool {
        let kind = self.place().map(|place| &place.kind);
        matches!(kind, Some(PlaceKind::Project { head: Some(_), .. }))
    }

    /// The names of what the form itself knows.
    fn names(&self) -> Names {
        let mut names = Names::default();
        for runner in runners_at(&self.at) {
            (names.runners).insert(runner.harness.to_string(), runner.name.clone());
        }
        for model in &self.models {
            let id = format!("{}/{}", model.provider, model.model);
            names.models.insert(id, model.name.clone());
        }
        let mut knows = |head: &Asker| {
            names.fonsos.insert(head.fonso.clone(), head.clone());
        };
        match self.place().map(|place| &place.kind) {
            Some(PlaceKind::Project {
                id,
                head: Some(head),
            }) => {
                knows(head);
                names.heads = BTreeMap::from([(id.clone(), head.fonso.clone())]);
            }
            Some(PlaceKind::Workspace { heads, .. }) => heads.iter().for_each(knows),
            Some(PlaceKind::Project { head: None, .. } | PlaceKind::New { .. }) | None => {}
        }
        names
    }

    fn hire_page(&self) -> Option<HirePage> {
        if !self.is_hiring {
            return None;
        }
        let standing = self.last.as_ref().map(|last| last.standing.clone());
        let now = self.now.clone();
        // After a start of the app, nobody has said yet how it stands.
        let now = now.unwrap_or_else(|| under_way(&standing.unwrap_or_default()));
        Some(HirePage::of(&self.facts, &now, &self.names()))
    }

    /// The title of the proposal's persona, when it isn't one of the choices.
    fn proposed_persona(&self) -> Option<Arc<str>> {
        match self.proposal.as_ref()?.proposal.persona()? {
            Persona::Written(written) => Some(written.title.clone()),
            Persona::Reference(id) | Persona::Package { package: id, .. } => {
                let is_a_choice = self.personas.iter().any(|choice| choice.id == *id);
                (!is_a_choice).then(|| id.as_str().into())
            }
        }
    }

    fn persona_now(&self) -> PersonaNow {
        let id = self.persona_id();
        let choice = (self.personas.iter()).find(|choice| Some(&choice.id) == id.as_ref());
        let is_proposed = self.persona == Pick::Proposed;
        let title = match (choice, &self.persona) {
            (Some(choice), _) => Some(choice.title.clone()),
            (None, Pick::Everywhere) => None,
            (None, Pick::Proposed) => self.proposed_persona(),
            (None, Pick::Chosen(id)) => Some(id.as_str().into()),
        };
        PersonaNow {
            title,
            from: choice.and_then(|choice| choice.from.clone()),
            is_proposed,
        }
    }

    fn shows(&self) -> FormPage {
        let proposed = self.proposal.as_ref().map(|proposed| &proposed.proposal);
        let is_chosen = |provider: &Arc<str>, model: &Arc<str>| {
            (self.model.as_ref()).is_some_and(|(its, one)| (its, one) == (provider, model))
        };
        let models = self.models.iter().map(|model| ModelRow {
            is_chosen: is_chosen(&model.provider, &model.model),
            model: model.clone(),
        });
        let models: Vec<_> = models.collect();
        let named = models.iter().find(|row| row.is_chosen);
        let named = named.map(|row| row.model.name.clone());
        let word = || self.model.as_ref().map(|(_, model)| model.clone());
        let persona = self.persona_id();
        let can_choose = self.personas.iter().any(|choice| choice.can_be_chosen);
        let tag = proposed.and_then(Proposal::tag);
        FormPage {
            number: self.page.number,
            place: self.place().cloned(),
            workspace: match &self.at {
                Where::Nowhere => None,
                Where::Workspace(its) => Some(its.clone()),
                Where::Here(chosen) => Some(chosen.place.workspace.clone()),
            },
            computer: self.chosen().map(|chosen| chosen.computer_name.clone()),
            purpose: self.purpose.clone(),
            needs_purpose: self.needs_purpose(),
            name: self.name.clone(),
            known_as: tag
                .filter(|tag| *tag != self.name.text.as_str().trim())
                .map(Into::into),
            persona: self.persona_now(),
            personas: (self.personas.iter())
                .filter(|_| can_choose)
                .map(|choice| PersonaRow {
                    persona: choice.clone(),
                    is_chosen: Some(&choice.id) == persona.as_ref(),
                })
                .collect(),
            proposed_persona: self.proposed_persona(),
            made_of: self.made_of,
            preview: self
                .made_of
                .and(persona.as_deref())
                .map(|selector| PersonaPreview {
                    selector: selector.into(),
                    info: self
                        .personas
                        .iter()
                        .find(|choice| choice.id == selector)
                        .map(|choice| choice.info.clone()),
                }),
            changes: proposed
                .filter(|_| self.persona == Pick::Proposed)
                .map(|proposal| proposal.changes().to_vec())
                .unwrap_or_default(),
            reports_to: self.is_for_a_workspace().then(|| ReportsTo {
                now: self.reports_to.clone(),
                heads: self.heads().to_vec(),
            }),
            runners: (runners_at(&self.at).iter())
                .map(|runner| RunnerRow {
                    runner: runner.clone(),
                    is_chosen: runner.harness == self.harness,
                })
                .collect(),
            model: named.or_else(word),
            models,
            models_empty: self.models_empty.clone(),
            creature: self.creature.fingerprint(),
            has_picture: self.has_picture,
            folders: match proposed.and_then(Proposal::starts_in) {
                Some(folder) => vec![folder.clone()],
                None => (self.place())
                    .map(|place| place.folders.clone())
                    .unwrap_or_default(),
            },
            is_proposed: self.proposal.is_some(),
            can: self.can(),
            hire: self.hire_page(),
            register: self.register.clone(),
        }
    }

    fn finish(&mut self) -> Output {
        self.replaces_a_kind_that_has_gone();
        if self.purpose_is_done() && !self.said.is_empty() {
            self.purpose.text = Words::default();
            self.purpose.number += 1;
            self.said.clear();
        }
        let mut page = self.shows();
        // What the screen has reported itself is no news for it.
        for (old, new) in [
            (&mut self.page.purpose, &page.purpose),
            (&mut self.page.name, &page.name),
        ] {
            if old.number == new.number {
                old.text = new.text.clone();
            }
        }
        let has_changed = page != self.page;
        if has_changed {
            page.number += 1;
        }
        if std::mem::take(&mut self.has_changed_by_itself) {
            self.values_since = page.number;
        }
        self.page = page;
        Output {
            actions: std::mem::take(&mut self.actions),
            has_changed,
        }
    }
}

fn purpose_length(text: &Words) -> usize {
    text.as_str().trim().chars().count()
}

/// What a form begins with, new or out of the saved state.
pub(crate) struct Parts {
    pub id: [u8; 32],
    pub at: Where,
    pub proposal: Option<Proposed>,
    pub purpose: Words,
    pub name: Words,
    pub made_name: Option<String>,
    pub persona: Pick,
    pub harness: Arc<str>,
    pub model: Option<(Arc<str>, Arc<str>)>,
    pub reports_to: Option<FonsoId>,
    pub creature: Creature,
    pub wish: Wish,
    pub last: Option<Last>,
    pub refusals: BTreeMap<(ComputerKey, u64), u32>,
    pub is_hiring: bool,
    pub now: Option<HireNow>,
}

fn under_way(standing: &Standing) -> HireNow {
    HireNow {
        standing: standing.clone(),
        stage: Stage::Hiring {
            waits_for_computer: false,
        },
    }
}

fn is_line_break(sign: char) -> bool {
    matches!(sign, '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

fn chosen_at(at: &Where) -> Option<&Chosen> {
    match at {
        Where::Here(chosen) => Some(chosen),
        Where::Nowhere | Where::Workspace(_) => None,
    }
}

fn runners_at(at: &Where) -> &[Runner] {
    chosen_at(at).map_or(&[], |chosen| &chosen.runners)
}

fn made_name(at: &Where) -> String {
    let made = chosen_at(at).map(|chosen| suggested_name(&chosen.place, &chosen.taken_names));
    made.unwrap_or_default()
}

/// The name of the head with the next free number, from 2 on: "Juniper-2". A new head gets none, because nobody stands
/// above it who it could be named after.
fn suggested_name(place: &Place, taken: &[Arc<str>]) -> String {
    let PlaceKind::Project {
        head: Some(head), ..
    } = &place.kind
    else {
        return String::new();
    };
    let Some(head) = &head.name else {
        return String::new();
    };
    let taken: Vec<_> = taken.iter().map(|name| name.to_lowercase()).collect();
    // One of these is free, because there are more of them than names.
    let mut names = (2..=taken.len() + 2).map(|number| {
        let number = format!("-{number}");
        let head: String = head.chars().take(NAME - number.len()).collect();
        head + &number
    });
    names
        .find(|name| !taken.contains(&name.to_lowercase()))
        .unwrap_or_default()
}

/// A print of the parts of a proposal that can be long.
pub(crate) fn print_of_the_long_parts(decision: &Value) -> u64 {
    let part = |name| decision.get(name).unwrap_or(&Value::Null).to_string();
    print(&(part("persona") + "\n" + &part("configuration")))
}

/// A number made from a text, by which the same text is recognized again. It's written down, so it has to come out the same in every
/// version of the app, which Rust's own hasher doesn't promise. This is the hash FNV-1a. It protects nothing.
pub(crate) fn print(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |print, byte| {
        (print ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
