//! The history of a Fonso: what it has given to others, what it has asked, and what has happened on its board.
//!
//! [`phone_details`] knows what an answer means and joins the pages. This part holds the histories that were looked at last,
//! says which computer each is read from and until when it was surely so, and makes the page of the one that is shown.
//!
//! Nothing of it goes to the disk: it's looked at seldom, and it costs one reading.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    mem,
    sync::Arc,
};

use alfonso_chat::transcript::FonsoPaused;
use phone_causes::{Language, Names, Of, View};
use phone_details::{
    Card, ClosedAsk, Details, Event, First, Habits, KindChoice, Next, Older, Request, RequestId,
    Tab, WorkKey, WorkKind, WorkRow,
};
use phone_merge::{ComputerKey, FonsoId, FonsoRow, Keyed, Location, Millis, QuestionId};
use phone_wire::RunningWork;

use crate::{
    bell::{NeedsKey, NeedsRow},
    computers::ComputerName,
    facts::Facts,
    fonso::{BoardTrouble, Phone},
    home::{self, HomeRow},
    input::{Now, Reach},
    page::{ListChange, Page, Row},
};

/// So many histories stay in memory, those that were shown last. One can have a few hundred rows with whole requests.
const KEPT: usize = 5;

/// A reading that fails is news for the person only when nothing has come for so long, as with a board.
const FAILS_FOR: Millis = 10_000;

/// While the page is shown it's read once a minute. A page that is older than that and what a slow answer takes says how old it
/// is.
const FRESH_FOR: Millis = 90_000;

/// For the page of a call that names a work, a history isn't read again before this time is over, whatever the last reading has brought. With
/// the arrows somebody walks through ten such calls in a few seconds.
const WILL_DO_FOR: Millis = 60_000;

/// What a computer says to a question that it can't make sense of.
const NOT_UNDERSTOOD: &str = "invalid_request";

/// What is new on the page of a Fonso's history. Three lists are finished, and the screen shows one of them.
#[derive(Clone, Debug, PartialEq)]
pub struct DetailsNews {
    /// The work that the Fonso has given to others: what runs, what waits to start, what is paused, then everything else.
    pub work: ListChange<WorkLine>,
    /// The open questions, and what else waits for the person at this Fonso, in the order of the bell.
    pub open: ListChange<NeedsRow>,
    /// The closed questions, the one that was closed last first.
    pub closed: ListChange<ClosedLine>,
    /// What has happened on the board, the last first.
    pub timeline: ListChange<EventLine>,
    /// What stands beside them.
    pub facts: DetailsFacts,
}

/// One piece of work in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkLine {
    /// Under which heading it stands.
    pub part: WorkPart,
    /// The work.
    pub row: WorkRow,
}

/// The headings above the work, from top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkPart {
    /// It's open, and nobody has paused it.
    Running,
    /// It is waiting to start.
    Waiting,
    /// Somebody has paused it.
    Paused,
    /// Everything else, by [day](WorkRow::day).
    Other,
}

/// One closed question in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedLine(pub Arc<ClosedAsk>);

/// One event in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventLine(pub Arc<Event>);

impl Keyed for WorkLine {
    type Key = WorkKey;
    fn key(&self) -> &WorkKey {
        &self.row.key
    }
}

impl Keyed for ClosedLine {
    type Key = QuestionId;
    fn key(&self) -> &QuestionId {
        &self.0.id
    }
}

impl Keyed for EventLine {
    type Key = Arc<str>;
    fn key(&self) -> &Arc<str> {
        &self.0.id
    }
}

impl Row for WorkLine {
    fn for_a_tap(&self) -> Self {
        self.clone()
    }
}

impl Row for ClosedLine {
    fn for_a_tap(&self) -> Self {
        self.clone()
    }
}

impl Row for EventLine {
    fn for_a_tap(&self) -> Self {
        self.clone()
    }
}

/// What stands beside the lists.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DetailsFacts {
    /// The row of the home page, for the head of this one. `None` when no computer names this Fonso, or no names were read
    /// yet.
    pub row: Option<HomeRow>,
    /// Beside the work.
    pub work: WorkFacts,
    /// Beside the closed questions.
    pub closed: ListFacts,
    /// Beside the events.
    pub timeline: ListFacts,
    /// Whether this Fonso's computer offers the Shells list. `None` until its current session says.
    pub shells_offered: Option<bool>,
    /// The time of day at which everything here was surely so. `None` when it's so now, up to a minute, and when nothing was
    /// read yet.
    pub as_of: Option<Millis>,
    /// The computer that has the Fonso, while it doesn't answer.
    pub silent: Option<Arc<ComputerName>>,
    /// Why nothing newer comes.
    pub trouble: Option<BoardTrouble>,
    /// The work whose card is open. `None` when none is, and when that one isn't here any more.
    pub card: Option<Box<Card>>,
}

/// What stands beside the list of the work. The fields are those of [`phone_details::WorkPage`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[allow(
    missing_docs,
    reason = "each stands in phone_details::WorkPage under the same name"
)]
pub struct WorkFacts {
    pub list: ListFacts,
    pub kinds: Vec<KindChoice>,
    pub chosen: Option<WorkKind>,
    pub active: Option<u32>,
    pub running_count: Option<u32>,
    pub paused_count: Option<u32>,
    pub waiting_count: Option<u32>,
}

/// How a list stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListFacts {
    /// How its newest page stands. Before that was read, an empty list doesn't say that there is nothing.
    pub first: First,
    /// Whether there is more below.
    pub older: Older,
    /// How many rows the computer sent that this version of the app can't read.
    pub unreadable: u32,
}

impl Default for ListFacts {
    fn default() -> Self {
        Self {
            first: First::NotRead,
            older: Older::Unknown,
            unreadable: 0,
        }
    }
}

/// A question about a history to the computer that has the Fonso, ready to be sent. It only reads.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "until it has an end, the page waits for the answer"]
pub struct HistoryAsk {
    /// The computer.
    pub computer: ComputerKey,
    /// Goes back with whatever comes of it, see [`Input::History`](crate::Input::History).
    pub asked: HistoryAsked,
    /// The operation of the service `prefrontal`.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

/// Names one question about a history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryAsked {
    /// Which of the histories. One that was let go and is held again is another one.
    history: u64,
    id: RequestId,
    is_newest: bool,
}

impl HistoryAsked {
    /// Whether it asks for the newest page. When it brings nothing, the page can't do without another try.
    pub fn is_newest(&self) -> bool {
        self.is_newest
    }
}

/// What has come of a question about a history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryNews {
    /// The answer as it came.
    Answer(Vec<u8>),
    /// The computer can't make sense of the question. Another one can follow, see [`HistorySaid::AskThis`].
    NotUnderstood,
    /// The answer would be larger than the phone takes.
    TooLarge,
    /// The computer doesn't offer it, or not to this phone.
    NotOffered,
    /// It has brought nothing for another reason.
    Failed,
    /// Nobody waits for it any more: the session is over, or the page is left.
    GaveUp,
}

/// What that was worth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistorySaid {
    /// Nothing has to follow.
    Taken,
    /// This has to be asked instead, at once.
    AskThis(HistoryAsk),
    /// It couldn't be read. The text is one line for the record and never quotes what was sent.
    Unreadable(String),
    /// It has brought nothing.
    Nothing,
}

/// What the person does on the page of a history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnDetails {
    /// They pull the page down. Only the caller can have it read anew, so nothing is done about it here.
    ReadAnew,
    /// "Show older …": the next page of this list.
    Older(Tab),
    /// Show only this kind of work, or all with `None`.
    Choose(Option<WorkKind>),
    /// Open the card of this work, or close it with `None`.
    Card(Option<WorkKey>),
    /// Open the card of the work with this id. It's for whoever comes from the page of a call, which knows nothing more of the work. The card
    /// opens as soon as the work is there, unless the person opens another one before.
    Work(String),
}

/// What the row of the fleet says that touches a history: its board, its open questions, and its running work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Sign {
    board: Option<Millis>,
    waits: u32,
    work: Option<RunningWork>,
}

impl Sign {
    fn of(fonsos: &[FonsoRow<Facts>], fonso: &FonsoId) -> Self {
        let Some(row) = fonsos.iter().find(|row| row.fonso == *fonso) else {
            return Self::default();
        };
        let run = row.run.as_ref();
        Self {
            board: run.and_then(|run| run.carry.board_changed_at),
            waits: row.badge.waiting,
            work: run.and_then(|run| run.carry.work),
        }
    }
}

struct History {
    number: u64,
    details: Details,
    /// The computer that it's read from.
    from: Option<ComputerKey>,
    /// The computer whose newest reading is still on the page.
    read_from: Option<ComputerKey>,
    /// When each question that is out was asked.
    out: BTreeMap<RequestId, Now>,
    /// When the newest page was asked for that has been answered last.
    read: Option<Now>,
    /// The Fonso was on another computer then.
    has_moved: bool,
    /// What the row of the fleet said when the newest page was last asked for.
    sign: Option<Sign>,
    /// Since when readings fail, on the clock that only runs forward, and whether something came each time.
    failing: Option<(Millis, bool)>,
    refused: bool,
    /// When it was last asked for only because of its [works](Self::works), on the clock that only runs forward.
    asked_for_works: Option<Millis>,
    /// The ids of the works that have a card. The `Arc` is replaced only when these ids change, so a caller can compare the pointer.
    works: Arc<BTreeSet<String>>,
}

impl History {
    fn turn_paused(&self) -> Option<(&ComputerKey, FonsoPaused)> {
        if self.has_moved || self.from != self.read_from {
            None
        } else {
            self.read_from.as_ref().zip(self.details.turn_paused())
        }
    }

    fn new(number: u64, fonso: FonsoId, from: Option<ComputerKey>) -> Self {
        Self {
            number,
            details: Details::new(fonso),
            from,
            read_from: None,
            out: BTreeMap::new(),
            read: None,
            has_moved: false,
            sign: None,
            failing: None,
            refused: false,
            asked_for_works: None,
            works: Arc::default(),
        }
    }

    fn look_at_the_works(&mut self) {
        let works = self.details.works().map(|key| key.id.to_string());
        let works: BTreeSet<String> = works.collect();
        if works != *self.works {
            self.works = Arc::new(works);
        }
    }

    fn ask(&mut self, request: Request, is_newest: bool, now: Now) -> Option<HistoryAsk> {
        let computer = self.from.clone()?;
        self.out.insert(request.id, now);
        Some(HistoryAsk {
            computer,
            asked: HistoryAsked {
                history: self.number,
                id: request.id,
                is_newest,
            },
            operation: request.operation,
            params: request.params,
        })
    }

    /// The Fonso is on this computer now. What another one was asked doesn't count any more.
    fn is_on(&mut self, computer: &ComputerKey) {
        if self.from.as_ref() == Some(computer) {
            return;
        }
        if self.from.replace(computer.clone()).is_some() {
            self.details.moved();
            self.out.clear();
            self.has_moved = true;
            self.failing = None;
            self.refused = false;
            self.sign = None;
            self.asked_for_works = None;
        }
    }

    fn fails(&mut self, cant_be_read: bool, now: Now) {
        let since = self.failing.map_or(now.steady, |(since, _)| since);
        self.failing = Some((since, cant_be_read));
    }

    /// Until when it counts as being so now, on the clock that only runs forward.
    fn fresh_until(&self) -> Option<Millis> {
        let read = self.read.filter(|_| !self.has_moved)?;
        Some(read.steady.saturating_add(FRESH_FOR))
    }
}

/// The histories that were shown last, the last one at the end.
#[derive(Default)]
pub(crate) struct Histories {
    all: Vec<History>,
    last_number: u64,
    /// What each computer has shown to take in this session.
    habits: HashMap<ComputerKey, Habits>,
}

impl Histories {
    pub(crate) fn turn_paused(&self, fonso: &FonsoId) -> Option<(&ComputerKey, FonsoPaused)> {
        self.all
            .iter()
            .find(|it| it.details.fonso() == fonso)?
            .turn_paused()
    }

    pub(crate) fn still_reads_from(&self, fonso: &FonsoId, computer: &ComputerKey) -> bool {
        self.all.iter().any(|history| {
            history.details.fonso() == fonso
                && !history.has_moved
                && history.from.as_ref() == Some(computer)
        })
    }

    pub(crate) fn read_from(&self, fonso: &FonsoId) -> Option<&ComputerKey> {
        self.all
            .iter()
            .find(|it| it.details.fonso() == fonso)?
            .read_from
            .as_ref()
    }

    fn find(&mut self, fonso: &FonsoId) -> Option<&mut History> {
        let mut all = self.all.iter_mut();
        all.find(|history| history.details.fonso() == fonso)
    }

    /// The page of this Fonso is shown from now on.
    pub(crate) fn show(&mut self, fonso: &FonsoId, holder: Option<&ComputerKey>) {
        self.takes_up(fonso, holder);
        // The page says after ten seconds of failing that nothing comes. They begin when the person opens it, and not with a reading that
        // failed while nobody looked.
        if let Some(history) = self.find(fonso) {
            history.failing = None;
        }
    }

    /// The history of this Fonso is the one that was needed last.
    fn takes_up(&mut self, fonso: &FonsoId, holder: Option<&ComputerKey>) {
        let place = (self.all.iter()).position(|its| its.details.fonso() == fonso);
        let mut history = match place {
            Some(place) => self.all.remove(place),
            None => {
                self.last_number += 1;
                History::new(self.last_number, fonso.clone(), None)
            }
        };
        if let Some(holder) = holder {
            history.is_on(holder);
        }
        self.all.push(history);
        if self.all.len() > KEPT {
            self.all.remove(0);
        }
    }

    /// Notes which computer has the shown Fonso now. Says whether its history is another one because of that.
    pub(crate) fn set_holder(&mut self, fonso: &FonsoId, holder: Option<&ComputerKey>) -> bool {
        let Some((history, holder)) = self.find(fonso).zip(holder) else {
            return false;
        };
        let moves = history.from.as_ref() != Some(holder);
        history.is_on(holder);
        moves
    }

    /// Forgets what this computer said, because it isn't paired any more.
    pub(crate) fn forget_computer(&mut self, computer: &ComputerKey) {
        self.habits.remove(computer);
        for history in &mut self.all {
            if history.from.as_ref() == Some(computer) {
                let fonso = history.details.fonso().clone();
                self.last_number += 1;
                *history = History::new(self.last_number, fonso, None);
            }
        }
    }

    /// The session with this computer is over. The next one may be with another version of it.
    pub(crate) fn session_is_over(&mut self, computer: &ComputerKey) {
        self.habits.remove(computer);
    }

    /// The question for the newest page. `None` while one is on its way that will do.
    pub(crate) fn newest(
        &mut self,
        fonso: &FonsoId,
        computer: &ComputerKey,
        fonsos: &[FonsoRow<Facts>],
        now: Now,
    ) -> Option<HistoryAsk> {
        let habits = self.habits.entry(computer.clone()).or_default().clone();
        let history = self.find(fonso)?;
        history.is_on(computer);
        history.sign = Some(Sign::of(fonsos, fonso));
        let request = history.details.newest(&habits)?;
        history.ask(request, true, now)
    }

    /// The ids of the works that the page of this Fonso could show a card of.
    pub(crate) fn works(&self, fonso: &FonsoId) -> Option<&Arc<BTreeSet<String>>> {
        let mut all = self.all.iter();
        Some(&all.find(|its| its.details.fonso() == fonso)?.works)
    }

    /// The question for the newest page, because somebody has to know these ids who doesn't show it. `None` as long as what was asked or read
    /// last will do.
    pub(crate) fn for_the_works(
        &mut self,
        fonso: &FonsoId,
        computer: &ComputerKey,
        fonsos: &[FonsoRow<Facts>],
        now: Now,
    ) -> Option<HistoryAsk> {
        self.takes_up(fonso, Some(computer));
        let history = self.find(fonso)?;
        let read = history.read.filter(|_| !history.has_moved);
        let read = read.map(|read| read.steady);
        let last = read.max(history.asked_for_works);
        if last.is_some_and(|last| now.steady < last.saturating_add(WILL_DO_FOR)) {
            return None;
        }
        history.asked_for_works = Some(now.steady);
        self.newest(fonso, computer, fonsos, now)
    }

    /// Whether the row of the fleet says something else than when the newest page was last asked for.
    pub(crate) fn is_outdated(&self, fonso: &FonsoId, fonsos: &[FonsoRow<Facts>]) -> bool {
        let history = (self.all.iter()).find(|its| its.details.fonso() == fonso);
        let sign = history.and_then(|history| history.sign);
        sign.is_some_and(|sign| sign != Sign::of(fonsos, fonso))
    }

    /// Takes in what has come of a question. The second part is what has to be asked beside it.
    pub(crate) fn hears(
        &mut self,
        computer: &ComputerKey,
        asked: HistoryAsked,
        news: HistoryNews,
        shown: Option<&FonsoId>,
        now: Now,
    ) -> (HistorySaid, Option<HistoryAsk>) {
        let is_it = |its: &&mut History| its.number == asked.history;
        let history = self.all.iter_mut().find(is_it);
        let Some(history) = history.filter(|its| its.from.as_ref() == Some(computer)) else {
            return (HistorySaid::Taken, None);
        };
        let Some(at) = history.out.remove(&asked.id) else {
            return (HistorySaid::Taken, None);
        };
        let habits = self.habits.entry(computer.clone()).or_default();
        let said = match news {
            HistoryNews::Answer(body) => match history.details.answered(asked.id, &body, habits) {
                Ok(_) => {
                    history.look_at_the_works();
                    if asked.is_newest {
                        let is_newer = history.read.is_none_or(|read| read.steady <= at.steady);
                        if is_newer || history.has_moved {
                            history.read = Some(at);
                            history.read_from = Some(computer.clone());
                        }
                        history.has_moved = false;
                        history.failing = None;
                        history.refused = false;
                    }
                    if shown != Some(history.details.fonso()) {
                        return (HistorySaid::Taken, None);
                    }
                    let check = history.details.next_check();
                    let check = check.and_then(|check| history.ask(check, false, now));
                    return (HistorySaid::Taken, check);
                }
                Err(why) => {
                    if asked.is_newest {
                        history.fails(true, now);
                    }
                    HistorySaid::Unreadable(why.reason().to_owned())
                }
            },
            HistoryNews::NotUnderstood => {
                match history.details.refused(asked.id, NOT_UNDERSTOOD, habits) {
                    Next::Ask(request) => {
                        // The computer has refused the cursor for older rows, so the newest page is read once more.
                        let is_newest = asked.is_newest || !request.params.contains("Cursor\"");
                        let ask = history.ask(request, is_newest, now);
                        ask.map_or(HistorySaid::Nothing, HistorySaid::AskThis)
                    }
                    Next::Nothing => HistorySaid::Taken,
                    Next::NotRead => {
                        if asked.is_newest {
                            history.fails(false, now);
                        }
                        HistorySaid::Nothing
                    }
                }
            }
            // These two would be the same for the same question.
            HistoryNews::TooLarge | HistoryNews::NotOffered => {
                let is_too_large = matches!(news, HistoryNews::TooLarge);
                history.details.is_over(asked.id);
                match asked.is_newest {
                    true if is_too_large => history.fails(true, now),
                    true => history.refused = true,
                    false => {}
                }
                HistorySaid::Nothing
            }
            HistoryNews::Failed | HistoryNews::GaveUp => {
                history.details.gave_up(asked.id);
                if asked.is_newest && matches!(news, HistoryNews::Failed) {
                    history.fails(false, now);
                }
                HistorySaid::Nothing
            }
        };
        (said, None)
    }

    /// Does what the person wants. Gives what has to be asked for it.
    fn does(&mut self, fonso: &FonsoId, what: Wanted<'_>, now: Now) -> Option<HistoryAsk> {
        let from = self.find(fonso)?.from.clone()?;
        let habits = self.habits.entry(from).or_default().clone();
        let history = self.find(fonso)?;
        let details = &mut history.details;
        let (request, is_newest) = match what {
            Wanted::Older(tab) => (details.older(tab, &habits)?, false),
            Wanted::Kind(kind) => (details.choose(kind, &habits)?, true),
            Wanted::Request(key) => (details.whole_request(key)?, false),
        };
        history.look_at_the_works();
        history.ask(request, is_newest, now)
    }
}

enum Wanted<'a> {
    Older(Tab),
    Kind(Option<WorkKind>),
    Request(&'a WorkKey),
}

/// The page that is shown, with what the screen has of it.
pub(crate) struct DetailsPage {
    pub fonso: FonsoId,
    work: Page<WorkLine, DetailsFacts>,
    open: Page<NeedsRow, ()>,
    closed: Page<ClosedLine, ()>,
    open_questions: BTreeSet<QuestionId>,
    timeline: Page<EventLine, ()>,
    /// The work whose card is open.
    card: Option<WorkKey>,
    /// The id of the work whose card is to be opened as soon as it's there.
    awaited: Option<String>,
    /// The lists have to be made anew.
    pub is_stale: bool,
    /// What came with them.
    beside: (WorkFacts, ListFacts, ListFacts),
    shells_offered: Option<bool>,
    cause_place: Option<(Language, ComputerKey, Arc<ComputerName>)>,
    pub(crate) cause_options: CauseOptions,
    look_again_at: Option<Millis>,
}

/// Facts about the answering computer that the history lists do not have.
#[derive(Default, PartialEq, Eq)]
pub(crate) struct CauseOptions {
    pub computer: Option<ComputerKey>,
    pub app_version: Arc<str>,
    pub clock_ahead: Option<Millis>,
    pub may_install: bool,
}

impl Names for Phone<'_> {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        match of {
            Of::Fonso => self
                .fonsos
                .iter()
                .find(|row| row.fonso.as_str() == id)?
                .name
                .who
                .name
                .as_deref(),
            Of::Project => self.fonsos.iter().find_map(|row| {
                let who = &row.name.who;
                let run = row.run.as_ref().map(|run| &run.carry);
                (who.project_id.as_deref() == Some(id))
                    .then_some(who.project.as_deref())
                    .flatten()
                    .or_else(|| {
                        let run = run?;
                        (run.project_id.as_deref() == Some(id))
                            .then_some(run.project.as_deref())
                            .flatten()
                    })
            }),
            Of::Computer => self
                .computers
                .0
                .iter()
                .find(|one| one.key.as_str() == id || one.place_id == Some(id))
                .map(|one| one.name.name.as_ref()),
            _ => None,
        }
        .map(str::to_owned)
    }
}

impl DetailsPage {
    pub(crate) fn new(fonso: FonsoId) -> Self {
        Self {
            fonso,
            work: Page::new(DetailsFacts::default()),
            open: Page::new(()),
            closed: Page::new(()),
            open_questions: BTreeSet::new(),
            timeline: Page::new(()),
            card: None,
            awaited: None,
            is_stale: true,
            beside: Default::default(),
            shells_offered: None,
            cause_place: None,
            cause_options: CauseOptions::default(),
            look_again_at: None,
        }
    }

    pub(crate) fn set_shells_offered(&mut self, offered: Option<bool>) -> bool {
        if self.shells_offered == offered {
            return false;
        }
        self.shells_offered = offered;
        self.work
            .change_facts(|facts| facts.shells_offered = offered);
        true
    }

    pub(crate) fn open_work(&self) -> Option<&Card> {
        self.work.facts().card.as_deref()
    }

    /// Does what the person wants on the page. Gives what has to be asked for it.
    pub(crate) fn on(
        &mut self,
        what: OnDetails,
        histories: &mut Histories,
        now: Now,
    ) -> Option<HistoryAsk> {
        self.is_stale = true;
        let what = match &what {
            OnDetails::ReadAnew => return None,
            OnDetails::Older(tab) => Wanted::Older(*tab),
            OnDetails::Choose(kind) => Wanted::Kind(kind.clone()),
            OnDetails::Work(id) => {
                self.awaited = Some(id.clone());
                return self.opens_the_awaited(histories, now);
            }
            OnDetails::Card(card) => {
                self.awaited = None;
                self.card.clone_from(card);
                Wanted::Request(card.as_ref()?)
            }
        };
        histories.does(&self.fonso, what, now)
    }

    /// Opens the card that somebody waits for, if its work is there now. Gives what has to be asked for it.
    pub(crate) fn opens_the_awaited(
        &mut self,
        histories: &mut Histories,
        now: Now,
    ) -> Option<HistoryAsk> {
        let id = self.awaited.as_deref()?;
        let key = {
            let mut works = histories.find(&self.fonso)?.details.works();
            works.find(|key| *key.id == *id)?.clone()
        };
        self.awaited = None;
        self.card = Some(key.clone());
        histories.does(&self.fonso, Wanted::Request(&key), now)
    }

    /// Whether something on the page is due although nothing has happened.
    pub(crate) fn is_due(&self, now: Now) -> bool {
        self.look_again_at.is_some_and(|at| at <= now.steady)
    }

    /// When that is the case next, on the clock that only runs forward.
    pub(crate) fn due_at(&self) -> Option<Millis> {
        self.look_again_at
    }

    /// Sets the page as it is now.
    pub(crate) fn make(
        &mut self,
        phone: &Phone<'_>,
        histories: &mut Histories,
        language: Language,
        now: Now,
    ) {
        let is_its_own =
            |need: &&NeedsRow| (need.fonso.as_ref()).is_some_and(|asker| asker.fonso == self.fonso);
        let open: Vec<_> = phone.bell.iter().filter(is_its_own).cloned().collect();
        let open_questions = open
            .iter()
            .filter_map(|row| match &row.key {
                NeedsKey::Question(id) if !row.ended => Some(id.clone()),
                _ => None,
            })
            .collect();
        let open_changed = self.open_questions != open_questions;
        self.open_questions = open_questions;
        self.open.set(open, ());

        let Some(history) = histories.find(&self.fonso) else {
            return;
        };
        // After a move the old reading still stands, but it must not offer to change the new computer.
        let computer = history
            .read_from
            .as_ref()
            .and_then(|key| phone.computers.find(key));
        let cause_place = computer.map(|one| (language, one.key.clone(), one.name.clone()));
        let cause_place_changed = self.cause_place != cause_place;
        self.cause_place = cause_place;
        let fonso = self.fonso.clone();
        let options = &self.cause_options;
        let options_match = computer.is_some_and(|one| Some(one.key) == options.computer.as_ref());
        let version = options.app_version.clone();
        let view = computer.map(|one| View {
            module: phone_wire::services::PREFRONTAL,
            computer: &one.name.name,
            computer_id: Some(one.key.as_str()),
            clock_ahead: if options_match {
                options.clock_ahead
            } else {
                None
            },
            app_version: &version,
            language,
            names: phone,
            fonso: Some(fonso.as_str()),
            may_unlock: false,
            may_install: options_match && options.may_install && !history.has_moved,
            changes: false,
            same_again: false,
        });
        if mem::take(&mut self.is_stale) || cause_place_changed {
            self.make_lists(&history.details, view.as_ref(), now.real);
        } else if open_changed {
            self.beside.1 = self.make_closed(&history.details);
        }
        let row = phone.fonsos.iter().find(|row| row.fonso == self.fonso);
        let holder = row.and_then(|row| match &row.location {
            Location::On(computer) => phone.computers.find(computer),
            _ => None,
        });
        let answers = holder.is_some_and(|holder| holder.reach == Reach::Answering);
        let is_silent = holder.is_some_and(|holder| {
            matches!(
                holder.reach,
                Reach::Silent { .. } | Reach::Refused { .. } | Reach::NotPaired { .. }
            )
        });
        let fresh_until = (history.fresh_until()).filter(|until| answers && *until > now.steady);
        let fails_at =
            (history.failing).map(|(since, cant_be_read)| (since + FAILS_FOR, cant_be_read));
        let trouble = match fails_at {
            _ if history.refused => Some(BoardTrouble::NotOffered),
            Some((at, true)) if at <= now.steady => Some(BoardTrouble::CantBeRead),
            Some((at, false)) if at <= now.steady => Some(BoardTrouble::Fails),
            _ => None,
        };
        let fails_at = fails_at.map(|(at, _)| at).filter(|at| *at > now.steady);
        let detail_pause = history.turn_paused().and_then(|(computer, pause)| {
            (holder.map(|holder| holder.key) == Some(computer)).then_some(pause)
        });
        let row = row.map(|row| {
            home::home_row(
                row,
                &phone.computers,
                phone.faces,
                phone.unsent,
                phone.seen_failures,
                (now.real, language),
                detail_pause,
            )
        });
        self.look_again_at = fresh_until
            .into_iter()
            .chain(fails_at)
            .chain(home::detail_pause_wake(row.as_ref(), detail_pause, now))
            .min();
        let (work, closed, timeline) = self.beside.clone();
        let card = self
            .card
            .as_ref()
            .and_then(|key| history.details.card_in(key, view.as_ref()));
        self.work.set_facts(DetailsFacts {
            row,
            work,
            closed,
            timeline,
            shells_offered: self.shells_offered,
            as_of: (history.read)
                .filter(|_| fresh_until.is_none())
                .map(|read| read.real),
            silent: holder.filter(|_| is_silent).map(|its| its.name.clone()),
            trouble,
            card: card.map(Box::new),
        });
    }

    fn make_lists(&mut self, details: &Details, view: Option<&View<'_>>, real: Millis) {
        let work = details.work_in(view, real);
        let line = |part| move |row| WorkLine { part, row };
        let lines = (work.running.into_iter().map(line(WorkPart::Running)))
            .chain(work.waiting.into_iter().map(line(WorkPart::Waiting)))
            .chain(work.paused.into_iter().map(line(WorkPart::Paused)))
            .chain(work.others.into_iter().map(line(WorkPart::Other)));
        self.work.set_rows(lines.collect());
        let of_asks = self.make_closed(details);
        let timeline = details.timeline();
        self.timeline
            .set_rows(timeline.events.into_iter().map(EventLine).collect());
        let of_work = WorkFacts {
            list: ListFacts {
                first: work.first,
                older: work.older,
                unreadable: work.unreadable,
            },
            kinds: work.kinds,
            chosen: work.chosen,
            active: work.active,
            running_count: work.running_count,
            paused_count: work.paused_count,
            waiting_count: work.waiting_count,
        };
        let of_events = ListFacts {
            first: timeline.first,
            older: timeline.older,
            unreadable: timeline.unreadable,
        };
        self.beside = (of_work, of_asks, of_events);
    }

    fn make_closed(&mut self, details: &Details) -> ListFacts {
        let closed = details.asks_excluding_open(&self.open_questions);
        self.closed
            .set_rows(closed.closed.into_iter().map(ClosedLine).collect());
        ListFacts {
            first: closed.first,
            older: closed.older,
            unreadable: closed.unreadable,
        }
    }

    pub(crate) fn has_news(&self) -> bool {
        self.work.has_news()
            || self.open.has_news()
            || self.closed.has_news()
            || self.timeline.has_news()
    }

    /// All lists and the facts go together, so they have one revision.
    pub(crate) fn take(&mut self, revision: u64) -> DetailsNews {
        let (work, facts) = self.work.take_as(revision);
        let (open, ()) = self.open.take_as(revision);
        let (closed, ()) = self.closed.take_as(revision);
        let (timeline, ()) = self.timeline.take_as(revision);
        DetailsNews {
            work,
            open,
            closed,
            timeline,
            facts,
        }
    }

    pub(crate) fn start_over(&mut self) {
        self.work.start_over();
        self.open.start_over();
        self.closed.start_over();
        self.timeline.start_over();
    }

    pub(crate) fn needs(&self) -> &Page<NeedsRow, ()> {
        &self.open
    }

    /// See [`Views::compared`](crate::Views::compared).
    pub(crate) fn compared(&self) -> u64 {
        self.work.compared()
            + self.open.compared()
            + self.closed.compared()
            + self.timeline.compared()
    }
}
