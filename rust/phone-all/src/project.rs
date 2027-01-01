//! Joins [`phone_project`], the page of one project on one computer: its kind, its memory pack, and changing them.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;

use package_words::{Language, Sentence, project as words};
use phone_feature::{
    Call, Change, Computer, ComputerKey, ComputerName, Event, Facts, Failure, Feature, Fonso,
    FonsoId, LONGEST_CHECK, Lane, Millis, Now, Number, Numbers, Offer, Order, PageNumber, Patience,
    Random, Session, Tap, TapEnd,
};
use phone_project::{
    Ask, AskId, CallId, Came, Change as Wanted, End, Fact, Member, Offers, Page, Project,
    QuestionId, Step, Subject, Todo,
};
use phone_wire::services::ENTORHINAL;
use serde_json::json;

const SET_KIND: &str = "project.set_domain";
const SET_PACK: &str = "project.set_pack";
const CLEAR_PACK: &str = "project.clear_pack";

/// The two questions whose answers a change is compared with before it goes.
const COMPARED: [&str; 2] = ["project.get_domain", "project.get_pack"];
/// It's asked only when the whole page is read.
const OF_A_WHOLE_READING: &str = "enumerate";

/// The computer doesn't tell by itself when a project changes, so a page that is seen is read again so often.
const READ_EVERY: Millis = 30_000;
/// So long a question waits for a session, like every tap.
const WAITS: Millis = 30_000;
/// No try to send a change begins later than this after its yes: what it was compared with is true for a moment only.
const TRIED_FOR: Millis = 5_000;

type Out = Order<OpenProject, ProjectPage>;

/// What a number of ours stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    Ask(AskId),
    /// With its page, because the end can come after that is closed, and each page counts its calls from the beginning.
    Change(PageNumber, CallId),
}

/// Which project, and on which computer. The same project on another computer is another page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenProject {
    /// The computer.
    pub computer: ComputerKey,
    /// The project's id there.
    pub project: Arc<str>,
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq)]
pub enum OnProject {
    /// They choose a line of the lists, want to go back, or want something to be checked again. The screen gives back the subject that
    /// stands there. A question follows.
    Choose(Subject),
    /// They say yes to this question.
    Confirm(QuestionId),
    /// They don't want to change it, or have read how it has ended.
    Dismiss,
    /// They want to know what has become of a change without an answer.
    CheckStatus,
}

/// The page as it is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectPage {
    /// What the rules make of it.
    pub page: Arc<Page>,
    /// What stands beside the computer's name when another one has the same.
    pub mark: Option<Arc<str>>,
    /// All Fonsos, with their names and faces. Those that work in the project stand in the page with their ids.
    pub fonsos: Arc<[Fonso]>,
    /// What is said beside the facts and choices, in the person's language.
    pub words: Arc<ProjectWords>,
}

/// Words for the project and the sheets that can open over it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectWords {
    /// The project itself.
    pub page: words::PageSays,
    /// The choices of kind.
    pub kinds: Option<words::ListSays>,
    /// The choices of memory pack.
    pub packs: Option<words::ListSays>,
    /// The sheet of a change.
    pub sheet: Option<words::SheetSays>,
    /// The Fonsos with a named role, in the order of the page's members.
    pub roles: Vec<(FonsoId, Sentence)>,
}

/// A question that is out.
#[derive(Clone, Copy, Debug)]
struct Asked {
    number: Number,
    operation: &'static str,
    since: Millis,
}

/// An open page.
#[derive(Debug)]
struct Opened {
    page: PageNumber,
    computer: ComputerKey,
    project: Arc<str>,
    rules: Project,
    session: Option<Session>,
    asked: BTreeMap<AskId, Asked>,
    /// Questions for which there's no session yet, with the moment at which they are given up.
    waits: Vec<(Ask, Millis)>,
    patience: BTreeMap<&'static str, Patience>,
    /// When the whole page was read last.
    read_at: Millis,
    /// Whether the person sees it. `None` until they have seen it for the first time: it was read when it was opened.
    is_seen: Option<bool>,
    /// A change is out.
    is_changing: bool,
    shown: Option<ProjectPage>,
    words_input: Option<(Language, Arc<ComputerName>)>,
}

/// One set of rules for each opening, and what they needn't know: numbers, keys and moments.
#[derive(Debug)]
pub struct Projects {
    random: Random,
    numbers: Numbers<Ordered>,
    open: Option<Opened>,
}

/// What the project's page needs of the moment in which it hears something.
struct Moment<'a> {
    facts: &'a Arc<Facts>,
    now: Millis,
    random: &'a mut Random,
    numbers: &'a mut Numbers<Ordered>,
    orders: Vec<Out>,
}

impl Opened {
    fn new(page: PageNumber, what: OpenProject, computer: &Computer, now: Millis) -> Self {
        let rules = Project::new(what.project.clone(), computer.name.name.clone());
        Self {
            page,
            computer: what.computer,
            project: what.project,
            rules,
            session: None,
            asked: BTreeMap::new(),
            waits: Vec::new(),
            patience: BTreeMap::new(),
            read_at: now,
            is_seen: None,
            is_changing: false,
            shown: None,
            words_input: None,
        }
    }

    /// The Fonsos whose computer says that they work in this project, by their names. As long as the row of one there isn't known, what was
    /// said before goes on, because the list could lack that one.
    fn knows_who_works_in_it(&mut self, computer: &Computer, facts: &Facts) {
        let here = facts
            .fonsos
            .iter()
            .filter(|its| its.on == Some(computer.id));
        let mut members = Vec::new();
        for fonso in here {
            let Some(row) = &fonso.row else { return };
            if row.left_out.contains(&"project") {
                return self.rules.set_members(None);
            }
            if (row.project.as_ref()).is_some_and(|its| *its.id == *self.project) {
                members.push(Member {
                    id: fonso.id.clone(),
                    name: fonso.name.clone().unwrap_or_default(),
                    leads: fonso.leads,
                });
            }
        }
        members.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
        self.rules.set_members(Some(members));
    }

    /// Takes over what has changed around the page.
    fn knows(&mut self, computer: &Computer, at: &mut Moment<'_>) {
        self.rules.set_computer(computer.name.name.clone());
        self.knows_who_works_in_it(computer, at.facts);
        if let Some(offers) = offers(&computer.offers) {
            self.rules.set_offers(offers);
        }
        let is_new = computer.session.is_some() && computer.session != self.session;
        self.session = computer.session;
        let is_seen = at.facts.is_seen(self.page);
        let has_come_back = is_seen && self.is_seen == Some(false);
        if is_seen || self.is_seen.is_some() {
            self.is_seen = Some(is_seen);
        }
        if is_new || has_come_back {
            self.reads(at);
        }
    }

    /// Reads the whole page, unless a reading of it waits for a session.
    fn reads(&mut self, at: &mut Moment<'_>) {
        self.read_at = at.now;
        let is_whole = |(ask, _): &(Ask, Millis)| ask.operation == OF_A_WHOLE_READING;
        if !self.waits.iter().any(is_whole) {
            let todo = self.rules.read();
            self.does(todo, at);
        }
    }

    fn does(&mut self, todo: Todo, at: &mut Moment<'_>) {
        let asks = todo.asks.into_iter();
        self.waits.extend(asks.map(|ask| (ask, at.now + WAITS)));
        at.orders
            .extend(todo.unexpected.map(|why| Order::Note(why.to_string())));
        let its = at.facts.computer_with_key(&self.computer);
        if let (Some(call), Some(computer)) = (todo.call, its) {
            self.is_changing = true;
            let tap = Tap {
                number: at.numbers.give(Ordered::Change(self.page, call.id)),
                computer: computer.id,
                change: Change::Call {
                    expects: &[],
                    call: self.call(&call.change, &at.random.key()),
                    // Behind another one it could wait for minutes, and what it was compared with would be old.
                    lane: Lane::Free,
                    // The computer asks who is there before it answers.
                    check: Some(LONGEST_CHECK),
                },
                until: Some(at.now + TRIED_FOR),
            };
            at.orders.push(Order::Tap(tap));
        }
    }

    /// `key` is kept nowhere, because nothing is sent again.
    fn call(&self, wanted: &Wanted, key: &str) -> Call {
        let id = &*self.project;
        let (operation, params) = match wanted {
            // No kind is a null. Without the member the computer refuses.
            Wanted::Kind(kind) => (
                SET_KIND,
                json!({"project_id": id, "domain": kind.as_deref(), "request_key": key}),
            ),
            Wanted::Pack(pack) => (
                SET_PACK,
                json!({"project_id": id, "name": &*pack.name, "version": &*pack.version, "request_key": key}),
            ),
            Wanted::DefaultPack => (CLEAR_PACK, json!({"project_id": id, "request_key": key})),
        };
        let (service, params) = (ENTORHINAL, params.to_string());
        Call {
            service,
            operation,
            params,
        }
    }

    /// Sends what waits. While there's no session, what has waited too long ends without an answer.
    fn sends(&mut self, at: &mut Moment<'_>) {
        if let Some(session) = self.session {
            for (ask, _) in std::mem::take(&mut self.waits) {
                let number = at.numbers.give(Ordered::Ask(ask.id));
                let patience = self.patience.entry(ask.operation).or_default();
                let asked = Asked {
                    number,
                    operation: ask.operation,
                    since: at.now,
                };
                self.asked.insert(ask.id, asked);
                at.orders.push(Order::Ask {
                    number,
                    session,
                    call: Call {
                        service: ENTORHINAL,
                        operation: ask.operation,
                        params: ask.params,
                    },
                    patience: patience.millis(),
                });
            }
        }
        while let Some(late) = self.waits.iter().position(|(_, until)| *until <= at.now) {
            let (ask, _) = self.waits.remove(late);
            let todo = self.rules.heard(ask.id, Came::NoAnswer);
            self.does(todo, at);
        }
    }

    fn is_answered(&mut self, id: AskId, result: Result<Vec<u8>, Failure>, at: &mut Moment<'_>) {
        let Some(asked) = self.asked.remove(&id) else {
            return;
        };
        let patience = self.patience.entry(asked.operation).or_default();
        match &result {
            Ok(_) | Err(Failure::Refused { .. }) => patience.learn(asked.since, at.now),
            Err(Failure::TooSlow) => patience.was_too_short(),
            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
        }
        let came = match &result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, .. }) => Came::Refused(code),
            Err(_) => Came::NoAnswer,
        };
        let todo = self.rules.heard(id, came);
        self.does(todo, at);
    }

    fn has_ended(&mut self, id: CallId, end: TapEnd, at: &mut Moment<'_>) {
        self.is_changing = false;
        let end = match &end {
            TapEnd::Done(body) => End::Answer(body),
            TapEnd::Refused { code, .. } => End::Refused(code),
            TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
            TapEnd::MayHaveRun => End::NotKnown,
        };
        let todo = self.rules.ended(id, end);
        self.does(todo, at);
    }

    /// The phone was locked. A yes whose comparison is still under way hasn't left, and it doesn't count any more. Without the answers
    /// to the comparison the rules send nothing and say so.
    fn takes_the_yes_back(&mut self, at: &mut Moment<'_>) {
        let is_comparing = matches!(self.rules.page().step, Some(Step::Sending(_)));
        if !is_comparing || self.is_changing {
            return;
        }
        let is_it = |operation: &str| COMPARED.contains(&operation);
        let out = self.asked.extract_if(.., |_, its| is_it(its.operation));
        let mut given_up: Vec<AskId> = Vec::new();
        for (id, asked) in out {
            at.numbers.take(asked.number);
            at.orders.push(Order::Forget(asked.number));
            given_up.push(id);
        }
        let waits = self.waits.extract_if(.., |(ask, _)| is_it(ask.operation));
        given_up.extend(waits.map(|(ask, _)| ask.id));
        // In the order in which they were asked, or an older one would count for a newer one.
        given_up.sort_unstable();
        for id in given_up {
            let todo = self.rules.heard(id, Came::NoAnswer);
            self.does(todo, at);
        }
    }

    /// Nobody waits for an answer any more.
    fn forgets(self, at: &mut Moment<'_>) {
        for asked in self.asked.into_values() {
            at.numbers.take(asked.number);
            at.orders.push(Order::Forget(asked.number));
        }
    }

    fn reads_next(&self) -> Option<Millis> {
        (self.is_seen == Some(true)).then_some(self.read_at + READ_EVERY)
    }

    /// The page, if it's another one than the screen has.
    fn shows(&mut self, computer: &Computer, facts: &Facts) -> Option<Out> {
        let page = self.rules.page();
        let same = self.shown.as_ref().map(|shown| &shown.page);
        let page = match same.filter(|shown| ***shown == page) {
            Some(shown) => shown.clone(),
            None => Arc::new(page),
        };
        let input = (facts.language, computer.name.clone());
        let words = self
            .shown
            .as_ref()
            .filter(|shown| {
                Arc::ptr_eq(&shown.page, &page) && self.words_input.as_ref() == Some(&input)
            })
            .map_or_else(
                || Arc::new(project_words(&page, computer, facts)),
                |shown| shown.words.clone(),
            );
        self.words_input = Some(input);
        let page = ProjectPage {
            page,
            mark: computer.name.mark.clone(),
            fonsos: facts.fonsos.clone(),
            words,
        };
        if self.shown.as_ref() == Some(&page) {
            return None;
        }
        self.shown = Some(page.clone());
        Some(Order::Shows(self.page, page))
    }
}

fn project_words(page: &Page, computer: &Computer, facts: &Facts) -> ProjectWords {
    let name = crate::catalog::words::computer(&computer.key, facts);
    let members = match &page.members {
        Fact::Is { value } | Fact::CantRead { last: Some(value) } => value.as_ref(),
        Fact::Reading | Fact::CantRead { last: None } => &[],
    };
    crate::catalog::words::with_app(facts, |app| {
        let around = words::Around {
            app,
            computer: name.as_ref(),
        };
        ProjectWords {
            page: words::page(page, &around),
            kinds: page.kinds.as_ref().map(|one| words::kinds(one, &around)),
            packs: page.packs.as_ref().map(|one| words::packs(one, &around)),
            sheet: page
                .step
                .as_ref()
                .map(|one| words::sheet(one, page, &around)),
            roles: members
                .iter()
                .filter_map(|one| Some((one.id.clone(), words::role(one, app)?)))
                .collect(),
        }
    })
}

/// What a computer lets this phone change. The page says of one that lets it change nothing that it can only be done there, so that is
/// told only when all of it is known. While a service starts anew, what was known before goes on.
fn offers(its: &phone_feature::Offers) -> Option<Offers> {
    let is_known = Cell::new(true);
    let offers = Offers::of(|operation| match its.of(ENTORHINAL, operation) {
        Offer::Yes => true,
        Offer::No => false,
        Offer::NotKnownYet => {
            is_known.set(false);
            false
        }
    });
    is_known.get().then_some(offers)
}

impl Feature for Projects {
    const NAME: &'static str = "project";
    const CHANGES: &'static [(&'static str, &'static str)] = &[
        (ENTORHINAL, CLEAR_PACK),
        (ENTORHINAL, SET_KIND),
        (ENTORHINAL, SET_PACK),
    ];
    const KEEPS: usize = 0;
    type Open = OpenProject;
    type Input = OnProject;
    type Page = ProjectPage;

    fn new(random: Random) -> Self {
        Self {
            random,
            numbers: Numbers::default(),
            open: None,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenProject, OnProject>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Vec<Out> {
        let mut at = Moment {
            facts,
            now: now.steady,
            random: &mut self.random,
            numbers: &mut self.numbers,
            orders: Vec::new(),
        };
        if let Event::Closed(_) = event {
            if let Some(open) = self.open.take() {
                open.forgets(&mut at);
            }
            return at.orders;
        }
        let mut is_new = false;
        if let Event::Opened(page, what) = &event {
            let Some(computer) = facts.computer_with_key(&what.computer) else {
                return vec![Order::Ends(*page, None)];
            };
            self.open = Some(Opened::new(*page, what.clone(), computer, now.steady));
            is_new = true;
        }
        let Some(mut open) = self.open.take() else {
            return at.orders;
        };
        // The page goes with its computer.
        let Some(computer) = facts.computer_with_key(&open.computer) else {
            let page = open.page;
            open.forgets(&mut at);
            at.orders.push(Order::Ends(page, None));
            return at.orders;
        };
        if is_new {
            // It's asked for before the session is told, or that would read it for the second time.
            open.reads(&mut at);
        }
        open.knows(computer, &mut at);
        match event {
            Event::Input(_, input) => {
                let todo = match input {
                    OnProject::Choose(subject) => open.rules.choose(&subject.wish()),
                    OnProject::Confirm(question) => open.rules.confirm(question),
                    OnProject::CheckStatus => open.rules.check_status(),
                    OnProject::Dismiss => {
                        open.rules.dismiss();
                        Todo::default()
                    }
                };
                open.does(todo, &mut at);
            }
            Event::Answered(number, result) => {
                if let Some(Ordered::Ask(id)) = at.numbers.take(number) {
                    open.is_answered(id, result, &mut at);
                }
            }
            Event::Tapped(number, end) => match at.numbers.take(number) {
                Some(Ordered::Change(page, id)) if page == open.page => {
                    open.has_ended(id, end, &mut at);
                }
                _ => {}
            },
            Event::Locked => open.takes_the_yes_back(&mut at),
            Event::Wakes => {
                // One reading after the other: a slow computer isn't asked for a second one meanwhile.
                if open.reads_next().is_some_and(|next| next <= at.now) {
                    match open.asked.is_empty() && open.waits.is_empty() {
                        true => open.reads(&mut at),
                        false => open.read_at = at.now,
                    }
                }
            }
            Event::Facts
            | Event::Opened(..)
            | Event::Closed(_)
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
            | Event::Said(..)
            | Event::Fetched(..)
            | Event::Found(..) => {}
        }
        open.sends(&mut at);
        at.orders.extend(open.shows(computer, facts));
        let orders = at.orders;
        self.open = Some(open);
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        let open = self.open.as_ref()?;
        let given_up = open.waits.iter().map(|(_, until)| *until);
        given_up.chain(open.reads_next()).min()
    }
}
