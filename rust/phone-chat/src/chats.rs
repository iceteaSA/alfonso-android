//! The chats that are open: the one that is shown, and the one that was shown before it.
//!
//! Three shared parts do the work, and here they are joined. `Chats` holds the lists, asks for what is missing and knows which
//! chats have a watch. `Screens` says what each page draws of its list. The carrier brings the questions out and the answers
//! back. What is left for this module is the app's: which page shows which chat, what is kept on the disk and when, what the
//! outbox hears, and what a page says when nothing comes.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use alfonso_chat::clock::Zone;
use alfonso_chat::list::chats::{Chats as Lists, Room, Step as Did};
use alfonso_chat::list::follow::{self, Failure, Follow, Found, Limits, Screen, Target};
use alfonso_chat::list::making::About;
use alfonso_chat::list::now::Now as Stands;
use alfonso_chat::list::screens::{Beside, Heard, Part, Passed, Reading, Screens};
use alfonso_chat::list::shared::{Entry, Held, Kind, State, View as Entries};
use alfonso_chat::list::shown::{Place as Spot, Unsent};
use alfonso_chat::list::thing::{Outside, SentHere, Setting, can_retry_refusal};
use alfonso_chat::list::wire;
use alfonso_chat::list::words::{is_forbidden, is_gone, trouble};
use alfonso_chat::rows::ending::run_ending_saved;
use alfonso_chat::rows::items::{Item, Party};
use alfonso_chat::transcript::{
    FallbackRound, Key as ChatKey, Naming, NextModel, NoFacts, computer_label, moving_words,
};
use chat_outbox::MessageId;
use phone_causes::outbox::Words as OutboxWords;
use serde_json::Value;

use crate::behind::Behind;
use crate::cards::{Drawing, News};
use crate::carrier::{Came, Carrier};
use crate::events::{
    Address, Aim, ComputerId, Event, Goal, Kept, Level, Life, Millis, Now, Number, OfAWork, Order,
    Output, OwnMessage, PageId, RefusedElsewhere, Shown, ToColor, Unknown,
};
use crate::facts::{Edge, Facts, Looking, Shows, Stops};
use crate::known::Known;
use crate::open::{Ready, Recipe};
use crate::own;
use crate::page::{Batch, Draft, LeftAs, Page, Sheet, shows};
use crate::rows::{AllOf, Fetched, Key, RowCopy, Work, entry_of, is_cut};
use crate::search::Search;
use crate::step::{Around as AroundAStep, Copied, Source, Step, StepLines, TextId};
use crate::turn::{Computer, LONG, SECOND, Turn};
use crate::{Why, held_for_restore};

/// A program that was just started again is back in a few seconds. So an open chat says only after this time that nothing comes from its
/// program. The apps for computers wait as long.
const PROGRAM_IS_OFF_AFTER: Millis = 10 * SECOND;

/// What a phone has room for: the chat that is shown, and the one that was shown before it.
const ROOM: Room = Room {
    watched: 2,
    held: 2,
    chat: Limits {
        read: 30,
        ahead: 30,
        held: 1_000,
    },
};

/// So much of a chat is kept on the disk, the newest part first.
const KEPT_BYTES: usize = 512 * 1024;

/// While a chat brings something new all the time, it's kept once in so long.
const KEPT_EVERY: Millis = 30 * SECOND;

/// A page opens where the person left it, if that is less than this ago. After that everybody expects the newest message.
const PLACE_STAYS: Millis = 60 * 60 * SECOND;

/// So many pages are remembered with the place where they were left.
const PLACES: usize = 50;

/// What the network brings appears on the page at most once in so long.
///
/// A fast model writes more than thirty words in a second, and each step lets the screen lay out the same paragraph again. Whoever
/// has measured it on the slowest phone that counts decides this number anew.
const STEP: Millis = 33;

/// The same while something lies over the page. The page of a step takes from the rows how its call stands, and draws itself so
/// often.
const COVERED_STEP: Millis = 250;

/// What a part of a chat needs for one event, beside itself. A function can't lend it, because the pages are lent at the same
/// time.
macro_rules! turn {
    ($chats:ident, $now:ident, $out:ident) => {
        Turn {
            now: $now,
            computers: &mut $chats.computers,
            last_number: &mut $chats.last_number,
            out: $out,
        }
    };
}

/// All open chats. See the crate's own page for how it's used.
pub struct Chats {
    zone: Zone,
    language: sentences::Language,
    outbox_words: OutboxWords,
    lists: Lists,
    screens: Screens,
    /// The shown one is the last, if there is one.
    pages: Vec<Page>,
    shown: Option<PageId>,
    left: HashMap<PageId, LeftAs>,
    /// What the person has opened over the shown chat.
    behind: Behind,
    is_in_front: bool,
    /// Something lies over the shown chat.
    is_covered: bool,
    computers: BTreeMap<ComputerId, Computer>,
    carrier: Carrier,
    known: Known,
    drawing: Drawing,
    /// The Fonsos whose page the app can open.
    fonsos: Arc<BTreeSet<String>>,
    /// The person's messages that the outbox has, by the page of their chat.
    own: HashMap<PageId, Vec<OwnMessage>>,
    /// The ids under which the outbox sends nothing any more.
    settled: BTreeSet<MessageId>,
    /// A retry can finish after the person closed its chat.
    retry_reads: HashMap<Address, BTreeSet<(MessageId, MessageId)>>,
    listed_retries: HashMap<Address, BTreeMap<MessageId, MessageId>>,
    /// Once the outbox has heard the chat's news, draw and ask with the resulting snapshot.
    own_again_at: Option<Millis>,
    asked_outside: HashSet<Unknown>,
    /// The piece of code whose colors are being worked out, and the page that it's for.
    coloring: Option<(PageId, ToColor)>,
    /// Which Fonso is called how, for pages that are opened later.
    called: HashMap<String, Option<String>>,
    last_number: u64,
    last_screen: u64,
    /// When the rules of each chat want to be woken, on the clock that goes on while the phone sleeps.
    wakes: HashMap<ChatKey, follow::Millis>,
    /// How far that clock is ahead of the display's.
    ahead: Millis,
    /// When each chat that has changed is to be kept.
    keep_at: HashMap<ChatKey, Millis>,
    /// The shared rules tell the time by [`Instant`]. This is the one that stands for the beginning of the display's clock, so
    /// what they do depends on nothing but the time that is handed in.
    origin: Instant,
    /// Something has changed, and the pages are to be drawn at this moment.
    draw_at: Option<Millis>,
    drawn: Option<Millis>,
    /// When the shown reply's spending-check line changes on the display clock.
    spend_check_at: Option<Millis>,
    /// What the person calls the sign-in at whose limit the shown chat is paused, as far as somebody has told it.
    sign_in: Option<NamedSignIn>,
}

/// A saved key or account on a computer, and what the person calls it.
#[derive(Debug, PartialEq, Eq)]
struct NamedSignIn {
    computer: ComputerId,
    id: String,
    name: Arc<str>,
}

/// A page that the person opens.
struct Opening {
    page: PageId,
    work: Option<OfAWork>,
    at: Option<Address>,
    level: Level,
    aim: Aim,
}

/// What the shared rules want to know of a page beside its list.
struct Around<'a> {
    setting: Setting,
    known: &'a Known,
    mine: &'a own::Mine,
    /// Only one of the computer that has this chat.
    sign_in: Option<&'a NamedSignIn>,
}

/// What the shared rules have to know of a page to word the things on it.
fn setting_of(
    page: &Page,
    sheet: &Sheet,
    known: &Known,
    lists: &Lists,
    computers: &BTreeMap<ComputerId, Computer>,
    (zone, language): (Zone, sentences::Language),
    now: Now,
) -> Setting {
    let speaker = known.speaker(&page.id).to_owned();
    let is_of_a_fonso = page.work.is_none();
    Setting {
        addressee: Party::Alfonso {
            name: speaker.clone(),
            // The page of a transcript has an id that means nothing to anybody else.
            id: is_of_a_fonso.then(|| page.id.to_string()),
        },
        // The phone has no quick sessions, whose chats belong to nobody.
        whose: alfonso_chat::transcript::Whose::Fonso,
        waits_for: speaker.clone(),
        // This is about the messages of other devices. Those of this phone say what its outbox says.
        takes_back: is_of_a_fonso,
        // Android draws its own take-back actions from the outbox and the chat's current offer.
        withdraws_waiting: false,
        retries_unsent: page.at.as_ref().is_some_and(|at| key_of(at) == sheet.key)
            && retry_model(lists, computers, page).is_some(),
        speaker,
        ask_to: known.ask_to(page.work.as_ref()),
        // A question that a worker has asked its Fonso can't be answered by the person.
        ask_cards: is_of_a_fonso,
        call_cards: true,
        names_commands: true,
        prompts: false,
        chat: Some(sheet.key.clone()),
        zone,
        language,
        now: now.real,
    }
}

/// What the Fonso does, for the line at the chat's end: its newest call, or that it thinks.
fn line_at_the_end(stands: &Stands, beside: &Around<'_>) -> String {
    let setting = &beside.setting;
    stands.doing(setting, beside).unwrap_or_else(|| {
        let facts = stands.call_facts(&NoFacts);
        moving_words(stands.newest_step(), &facts, setting.language)
    })
}

impl Beside for Around<'_> {
    fn setting(&self) -> &Setting {
        &self.setting
    }

    fn outside(&self) -> &dyn Outside {
        self
    }

    fn unsent(&self) -> &[Unsent] {
        &self.mine.unsent
    }

    fn ending(&self, now: &Stands) -> Option<Arc<Item>> {
        let run = now.ending_run()?;
        let language = self.setting.language;
        let computer = computer_label(None, true, language);
        let saved = |id: &str| {
            let its = self.sign_in.filter(|its| its.id == id);
            its.map(|its| its.name.to_string())
        };
        let line = run_ending_saved(
            run,
            self.setting.now,
            self.setting.zone,
            &computer,
            Naming::default(),
            &saved,
            language,
        )?;
        Some(Arc::new(Item::Line(line)))
    }
}

impl Outside for Around<'_> {
    fn name(&self, agent: &str) -> Option<String> {
        self.known.name(agent)
    }

    fn standing(&self, ask: &str) -> alfonso_chat::ask_calls::Standing {
        self.known.standing(ask)
    }

    fn over(&self, ask: &str) {
        self.known.over(ask);
    }

    fn mark(&self, message: &str) -> Option<&alfonso_chat::context::MessageState> {
        self.known.mark(message)
    }

    fn summary(&self, pin: &str) -> Option<&Value> {
        self.known.summary(pin)
    }

    fn sent(&self, message: &str) -> Option<SentHere> {
        self.mine.sent_here(message)
    }
}

fn steady(now: Now) -> follow::Millis {
    u64::try_from(now.steady).unwrap_or_default()
}

fn key_of(at: &Address) -> ChatKey {
    (at.harness.clone(), at.session.clone())
}

fn target(goal: &Goal) -> Target {
    match goal {
        Goal::Message { message: id } => Target::Message(id.clone()),
        Goal::Call { key } => Target::Call(key.clone()),
    }
}

fn spot(part: &Part) -> Spot<'_> {
    match part {
        Part::End => Spot::End,
        Part::Around(id) => Spot::Around(id),
    }
}

impl Chats {
    /// No chat is open yet. Times are written in the time zone `zone`.
    pub fn new(zone: Zone, language: sentences::Language) -> Self {
        let mut lists = Lists::new(ROOM);
        // Each chat has a computer of its own, so each is told by itself when there's a way to that one.
        lists.connection(false, 0);
        Self {
            zone,
            language: chat_language(language),
            outbox_words: OutboxWords {
                language,
                ..OutboxWords::default()
            },
            lists,
            screens: Screens::default(),
            pages: Vec::new(),
            shown: None,
            left: HashMap::new(),
            behind: Behind::default(),
            is_in_front: true,
            is_covered: false,
            computers: BTreeMap::new(),
            carrier: Carrier::default(),
            known: Known::default(),
            drawing: Drawing::default(),
            fonsos: Arc::default(),
            own: HashMap::new(),
            settled: BTreeSet::new(),
            retry_reads: HashMap::new(),
            listed_retries: HashMap::new(),
            own_again_at: None,
            asked_outside: HashSet::new(),
            coloring: None,
            called: HashMap::new(),
            last_number: 0,
            last_screen: 0,
            wakes: HashMap::new(),
            ahead: 0,
            keep_at: HashMap::new(),
            origin: Instant::now(),
            draw_at: None,
            drawn: None,
            spend_check_at: None,
            sign_in: None,
        }
    }

    /// Takes in what has happened, and says what to do about it.
    pub fn handle(&mut self, event: Event, now: Now) -> Output {
        self.ahead = now.steady - now.display;
        let mut out = Output::default();
        self.take(event, now, &mut out);
        self.after(now, &mut out);
        out
    }

    fn take(&mut self, event: Event, now: Now, out: &mut Output) {
        // Whatever the person does shows at once. What the network brings keeps to the pace of the page.
        let is_quick = !matches!(
            event,
            Event::Answer { .. }
                | Event::TooSlow { .. }
                | Event::DidNotRun { .. }
                | Event::WatchStands { .. }
                | Event::Notice { .. }
                | Event::WatchEnded { .. }
                | Event::Tick
        );
        match event {
            Event::Language(language) => self.use_language(chat_language(language), now),
            Event::Open {
                page,
                at,
                level,
                aim,
            } => {
                let opening = Opening {
                    page,
                    work: None,
                    at,
                    level,
                    aim,
                };
                self.open(opening, now, out);
            }
            Event::OpenWork {
                page,
                work,
                at,
                level,
                aim,
            } => {
                let opening = Opening {
                    page,
                    work: Some(work),
                    at: Some(at),
                    level,
                    aim,
                };
                self.open(opening, now, out);
            }
            Event::Covered(is_covered) => self.is_covered = is_covered,
            Event::Left => {
                self.is_covered = false;
                self.behind.close(&mut turn!(self, now, out));
                if let Some(page) = self.shown.take() {
                    self.leave(&page, now, out);
                }
            }
            Event::Loaded { number, ready } => self.loaded(number, ready, now, out),
            Event::Moved { page, at } => self.place(&page, at, now, out),
            Event::Session { computer, session } => {
                let known = self.computers.entry(computer).or_default();
                if known.session != session {
                    self.session(computer, session, now, out);
                }
            }
            Event::ComputerName { computer, name } => {
                self.computers.entry(computer).or_default().name = name;
            }
            Event::Answers { computer, answers } => {
                self.computers.entry(computer).or_default().answers = answers;
            }
            Event::RefusesPhone { computer, refuses } => {
                self.computers.entry(computer).or_default().refuses_phone = refuses;
            }
            Event::Answer { number, result } => {
                let mut turn = turn!(self, now, out);
                let result = match self.carrier.answer(number, result, &mut turn) {
                    Ok(came) => return self.came(came, now, out),
                    Err(result) => result.map_err(for_what_stands_beside),
                };
                if self.behind.answer(number, &result, &mut turn) {
                    return;
                }
                if let Some(news) = self.drawing.answer(number, &result, &mut turn) {
                    return self.takes_cards(news);
                }
                if let Some(others) = (self.known.questions).answer(number, &result, &mut turn) {
                    return self.questions_stand_otherwise(&others, now);
                }
                for page in &mut self.pages {
                    if page.mine.answer(number, &result, &mut turn) {
                        return self.draw_soon(now);
                    }
                }
            }
            Event::TooSlow { number } => {
                let mut turn = turn!(self, now, out);
                if self.behind.too_slow(number, &mut turn) {
                    return;
                }
                if let Some(news) = self.drawing.too_slow(number, &mut turn) {
                    return self.takes_cards(news);
                }
                if let Some(others) = self.known.questions.too_slow(number, &mut turn) {
                    return self.questions_stand_otherwise(&others, now);
                }
                for page in &mut self.pages {
                    if page.mine.too_slow(number, &mut turn) {
                        return;
                    }
                }
                if let Some(came) = self.carrier.too_slow(number, &mut turn) {
                    self.came(came, now, out);
                }
            }
            Event::DidNotRun { number } => {
                let mut turn = turn!(self, now, out);
                let mut pages = self.pages.iter_mut();
                if !pages.any(|page| page.mine.did_not_run(number, &mut turn)) {
                    // For whoever only reads, that's the same as a way that was lost.
                    let result = Err(crate::Failure::RouteDead);
                    self.take(Event::Answer { number, result }, now, out);
                }
            }
            Event::WatchStands { number } => {
                self.carrier.stands(number, &mut turn!(self, now, out));
            }
            Event::Notice { number, body } => {
                let mut turn = turn!(self, now, out);
                if self.behind.notice(number, &body, &mut turn) {
                    return;
                }
                if let Some(came) = self.carrier.notice(number, body, &mut turn) {
                    self.came(came, now, out);
                }
            }
            Event::WatchEnded { number, result } => {
                match self.carrier.watch_ended(number, result) {
                    Ok(came) => {
                        self.is_unsure_of(&came.chat);
                        self.came(came, now, out);
                    }
                    Err(result) => {
                        let result = result.map_err(for_what_stands_beside);
                        let mut turn = turn!(self, now, out);
                        self.behind.watch_ended(number, &result, &mut turn);
                    }
                }
            }
            Event::Shows { page, level } => self.show_detail(&page, level, now, out),
            Event::Folds { page, key, open } => {
                if let Some(page) = self.pages.iter_mut().find(|its| *its.id == *page) {
                    let draft = draft(&self.lists, &self.screens, page.sheet.as_ref());
                    page.fold(key, open, draft, now);
                }
            }
            Event::Sees { page, window } => {
                let screens = &self.screens;
                let Some(page) = self.pages.iter_mut().find(|its| *its.id == *page) else {
                    return;
                };
                let drawn = page.sheet.as_ref().and_then(|it| screens.of(it.screen));
                page.sees(window, drawn);
                // The last report of a page can come after the person has left it. It must not hold its chat on the screen.
                let is_drawn = self.is_in_front && page.is_shown();
                if let Some(sheet) = page.sheet.clone().filter(|_| is_drawn) {
                    let sees = page.in_sight(&sheet);
                    self.screens.sees(sheet.screen, &sees);
                    let did =
                        (self.lists).show(sheet.screen, &sheet.key, sees, || None, steady(now));
                    self.does(did, now, out);
                }
            }
            Event::Own { page, messages } => self.has_own(page, messages, now, out),
            Event::RetryAvailable {
                computer,
                session,
                offered,
            } => {
                if let Some(known) = self.computers.get_mut(&computer)
                    && known.session == Some(session)
                {
                    known.retry_available = offered;
                }
            }
            Event::Files { computer, reader } => {
                self.computers.entry(computer).or_default().files = reader;
            }
            Event::ReadRetry {
                at,
                previous,
                replacement,
            } => {
                if at.computer.is_some() && previous != replacement {
                    self.retry_reads
                        .entry(at)
                        .or_default()
                        .insert((previous, replacement));
                }
            }
            Event::RetryPairs(pending) => {
                let mut next = HashMap::<Address, BTreeMap<MessageId, MessageId>>::new();
                for (chat, id, new) in pending {
                    next.entry(chat).or_default().insert(id, new);
                }
                if self.listed_retries != next {
                    self.listed_retries = next;
                    for page in &mut self.pages {
                        reserve_rows(page, &self.listed_retries);
                    }
                    self.draw_soon(now);
                }
            }
            Event::Settled(ids) => {
                let before = self.settled.len();
                self.settled.extend(ids);
                if self.settled.len() != before {
                    let settled: Vec<_> = self.settled.iter().cloned().collect();
                    for page in &mut self.pages {
                        let held = live_own_list(&self.lists, page);
                        page.mine.settled(&settled, held);
                    }
                }
            }
            Event::LookFor { page, goal, sent } => {
                if let Some(its) = self.page(&page) {
                    its.stops_looking();
                    its.aim = Aim::At { goal, sent };
                    self.looks(&page, now, out);
                }
            }
            Event::ToEnd(page) => self.goes_to_end(&page, now, out),
            Event::TakesBack { page, key } => {
                let Self { pages, lists, .. } = self;
                let page = pages.iter_mut().find(|its| *its.id == *page);
                if let Some(page) = page.filter(|its| its.work.is_none())
                    && let Some(held) = live_own_list(lists, page)
                    && let Some(id) = entry_of(&key, Kind::Person)
                {
                    page.mine.takes_back(id, held, now.steady);
                    self.draw_soon(now);
                }
            }
            Event::Names(names) => {
                let mut new = Vec::new();
                for (fonso, name) in names {
                    if name.is_none() {
                        self.asked_outside.remove(&Unknown::Name(fonso.clone()));
                    }
                    if self.known.is_called(fonso.clone(), name) {
                        new.push(fonso);
                    }
                }
                self.heard(About::Name, &new);
                for page in &mut self.pages {
                    page.is_told_names(&self.known);
                }
                self.behind.is_told_names(&self.known);
            }
            Event::Waiting(waiting) => {
                let mut turn = turn!(self, now, out);
                let others = self.known.questions.wait(waiting, &mut turn);
                self.heard(About::Standing, &others);
            }
            Event::Called(names) => {
                for (name, fonso) in names {
                    if fonso.is_none() {
                        self.asked_outside.remove(&Unknown::Called(name.clone()));
                    }
                    for page in &mut self.pages {
                        page.list.is_called(&name, fonso.clone());
                    }
                    self.called.insert(name, fonso);
                }
            }
            Event::WorksOn { page, repository } => {
                if let Some(page) = self.page(&page) {
                    page.list.works_on(repository);
                }
            }
            Event::Works { page, works } => {
                if let Some(page) = self.page(&page) {
                    page.known_works = works;
                }
            }
            Event::StillAsleep { page, still_asleep } => {
                if let Some(page) = self.page(&page) {
                    page.facts.still_asleep = still_asleep;
                }
            }
            Event::CardsFound(found) => self.drawing.begins(found, &mut turn!(self, now, out)),
            Event::CardsRead(stored) => {
                let news = self.drawing.was_read(stored, &mut turn!(self, now, out));
                self.takes_cards(news);
                return;
            }
            Event::Fonsos(fonsos) => self.fonsos = fonsos.into(),
            Event::Step(act) => {
                let mut turn = turn!(self, now, out);
                let page = shown(&self.pages, self.shown.as_ref());
                if let Some(page) = page
                    && let Some(source) = source(
                        &self.lists,
                        &self.screens,
                        &self.known,
                        page,
                        (now.real, self.zone, self.language),
                    )
                {
                    self.behind.step(act, &page.id, source, &mut turn);
                }
            }
            Event::Search(act) => {
                let page = shown(&self.pages, self.shown.as_ref());
                if let Some(page) = page.filter(|page| page.work.is_none()) {
                    (self.behind).search(act, &page.id, &mut turn!(self, now, out));
                }
            }
            Event::Lost(page) => {
                if let Some(page) = self.page(&page) {
                    page.lost(now.display);
                }
            }
            Event::Front => self.front(now, out),
            Event::Back => self.back(now, out),
            Event::Unpaired(computer) => {
                self.listed_retries
                    .retain(|at, _| at.computer != Some(computer));
                self.retry_reads
                    .retain(|at, _| at.computer != Some(computer));
                let its = self.pages.iter().filter_map(|page| {
                    let at = page.at.as_ref()?;
                    let away = Address {
                        computer: None,
                        ..at.clone()
                    };
                    (at.computer == Some(computer)).then(|| (page.id.clone(), away))
                });
                for (page, away) in its.collect::<Vec<_>>() {
                    self.place(&page, Some(away), now, out);
                }
                // What is open over the chat closes its calls while the computer is still known.
                self.look_behind(now, out);
                (self.drawing).session(computer, false, &mut turn!(self, now, out));
                self.known.questions.session(computer);
                self.computers.remove(&computer);
            }
            Event::Tick => self.tick(now, out),
        }
        if is_quick {
            self.draw_at = Some(now.display);
        }
    }

    /// Everything that follows from an event, whatever it was.
    fn after(&mut self, now: Now, out: &mut Output) {
        let waits = self
            .pages
            .iter()
            .find(|page| page.awaits && page.is_shown());
        if let Some(page) = waits.map(|page| page.id.clone())
            && self.draw_at.is_some()
        {
            self.still_looks(&page, now, out);
        }
        let outbox_has_news = self.hear_own(now, out);
        self.own_again_at = outbox_has_news.then_some(now.display);
        if !outbox_has_news && self.draw_at.is_some_and(|at| now.display >= at) {
            self.draw(now, out);
        }
        // Whether a reply stands still is only known when the page is drawn. Before that, its moment could be over already, and the
        // caller would be woken for it once more.
        self.look_at_the_link(now, out);
        if !outbox_has_news {
            self.look_after_own(now, out);
        }
        self.look_after_cards(now, out);
        self.look_after_questions(now, out);
        self.look_behind(now, out);
        let missing = self.known.take_missing();
        if let Some(page) = &self.shown {
            let names = self.shown_page().map(|page| page.list.names.take_missing());
            let names = names.into_iter().flatten().map(Unknown::Called);
            for unknown in missing.into_iter().chain(names) {
                if self.asked_outside.insert(unknown.clone()) {
                    out.unknown.push((page.clone(), unknown));
                }
            }
            let is_of_a_fonso = self.shown_page().is_some_and(|page| page.work.is_none());
            if self.behind.wants_the_works() && is_of_a_fonso {
                out.unknown.push((page.clone(), Unknown::Works));
            }
        }
        let lists = &self.lists;
        self.wakes.retain(|chat, _| lists.of(chat).is_some());
        self.keep_at.retain(|chat, _| lists.of(chat).is_some());
    }

    /* ----------------------------------------------- the rules of the lists */

    /// Does what the lists want done.
    fn does(&mut self, did: Vec<Did>, now: Now, out: &mut Output) {
        self.screens.answered(&did, now.real);
        let mut found = Vec::new();
        let mut in_vain = Vec::new();
        let mut anew = false;
        for Did { chat, output } in did {
            let mut page = self.pages.iter_mut().find(|page| page.has(&chat));
            let mut turn = turn!(self, now, out);
            for id in output.drop {
                let was_watch = self.carrier.drop(id, &mut turn);
                if let Some(page) = &mut page {
                    // Without a watch the list isn't kept up to date. It says how the chat was until the next watch has opened.
                    page.is_sure &= !was_watch;
                }
                anew |= was_watch;
            }
            let at = page.as_ref().and_then(|page| page.at.as_ref());
            // A page can still draw the chat that its Fonso has left. Only the one that it has now is at that address.
            let at = at.filter(|at| key_of(at) == chat);
            for ask in output.asks {
                let failed = self.carrier.ask(&chat, at, ask, &mut turn);
                in_vain.extend(failed.map(|failed| (chat.clone(), failed)));
            }
            turn.out.log.extend(output.log);
            match output.wake_at {
                Some(at) => _ = self.wakes.insert(chat.clone(), at),
                None => _ = self.wakes.remove(&chat),
            }
            if output.draw {
                if let Some(page) = page {
                    page.revision_of_list += 1;
                    if page.work.is_none() {
                        let at = now.display + KEPT_EVERY;
                        self.keep_at.entry(chat.clone()).or_insert(at);
                    }
                }
                self.draw_soon(now);
            }
            found.extend(output.found.map(|found| (chat, found)));
        }
        if anew {
            // The page has to say that it isn't current any more.
            self.draw_soon(now);
        }
        for (chat, what) in found {
            self.found(&chat, what, now, out);
        }
        for (chat, failed) in in_vain {
            let did = self.lists.handle(&chat, failed, steady(now));
            self.does(did, now, out);
        }
    }

    /// The network has brought something for the rules of a chat.
    fn came(&mut self, came: Came, now: Now, out: &mut Output) {
        if let Some(page) = self.pages.iter_mut().find(|page| page.has(&came.chat)) {
            if came.is_opening && page.at.as_ref().is_some_and(|at| key_of(at) == came.chat) {
                page.is_sure = true;
                page.mine.is_opened();
            }
            match &came.event {
                // A chat that is refused because of its program gives one answer before that at each new try. Taken for the program's return,
                // the page would say that it's off, and then not, and then again. Only that answer comes without the chat's own entry.
                follow::Event::Notice(_, body) => {
                    page.stands = !came.is_opening || page.off.is_none() || has_its_entry(body);
                }
                follow::Event::Ended(_, Err(failure @ Failure::Refused { .. })) => {
                    page.stands = false;
                    match Why::of(failure, None, self.language) {
                        why @ Why::ProgramIsOff(_) => page.is_off(Some(why), now.display),
                        _ => page.off = None,
                    }
                }
                follow::Event::Ended(..) => page.stands = false,
                _ => {}
            }
        }
        let did = self.lists.handle(&came.chat, came.event, steady(now));
        self.does(did, now, out);
        // Whether the service is silent has changed, too.
        self.draw_soon(now);
    }

    /// The chat's watch is over, so from now on the list only says how the chat was.
    fn is_unsure_of(&mut self, chat: &ChatKey) {
        for page in self.pages.iter_mut().filter(|page| page.has(chat)) {
            page.is_sure = false;
        }
    }

    fn draw_soon(&mut self, now: Now) {
        let next = self
            .drawn
            .map_or(now.display, |drawn| drawn + self.step_time());
        let next = next.max(now.display);
        self.draw_at = Some(self.draw_at.map_or(next, |at| at.min(next)));
    }

    fn step_time(&self) -> Millis {
        if self.is_covered { COVERED_STEP } else { STEP }
    }

    /* ---------------------------------------------------------------- pages */

    fn page(&mut self, page: &str) -> Option<&mut Page> {
        self.pages.iter_mut().find(|its| *its.id == *page)
    }

    fn open(&mut self, opening: Opening, now: Now, out: &mut Output) {
        let Opening {
            page,
            work,
            at,
            level,
            aim,
        } = opening;
        self.is_covered = false;
        self.behind.close(&mut turn!(self, now, out));
        if let Some(before) = self.shown.replace(page.clone())
            && before != page
        {
            self.leave(&before, now, out);
        }
        // Two at most: this one, and the one that was shown before it.
        let others = self.pages.iter().filter(|its| its.id != page).count();
        if others > 1
            && let Some(oldest) = self.pages.iter().position(|its| its.id != page)
        {
            self.let_go(oldest, now, out);
        }
        // A work can have been done in the very session of its Fonso. What comes for a session goes to one page, so there's only one of it.
        if let (Some(_), Some(at)) = (&work, &at) {
            let chat = key_of(at);
            let is_other = |its: &Page| its.id != page && its.has(&chat);
            if let Some(other) = self.pages.iter().position(is_other) {
                self.ends(other, now, out);
            }
        }
        let held = self.pages.iter().position(|its| its.id == page);
        if let Some(held) = held {
            // The shown one is the last.
            let mut its = self.pages.remove(held);
            its.comes_back(aim, now.display, PLACE_STAYS);
            self.pages.push(its);
        } else {
            let left = self.left.remove(&page);
            let left = left.filter(|left| now.display.saturating_sub(left.since) < PLACE_STAYS);
            let mut its = Page::new(page.clone(), work, level, aim, left, self.language);
            for (name, fonso) in &self.called {
                its.list.is_called(name, fonso.clone());
            }
            self.pages.push(its);
            let own = self.own.get(&page).cloned().unwrap_or_default();
            self.has_own(page.clone(), own, now, out);
        }
        self.place(&page, at, now, out);
        let screen = self.screen();
        if let Some(its) = self.page(&page)
            && its.at.is_none()
            && its.sheet.is_none()
        {
            its.sheet = Some(Sheet::nowhere(&page, its.entries(), screen));
        }
        // One that was held has its rows already, and goes on from them.
        self.shows(&page, now, out);
        if held.is_some() {
            self.show_detail(&page, level, now, out);
        }
        self.looks(&page, now, out);
    }

    /// No page shows this one any more.
    fn leave(&mut self, page: &str, now: Now, out: &mut Output) {
        let closes = self.page(page).and_then(|page| page.near.closes());
        if let Some(chat) = closes {
            self.drawing.closes(chat, &mut turn!(self, now, out));
        }
        self.known.questions.rest(&mut turn!(self, now, out));
        let Some(page) = self.page(page) else { return };
        let id = page.id.clone();
        page.leave(now.display);
        page.may_be_back();
        let sheets: Vec<Sheet> = page.sheets().cloned().collect();
        page.coming = None;
        for sheet in sheets {
            self.keep(&sheet.key, out);
            self.puts_away(&sheet, now, out);
        }
        self.ends_a_transcript(&id, now, out);
    }

    /// A transcript that nobody looks at any more has no watch and takes no room. The chats of Fonsos stay followed for a while, but each of them
    /// has hundreds of works.
    fn ends_a_transcript(&mut self, page: &PageId, now: Now, out: &mut Output) {
        let is_it = |its: &Page| its.id == *page && its.work.is_some();
        if let Some(place) = self.pages.iter().position(is_it) {
            self.ends(place, now, out);
        }
    }

    /// Lets go of the page at this place of the list, and of everything that is held and open for it.
    fn ends(&mut self, place: usize, now: Now, out: &mut Output) {
        let sheets = self.pages[place].sheets();
        let chats: Vec<ChatKey> = sheets.map(|sheet| sheet.key.clone()).collect();
        for chat in chats {
            // The lists forget without a word, so whatever is open for this one is closed first.
            let did = self.tells_of_the_way(&chat, false, now);
            self.does(did, now, out);
            self.lists.forget(&chat);
        }
        self.let_go(place, now, out);
    }

    /// Nobody draws this any more. What it shows stays as it is.
    fn puts_away(&mut self, sheet: &Sheet, now: Now, out: &mut Output) {
        self.screens.leaves(sheet.screen);
        let did = self.lists.leave(sheet.screen, steady(now));
        self.does(did, now, out);
    }

    /// Ends the page at this place of the list.
    fn let_go(&mut self, place: usize, now: Now, out: &mut Output) {
        let mut page = self.pages.remove(place);
        page.mine.forget_the_chat(&mut turn!(self, now, out));
        self.left.insert(page.id.clone(), page.left_as(now.display));
        if self.left.len() > PLACES {
            let oldest = self.left.iter().min_by_key(|(_, left)| left.since);
            if let Some(oldest) = oldest.map(|(page, _)| page.clone()) {
                self.left.remove(&oldest);
            }
        }
    }

    /// The chat of a page is here from now on.
    fn place(&mut self, page: &str, at: Option<Address>, now: Now, out: &mut Output) {
        let Some(its) = self.page(page) else { return };
        // The chat can have moved while nobody looked at the page, or the page was left before anything of the chat's new list was
        // there. Then the page begins with the new list only now, although the address isn't news.
        let has_begun = its.loading.is_some() || at.as_ref().is_none_or(|at| its.has(&key_of(at)));
        if its.at == at && (has_begun || !its.is_shown()) {
            return;
        }
        its.at.clone_from(&at);
        let (key, is_shown) = (at.as_ref().map(key_of), its.is_shown());
        its.is_sure = false;
        let held: Vec<ChatKey> = its.sheets().map(|sheet| sheet.key.clone()).collect();
        // Whatever was asked at the old address is over.
        for chat in &held {
            let did = self.tells_of_the_way(chat, false, now);
            self.does(did, now, out);
        }
        let mut turn = turn!(self, now, out);
        let Some(its) = self.pages.iter_mut().find(|its| *its.id == *page) else {
            return;
        };
        let settled: Vec<_> = self.settled.iter().cloned().collect();
        its.mine.changes_chat(at.as_ref(), &settled, &mut turn);
        reserve_rows(its, &self.listed_retries);
        let Some((at, key)) = at.zip(key) else { return };
        if !held.contains(&key) {
            its.off = None;
        }
        if held.contains(&key) {
            self.connects(&key, now, out);
        } else if its.sheet.as_ref().is_some_and(|its| !its.is_nowhere()) {
            if is_shown {
                // The Fonso goes on in another session. Its rows stay until something of that one is there.
                let view = its.entries();
                self.comes(page, key, view, now, out);
            } else {
                // Nobody looks, so the page begins with the new one when somebody does.
                its.sheet = None;
                its.coming = None;
                its.begin();
            }
        } else if is_shown && its.work.is_some() {
            // Nothing of a transcript is ever kept, so there's nothing to wait for.
            let number = turn.number();
            its.loading = Some(number);
            self.loaded(number, None, now, out);
        } else if is_shown {
            let number = turn.number();
            its.loading = Some(number);
            out.orders.push(Order::Load {
                number,
                recipe: Box::new(Recipe {
                    page: its.id.clone(),
                    at,
                }),
            });
        }
    }

    fn tells_of_the_way(&mut self, chat: &ChatKey, there: bool, now: Now) -> Vec<Did> {
        let event = follow::Event::Connection(there);
        self.lists.handle(chat, event, steady(now))
    }

    /// Tells the rules of a chat whether there is a way to its computer.
    fn connects(&mut self, chat: &ChatKey, now: Now, out: &mut Output) {
        let page = self.pages.iter().find(|page| page.has(chat));
        let at = page.and_then(|page| page.at.as_ref());
        let at = at.filter(|at| key_of(at) == *chat);
        let there = turn!(self, now, out).session(at).is_some();
        let did = self.tells_of_the_way(chat, there, now);
        self.does(did, now, out);
    }

    fn screen(&mut self) -> Screen {
        self.last_screen += 1;
        Screen(self.last_screen)
    }

    fn loaded(&mut self, number: Number, ready: Option<Box<Ready>>, now: Now, out: &mut Output) {
        let screen = self.screen();
        let page = self.pages.iter_mut();
        let Some(page) = page.into_iter().find(|page| page.loading == Some(number)) else {
            return;
        };
        page.loading = None;
        let Some(at) = page.at.as_ref() else {
            return;
        };
        let before = page.draws_from(Sheet {
            key: key_of(at),
            computer: at.computer,
            view: page.entries(),
            screen,
            part: Part::End,
        });
        let id = page.id.clone();
        if let Some(before) = before {
            self.puts_away(&before, now, out);
        }
        self.shows_from(&id, ready.map(|ready| ready.0), now, out);
        self.begins_with_the_other_view(&id, now, out);
        self.looks(&id, now, out);
    }

    /// The chat was kept when it was drawn with less of the Fonso's work than now. Until what is missing has been read, the page
    /// shows what there is.
    fn begins_with_the_other_view(&mut self, page: &str, now: Now, out: &mut Output) {
        let screen = self.screen();
        let Self { pages, lists, .. } = self;
        let Some(its) = pages.iter_mut().find(|its| *its.id == *page) else {
            return;
        };
        let (Some(sheet), Some(held)) = (&its.sheet, held(lists, its.sheet.as_ref())) else {
            return;
        };
        let has = |view| held.runs(view).iter().any(|run| !run.entries.is_empty());
        if sheet.view == Entries::Simple || has(Entries::Full) || !has(Entries::Simple) {
            return;
        }
        let less = Sheet {
            view: Entries::Simple,
            screen,
            ..sheet.clone()
        };
        its.coming = its.sheet.replace(less);
        self.shows(page, now, out);
    }

    /// Something else is to be drawn on this page as soon as any of it is there.
    fn comes(&mut self, page: &str, key: ChatKey, view: Entries, now: Now, out: &mut Output) {
        let screen = self.screen();
        let Some(its) = self.page(page) else { return };
        let same = its.sheet.as_ref().filter(|sheet| sheet.key == key);
        let part = same.map_or(Part::End, |sheet| sheet.part.clone());
        let other = its.coming.replace(Sheet {
            key,
            computer: its.at.as_ref().and_then(|at| at.computer),
            view,
            screen,
            part,
        });
        if let Some(other) = other {
            self.puts_away(&other, now, out);
        }
        self.shows(page, now, out);
    }

    /// The page is on the screen, and draws its sheets from now on.
    fn shows(&mut self, page: &str, now: Now, out: &mut Output) {
        self.shows_from(page, None, now, out);
    }

    fn shows_from(&mut self, page: &str, kept: Option<Held>, now: Now, out: &mut Output) {
        let Some(its) = self.pages.iter().find(|its| *its.id == *page) else {
            return;
        };
        if !its.is_shown() || !self.is_in_front {
            return;
        }
        let sheets: Vec<_> = its
            .sheets()
            .map(|sheet| (sheet.clone(), its.draws(sheet), its.in_sight(sheet)))
            .collect();
        let mut kept = kept;
        for (sheet, draws, sees) in sheets {
            self.screens.shows(sheet.screen, draws);
            self.screens.sees(sheet.screen, &sees);
            let kept = || kept.take();
            let did = (self.lists).show(sheet.screen, &sheet.key, sees, kept, steady(now));
            self.does(did, now, out);
            self.connects(&sheet.key, now, out);
        }
    }

    fn show_detail(&mut self, page: &str, level: Level, now: Now, out: &mut Output) {
        let Self {
            pages,
            screens,
            lists,
            ..
        } = self;
        let Some(its) = pages.iter_mut().find(|its| *its.id == *page) else {
            return;
        };
        if its.facts.level != level {
            let draft = draft(lists, screens, its.sheet.as_ref());
            its.show(level, draft, now);
        }
        if !its.is_shown() {
            return;
        }
        let view = its.entries();
        // A page that was left before the other view was there still draws the first one.
        let last = its.sheets().last();
        match last.filter(|sheet| sheet.view != view) {
            // What the other view has may have to be read first. The rows stay until then.
            Some(sheet) => {
                let key = sheet.key.clone();
                self.comes(page, key, view, now, out);
            }
            None => self.shows(page, now, out),
        }
    }

    /* -------------------------------------------------------- going somewhere */

    /// Looks for the place that a page should go to.
    fn looks(&mut self, page: &str, now: Now, out: &mut Output) {
        let Some(its) = self.page(page) else { return };
        let Aim::At { goal, .. } = &its.aim else {
            its.looking = Looking::No;
            return;
        };
        its.looking = Looking::Looks;
        // A page whose kept copy is being read looks as soon as that is there.
        let Some(sheet) = its.sheet.as_ref().filter(|its| !its.is_nowhere()) else {
            return;
        };
        let (key, target) = (sheet.key.clone(), target(goal));
        let did = (self.lists).handle(&key, follow::Event::Find(target), steady(now));
        self.does(did, now, out);
    }

    fn found(&mut self, chat: &ChatKey, found: Found, now: Now, out: &mut Output) {
        let mut pages = self.pages.iter_mut();
        let Some(page) = pages.find(|page| page.looking == Looking::Looks && page.has(chat)) else {
            return;
        };
        let id = page.id.clone();
        match found {
            Found::Here(entry) => {
                page.goes_to_entry(entry);
                self.shows(&id, now, out);
            }
            Found::Gone => {
                page.awaits = true;
                if self.still_looks(&id, now, out) {
                    // It comes at the chat's end.
                    if let Some(page) = self.page(&id) {
                        page.goes_to(Part::End);
                        page.opens_anew();
                    }
                    self.shows(&id, now, out);
                }
            }
            Found::Failed(_) => {
                page.stops_looking();
                page.looking = Looking::Failed;
            }
        }
        // The person waits for it.
        self.draw_at = Some(now.display);
    }

    /// Looks whether something that the chat didn't have when it was asked for has come since. Says whether it can still come: not
    /// once the chat has something that is newer than the alert about it.
    fn still_looks(&mut self, page: &str, now: Now, out: &mut Output) -> bool {
        let Self { pages, lists, .. } = self;
        let Some(its) = pages.iter_mut().find(|its| *its.id == *page) else {
            return false;
        };
        let Aim::At { goal, sent } = &its.aim else {
            return false;
        };
        let Some(sheet) = its.sheet.as_ref().filter(|_| its.awaits) else {
            return false;
        };
        let Some(chat) = lists.of(&sheet.key) else {
            return false;
        };
        // A watch that only asks for conversation can bring the late message without loading the details of its work.
        let runs = chat.held().runs(sheet.view);
        let entries = || runs.iter().flat_map(|run| &run.entries);
        let is_it = |entry: &&Entry| match goal {
            Goal::Message { message: id } => entry.message.as_ref() == Some(id),
            Goal::Call { key } => entry.content.get("callKey").is_some_and(|its| its == key),
        };
        if entries().any(is_it) {
            its.awaits = false;
            self.looks(page, now, out);
            return false;
        }
        let is_newer = |sent: i64| entries().any(|entry| entry.at_ms.is_some_and(|at| at > sent));
        if sent.is_none_or(is_newer) {
            its.stops_looking();
            its.looking = Looking::Gone;
            return false;
        }
        true
    }

    fn goes_to_end(&mut self, page: &str, now: Now, out: &mut Output) {
        let Some(its) = self.page(page) else { return };
        its.stops_looking();
        its.aim = Aim::End;
        its.goes_to(Part::End);
        its.opens_anew();
        self.shows(page, now, out);
    }

    fn has_own(&mut self, page: PageId, messages: Vec<OwnMessage>, now: Now, out: &mut Output) {
        let zone = self.zone;
        let Self { pages, .. } = self;
        let before = self.own.get(&page);
        let is_there = |new: &OwnMessage| {
            let first = &new.message.first_id;
            let is_wish = new.message.taking_back.is_some();
            is_wish
                || before
                    .is_some_and(|before| before.iter().any(|old| old.message.first_id == *first))
        };
        let just_sent = messages.iter().find(|new| new.is_new && !is_there(new));
        let is_new = messages.iter().any(|new| !is_there(new));
        // A message can leave this device's outbox after another device
        // wins a retry. Only the outbox's Settled event permits cleanup.
        let settled: Vec<_> = self.settled.iter().cloned().collect();
        if let Some(its) = pages.iter_mut().find(|its| its.id == page) {
            let held = live_own_list(&self.lists, its);
            let own = its.mine.set(
                messages.clone(),
                &settled,
                held,
                now,
                zone,
                &self.outbox_words,
            );
            for (from, to) in own.renamed {
                its.list.renames(from, to);
            }
            its.list.set_own(own.rows, held);
            if let Some(own) = just_sent
                && its.is_shown()
            {
                let sheet = its.sheet.as_ref();
                let stands = sheet.and_then(|sheet| self.screens.now(&sheet.key));
                let run = stands.and_then(|stands| stands.last_run.as_ref());
                let run = run.map(|run| &*run.run_id);
                its.thinking.begins(&own.message, its.facts.works, run);
            }
            // What the person has just written stands at the chat's end, and they want to see it.
            if is_new && its.is_shown() && its.facts.below == Edge::More {
                self.goes_to_end(&page, now, out);
            }
        }
        if messages.is_empty() {
            self.own.remove(&page);
        } else {
            self.own.insert(page, messages);
        }
    }

    /* ------------------------------------------------------- the connection */

    fn session(&mut self, computer: ComputerId, session: Option<u64>, now: Now, out: &mut Output) {
        // Whatever was open in the last session is over without a word, so nothing of it is given up one by one.
        self.carrier.session_is_over(computer);
        let known = self.computers.entry(computer).or_default();
        let was_there = known.session.is_some();
        known.set_session(session);
        let at = shown(&self.pages, self.shown.as_ref()).and_then(|page| page.at.clone());
        let mut turn = turn!(self, now, out);
        self.behind.session(computer, at.as_ref(), &mut turn);
        let news = self.drawing.session(computer, session.is_some(), &mut turn);
        self.known.questions.session(computer);
        let mut chats = Vec::new();
        for page in &mut self.pages {
            if page.at.as_ref().and_then(|at| at.computer) == Some(computer) {
                page.is_sure = false;
                page.may_be_back();
                page.mine.session(&mut turn);
                chats.extend(page.sheets().map(|sheet| sheet.key.clone()));
            }
        }
        self.takes_cards(news);
        for chat in chats {
            if was_there {
                let did = self.tells_of_the_way(&chat, false, now);
                self.does(did, now, out);
            }
            self.connects(&chat, now, out);
        }
    }

    fn front(&mut self, now: Now, out: &mut Output) {
        for computer in self.computers.values_mut() {
            computer.be_quick();
        }
        self.behind.front(&mut turn!(self, now, out));
        let news = self.drawing.front(&mut turn!(self, now, out));
        self.takes_cards(news);
        if std::mem::replace(&mut self.is_in_front, true) {
            return;
        }
        let did = self.lists.rest(false, steady(now));
        self.does(did, now, out);
        if let Some(page) = self.shown.clone() {
            self.shows(&page, now, out);
        }
    }

    fn back(&mut self, now: Now, out: &mut Output) {
        let chats: Vec<ChatKey> = self.keep_at.keys().cloned().collect();
        for chat in chats {
            self.keep(&chat, out);
        }
        self.behind.back(&mut turn!(self, now, out));
        self.drawing.back(&mut turn!(self, now, out));
        self.known.questions.rest(&mut turn!(self, now, out));
        if !std::mem::replace(&mut self.is_in_front, false) {
            return;
        }
        let page = shown(&self.pages, self.shown.as_ref());
        let sheets: Vec<Sheet> = page.into_iter().flat_map(Page::sheets).cloned().collect();
        for sheet in sheets {
            self.puts_away(&sheet, now, out);
        }
        let did = self.lists.rest(true, steady(now));
        self.does(did, now, out);
        for page in &mut self.pages {
            page.is_sure = false;
            page.may_be_back();
        }
    }

    /// Gives out what is to be kept of a chat, if anything of it is new.
    fn keep(&mut self, chat: &ChatKey, out: &mut Output) {
        let Some(follow) = self.lists.of(chat) else {
            return;
        };
        if self.keep_at.remove(chat).is_none() {
            return;
        }
        let page = self.pages.iter().find(|page| page.has(chat));
        let page = page.filter(|page| page.work.is_none());
        let Some((page, at)) = page.and_then(|page| Some((page, page.at.clone()?))) else {
            return;
        };
        if key_of(&at) != *chat {
            // The page has gone on to another chat, and that one is kept in its place.
            return;
        }
        let failure = follow.refused().or(follow.trouble());
        // An archived Fonso can come back, and its chat with it.
        let is_over = |failure| is_forbidden(failure) || is_gone(failure);
        let bytes = if failure.is_some_and(is_over) {
            None
        } else {
            let bytes = follow.keep(ROOM.chat.held, KEPT_BYTES);
            if bytes.is_empty() {
                return;
            }
            Some(bytes)
        };
        out.orders.push(Order::Keep(Kept {
            page: page.id.clone(),
            at,
            bytes,
        }));
    }

    /* ----------------------------------------------------------- the cards */

    /// Tells the cards which calls are on the screen and near it, if that or one of them has changed. After a word of a reply that's never so.
    fn look_after_cards(&mut self, now: Now, out: &mut Output) {
        if !self.is_in_front {
            return;
        }
        let mut turn = turn!(self, now, out);
        let mut pages = self.pages.iter_mut();
        let Some(page) = pages.find(|page| page.is_shown() && page.loading.is_none()) else {
            return;
        };
        let Some(held) = held(&self.lists, page.sheet.as_ref()) else {
            return;
        };
        let events = page.tells_of_cards(held);
        if !events.is_empty() {
            let news = self.drawing.tells(events, &mut turn);
            self.takes_cards(news);
        }
        if let Some(page) = self.pages.iter_mut().find(|page| page.is_shown()) {
            page.names_its_fonsos(&self.known);
        }
    }

    fn takes_cards(&mut self, news: Vec<News>) {
        for news in news {
            let (News::Row(chat, ..)
            | News::Page(chat, ..)
            | News::Needs(chat, _)
            | News::Ready(chat)) = &news;
            let mut pages = self.pages.iter_mut();
            let Some(page) = pages.find(|page| page.near.chat() == Some(chat)) else {
                continue;
            };
            match news {
                News::Row(_, row, drawn) => page.list.set_card(&row, Some(drawn)),
                News::Page(_, drawn, names) => {
                    self.behind.takes_a_card(drawn, names, &self.known);
                }
                News::Needs(_, needs) => self.behind.takes_needs(needs),
                News::Ready(_) => page.near.is_ready(),
            }
        }
    }

    /* ------------------------------------------------------- the questions */

    /// Reads how the questions stand that the rows on the screen name, as far as nobody has said it.
    fn look_after_questions(&mut self, now: Now, out: &mut Output) {
        if !self.is_in_front || self.is_covered {
            return;
        }
        let Some(page) = shown(&self.pages, self.shown.as_ref()) else {
            return;
        };
        // For a moment a page can still draw the chat that its Fonso has left. Its questions are kept where that one was.
        let sheet = page.sheet.as_ref();
        let at = page.at.as_ref();
        let at = at.filter(|at| sheet.is_some_and(|sheet| sheet.key == key_of(at)));
        if let Some(at) = at
            && let Some(computer) = at.computer
            && self.known.questions.can_read(computer)
        {
            let on_screen = page.questions_in_sight();
            let mut turn = turn!(self, now, out);
            self.known.questions.read(on_screen, at, &mut turn);
        }
    }

    /// The rows that name these questions are made anew, at the pace of the page.
    fn questions_stand_otherwise(&mut self, questions: &[String], now: Now) {
        if !questions.is_empty() {
            self.heard(About::Standing, questions);
            self.draw_soon(now);
        }
    }

    /* ---------------------------------------------------- after each event */

    fn heard(&mut self, about: About, of: &[String]) {
        if of.is_empty() {
            return;
        }
        let chats = self.pages.iter().flat_map(Page::sheets);
        let chats: BTreeSet<ChatKey> = chats.map(|sheet| sheet.key.clone()).collect();
        for chat in chats {
            self.screens
                .heard(&Reading::own(&chat), &Heard::Of(about, of.to_vec()));
        }
    }

    /// Brings the pages up to what their chats hold now.
    fn draw(&mut self, now: Now, out: &mut Output) {
        self.draw_at = None;
        if !self.is_in_front {
            // Nobody looks, and the pages stay as they are.
            return;
        }
        self.drawn = Some(now.display);
        let passed = self.pass(now);
        let mut away = Vec::new();
        let others = self.goes_over(&mut away);
        if let Some(due) = passed.due {
            let due = Millis::try_from(due.as_millis()).unwrap_or(STEP);
            self.draw_at = Some(now.display + due.max(self.step_time()));
        }
        self.spend_check_at = self
            .shown_run()
            .and_then(|run| run.spend_check_next_change(now.real))
            .map(|at| now.display.saturating_add(at.saturating_sub(now.real)));
        self.look_at_the_programs(now);
        let (zone, language) = (self.zone, self.language);
        let Self {
            pages,
            screens,
            lists,
            computers,
            known,
            ..
        } = self;
        for page in pages.iter_mut().filter(|page| page.is_shown()) {
            let mut anew = others.contains(&page.id);
            let Some(sheet) = page.sheet.clone() else {
                page.facts = Facts {
                    whose: page.facts.whose.clone(),
                    level: page.facts.level,
                    looking: page.looking,
                    still_asleep: page.facts.still_asleep,
                    admission: page.facts.admission.clone(),
                    ..Facts::default()
                };
                continue;
            };
            let drawn = screens.of(sheet.screen);
            if page.work.is_none() {
                // While moving, the sheet can still show the last chat rather than the live list.
                let is_sure =
                    page.is_sure && page.at.as_ref().is_some_and(|at| key_of(at) == sheet.key);
                let held = held(lists, Some(&sheet));
                let hidden = page.mine.hidden(held, is_sure);
                page.list.set_given_up(hidden);
                let deletes = page.mine.deletes(held, is_sure);
                page.list.set_deletes(deletes);
                let retry = is_sure && retry_model(lists, computers, page).is_some();
                let whole = held.into_iter().flat_map(|list| {
                    page.mine
                        .rest
                        .whole_ones(list)
                        .into_iter()
                        .filter_map(move |id| {
                            let entry = list.entry(&id)?;
                            Some((
                                own::key_of(&id),
                                Fetched {
                                    can_edit: has_only_words(entry),
                                    can_retry: can_retry_refusal(entry, retry),
                                },
                            ))
                        })
                });
                page.list.set_whole(whole.collect());
            }
            let computer = page.at.as_ref().and_then(|at| at.computer);
            let computer = computer.and_then(|id| computers.get(&id));
            let is_there = computer.is_some_and(|its| its.session.is_some());
            // Whoever keeps the connections calls a computer silent only after a while. A connection that breaks for a moment changes
            // nothing about the Fonso.
            let answers = computer.is_some_and(|its| its.answers);
            // The page may still draw the last chat while it waits for this one.
            let asked = page
                .coming
                .as_ref()
                .map_or(&sheet.key, |coming| &coming.key);
            let not_answering = is_there && self.carrier.is_silent(asked, now.display);
            // A service that is silent beside a watch that stands is only slow with something older.
            let is_known = answers && (page.is_sure || !not_answering);
            let works = is_known && drawn.is_some_and(|drawn| drawn.works());
            if let Some(drawn) = drawn {
                anew |= passed.moved.contains(&sheet.screen);
                // A stretch around an entry can have grown together with the chat's end, or its entry has gone and another one
                // stands for the place.
                if let Some(draws) = screens.draws(sheet.screen)
                    && let Some(sheet) = &mut page.sheet
                {
                    sheet.part.clone_from(&draws.part);
                }
                let held = held(lists, page.sheet.as_ref());
                page.draw(Draft { drawn, held }, anew, works, now, language);
                page.list
                    .account_waits(held, known.speaker(&page.id), now, zone, language);
                if let Some(held) = held {
                    page.finds_its_row(drawn, held, now);
                }
            }
            // The page may still draw the last chat while it waits for this one.
            let asked = page
                .coming
                .as_ref()
                .map_or(&sheet.key, |coming| &coming.key);
            let follow = lists.of(asked);
            let has_rows = page.list.last_key().is_some();
            let is_off = page.off_until(PROGRAM_IS_OFF_AFTER);
            let is_off = is_there && is_off.is_some_and(|at| at <= now.display);
            let off = page.off.as_ref().filter(|_| is_off);
            let program = off.and_then(|off| off.why.clone()).map(Shows::Trouble);
            // The shared rules name a refusal after the second try. While there are rows, it's the same sentence with the same time. Whoever
            // has none would only see an empty page until then.
            let is_program = |why: &Shows| matches!(why, Shows::Trouble(Why::ProgramIsOff(_)));
            let called = computer.and_then(|its| its.name.as_deref());
            let why = follow.and_then(|follow| why(follow, called, language));
            let why = why.filter(|why| !(has_rows && is_program(why)));
            page.refusal = if why.is_some() && !page.is_out_of_reach() {
                follow
                    .and_then(|follow| follow.refused().or_else(|| follow.trouble()))
                    .and_then(crate::why::Explanation::from_failure)
            } else {
                None
            };
            let stands = screens.now(&sheet.key);
            let is_current =
                page.is_sure && page.coming.is_none() && why.is_none() && !self.carrier.owes(asked);
            let chat = held(lists, Some(&sheet));
            let run = stands.and_then(|stands| stands.last_run.as_ref());
            let thinks = page.thinks(
                chat,
                is_known,
                works,
                run.map(|run| &*run.run_id),
                now.display,
            );
            let facts = Facts {
                thinks,
                still_asleep: page.facts.still_asleep,
                shows: if page.is_out_of_reach() {
                    Shows::Closed(Why::NotPaired)
                } else if computer.is_some_and(|its| its.refuses_phone) {
                    Shows::Closed(Why::RefusesPhone)
                } else {
                    shows(has_rows, drawn, why.or(program))
                },
                not_answering,
                trouble: None,
                taking_in: stands.is_some_and(|stands| stands.intake),
                host_unknown: stands.is_some_and(|stands| stands.host_unknown),
                above: drawn.map(|drawn| drawn.shown().above()).unwrap_or_default(),
                below: drawn.map(|drawn| drawn.shown().below()).unwrap_or_default(),
                works,
                stops: (stands.filter(|_| is_known && page.work.is_none()))
                    .and_then(Stands::stoppable)
                    .map(|run| Stops {
                        harness: sheet.key.0.clone(),
                        session: sheet.key.1.clone(),
                        run: run.to_owned(),
                    }),
                is_current,
                looking: page.looking,
                ..Facts::default()
            };
            let draft = draft(lists, screens, Some(&sheet));
            let doing = stands.map(|stands| {
                let beside = Around {
                    setting: setting_of(
                        page,
                        &sheet,
                        known,
                        lists,
                        computers,
                        (zone, language),
                        now,
                    ),
                    known,
                    mine: &page.mine,
                    sign_in: None,
                };
                line_at_the_end(stands, &beside)
            });
            page.set_facts(facts, doing, draft, now);
            let steers = stands.filter(|_| page.is_sure && page.work.is_none());
            let steers = steers.map(Stands::takes_steer);
            if let Some(steers) = steers
                && page.steers != Some(steers)
            {
                page.steers = Some(steers);
                out.steers.push((page.id.clone(), steers));
            }
        }
        for sheet in away {
            self.puts_away(&sheet, now, out);
        }
    }

    /// Notes whether each chat's own entry says that nothing comes from its program.
    fn look_at_the_programs(&mut self, now: Now) {
        let Self { pages, lists, .. } = self;
        // What was kept can be from yesterday.
        for page in pages.iter_mut().filter(|page| page.is_sure) {
            let sheet = page.coming.as_ref().or(page.sheet.as_ref());
            let Some(chat) = held(lists, sheet).and_then(Held::chat) else {
                continue;
            };
            if trouble(chat).is_some() {
                page.is_off(Why::said_by(chat, self.language), now.display);
            } else if page.stands {
                page.off = None;
            }
        }
    }

    /// When the shown chat has to say that its program is off, if it doesn't yet.
    fn says_that_it_is_off_at(&self) -> Option<Millis> {
        let at = self.shown_page()?.off_until(PROGRAM_IS_OFF_AFTER)?;
        // The page is drawn at that moment, and then this is over.
        self.drawn.is_none_or(|drawn| drawn < at).then_some(at)
    }

    fn shown_run(&self) -> Option<&alfonso_chat::transcript::LastRun> {
        let key = &self.shown_page()?.sheet.as_ref()?.key;
        self.screens.now(key)?.ending_run()
    }

    /// Has the shared chat rules (`alfonso_chat`) take in what has come for all pages that show.
    fn pass(&mut self, now: Now) -> Passed {
        let Self {
            pages,
            screens,
            lists,
            known,
            zone,
            language,
            computers,
            sign_in,
            ..
        } = self;
        let mut around = Vec::new();
        for page in pages.iter().filter(|page| page.is_shown()) {
            for sheet in page.sheets() {
                let beside = Around {
                    setting: setting_of(
                        page,
                        sheet,
                        known,
                        lists,
                        computers,
                        (*zone, *language),
                        now,
                    ),
                    known,
                    mine: &page.mine,
                    sign_in: (sign_in.as_ref()).filter(|its| sheet.computer == Some(its.computer)),
                };
                around.push((Reading::own(&sheet.key), beside));
            }
        }
        let beside = |chat: &Reading| {
            let its = around.iter().find(|(key, _)| key == chat);
            its.map(|(_, beside)| beside as &dyn Beside)
        };
        let since = u64::try_from(now.display).unwrap_or_default();
        screens.pass(lists, beside, self.origin + Duration::from_millis(since))
    }

    /// The pages go over to the chats that they wait for, as soon as there is something of them. Says which pages did, and `away` gets
    /// what they drew before.
    fn goes_over(&mut self, away: &mut Vec<Sheet>) -> BTreeSet<PageId> {
        let Self {
            pages,
            screens,
            lists,
            ..
        } = self;
        let mut others = BTreeSet::new();
        for page in pages.iter_mut().filter(|page| page.is_shown()) {
            let has_come = page.coming.as_ref().is_some_and(|coming| {
                let drawn = screens.of(coming.screen);
                let is_there = drawn.is_some_and(|it| it.shown().below() != Edge::Unknown);
                is_there
                    || lists
                        .of(&coming.key)
                        .is_some_and(|it| it.refused().is_some())
            });
            if has_come && let Some(coming) = page.coming.take() {
                away.extend(page.sheet.replace(coming));
                others.insert(page.id.clone());
            }
        }
        others
    }

    /// Send the live list's news before another pass draws or asks about outbox messages.
    fn hear_own(&mut self, now: Now, out: &mut Output) -> bool {
        let mut has_news = false;
        let mut wants_draw = false;
        for page in &mut self.pages {
            if let Some(at) = &page.at
                && let Some(held) = live_own_list(&self.lists, page)
            {
                let heard = page.mine.list_shows(held);
                if let Some(gives_back) = heard.gives_back {
                    out.gives_back.push((at.clone(), gives_back));
                    has_news = true;
                }
                if !heard.news.is_empty() {
                    wants_draw |= heard
                        .news
                        .iter()
                        .any(|(_, shows)| *shows == chat_outbox::Shows::TakenBack);
                    out.shown.push(Shown {
                        at: at.clone(),
                        messages: heard.news,
                    });
                    has_news = true;
                }
                if let Some(own) = page.mine.renamed(now, self.zone, &self.outbox_words) {
                    for (from, to) in own.renamed {
                        page.list.renames(from, to);
                    }
                    page.list.set_own(own.rows, None);
                    wants_draw = true;
                }
            }
        }
        if wants_draw {
            self.draw_soon(now);
        }
        has_news
    }

    /// Ask about missing messages only after drawing from the new outbox snapshot.
    fn look_after_own(&mut self, now: Now, out: &mut Output) {
        let is_seen = self.is_in_front && !self.is_covered;
        let mut turn = turn!(self, now, out);
        for page in &mut self.pages {
            let Some(at) = &page.at else { continue };
            let Some(held) = live_own_list(&self.lists, page) else {
                continue;
            };
            if let Some(reads) = self.retry_reads.remove(at) {
                for (previous, replacement) in reads {
                    page.mine.read_retry(previous, replacement);
                }
            }
            page.mine.ask(held, at, &mut turn);
            if is_seen && page.is_shown() {
                // The outbox has all words of its own messages.
                let is_own = |id: &str| page.mine.messages().any(|its| its.id.as_str() == id);
                let cut = page.cut_in_sight().into_iter();
                let cut: Vec<String> = cut.filter(|id| !is_own(id)).map(str::to_owned).collect();
                let cut: Vec<&str> = cut.iter().map(String::as_str).collect();
                page.mine.rest.read(&cut, held, at, &mut turn);
            }
        }
    }

    /// What is open over the chat goes along with it.
    fn look_behind(&mut self, now: Now, out: &mut Output) {
        let page = shown(&self.pages, self.shown.as_ref());
        let source = page.and_then(|page| {
            source(
                &self.lists,
                &self.screens,
                &self.known,
                page,
                (now.real, self.zone, self.language),
            )
        });
        // A page whose kept copy is still being read has nothing for them yet, and nothing can be open over it.
        self.behind.after(source, &mut turn!(self, now, out));
        self.look_after_the_card_behind(now, out);
    }

    /// The page of the open step is drawn by the maker of the tool, too, if there's a card for it.
    ///
    /// The page can say that it reads more than the chat knows. What is asked for then changes what an empty place on it says, so it's told once
    /// more. After that there's nothing new.
    fn look_after_the_card_behind(&mut self, now: Now, out: &mut Output) {
        while self.tells_of_the_card_behind(now, out) {
            self.behind.asks_for_the_maker(&mut turn!(self, now, out));
        }
    }

    /// Says whether there was anything to tell.
    fn tells_of_the_card_behind(&mut self, now: Now, out: &mut Output) -> bool {
        let page = shown(&self.pages, self.shown.as_ref()).filter(|_| self.is_in_front);
        let chat = page.and_then(|page| page.near.chat().cloned());
        let source = page.and_then(|page| {
            source(
                &self.lists,
                &self.screens,
                &self.known,
                page,
                (now.real, self.zone, self.language),
            )
        });
        let (Some(chat), Some(source)) = (chat, source) else {
            // Nobody draws a card then, so the page comes without one.
            self.behind.has_no_cards();
            return false;
        };
        let words = page
            .filter(|_| self.behind.step.is_some())
            .map(|page| page.list.word_context());
        // What two Fonsos have written to each other is a page of these two, and somebody who only works for one has none.
        let nobody = Arc::default();
        let is_of_a_fonso = page.is_some_and(|page| page.work.is_none());
        let fonsos = if is_of_a_fonso { &self.fonsos } else { &nobody };
        let no_works = Arc::default();
        let around = AroundAStep {
            chat: &chat,
            fonsos,
            works: page.map_or(&no_works, |page| &page.known_works),
            files: self.files_of(page),
            names: self.known.names(),
            words: words.as_ref(),
            zone: self.zone,
        };
        let events = self.behind.tells_of_card(around, source, zone_name);
        if events.is_empty() {
            return false;
        }
        let news = self.drawing.tells(events, &mut turn!(self, now, out));
        self.takes_cards(news);
        self.behind.step.is_some()
    }

    /// Whether the computer of this chat gives files to this phone now.
    fn files_of(&self, page: Option<&Page>) -> phone_display::FileReader {
        let computer = page.and_then(|page| page.at.as_ref()?.computer);
        let computer = computer.and_then(|id| self.computers.get(&id));
        computer.map_or_else(Default::default, |its| its.files.clone())
    }

    /// The computer whose reply the person is watching, and when to look at its link if nothing comes until then.
    ///
    /// A watch that stands asks nothing, so nobody would wait for an answer. When a network is gone without Android noticing, the
    /// half-written reply would stand still and count as current until the library has given up the link, which takes up to
    /// 40 seconds.
    fn stands_still_at(&self) -> Option<(ComputerId, Millis)> {
        let page = self.shown_page()?;
        if !(page.facts.works && page.facts.is_current) {
            return None;
        }
        let id = page.at.as_ref()?.computer?;
        let known = self.computers.get(&id)?;
        known.session?;
        Some((id, known.heard.max(known.looked) + LONG))
    }

    fn look_at_the_link(&mut self, now: Now, out: &mut Output) {
        let Some((id, at)) = self.stands_still_at() else {
            return;
        };
        if at <= now.display
            && let Some(known) = self.computers.get_mut(&id)
        {
            known.looked = now.display;
            turn!(self, now, out).sign(Life::Waits(id));
        }
    }

    fn tick(&mut self, now: Now, out: &mut Output) {
        let due = self.wakes.iter().filter(|(_, at)| **at <= steady(now));
        let due: Vec<ChatKey> = due.map(|(chat, _)| chat.clone()).collect();
        for chat in due {
            self.wakes.remove(&chat);
            let did = self.lists.handle(&chat, follow::Event::Tick, steady(now));
            self.does(did, now, out);
        }
        if let Some(page) = self.pages.iter_mut().find(|page| page.is_shown()) {
            page.rest(now.display);
            if page.stops_thinking_at().is_some_and(|at| at <= now.display) {
                self.draw_at = Some(now.display);
            }
        }
        if (self.says_that_it_is_off_at()).is_some_and(|at| at <= now.display) {
            self.draw_at = Some(now.display);
        }
        if self.is_in_front && self.spend_check_at.is_some_and(|at| at <= now.display) {
            self.draw_at = Some(now.display);
        }
        let mut turn = turn!(self, now, out);
        self.behind.tick(&mut turn);
        self.known.questions.tick(&mut turn);
        let news = self.drawing.tick(&mut turn);
        self.takes_cards(news);
        let mut turn = turn!(self, now, out);
        let mut has_news = false;
        for page in &mut self.pages {
            has_news |= page.mine.tick(&mut turn);
        }
        if !self.carrier.tick(&mut turn).is_empty() || has_news {
            self.draw_soon(now);
        }
        let due = (self.keep_at.iter()).filter(|(_, at)| **at <= now.display);
        let due: Vec<ChatKey> = due.map(|(chat, _)| chat.clone()).collect();
        for chat in due {
            self.keep(&chat, out);
        }
        self.reword_queued_waits(now);
    }

    /// Reword timed waits when the device's time or time zone changes, even before the next wake.
    pub fn time_changed(&mut self, now: Now) {
        if self.is_in_front && self.shown_run().is_some_and(|run| run.at_spend_check()) {
            self.draw_at = Some(now.display);
        }
        self.reword_queued_waits(now);
    }

    fn use_language(&mut self, language: sentences::Language, now: Now) {
        if self.language != language {
            self.language = language;
            self.outbox_words.language = language;
            self.reword_outbox(now);
            self.draw_at = Some(now.display);
        }
    }

    /// Refresh reasons independently of the outbox, which needn't hear about a rename or the app's language.
    pub fn use_outbox_words(&mut self, words: OutboxWords, now: Now) {
        if self.outbox_words != words {
            self.outbox_words = words;
            self.reword_outbox(now);
        }
    }

    fn reword_outbox(&mut self, now: Now) {
        let mut changed = false;
        for page in &mut self.pages {
            if page.mine.messages().next().is_some() {
                let own = page.mine.reword(now, self.zone, &self.outbox_words);
                let held = live_own_list(&self.lists, page);
                changed |= page.list.set_own(own.rows, held);
            }
        }
        if changed {
            self.draw_at = Some(now.display);
        }
    }

    /// The language the chat catalog can use to word this chat.
    pub fn language(&self) -> sentences::Language {
        self.language
    }

    /// The computer behind visible wake rows, once the screen draws the chat at its current address.
    pub fn approval_computer(&self) -> Option<ComputerId> {
        let page = self.shown_page()?;
        let source = page.sheet.as_ref()?.computer?;
        (page.at.as_ref()?.computer == Some(source)).then_some(source)
    }

    /// A change to the fleet alone can clear the explanation, without a new message or chat read.
    pub fn admission(&mut self, admission: Option<crate::Admission>) {
        if let Some(shown) = &self.shown
            && let Some(page) = self.pages.iter_mut().find(|page| &page.id == shown)
            && page.facts.admission.as_deref() != admission.as_ref()
        {
            page.facts.admission = admission.map(Into::into);
        }
    }

    /// Make the available approval questions part of the chat's display, without changing its entries or taps.
    pub fn approval_glances(&mut self, glances: crate::ApprovalGlances) {
        if let Some(shown) = &self.shown
            && let Some(page) = self.pages.iter_mut().find(|page| &page.id == shown)
            && page.facts.approvals != glances
        {
            page.facts.approvals = glances;
        }
    }

    /// The sign-in at whose spending limit the shown chat is paused, with the computer that has it. The line at the chat's end can name it,
    /// and only the caller knows [what it's called](Self::sign_in_is_called).
    pub fn paused_at_sign_in(&self) -> Option<(ComputerId, String)> {
        let computer = self.shown_page()?.sheet.as_ref()?.computer?;
        let limit = self.shown_run()?.spend_limit_paused()?;
        let id = limit.id.filter(|_| limit.scope == "sign_in")?;
        Some((computer, id))
    }

    /// What the person calls the sign-in that [`paused_at_sign_in`](Self::paused_at_sign_in) names now. `None` as long as nobody knows it:
    /// then the line speaks of the Fonso's sign-in, and never shows the id.
    pub fn sign_in_is_called(&mut self, name: Option<Arc<str>>, now: Now) {
        let named = self.paused_at_sign_in().zip(name);
        let named = named.map(|((computer, id), name)| NamedSignIn { computer, id, name });
        if self.sign_in != named {
            self.sign_in = named;
            self.draw_at = Some(now.display);
        }
    }

    fn reword_queued_waits(&mut self, now: Now) {
        if self.is_in_front
            && let Some(page) = self.pages.iter_mut().find(|page| page.is_shown())
            && page.list.has_account_candidates()
        {
            let held = held(&self.lists, page.sheet.as_ref());
            page.list.account_waits(
                held,
                self.known.speaker(&page.id),
                now,
                self.zone,
                self.language,
            );
        }
    }

    /* ------------------------------------------------------------ the caller */

    /// The moment at which [`Event::Tick`] is to be handed in, on the clock of the display. None when nothing waits for a
    /// moment.
    pub fn wake_at(&self) -> Option<Millis> {
        let wakes = self.wakes.values();
        let wakes = wakes.map(|at| Millis::try_from(*at).unwrap_or(Millis::MAX) - self.ahead);
        let own = self
            .pages
            .iter()
            .filter_map(|page| page.mine.wake_at(self.ahead));
        let shown = self.shown_page().filter(|_| self.is_in_front);
        let rests = shown.and_then(|page| page.list.rests_at());
        let thinks = shown.and_then(Page::stops_thinking_at);
        let is_off = shown.and_then(|_| self.says_that_it_is_off_at());
        // The names of a batch are known only when it has been made, and they are asked for with the next event.
        let asks =
            shown.filter(|page| page.list.names.is_missing_one() || self.known.is_missing_one());
        let asks = asks.and(self.drawn);
        wakes
            .chain(own)
            .chain(self.own_again_at)
            .chain(self.keep_at.values().copied())
            .chain(self.draw_at)
            .chain(rests)
            .chain(thinks)
            .chain(is_off)
            .chain(self.spend_check_at.filter(|_| shown.is_some()))
            .chain(shown.and_then(|page| page.list.account_wait_at))
            .chain(asks)
            .chain(self.carrier.wake_at())
            .chain(self.behind.wake_at())
            .chain(self.drawing.wake_at())
            .chain(shown.and_then(|_| self.known.questions.wake_at()))
            .chain(self.stands_still_at().map(|(_, at)| at))
            .min()
    }

    /// The page that is shown, if the screen doesn't have all of it.
    pub fn has_news(&self) -> Option<&PageId> {
        let page = self.shown_page()?;
        page.has_news().then_some(&page.id)
    }

    /// The answering computer of the refusal that the open page explains.
    pub fn refusal_at(&self) -> Option<ComputerId> {
        let page = self.shown_page()?;
        page.refusal.as_ref()?;
        page.at.as_ref()?.computer
    }

    /// New names can change the explanation without changing what the chat should read.
    pub fn refusal_names_changed(&mut self) {
        let Some(shown) = self.shown.as_ref() else {
            return;
        };
        if let Some(page) = self.pages.iter_mut().find(|page| page.id == *shown) {
            page.refusal_names_changed();
        }
    }

    /// The open refusal's words, made for the batch going to the screen now.
    pub fn words_for_refusal(
        &self,
        view: &phone_causes::View<'_>,
    ) -> Option<phone_causes::Trouble> {
        self.shown_page()?.refusal.as_ref()?.show(view)
    }

    /// What is new on the shown page. None when there is nothing.
    ///
    /// Whatever happens before it's fetched is in it, so a slow screen gets one batch and never a queue. A batch has at
    /// most 200 rows or 256 KB, and those come first that are nearest to what the person sees.
    pub fn batch(&mut self) -> Option<Batch> {
        let shown = self.shown.as_ref()?;
        let page = self.pages.iter_mut().find(|page| page.id == *shown)?;
        page.batch(&self.known)
    }

    /// Whether this page is there as its computer has it, and nothing of it is on its way. What its rows only name, such as
    /// how a question stands, is worth asking for after that.
    pub fn is_complete(&self, page: &str) -> bool {
        let page = self.pages.iter().find(|its| *its.id == *page);
        page.is_some_and(|page| {
            page.is_sure && !page.sheets().any(|sheet| self.carrier.waits(&sheet.key))
        })
    }

    /// The open page of a step, if something of it has changed since it was fetched the last time. None also when none is
    /// open: then [`Self::is_step_open`] says so.
    ///
    /// It holds no long text, only how long each one is. While a command prints, there's a new one four times a second at
    /// most.
    pub fn step(&mut self) -> Option<Step> {
        let step = self.behind.step.as_mut()?;
        step.has_news().then(|| step.view())
    }

    /// Whether the page of a step is open. A tap on a call that the chat doesn't hold any more opens none, and it closes by
    /// itself when the chat is left.
    pub fn is_step_open(&self) -> bool {
        self.behind.step.is_some()
    }

    /// Lines of a text of the open step, from the one with this number on: at most 200 and at most 64 KB.
    pub fn step_lines(&self, text: TextId, first: u64) -> Option<StepLines> {
        self.behind.step.as_ref()?.lines_from(text, first)
    }

    /// The lines right before the one with this number, for a person who scrolls up.
    pub fn step_lines_before(&self, text: TextId, end: u64) -> Option<StepLines> {
        self.behind.step.as_ref()?.lines_before(text, end)
    }

    /// A text of the open step for the clipboard, up to 256 KB.
    pub fn step_copy(&self, text: TextId) -> Option<Copied> {
        self.behind.step.as_ref()?.copy(text)
    }

    /// A text of the open step as it's held, however long it is. It isn't for the screen.
    pub fn step_text(&self, text: TextId) -> Option<&str> {
        self.behind.step.as_ref()?.text(text)
    }

    /// The same, to be written into a file that the person shares. A change has its signs.
    pub fn step_file(&self, text: TextId) -> Option<std::borrow::Cow<'_, str>> {
        self.behind.step.as_ref()?.whole_text(text)
    }

    /// Whether the open step still has the text that the screen knows by this number ([`Text::number`](crate::Text::number)). Who
    /// asks for its lines a moment too late would get those of another text.
    pub fn has_step_text(&self, text: TextId, number: u64) -> bool {
        (self.behind.step.as_ref()).is_some_and(|step| step.has_text(text, number))
    }

    /// The search, if something of it has changed since it was fetched the last time.
    pub fn search(&mut self) -> Option<Search> {
        let search = self.behind.search.as_mut()?;
        search.has_news().then(|| search.view())
    }

    /// Whether the open step has something to fetch with [`Self::step`].
    pub fn has_news_of_step(&self) -> bool {
        self.behind
            .step
            .as_ref()
            .is_some_and(|step| step.has_news())
    }

    /// Whether the open search has something to fetch with [`Self::search`].
    pub fn has_news_of_search(&self) -> bool {
        (self.behind.search.as_ref()).is_some_and(|search| search.has_news())
    }

    /// Where the chat is that the shown page draws just now. For a moment after its Fonso has gone on in another session it's
    /// still the last one.
    pub fn drawn_at(&self) -> Option<Address> {
        let page = self.shown_page()?;
        let (harness, session) = page.sheet.as_ref()?.key.clone();
        Some(Address {
            computer: page.at.as_ref()?.computer,
            harness,
            session,
        })
    }

    /// The model that the next message in the shown chat would use, and the one that answers for it at the moment, if another one does.
    /// `None` as long as the chat hasn't said it.
    pub fn next_model(&self) -> Option<(&NextModel, Option<&FallbackRound>)> {
        let page = self.shown_page().filter(|page| page.work.is_none())?;
        let sheet = page.sheet.as_ref()?;
        let stands = self.screens.now(&sheet.key)?;
        Some((stands.model.as_ref()?, stands.fallback.as_ref()))
    }

    /// The turn a model choice could affect, and any change that's already waiting.
    pub fn model_change(&self) -> Option<(model_change::Turn, Option<&model_change::ModelChange>)> {
        let page = self.shown_page().filter(|page| page.work.is_none())?;
        let stands = self.screens.now(&page.sheet.as_ref()?.key)?;
        Some((stands.turn_to_change(), stands.model_change.as_ref()))
    }

    /// The model that the Fonso of the shown page answers with next, as its computer says it now. A kept copy can be from yesterday, and
    /// says nothing here.
    pub fn answers_with(&self) -> Option<&NextModel> {
        self.shown_page().filter(|page| page.facts.is_current)?;
        self.next_model().map(|(model, _)| model)
    }

    /// Whether the search is open. While a chat has nothing yet, not even its place, none can be opened over it.
    pub fn is_search_open(&self) -> bool {
        self.behind.search.is_some()
    }

    /// The complete set of currently usable retry offers. A watch ending,
    /// a move or a connection change withdraws the previous selection.
    pub fn retry_offers(&self) -> impl Iterator<Item = (&Address, crate::RetrySelection<'_>)> {
        self.pages.iter().filter_map(|page| {
            let offer = retry_model(&self.lists, &self.computers, page)?;
            Some((page.at.as_ref()?, offer))
        })
    }

    /// Whether something that is open over the chat has news: a step or the search.
    pub fn has_news_behind(&self) -> bool {
        self.has_news_of_step() || self.has_news_of_search()
    }

    /// How many bytes of texts are held for the open step.
    pub fn step_work(&self) -> usize {
        self.behind.step.as_ref().map_or(0, |step| step.work())
    }

    /// A stale retry tap on a listed refusal must not be interpreted as a local outbox command.
    pub fn is_listed_refusal(&self, id: &MessageId) -> bool {
        let Some(page) = self.shown_page().filter(|page| page.work.is_none()) else {
            return false;
        };
        !page.mine.messages().any(|own| own.id == *id)
            && held(&self.lists, page.sheet.as_ref())
                .and_then(|list| list.entry(id.as_str()))
                .is_some_and(|entry| entry.kind == Kind::Person && entry.state == State::Refused)
    }

    /// The complete text for Edit, never the beginning of a long message.
    pub fn refused_elsewhere(&self, id: &MessageId) -> Option<RefusedElsewhere> {
        self.foreign_refusal(id, false)
    }

    /// Recheck the live chat at the tap, even if a stale button is still on screen.
    /// File-only messages have no editable text and can still be retried by id.
    pub fn retry_elsewhere(&self, id: &MessageId) -> Option<RefusedElsewhere> {
        self.foreign_refusal(id, true)
    }

    fn foreign_refusal(&self, id: &MessageId, retry: bool) -> Option<RefusedElsewhere> {
        let page = self.shown_page().filter(|page| page.work.is_none())?;
        if page.mine.messages().any(|own| own.id == *id)
            || page
                .at
                .as_ref()
                .and_then(|at| self.listed_retries.get(at))
                .is_some_and(|ids| ids.contains_key(id) || ids.values().any(|new| new == id))
        {
            return None;
        }
        let sheet = page.sheet.as_ref()?;
        let entry = held(&self.lists, Some(sheet))?.entry(id.as_str())?;
        if entry.kind != Kind::Person || entry.state != State::Refused {
            return None;
        }
        let text = if is_cut(entry) {
            page.mine.rest.whole(entry)?
        } else {
            entry.text().unwrap_or_default()
        };
        let edit = if retry {
            let current = retry_model(&self.lists, &self.computers, page).is_some();
            if !can_retry_refusal(entry, current) {
                return None;
            }
            None
        } else {
            if text.trim().is_empty() || !has_only_words(entry) {
                return None;
            }
            Some(text.to_owned())
        };
        let chat_outbox::Shows::Refused(refusal) =
            chat_outbox::Shows::read("refused", &entry.content)
        else {
            return None;
        };
        let quota = refusal.runner_code.as_deref() == Some("account_limit_exhausted");
        Some(RefusedElsewhere {
            refusal,
            edit,
            written: entry.at_ms,
            at: page
                .at
                .clone()
                .filter(|at| (!quota || (page.is_sure && page.stands)) && key_of(at) == sheet.key),
        })
    }

    /// The stored message that a row of the shown page comes from, for whatever a tap on it leads to. A line that sums up a
    /// stretch of work gives the message that the work begins with.
    pub fn message_of(&self, row: &str) -> Option<&str> {
        let page = self.shown_page()?;
        // What was stopped can only be copied: no message of it is stored that anything could lead to.
        if page.list.is_stopped(row) {
            return None;
        }
        let entry = page.first_entry(self.drawn_of(page)?, row)?;
        held(&self.lists, page.sheet.as_ref())?
            .entry(entry)?
            .message
            .as_deref()
    }

    /// These rows of the shown page are near the screen: those of which some is on it, from the top to the bottom, and those up to a
    /// screen away, the nearest first. Only their code gets colors. It's always the whole list.
    pub fn near(&mut self, on_screen: &[Key], beside: &[Key]) {
        let shown = self.shown.as_ref();
        let page = self.pages.iter_mut().find(|page| Some(&page.id) == shown);
        if let Some(page) = page {
            let rows = on_screen.iter().chain(beside).cloned();
            page.list.names.colors.near(rows.collect());
        }
    }

    /// The next piece of code whose colors are wanted, for a thread that may take its time. There's none until the last one has its end
    /// by [`colored`](Self::colored), so whatever has become more important meanwhile comes first, and what nobody sees any more never comes.
    pub fn take_code(&mut self) -> Option<ToColor> {
        if self.coloring.is_some() || !self.is_in_front {
            return None;
        }
        let shown = self.shown.clone()?;
        let page = self.pages.iter_mut().find(|page| page.id == shown)?;
        let (language, text) = page.list.next_code()?;
        self.last_number += 1;
        let code = ToColor {
            number: Number(self.last_number),
            language,
            text,
        };
        self.coloring = Some((shown, code.clone()));
        Some(code)
    }

    /// The colors of the piece with this number, as [`Style::Ink`](phone_words::Style::Ink)s over its words. None at all is an answer,
    /// too: for a language that nobody knows, and when it couldn't be done. Then it isn't asked for again.
    pub fn colored(&mut self, number: Number, inks: Vec<phone_words::Styled>) {
        let Some((page, code)) = self.coloring.take_if(|(_, its)| its.number == number) else {
            return;
        };
        let ToColor { language, text, .. } = code;
        if let Some(page) = self.pages.iter_mut().find(|its| its.id == page) {
            page.list.colored(language, text, inks);
        }
    }

    /// "Show all": what a row of the shown page has now, or a block in it, to be read with all of its lines, rows and blocks. `None` when
    /// the row or the block has gone meanwhile, and for a block of which nothing is left out.
    pub fn whole(&self, row: &str, what: &AllOf) -> Option<RowCopy> {
        self.shown_page()?.list.copy(row, what)
    }

    /// How many cards of tools were made since the start. For the tests, which count the work.
    pub fn cards_made(&self) -> u64 {
        self.drawing.made()
    }

    /// How many chats are held in memory.
    pub fn held(&self) -> usize {
        let chats = self.pages.iter().flat_map(Page::sheets);
        let chats: BTreeSet<&ChatKey> = chats.map(|sheet| &sheet.key).collect();
        chats.len()
    }

    /// How many entries are held of the shown chat.
    pub fn entries(&self) -> usize {
        let page = self.shown_page();
        let held = page.and_then(|page| held(&self.lists, page.sheet.as_ref()));
        held.map_or(0, |held| {
            let runs = held.runs(alfonso_chat::list::shared::View::Full);
            runs.iter().map(|run| run.entries.len()).sum()
        })
    }

    /// What the rows of the shown page have cost so far.
    pub fn work(&self) -> Work {
        self.shown_page()
            .map(|page| page.list.work)
            .unwrap_or_default()
    }

    /// The shown page as a screen would have it that has fetched everything.
    pub fn rows(&self) -> Vec<crate::Row> {
        self.shown_page()
            .map(|page| page.list.whole())
            .unwrap_or_default()
    }

    /// The shown page made from the top, and whether its dates use the same list revision as the drawn page.
    #[cfg(feature = "counts")]
    pub fn rows_from_the_top(&self) -> Option<(Vec<crate::Row>, bool)> {
        let page = self.shown_page()?;
        let draft = draft(&self.lists, &self.screens, page.sheet.as_ref())?;
        // The computer can report delivery while the page still shows the waiting row until its
        // next draw. Rebuilding with the new entry dates would mix two revisions.
        Some((
            page.rows_from_the_top(draft, self.known.speaker(&page.id), self.zone),
            page.list.moments_are_current(draft.held),
        ))
    }

    fn shown_page(&self) -> Option<&Page> {
        shown(&self.pages, self.shown.as_ref())
    }

    fn drawn_of(&self, page: &Page) -> Option<&alfonso_chat::list::screens::Drawn> {
        self.screens.of(page.sheet.as_ref()?.screen)
    }
}

/// A separate text read does not recover the sending device's attachments.
fn has_only_words(entry: &Entry) -> bool {
    entry.content.get("parts").is_none_or(|parts| {
        parts.as_array().is_some_and(|parts| {
            parts
                .iter()
                .all(|part| part.get("type").and_then(Value::as_str) == Some("text"))
        })
    })
}

fn chat_language(language: sentences::Language) -> sentences::Language {
    if chat_words::has(language) {
        language
    } else {
        sentences::Language::English
    }
}

/// The person's time zone by its name, such as `Europe/Madrid`. It's asked for each time, because it can change while the app lives.
fn zone_name(zone: Zone) -> String {
    let name = match zone {
        Zone::Utc => None,
        Zone::Local => iana_time_zone::get_timezone().ok(),
    };
    name.unwrap_or_else(|| "UTC".to_owned())
}

fn reserve_rows(page: &mut Page, pending: &HashMap<Address, BTreeMap<MessageId, MessageId>>) {
    let ids = page
        .at
        .as_ref()
        .and_then(|at| pending.get(at))
        .cloned()
        .unwrap_or_default();
    page.list.set_retrying(
        ids.keys()
            .chain(ids.values())
            .map(|id| own::key_of(id.as_str()))
            .collect(),
    );
    page.mine.set_retry_pairs(ids);
}

fn shown<'a>(pages: &'a [Page], page: Option<&PageId>) -> Option<&'a Page> {
    let page = page?;
    pages.iter().find(|its| its.id == *page)
}

fn held<'a>(lists: &'a Lists, sheet: Option<&Sheet>) -> Option<&'a Held> {
    lists.of(&sheet?.key).map(Follow::held)
}

/// A selection from a saved page, even one that still names the same
/// computer, cannot authorize replacing a message in a new session.
fn retry_model<'a>(
    lists: &'a Lists,
    computers: &BTreeMap<ComputerId, Computer>,
    page: &Page,
) -> Option<crate::RetrySelection<'a>> {
    let at = page.at.as_ref()?;
    let computer = computers.get(&at.computer?)?;
    if !computer.retry_available
        || computer.refuses_phone
        || !page.stands
        || page.coming.is_some()
        || !page.is_sure
        || page.work.is_some()
    {
        return None;
    }
    // The sheet already owns a list key, but it can still draw the chat the Fonso left.
    let sheet = page.sheet.as_ref().filter(|sheet| {
        sheet.computer == at.computer && sheet.key.0 == at.harness && sheet.key.1 == at.session
    })?;
    let chat = &lists.of(&sheet.key)?.held().chat()?.content;
    if chat.get("sender")?.get("retryUnsent")?.as_bool() != Some(true) {
        return None;
    }
    let model = chat.get("model")?;
    fn word(value: &Value) -> Option<&str> {
        value.as_str().filter(|s| !s.trim().is_empty())
    }
    let optional = |value| match value {
        None => Some(None),
        Some(v) => Some(Some(word(v)?)),
    };
    Some(crate::RetrySelection {
        provider: word(model.get("provider")?)?,
        model: word(model.get("model")?)?,
        variant: optional(model.get("variant"))?,
        service_tier: optional(chat.get("serviceTier"))?,
    })
}

/// A copy restored from storage, or the chat the page is moving away from, cannot answer for the outbox.
fn live_own_list<'a>(lists: &'a Lists, page: &Page) -> Option<&'a Held> {
    let at = page.at.as_ref()?;
    if page.work.is_some() || !page.is_sure {
        return None;
    }
    lists.of(&key_of(at)).map(Follow::held)
}

/// What the rows of a page are made from.
fn draft<'a>(lists: &'a Lists, screens: &'a Screens, sheet: Option<&Sheet>) -> Option<Draft<'a>> {
    Some(Draft {
        drawn: screens.of(sheet?.screen)?,
        held: held(lists, sheet),
    })
}

/// What the pages over the chat read of it.
fn source<'a>(
    lists: &'a Lists,
    screens: &'a Screens,
    known: &'a Known,
    page: &'a Page,
    (now, zone, language): (i64, Zone, sentences::Language),
) -> Option<Source<'a>> {
    let sheet = page.sheet.as_ref()?;
    let drawn = screens.of(sheet.screen);
    Some(Source {
        held: held(lists, Some(sheet))?,
        revision: page.revision_of_list,
        place: spot(&sheet.part),
        parts: drawn.map(|drawn| drawn.shown().making().parts()),
        at: page.at.as_ref(),
        speaker: known.speaker(&page.id),
        work: page.work.as_ref(),
        known,
        now,
        zone,
        language,
    })
}

/// Why nothing new comes, if that is so.
fn why(follow: &Follow, computer: Option<&str>, language: sentences::Language) -> Option<Shows> {
    let of = |failure| Why::of(failure, computer, language);
    let refused = follow.refused().map(|failure| Shows::Closed(of(failure)));
    refused.or_else(|| Some(Shows::Trouble(of(follow.trouble()?))))
}

/// What a refusal means to everything but the chat's own list, such as the page of a step or the search. They take a refusal as the last word
/// of the service. A computer that is being brought back from a backup is only out of reach for a while, so they ask again.
fn for_what_stands_beside(failure: Failure) -> Failure {
    if held_for_restore(&failure) {
        Failure::RouteDead
    } else {
        failure
    }
}

/// Whether this answer has the entry of the chat itself.
fn has_its_entry(body: &[u8]) -> bool {
    wire::answer(body).is_ok_and(|answer| answer.entries.iter().any(|its| its.kind == Kind::Chat))
}
