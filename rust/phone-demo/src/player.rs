//! The world and the phone's connections to it, without a thread and without a clock.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_core::phone_chat::Number as ChatNumber;
use phone_core::phone_feature::Failure;
use phone_core::{
    Announced, Call, ChangeEnd, ChatOrder, ChatRefusal, ChatReport, Command, LibraryStore, LinkId,
    Millis, NotRun, Order, Refusal, Report, Said, SessionId, WatchEnd, WatchId,
};
use phone_wire::services::{
    CLAUSTRUM, COLLICULUS, PREFRONTAL, SECRET_COPIES, ServiceWords, WORKER_CONTROL,
};
use serde_json::Value;

use crate::account::{Account, Invented};
use crate::computer::{Due, News, NoAnswer, State};
use crate::model_changes::ModelChanges;
#[cfg(feature = "test-world")]
use crate::test_world::long::{Diary, Long};
#[cfg(feature = "test-world")]
use crate::test_world::{LeaveScript, RemovalScript};
use crate::track::{Event, Track};
use crate::worker::Worker;
use crate::world::World;

const PREPARE: &str = "media.prepare";

/// How the world is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// One moment of the story, and nothing happens. For pictures.
    Still,
    /// Exactly as written. For the demo, for tests and for looking at.
    Story,
    /// The story with other pauses, and computers that can't be reached now and then. The same number gives the same run.
    Chance(u64),
    /// The story for a phone without an account. Any address and any code signs it in, and each text that is scanned or pasted
    /// pairs the next computer. Only the test world can be played so.
    Empty,
    /// Another world, made for measuring: thirty Fonsos, and a chat of ten thousand messages. Nothing happens in it by itself.
    #[cfg(feature = "test-world")]
    Long,
}

impl Way {
    /// Reads `still`, `story`, `empty`, `long` or `chance:7`.
    pub fn read(text: &str) -> Option<Self> {
        match text {
            "still" => Some(Self::Still),
            "story" => Some(Self::Story),
            "empty" => Some(Self::Empty),
            #[cfg(feature = "test-world")]
            "long" => Some(Self::Long),
            _ => text.strip_prefix("chance:")?.parse().ok().map(Self::Chance),
        }
    }
}

struct Link {
    computer: usize,
    session: Option<SessionId>,
}

struct Watch {
    session: SessionId,
    /// As the index writes it.
    call: String,
}

/// Whose page something is for.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Page {
    /// An open chat.
    Chat,
    /// One of the pages that the core carries without knowing them.
    Feature,
}

impl Page {
    fn report(self, report: ChatReport) -> Report {
        match self {
            Self::Chat => Report::Chat(report),
            Self::Feature => Report::Feature(report),
        }
    }
}

/// The keeper of the lists and the pages count their watches apart from each other.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Watcher {
    Keeper(WatchId),
    Page(Page, ChatNumber),
}

impl Watcher {
    fn notice(self, body: Vec<u8>) -> Report {
        match self {
            Self::Keeper(watch) => Report::Notice(watch, body),
            Self::Page(page, number) => page.report(ChatReport::Notice(number, body)),
        }
    }
}

/// Something that arrives at the phone. What belongs to a session doesn't when that is over.
struct Arrival {
    session: Option<SessionId>,
    report: Report,
}

/// One run of a world. It keeps the contract of [`phone_core::Driver`], but whoever has it says what time it is.
///
/// All moments in its functions are counted in milliseconds from the beginning of the world.
pub struct Player {
    world: World,
    worker: Option<Worker>,
    model_changes: Option<ModelChanges>,
    way: Way,
    account: Box<dyn Account>,
    states: Vec<State>,
    /// Chance has cut the connection to this computer.
    cut: Vec<bool>,
    tracks: Vec<Track>,
    links: BTreeMap<LinkId, Link>,
    watches: BTreeMap<Watcher, Watch>,
    /// What is on its way to the phone, by its moment and then in the order of sending.
    arrivals: BTreeMap<(Millis, u64), Arrival>,
    last_arrival: u64,
    last_session: u64,
    /// The number of the last call of all.
    last_call: u64,
    /// Everything that was asked for and isn't in the world.
    not_offered: BTreeSet<String>,
    /// When the person has posted what stands in the index. `None` when that's done.
    posts_at: Option<Millis>,
    /// What the world for measuring has beside its files.
    #[cfg(feature = "test-world")]
    long: Option<Long<Watcher>>,
}

impl Player {
    /// A demo of this world, at its beginning.
    pub fn new(world: World) -> Self {
        Self::with(world, Way::Story, Box::new(Invented::default()))
    }

    /// The test world. It has an account's service that takes everybody.
    #[cfg(feature = "test-world")]
    pub fn test_world(way: Way) -> Self {
        Self::test_world_with_leaving(way, Vec::new())
    }

    /// The test world with one script entry per fresh removal preparation, then ordinary successful reviews.
    #[cfg(feature = "test-world")]
    pub fn test_world_with_leaving(way: Way, leave: Vec<LeaveScript>) -> Self {
        if way == Way::Long {
            // For tests, which have no file for it and begin at a time of their own.
            return Self::long_with_leaving(Diary::new(LONG_BEGINS), LONG_BEGINS, leave);
        }
        Self::of_test_world(way, leave, Vec::new())
    }

    /// The test world with one script entry for each fresh question about removing a computer from the account. Behind them, everything
    /// goes as [`RemovalScript::default`] says, except with the "Old laptop", whose first answer gets lost.
    #[cfg(feature = "test-world")]
    pub fn test_world_with_removals(way: Way, removals: Vec<RemovalScript>) -> Self {
        Self::of_test_world(way, Vec::new(), removals)
    }

    #[cfg(feature = "test-world")]
    fn of_test_world(way: Way, leave: Vec<LeaveScript>, removals: Vec<RemovalScript>) -> Self {
        let world = World::test_world();
        let is_empty = way == Way::Empty;
        let account = crate::test_world::Entrance::new(is_empty, leave, removals, world.began);
        Self::with(world, way, Box::new(account))
    }

    /// The world for measuring, as it was left when the app ended. `now` is the time of day.
    #[cfg(feature = "test-world")]
    pub fn long(diary: Diary, now: Millis) -> Self {
        Self::long_with_leaving(diary, now, Vec::new())
    }

    #[cfg(feature = "test-world")]
    fn long_with_leaving(diary: Diary, now: Millis, leave: Vec<LeaveScript>) -> Self {
        let (world, long) = Long::new(diary, now);
        let account = crate::test_world::Entrance::new(false, leave, Vec::new(), world.began);
        let mut player = Self::with(world, Way::Long, Box::new(account));
        player.long = Some(long);
        player
    }

    /// Something that somebody orders from outside: a reply by its name, or `stop`. `false` when it can't be done now.
    #[cfg(feature = "test-world")]
    pub fn plays(&mut self, name: &str, now: Millis) -> bool {
        self.happens(now);
        let time = self.time_of_day(now);
        let Some(heard) = self.long.as_mut().and_then(|long| long.plays(name, time)) else {
            return false;
        };
        self.are_heard(heard, now);
        true
    }

    /// Notices for watches of the world for measuring.
    #[cfg(feature = "test-world")]
    fn are_heard(&mut self, heard: Vec<(Watcher, Vec<u8>)>, now: Millis) {
        for (watcher, body) in heard {
            if let Some(session) = self.watches.get(&watcher).map(|its| its.session) {
                self.reply(Some(session), watcher.notice(body), now);
            }
        }
    }

    /// How long what a watch begins with needs to the phone. In a world as `FORMAT.md` has it it's there at once. In the one for measuring it needs as
    /// long as a reply: otherwise a chat that is read from its computer would show as early as one that the phone has kept.
    fn opening_takes(&self) -> Millis {
        #[cfg(feature = "test-world")]
        if self.long.is_some() {
            return self.world.delay;
        }
        0
    }

    fn with(world: World, way: Way, account: Box<dyn Account>) -> Self {
        let computers = 0..world.computers.len();
        let mut player = Self {
            states: (computers.clone())
                .map(|at| State::new(&world, at))
                .collect(),
            cut: vec![false; computers.len()],
            tracks: computers.map(|at| Track::new(&world, at, way)).collect(),
            worker: world.has_worker.then(|| Worker::new(world.began)),
            model_changes: world.has_worker.then(|| ModelChanges::new(world.began)),
            world,
            way,
            account,
            links: BTreeMap::new(),
            watches: BTreeMap::new(),
            arrivals: BTreeMap::new(),
            last_arrival: 0,
            last_session: 0,
            last_call: 0,
            not_offered: BTreeSet::new(),
            posts_at: None,
            #[cfg(feature = "test-world")]
            long: None,
        };
        // Everything up to here has happened before the phone has looked for the first time.
        let first = if way == Way::Still {
            player.world.still_at
        } else {
            0
        };
        player.happens(first);
        if way == Way::Still {
            player.tracks.clear();
        }
        player
    }

    /// The world that is played.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// A core has the world from now on, and this is its store. The first thing that it hears is how the phone stands with its
    /// account.
    pub fn begins(&mut self, library: Arc<LibraryStore>, now: Millis) {
        self.is_left();
        let reports = self
            .account
            .begins(library.clone(), &self.world.membership());
        let is_paired = |report: &Report| matches!(report, Report::Membership(_));
        if reports.iter().any(is_paired) {
            self.world.phone = library.own_fingerprint().ok().flatten();
            // The phone has to know its computers first.
            self.posts_at = Some(now + self.world.delay);
        }
        for report in reports {
            self.tell(None, report, now);
        }
    }

    /// What the person has done before anybody looks, once the phone knows its computers. To be given to the core that has the world.
    pub fn done_before(&mut self, now: Millis) -> Vec<Command> {
        let is_due = self.posts_at.take_if(|at| *at <= now).is_some();
        if is_due {
            self.world.done_before()
        } else {
            Vec::new()
        }
    }

    /// The world's own time of day at this moment. In a picture it stands still.
    pub fn time_of_day(&self, now: Millis) -> Millis {
        self.world.began
            + if self.way == Way::Still {
                self.world.still_at
            } else {
                now
            }
    }

    /// What a computer answers to a call, by its place in the order of pairing. It counts as a call like any other.
    pub fn call(&mut self, computer: usize, call: &Call, now: Millis) -> Result<Vec<u8>, NoAnswer> {
        self.happens(now);
        self.is_called(computer, call, now)
    }

    /// The calls and watches so far that the world doesn't offer, as its index would write them. A page has a way for each of them.
    /// Whoever writes a world can see here what is missing.
    pub fn not_offered(&self) -> &BTreeSet<String> {
        &self.not_offered
    }

    /// Takes an order of the core.
    pub fn take(&mut self, order: Order, now: Millis) {
        // Before a call gets its answer, everything has happened that was due, also at this very moment.
        self.happens(now);
        match order {
            // A phone that says where it is, or that something isn't needed any more, changes nothing here.
            Order::Account(_)
            | Order::CheckAccount
            | Order::ForgetReading(_)
            | Order::ForgetLook(_)
            | Order::WithdrawChange(_)
            | Order::ForgetWeb(_)
            | Order::Network { .. }
            | Order::AppVersion(_)
            | Order::Named(_)
            | Order::SignLeaving(..)
            | Order::StopDeparting(_) => {}
            // No computer was ever removed here.
            Order::Depart(number) => self.reply(None, Report::Departed(number), now),
            // These computers have no vault, and none of their sessions is quantum-safe, so nobody orders it.
            Order::ReadSecrets { session, .. } => {
                self.reply(None, Report::Secrets(session, None), now);
            }
            // Nothing is sent to anybody.
            Order::Post { post, .. } => self.reply(None, Report::Posted(post, None), now),
            Order::ReportContent(order) => self.reply(
                None,
                Report::ContentReported(order.command, phone_core::ReportStatus::Failed),
                now,
            ),
            order @ (Order::Devices(_)
            | Order::Removing(_)
            | Order::Adding(_)
            | Order::Deleting(_)
            | Order::Route(_)
            | Order::Joining(_)
            | Order::Proof { .. }
            | Order::MembersChanged
            | Order::PrepareLeave(_)
            | Order::ForgetLeave(_)
            | Order::ConfirmLeave(_)) => {
                let all = self.world.membership();
                let had_vaults = self.account.has_vaults();
                for report in self.account.take(order, &all, now) {
                    self.reply(None, report, now);
                }
                if self.account.has_vaults() != had_vaults {
                    self.vaults_are_others(now);
                }
            }
            Order::Chat(order) => self.take_for_a_page(Page::Chat, order, now),
            Order::Feature(order) => self.take_for_a_page(Page::Feature, order, now),
            // Nobody on the web is asked. A world has no page of the web either, so the app says that the catalog can't be reached.
            Order::Web { number, .. } => {
                self.reply(None, Report::Web(number, Err(Failure::Lost)), now);
            }
            Order::Change {
                change,
                computer,
                call,
                ..
            } => {
                let end = match self.reached(computer.as_str()) {
                    Some(at) => match self.is_called(at, &call, now) {
                        Ok(body) => ChangeEnd::Ran(Said::Body(body)),
                        Err(NoAnswer::NotOffered) => ChangeEnd::DidNotRun(NotRun::NotOffered),
                        Err(NoAnswer::NotReady) => ChangeEnd::DidNotRun(NotRun::NotReady),
                    },
                    None => ChangeEnd::DidNotRun(NotRun::NoConnection),
                };
                self.reply(None, Report::ChangeEnded(change, end), now);
            }
            Order::LookInSession {
                look,
                computer,
                session,
                call,
                ..
            } if (call.service, call.operation) == (COLLICULUS, PREPARE) => {
                let here = self
                    .computer_in(session)
                    .is_some_and(|at| self.at(computer.as_str()) == Some(at));
                let answer = here.then(|| Said::Body(b"{}".to_vec()));
                self.reply(
                    None,
                    Report::Looked(look, answer, here.then_some(session)),
                    now,
                );
            }
            // A recorded reply cannot establish which authenticated session answered. A vault answers from its own state.
            Order::LookInSession {
                look,
                session,
                call,
                ..
            } => {
                let body = self.vault_says(session, &call, now);
                let from = body.is_some().then_some(session);
                self.reply(None, Report::Looked(look, body.map(Said::Body), from), now);
            }
            Order::Look {
                look,
                computer,
                call,
                ..
            }
            | Order::Fetch {
                look,
                computer,
                call,
                ..
            } => {
                let at = self.reached(computer.as_str());
                let body = at.and_then(|at| self.is_called(at, &call, now).ok());
                self.reply(None, Report::Looked(look, body.map(Said::Body), None), now);
            }
            Order::Connect { link, computer } => {
                if let Some(computer) = self.at(computer.as_str()) {
                    let link_to = Link {
                        computer,
                        session: None,
                    };
                    self.links.insert(link, link_to);
                    self.dial(link, now);
                }
            }
            Order::Disconnect(link) => {
                if let Some(Link {
                    session: Some(session),
                    ..
                }) = self.links.remove(&link)
                {
                    self.watches.retain(|_, watch| watch.session != session);
                }
            }
            Order::Check(link) => match self.links.get(&link) {
                Some(Link {
                    session: Some(session),
                    ..
                }) => {
                    self.reply(Some(*session), Report::LinkAlive(link), now);
                }
                Some(_) => self.dial(link, now),
                None => {}
            },
            Order::OpenWatch {
                watch,
                session,
                call,
            } => {
                let watcher = Watcher::Keeper(watch);
                if self.opens(watcher, session, &call, now) == Some(false) {
                    let report = Report::WatchEnded(watch, WatchEnd::NotAllowed);
                    self.reply(Some(session), report, now);
                }
            }
            Order::CloseWatch(watch) => {
                self.watches.remove(&Watcher::Keeper(watch));
            }
            Order::Read {
                reading,
                session,
                calls,
                ..
            } => {
                let Some(computer) = self.computer_in(session) else {
                    return;
                };
                let answers = calls.iter().map(|call| self.is_called(computer, call, now));
                let bodies: Result<Vec<_>, _> = answers.collect();
                let report = match bodies {
                    Ok(bodies) => Report::Answered(reading, bodies),
                    Err(NoAnswer::NotOffered) => {
                        Report::Refused(reading, Refusal::NotAllowed, NOT_OFFERED.into(), None)
                    }
                    Err(NoAnswer::NotReady) => {
                        Report::Refused(reading, Refusal::NotNow, NOT_READY.into(), None)
                    }
                };
                self.reply(Some(session), report, now);
            }
        }
    }

    /// Whoever has a page of its own counts its calls and watches apart from the others, and all else is the same.
    fn take_for_a_page(&mut self, page: Page, order: ChatOrder, now: Millis) {
        // The words of the services themselves, so that a page takes it for what it is.
        let no = |code: &str| ChatRefusal::Service {
            code: code.into(),
            message: String::new(),
            detail: None,
        };
        match order {
            ChatOrder::Call {
                number,
                session,
                call,
                ..
            } => {
                let Some(computer) = self.computer_in(session) else {
                    return;
                };
                let answer = self.is_called(computer, &call, now);
                let answer = answer.map_err(|why| match why {
                    NoAnswer::NotOffered => no(NOT_OFFERED),
                    NoAnswer::NotReady => no(NOT_READY),
                });
                let report = page.report(ChatReport::Answered(number, answer));
                self.reply(Some(session), report, now);
            }
            ChatOrder::Watch {
                number,
                session,
                call,
                ..
            } => {
                let watcher = Watcher::Page(page, number);
                if self.opens(watcher, session, &call, now) == Some(false) {
                    let report = ChatReport::WatchEnded(number, Err(no(NOT_OFFERED)));
                    self.reply(Some(session), page.report(report), now);
                }
            }
            ChatOrder::Close(number) => _ = self.watches.remove(&Watcher::Page(page, number)),
            // A call has reached the computer in the moment in which it was made, so there's nothing to take back.
            ChatOrder::Forget(_) | ChatOrder::TakeBack(_) => {}
        }
    }

    /// Opens a watch. `None` when its session is over, and `Some(false)` when the computer doesn't offer it.
    fn opens(
        &mut self,
        watcher: Watcher,
        session: SessionId,
        call: &Call,
        now: Millis,
    ) -> Option<bool> {
        let computer = self.computer_in(session)?;
        let time = self.time_of_day(now);
        #[cfg(feature = "test-world")]
        let long = (self.long.as_mut()).and_then(|long| long.opens(computer, call, watcher, time));
        #[cfg(not(feature = "test-world"))]
        let long: Option<Vec<u8>> = None;
        let call = self.world.asked(call).call;
        let opening = long.map(|body| vec![body]);
        let opening = opening.or_else(|| self.states[computer].opening(&self.world, &call, time));
        let Some(opening) = opening else {
            self.not_offered.insert(call);
            return Some(false);
        };
        if let Watcher::Page(page, number) = watcher {
            let stands = page.report(ChatReport::WatchStands(number));
            self.tell(Some(session), stands, now);
        }
        let there = now + self.opening_takes();
        for mut body in opening {
            if computer == 0
                && let Some(models) = &self.model_changes
            {
                models.opening(&call, &mut body);
            }
            self.tell(Some(session), watcher.notice(body), there);
        }
        self.watches.insert(watcher, Watch { session, call });
        Some(true)
    }

    /// Lets the world go on until now. Returns what has arrived at the phone, in its order.
    pub fn run(&mut self, now: Millis) -> Vec<Report> {
        self.happens(now);
        let all = self.world.membership();
        for report in self.account.run(&all, now) {
            self.reply(None, report, now);
        }
        let mut arrived = Vec::new();
        while let Some(first) = self.arrivals.first_entry()
            && first.key().0 <= now
        {
            let Arrival { session, report } = first.remove();
            if session.is_none_or(|session| self.computer_in(session).is_some()) {
                arrived.push(report);
            }
        }
        arrived
    }

    /// When [`run`](Self::run) has something to do although no order comes.
    pub fn wake_at(&self) -> Option<Millis> {
        let arrival = self.arrivals.keys().next().map(|(at, _)| *at);
        #[cfg(feature = "test-world")]
        let arrival = {
            let long = self.long.as_ref().and_then(Long::due);
            arrival
                .into_iter()
                .chain(long.map(|at| at - self.world.began))
                .min()
        };
        self.tracks
            .iter()
            .filter_map(Track::due)
            .chain(self.next_that_follows().map(|((due, _), _)| due))
            .chain(arrival)
            .chain(self.account.wake_at())
            .chain(self.posts_at)
            .min()
    }

    /// The core is gone, with everything that it has opened. The world stays.
    pub fn is_left(&mut self) {
        self.links.clear();
        self.watches.clear();
        self.arrivals.clear();
        self.world.phone = None;
        self.account.is_left();
    }

    fn at(&self, key: &str) -> Option<usize> {
        let mut computers = self.world.computers.iter();
        computers.position(|its| its.key == key)
    }

    /// The computer with this key, if it can be reached.
    fn reached(&self, key: &str) -> Option<usize> {
        self.at(key).filter(|at| self.can_be_reached(*at))
    }

    fn is_called(&mut self, at: usize, call: &Call, now: Millis) -> Result<Vec<u8>, NoAnswer> {
        self.last_call += 1;
        let (time, number) = (self.time_of_day(now), self.last_call);
        if at == 0
            && let Some(models) = &mut self.model_changes
            && let Some((answer, watch)) = models.call(call, time)
        {
            if let Some((watch, body)) =
                watch.and_then(|watch| Some((watch, models.notice(watch, time)?)))
            {
                self.tell_the_watches(at, &vec![(watch.to_owned(), body)], now);
            }
            return Ok(answer);
        }
        if at == 0
            && let Some(worker) = &mut self.worker
            && let Some(answer) = worker.call(call, time)
        {
            return Ok(answer);
        }
        #[cfg(feature = "test-world")]
        if let Some(body) = (self.long.as_mut()).and_then(|long| long.answers(at, call, time)) {
            return Ok(body);
        }
        let asked = self.world.asked(call);
        let name = asked.call.clone();
        let (mut answer, news) = self.states[at].is_called(&self.world, asked, time, number);
        if at == 0
            && let Some(worker) = &self.worker
            && let Ok(body) = &mut answer
        {
            worker.add_to_details(&name, body);
        }
        if at == 0
            && let Some(models) = &self.model_changes
            && let Ok(body) = &mut answer
        {
            models.details(&name, body);
        }
        self.tell_the_watches(at, &news, now);
        if answer == Err(NoAnswer::NotOffered) {
            self.not_offered.insert(name);
        }
        answer
    }

    /// Everybody who watches one of these operations hears what is new.
    fn tell_the_watches(&mut self, at: usize, notices: &News, now: Millis) {
        let mut news = Vec::new();
        for (call, body) in notices {
            let mut body = body.clone();
            if at == 0
                && let Some(models) = &mut self.model_changes
            {
                models.told(call, &mut body);
            }
            for (watcher, its) in &self.watches {
                if its.call == *call && self.computer_in(its.session) == Some(at) {
                    news.push((its.session, watcher.notice(body.clone())));
                }
            }
        }
        for (session, report) in news {
            self.tell(Some(session), report, now);
        }
    }

    /// The next part that follows from what the person has done: when and by which number, and at which computer.
    fn next_that_follows(&self) -> Option<(Due, usize)> {
        if self.way == Way::Still {
            return None;
        }
        let states = self.states.iter().enumerate();
        let due = states.filter_map(|(at, state)| Some((state.due(&self.world)?, at)));
        let ((due, number), at) = due.min()?;
        Some(((due - self.world.began, number), at))
    }

    fn happens(&mut self, now: Millis) {
        loop {
            // Several computers can have something due. What comes first happens first, so that a late look changes nothing. At
            // the same moment, the steps go before what follows from the person, and each in its order.
            let tracks = self.tracks.iter().enumerate();
            let step = tracks.filter_map(|(at, track)| Some((track.due()?, track.number(), at)));
            let step = step.min().filter(|(due, ..)| *due <= now);
            let follows = (self.next_that_follows()).filter(|((due, _), _)| *due <= now);
            match (step, follows) {
                (Some((due, _, at)), follows)
                    if follows.is_none_or(|((later, _), _)| due <= later) =>
                {
                    let Some(event) = self.tracks[at].next(due) else {
                        break;
                    };
                    self.happens_to(at, event, due);
                }
                (_, Some(((due, number), at))) => {
                    let due_at = (self.world.began + due, number);
                    let news = self.states[at].goes_on(&self.world, due_at);
                    self.tell_the_watches(at, &news, due);
                }
                _ => break,
            }
        }
        #[cfg(feature = "test-world")]
        if let Some(mut long) = self.long.take() {
            let time = self.time_of_day(now);
            let heard = long.goes_on(time, |watcher| self.watches.contains_key(watcher));
            self.long = Some(long);
            self.are_heard(heard, now);
        }
    }

    fn happens_to(&mut self, at: usize, event: Event, now: Millis) {
        let was = self.can_be_reached(at);
        let mut notices = News::new();
        let mut restarts = false;
        match event {
            Event::Cut(is_cut) => self.cut[at] = is_cut,
            Event::Step(number) => {
                let step = &self.world.steps[number];
                restarts = step.restarts;
                let time = self.world.began + now;
                let nobody = &Value::Null;
                notices = self.states[at].happens(&self.world, &step.effects, nobody, time);
            }
        }
        let is = self.can_be_reached(at);
        if is {
            self.tell_the_watches(at, &notices, now);
        }
        let links = self.links.iter().filter(|(_, link)| link.computer == at);
        for link in links.map(|(link, _)| *link).collect::<Vec<_>>() {
            if is && !was {
                self.dial(link, now);
            } else if was && !is {
                if restarts {
                    self.tell(None, Report::Restarting(link), now);
                }
                self.lose(link, now);
            }
        }
    }

    fn can_be_reached(&self, at: usize) -> bool {
        self.states[at].reachable && !self.cut[at]
    }

    fn dial(&mut self, link: LinkId, now: Millis) {
        let Some(its) = self.links.get(&link) else {
            return;
        };
        if its.session.is_some() || !self.can_be_reached(its.computer) {
            return;
        }
        self.last_session += 1;
        let session = SessionId(self.last_session);
        let computer = its.computer;
        if let Some(its) = self.links.get_mut(&link) {
            its.session = Some(session);
        }
        self.reply(Some(session), Report::SessionUp(link, session), now);
        self.announces(session, computer, now);
        let words = self.words(computer);
        if !words.is_empty() {
            self.reply(Some(session), Report::ServiceWords(session, words), now);
        }
    }

    /// What this computer offers the phone.
    fn announces(&mut self, session: SessionId, computer: usize, now: Millis) {
        #[cfg(not(feature = "test-world"))]
        let vault: [&str; 0] = [];
        #[cfg(feature = "test-world")]
        let vault = crate::test_world::removing::VAULT_CALLS;
        let vault = vault.into_iter().filter(|_| self.account.has_vaults());
        let announced = Announced {
            offers: (self.world).offers(
                computer,
                vault
                    .map(|call| (CLAUSTRUM, call))
                    .chain([(COLLICULUS, PREPARE)]),
            ),
            reviews_presence: false,
            marks_presence: false,
            words_presence: false,
            is_quantum_safe: false,
        };
        self.reply(Some(session), Report::Offers(session, announced), now);
    }

    fn words(&self, computer: usize) -> ServiceWords {
        let mut words = ServiceWords::new();
        if self.world.has_worker && computer == 0 {
            words.insert(PREFRONTAL.into(), [WORKER_CONTROL.into()].into());
        }
        if self.account.has_vaults() {
            words.insert(CLAUSTRUM.into(), [SECRET_COPIES.into()].into());
        }
        words
    }

    /// The computers have a vault from now on, or none any more.
    fn vaults_are_others(&mut self, now: Millis) {
        let links = self.links.values();
        let sessions = links.filter_map(|link| Some((link.session?, link.computer)));
        for (session, computer) in sessions.collect::<Vec<_>>() {
            self.announces(session, computer, now);
            let words = Report::ServiceWords(session, self.words(computer));
            self.reply(Some(session), words, now);
        }
    }

    /// The answer of a vault, if this computer has one and the phone has just this session with it.
    #[cfg(feature = "test-world")]
    fn vault_says(&self, session: SessionId, call: &Call, now: Millis) -> Option<Vec<u8>> {
        let is_there = self.account.has_vaults() && self.computer_in(session).is_some();
        let time = self.time_of_day(now);
        (is_there && call.service == CLAUSTRUM)
            .then(|| crate::test_world::removing::vault_says(call, time))?
    }

    #[cfg(not(feature = "test-world"))]
    fn vault_says(&self, _: SessionId, _: &Call, _: Millis) -> Option<Vec<u8>> {
        None
    }

    fn lose(&mut self, link: LinkId, now: Millis) {
        let session = self.links.get_mut(&link).and_then(|its| its.session.take());
        if let Some(session) = session {
            self.watches.retain(|_, watch| watch.session != session);
            self.tell(None, Report::SessionDown(link), now);
        }
    }

    /// The computer of a session that isn't over.
    fn computer_in(&self, session: SessionId) -> Option<usize> {
        let mut links = self.links.values();
        let link = links.find(|link| link.session == Some(session))?;
        Some(link.computer)
    }

    /// An answer needs its time to the phone.
    fn reply(&mut self, session: Option<SessionId>, report: Report, now: Millis) {
        self.tell(session, report, now + self.world.delay);
    }

    /// Everything else is there at once.
    fn tell(&mut self, session: Option<SessionId>, report: Report, now: Millis) {
        self.last_arrival += 1;
        let arrival = Arrival { session, report };
        self.arrivals.insert((now, self.last_arrival), arrival);
    }
}

/// The word of the services for an operation that they don't have.
const NOT_OFFERED: &str = "unknown_method";
/// The word of a computer for a service that isn't ready.
const NOT_READY: &str = "module_warming";
/// When the world for measuring begins in a test, in Unix milliseconds.
#[cfg(feature = "test-world")]
const LONG_BEGINS: Millis = 1_806_305_400_000;
