//! Joins [`phone_makeup`], what a Fonso is made of, to the core: its tools, flows and skills, the plugins that it may use, and what it
//! may read on its computer.
//!
//! The crate has one object for each Fonso. **It belongs to the computer that the Fonso was on when its page opened,** and it stays until
//! the end of a step of a save has come, also when the page was closed long before.
//!
//! Two things that the crate wants to be told are asked for here. Which flows run for the Fonso comes from a second crate,
//! [`phone_automations`], with the question of the page of the automations. By whom the chat is run is one question to Fonsos and Projects.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::sync::Arc;

use phone_automations::{Automations, Card, NamePart, Note, Reaching, Standing};
use phone_changes::{PublishPermission, Revoke};
use phone_feature::causes::{self, Trouble, Wanted};
use phone_feature::{
    Call, Change, ChatOf, Computer, ComputerKey, ComputerName, Event, Face, Facts, Failure,
    Feature, Fonso, FonsoId, LONGEST_CHECK, Lane, Millis, NotHere, Now, Number, Numbers, Offer,
    Order, PageNumber, Portrait, PortraitSize, Random, Reach, Sentence, Session, SignEnd,
    SigningHere, Tap, TapEnd, Whose,
};
use phone_makeup::{
    AskId, Bar, Came, Chat, Do, End, Event as Its, Frame, InProject, Key, Makeup as Rules,
    Order as Wants, Page as Rows, Place, QuestionId, Read, RefusedAt, RunningFlow, RunningFlows,
    SheetNames, SignSheet, SigningId, StepId, Summary, Tab, ToolPage, Update, phone_signed,
    unknown_refusals,
};
use phone_wire::services::{BASAL, CEREBELLUM, CINGULATE, ENTORHINAL, PLEXUS, PREFRONTAL};
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::automations::workspace_of;

const WATCH: &str = "agent.configuration_watch";
const RUNNER: &str = "agent.session_for_harness";
const FLOWS: &str = "flow.overview";
const TEMPLATES: &str = "flow.templates";
const PREPARE: &str = "plugin_access.prepare";
/// How a computer refuses what it doesn't know. The rules hear the same of one that has said before that it doesn't offer it.
const NOT_OFFERED: &str = "unknown_method";

const SECOND: Millis = 1_000;
/// Setup has to rest in front for so long. Somebody who only passes it asks for nothing.
const RESTS: Millis = 300;
/// What has failed, and what nobody knows, is read again so often.
const AGAIN: Millis = 30 * SECOND;
/// So long a question waits for a session, and for the word that its service is there.
const HOLDS: Millis = 20 * SECOND;
/// The patience for the two questions that aren't the crate's.
const PATIENCE: Millis = 20 * SECOND;
/// The pause before a watch that has ended is opened again. Each further one is twice as long, up to five times.
const PAUSE: Millis = SECOND;
const DOUBLED: u32 = 5;

/// The program that runs its chats by itself. Fonsos and Projects never records by whom such a chat is run.
const OWN: &str = "broca";

type Orders = Vec<Order<OpenMakeup, MakeupPage>>;

/// Opens what a Fonso is made of.
#[derive(Clone, PartialEq, Eq)]
pub struct OpenMakeup {
    /// Whose.
    pub fonso: FonsoId,
    /// The tab in front. `None` while only Setup is there with its row that leads to the page: then nothing but the numbers of that row
    /// is read, and [`OnMakeup::Opens`] opens the page.
    pub tab: Option<Tab>,
    /// What [`MakeupPage::draft`] had last, from Android's saved state. A draft for another Fonso or another computer is none.
    pub draft: Option<Vec<u8>>,
}

/// Of the draft only its size, because it can hold the names of calendars and people.
impl fmt::Debug for OpenMakeup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut shown = f.debug_struct("OpenMakeup");
        shown.field("fonso", &self.fonso).field("tab", &self.tab);
        shown.field("draft", &self.draft.as_ref().map(Vec::len));
        shown.finish()
    }
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnMakeup {
    /// They tap the row of Setup, and the page opens with this tab.
    Opens(Tab),
    /// They go back from the page to Setup.
    Leaves,
    /// Another tab comes to the front.
    Shows(Tab),
    /// The page of a single tool opens, by its tag, or closes with `None`.
    OpensTool(Option<Arc<str>>),
    /// They change something. Nothing of it leaves before "Save".
    Changes(phone_makeup::Tap),
    /// They open or close what an ability may reach.
    OpensAbility {
        /// The ability.
        id: Arc<str>,
        /// Whether it's open now.
        is_open: bool,
    },
    /// They search in a list of an ability.
    Searches {
        /// The ability.
        ability: Arc<str>,
        /// The list.
        section: Arc<str>,
        /// The whole text. An empty one shows everything.
        text: Arc<str>,
    },
    /// "Save".
    Save,
    /// "Allow" on the sheet with this id, and Android asks who they are. Nothing happens as long as [`MakeupPage::cannot_sign`] has a
    /// reason.
    Signs(QuestionId),
    /// They close the sheet with this id. Everything that they have changed stays marked, and nothing of it has gone out.
    ClosesSheet(QuestionId),
    /// "Discard", after the question.
    Discard,
}

/// The page, or only the row of Setup.
#[derive(Clone, PartialEq)]
pub struct MakeupPage {
    /// Whose it is.
    pub fonso: Whom,
    /// What the computer says about this Fonso's persona.
    pub persona: Option<phone_wire::PersonaInfo>,
    /// The persona change that is waiting for the next refresh, when the computer has reported it.
    pub persona_change: Option<phone_makeup::PersonaChange>,
    /// The computer that has said everything here. `None` while nobody knows where the Fonso is, and when that computer isn't paired any
    /// more.
    pub computer: Option<MadeOn>,
    /// The numbers for the row of Setup. `None` until they are read.
    pub summary: Option<Summary>,
    /// What stands around the rows. `None` while the page isn't open, or while nobody knows where the Fonso is.
    pub frame: Option<Arc<Frame>>,
    /// The rows of the tab in front.
    pub rows: Option<Arc<Rows>>,
    /// The page of a single tool that lies over them.
    pub tool: Option<OpenTool>,
    /// What stands at the bottom.
    pub bar: Option<Arc<Bar>>,
    /// The sheet that lies over all of it when plugins can count on all computers. The same one as for "Confirm…" on the page of the
    /// permissions.
    pub sheet: Option<Arc<SignSheet>>,
    /// Why this phone can't sign at the moment what stands on the sheet, with the same sentences as on a signed card. Then the sheet has
    /// no button. `None` when it can, and without a sheet.
    pub cannot_sign: Option<NotHere>,
    /// The card of each flow that runs, with the id of its row in its key. **The name of a flow can have a moment in it, and only the
    /// name on the card has that:** the screen writes it in the phone's own zone. The key opens the flow's own page.
    pub running: Arc<[Arc<Card>]>,
    /// The Fonsos to whom these flows belong, each once.
    pub owners: Arc<[Whom]>,
    /// More about refused changes, where the page says only that they weren't saved and the service has said why.
    pub refused: Arc<[MakeupRefused]>,
    /// What the screen gives to Android's saved state, each time anew. `None` deletes what is there.
    pub draft: Option<Vec<u8>>,
}

/// Without the rows and with only the size of the draft, because both can hold the names of calendars and people.
impl fmt::Debug for MakeupPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut shown = f.debug_struct("MakeupPage");
        shown.field("fonso", &self.fonso.id);
        shown.field("computer", &self.computer);
        shown.field("summary", &self.summary);
        shown.field("place", &self.frame.as_ref().map(|its| its.place));
        shown.field("tab", &self.rows.as_ref().map(|its| its.tab));
        shown.field("rows", &self.rows.as_ref().map(|its| its.lines.len()));
        shown.field("changes", &self.bar.as_ref().map(|its| its.changes));
        let state = self.sheet.as_ref().map(|its| its.sheet.state);
        shown.field("sheet", &state);
        shown.field("running", &self.running.len());
        shown.field("draft", &self.draft.as_ref().map(Vec::len));
        shown.finish()
    }
}

/// A Fonso with its face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Whom {
    /// Its id.
    pub id: FonsoId,
    /// Its name, if some computer has said it.
    pub name: Option<Arc<str>>,
    /// Its face: in the size of a head for the one whose page it is, and of a row for the owner of a flow.
    pub face: Face,
}

/// Why a change was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MakeupRefused {
    /// Where the refusal stands.
    pub at: RefusedAt,
    /// Why.
    pub trouble: Trouble,
}

/// The computer that a page is from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeOn {
    /// Its name.
    pub name: Arc<ComputerName>,
    /// Whether it answers.
    pub reach: Reach,
}

/// The open page of a single tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenTool {
    /// The tag that it was opened with.
    pub tag: Arc<str>,
    /// The page. `None` when the computer doesn't list the tool, or not any more.
    pub page: Option<Arc<ToolPage>>,
}

/// What a number of ours stands for. Every object of the crate counts from 1, so each id has the number of its object beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    Read(u64, AskId),
    Step(u64, StepId),
    Sign(u64, SigningId),
    Watch(u64),
    Runner(u64),
    Flows(u64, phone_automations::AskId),
}

/// The feature: the open page, and everything whose save hasn't ended.
#[derive(Debug)]
pub struct Makeup {
    random: Random,
    numbers: Numbers<Ordered>,
    page: Option<Opened>,
    /// Of pages that were closed while a step was out.
    settling: Vec<Made>,
    last: u64,
}

#[derive(Debug)]
struct Opened {
    number: PageNumber,
    fonso: FonsoId,
    tab: Option<Tab>,
    /// The draft from before the end of the app, until it's known where the Fonso is.
    draft: Option<Vec<u8>>,
    /// `None` until that is known.
    made: Option<Made>,
    portraits: Vec<Portrait>,
    shown: Option<MakeupPage>,
}

/// Everything that one event needs.
struct Turn<'a> {
    facts: &'a Facts,
    now: Now,
    numbers: &'a mut Numbers<Ordered>,
    orders: Orders,
}

impl Turn<'_> {
    fn asks(&mut self, what: Ordered, session: Session, call: Call, patience: Millis) -> Number {
        let number = self.numbers.give(what);
        self.orders.push(Order::Ask {
            number,
            session,
            call,
            patience,
        });
        number
    }

    fn forgets(&mut self, number: Number) {
        self.numbers.take(number);
        self.orders.push(Order::Forget(number));
    }
}

/// A question of the crate that can't leave yet.
#[derive(Debug)]
struct Held {
    read: Read,
    until: Millis,
}

/// A question that has left.
#[derive(Debug)]
struct Out {
    number: Number,
    session: Session,
    read: Read,
}

/// The watch over the configuration.
#[derive(Debug, Default)]
struct Watching {
    is_wanted: bool,
    number: Option<Number>,
    again_at: Option<Millis>,
    in_vain: u32,
}

/// By whom the Fonso's chat is run.
#[derive(Debug, Default)]
struct Runner {
    /// The program and the session that this is about.
    of: Option<(String, String)>,
    runner: Option<Arc<str>>,
    /// The question that is out, and what it's about: the chat can become another one before the answer.
    asked: Option<(Number, (String, String))>,
    /// It was asked for, and it's not yet time to do that again.
    has_asked: bool,
}

/// One object of the crate, and what it needn't know.
#[derive(Debug)]
struct Made {
    nth: u64,
    fonso: FonsoId,
    computer: ComputerKey,
    rules: Rules,

    /// The session that the rules were told of last.
    session: Option<Session>,
    /// Something was asked in an earlier session or given up. Only then a new session means that it has to be read anew.
    has_past: bool,
    is_in_front: bool,
    place: Place,
    belongs: (InProject, Option<Chat>),

    held: Vec<Held>,
    out: BTreeMap<AskId, Out>,
    has_step_out: bool,
    watching: Watching,
    runner: Runner,
    flows: Flows,

    /// `None` while only the row of Setup is there.
    tab: Option<Tab>,
    rests_at: Option<Millis>,
    has_rested: bool,
    again_at: Option<Millis>,
    /// When a signed permission goes once more to a service that didn't know the key yet.
    waited_at: Option<Millis>,
    /// What the rules were told last for the sheet.
    names: Option<SheetNames>,

    summary: Option<Summary>,
    frame: Option<Arc<Frame>>,
    rows: Option<Arc<Rows>>,
    tool: Option<OpenTool>,
    bar: Option<Arc<Bar>>,
    sheet: Option<Arc<SignSheet>>,
}

impl Made {
    fn new(
        nth: u64,
        fonso: &Fonso,
        computer: &Computer,
        draft: Option<&[u8]>,
        now: Now,
        facts: &Facts,
    ) -> Self {
        let mut runner = Runner::default();
        runner.is_about(chat_of(fonso, &computer.key));
        let belongs = (project_of(fonso), runner.chat());
        let its = phone_makeup::Fonso {
            id: fonso.id.as_str().into(),
            computer: computer.key.as_str().into(),
            project: belongs.0.clone(),
            chat: belongs.1.clone(),
        };
        Self {
            nth,
            fonso: fonso.id.clone(),
            computer: computer.key.clone(),
            rules: Rules::new(its, draft),
            session: None,
            has_past: false,
            // A new object of the crate takes the app to be in front. If it isn't, `looks_at` says so right behind.
            is_in_front: true,
            place: Place::Here,
            belongs,
            held: Vec::new(),
            out: BTreeMap::new(),
            has_step_out: false,
            watching: Watching::default(),
            runner,
            flows: Flows::new(computer, &fonso.id),
            tab: None,
            rests_at: facts.in_front.then_some(now.steady + RESTS),
            has_rested: false,
            again_at: facts.in_front.then_some(now.steady + AGAIN),
            waited_at: None,
            names: None,
            summary: None,
            frame: None,
            rows: None,
            tool: None,
            bar: None,
            sheet: None,
        }
    }

    /// Gives an event to the rules, and does what they want. Questions leave later, in [`goes_on`](Self::goes_on).
    fn tells(&mut self, event: Its<'_>, turn: &mut Turn<'_>) {
        let mut wants = VecDeque::from(self.rules.handle(event, turn.now.real));
        while let Some(want) = wants.pop_front() {
            match want {
                Wants::Read(read) => self.held.push(Held {
                    // Nobody waits longer for a session than for the answer.
                    until: turn.now.steady + HOLDS.min(read.time),
                    read,
                }),
                Wants::Sign(id, bytes) => {
                    let number = turn.numbers.give(Ordered::Sign(self.nth, id));
                    turn.orders.push(Order::Sign {
                        number,
                        bytes: bytes.0,
                        sentence: Sentence::ConfirmsPermission,
                    });
                }
                Wants::EndSign(id) => {
                    let its = turn.numbers.take_its(&Ordered::Sign(self.nth, id));
                    turn.orders.extend(its.map(Order::Forget));
                }
                Wants::Wait(span) => self.waited_at = Some(turn.now.steady + span),
                Wants::Do(id, what) => match self.taps(id, what, turn) {
                    true => self.has_step_out = true,
                    false => {
                        let end = Its::Ended(id, End::NotSent);
                        wants.extend(self.rules.handle(end, turn.now.real));
                    }
                },
                Wants::Watch(is_wanted) => {
                    let before = std::mem::take(&mut self.watching);
                    if let Some(number) = before.number {
                        turn.forgets(number);
                    }
                    self.watching.is_wanted = is_wanted;
                }
                Wants::ReadFlows => self.flows.is_wanted = true,
            }
        }
        for update in self.rules.updates() {
            self.is_updated(update);
        }
    }

    fn is_updated(&mut self, update: Update) {
        match update {
            Update::Summary(summary) => self.summary = Some(summary),
            Update::Frame(frame) => self.frame = Some(Arc::new(frame)),
            Update::Page(page) => self.rows = Some(Arc::new(page)),
            Update::Rows(lines) => {
                let Some(rows) = &mut self.rows else { return };
                let mut new: BTreeMap<Key, _> =
                    lines.into_iter().map(|its| (its.key, its.row)).collect();
                for line in &mut Arc::make_mut(rows).lines {
                    if let Some(row) = new.remove(&line.key) {
                        line.row = row;
                    }
                }
            }
            Update::Tool(page) => {
                if let Some(tool) = &mut self.tool {
                    tool.page = page.map(Arc::new);
                }
            }
            Update::Bar(bar) => self.bar = Some(Arc::new(bar)),
            Update::Sheet(sheet) => self.sheet = sheet.map(Arc::new),
        }
    }

    /// The refusals for which the page has only a general sentence, in the words of their services.
    fn refused(&self, facts: &Facts) -> Arc<[MakeupRefused]> {
        let unknown = unknown_refusals(self.bar.as_deref(), self.rows.as_deref()).into_iter();
        let said = unknown.filter_map(|its| {
            let (service, reasons) = (its.service, its.reasons);
            Some(MakeupRefused {
                trouble: causes::say(facts, &self.computer, service, Wanted::Change, reasons)?,
                at: its.at,
            })
        });
        said.collect()
    }

    /// `false` when it can't go at all, because its computer isn't paired any more.
    fn taps(&self, id: StepId, what: Do, turn: &mut Turn<'_>) -> bool {
        let Some(computer) = turn.facts.computer_with_key(&self.computer) else {
            return false;
        };
        let change = match (what.service, what.operation) {
            (CINGULATE, operation @ ("permissions.revoke" | "fleet.record_publish")) => {
                // Changes to shared permissions take the same lane regardless of which page started them.
                let Ok(params) = RawValue::from_string(what.params) else {
                    return false;
                };
                let params = params.into();
                let tap = if operation == "permissions.revoke" {
                    phone_changes::Tap::Revoke(Revoke { params })
                } else {
                    phone_changes::Tap::PublishPermission(PublishPermission { params })
                };
                Change::Known(Box::new(tap))
            }
            _ => Change::Call {
                expects: &[],
                call: Call {
                    service: what.service,
                    operation: what.operation,
                    params: what.params,
                },
                lane: Lane::InTurn(what.lane),
                check: what.asks_the_person.then_some(LONGEST_CHECK),
            },
        };
        turn.orders.push(Order::Tap(Tap {
            number: turn.numbers.give(Ordered::Step(self.nth, id)),
            computer: computer.id,
            change,
            until: None,
        }));
        true
    }

    // What the facts say

    /// Tells the rules what is new in the facts.
    fn looks_at(&mut self, turn: &mut Turn<'_>) {
        let facts = turn.facts;
        self.names_everything(turn);
        self.looks_where_the_fonso_is(turn);
        if self.is_in_front != facts.in_front {
            self.is_in_front = facts.in_front;
            let soon = |span| facts.in_front.then_some(turn.now.steady + span);
            (self.rests_at, self.again_at) = (soon(RESTS), soon(AGAIN));
            self.tells(Its::InFront(facts.in_front), turn);
        }
        let computer = facts.computer_with_key(&self.computer);
        let session = computer.and_then(|its| its.session);
        if self.session != session {
            self.session = session;
            self.runner.has_asked = false;
            if session.is_some() && std::mem::replace(&mut self.has_past, true) {
                self.tells(Its::SessionUp, turn);
                if self.has_rested && self.tab.is_none() {
                    self.tells(Its::SetupRests, turn);
                }
            }
        }
    }

    /// What the sheet calls the computers and the Fonso, all of it from this phone.
    fn names_everything(&mut self, turn: &mut Turn<'_>) {
        let facts = turn.facts;
        let Some(computer) = facts.computer_with_key(&self.computer) else {
            return;
        };
        let own_names = facts.computers.iter().filter_map(|its| {
            Some(phone_signed::OwnName {
                machine_id: its.machine.as_deref()?.to_owned(),
                name: its.name.name.to_string(),
            })
        });
        let own_fonsos = facts.fonsos.iter().filter_map(|its| {
            Some(phone_signed::OwnFonso {
                agent_id: its.id.as_str().to_owned(),
                name: its.name_at_home.as_deref()?.to_owned(),
            })
        });
        let this = computer.machine.as_deref().map(str::to_owned);
        let names = SheetNames {
            computer: Arc::new(phone_makeup::ComputerName {
                key: computer.key.as_str().into(),
                name: computer.name.name.clone(),
                mark: computer.name.mark.clone(),
            }),
            fonso: (facts.fonso(&self.fonso)).and_then(|its| its.name_at_home.clone()),
            place: phone_signed::Place {
                this_computer: this.map_or(
                    phone_signed::ThisComputer::NotKnown,
                    phone_signed::ThisComputer::Known,
                ),
                // Nothing here is for a vault.
                this_vault: None,
                own_names: own_names.collect(),
                own_fonsos: own_fonsos.collect(),
            },
        };
        if self.names.as_ref() != Some(&names) {
            self.names = Some(names.clone());
            self.tells(Its::Names(names), turn);
        }
    }

    /// The person has said yes to this sheet.
    fn signs(&mut self, sheet: QuestionId, turn: &mut Turn<'_>) {
        let Some(computer) = turn.facts.computer_with_key(&self.computer) else {
            return;
        };
        let SigningHere::Ready(signer) = &computer.signing else {
            return;
        };
        let now = match computer.clock_ahead {
            Some(ahead) => phone_signed::Now {
                ms: turn.now.steady.saturating_add(ahead),
                by: phone_signed::Clock::Computer,
            },
            None => phone_signed::Now {
                ms: turn.now.real,
                by: phone_signed::Clock::Phone,
            },
        };
        let key = signer.key.clone();
        self.tells(Its::Signs { sheet, key, now }, turn);
    }

    fn cannot_sign(&self, facts: &Facts) -> Option<NotHere> {
        self.sheet.as_ref()?;
        match facts
            .computer_with_key(&self.computer)
            .map(|its| &its.signing)
        {
            Some(SigningHere::Ready(_)) => None,
            Some(SigningHere::Not(why)) => Some(why.clone()),
            None => Some(NotHere::Preparing),
        }
    }

    fn looks_where_the_fonso_is(&mut self, turn: &mut Turn<'_>) {
        let Some(fonso) = turn.facts.fonso(&self.fonso) else {
            return;
        };
        let on = fonso.on.and_then(|on| turn.facts.computer(on));
        let is_here = on.map(|on| on.key == self.computer);
        let place = match is_here {
            Some(false) => Place::Elsewhere,
            _ if fonso.chat == ChatOf::OutOfReach => Place::Elsewhere,
            _ if fonso.chat == ChatOf::Moving => Place::Moving,
            Some(true) => Place::Here,
            // Nobody knows where it is, so what was said last goes on.
            None => self.place,
        };
        if place != self.place && self.place != Place::Elsewhere {
            self.place = place;
            self.tells(Its::Runs(place), turn);
        }
        if (is_here, place) == (Some(true), Place::Here) {
            self.runner.is_about(chat_of(fonso, &self.computer));
            self.knows_where_it_belongs(project_of(fonso), turn);
        }
    }

    fn knows_where_it_belongs(&mut self, project: InProject, turn: &mut Turn<'_>) {
        let belongs = (project, self.runner.chat());
        if self.belongs != belongs {
            self.belongs = belongs.clone();
            let (project, chat) = belongs;
            self.tells(Its::Belongs { project, chat }, turn);
        }
    }

    /// Whether another object has to take the place of this one. **An open page stays with its computer,** says that the Fonso isn't there
    /// any more, and the person opens it on the other one. The row of Setup has nothing to say about that, so it goes with the Fonso. When
    /// the Fonso comes back to this computer, the rules stay as they are, because their draft is gone.
    fn is_over(&self, facts: &Facts) -> bool {
        let on = facts.fonso(&self.fonso).and_then(|its| its.on);
        let Some(on) = on.and_then(|on| facts.computer(on)) else {
            return false;
        };
        match on.key == self.computer {
            // While a step is out, what is read there says nothing yet.
            true => self.place == Place::Elsewhere && !self.has_step_out,
            false => self.tab.is_none(),
        }
    }

    // What leaves

    /// Everything that is due by now, and everything that has waited for a session.
    fn goes_on(&mut self, turn: &mut Turn<'_>) {
        let now = turn.now.steady;
        let is_due = move |at: &mut Millis| *at <= now;
        if self.rests_at.take_if(is_due).is_some() && self.tab.is_none() {
            self.has_rested = true;
            self.tells(Its::SetupRests, turn);
        }
        if self.again_at.take_if(is_due).is_some() {
            self.again_at = Some(now + AGAIN);
            self.runner.has_asked = false;
            match self.tab {
                Some(_) => self.tells(Its::Again, turn),
                None if self.has_rested => self.tells(Its::SetupRests, turn),
                None => {}
            }
        }
        self.watching.again_at.take_if(is_due);
        if self.waited_at.take_if(is_due).is_some() {
            self.tells(Its::Waited, turn);
        }
        self.reads(turn);
        self.watches(turn);
        self.asks_for_the_runner(turn);
        self.reads_the_flows(turn);
    }

    /// Lets the questions go that can. **In its first seconds a computer refuses what it offers a moment later,** and the page would show
    /// that refusal. So a question waits for the word that its service is there, but not for ever.
    fn reads(&mut self, turn: &mut Turn<'_>) {
        let facts = turn.facts;
        let its = facts.computer_with_key(&self.computer);
        let its = its.and_then(|its| Some((its, its.session?)));
        let now = turn.now.steady;
        if its.is_none() {
            let over: Vec<Held> = self.held.extract_if(.., |held| held.until <= now).collect();
            for held in over {
                self.has_past = true;
                self.tells(Its::Heard(held.read.id, Came::NoAnswer), turn);
            }
        }
        let Some((computer, session)) = its else {
            return;
        };
        for held in std::mem::take(&mut self.held) {
            let read = &held.read;
            let offer = computer.offers.of(read.service, read.operation);
            if offer == Offer::NotKnownYet && held.until > now {
                self.held.push(held);
                continue;
            }
            if offer == Offer::No && read.operation == PREPARE {
                let came = Came::Refused {
                    code: NOT_OFFERED,
                    detail: None,
                };
                self.tells(Its::Heard(read.id, came), turn);
                continue;
            }
            self.has_past = true;
            let read = held.read;
            let call = Call {
                service: read.service,
                operation: read.operation,
                params: read.params.clone(),
            };
            let number = turn.asks(Ordered::Read(self.nth, read.id), session, call, read.time);
            let out = Out {
                number,
                session,
                read,
            };
            self.out.insert(out.read.id, out);
        }
    }

    fn is_answered(&mut self, id: AskId, result: Result<Vec<u8>, Failure>, turn: &mut Turn<'_>) {
        let Some(out) = self.out.remove(&id) else {
            return;
        };
        if matches!(result, Err(Failure::Lost)) && self.session != Some(out.session) {
            // Not the computer is silent, only the way to it has ended. The question goes again as soon as there's another one.
            self.held.push(Held {
                read: out.read,
                until: turn.now.steady + HOLDS,
            });
            return;
        }
        let came = match &result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, detail, .. }) => Came::Refused {
                code,
                detail: detail.as_deref(),
            },
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Came::NoAnswer
            }
        };
        self.tells(Its::Heard(id, came), turn);
    }

    /// What this computer offers in its session.
    fn offers(&self, facts: &Facts, service: &str, operation: &str) -> Option<(Session, Offer)> {
        let its = facts.computer_with_key(&self.computer)?;
        Some((its.session?, its.offers.of(service, operation)))
    }

    /// Opens the watch if it's wanted and isn't there. An older computer doesn't have it, and then only the other readings bring news.
    fn watches(&mut self, turn: &mut Turn<'_>) {
        let watching = &self.watching;
        if !watching.is_wanted || watching.number.is_some() || watching.again_at.is_some() {
            return;
        }
        if let Some((session, Offer::Yes)) = self.offers(turn.facts, PREFRONTAL, WATCH) {
            let number = turn.numbers.give(Ordered::Watch(self.nth));
            self.watching.number = Some(number);
            turn.orders.push(Order::Watch {
                number,
                session,
                call: Call {
                    service: PREFRONTAL,
                    operation: WATCH,
                    params: json!({ "agentId": self.fonso.as_str() }).to_string(),
                },
            });
        }
    }

    fn watch_has_ended(&mut self, now: Now) {
        let watching = &mut self.watching;
        watching.number = None;
        let pause = PAUSE << watching.in_vain.min(DOUBLED);
        watching.in_vain += 1;
        watching.again_at = Some(now.steady + pause);
    }

    /// Only the tab with the memory needs it, and only for a project without a pack of its own. That is one question to know, too.
    fn asks_for_the_runner(&mut self, turn: &mut Turn<'_>) {
        let is_needed = self.tab == Some(Tab::Memory) && self.place == Place::Here;
        let runner = &self.runner;
        let is_known = runner.runner.is_some() || runner.asked.is_some() || runner.has_asked;
        let Some(chat) = runner.of.clone().filter(|_| is_needed && !is_known) else {
            return;
        };
        let (harness, session) = &chat;
        let params = json!({ "harness": harness, "session": session }).to_string();
        if let Some((session, Offer::Yes)) = self.offers(turn.facts, ENTORHINAL, RUNNER) {
            let call = Call {
                service: ENTORHINAL,
                operation: RUNNER,
                params,
            };
            let number = turn.asks(Ordered::Runner(self.nth), session, call, PATIENCE);
            (self.runner.asked, self.runner.has_asked) = (Some((number, chat)), true);
        }
    }

    fn has_a_runner(&mut self, result: Result<Vec<u8>, Failure>, turn: &mut Turn<'_>) {
        let asked = self.runner.asked.take().map(|(_, chat)| chat);
        if asked != self.runner.of {
            return;
        }
        let answer = result.ok();
        let answer = answer.and_then(|body| serde_json::from_slice::<Value>(&body).ok());
        let runner = answer.and_then(|answer| Some(answer["result"]["runner"].as_str()?.into()));
        self.runner.runner = runner;
        self.knows_where_it_belongs(self.belongs.0.clone(), turn);
    }

    /// The questions about the flows that run, while their tab is seen.
    fn reads_the_flows(&mut self, turn: &mut Turn<'_>) {
        if !self.flows.is_wanted {
            return;
        }
        let facts = turn.facts;
        let computer = facts.computer_with_key(&self.computer);
        self.flows
            .knows(&self.computer, computer, facts.fonso(&self.fonso), turn.now);
        let is_there = self.place != Place::Elsewhere;
        let is_seen = self.tab == Some(Tab::Flows) && self.is_in_front && is_there;
        self.flows.rules.set_shown(is_seen, clocks(turn.now));
        for order in self.flows.rules.orders(clocks(turn.now)) {
            // The rules were told of no watch, so they only ask, and only in a session.
            if let phone_automations::Order::Ask(ask) = order
                && let Some(session) = self.session
            {
                let call = Call {
                    service: BASAL,
                    operation: ask.operation,
                    params: ask.params,
                };
                let what = Ordered::Flows(self.nth, ask.id);
                let number = turn.asks(what, session, call, PATIENCE);
                let is_list = ask.operation == FLOWS;
                self.flows.asked.insert(ask.id, (number, is_list));
            }
        }
        if let Some(running) = self.flows.news(&self.computer) {
            self.tells(Its::Running(running), turn);
        }
    }

    // The page

    /// The person opens the page, or comes back to it.
    fn opens(&mut self, tab: Tab, turn: &mut Turn<'_>) {
        self.tab = Some(tab);
        self.tells(Its::Opens(tab), turn);
    }

    /// They go back to Setup. What it's still reading isn't lost, because they often come back.
    fn leaves(&mut self, turn: &mut Turn<'_>) {
        self.tells(Its::Closes, turn);
        self.tab = None;
        (self.frame, self.rows, self.tool, self.bar) = (None, None, None, None);
        self.sheet = None;
        // The row of Setup is in front now, and nobody has to wait for its numbers once more.
        self.has_rested = true;
    }

    /// Nobody sees anything of it any more. Everything that is out is forgotten, and waits in case the page opens again.
    fn closes(&mut self, turn: &mut Turn<'_>) {
        self.leaves(turn);
        for (_, out) in std::mem::take(&mut self.out) {
            turn.forgets(out.number);
            self.held.push(Held {
                read: out.read,
                until: turn.now.steady,
            });
        }
        if let Some((number, _)) = self.runner.asked.take() {
            turn.forgets(number);
        }
        self.runner.has_asked = false;
        self.flows.closes(turn);
    }

    /// The page of this Fonso opens again before the end of its save has come.
    fn is_reopened(&mut self, now: Now) {
        for held in &mut self.held {
            held.until = now.steady + HOLDS;
        }
    }

    fn wake_at(&self) -> Option<Millis> {
        let held = self.held.iter().map(|held| held.until);
        let others = [
            self.rests_at.filter(|_| self.tab.is_none()),
            self.again_at,
            self.watching.again_at,
            self.waited_at,
            self.flows.rules.wake_at(),
        ];
        held.chain(others.into_iter().flatten()).min()
    }
}

/// In which project the Fonso works. Its computer's row of it can say that it's in none. Nothing else does.
fn project_of(fonso: &Fonso) -> InProject {
    if let Some(id) = &fonso.project_id {
        return InProject::One(id.clone());
    }
    match fonso.row.as_deref() {
        Some(row) if !row.left_out.contains(&"project") => match &row.project {
            Some(project) => InProject::One(project.id.as_str().into()),
            None => InProject::None,
        },
        _ => InProject::NotKnown,
    }
}

/// The program and the session of the Fonso's chat on this computer.
fn chat_of(fonso: &Fonso, on: &ComputerKey) -> Option<(String, String)> {
    match &fonso.chat {
        ChatOf::At {
            computer,
            harness,
            session,
        } if computer == on => Some((harness.clone(), session.clone())),
        _ => None,
    }
}

impl Runner {
    fn is_about(&mut self, chat: Option<(String, String)>) {
        if self.of != chat {
            let is_own = chat.as_ref().is_some_and(|(harness, _)| harness == OWN);
            *self = Self {
                of: chat,
                runner: is_own.then(|| OWN.into()),
                asked: self.asked.take(),
                has_asked: false,
            };
        }
    }

    /// The chat as the services name it, once all three names of it are known.
    fn chat(&self) -> Option<Chat> {
        let (harness, session) = self.of.as_ref()?;
        Some(Chat {
            runner: self.runner.clone()?,
            harness: harness.as_str().into(),
            session: session.as_str().into(),
        })
    }
}

/// Which flows reach the Fonso and how each stands, by the rules of the page of the automations. Its whole list is read, as there, every
/// 30 seconds while the tab is seen.
#[derive(Debug)]
struct Flows {
    /// The tab was in front.
    is_wanted: bool,
    rules: Automations,
    /// The questions that are out, and whether each is about the list.
    asked: BTreeMap<phone_automations::AskId, (Number, bool)>,
    /// What the list says of each and a card doesn't.
    beside: BTreeMap<Arc<str>, Beside>,
    cards: Arc<[Arc<Card>]>,
    owners: Vec<FonsoId>,
    told: Option<RunningFlows>,
    is_new: bool,
    /// The Fonso of the tab.
    fonso: FonsoId,
    /// What [`Automations::changes`] said when the cards were taken last.
    taken_at: Option<u64>,
}

/// What stands in the row of a flow and isn't on its card.
#[derive(Debug)]
struct Beside {
    owner: Option<Arc<str>>,
    template: Option<Arc<str>>,
    is_enabled: bool,
}

fn clocks(now: Now) -> phone_automations::Now {
    phone_automations::Now {
        steady: now.steady,
        real: now.real,
    }
}

impl Flows {
    fn new(computer: &Computer, fonso: &FonsoId) -> Self {
        let mut rules = Automations::new();
        rules.set_computers(vec![phone_automations::Computer {
            key: computer.key.clone(),
            name: computer.name.name.clone(),
        }]);
        Self {
            is_wanted: false,
            rules,
            asked: BTreeMap::new(),
            beside: BTreeMap::new(),
            cards: Arc::new([]),
            owners: Vec::new(),
            told: None,
            is_new: false,
            fonso: fonso.clone(),
            taken_at: None,
        }
    }

    /// `computer` is `None` when it isn't paired any more.
    fn knows(
        &mut self,
        key: &ComputerKey,
        computer: Option<&Computer>,
        fonso: Option<&Fonso>,
        now: Now,
    ) {
        let fonso = fonso.map(|its| phone_automations::Fonso {
            id: its.id.clone(),
            name: its.name.clone().unwrap_or_default(),
            on: Some(key.clone()),
            workspace: workspace_of(its),
        });
        self.rules.set_fonsos(fonso.into_iter().collect());
        let offer = |operation: &str| {
            computer.map_or(Offer::NotKnownYet, |its| its.offers.of(BASAL, operation))
        };
        // The rules call a computer without the list too old, so it's only there once its word about that is known.
        let session = computer.and_then(|its| its.session);
        let session = session.filter(|_| offer(FLOWS) != Offer::NotKnownYet);
        let is_silent = computer.is_none_or(|its| matches!(its.reach, Reach::Silent { .. }));
        let reach = match session {
            Some(session) => phone_automations::Reach::Here {
                session,
                // Of all operations only the two that read. The watch would take one more of the few places for a single tab.
                offers: phone_automations::Offers::of(|operation| {
                    matches!(operation, FLOWS | TEMPLATES) && offer(operation) == Offer::Yes
                }),
            },
            None if is_silent => phone_automations::Reach::Silent,
            None => phone_automations::Reach::Connecting,
        };
        self.rules.set_reach(key, reach, clocks(now));
    }

    /// Gives why an answer couldn't be read, for the record.
    fn is_answered(
        &mut self,
        id: phone_automations::AskId,
        result: Result<Vec<u8>, Failure>,
        now: Now,
    ) -> Option<phone_automations::Unexpected> {
        let (_, is_list) = self.asked.remove(&id)?;
        let came = match &result {
            Ok(body) => phone_automations::Came::Answer(body),
            Err(Failure::Refused { code, detail, .. }) => {
                phone_automations::Came::Refused(code, detail.as_deref())
            }
            Err(_) => phone_automations::Came::NoAnswer,
        };
        let unexpected = self.rules.heard(id, came, clocks(now));
        if let (true, None, Ok(body)) = (is_list, &unexpected, &result) {
            self.beside = beside(body);
            self.is_new = true;
        }
        unexpected
    }

    /// What is new for the crate, if anything is.
    fn news(&mut self, on: &ComputerKey) -> Option<RunningFlows> {
        let is_new = std::mem::take(&mut self.is_new);
        let changes = self.rules.changes();
        if self.taken_at.replace(changes) == Some(changes) && !is_new {
            return None;
        }
        let Reaching { cards, may_reach } = self.rules.reaching(&self.fonso);
        let notes = self.rules.notes();
        let cards: Vec<Arc<Card>> = (cards.into_iter())
            .filter(|card| card.key.computer == *on)
            .collect();
        let flows: Vec<RunningFlow> = cards.iter().map(|card| self.runs(card)).collect();
        let owners = flows.iter().filter_map(|flow| flow.owner.as_deref());
        let mut owners: Vec<FonsoId> = owners.map(FonsoId::from).collect();
        owners.sort();
        owners.dedup();
        self.owners = owners;
        self.cards = cards.into();

        let has = |is_it: fn(&Note) -> bool| notes.iter().any(is_it);
        let running = if has(|note| {
            matches!(note, Note::NotAllowed { .. } | Note::NotOffered { .. })
        }) {
            RunningFlows::NotShared
        } else if has(|note| matches!(note, Note::Silent { since: None, .. })) {
            RunningFlows::Failed
        } else if has(|note| matches!(note, Note::NotYetRead { .. })) {
            RunningFlows::NotRead
        } else {
            RunningFlows::Read {
                flows,
                is_old: has(|note| matches!(note, Note::Silent { .. })),
                is_incomplete: may_reach > 0 || has(|note| matches!(note, Note::Unreadable { .. })),
            }
        };
        if self.told.as_ref() == Some(&running) {
            return None;
        }
        self.told = Some(running.clone());
        Some(running)
    }

    fn runs(&self, card: &Card) -> RunningFlow {
        let texts = card.name.parts.iter().filter_map(|part| match part {
            NamePart::Text(text) => Some(text.as_str()),
            NamePart::At { .. } => None,
        });
        let name = texts.collect::<String>();
        let beside = self.beside.get(&card.key.id);
        let is_off = matches!(card.standing, Standing::TurnedOff { .. });
        RunningFlow {
            id: card.key.id.clone(),
            name: match name.trim() {
                "" => card.key.id.clone(),
                name => name.into(),
            },
            is_active: beside.is_some_and(|its| its.is_enabled) && !is_off && card.hold.is_none(),
            owner: beside.and_then(|its| its.owner.clone()),
            template: beside.and_then(|its| its.template.clone()),
        }
    }

    fn closes(&mut self, turn: &mut Turn<'_>) {
        let now = clocks(turn.now);
        self.rules.set_shown(false, now);
        for (id, (number, _)) in std::mem::take(&mut self.asked) {
            turn.forgets(number);
            // Without an answer there's nothing in it that couldn't be read.
            let _ = self.rules.heard(id, phone_automations::Came::NoAnswer, now);
        }
    }
}

/// The members of each row that no card has. The crate of the automations has read this answer before, and what it couldn't read there
/// has no card.
fn beside(body: &[u8]) -> BTreeMap<Arc<str>, Beside> {
    let answer: Value = serde_json::from_slice(body).unwrap_or_default();
    // A service can answer with the bare body, too.
    let answer = answer.get("result").unwrap_or(&answer);
    let rows = answer["flows"].as_array().into_iter().flatten();
    let row = |row: &Value| {
        let text = |name: &str| row[name].as_str().map(Arc::from);
        let its = Beside {
            owner: text("owner"),
            template: text("template"),
            is_enabled: row["state"] == "enabled",
        };
        Some((text("flow_id")?, its))
    };
    rows.filter_map(row).collect()
}

impl Makeup {
    /// Finds out where the Fonso of the open page is, and begins there.
    fn finds_its_computer(&mut self, turn: &mut Turn<'_>) {
        let facts = turn.facts;
        let Some(page) = &mut self.page else { return };
        if page.made.as_ref().is_some_and(|made| !made.is_over(facts)) {
            return;
        }
        if let Some(mut made) = page.made.take() {
            made.closes(turn);
            if made.has_step_out {
                self.settling.push(made);
            }
        }
        let Some(fonso) = facts.fonso(&page.fonso) else {
            return;
        };
        let Some(computer) = fonso.on.and_then(|on| facts.computer(on)) else {
            return;
        };
        let is_it = |made: &mut Made| made.fonso == fonso.id && made.computer == computer.key;
        let draft = page.draft.take();
        let mut settling = self.settling.extract_if(.., is_it);
        let mut made = match settling.next() {
            Some(mut made) => {
                made.is_reopened(turn.now);
                made
            }
            None => {
                self.last += 1;
                let draft = draft.as_deref();
                Made::new(self.last, fonso, computer, draft, turn.now, facts)
            }
        };
        made.looks_at(turn);
        if let Some(tab) = page.tab {
            made.opens(tab, turn);
        }
        page.made = Some(made);
    }

    fn closes(&mut self, turn: &mut Turn<'_>) {
        let page = self.page.take();
        if let Some(mut made) = page.and_then(|page| page.made) {
            made.closes(turn);
            if made.has_step_out {
                self.settling.push(made);
            }
        }
    }

    fn does(&mut self, input: OnMakeup, turn: &mut Turn<'_>) {
        let Some(page) = &mut self.page else { return };
        match &input {
            OnMakeup::Opens(tab) => page.tab = Some(*tab),
            OnMakeup::Shows(tab) => page.tab = page.tab.and(Some(*tab)),
            OnMakeup::Leaves => page.tab = None,
            _ => {}
        }
        let Some(made) = &mut page.made else { return };
        let its = match input {
            OnMakeup::Opens(tab) => return made.opens(tab, turn),
            OnMakeup::Leaves => return made.leaves(turn),
            // Everything else belongs to an open page.
            _ if made.tab.is_none() => return,
            OnMakeup::Shows(tab) => {
                made.tab = Some(tab);
                Its::Shows(tab)
            }
            OnMakeup::OpensTool(tag) => {
                made.tool = tag.clone().map(|tag| OpenTool { tag, page: None });
                Its::OpensTool(tag)
            }
            OnMakeup::Changes(tap) => Its::Tap(tap),
            OnMakeup::OpensAbility { id, is_open } => Its::OpensAbility { id, is_open },
            OnMakeup::Searches {
                ability,
                section,
                text,
            } => Its::Searches {
                ability,
                section,
                text,
            },
            OnMakeup::Save => Its::Save {
                key: u128::from_be_bytes(self.random.bytes()),
            },
            OnMakeup::Discard => Its::Discard,
            OnMakeup::Signs(sheet) => return made.signs(sheet, turn),
            OnMakeup::ClosesSheet(sheet) => Its::ClosesSheet(sheet),
        };
        made.tells(its, turn);
    }

    /// The open object with this number.
    fn made(&mut self, nth: u64) -> Option<&mut Made> {
        let made = self.page.as_mut()?.made.as_mut()?;
        (made.nth == nth).then_some(made)
    }

    fn has_ended(&mut self, number: Number, end: &TapEnd, turn: &mut Turn<'_>) {
        let Some(Ordered::Step(nth, id)) = turn.numbers.take(number) else {
            return;
        };
        // An object whose page is closed has only waited for this end. When the page opens again, a new object reads what has become
        // of the step.
        self.settling.retain(|made| made.nth != nth);
        let end = match end {
            TapEnd::Done(body) => End::Answered(body),
            TapEnd::Refused { code, detail, .. } => End::Refused {
                code,
                detail: detail.as_deref(),
            },
            TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
            TapEnd::MayHaveRun => End::NotKnown,
        };
        if let Some(made) = self.made(nth) {
            made.has_step_out = false;
            made.tells(Its::Ended(id, end), turn);
        }
    }

    fn is_signed(&mut self, number: Number, end: &SignEnd, turn: &mut Turn<'_>) {
        let Some(Ordered::Sign(nth, id)) = turn.numbers.take(number) else {
            return;
        };
        let end = match end {
            SignEnd::Signature(signature) => phone_makeup::SignEnd::Signature(signature),
            SignEnd::Cancelled => phone_makeup::SignEnd::NotVerified,
            SignEnd::NotPossible(_) | SignEnd::KeyGone => phone_makeup::SignEnd::NotPossible,
        };
        if let Some(made) = self.made(nth) {
            made.tells(Its::Signed(id, end), turn);
        }
    }

    fn is_answered(
        &mut self,
        number: Number,
        result: Result<Vec<u8>, Failure>,
        turn: &mut Turn<'_>,
    ) {
        match turn.numbers.take(number) {
            Some(Ordered::Read(nth, id)) => {
                if let Some(made) = self.made(nth) {
                    made.is_answered(id, result, turn);
                }
            }
            Some(Ordered::Runner(nth)) => {
                if let Some(made) = self.made(nth) {
                    made.has_a_runner(result, turn);
                }
            }
            Some(Ordered::Flows(nth, id)) => {
                let now = turn.now;
                let made = self.made(nth);
                let unexpected = made.and_then(|made| made.flows.is_answered(id, result, now));
                let note = unexpected.map(|why| Order::Note(why.to_string()));
                turn.orders.extend(note);
            }
            Some(Ordered::Step(..) | Ordered::Sign(..) | Ordered::Watch(_)) | None => {}
        }
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn shows(&mut self, turn: &mut Turn<'_>) {
        let Some(page) = &mut self.page else { return };
        let made = page.made.as_ref();
        let mut portraits = vec![Portrait {
            of: Whose::Fonso(page.fonso.clone()),
            size: PortraitSize::Head,
        }];
        let owners = made.into_iter().flat_map(|made| &made.flows.owners);
        portraits.extend(owners.map(|id| Portrait {
            of: Whose::Fonso(id.clone()),
            size: PortraitSize::Row,
        }));
        if page.portraits != portraits {
            page.portraits = portraits.clone();
            let order = Order::Portraits(page.number, portraits);
            turn.orders.push(order);
        }
        let facts = turn.facts;
        let whom = |portrait: &Portrait| {
            let Whose::Fonso(id) = &portrait.of else {
                return None;
            };
            Some(Whom {
                id: id.clone(),
                name: facts.fonso(id).and_then(|its| its.name.clone()),
                face: facts.face(portrait),
            })
        };
        let mut whom = page.portraits.iter().filter_map(whom);
        let Some(fonso) = whom.next() else { return };
        let computer = made.and_then(|made| facts.computer_with_key(&made.computer));
        let persona_change = made.and_then(|made| {
            let details = facts
                .told
                .personas
                .iter()
                .find(|details| details.fonso == fonso.id && details.computer == made.computer);
            made.rules.persona_change(
                details.and_then(|it| it.active.as_ref()),
                details.and_then(|it| it.pending.as_ref()),
            )
        });
        let new = MakeupPage {
            fonso,
            persona: made.and_then(|made| made.rules.persona_info()).cloned(),
            persona_change,
            computer: computer.map(|its| MadeOn {
                name: its.name.clone(),
                reach: its.reach,
            }),
            summary: made.and_then(|made| made.summary),
            frame: made.and_then(|made| made.frame.clone()),
            rows: made.and_then(|made| made.rows.clone()),
            tool: made.and_then(|made| made.tool.clone()),
            bar: made.and_then(|made| made.bar.clone()),
            sheet: made.and_then(|made| made.sheet.clone()),
            cannot_sign: made.and_then(|made| made.cannot_sign(facts)),
            running: made
                .map(|made| made.flows.cards.clone())
                .unwrap_or_default(),
            owners: whom.collect(),
            refused: made.map(|made| made.refused(facts)).unwrap_or_default(),
            draft: match made {
                Some(made) => made.rules.to_keep(),
                // Nobody has read it yet, and the screen would delete it otherwise.
                None => page.draft.clone(),
            },
        };
        if page.shown.as_ref() != Some(&new) {
            page.shown = Some(new.clone());
            turn.orders.push(Order::Shows(page.number, new));
        }
    }
}

impl Feature for Makeup {
    const NAME: &'static str = "makeup";
    // Turning a plugin off isn't here: that is a tap that the core knows by itself.
    const CHANGES: &'static [(&'static str, &'static str)] = &[
        (PREFRONTAL, "agent.configure"),
        (PLEXUS, "plugin_access.grant"),
        (CEREBELLUM, "ability_access.grant"),
        (CEREBELLUM, "ability_access.revoke"),
    ];
    // The draft belongs to the screen, and is gone when the person closes the app.
    const KEEPS: usize = 0;
    type Open = OpenMakeup;
    type Input = OnMakeup;
    type Page = MakeupPage;

    /// `random` is for the saves: a computer knows a request by its key, and does it once.
    fn new(random: Random) -> Self {
        Self {
            random,
            numbers: Numbers::default(),
            page: None,
            settling: Vec::new(),
            last: 0,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenMakeup, OnMakeup>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut numbers = std::mem::take(&mut self.numbers);
        let mut turn = Turn {
            facts,
            now,
            numbers: &mut numbers,
            orders: Vec::new(),
        };
        self.takes(event, &mut turn);
        let orders = turn.orders;
        self.numbers = numbers;
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        self.page.as_ref()?.made.as_ref()?.wake_at()
    }
}

impl Makeup {
    fn takes(&mut self, event: Event<OpenMakeup, OnMakeup>, turn: &mut Turn<'_>) {
        let event = match event {
            Event::Closed(_) => return self.closes(turn),
            Event::Opened(number, what) => {
                self.page = Some(Opened {
                    number,
                    fonso: what.fonso,
                    tab: what.tab,
                    draft: what.draft,
                    made: None,
                    portraits: Vec::new(),
                    shown: None,
                });
                Event::Facts
            }
            event => event,
        };
        // The facts can be newer than the last word about them, and a question for a session that is over would be lost.
        self.finds_its_computer(turn);
        if let Some(made) = self.page.as_mut().and_then(|page| page.made.as_mut()) {
            made.looks_at(turn);
        }
        match event {
            Event::Input(_, input) => self.does(input, turn),
            Event::Answered(number, result) => self.is_answered(number, result, turn),
            Event::Tapped(number, end) => self.has_ended(number, &end, turn),
            Event::Signed(number, end) => self.is_signed(number, &end, turn),
            Event::Frame(number, body) => {
                if let Some(Ordered::Watch(nth)) = turn.numbers.get(number).copied()
                    && let Some(made) = self.made(nth)
                {
                    made.watching.in_vain = 0;
                    made.tells(Its::Notice(&body), turn);
                }
            }
            Event::WatchEnded(number, _) => {
                if let Some(Ordered::Watch(nth)) = turn.numbers.take(number)
                    && let Some(made) = self.made(nth)
                {
                    made.watch_has_ended(turn.now);
                }
            }
            // A yes to all steps doesn't count for whoever unlocks the phone, so those that haven't left stay in the draft. Mostly the
            // facts say already that the app isn't in front.
            Event::Locked => {
                let made = self.page.as_mut().and_then(|page| page.made.as_mut());
                if let Some(made) = made.filter(|made| made.is_in_front) {
                    made.tells(Its::InFront(false), turn);
                    made.tells(Its::InFront(true), turn);
                }
            }
            Event::Facts
            | Event::Opened(..)
            | Event::Closed(_)
            | Event::Wakes
            | Event::WatchStands(_)
            | Event::Found(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
        // The person can have left the page of a Fonso that is somewhere else by now.
        self.finds_its_computer(turn);
        if let Some(made) = self.page.as_mut().and_then(|page| page.made.as_mut()) {
            made.goes_on(turn);
        }
        self.shows(turn);
    }
}
