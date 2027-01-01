//! The object that holds everything: the last list of each computer, the connection that is open, and what the person has changed.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
};

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_permissions::{QuestionId, SignEnd, SigningId};
use phone_wire::services::{MCP_STDIO_ADAPTER, PLEXUS};
use serde::Serialize;

use crate::{
    TheirWords, audit,
    changes::{Change, End, Operation, Outcome, Phase, Wish},
    draft::{Draft, Edit, NewRule},
    history::History,
    json::{Members, Unexpected},
    limits,
    overview::{self, Connection, Identity, Overview},
    policies::{self, Policies},
    rows::{
        ChangeState, ComputerName, ConnectionKey, Effect, Listing, Refused, Removal, Sandbox, Seen,
        Stamp, Standing, ToolKey, UseId,
    },
    sandbox::{self, About as Server},
    sharing::{Clocks, Here, Noted, Passing, Publish, RuleSharing, Signs, TapSigns, Way},
    tools::{self, Status, ToolList},
};

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<str>,
}

/// A Fonso, as far as these pages need it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// Its id.
    pub id: FonsoId,
    /// Its name.
    pub name: Arc<str>,
    /// The computer that it's on. `None` if that isn't known. Then no new rule can be made for it.
    pub on: Option<ComputerKey>,
}

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// Which change an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChangeId(pub(crate) u64);

/// Which watch a notice belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WatchId(pub(crate) u64);

/// The page that the person is looking at. A sheet over it, such as the draft of a rule or one use, doesn't change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Front {
    /// The list of all connections.
    List,
    /// The page of the open connection.
    Connection,
    /// Its tools.
    Tools,
    /// Everything that was done with it.
    History,
}

/// How a reading has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it with this code.
    Refused(&'a str),
    /// There was no answer.
    NoAnswer,
}

/// How a watch has ended by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchEnd {
    /// The computer doesn't let this phone watch, or doesn't know the call. Then the list is only read.
    Refused,
    /// It's over for another reason, for example with its session.
    Lost,
}

/// Something that has happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event<'a> {
    /// The paired computers, in the order of pairing. One that is gone takes everything with it that it said.
    Computers(Vec<Computer>),
    /// All Fonsos, in the order in which they can be chosen.
    Fonsos(Vec<Fonso>),
    /// There's a new session with this computer. What is in front is read there once more, because nothing told of a change
    /// meanwhile.
    NewSession(ComputerKey),
    /// What the page of the permissions says about removing the rules of this computer, by their ids. It's always the whole list.
    Removals(ComputerKey, Vec<(Arc<str>, Removal)>),

    /// The two clocks of the phone. It comes before every other event of that moment.
    Now {
        /// The one that nobody can set, and by which the computers' clocks are known.
        steady: Millis,
        /// In Unix milliseconds. It can be wrong.
        real: Millis,
    },
    /// What this phone knows about a computer for a signature. It has to come before a rule is added there, and again whenever any of
    /// that information changes. **Without it no rule for all computers is ever signed.**
    Here(Here),
    /// The phone's screen lock has closed. Every yes that hasn't left yet is dropped.
    Locked,

    /// Another page is in front, or the same one again after the app was away. `None` when none of them is. **It has to be sent
    /// each time:** nothing is read and nothing is watched for a page that isn't in front.
    Front(Option<Front>),
    /// The person has opened a connection. A [`Front`](Self::Front) follows.
    Open {
        /// Which.
        key: ConnectionKey,
        /// From the row that they have tapped, exactly as it was there. If another sign-in is there by now, the page says that the connection is gone.
        seen: Option<Seen>,
    },
    /// The person has left the connection. A change that is out goes on.
    Close,
    /// The person has pulled the page, or tapped "Try again".
    Pull,

    /// The person has chosen another setting for an action.
    Set {
        /// [`SettingRow::action`](crate::SettingRow::action).
        action: Arc<str>,
        /// [`SettingRow::stamp`](crate::SettingRow::stamp).
        stamp: Stamp,
        /// What they have chosen.
        effect: Effect,
    },
    /// "Remove…" on a rule. The question before it, and everything after it, belong to the page of the permissions.
    RemoveRule {
        /// [`RuleRow::id`](crate::RuleRow::id).
        rule: Arc<str>,
        /// [`RuleRow::stamp`](crate::RuleRow::stamp).
        stamp: Stamp,
    },
    /// "Ask for access" is switched.
    AskForAccess(bool),
    /// The person wants to see the approval that a Fonso has asked for: [`NeedsAccess::card`](crate::NeedsAccess::card).
    OpenCard(Arc<str>),

    /// "Add a rule".
    StartRule,
    /// The person changes the draft.
    Draft(Edit),
    /// The person adds the rule of the draft, as it stands on the screen.
    AddRule(Stamp),
    /// The person closes the draft. If it was sent already, it goes on. A rule that they have still to read about, or that is signed and
    /// hasn't left yet, is dropped.
    EndRule,
    /// "Allow" on the [sheet](crate::RuleSheet) with this id.
    Signs(QuestionId),
    /// The sheet with this id was closed. Nothing is added, and the draft stays.
    ClosesSheet(QuestionId),
    /// Android's check has ended. Each [`Order::Sign`] gets exactly one of these, unless it was taken back.
    Signed(SigningId, SignEnd<'a>),
    /// How an [`Order::Prepare`] has ended. Each gets exactly one, unless it was [forgotten](Order::Forget).
    Prepared(AskId, End<'a>),
    /// The time of an [`Order::Wait`] is over.
    Waited,
    /// How an [`Order::Publish`] has ended. Each gets exactly one.
    Published(ChangeId, End<'a>),

    /// A tool is chosen for the approval, or not any more.
    Choose(ToolKey, bool),
    /// "Approve", for the tools that [`Approve`](crate::Approve) counts.
    Approve(Stamp),
    /// A tool is switched off or on.
    SwitchTool(ToolKey, bool),

    /// The person comes near a place where more uses are, see [`HistoryItem::More`](crate::HistoryItem::More).
    MoreUses(Option<UseId>),
    /// "Try again" at a place that leads in a circle.
    HistoryAnew,

    /// How a reading has ended. **Each [`Order::Ask`] gets exactly one,** also when nothing has come.
    Heard(AskId, Came<'a>),
    /// How a change has ended. **Each [`Order::Change`] gets exactly one.**
    Ended(ChangeId, End<'a>),
    /// A watch has told something.
    Notice(WatchId, &'a [u8]),
    /// A watch has ended by itself. One that was closed by [`Order::Unwatch`] says nothing.
    WatchEnded(WatchId, WatchEnd),
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Read something from a computer. A computer without a session is waited for, like for every page.
    Ask(Ask),
    /// Ask a computer how far a rule would reach. It changes nothing there, and its end comes back in [`Event::Prepared`]. A computer that
    /// surely doesn't offer it has refused it with `unknown_method`.
    Prepare(Ask),
    /// Nobody waits any more for this [`Prepare`](Self::Prepare).
    Forget(AskId),
    /// Have the person sign exactly these bytes, with ECDSA on P-256 and SHA-256, **with the key that checks who they are,** and answer
    /// with [`Event::Signed`].
    Sign(SigningId, Signs),
    /// Sign a checked everyday permission with the tap key registered in this session. Ends with [`Event::Signed`].
    SignByTap {
        /// For the signature.
        id: SigningId,
        /// The paired computer on the sheet.
        computer: ComputerKey,
        /// The live session on the sheet.
        session: u64,
        /// The checked permission, not the bytes to sign.
        grant: TapSigns,
    },
    /// Nobody waits for this signature. Close Android's check if there is one.
    EndSign(SigningId),
    /// Send [`Event::Waited`] after so many milliseconds. A later one takes the place of the one before.
    Wait(Millis),
    /// Make this call, once, and never again by itself. It can wait for its turn or for a session, so ask
    /// [`may_dispatch`](Connections::may_dispatch) right before it leaves.
    Change(Call),
    /// Let this computer pass a signed permission on to the others. It counts there already, so this goes also when nobody looks any more.
    Publish(Publish),
    /// Let the page of the permissions ask the person whether this rule is to be removed.
    Remove {
        /// The computer.
        computer: ComputerKey,
        /// The module that keeps the rule, as the permissions name it.
        module: &'static str,
        /// The id of the rule. It's the same there.
        rule: Arc<str>,
    },
    /// Open this approval.
    OpenCard {
        /// The computer that asks.
        computer: ComputerKey,
        /// The card there.
        card: Arc<str>,
    },
    /// Open this watch.
    Watch {
        /// For [`Event::Notice`] and [`Event::WatchEnded`].
        id: WatchId,
        /// The computer.
        computer: ComputerKey,
        /// The service.
        service: &'static str,
        /// The operation.
        operation: &'static str,
        /// The parameters, as JSON.
        params: String,
    },
    /// Close this watch.
    Unwatch(WatchId),
    /// Something can't be read. It's for the record and quotes nothing.
    Record {
        /// The computer.
        computer: ComputerKey,
        /// The operation that has brought it.
        operation: &'static str,
        /// What is wrong.
        unexpected: Unexpected,
    },
}

/// A question to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// For [`Event::Heard`].
    pub id: AskId,
    /// The computer.
    pub computer: ComputerKey,
    /// The service.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters, as JSON.
    pub params: String,
    /// A change that the person has tapped waits for it. It's asked also when they have closed the page, but not after half a minute.
    pub is_for_a_change: bool,
}

/// A change to be made.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// For [`Event::Ended`].
    pub id: ChangeId,
    /// The computer.
    pub computer: ComputerKey,
    /// The service.
    pub service: &'static str,
    /// Which call it is.
    pub operation: Operation,
    /// The connection. Changes of one connection go one after the other.
    pub connection: Arc<str>,
    /// The parameters, as JSON.
    pub params: String,
    /// The computer can ask the person who is there before it does this, so the answer can take 300 seconds.
    pub may_ask_the_person: bool,
    /// It holds a signed permission.
    pub is_signed: bool,
    /// On the steady clock: at this moment or after it, it mustn't leave any more.
    pub until: Option<Millis>,
}

/// Without the parameters when they hold a signature.
impl std::fmt::Debug for Call {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut shown = to.debug_struct("Call");
        shown
            .field("id", &self.id)
            .field("operation", &self.operation);
        shown
            .field("computer", &self.computer)
            .field("connection", &self.connection);
        match self.is_signed {
            true => shown.field("params", &"signed"),
            false => shown.field("params", &self.params),
        };
        shown.field("may_ask_the_person", &self.may_ask_the_person);
        shown.field("until", &self.until).finish_non_exhaustive()
    }
}

/// Why the last reading has brought nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    NotAnswering,
    CantRead,
}

/// One paired computer and what is known of it.
#[derive(Debug)]
pub(crate) struct Lane {
    pub computer: Computer,
    pub name: Arc<ComputerName>,
    pub overview: Option<Overview>,
    pub trouble: Option<Trouble>,
    /// The newest reading that has ended.
    heard: u64,
    /// The newest one that was asked for.
    asked: u64,
    /// Something has changed while a reading was under way, so it's read once more afterwards.
    reads_again: bool,
    watch: Option<WatchId>,
    /// The computer doesn't let this phone watch.
    has_no_watch: bool,
    /// The last watch has ended by itself, and none is opened before the next reading that the person or a new session wants.
    watch_rests: bool,
    /// A watch that ends by itself is opened anew once, until the person comes back or a new session is there. A service that ends
    /// each one would otherwise be asked for ever.
    may_reopen: bool,
}

/// What an answer is about.
#[derive(Clone, Debug, PartialEq, Eq)]
enum About {
    Overview,
    Policies,
    Tools,
    Sandbox,
    Newest,
    /// The uses from this place on.
    Older(u64),
}

#[derive(Debug)]
struct Question {
    computer: ComputerKey,
    about: About,
    /// Which visit of a connection it's for. What an earlier visit has asked for is dropped.
    visit: u64,
}

/// A part of the page, and its reading.
#[derive(Debug)]
pub(crate) struct Held<T> {
    pub content: Option<T>,
    pub cant_read: bool,
    /// The only reading whose answer still counts.
    ask: Option<AskId>,
}

impl<T> Default for Held<T> {
    fn default() -> Self {
        Self {
            content: None,
            cant_read: false,
            ask: None,
        }
    }
}

impl<T> Held<T> {
    fn is(&mut self, content: T) {
        self.content = Some(content);
        self.cant_read = false;
    }

    /// The last content goes: what isn't confirmed any more could show more than the computer allows, or less.
    fn fails(&mut self) {
        self.content = None;
        self.cant_read = true;
    }
}

/// The connection that is open.
#[derive(Debug)]
pub(crate) struct Open {
    pub key: ConnectionKey,
    /// Counts the visits.
    visit: u64,
    /// Which server and which sign-in the page is about. Once it's known, another one ends the page.
    pub identity: Option<Arc<Identity>>,
    /// The same from the row that was tapped, which can be all that is known of it.
    seen: Option<Seen>,
    pub standing: Standing,
    /// The facts of the last answer that has confirmed it.
    pub facts: Option<Connection>,
    /// The parts of the page are read after this reading of the list.
    follows: Option<u64>,
    pub policies: Held<Policies>,
    pub tools: Held<ToolList>,
    /// `None` inside when the computer doesn't tell it.
    pub sandbox: Held<Option<Sandbox>>,
    pub history: History,
    pub newest: Option<AskId>,
    pub newest_failed: bool,
    pub draft: Option<Draft>,
    /// The end of the last try belongs to the draft as it stands.
    pub draft_was_tried: bool,
    /// The sentence beside the button of the draft.
    pub only_here: Option<Noted>,
    /// The rules for which the person has seen the sheet for all computers in this visit. None of them is added for this computer alone
    /// without a word.
    pub shown_shared: HashSet<NewRule>,
    /// Counts what "Add" would do. The button's stamp has it.
    pub turn: u64,
    pub choice: Choice,
    /// Which page was in front last.
    last_front: Option<Front>,
}

/// Which tools the person has chosen for the approval.
#[derive(Debug, Default)]
pub(crate) struct Choice {
    pub chosen: HashSet<ToolKey>,
    /// Those that waited when the list was read last. `None` until there was a list.
    known: Option<HashSet<ToolKey>>,
    /// Those that have come while the page was open.
    pub new_here: HashSet<ToolKey>,
}

impl Choice {
    /// At first everything is chosen that waits, because that is what the page is opened for. **What comes later isn't:** the
    /// person may have read the list by then, and would approve something that they haven't seen.
    fn follow(&mut self, list: &ToolList) {
        if list.listing != Listing::Listed {
            return;
        }
        let waiting: HashSet<ToolKey> = (list.tools.iter())
            .filter_map(|tool| list.approvable(tool))
            .collect();
        match &self.known {
            None => self.chosen.clone_from(&waiting),
            Some(known) => {
                let new = waiting.difference(known).cloned();
                self.new_here.extend(new);
                self.chosen.retain(|key| waiting.contains(key));
            }
        }
        self.known = Some(waiting);
    }

    /// What a tap on "Approve" is about, in the order of the list.
    pub(crate) fn batch(&self, list: &ToolList) -> Vec<ToolKey> {
        (list.tools.iter())
            .filter_map(|tool| list.approvable(tool))
            .filter(|key| self.chosen.contains(key))
            .take(limits::BATCH)
            .collect()
    }
}

/// The connections of the plugins on all computers, the one that is open, and what the person changes there.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct Connections {
    pub(crate) lanes: Vec<Lane>,
    pub(crate) fonsos: Vec<Fonso>,
    removals: HashMap<ComputerKey, HashMap<Arc<str>, Removal>>,
    pub(crate) front: Option<Front>,
    pub(crate) open: Option<Open>,
    /// The last change of each connection.
    pub(crate) changes: BTreeMap<ConnectionKey, Change>,
    /// What became of the last rule for all computers of each connection.
    pub(crate) sharings: BTreeMap<ConnectionKey, Passing>,
    pub(crate) now: Clocks,
    pub(crate) here: HashMap<ComputerKey, Here>,
    /// Something is new about this computer, so what the person reads is compared once more.
    pub(crate) here_is_new: Option<ComputerKey>,
    questions: HashMap<AskId, Question>,
    /// The last number that was given to anything.
    number: u64,
    pub(crate) orders: Vec<Order>,
}

#[derive(Serialize)]
struct Nothing {}

#[derive(Serialize)]
struct OfConnection<'a> {
    connection_id: &'a str,
}

#[derive(Serialize)]
struct PageOfUses<'a> {
    connection_id: &'a str,
    limit: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<u64>,
}

#[derive(Serialize)]
struct WatchFrom<'a> {
    digest: &'a str,
}

fn text(params: &impl Serialize) -> String {
    serde_json::to_string(params).expect("texts can always be written")
}

impl Connections {
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes what has happened, and says what is to be done.
    #[must_use = "the orders have to be carried out"]
    pub fn handle(&mut self, event: Event<'_>) -> Vec<Order> {
        match event {
            Event::Computers(computers) => self.set_computers(computers),
            Event::Fonsos(fonsos) => {
                self.fonsos = fonsos;
                self.look_at_draft();
            }
            Event::NewSession(computer) => self.new_session(&computer),
            Event::Removals(computer, rules) => self.set_removals(computer, rules),
            Event::Now { steady, real } => {
                self.now = Clocks { steady, real };
                // It comes with every other event, and mostly nothing here is about time.
                if self.changes.values().all(|change| change.way.is_plain()) {
                    return Vec::new();
                }
            }
            Event::Here(here) => self.knows_here(here),
            Event::Locked => self.is_locked(),
            Event::Front(front) => self.comes_to_front(front),
            Event::Open { key, seen } => self.opens(key, seen),
            Event::Close => self.closes(),
            Event::Pull => self.read_front(),
            Event::Set {
                action,
                stamp,
                effect,
            } => self.sets(&action, stamp, effect),
            Event::RemoveRule { rule, stamp } => self.removes(&rule, stamp),
            Event::AskForAccess(on) => self.asks_for_access(on),
            Event::OpenCard(card) => self.opens_the_card(card),
            Event::StartRule => self.starts_rule(),
            Event::Draft(edit) => self.edits(edit),
            Event::AddRule(stamp) => self.adds_rule(stamp),
            Event::EndRule => {
                if let Some(open) = &mut self.open {
                    open.draft = None;
                }
            }
            Event::Signs(sheet) => self.signs(sheet),
            Event::ClosesSheet(sheet) => self.closes_the_sheet(sheet),
            Event::Signed(id, end) => self.signed(id, end),
            Event::Prepared(ask, end) => self.prepared(ask, end),
            Event::Waited => self.has_waited(),
            Event::Published(id, end) => self.published(id, end),
            Event::Choose(tool, is_chosen) => self.chooses(tool, is_chosen),
            Event::Approve(stamp) => self.approves(stamp),
            Event::SwitchTool(tool, on) => self.switches(tool, on),
            Event::MoreUses(after) => self.wants_more_uses(after),
            Event::HistoryAnew => self.reads_history_anew(),
            Event::Heard(ask, came) => self.heard(ask, came),
            Event::Ended(change, end) => self.ended(change, end),
            Event::Notice(watch, body) => self.noticed(watch, body),
            Event::WatchEnded(watch, end) => self.watch_ended(watch, end),
        }
        self.minds_the_rule();
        self.mind_watches();
        std::mem::take(&mut self.orders)
    }

    // The world

    fn set_computers(&mut self, computers: Vec<Computer>) {
        let names = names(&computers);
        let mut old = std::mem::take(&mut self.lanes);
        let mut new = Vec::new();
        for (computer, name) in computers.into_iter().zip(names) {
            let known = old
                .iter()
                .position(|lane| lane.computer.key == computer.key);
            let lane = match known {
                Some(at) => Lane {
                    computer,
                    name,
                    ..old.remove(at)
                },
                None => {
                    new.push(computer.key.clone());
                    Lane::new(computer, name)
                }
            };
            self.lanes.push(lane);
        }
        for gone in old {
            if let Some(watch) = gone.watch {
                self.orders.push(Order::Unwatch(watch));
            }
            let key = &gone.computer.key;
            // An open check of the person and a question close with what they were about.
            self.takes_back_all_of(key);
            self.changes.retain(|its, _| its.computer != *key);
            self.questions.retain(|_, its| its.computer != *key);
            self.sharings.retain(|its, _| its.computer != *key);
            self.here.remove(key);
            self.removals.remove(key);
        }
        if let Some(open) = &mut self.open
            && !(self.lanes.iter()).any(|lane| lane.computer.key == open.key.computer)
        {
            open.ends(Standing::Unpaired);
        }
        if self.front == Some(Front::List) {
            for computer in &new {
                self.ask_overview(computer);
            }
        }
    }

    fn new_session(&mut self, computer: &ComputerKey) {
        let is_in_front = self.is_in_front(computer);
        if let Some(lane) = self.lane_mut(computer) {
            lane.has_no_watch = false;
        }
        if is_in_front {
            self.read(computer);
        }
    }

    fn set_removals(&mut self, computer: ComputerKey, rules: Vec<(Arc<str>, Removal)>) {
        let before = self
            .removals
            .insert(computer.clone(), rules.into_iter().collect());
        let is_over = |rule: &Arc<str>| {
            let was = before.as_ref().and_then(|before| before.get(rule));
            matches!(was, Some(Removal::Underway | Removal::Pending))
                && matches!(
                    self.removal(&computer, rule),
                    Removal::Removed | Removal::NotOffered
                )
        };
        let reads = self.open.as_ref().is_some_and(|open| {
            let rules = open.policies.content.iter().flat_map(|list| &list.rules);
            open.key.computer == computer
                && open.standing == Standing::Here
                && rules.into_iter().any(|rule| is_over(&rule.id))
        });
        if reads && self.is_page_in_front() {
            self.ask_part(About::Policies);
        }
    }

    pub(crate) fn removal(&self, computer: &ComputerKey, rule: &str) -> Removal {
        let its = self.removals.get(computer).and_then(|its| its.get(rule));
        its.cloned().unwrap_or_default()
    }

    // The pages

    fn comes_to_front(&mut self, front: Option<Front>) {
        self.front = front;
        if let (Some(open), Some(front)) = (&mut self.open, front) {
            let before = open.last_front.replace(front);
            if front == Front::Tools && before != Some(Front::Tools) {
                // Whoever comes to the tools looks at a new list, and at all of it. The app in the back isn't leaving them.
                open.tools = Held::default();
                open.choice = Choice::default();
            }
        }
        self.read_front();
    }

    fn opens(&mut self, key: ConnectionKey, seen: Option<Seen>) {
        self.closes();
        let lane = self.lane(&key.computer);
        let is_paired = lane.is_some();
        // While the list that was tapped is still here, it says the rest.
        let listed = lane.and_then(|lane| lane.connection(&key.id));
        let identity = listed.filter(|its| seen == Some(its.seen));
        let identity = identity.map(|its| its.identity.clone());
        let visit = self.next_number();
        self.open = Some(Open {
            key,
            visit,
            identity,
            seen,
            standing: if is_paired {
                Standing::Reading
            } else {
                Standing::Unpaired
            },
            facts: None,
            follows: None,
            policies: Held::default(),
            tools: Held::default(),
            sandbox: Held::default(),
            history: History::default(),
            newest: None,
            newest_failed: false,
            draft: None,
            draft_was_tried: false,
            only_here: None,
            shown_shared: HashSet::new(),
            turn: 0,
            choice: Choice::default(),
            last_front: None,
        });
    }

    fn closes(&mut self) {
        let Some(open) = self.open.take() else {
            return;
        };
        // What became of the last change was for its reader. One that still goes on is looked at when the page is opened again.
        if !self.changes.get(&open.key).is_some_and(Change::is_open) {
            self.changes.remove(&open.key);
        }
        self.forgets_what_was_shared(&open.key);
        if self.front != Some(Front::List) {
            self.front = None;
        }
    }

    /// Whether the open connection is in front, with whichever of its pages.
    fn is_page_in_front(&self) -> bool {
        self.open.is_some() && !matches!(self.front, None | Some(Front::List))
    }

    fn is_in_front(&self, computer: &ComputerKey) -> bool {
        match self.front {
            None => false,
            Some(Front::List) => true,
            Some(_) => {
                let open = self.open.as_ref();
                open.is_some_and(|open| open.key.computer == *computer && !open.is_over())
            }
        }
    }

    fn read_front(&mut self) {
        let computers: Vec<ComputerKey> = (self.lanes.iter())
            .map(|lane| lane.computer.key.clone())
            .filter(|key| self.is_in_front(key))
            .collect();
        for computer in &computers {
            self.read(computer);
        }
    }

    /// Reads what is in front from this computer: its list first, and then the parts of the open page.
    fn read(&mut self, computer: &ComputerKey) {
        if let Some(lane) = self.lane_mut(computer) {
            lane.watch_rests = false;
            lane.may_reopen = true;
        }
        let number = self.ask_overview(computer);
        if self.is_page_in_front()
            && let Some(open) = &mut self.open
        {
            open.follows = Some(number);
        }
    }

    // The questions

    pub(crate) fn next_number(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    fn ask(
        &mut self,
        computer: &ComputerKey,
        about: About,
        operation: &'static str,
        params: String,
    ) -> AskId {
        let id = AskId(self.next_number());
        let service = match about {
            About::Sandbox => MCP_STDIO_ADAPTER,
            _ => PLEXUS,
        };
        self.orders.push(Order::Ask(Ask {
            id,
            computer: computer.clone(),
            service,
            operation,
            params,
            is_for_a_change: false,
        }));
        let question = Question {
            computer: computer.clone(),
            about,
            visit: self.open.as_ref().map_or(0, |open| open.visit),
        };
        self.questions.insert(id, question);
        id
    }

    fn ask_overview(&mut self, computer: &ComputerKey) -> u64 {
        let id = self.ask(computer, About::Overview, OVERVIEW, text(&Nothing {}));
        if let Some(lane) = self.lane_mut(computer) {
            lane.asked = id.0;
            lane.reads_again = false;
        }
        id.0
    }

    /// Reads the list once more before a change goes out.
    pub(crate) fn ask_for_a_change(&mut self, computer: &ComputerKey) -> u64 {
        let number = self.ask_overview(computer);
        if let Some(Order::Ask(ask)) = self.orders.last_mut() {
            ask.is_for_a_change = true;
        }
        number
    }

    fn ask_part(&mut self, about: About) {
        let Some(open) = &self.open else {
            return;
        };
        let (computer, connection) = (open.key.computer.clone(), open.key.id.clone());
        let connection_id = &*connection;
        let of_uses = |limit, cursor| {
            text(&PageOfUses {
                connection_id,
                limit,
                cursor,
            })
        };
        let (operation, params) = match about {
            About::Overview => return,
            About::Policies => ("policies.list", text(&OfConnection { connection_id })),
            About::Tools => ("connections.tools", text(&OfConnection { connection_id })),
            About::Sandbox => ("connectors.list", text(&Nothing {})),
            About::Newest if self.front == Some(Front::Connection) => {
                ("audit.list", of_uses(limits::RECENT, None))
            }
            About::Newest => ("audit.list", of_uses(limits::PAGE, None)),
            About::Older(from) => ("audit.list", of_uses(limits::PAGE, Some(from))),
        };
        let id = self.ask(&computer, about.clone(), operation, params);
        let open = self.open.as_mut().expect("it was there");
        match about {
            About::Policies => open.policies.ask = Some(id),
            About::Tools => open.tools.ask = Some(id),
            About::Sandbox => open.sandbox.ask = Some(id),
            About::Newest => open.newest = Some(id),
            About::Overview | About::Older(_) => {}
        }
    }

    /// Reads the parts of the page that is in front, and whatever says how the last change stands.
    fn ask_parts(&mut self) {
        let Some(open) = &self.open else {
            return;
        };
        let is_local = (open.identity.as_ref())
            .is_some_and(|identity| identity.is_local() && identity.server.is_some());
        let waits = self.changes.get(&open.key).and_then(|change| {
            let is_waiting = matches!(change.phase, Phase::Reads(..));
            is_waiting.then(|| shows(&change.wish))
        });
        let mut parts = match self.front {
            Some(Front::Connection) if is_local => {
                vec![About::Policies, About::Newest, About::Sandbox]
            }
            Some(Front::Connection) => vec![About::Policies, About::Newest],
            Some(Front::Tools) => vec![About::Tools],
            Some(Front::History) => vec![About::Newest],
            Some(Front::List) | None => return,
        };
        if let Some(waits) = waits
            && !parts.contains(&waits)
        {
            parts.push(waits);
        }
        for part in parts {
            self.ask_part(part);
        }
    }

    fn heard(&mut self, id: AskId, came: Came<'_>) {
        let Some(question) = self.questions.remove(&id) else {
            return;
        };
        if question.about == About::Overview {
            return self.heard_overview(&question.computer, id.0, came);
        }
        let is_this_visit = |open: &&mut Open| open.visit == question.visit && !open.is_over();
        let Some(open) = self.open.as_mut().filter(is_this_visit) else {
            return;
        };
        let is_latest = match question.about {
            About::Overview | About::Older(_) => true,
            About::Policies => open.policies.ask.take_if(|ask| *ask == id).is_some(),
            About::Tools => open.tools.ask.take_if(|ask| *ask == id).is_some(),
            About::Sandbox => open.sandbox.ask.take_if(|ask| *ask == id).is_some(),
            About::Newest => open.newest.take_if(|ask| *ask == id).is_some(),
        };
        if !is_latest {
            return;
        }
        if open.standing != Standing::Here {
            // The computer has fallen silent meanwhile, so nothing says that this is still so. The uses are what was, and stay.
            match question.about {
                About::Newest | About::Older(_) => {}
                _ => return,
            }
        }
        if came == Came::Refused("unknown_connection") {
            let key = open.key.clone();
            return self.is_gone(&key);
        }
        match question.about {
            About::Overview => {}
            About::Policies => self.heard_policies(&question.computer, id, came),
            About::Tools => self.heard_tools(&question.computer, id, came),
            About::Sandbox => self.heard_sandbox(&question.computer, came),
            About::Newest => self.heard_newest(&question.computer, id, came),
            About::Older(from) => self.heard_older(&question.computer, id, from, came),
        }
    }

    /// Reads an answer. What can't be read goes to the record.
    fn reads<T>(
        &mut self,
        computer: &ComputerKey,
        operation: &'static str,
        came: Came<'_>,
        read: impl FnOnce(&[u8]) -> Result<T, Unexpected>,
    ) -> Option<T> {
        let Came::Answer(body) = came else {
            return None;
        };
        match read(body) {
            Ok(content) => Some(content),
            Err(unexpected) => {
                self.records(computer, operation, unexpected);
                None
            }
        }
    }

    pub(crate) fn records(
        &mut self,
        computer: &ComputerKey,
        operation: &'static str,
        what: Unexpected,
    ) {
        self.orders.push(Order::Record {
            computer: computer.clone(),
            operation,
            unexpected: what,
        });
    }

    fn heard_overview(&mut self, computer: &ComputerKey, number: u64, came: Came<'_>) {
        let overview = self.reads(computer, OVERVIEW, came, overview::read);
        let Some(lane) = self.lane_mut(computer) else {
            return;
        };
        if number < lane.heard {
            return;
        }
        lane.heard = number;
        let reads_again = lane.asked == number && std::mem::take(&mut lane.reads_again);
        match overview {
            Some(overview) => {
                lane.overview = Some(overview);
                lane.trouble = None;
            }
            None => {
                lane.trouble = Some(match came {
                    Came::NoAnswer => Trouble::NotAnswering,
                    _ => Trouble::CantRead,
                });
            }
        }
        self.look_at_open(computer, number);
        self.look_at_changes(computer, number);
        if reads_again && self.is_in_front(computer) || self.is_waited_for(computer) {
            self.ask_overview(computer);
        }
    }

    /// Whether the last change of the open page still waits for a newer list, and none is under way. The change can have ended while the
    /// computer was silent, and then the list that has brought it back was asked for too early to say anything about it.
    fn is_waited_for(&self, computer: &ComputerKey) -> bool {
        let is_shown =
            |open: &Open| open.key.computer == *computer && open.standing == Standing::Here;
        let waits = self.change().is_some_and(|change| {
            matches!(change.phase, Phase::Reads(..)) && shows(&change.wish) == About::Overview
        });
        let is_read = self.lane(computer).is_some_and(|lane| !lane.is_reading());
        waits && is_read && self.is_page_in_front() && self.open.as_ref().is_some_and(is_shown)
    }

    /// The list of a computer has come: is the open connection still the same one?
    fn look_at_open(&mut self, computer: &ComputerKey, number: u64) {
        let is_page = self.is_page_in_front();
        let Some(at) = self
            .lanes
            .iter()
            .position(|lane| lane.computer.key == *computer)
        else {
            return;
        };
        let lane = &self.lanes[at];
        let is_it = |open: &&mut Open| open.key.computer == *computer && !open.is_over();
        let Some(open) = self.open.as_mut().filter(is_it) else {
            return;
        };
        let follows = open.follows.take_if(|asked| *asked <= number).is_some();
        let found = lane.connection(&open.key.id);
        let is_partial = lane.overview.as_ref().is_some_and(|its| its.is_partial);
        let found = match (lane.trouble, found) {
            (Some(Trouble::NotAnswering), _) => return open.is_unread(Standing::NotAnswering),
            // One that can't be read may still be there.
            (Some(Trouble::CantRead), _) => return open.is_unread(Standing::CantRead),
            (None, None) if is_partial => return open.is_unread(Standing::CantRead),
            (None, None) => return open.ends(Standing::Gone),
            (None, Some(found)) => found.clone(),
        };
        let is_another = (open.identity.as_ref()).is_some_and(|its| *its != found.identity)
            || open.seen.is_some_and(|seen| seen != found.seen);
        if is_another {
            return open.ends(Standing::Gone);
        }
        let was_here = open.standing == Standing::Here;
        let is_other = open.facts.as_ref() != Some(&found);
        open.identity = Some(found.identity.clone());
        open.facts = Some(found);
        open.standing = Standing::Here;
        if is_page && (follows || !was_here || is_other) {
            self.ask_parts();
        }
    }

    fn heard_policies(&mut self, computer: &ComputerKey, id: AskId, came: Came<'_>) {
        let list = self.reads(computer, "policies.list", came, policies::read);
        let Some(open) = &mut self.open else {
            return;
        };
        match list {
            Some(list) => open.policies.is(list),
            None => open.policies.fails(),
        }
        self.look_at_draft();
        self.settle(id.0, &About::Policies);
    }

    fn heard_tools(&mut self, computer: &ComputerKey, id: AskId, came: Came<'_>) {
        let list = self.reads(computer, "connections.tools", came, tools::read);
        let Some(open) = &mut self.open else {
            return;
        };
        match list {
            Some(list) => {
                open.choice.follow(&list);
                open.tools.is(list);
            }
            None => open.tools.fails(),
        }
        self.settle(id.0, &About::Tools);
    }

    fn heard_sandbox(&mut self, computer: &ComputerKey, came: Came<'_>) {
        let server = (self.open.as_ref())
            .and_then(|open| open.identity.as_ref())
            .and_then(|identity| identity.server.clone());
        let Some(server) = server else {
            return;
        };
        let about = match came {
            Came::Refused(sandbox::NOT_ADMITTED) => Some(Server::NotThere),
            _ => self.reads(computer, "connectors.list", came, |body| {
                sandbox::read(body, &server)
            }),
        };
        let Some(open) = &mut self.open else {
            return;
        };
        match about {
            Some(Server::Is(sandbox)) => open.sandbox.is(Some(sandbox)),
            Some(Server::NotThere) => open.sandbox.is(None),
            Some(Server::CantRead) | None => open.sandbox.fails(),
        }
    }

    fn heard_newest(&mut self, computer: &ComputerKey, id: AskId, came: Came<'_>) {
        let page = self.reads(computer, "audit.list", came, audit::read);
        let Some(open) = &mut self.open else {
            return;
        };
        open.newest_failed = page.is_none();
        if let Some(page) = page {
            open.history.newest(id.0, page);
        }
    }

    fn heard_older(&mut self, computer: &ComputerKey, id: AskId, from: u64, came: Came<'_>) {
        let page = self.reads(computer, "audit.list", came, audit::read);
        let Some(open) = &mut self.open else {
            return;
        };
        match page {
            Some(page) => open.history.more(from, id.0, page),
            None => open.history.cant_read(from),
        }
    }

    fn wants_more_uses(&mut self, after: Option<UseId>) {
        let can = |open: &&mut Open| open.standing == Standing::Here;
        let Some(open) = self.open.as_mut().filter(can) else {
            return;
        };
        if let Some(from) = open.history.wants_more(after) {
            self.ask_part(About::Older(from));
        }
    }

    fn reads_history_anew(&mut self) {
        let can = |open: &&mut Open| open.standing == Standing::Here;
        if (self.open.as_mut().filter(can)).is_some_and(|open| open.history.begins_anew()) {
            self.ask_part(About::Newest);
        }
    }

    // The watches

    /// Opens what is to be watched and closes what isn't any more. A watch begins with the list that is there, so that nothing
    /// between the two is missed.
    fn mind_watches(&mut self) {
        for at in 0..self.lanes.len() {
            let computer = self.lanes[at].computer.key.clone();
            let is_wanted = self.is_in_front(&computer);
            let lane = &self.lanes[at];
            let digest = lane.overview.as_ref().and_then(|its| its.digest.clone());
            match (lane.watch, digest) {
                (Some(watch), _) if !is_wanted => {
                    self.lanes[at].watch = None;
                    self.orders.push(Order::Unwatch(watch));
                }
                (None, Some(digest))
                    if is_wanted && lane.trouble.is_none() && lane.can_watch_now() =>
                {
                    let id = WatchId(self.next_number());
                    self.lanes[at].watch = Some(id);
                    self.orders.push(Order::Watch {
                        id,
                        computer,
                        service: PLEXUS,
                        operation: "connections.watch",
                        params: text(&WatchFrom { digest: &digest }),
                    });
                }
                _ => {}
            }
        }
    }

    fn noticed(&mut self, watch: WatchId, body: &[u8]) {
        let Some(lane) = self.lanes.iter_mut().find(|lane| lane.watch == Some(watch)) else {
            return;
        };
        let digest = Members::of_answer(body)
            .ok()
            .and_then(|its| its.id("digest"));
        let held = lane.overview.as_ref().and_then(|its| its.digest.as_ref());
        // After a change of the person themselves, the list is often there before its notice.
        if digest.is_some() && digest.as_ref() == held && lane.trouble.is_none() {
            return;
        }
        if lane.asked > lane.heard {
            // The answer under way can be from before the change.
            lane.reads_again = true;
            return;
        }
        let computer = lane.computer.key.clone();
        self.ask_overview(&computer);
    }

    fn watch_ended(&mut self, watch: WatchId, end: WatchEnd) {
        let Some(lane) = self.lanes.iter_mut().find(|lane| lane.watch == Some(watch)) else {
            return;
        };
        lane.watch = None;
        match end {
            WatchEnd::Refused => lane.has_no_watch = true,
            WatchEnd::Lost => {
                // The next one begins with a list that is read now.
                let reads = std::mem::take(&mut lane.may_reopen);
                lane.watch_rests = !reads;
                let computer = lane.computer.key.clone();
                if reads {
                    self.ask_overview(&computer);
                }
            }
        }
    }

    // The changes

    /// Whether a change can begin now.
    pub(crate) fn can_change(&self) -> bool {
        self.open.as_ref().is_some_and(|open| {
            open.standing == Standing::Here
                && (open.identity.as_ref()).is_some_and(|identity| identity.is_certain())
                && !self.changes.get(&open.key).is_some_and(Change::is_open)
        })
    }

    /// The last change of the open page. One that belongs to another sign-in under the same id isn't shown.
    pub(crate) fn change(&self) -> Option<&Change> {
        let open = self.open.as_ref()?;
        let change = self.changes.get(&open.key)?;
        (Some(&change.identity) == open.identity.as_ref()).then_some(change)
    }

    /// The person wants something changed. The list is read first: no call can say whose sign-in it means.
    fn begins(&mut self, wish: Wish) {
        self.begins_with(wish, Way::Plain);
    }

    fn begins_with(&mut self, wish: Wish, way: Way) {
        let Some(open) = &self.open else {
            return;
        };
        let Some(identity) = open.identity.clone().filter(|_| self.can_change()) else {
            return;
        };
        let key = open.key.clone();
        let number = self.ask_for_a_change(&key.computer);
        let change = Change {
            wish,
            identity,
            phase: Phase::Looks(number),
            way,
            is_void: false,
            explanation: None,
        };
        self.changes.insert(key, change);
    }

    /// The list of a computer has come: what waited for it goes out, and what is only shown there is settled.
    fn look_at_changes(&mut self, computer: &ComputerKey, number: u64) {
        let waiting: Vec<ConnectionKey> = (self.changes.iter())
            .filter(|(key, change)| {
                let is_due = match change.phase {
                    Phase::Looks(asked) => asked <= number,
                    _ => false,
                };
                key.computer == *computer && is_due
            })
            .map(|(key, _)| key.clone())
            .collect();
        for key in waiting {
            self.goes_out(&key);
        }
        if self
            .open
            .as_ref()
            .is_some_and(|open| open.key.computer == *computer)
        {
            self.settle(number, &About::Overview);
        }
    }

    /// Whose sign-in it is, was just read.
    pub(crate) fn goes_out(&mut self, key: &ConnectionKey) {
        let id = self.next_number();
        let Some(lane) = self
            .lanes
            .iter()
            .find(|lane| lane.computer.key == key.computer)
        else {
            return;
        };
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        let is_partial = lane.overview.as_ref().is_some_and(|its| its.is_partial);
        match lane.connection(&key.id) {
            Some(found) if lane.trouble.is_none() && found.identity == change.identity => {
                if matches!(change.way, Way::Asks { .. }) {
                    return self.prepares(key);
                }
                let until = change.way.until();
                if until.is_some_and(|until| until <= self.now.steady) {
                    return self.is_not_sent(key, true);
                }
                let container = change.way.container();
                change.phase = Phase::Out(id);
                self.orders.push(Order::Change(Call {
                    id: ChangeId(id),
                    computer: key.computer.clone(),
                    service: PLEXUS,
                    operation: change.wish.operation(),
                    connection: key.id.clone(),
                    params: change.wish.params(&key.id, container),
                    // The signature is the person's yes already.
                    may_ask_the_person: change.way.may_ask() && change.wish.may_ask_the_person(),
                    is_signed: container.is_some(),
                    until,
                }));
            }
            // Nobody could say to whom it would go.
            None if lane.trouble.is_none() && !is_partial => self.has_nobody(key),
            Some(_) if lane.trouble.is_none() => self.has_nobody(key),
            _ => self.is_not_sent(key, false),
        }
    }

    fn ended(&mut self, id: ChangeId, end: End<'_>) {
        let found = (self.changes.iter()).find(|(_, change)| change.phase == Phase::Out(id.0));
        let Some((key, change)) = found else {
            return;
        };
        let key = key.clone();
        if matches!(change.way, Way::Signed(_)) {
            return self.a_signed_call_ended(&key, end);
        }
        let operation = change.wish.operation().name();
        let (outcome, unexpected) = change.wish.outcome(end);
        if let Some(unexpected) = unexpected {
            self.records(&key.computer, operation, unexpected);
        }
        match outcome {
            Outcome::Gone => self.is_gone(&key),
            Outcome::Said(said) => {
                let after = self.number;
                let change = self.changes.get_mut(&key).expect("it was found");
                change.phase = Phase::Reads(said, after);
                self.reads_behind(&key);
            }
            Outcome::Over(state) => self.is_over_with(&key, state, end),
        }
    }

    /// The computer has said no, to the rule itself or to the question about it.
    pub(crate) fn is_refused(&mut self, key: &ConnectionKey, end: End<'_>) {
        let Some(change) = self.changes.get(key) else {
            return;
        };
        match change.wish.outcome(end).0 {
            Outcome::Gone => self.is_gone(key),
            Outcome::Over(state) => self.is_over_with(key, state, end),
            Outcome::Said(_) => {}
        }
    }

    fn is_over_with(&mut self, key: &ConnectionKey, state: ChangeState, end: End<'_>) {
        // The refusal says that something is other than on the screen.
        let reads = matches!(state, ChangeState::Refused(_));
        if matches!(
            state,
            ChangeState::Refused(Refused::StoppedByRule { .. } | Refused::Other { .. })
        ) && let End::Refused {
            detail: Some(detail),
            message,
            ..
        } = end
            && let Some(reasons) = Members::of_answer(detail)
                .ok()
                .and_then(|detail| detail.reasons())
            && let Some(change) = self.changes.get_mut(key)
        {
            change.explanation = Some((
                reasons,
                message.and_then(|message| TheirWords::of(message, limits::DESCRIPTION)),
            ));
        }
        let shows = self.changes.get(key).map(|change| shows(&change.wish));
        self.is_over(key, state);
        if let Some(shows) = shows.filter(|_| reads) {
            self.reads_part_behind(key, shows);
        }
    }

    /// Reads what shows how the change of this connection stands, for whoever looks.
    pub(crate) fn reads_behind(&mut self, key: &ConnectionKey) {
        if let Some(change) = self.changes.get(key) {
            let shows = shows(&change.wish);
            self.reads_part_behind(key, shows);
        }
    }

    fn reads_part_behind(&mut self, key: &ConnectionKey, shows: About) {
        // The list has the number of tools that wait. Where it's watched, a notice comes when that is another one.
        let is_watched = (self.lane(&key.computer)).is_some_and(|lane| lane.watch.is_some());
        let is_in_the_list = shows != About::Policies && self.front == Some(Front::List);
        if is_in_the_list && !is_watched {
            self.ask_overview(&key.computer);
        }
        let is_shown = (self.open.as_ref())
            .is_some_and(|open| open.key == *key && open.standing == Standing::Here);
        if is_shown && self.is_page_in_front() {
            match shows {
                // The number of tools that wait stands in the list, so that one comes first.
                About::Tools => self.read(&key.computer),
                About::Overview => {
                    self.ask_overview(&key.computer);
                }
                part => self.ask_part(part),
            }
        }
    }

    /// A list has come that was asked for with this number. It says what became of a change that waits for it.
    fn settle(&mut self, number: u64, about: &About) {
        let Some(open) = &self.open else {
            return;
        };
        let Some(change) = self.changes.get(&open.key) else {
            return;
        };
        let Phase::Reads(said, after) = &change.phase else {
            return;
        };
        if *after >= number || shows(&change.wish) != *about {
            return;
        }
        let key = open.key.clone();
        if Some(&change.identity) != open.identity.as_ref() {
            // It belonged to the sign-in that was there before.
            self.changes.remove(&key);
            return;
        }
        let wish = &change.wish;
        let state = match about {
            About::Policies => {
                (open.policies.content.as_ref()).and_then(|list| wish.in_policies(said, list))
            }
            About::Tools => {
                (open.tools.content.as_ref()).and_then(|list| wish.in_tools(said, list))
            }
            _ => {
                let is_here = open.standing == Standing::Here;
                let facts = open.facts.as_ref().filter(|_| is_here);
                facts.and_then(|facts| wish.in_facts(said, facts.ask_for_access))
            }
        };
        let state = state.unwrap_or_else(|| Wish::unread(said));
        self.is_over(&key, state);
    }

    pub(crate) fn is_over(&mut self, key: &ConnectionKey, state: ChangeState) {
        let open = self.open.as_mut().filter(|open| open.key == *key);
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        let Some(open) = open else {
            // Its reader has left.
            self.changes.remove(key);
            return;
        };
        if let Wish::Add { rule, draft } = &change.wish
            && let Some(its) = open.draft.as_mut().filter(|its| its.id == *draft)
        {
            match state {
                ChangeState::Refused(Refused::NeedsMailRule) => {
                    its.was_refused_for_the_account(rule);
                }
                // The person can have begun to write another rule in it.
                ChangeState::Saved | ChangeState::SavedNotShown if open.draft_was_tried => {
                    open.draft = None;
                }
                _ => {}
            }
        }
        change.phase = Phase::Over(state);
    }

    /// The computer knows this connection no more.
    fn is_gone(&mut self, key: &ConnectionKey) {
        self.has_nobody(key);
        if let Some(overview) = self
            .lane_mut(&key.computer)
            .and_then(|lane| lane.overview.as_mut())
        {
            overview.connections.retain(|its| its.id != key.id);
        }
        if let Some(open) = self.open.as_mut().filter(|open| open.key == *key) {
            open.ends(Standing::Gone);
        }
    }

    // What the person taps

    fn sets(&mut self, action: &str, on_screen: Stamp, effect: Effect) {
        let list = self
            .open
            .as_ref()
            .and_then(|open| open.policies.content.as_ref());
        let Some(policy) = list.and_then(|list| list.of(action)) else {
            return;
        };
        let is_offered = (crate::view::choices(policy).iter())
            .any(|choice| choice.effect == effect && !choice.is_set);
        if stamp(policy) != on_screen || !is_offered {
            return;
        }
        let wish = Wish::Set {
            action: policy.action.clone(),
            effect,
            lifts: policy.is_lifted_by(effect),
            may_leave: !policy.is_available,
        };
        self.begins(wish);
    }

    fn removes(&mut self, rule: &str, on_screen: Stamp) {
        let Some(open) = &self.open else {
            return;
        };
        let list = open.policies.content.as_ref();
        let Some(rule) = list
            .and_then(|list| list.rule(rule))
            .filter(|rule| open.standing == Standing::Here && stamp(*rule) == on_screen)
        else {
            return;
        };
        if !matches!(
            self.removal(&open.key.computer, &rule.id),
            Removal::Offered { .. }
        ) {
            return;
        }
        self.orders.push(Order::Remove {
            computer: open.key.computer.clone(),
            module: PLEXUS,
            rule: rule.id.clone(),
        });
    }

    /// Only the approval that stands on the page. By now it can be another one, and then the page says so.
    fn opens_the_card(&mut self, card: Arc<str>) {
        let Some(open) = &self.open else { return };
        let needs = open
            .facts
            .as_ref()
            .and_then(|facts| facts.needs_access.as_ref());
        if needs.and_then(|needs| needs.card.as_ref()) == Some(&card) {
            let computer = open.key.computer.clone();
            self.orders.push(Order::OpenCard { computer, card });
        }
    }

    fn asks_for_access(&mut self, on: bool) {
        let facts = self.open.as_ref().and_then(|open| open.facts.as_ref());
        if facts.and_then(|facts| facts.ask_for_access) == Some(!on) {
            self.begins(Wish::AskForAccess(on));
        }
    }

    fn starts_rule(&mut self) {
        let id = self.next_number();
        let Some(open) = &mut self.open else {
            return;
        };
        let Some(list) = open.policies.content.as_ref() else {
            return;
        };
        if open.standing == Standing::Here && crate::view::can_add_rule(list) {
            open.draft = Some(Draft::new(id, list));
            open.draft_was_tried = false;
        }
    }

    fn edits(&mut self, edit: Edit) {
        let Some(open) = &mut self.open else {
            return;
        };
        let (Some(draft), Some(list)) = (&mut open.draft, &open.policies.content) else {
            return;
        };
        let is_out = (self.changes.get(&open.key)).is_some_and(|change| {
            let is_its = matches!(&change.wish, Wish::Add { draft: its, .. } if *its == draft.id);
            // Before the computer has the rule, the person can still want another one. That takes back what they have read and signed.
            let is_fixed = change.way.is_plain() || matches!(change.phase, Phase::Reads(..));
            is_its && change.is_open() && is_fixed
        });
        if is_out {
            // What is on its way stays what stands on the screen.
            return;
        }
        let before = draft.rule(list);
        let computer = &open.key.computer;
        draft.edit(edit, list, |id| lives_on(&self.fonsos, id, computer));
        if draft.rule(list) != before {
            open.draft_was_tried = false;
        }
    }

    fn look_at_draft(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        let computer = &open.key.computer;
        if let Some(draft) = &mut open.draft {
            draft.look_again(open.policies.content.as_ref(), |id| {
                lives_on(&self.fonsos, id, computer)
            });
        }
    }

    fn adds_rule(&mut self, on_screen: Stamp) {
        if !self.can_add() {
            return;
        }
        let Some(open) = &mut self.open else {
            return;
        };
        let (Some(draft), Some(list)) = (&open.draft, &open.policies.content) else {
            return;
        };
        let Some(rule) = draft.rule(list) else {
            return;
        };
        if open.stamp_of(draft, &rule) != on_screen {
            return;
        }
        let draft = draft.id;
        open.draft_was_tried = true;
        let key = open.key.clone();
        let way = self.way_of(&rule, draft);
        match &way {
            Way::Signed(_) => self.passes(&key, RuleSharing::Adding),
            _ => self.forgets_what_was_shared(&key),
        }
        self.begins_with(Wish::Add { rule, draft }, way);
    }

    /// Whether the rule of the draft can be added now.
    pub(crate) fn can_add(&self) -> bool {
        let Some(open) = &self.open else {
            return false;
        };
        let (Some(draft), Some(list)) = (&open.draft, &open.policies.content) else {
            return false;
        };
        let was_there = matches!(self.draft_state(), Some(ChangeState::WasThere));
        let is_free = !was_there && !self.is_publishing(&open.key) && self.may_try_again();
        self.can_change() && draft.rule(list).is_some() && !draft.needs_account() && is_free
    }

    /// What became of the last try with the draft as it stands.
    pub(crate) fn draft_state(&self) -> Option<ChangeState> {
        let draft = self.open.as_ref()?.draft.as_ref()?;
        if draft.needs_account() {
            return Some(ChangeState::Refused(Refused::NeedsMailRule));
        }
        self.draft_change().and_then(Change::state)
    }

    pub(crate) fn draft_change(&self) -> Option<&Change> {
        let open = self.open.as_ref()?;
        let draft = open.draft.as_ref()?;
        self.change().filter(|change| {
            open.draft_was_tried
                && !draft.needs_account()
                && matches!(&change.wish, Wish::Add { draft: its, .. } if *its == draft.id)
        })
    }

    fn chooses(&mut self, tool: ToolKey, is_chosen: bool) {
        let Some(open) = &mut self.open else {
            return;
        };
        let list = open.tools.content.as_ref();
        let found = list.and_then(|list| list.approvable(list.find(&tool)?));
        if found.is_none() {
            return;
        }
        if is_chosen {
            open.choice.chosen.insert(tool);
        } else {
            open.choice.chosen.remove(&tool);
        }
    }

    fn approves(&mut self, on_screen: Stamp) {
        let Some(open) = &self.open else {
            return;
        };
        let Some(list) = open.tools.content.as_ref().filter(|_| open.can_approve()) else {
            return;
        };
        let batch = open.choice.batch(list);
        if !batch.is_empty() && stamp(&batch) == on_screen {
            self.begins(Wish::Approve(batch));
        }
    }

    fn switches(&mut self, tool: ToolKey, on: bool) {
        let list = (self.open.as_ref()).and_then(|open| open.tools.content.as_ref());
        let status = list.and_then(|list| list.find(&tool)).map(|its| its.status);
        let is_offered = match status {
            Some(Status::Active) => !on,
            Some(Status::Off) => on,
            _ => false,
        };
        if is_offered {
            self.begins(Wish::Switch { tool, on });
        }
    }

    pub(crate) fn lane(&self, computer: &ComputerKey) -> Option<&Lane> {
        (self.lanes.iter()).find(|lane| lane.computer.key == *computer)
    }

    fn lane_mut(&mut self, computer: &ComputerKey) -> Option<&mut Lane> {
        (self.lanes.iter_mut()).find(|lane| lane.computer.key == *computer)
    }
}

const OVERVIEW: &str = "connections.overview";

/// Which list shows what became of a change.
fn shows(wish: &Wish) -> About {
    match wish {
        Wish::Set { .. } | Wish::Add { .. } => About::Policies,
        Wish::Approve(_) | Wish::Switch { .. } => About::Tools,
        Wish::AskForAccess(_) => About::Overview,
    }
}

/// Whether this Fonso is on this computer. A rule counts on one computer only, so another Fonso would never be touched by it.
pub(crate) fn lives_on(fonsos: &[Fonso], id: &str, computer: &ComputerKey) -> bool {
    (fonsos.iter()).any(|fonso| fonso.id.as_str() == id && fonso.on.as_ref() == Some(computer))
}

/// What something on the screen looked like, as a number.
pub(crate) fn stamp(of: &impl std::hash::Hash) -> Stamp {
    use std::hash::{DefaultHasher, Hasher};
    let mut hasher = DefaultHasher::new();
    of.hash(&mut hasher);
    Stamp(hasher.finish())
}

/// How many characters of a key stand beside a name that two computers have.
const SHORT: usize = 4;

/// Two computers with one name get the beginnings of their keys as a mark, as long as they need to be to differ.
fn names(computers: &[Computer]) -> Vec<Arc<ComputerName>> {
    let name = |one: &Computer| {
        let others: Vec<&str> = (computers.iter())
            .filter(|other| other.key != one.key && other.name == one.name)
            .map(|other| other.key.as_str())
            .collect();
        let key = one.key.as_str();
        let begin = |count: usize| key.chars().take(count).collect::<String>();
        let is_clear = |count: &usize| {
            let mark = begin(*count);
            others.iter().all(|other| !other.starts_with(&mark))
        };
        let count = (SHORT..key.chars().count()).find(is_clear);
        let mark = count.map_or_else(|| key.to_owned(), begin);
        Arc::new(ComputerName {
            key: one.key.clone(),
            name: one.name.clone(),
            mark: (!others.is_empty()).then(|| mark.into()),
        })
    };
    computers.iter().map(name).collect()
}

impl Lane {
    fn new(computer: Computer, name: Arc<ComputerName>) -> Self {
        Self {
            computer,
            name,
            overview: None,
            trouble: None,
            heard: 0,
            asked: 0,
            reads_again: false,
            watch: None,
            has_no_watch: false,
            watch_rests: false,
            may_reopen: true,
        }
    }

    pub(crate) fn connection(&self, id: &str) -> Option<&Connection> {
        let overview = self.overview.as_ref()?;
        overview.connections.iter().find(|its| *its.id == *id)
    }

    /// An answer is under way.
    pub(crate) fn is_reading(&self) -> bool {
        self.asked > self.heard
    }

    /// While an answer is under way, the digest that is here may be an old one.
    fn can_watch_now(&self) -> bool {
        !self.has_no_watch && !self.watch_rests && !self.is_reading()
    }
}

impl Open {
    /// The page is over and says so, whatever comes later.
    pub(crate) fn is_over(&self) -> bool {
        matches!(self.standing, Standing::Gone | Standing::Unpaired)
    }

    fn ends(&mut self, standing: Standing) {
        self.is_unread(standing);
        self.facts = None;
        self.draft = None;
        // Another sign-in's uses are none of this page's.
        self.history = History::default();
        self.newest = None;
        self.newest_failed = false;
    }

    /// Nobody knows how things stand now. What was done stays: it's over, and can't become another thing.
    fn is_unread(&mut self, standing: Standing) {
        self.standing = standing;
        self.policies = Held::default();
        self.tools = Held::default();
        self.sandbox = Held::default();
    }

    /// The program of a server on the computer has changed, and only somebody at the computer can say yes to it.
    pub(crate) fn needs_the_computer(&self) -> bool {
        let is_local = (self.identity.as_ref()).is_some_and(|identity| identity.is_local());
        let has_changed = (self.facts.as_ref())
            .is_some_and(|facts| facts.start_error == Some(crate::rows::StartError::Changed));
        is_local && has_changed
    }

    fn can_approve(&self) -> bool {
        !self.needs_the_computer()
    }
}
