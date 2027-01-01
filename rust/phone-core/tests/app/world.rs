//! A whole world around a core: computers with a truth, a network, a phone that Android stops, and a person.
//!
//! The core is the real one with all its crates and its two files. Only its two threads are missing: the world does each
//! step of the loop and of the storage itself, in simulated time. So a run with the same seed is the same run.
//!
//! A test changes the truth or the world and lets the time pass with [`World::run`]. At the end it compares the pages with
//! the truth, see [`World::check_pages`].

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use cortexkit_fed_client::approvals::{
    ApprovalError, P256PublicKey, PendingCards, PhoneRegistration,
};
use phone_core::phone_question::DecimalMark;
use phone_core::phone_words::StyledText;
use phone_core::{
    BoardState, ChatOrder, DockCommand, Face, FonsoId, Kind, LaneRow, Mood, NeedsKey, NeedsRow,
    Parked, QuestionId, Reach, Speech, Standing, Words,
};
use phone_core::{
    Call, Carries, ChangeEnd, ChangeNumber, Command, ComputerKey, Computers, Config, DemoKeys,
    LinkId, LookNumber, MakeFeatures, Membership, Millis, Note, OpenPage, Order, Outside,
    PairedComputer, PhoneAddress, PhoneNetwork, PhoneProxy, ReadingId, Refusal, Report, Said,
    Sequence, SessionId, Signal, Sizes, Stage, Stepped, UnreadKind, View, WatchEnd, WatchId,
};
use phone_devices::{Action, CallId, DeletionError, DeletionView, Event, Mark, Private};

use crate::alerting::Alerting;
use crate::arrivals::{Arrivals, Clock};
use crate::changing::{Flying, Manner};
use crate::computer::{Computer, Service, service_of};
use crate::deleting::Deleting;
use crate::entrance::{Entrance, Step};
use crate::library::Library;
use crate::net::Net;
use crate::paintings::{Brush, SIZES, is_whole};
use crate::permitting::Permitted;
use crate::person::Person;
use crate::photographer::Photographer;
use crate::presence::Listening;
use crate::screens::{FonsoPage, Screens};
use crate::sharer::Sharer;
use crate::slash::Slash;
use crate::support::{Folder, MINUTE, Random, SECOND, TestClock};
use crate::talking::Talks;
use crate::truth::{At, Doing, LANES, Truth, box_of, key_of, name_of};
use crate::writer::Writer;

/// How long a word can be on its way in this world, or the news that a session is gone, and half a minute: when Android
/// stops the app in front for no longer than that, nobody can tell.
const ON_ITS_WAY: Millis = 40 * SECOND;

/// How a service behaves that isn't well.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Conduct {
    /// It takes this long for each answer.
    Slow(Millis),
    /// Each answer takes this long to arrive, piece by piece.
    LongAnswers(Millis),
    /// It never answers.
    Hangs,
    RefusesReadings(Refusal),
    LosesReadings,
    /// It ends each watch after this time.
    EndsWatches(Millis, WatchEnd),
    /// Nobody can read its notices.
    GarbledNotices,
    /// Nobody can read its answers.
    GarbledAnswers,
}

struct Session {
    at: At,
    link: LinkId,
    /// It still carries words.
    alive: bool,
    /// One of the computer's services has said something in it.
    has_spoken: bool,
    /// It began with a signature of the phone.
    is_signed: bool,
    /// The time of day at which it stopped carrying words.
    ended_at: Option<Millis>,
    /// Words arrive in the order in which they were sent.
    last_arrival: Millis,
    /// The long answers. They hold up no other word.
    arrivals: Arrivals<(ReadingId, Report)>,
}

/// A reading that has no report yet.
struct Open {
    session: SessionId,
    /// Runs since its last page was asked for.
    clock: Clock,
    /// The number of its last page, for the look at its clock.
    page: u64,
}

struct Link {
    at: At,
    session: Option<SessionId>,
    dialing: bool,
}

pub enum Happening {
    ChangeArrives(ChangeNumber),
    ReplyArrives(ChangeNumber),
    ChangeEnds(ChangeNumber, ChangeEnd),
    /// The person at the computer has decided about the run that this change waits for.
    Approved(ChangeNumber),
    /// The client library asks this computer what became of old changes.
    LibraryAsks(At),
    LookArrives(LookNumber, SessionId, Call),
    Looked(LookNumber, Option<Said>, Option<SessionId>),
    /// The same for what comes of documents and pictures.
    FetchArrives(LookNumber, SessionId, Call),
    Fetched(LookNumber, Option<Said>),
    Dialed(LinkId),
    AtComputer(SessionId, Request),
    AtPhone(SessionId, Report),
    /// A line that lives on when its session is over.
    AtPhoneAnyway(Report),
    /// The announcement of a restart, made in this session. It counts until there is another session.
    Restarting(SessionId),
    /// The long answer that is arriving in this session may be there as a whole.
    Whole(SessionId),
    /// The patience of this page of a reading may be used up.
    Deadline(ReadingId, u64),
    Pairing(Step),
    /// The patience of this call of a chat is used up.
    ChatIsLate(u64),
    /// The watches of chats say that they still stand.
    ChatsSaySo,
}

pub enum Request {
    Watch(WatchId, Call),
    EndWatch(WatchId, WatchEnd),
    Read(ReadingId, Vec<Call>),
    Check(LinkId),
    /// Something for an open chat.
    Chat(ChatOrder),
}

/// What the core has asked the driver for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub watches: BTreeMap<Service, u32>,
    pub readings: BTreeMap<Service, u32>,
    /// Calls beyond the first of a reading.
    pub more_calls: u32,
    pub checks: u32,
    pub links: u32,
    /// How often the account connection was opened, and how often it was checked.
    pub accounts: u32,
    pub account_checks: u32,
    /// All that comes from something that the person has done.
    pub changes: u32,
    /// Every change by its operation, also what the phone registers by itself.
    pub operations: BTreeMap<String, u32>,
    /// How many bytes each piece of a file had that has left.
    pub pieces: Vec<u64>,
    /// Single readings by their operation.
    pub looks: BTreeMap<String, u32>,
}

impl Tally {
    /// Everything that costs a round trip to a computer in a session.
    pub fn requests(&self) -> u32 {
        self.watches.values().sum::<u32>() + self.readings.values().sum::<u32>() + self.more_calls
    }
}

/// What the driver was ordered about computers that were removed.
#[derive(Default)]
pub struct Departures {
    /// Tests of a running attempt supply the completion report. Other worlds finish a round without attempting to send.
    pub holds: bool,
    pub begun: Vec<phone_core::DepartureNumber>,
    pub stopped: Vec<phone_core::DepartureNumber>,
}

pub struct World {
    pub clock: Arc<TestClock>,
    pub starts: i32,
    pub random: Random,
    pub truth: Truth,
    pub computers: Vec<Computer>,
    conducts: BTreeMap<(At, Service), Conduct>,
    reachable: Vec<bool>,
    /// What a computer tells the driver instead of opening a new session.
    pub refuses_phone: BTreeMap<At, phone_core::Away>,
    pub delay: Millis,

    /// On the heap: a test that has two worlds would fill the stack of its thread with them.
    core: Option<Box<Stepped>>,
    /// The pages that the core doesn't know. None, unless a test sets it before the app is opened.
    pub features: MakeFeatures,
    turns: u64,
    /// What the storage has done.
    pub jobs: u64,
    pub net: Net,
    pub folder: Arc<Folder>,
    /// Android's cache folder.
    pub cache: Arc<Folder>,
    /// The app's folder for the files of messages.
    pub outgoing: Arc<Folder>,
    /// The person who speaks, and who hears them.
    pub speaker: crate::speaker::Speaker,
    /// The person who calls, with whoever takes part in a call.
    pub caller: crate::caller::Caller,
    /// Every change that has gone out, with the name of its order.
    pub sequences: Vec<((&'static str, &'static str), phone_core::Sequence)>,
    /// Full driver order trace, only for tests that compare two runs.
    pub orders: Option<Vec<Order>>,
    /// What happens to the next call of this operation, and only to that one.
    pub next_one: Option<(&'static str, Manner)>,
    /// Nothing with this name gets through, as behind a call that hangs.
    pub stuck: Option<phone_core::Sequence>,
    /// Where the recordings lie.
    pub recordings: Arc<Folder>,
    pub sizes: Sizes,
    /// Draws the pictures.
    pub brush: Arc<Brush>,
    /// The drawing thread gets no time.
    pub draws_nothing: bool,
    /// Files that Android has deleted. Whoever wants to show one finds out.
    lost: BTreeSet<String>,
    pub screens: Screens,
    pub membership: Membership,
    /// What the store says about it.
    pub prepared: Membership,
    /// Signing in, pairing and signing out.
    pub entrance: Entrance,
    /// What there is for alerts.
    pub alerting: Alerting,
    pub listening: Listening,
    /// How often the phone has left its account and begun anew.
    pub started_over: u32,
    pub notes: Arc<Mutex<Vec<Note>>>,
    /// The storage does nothing for now.
    pub storage_hangs: bool,
    /// The app fetches nothing by itself.
    pub is_slow: bool,
    /// Since when what is there waits for it, by the time of day.
    slow_since: Option<Millis>,
    /// Whoever waits for the next batch asks the loop every 20 seconds whether it still runs, while the app is in front.
    /// A real app always does that. Here it can be left out, to see that the loop does nothing by itself.
    pub is_asked: bool,
    asks_at: Millis,
    /// Since when the phone surely hears everything at once: it's in front, and Android hasn't stopped it.
    awake_since: Millis,
    /// Until when each computer was really there, with a session in which one of its services had spoken.
    there: BTreeMap<At, Millis>,
    /// Until when the phone knew it, awake as it was.
    known: BTreeMap<At, Millis>,
    /// What it will know as soon as the core has taken in what has arrived, by the time of day and by the steady clock.
    /// Android can stop the app before that.
    arriving: BTreeMap<At, (Millis, Millis)>,
    pub front: bool,
    pub view: View,
    network: bool,
    /// The network that the phone is in, or was in last.
    pub phone_network: PhoneNetwork,
    /// What the driver was told about it.
    pub networks: Vec<(Vec<PhoneAddress>, Option<PhoneProxy>)>,
    pub departures: Departures,
    /// Removing a lost computer from the account.
    pub removals: crate::removals::Removals,
    pub adding: crate::adding::Adding,
    /// The version of the app, as each driver was told it.
    pub versions: Vec<String>,
    /// Android has stopped the app: no thread runs.
    stopped: bool,

    pub agenda: BTreeMap<(Millis, u64), Happening>,
    last_number: u64,
    /// The driver has the connection to the account's service open.
    pub account: bool,
    links: BTreeMap<LinkId, Link>,
    sessions: BTreeMap<SessionId, Session>,
    watches: BTreeMap<WatchId, (At, SessionId, Service)>,
    /// What each watch was opened with. Two Fonsos' boards can be watched at the same time, and one never twice.
    params: BTreeMap<WatchId, String>,
    /// The same for the pages that are only read or that ask by themselves.
    pub page_bytes: (usize, usize),
    /// How many bytes the calls about boards have had, and the answers and notices.
    pub board_bytes: (usize, usize),
    /// The boards that each Fonso has had, each with the time of day from which on it was so.
    history: BTreeMap<String, Vec<(Millis, u64)>>,
    /// The same for the steps of its history.
    pub steps_of: BTreeMap<String, Vec<(Millis, u64)>>,
    /// All that were ever ordered.
    readings: BTreeSet<ReadingId>,
    /// Those of them that have no report yet.
    open: BTreeMap<ReadingId, Open>,
    /// When something was read, and with how much patience.
    pub asked: Vec<(Millis, Service, Millis)>,
    /// What was read and from which computer, in the order in which the core has asked for it.
    pub read_from: Vec<(Service, usize)>,
    pub tally: Tally,
    /// The sessions of the orders that came too late, because the session was over.
    pub too_late: Vec<SessionId>,
    // What the person does, see `changing` and `person`
    /// How each computer behaves with changes. One without an entry is well.
    pub manners: BTreeMap<At, Manner>,
    pub flying: BTreeMap<ChangeNumber, Flying>,
    pub ever_changed: BTreeSet<ChangeNumber>,
    /// The looks without an end.
    pub looks: BTreeSet<LookNumber>,
    pub looks_get_lost: bool,
    pub person: Person,
    /// How often the person has looked at a sign-in that is under way and shows no sheet.
    pub waits_to_sign_in: u32,
    /// The person as somebody who writes to Fonsos, and their chats.
    pub writer: Writer,
    /// The person as somebody who answers with photos.
    pub photographer: Photographer,
    /// The chats that can be read, on each computer.
    pub talks: Talks,
    /// The person as somebody who shares from another app.
    pub sharer: Sharer,
    /// The most bytes of a piece that a session carries, if the computers take files.
    pub carries: Option<u64>,
    /// The files, artifacts and pictures of the computers, and what is shown of them.
    pub library: Library,
    /// When the pairing with a computer has ended last.
    pub left_at: BTreeMap<At, Millis>,
    /// The commands with "/" of the computers, and what became of each run.
    pub slash: Slash,
    /// What the phone was told about permissions, and what the person has done with them.
    pub permitted: Permitted,
    /// When the core last had nothing more to do.
    pub settled_at: Millis,
    /// All watches that were opened, for a test about one of them: with the cursor or without.
    pub opened: Vec<(Service, String)>,
    /// What the core has said about each notice of the account: whether it's confirmed.
    pub words: Vec<(Mark, bool)>,
    /// What the account's service says to everything about new devices, instead of doing it.
    pub refuses: Option<ApprovalError>,
    /// The deletion of the account, as its service has it.
    pub deletion: Option<DeletionView>,
    /// How often somebody was asked there to cancel it, and whether the answers to that get lost.
    pub cancellings: u32,
    pub loses_cancellings: bool,
    /// What the person does to ask for the deletion here, as the service sees it.
    pub deleting: Deleting,
    /// How often the lists of what waits there were read.
    pub lists_read: u32,
    /// The registration that waits for a signature.
    pub registering: Option<(CallId, P256PublicKey)>,
    /// A signed registration stays on its way until [`World::finishes_the_registration`].
    pub holds_registrations: bool,
    held: Option<Event>,
    /// Since when Android has given the app time for what waits.
    pub job_since: Option<Millis>,
    /// What was read, each time with its session.
    pub read_in: Vec<(Service, SessionId)>,
}

pub fn paired(at: At) -> PairedComputer {
    PairedComputer {
        key: key_of(at).into(),
        name: name_of(at),
        box_id: Some(box_of(at).into()),
    }
}

pub fn member_of(computers: impl IntoIterator<Item = At>) -> Membership {
    Membership {
        signed_in: true,
        computers: computers.into_iter().map(paired).collect(),
        ..Membership::default()
    }
}

/// A network at home with this number of Android's.
fn network_at_home(number: u64) -> PhoneNetwork {
    PhoneNetwork {
        connections: [number].into(),
        addresses: vec![address("192.168.7.5", 24)],
        proxy: None,
    }
}

pub fn address(address: &str, prefix: u8) -> PhoneAddress {
    PhoneAddress {
        address: address.parse().expect("it's an address"),
        prefix,
    }
}

impl World {
    /// A world with this many computers, all paired, a tenth of a second away, and well. The app isn't open yet.
    pub fn new(computers: usize, seed: u64) -> Self {
        let truth = Truth::default();
        Self {
            clock: TestClock::new(),
            starts: 1,
            random: Random::new(seed),
            computers: (0..computers).map(|at| Computer::new(at, &truth)).collect(),
            truth,
            conducts: BTreeMap::new(),
            reachable: vec![true; computers],
            refuses_phone: BTreeMap::new(),
            delay: 100,
            core: None,
            features: Arc::new(Vec::new),
            turns: 0,
            jobs: 0,
            net: Net::default(),
            folder: Arc::new(Folder::new()),
            cache: Arc::new(Folder::new()),
            outgoing: Arc::new(Folder::new()),
            recordings: Arc::new(Folder::new()),
            speaker: Default::default(),
            caller: Default::default(),
            sequences: Vec::new(),
            orders: None,
            stuck: None,
            next_one: None,
            sizes: SIZES,
            brush: Arc::default(),
            draws_nothing: false,
            lost: BTreeSet::new(),
            screens: Screens::default(),
            membership: member_of(0..computers),
            prepared: Membership::default(),
            entrance: Entrance::default(),
            alerting: Alerting::default(),
            listening: Listening::default(),
            started_over: 0,
            notes: Arc::default(),
            storage_hangs: false,
            is_slow: false,
            slow_since: None,
            is_asked: false,
            asks_at: 0,
            awake_since: 0,
            there: BTreeMap::new(),
            known: BTreeMap::new(),
            arriving: BTreeMap::new(),
            front: true,
            view: View::Home,
            network: true,
            phone_network: network_at_home(1),
            networks: Vec::new(),
            departures: Departures::default(),
            removals: Default::default(),
            adding: Default::default(),
            versions: Vec::new(),
            stopped: false,
            agenda: BTreeMap::new(),
            last_number: 0,
            account: false,
            links: BTreeMap::new(),
            sessions: BTreeMap::new(),
            watches: BTreeMap::new(),
            params: BTreeMap::new(),
            page_bytes: (0, 0),
            board_bytes: (0, 0),
            history: BTreeMap::new(),
            steps_of: BTreeMap::new(),
            readings: BTreeSet::new(),
            open: BTreeMap::new(),
            asked: Vec::new(),
            read_from: Vec::new(),
            tally: Tally::default(),
            too_late: Vec::new(),
            manners: BTreeMap::new(),
            flying: BTreeMap::new(),
            ever_changed: BTreeSet::new(),
            looks: BTreeSet::new(),
            looks_get_lost: false,
            person: Person::default(),
            waits_to_sign_in: 0,
            writer: Writer::default(),
            photographer: Photographer::default(),
            talks: Talks::default(),
            sharer: Sharer::default(),
            carries: None,
            library: Library::default(),
            left_at: BTreeMap::new(),
            slash: Slash::default(),
            permitted: Permitted::default(),
            settled_at: 0,
            opened: Vec::new(),
            words: Vec::new(),
            refuses: None,
            deletion: None,
            cancellings: 0,
            loses_cancellings: false,
            deleting: Deleting::default(),
            lists_read: 0,
            registering: None,
            holds_registrations: false,
            held: None,
            job_since: None,
            read_in: Vec::new(),
        }
    }

    /// The same world for another phone, with nothing on its disk.
    pub fn with_another_phone(mut self) -> Self {
        self.end_core();
        self.prepared = Membership::default();
        self.screens = Screens::default();
        // It has never been told to do anything, and counts its commands from the beginning.
        self.person = Person::default();
        self.folder = Arc::new(Folder::new());
        self.alerting = Alerting::default();
        self.cache = Arc::new(Folder::new());
        self.outgoing = Arc::new(Folder::new());
        self.recordings = Arc::new(Folder::new());
        self
    }

    pub fn now(&self) -> Millis {
        self.clock.time().steady
    }

    pub fn real(&self) -> Millis {
        self.clock.time().real
    }

    // The app

    pub fn config(&self) -> Config {
        Config {
            starts: self.starts,
            phone: phone_core::phone_join::GivenNames {
                by_person: Some("A phone".into()),
                maker: "Maker".into(),
                model: "Model".into(),
            },
            computers: Computers::Real,
            folder: self.folder.path().into(),
            cache_folder: self.cache.path().into(),
            files_folder: self.outgoing.path().into(),
            voice_folder: self.recordings.path().into(),
            has_microphone: true,
            sizes: self.sizes,
            app_version: "1.0".into(),
            fresh_cache: false,
            front: self.front,
            view: self.view.clone(),
            open: self.person.open.clone(),
            decimal_mark: DecimalMark::Point,
            network: self.network.then(|| self.phone_network.clone()),
            seed: 7,
            on_screen: self.tags_on_screen(),
        }
    }

    pub fn open(&mut self) {
        if matches!(self.view, View::Step | View::Search) {
            // They ended with the chat that they lay over, so Kotlin begins with the chat.
            self.view = View::Chat;
        }
        self.open_with(self.config());
    }

    pub fn open_with(&mut self, config: Config) {
        assert!(self.core.is_none(), "one at a time");
        self.networks.clear();
        self.prepare();
        let notes = self.notes.clone();
        let outside = Outside {
            demo_keys: DemoKeys::default(),
            clock: self.clock.clone(),
            driver: self.net.maker(),
            record: Arc::new(move |note| notes.lock().expect("nobody panics with it").push(note)),
            recorder: phone_core::recorder(self.cache.path(), self.clock.clone()),
            alerts: self.alerting.alerts.clone(),
            features: self.features.clone(),
            removes_computers: self.removals.is_on,
        };
        self.awake_since = self.now();
        let mut core = Box::new(Stepped::open(config, outside, self.brush.clone()));
        if self.adding.enabled {
            core.enable_adding();
        }
        for command in self.screens.meet_a_new_core() {
            core.command(command);
        }
        self.core = Some(core);
        self.says_how_alerts_are();
    }

    /// The driver of this world without a core. The orders have to be carried to the computers by hand then.
    pub fn driver_alone(&mut self, reports: phone_core::Reports) -> Box<dyn phone_core::Driver> {
        self.prepare();
        let opening = phone_store::Opening {
            folder: self.folder.path(),
            app_version: "1.0",
            fresh_cache: false,
        };
        let sent = phone_store::open(opening).expect("the files are free").sent;
        crate::entrance::unlock(&sent);
        let store = Arc::new(crate::entrance::library(sent));
        let driver = (self.net.maker())(reports, store);
        self.greets();
        driver
    }

    /// The turns of all cores so far.
    pub fn core_turns(&self) -> u64 {
        self.turns + self.core.as_ref().map_or(0, |core| core.look().turns)
    }

    /// The process ends, at whatever point it is.
    pub fn end_core(&mut self) {
        self.turns = self.core_turns();
        self.core = None;
        self.alerting.process_ends();
        self.changes_without_an_app();
        self.runs_without_an_app();
        self.the_core_is_gone();
        self.caller.board.the_core_is_gone();
        self.entrance_closes();
        self.removals.driver_is_gone();
        // What it hadn't written yet is lost, and the next one knows only of older moments.
        self.known.clear();
        self.arriving.clear();
        self.account = false;
        for (_, link) in std::mem::take(&mut self.links) {
            if let Some(session) = link.session {
                self.end_session(session);
            }
        }
        self.watches.clear();
        self.talks.app_is_gone();
        self.looks.clear();
        self.library.flying.clear();
        self.library.sealing.clear();
        self.library.behind.clear();
        self.hears_of_the_files();
        assert!(
            self.library.asked.is_empty(),
            "the core has ended, and somebody still waits"
        );
        self.library.near.clear();
        self.library.rows.clear();
        self.readings.clear();
        self.open.clear();
        self.looks.clear();
        self.ever_changed.clear();
        // Nothing reaches an app that is gone, and the next one begins to count anew.
        self.agenda.clear();
        self.stopped = false;
    }

    /// The phone has left its account. Kotlin closes the core and opens the next one, with nothing of the old one.
    fn starts_over(&mut self) {
        self.started_over += 1;
        self.end_core();
        self.membership = Membership::default();
        self.prepared = Membership::default();
        self.entrance.proven.clear();
        self.entrance_starts_over();
        self.view = View::Home;
        self.person.open = None;
        self.screens.begin_anew();
        self.open();
    }

    /// The first word of a new driver.
    pub fn greets(&mut self) {
        if let Some(library) = self.net.is_new() {
            let account = self.stands(&library);
            self.net.report(Report::Standing(account));
        }
    }

    /// The card that needs no alert. Android starts the process for an alert when none runs, and then there's no core to ask.
    pub fn card_in_front(&self) -> Option<phone_core::ApprovalKey> {
        self.core.as_ref()?.card_in_front()
    }

    pub fn core(&mut self) -> &mut Stepped {
        self.core.as_mut().expect("the app is open")
    }

    pub fn command(&mut self, kind: Kind) -> u64 {
        let command = self.screens.new_command(kind);
        let id = command.id;
        self.give(command);
        id
    }

    pub fn give(&mut self, command: Command) {
        self.screens.keeps(&command);
        self.core().command(command);
    }

    pub fn show(&mut self, view: View) {
        self.view = view.clone();
        let stays = [View::Question, View::Approval, View::Notes, View::Document];
        if !stays.contains(&view) {
            self.person.open = None;
        }
        self.command(Kind::Show(view));
    }

    /// The person opens the page of a question or an approval.
    pub fn open_page(&mut self, page: OpenPage) -> u64 {
        self.view = match page {
            OpenPage::Question { .. } => View::Question,
            OpenPage::Approval(_) => View::Approval,
            OpenPage::Notes(_) => View::Notes,
            OpenPage::Document(_) => View::Document,
            OpenPage::Card(_) | OpenPage::SetupRequest(_) => View::Account,
            OpenPage::Chat(_) | OpenPage::Transcript(_) => View::Chat,
            OpenPage::Step(_) | OpenPage::Search(_) => panic!("see `over`"),
            OpenPage::Permissions(_) => View::Permissions,
        };
        self.person.open = Some(page.clone());
        self.command(Kind::Open(page))
    }

    /// A command about something of one computer.
    pub fn command_at(&mut self, at: At, kind: Kind) -> u64 {
        let mut command = self.screens.new_command(kind);
        command.computer = Some(key_of(at).as_str().into());
        let id = command.id;
        self.give(command);
        id
    }

    /// The driver has nothing to do with any computer, nor with the account's service.
    pub fn links_are_closed(&self) -> bool {
        self.links.is_empty() && !self.account
    }

    /// The core hears this from the driver.
    pub fn report(&self, report: Report) {
        self.net.report(report);
    }

    pub fn go_front(&mut self) {
        if !self.front {
            self.awake_since = self.now();
        }
        self.front = true;
        let tags = self.tags_on_screen();
        self.core().signal(Signal::Front(tags));
        self.says_how_alerts_are();
    }

    pub fn go_back(&mut self) {
        self.front = false;
        self.core().signal(Signal::Back);
    }

    /// The app fetches what there is.
    pub fn fetch(&mut self) -> bool {
        let mut did = false;
        while let Some(given) = self.core().next(None) {
            did = true;
            if let Some(answer) = self.screens.take(given) {
                self.core().command(answer);
            }
            if self.screens.starts_over {
                self.starts_over();
                break;
            }
        }
        self.looks_at_what_was_tapped();
        self.remembers_own_alerts();
        did |= self.recorder_works();
        did |= self.android_calls();
        self.takes_away();
        for page in std::mem::take(&mut self.screens.drawn) {
            self.was_so(&page);
        }
        for page in std::mem::take(&mut self.screens.drawn_details) {
            self.history_was_so(&page);
        }
        for page in std::mem::take(&mut self.screens.drawn_rooms) {
            self.room_was_so(&page);
        }
        self.slow_since = None;
        self.last_seen_is_true(false);
        did
    }

    /// The moment at which a page that was just drawn can have been made at the earliest. It may have waited for a slow app, or
    /// Android has stopped the app between making and drawing it, for nobody knows how long.
    pub fn was_made(&self) -> Millis {
        if self.clock.went_on() == self.now() {
            return 0;
        }
        self.slow_since.unwrap_or(self.real())
    }

    /// The names in all rows that the app has.
    pub fn faces(&self) -> Vec<Face> {
        let screens = &self.screens;
        let home = screens.home.rows.iter();
        let page = screens
            .fonso
            .iter()
            .filter(|page| View::Fonso(page.fonso.clone()) == self.view);
        let row = page.clone().filter_map(|page| page.lanes.facts.as_ref());
        let row = row.filter_map(|facts| facts.row.as_ref());
        let details =
            (screens.details.iter()).filter(|page| View::Details(page.fonso.clone()) == self.view);
        let of_details = details.clone().filter_map(|page| page.facts().row.as_ref());
        let row = row.chain(of_details);
        let needs = screens.bell.rows.iter();
        let needs = needs.chain(page.flat_map(|page| &page.needs.rows));
        let needs = needs.chain(details.flat_map(|page| &page.open.rows));
        let askers = needs.filter_map(|row| Some(row.fonso.as_ref()?.face.clone()));
        let rows = home.chain(row).map(|row| row.face.clone());
        rows.chain(askers)
            .chain(self.face_of_the_open_page())
            .collect()
    }

    /// The face in the head of the question or approval that is open.
    pub fn face_of_the_open_page(&self) -> Option<Face> {
        match self.view {
            View::Question => {
                let (_, page) = self.screens.question.as_ref()?;
                Some(page.who.as_ref()?.fonso.as_ref()?.face.clone())
            }
            View::Approval => Some(self.screens.approval_face.clone()),
            _ => None,
        }
    }

    /// **Each name in a row is a whole file with the size that it says.** Only Android can make it untrue, and then the app
    /// finds out when it wants to show the file. Says whether it has told the core anything.
    fn misses_a_file(&mut self) -> bool {
        if self.screens.home.facts.is_none() || self.screens.bell.facts.is_none() {
            // The rows are those of an earlier core.
            return false;
        }
        let folder = self.pictures();
        let files = self.faces().into_iter().filter_map(|face| face.file);
        let mut missed = Vec::new();
        for file in files {
            if is_whole(&folder, &file) {
                self.lost.remove(&*file);
            } else {
                assert!(self.lost.contains(&*file), "a row names {file}");
                missed.push(file);
            }
        }
        if self.draws_nothing {
            // Nobody would look whether it's true.
            return false;
        }
        for file in &missed {
            // Once for each view that shows it.
            self.core().signal(Signal::PictureGone(file.clone()));
        }
        !missed.is_empty()
    }

    /// The folder with the finished pictures.
    pub fn pictures(&self) -> std::path::PathBuf {
        self.cache.path().join("pictures")
    }

    /// The names of all files in it.
    pub fn files(&self) -> BTreeSet<String> {
        let Ok(files) = std::fs::read_dir(self.pictures()) else {
            return BTreeSet::new();
        };
        let names = files.map(|file| file.expect("it's there").file_name());
        names
            .map(|name| name.into_string().expect("a text"))
            .collect()
    }

    /// Android needs the room of the pictures: all of it, or only that of some.
    pub fn loses_pictures(&mut self, all: bool) {
        let folder = self.pictures();
        for name in self.files() {
            if all || self.random.once_in(3) {
                std::fs::remove_file(folder.join(&name)).expect("it was there");
                self.lost.insert(name);
            }
        }
        if all {
            let _ = std::fs::remove_dir(&folder);
        }
    }

    /// The page of this Fonso is open, and its board is there. For most tests that is where they begin.
    pub fn show_fonso(&mut self, id: &str) {
        self.show(View::Fonso(id.into()));
    }

    /// This Fonso comes into the middle of the dock while the thumb moves it.
    pub fn passes(&mut self, id: &str) {
        self.view = View::Fonso(id.into());
        self.person.open = None;
        self.command(Kind::Dock(DockCommand::Passes(id.into())));
    }

    /// The next core is opened with the app in front.
    pub fn go_front_unopened(&mut self) {
        assert!(self.core.is_none());
        self.front = true;
    }

    /// Android stops the app at this point, and when it goes on, the first news is that it's in front.
    pub fn stops_and_returns_in_front(&mut self, after: usize, span: Millis) {
        self.front = true;
        let tags = self.tags_on_screen();
        let front = self.core().signaller();
        self.clock
            .stop_after(after, span, move || front(Signal::Front(tags)));
    }

    pub fn has_driver(&self) -> bool {
        self.net.is_there()
    }

    pub fn stage(&self) -> Stage {
        self.screens
            .app
            .as_ref()
            .expect("the first page")
            .stage
            .clone()
    }

    /// A watch, a reading and a link that the core has asked for last.
    pub fn last_numbers(&self) -> (WatchId, ReadingId, LinkId) {
        let watch = self.watches.keys().next_back().expect("a watch is open");
        let reading = self.readings.last().expect("something was read");
        let link = self.links.keys().next_back().expect("a link is open");
        (*watch, *reading, *link)
    }

    /// A link that is open, if there is one.
    pub fn last_numbers_of_links(&self) -> Option<LinkId> {
        self.links.keys().next_back().copied()
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped
    }

    /// Android stops the app, or lets it go on. The computers and the network don't care.
    pub fn stop(&mut self, stopped: bool) {
        self.stopped = stopped;
        // What has arrived and wasn't taken in yet may be hours old when the app goes on.
        self.arriving.clear();
        if !stopped {
            self.awake_since = self.now();
            self.dial_all();
        }
    }

    /// The account's list, or somebody at the computer, has changed who belongs to the phone.
    pub fn join(&mut self, membership: Membership) {
        let begins = !self.membership.signed_in && membership.signed_in;
        if membership.computers.len() < self.membership.computers.len() {
            self.notes_may_go();
        }
        let before = std::mem::replace(&mut self.membership, membership.clone());
        for at in 0..self.computers.len() {
            let was_paired = before
                .computers
                .iter()
                .any(|its| its.key.as_str() == key_of(at));
            if was_paired && !self.is_paired(at) {
                self.left_at.insert(at, self.now());
            }
            if !self.is_paired(at) {
                self.alerting.is_unpaired(at);
                self.alerts_lose_their_pairing(at);
                self.truth.guards.left.insert(at);
            }
        }
        self.owes_only_the_paired();
        self.knows_only_the_paired();
        // One that is paired anew is another one for the phone.
        let paired: Vec<At> = (0..self.computers.len())
            .filter(|at| self.is_paired(*at))
            .collect();
        self.known.retain(|at, _| paired.contains(at));
        // A phone belongs to an account only after somebody has signed in. That way is tested elsewhere, so here it's as if the app
        // was opened after it.
        if let Some(library) = self.net.library().filter(|_| !begins) {
            library.pretend(&membership).expect("it can be written");
            self.reports_the_members(&library);
        } else if self.core.is_some() {
            // Only a driver can tell it. Without one it's as if the app was opened after it.
            if begins {
                // Nobody signs in at an app that hasn't run long enough to clear the screen of the last account.
                self.screens.on_screen.clear();
            }
            self.end_core();
            self.open();
        }
    }

    /// Tells what the store says about the members, with the numbers of the pairings.
    pub fn reports_the_members(&mut self, library: &phone_core::LibraryStore) {
        let (membership, _) = library.members().expect("it can be read");
        self.membership = membership.clone();
        self.prepared = membership.clone();
        self.net.report(Report::Membership(membership));
    }

    pub fn has_a_core(&self) -> bool {
        self.core.is_some()
    }

    // The network

    pub fn lose_network(&mut self) {
        self.network = false;
        self.break_sessions(0);
        self.signal(Signal::Network(None));
    }

    pub fn has_network(&self) -> bool {
        self.network
    }

    pub fn change_network(&mut self, known_after: Millis) {
        self.network = true;
        self.break_sessions(known_after);
        // Android gives each network that is joined another number.
        let number = self.phone_network.connections.last().unwrap_or(&0) + 1;
        self.phone_network.connections = [number].into();
        self.signal(Signal::Network(Some(self.phone_network.clone())));
        self.dial_all();
    }

    pub fn signal(&mut self, signal: Signal) {
        if let Some(core) = &self.core {
            core.signal(signal);
        }
    }

    pub fn break_sessions(&mut self, known_after: Millis) {
        for at in 0..self.computers.len() {
            self.break_session(at, known_after);
        }
    }

    pub fn break_session(&mut self, at: At, known_after: Millis) {
        if let Some(number) = self.living_session(at) {
            let link = self.sessions[&number].link;
            self.end_session(number);
            let down = Happening::AtPhone(number, Report::SessionDown(link));
            self.put(self.now() + known_after, down);
        }
    }

    pub fn vanish(&mut self, at: At, known_after: Millis) {
        self.reachable[at] = false;
        self.break_session(at, known_after);
    }

    /// The computer says that it restarts, and is away until it comes back. The phone hears first of the restart or first
    /// of the end of the session, as it happens.
    pub fn restarts_as_a_whole(&mut self, at: At, known_after: Millis) {
        let session = self.living_session(at);
        self.computers[at].restart();
        // Now and then it has another version afterwards.
        self.computers[at].knows_omit ^= self.random.once_in(3);
        if let Some(number) = session {
            if self.random.once_in(2) {
                let sooner = self.random.between(0, known_after);
                self.put(self.now() + sooner, Happening::Restarting(number));
                return self.vanish(at, known_after);
            }
            self.vanish(at, known_after);
            return self.put(self.now() + known_after, Happening::Restarting(number));
        }
        self.vanish(at, known_after);
    }

    pub fn come_back(&mut self, at: At) {
        self.reachable[at] = true;
        self.dial_all();
    }

    // The computers

    /// The truth is another one now. The computers look at it and tell it to whoever watches them.
    pub fn tell_truth(&mut self) {
        let real = self.real();
        for (id, fonso) in &self.truth.fonsos {
            let boards = self.history.entry(id.clone()).or_default();
            if boards.last().is_none_or(|(_, last)| *last != fonso.board) {
                boards.push((real, fonso.board));
            }
            let steps = self.steps_of.entry(id.clone()).or_default();
            if steps.last().is_none_or(|(_, last)| *last != fonso.steps) {
                steps.push((real, fonso.steps));
            }
        }
        self.chats_follow_their_fonsos();
        self.talks_follow_their_fonsos();
        self.notes_what_is_over();
        for at in 0..self.computers.len() {
            let notices = self.computers[at].look(&self.truth);
            let Some(session) = self.living_session(at) else {
                continue;
            };
            for (watch, service, body) in notices {
                self.send_notice(session, watch, service, body);
            }
        }
    }

    pub fn change_truth(&mut self, change: impl FnOnce(&mut Truth)) {
        change(&mut self.truth);
        self.tell_truth();
    }

    pub fn behave(&mut self, at: At, service: Service, conduct: Conduct) {
        self.conducts.insert((at, service), conduct);
    }

    /// A service that says where the Fonsos are isn't well, so a move can stay unknown.
    pub fn hides_moves(&self) -> bool {
        self.conducts
            .keys()
            .any(|(_, service)| *service == Service::Places)
    }

    pub fn conduct(&self, at: At, service: Service) -> Option<Conduct> {
        self.conducts.get(&(at, service)).copied()
    }

    /// How often a computer was asked for what the pictures are drawn from.
    pub fn asked_for_pictures(&self) -> u32 {
        let looks = self.tally.looks.get("agent.avatar_read");
        looks.copied().unwrap_or_default()
    }

    pub fn is_good_at(&mut self, at: At, service: Service) {
        self.conducts.remove(&(at, service));
    }

    /// All services of a computer start anew.
    pub fn restart(&mut self, at: At, end: WatchEnd) {
        let watches: Vec<WatchId> = self.computers[at].watches.keys().copied().collect();
        self.computers[at].restart();
        if let Some(session) = self.living_session(at) {
            for watch in watches {
                self.send(session, Report::WatchEnded(watch, end));
            }
        }
    }

    pub fn end_watch(&mut self, at: At, service: Service, end: WatchEnd) {
        let mut watches = self.computers[at].watches.iter();
        let watch = watches.find(|(_, its)| **its == service);
        if let Some((&watch, _)) = watch {
            self.computers[at].watches.remove(&watch);
            if let Some(session) = self.living_session(at) {
                self.send(session, Report::WatchEnded(watch, end));
            }
        }
    }

    /// From now on everything works: the network, the computers, and the app, which is in front.
    pub fn is_well(&mut self) {
        self.conducts.clear();
        self.manners.clear();
        self.alerting.route_ends.clear();
        self.looks_get_lost = false;
        self.change_truth(Truth::moves_are_over);
        self.delay = 100;
        // What a computer has refused for this session it offers in the next one.
        self.break_sessions(0);
        for at in 0..self.computers.len() {
            self.come_back(at);
        }
        self.stop(false);
        if self.core.is_none() {
            self.front = true;
            self.open();
        }
        if !self.network {
            self.change_network(0);
        }
        self.go_front();
        self.is_slow = false;
    }

    // The time

    /// The core gets only this far, a step after the other, and the rest stays undone.
    pub fn half_settle(&mut self, steps: usize) {
        for _ in 0..steps {
            match self.random.below(4) {
                3 => {
                    self.core().draw();
                    self.core().read();
                    self.core().measures_a_recording();
                    self.core().works_on_the_record();
                }
                0 => {
                    self.core().store();
                }
                1 => {
                    self.core().turn();
                    self.carry_orders();
                }
                _ => {
                    if let Some(given) = self.core().next(None)
                        && let Some(answer) = self.screens.take(given)
                    {
                        self.core().command(answer);
                    }
                }
            }
        }
    }

    /// The next single thing happens, always in the same order: the loop, the storage, the app, the drawing thread. When none
    /// of them has anything to do, time passes until something comes. So a test can end the app after each of them.
    pub fn does_one_thing(&mut self) {
        if self.core().turn() {
            return self.carry_orders();
        }
        if self.core().store() {
            return;
        }
        if let Some(given) = self.core().next(None) {
            if let Some(answer) = self.screens.take(given) {
                self.core().command(answer);
            }
            return;
        }
        if self.core().has_drawing_thread() && self.core().draw() {
            return;
        }
        let happening = self.agenda.keys().next().map(|(at, _)| *at);
        let timer = self.core().wake_at();
        let next = happening.into_iter().chain(timer).min();
        let next = next.expect("something is always still to come");
        self.clock.advance((next - self.now()).max(0));
        while let Some(entry) = self.agenda.first_entry()
            && entry.key().0 <= next
        {
            let happening = entry.remove();
            self.happen(happening);
        }
    }

    /// The colors of code come when all else is done. They don't make another round of `settle`, because each round draws random
    /// numbers, and then the cases with files in them would play out differently than before.
    fn colors_all_code(&mut self) {
        let mut rounds = 0;
        while self.core().colors_code() {
            while self.core().turn() || (!self.is_slow && self.fetch()) {
                self.carry_orders();
            }
            rounds += 1;
            assert!(rounds < 10_000, "it never comes to rest");
        }
    }

    /// The core does everything that it has to do now, and the app fetches what comes of it.
    pub fn settle(&mut self) {
        if self.core.is_none() || self.stopped {
            return;
        }
        self.truth.guards.real = self.real();
        let mut rounds = 0;
        loop {
            // The storage is slower than the loop or quicker, as it happens.
            let store_first = self.random.once_in(2);
            let works = !self.storage_hangs;
            let mut stored = works && store_first && self.core().store();
            let mut did = stored;
            did |= self.core().turn();
            self.carry_orders();
            stored |= works && !store_first && self.core().store();
            did |= stored;
            self.jobs += u64::from(stored);
            // It stands behind all others, so it gets its turn when nothing else is to be done, or by chance.
            if self.core().has_drawing_thread()
                && !self.draws_nothing
                && (!did || self.random.once_in(3))
            {
                did |= self.core().draw();
            }
            // The threads of the documents get their turns when nothing else is to be done, or in a world with documents by
            // chance.
            let has_files = self.library.is_open;
            if !did || (has_files && self.random.once_in(3)) {
                did |= self.core().works_in_the_folder();
            }
            if !did || (has_files && self.random.once_in(4)) {
                did |= self.core().reads_a_document();
            }
            if !did || self.random.once_in(3) {
                did |= self.core().measures_a_recording();
            }
            did |= !did && self.core().works_on_the_record();
            // The thread that reads documents is as slow.
            if self.truth.notes && (!did || self.random.once_in(3)) {
                did |= self.core().read();
            }
            if !self.is_slow {
                // The loop may have more for a page whose batch was fetched.
                did |= self.fetch();
                did |= !did && self.misses_a_file();
                did |= !did && self.looks_at_the_files();
            }
            if !did {
                self.colors_all_code();
                break;
            }
            rounds += 1;
            assert!(rounds < 10_000, "it never comes to rest");
        }
        self.settled_at = self.now();
        if self.is_slow {
            let real = self.real();
            self.slow_since.get_or_insert(real);
        }
        let went_on = self.clock.went_on();
        for (at, (known, steady)) in std::mem::take(&mut self.arriving) {
            if steady >= went_on {
                self.known.insert(at, known);
            }
        }
        self.permitted.takes_in_what_has_come();
        if !self.is_slow {
            self.check_documents();
            self.marks_what_is_dead();
            self.check_what_is_allowed();
            self.check_that_the_pages_are_honest();
        }
        self.last_seen_is_true(!self.is_slow);
        // A call goes on in the back, over the connection of its computer.
        if self.account && !self.front && !self.has_a_call() {
            // The core has something to do soon, and that is to close it. A check of the person takes the app out of the
            // front and needs its computer for longer.
            // A slow app may not have fetched the question yet.
            let is_checked = !self.screens.checks.is_empty()
                || !self.screens.prompts.is_empty()
                || !self.screens.run_checks.is_empty()
                || self.waits_for_a_removal()
                || self.is_slow;
            let wake_at = self.core().wake_at();
            let is_pairing = self.is_pairing();
            let limit = if is_pairing { 180 } else { 120 };
            let holds = is_checked || is_pairing;
            let latest = self.now() + if holds { limit } else { 30 } * SECOND;
            // A job has four minutes, and closes everything at its end.
            let latest = self.job_since.map_or(latest, |since| since + 240 * SECOND);
            assert!(
                wake_at.is_some_and(|at| at <= latest),
                "the account connection stays open in the back at {}, until {wake_at:?}",
                self.now()
            );
        }
    }

    /// Lets this much time pass.
    pub fn run(&mut self, span: Millis) {
        let end = self.now() + span;
        loop {
            self.settle();
            let happening = self.agenda.keys().next().map(|(at, _)| *at);
            let core = self.core.as_ref().filter(|_| !self.stopped);
            let timer = core.and_then(|core| core.wake_at());
            let asks = self.is_asked && self.front && core.is_some();
            let asks_at = asks.then(|| self.asks_at.max(self.now()));
            let next = happening.into_iter().chain(timer).chain(asks_at).min();
            let Some(next) = next.filter(|next| *next <= end) else {
                break;
            };
            let now = self.now();
            if next > now {
                self.clock.advance(next - now);
            }
            if asks_at == Some(next) {
                self.asks_at = next + 20 * SECOND;
                self.core().ask();
            }
            // Everything of this moment comes at once, so a burst is a burst.
            while let Some(entry) = self.agenda.first_entry()
                && entry.key().0 <= next
            {
                let happening = entry.remove();
                self.happen(happening);
            }
        }
        let now = self.now();
        if end > now {
            self.clock.advance(end - now);
        }
        self.settle();
    }

    /// Lets the network and the computers go on for a while. The app gets no time.
    pub fn run_the_world(&mut self, span: Millis) {
        let end = self.now() + span;
        while let Some(entry) = self.agenda.first_entry()
            && entry.key().0 <= end
        {
            let at = entry.key().0;
            let happening = entry.remove();
            self.clock.advance((at - self.now()).max(0));
            self.happen(happening);
        }
        self.clock.advance(end - self.now());
    }

    pub fn put(&mut self, at: Millis, happening: Happening) {
        self.last_number += 1;
        self.agenda.insert((at, self.last_number), happening);
    }

    /// Something that a driver tells late, although the order to give it up has crossed it.
    pub fn say_late(&mut self, report: Report, after: Millis) {
        self.put(self.now() + after, Happening::AtPhoneAnyway(report));
    }

    fn happen(&mut self, happening: Happening) {
        match happening {
            Happening::ChangeArrives(number) => self.change_arrives(number),
            Happening::ReplyArrives(number) => self.reply_arrives(number),
            Happening::ChangeEnds(number, end) => self.change_has_ended(number, end),
            Happening::Approved(number) => self.approval_has_come(number),
            Happening::LibraryAsks(at) => self.library_asks(at),
            Happening::LookArrives(look, session, call) => self.look_arrives(look, session, &call),
            Happening::Looked(look, answer, session) => self.has_looked(look, answer, session),
            Happening::FetchArrives(look, session, call) => {
                self.fetch_arrives(look, session, &call)
            }
            Happening::Fetched(look, answer) => self.was_fetched(look, answer),
            Happening::Dialed(link) => self.dialed(link),
            Happening::AtComputer(session, request) => {
                if self.sessions[&session].alive {
                    self.serve(session, request);
                }
            }
            Happening::AtPhone(session, report) => self.arrive(session, report),
            Happening::AtPhoneAnyway(report) => {
                if let Report::Routed(_) = report {
                    self.is_routed();
                }
                self.net.report(report);
            }
            Happening::Restarting(number) => {
                let link = self.sessions[&number].link;
                let current = self.links.get(&link).and_then(|link| link.session);
                if current.is_none_or(|current| current == number) {
                    self.net.report(Report::Restarting(link));
                }
            }
            Happening::Whole(session) => {
                let now = self.now();
                let arrivals = &mut self.session(session).arrivals;
                if let Some((_, report)) = arrivals.take(now) {
                    self.await_the_next(session);
                    self.arrive(session, report);
                }
            }
            Happening::Deadline(reading, page) => self.look_at_the_clock(reading, page),
            Happening::Pairing(step) => self.pairing_goes_on(step),
            Happening::ChatIsLate(number) => self.a_chat_waits_too_long(number),
            Happening::ChatsSaySo => self.chats_say_that_they_stand(),
        }
    }

    fn session(&mut self, number: SessionId) -> &mut Session {
        self.sessions.get_mut(&number).expect("it exists")
    }

    fn await_the_next(&mut self, session: SessionId) {
        if let Some(at) = self.session(session).arrivals.next_at() {
            self.put(at, Happening::Whole(session));
        }
    }

    /// Ends a reading whose patience is used up, or looks again when it can be at the earliest.
    fn look_at_the_clock(&mut self, reading: ReadingId, page: u64) {
        let Some(open) = self.open.get(&reading).filter(|open| open.page == page) else {
            return;
        };
        let (session, now) = (open.session, self.now());
        let left = open.clock.left(&self.sessions[&session].arrivals, now);
        if left > 0 {
            self.put(now + left, Happening::Deadline(reading, page));
        } else {
            self.cancel(reading);
            self.arrive(session, Report::TooSlow(reading));
        }
    }

    /// The driver has nothing more to do with this reading, and the computer stops to send its answer.
    fn cancel(&mut self, reading: ReadingId) {
        // Its answer can still come, and nobody listens any more.
        self.permitted.is_forgotten(reading);
        if let Some(open) = self.open.remove(&reading) {
            let now = self.now();
            let arrivals = &mut self.session(open.session).arrivals;
            arrivals.cancel(|(its, _)| *its == reading, now);
            self.await_the_next(open.session);
        }
    }

    // On the computer

    /// The computer of a session that still lives.
    pub fn at_of(&self, session: SessionId) -> Option<At> {
        let session = self.sessions.get(&session)?;
        session.alive.then_some(session.at)
    }

    pub fn living_session(&self, at: At) -> Option<SessionId> {
        let mut links = self.links.values();
        let session = links.find(|link| link.at == at)?.session?;
        self.sessions[&session].alive.then_some(session)
    }

    fn end_session(&mut self, number: SessionId) {
        let now = self.now();
        self.is_there_until_now(number);
        let real = self.real();
        let session = self.sessions.get_mut(&number).expect("it exists");
        session.alive = false;
        session.ended_at.get_or_insert(real);
        session.arrivals.stall(now);
        let at = session.at;
        self.computers[at].watches.clear();
        self.nobody_reads_at(at);
    }

    pub fn send(&mut self, number: SessionId, report: Report) {
        self.send_after(0, number, report);
    }

    /// Sends a word to the phone. In a session none overtakes another one that was sent before it.
    pub fn send_after(&mut self, span: Millis, number: SessionId, report: Report) {
        let now = self.clock.time().steady;
        if span > 0 {
            // A slow answer holds up nothing else.
            let at = now + span + self.delay;
            return self.put(at, Happening::AtPhone(number, report));
        }
        let session = self.sessions.get_mut(&number).expect("it exists");
        session.last_arrival = session.last_arrival.max(now + self.delay);
        let at = session.last_arrival;
        self.put(at, Happening::AtPhone(number, report));
    }

    fn send_notice(&mut self, session: SessionId, watch: WatchId, service: Service, body: Vec<u8>) {
        let at = self.sessions[&session].at;
        let is_garbled = self.conducts.get(&(at, service)) == Some(&Conduct::GarbledNotices);
        let body = if is_garbled {
            b"{\"kind\":".to_vec()
        } else {
            body
        };
        if service == Service::Board {
            self.board_bytes.1 += body.len();
        } else if service == Service::Room {
            self.page_bytes.1 += body.len();
        }
        self.send(session, Report::Notice(watch, body));
    }

    fn serve(&mut self, session: SessionId, request: Request) {
        let at = self.sessions[&session].at;
        match request {
            Request::Watch(watch, call) => {
                let (service, _) = service_of(&call);
                let mut ends_after = None;
                match self.conducts.get(&(at, service)) {
                    Some(Conduct::Hangs) => return,
                    Some(Conduct::EndsWatches(0, end)) => {
                        return self.send(session, Report::WatchEnded(watch, *end));
                    }
                    Some(Conduct::EndsWatches(span, end)) => ends_after = Some((*span, *end)),
                    _ => {}
                }
                if let Some((span, end)) = ends_after {
                    let request = Request::EndWatch(watch, end);
                    self.put(self.now() + span, Happening::AtComputer(session, request));
                }
                for body in self.computers[at].open_watch(watch, &call, &self.truth) {
                    self.send_notice(session, watch, service, body);
                }
            }
            Request::EndWatch(watch, end) => {
                if self.computers[at].watches.remove(&watch).is_some() {
                    self.send(session, Report::WatchEnded(watch, end));
                }
            }
            Request::Read(reading, calls) => {
                let (service, _) = service_of(&calls[0]);
                let (mut takes, mut arrives) = (0, 0);
                match self.conducts.get(&(at, service)) {
                    Some(Conduct::Hangs) => return,
                    // A room answers with fewer events then, and one alone always fits.
                    Some(Conduct::RefusesReadings(Refusal::TooLarge))
                        if service == Service::Room && calls[0].params.contains("\"limit\":1}") => {
                    }
                    Some(Conduct::RefusesReadings(refusal)) => {
                        return self.send(
                            session,
                            Report::Refused(reading, *refusal, String::new(), None),
                        );
                    }
                    Some(Conduct::LosesReadings) => {
                        return self.send(session, Report::Failed(reading));
                    }
                    Some(Conduct::GarbledAnswers) => {
                        let bodies = vec![b"[{".to_vec(); calls.len()];
                        return self.send(session, Report::Answered(reading, bodies));
                    }
                    Some(Conduct::Slow(span)) => takes = *span,
                    Some(Conduct::LongAnswers(span)) => arrives = *span,
                    _ => {}
                }
                if service == Service::OwnProof
                    && let Some(body) = self.own_proof(at, self.sessions[&session].is_signed)
                {
                    return self.send(session, Report::Answered(reading, vec![body]));
                }
                if service == Service::SenderKeys {
                    let body = self.names_its_keys(at);
                    return self.send_after(takes, session, Report::Answered(reading, vec![body]));
                }
                let computer = &mut self.computers[at];
                let bodies: Result<Vec<_>, _> = (calls.iter())
                    .map(|call| computer.answer(call, &self.truth))
                    .collect();
                let bodies = match bodies {
                    Ok(bodies) => bodies,
                    Err((refusal, code, why)) => {
                        return self.send(session, Report::Refused(reading, refusal, code, why));
                    }
                };
                if service == Service::Permissions {
                    self.serves_a_list(at, reading, &bodies[0]);
                }
                if service == Service::Board {
                    self.board_bytes.1 += bodies.iter().map(Vec::len).sum::<usize>();
                } else if matches!(service, Service::Details | Service::Room) {
                    self.page_bytes.1 += bodies.iter().map(Vec::len).sum::<usize>();
                }
                let answer = Report::Answered(reading, bodies);
                if arrives == 0 {
                    self.send_after(takes, session, answer);
                } else if self.open.contains_key(&reading) {
                    let now = self.now();
                    let arrivals = &mut self.session(session).arrivals;
                    arrivals.push((reading, answer), arrives, now);
                    self.await_the_next(session);
                }
            }
            Request::Check(link) => self.send(session, Report::LinkAlive(link)),
            Request::Chat(order) => self.serves_a_chat(session, at, order),
        }
    }

    // Between the phone and the computers

    fn dial_all(&mut self) {
        for link in self.links.keys().copied().collect::<Vec<_>>() {
            self.dial(link);
        }
    }

    /// The library makes a session by itself whenever there is none.
    fn dial(&mut self, id: LinkId) {
        let Some(link) = self.links.get_mut(&id) else {
            return;
        };
        if self.network && self.reachable[link.at] && link.session.is_none() && !link.dialing {
            link.dialing = true;
            self.put(self.now() + 3 * self.delay, Happening::Dialed(id));
        }
    }

    fn dialed(&mut self, id: LinkId) {
        let Some(link) = self.links.get_mut(&id) else {
            return;
        };
        link.dialing = false;
        if !self.network || !self.reachable[link.at] || self.stopped {
            return;
        }
        let at = link.at;
        if let Some(why) = self.refuses_phone.get(&at).copied() {
            self.net.report(Report::LinkAway(id, Some(why)));
            return;
        }
        if !self.wants_a_signature(at, id) {
            self.session_begins(id, false);
        }
    }

    pub fn session_begins(&mut self, id: LinkId, is_signed: bool) {
        self.last_number += 1;
        let Some(link) = self.links.get_mut(&id) else {
            return;
        };
        if link.session.is_some() || !self.network || !self.reachable[link.at] || self.stopped {
            return;
        }
        let number = SessionId(self.last_number);
        link.session = Some(number);
        let loses = self.entrance.loses_signatures.entry(link.at).or_default();
        let is_lost = *loses > 0;
        *loses = loses.saturating_sub(1);
        let session = Session {
            at: link.at,
            link: id,
            alive: true,
            has_spoken: false,
            is_signed: is_signed && !is_lost,
            ended_at: None,
            last_arrival: 0,
            arrivals: Arrivals::new(),
        };
        self.sessions.insert(number, session);
        if let Some(words) = self.truth.service_words.get(&link.at) {
            self.net.report(Report::ServiceWords(number, words.clone()));
        }
        self.net.report(Report::SessionUp(id, number));
        self.offers_calls(number);
        let at = self.links[&id].at;
        self.says_what_the_vault_offers(at, number);
        self.says_what_the_vault_knows(at, number);
        self.says_that_it_listens(at, number);
        self.library_begins_a_session(at);
        if let Some(bytes) = self.carries {
            self.net
                .report(Report::Carries(id, Carries::FilesForChats(bytes)));
        }
        if self.truth.asked.takes_photos {
            let at = self.links[&id].at;
            let most = self.truth.asked.photos.carries(&at.to_string());
            self.net
                .report(Report::Carries(id, Carries::PhotosForQuestions(most)));
        }
    }

    pub fn arrive(&mut self, number: SessionId, report: Report) {
        self.note_what_is_known(number, &report);
        let session = &self.sessions[&number];
        let link = session.link;
        let is_known = (self.links.get(&link)).is_some_and(|link| link.session == Some(number));
        if !is_known {
            // The phone has given this session up. What the library had already handed over still comes, now and then.
            if !matches!(report, Report::SessionDown(_)) && self.random.once_in(2) {
                self.net.report(report);
            }
            return;
        }
        if self.is_given_up(&report) {
            return;
        }
        if let Report::SessionDown(_) = report {
            self.talks.session_is_over(number);
            let of_this = |(_, session, _): &(At, SessionId, Service)| *session == number;
            let watch = self.watches.iter().find(|(_, watch)| of_this(watch));
            let watch = watch.map(|(watch, _)| *watch);
            self.watches.retain(|_, watch| !of_this(watch));
            self.open.retain(|_, open| open.session != number);
            if let Some(link) = self.links.get_mut(&link) {
                link.session = None;
            }
            // Now and then a watch notices it first.
            if let Some(watch) = watch
                && self.random.once_in(3)
            {
                let gone = Report::WatchEnded(watch, WatchEnd::SessionGone);
                self.net.report(gone);
            }
            self.net.report(report);
            return self.dial(link);
        }
        if let Report::WatchEnded(watch, _) = &report {
            self.watches.remove(watch);
        }
        if let Report::Answered(reading, _) = &report {
            self.a_list_arrives(*reading);
        }
        if let Report::Answered(reading, _)
        | Report::Refused(reading, ..)
        | Report::Failed(reading) = &report
        {
            self.open.remove(reading);
        }
        self.net.report(report);
    }

    /// Carries the orders of the core to the computers.
    pub fn carry_orders(&mut self) {
        self.greets();
        while let Some(order) = self.net.next_order() {
            if let Some(orders) = &mut self.orders {
                orders.push(order.clone());
            }
            match order {
                Order::Account(open) => {
                    assert_ne!(self.account, open, "it's told twice");
                    self.account = open;
                    if open && self.membership.signed_in {
                        // The account's list comes by itself.
                        let list = Report::Joining(phone_core::phone_join::Event::ListThere);
                        self.put(self.now() + 2 * self.delay, Happening::AtPhoneAnyway(list));
                    }
                    if open {
                        self.removals_connect();
                    }
                    self.tally.accounts += u32::from(open);
                }
                Order::CheckAccount => {
                    assert!(self.account, "there's nothing to check");
                    self.tally.account_checks += 1;
                }
                Order::Connect { link, computer } => {
                    let at = self.at_named(&computer);
                    assert!(self.links.values().all(|link| link.at != at), "two links");
                    // Without them, a computer at home would be looked for on the relay only. Only a core tells them.
                    let is_known = !self.network || !self.networks.is_empty();
                    assert!(self.core.is_none() || is_known, "in which network?");
                    self.tally.links += 1;
                    let new = Link {
                        at,
                        session: None,
                        dialing: false,
                    };
                    self.links.insert(link, new);
                    self.dial(link);
                }
                Order::Disconnect(link) => {
                    let link = self.links.remove(&link).expect("the link is open");
                    self.permitted.is_closed(link.at);
                    if let Some(session) = link.session {
                        self.watches.retain(|_, (_, its, _)| *its != session);
                        self.open.retain(|_, open| open.session != session);
                        self.end_session(session);
                    }
                }
                Order::Check(link) => {
                    self.tally.checks += 1;
                    match self.links[&link].session {
                        Some(session) if self.sessions[&session].alive => {
                            self.ask(session, Request::Check(link));
                        }
                        Some(session) => {
                            let down = Happening::AtPhone(session, Report::SessionDown(link));
                            self.put(self.now(), down);
                        }
                        None => self.dial(link),
                    }
                }
                Order::OpenWatch {
                    watch,
                    session,
                    call,
                } => {
                    let (service, _) = service_of(&call);
                    let Some(at) = self.known_session(session) else {
                        self.too_late.push(session);
                        continue;
                    };
                    let twice = (self.watches.iter()).any(|(watch, (its, _, open))| {
                        (*its, *open) == (at, service) && self.params[watch] == call.params
                            || !matches!(service, Service::Board | Service::Room)
                                && (*its, *open) == (at, service)
                    });
                    if service == Service::Room {
                        self.page_bytes.0 += call.params.len();
                    }
                    if service == Service::Board {
                        self.board_bytes.0 += call.params.len();
                    }
                    self.params.insert(watch, call.params.clone());
                    assert!(!twice, "{service:?} is watched twice");
                    *self.tally.watches.entry(service).or_default() += 1;
                    self.opened.push((service, call.params.clone()));
                    self.watches.insert(watch, (at, session, service));
                    self.ask(session, Request::Watch(watch, call));
                }
                Order::CloseWatch(watch) => {
                    if let Some((at, session, _)) = self.watches.remove(&watch)
                        && self.sessions[&session].alive
                    {
                        self.computers[at].watches.remove(&watch);
                    }
                }
                Order::ReadSecrets {
                    session,
                    call,
                    patience,
                } => self.asks_the_vault(session, &call, patience),
                Order::Read {
                    reading,
                    session,
                    calls,
                    patience,
                } => {
                    let (service, _) = service_of(&calls[0]);
                    let Some(at) = self.known_session(session) else {
                        continue;
                    };
                    self.read_from.push((service, at));
                    if self.readings.insert(reading) {
                        self.read_in.push((service, session));
                        *self.tally.readings.entry(service).or_default() += 1;
                        self.tally.more_calls += calls.len() as u32 - 1;
                    } else {
                        self.tally.more_calls += calls.len() as u32;
                    }
                    if service == Service::Board {
                        self.board_bytes.0 += calls[0].params.len();
                    } else if matches!(service, Service::Details | Service::Room) {
                        self.page_bytes.0 += calls[0].params.len();
                    }
                    if service == Service::Permissions {
                        self.permitted.bytes.0 += calls[0].params.len();
                        let told = format!("{}: {reading:?} asks", self.now());
                        self.permitted.tells(told);
                    }
                    self.asked.push((self.now(), service, patience));
                    self.last_number += 1;
                    let (page, now) = (self.last_number, self.now());
                    let clock = Clock::new(&self.sessions[&session].arrivals, patience, now);
                    let open = Open {
                        session,
                        clock,
                        page,
                    };
                    self.open.insert(reading, open);
                    self.put(now + patience, Happening::Deadline(reading, page));
                    self.ask(session, Request::Read(reading, calls));
                }
                Order::ForgetReading(reading) => self.cancel(reading),
                Order::WithdrawChange(_) => {}
                Order::Change {
                    session,
                    change,
                    computer,
                    sequence,
                    call,
                    piece,
                    time,
                    ..
                } => {
                    let what = (call.service, call.operation);
                    self.sequences.push((what, sequence.clone()));
                    let is_stuck = self.stuck.as_ref() == Some(&sequence);
                    if call.operation.starts_with("review.") {
                        self.person.lanes_of_notes.push(sequence.clone());
                    }
                    let at = self.at_named(&computer);
                    if call.operation == "page.bundle" {
                        assert_eq!((sequence, piece), (Sequence::PAGES, None));
                        self.seal_begins(change, at, call, time);
                    } else {
                        let manner = self.manners.get(&at).copied();
                        if is_stuck {
                            self.manners.insert(at, Manner::Vanishes);
                        }
                        let is_it = |its: &mut (&str, Manner)| its.0 == call.operation;
                        if let Some((_, manner)) = self.next_one.take_if(is_it) {
                            self.manners.insert(at, manner);
                        }
                        self.change_begins(change, at, (call, piece), time, session);
                        self.manners.remove(&at);
                        self.manners.extend(manner.map(|manner| (at, manner)));
                    }
                }
                Order::Look {
                    look,
                    computer,
                    call,
                    time,
                } => {
                    let at = self.at_named(&computer);
                    self.look_begins(look, at, call, time);
                }
                Order::LookInSession {
                    look,
                    computer,
                    session,
                    call,
                    time,
                } => {
                    let at = self.at_named(&computer);
                    if call.operation == "realtime.token"
                        && std::mem::take(&mut self.caller.loses_token_session)
                    {
                        self.break_session(at, 0);
                    }
                    if self.living_session(at) == Some(session) {
                        self.look_begins(look, at, call, time);
                    } else {
                        self.report(Report::LookNotSent(look));
                    }
                }
                Order::Fetch {
                    look,
                    computer,
                    call,
                    time,
                    rank,
                } if call.operation == "agent.details" => {
                    // Only a button waits for it, so everything else goes first.
                    assert_eq!(rank, phone_core::phone_documents::Rank::Small);
                    let at = self.at_named(&computer);
                    self.look_begins(look, at, call, time);
                }
                Order::Fetch {
                    look,
                    computer,
                    call,
                    time,
                    rank,
                } => self.fetch_begins(look, &computer, call, time, rank),
                Order::ForgetLook(look) => {
                    self.looks.remove(&look);
                    self.library.is_given_up(look);
                }
                order @ (Order::Proof { .. }
                | Order::Named(_)
                | Order::Joining(_)
                | Order::PrepareLeave(_)
                | Order::ForgetLeave(_)
                | Order::ConfirmLeave(_)
                | Order::SignLeaving(..)
                | Order::MembersChanged) => self.entrance_takes(order),
                Order::Devices(action) => self.asks_the_account(action),
                Order::Removing(order) => self.removal_takes(order),
                Order::Adding(order) => self.adding_takes(order),
                Order::Deleting(action) => self.asks_to_delete(action),
                Order::Route(address) => self.routes(address),
                Order::Network { addresses, proxy } => self.networks.push((addresses, proxy)),
                Order::AppVersion(version) => self.versions.push(version),
                Order::Chat(order) => self.asks_for_a_chat(order),
                Order::Depart(number) => {
                    self.departures.begun.push(number);
                    if !self.departures.holds {
                        self.report(Report::Departed(number));
                    }
                }
                Order::StopDeparting(number) => self.departures.stopped.push(number),
                Order::Post {
                    post,
                    address,
                    body,
                } => self.posts_to_google(post, &address.0, &body.0),
                Order::Feature(_)
                | Order::Web { .. }
                | Order::ForgetWeb(_)
                | Order::ReportContent(_) => {
                    unreachable!("this world does not serve this order")
                }
            }
            assert!(
                self.account || self.links.is_empty(),
                "a link is open without the account"
            );
        }
    }

    pub fn reaches(&self, at: At) -> bool {
        self.network && self.reachable[at]
    }

    /// The account's service answers at once. Nothing waits there, because only the client library can make a card. The way of an
    /// answer is tested with the real driver.
    fn asks_the_account(&mut self, action: Action) {
        let event = match action {
            Action::Read(number) => {
                self.lists_read += 1;
                let end = self
                    .refuses
                    .clone()
                    .map_or(Ok(PendingCards::default()), Err);
                let deletion = match self.refuses {
                    Some(_) => Err(DeletionError::Transport),
                    None => Ok(self.deletion.clone()),
                };
                Event::Read(number, Private(end), Box::new(deletion))
            }
            Action::CancelDeletion(call) => {
                self.cancellings += 1;
                let end = self.cancels_the_deletion();
                let end = match self.loses_cancellings {
                    true => Err(DeletionError::Transport),
                    false => end,
                };
                Event::DeletionAnswered(call, end)
            }
            Action::Renew => Event::Renewed(true),
            Action::Register(call, key) => {
                let Some(error) = self.refuses.clone() else {
                    self.registering = Some((call, key));
                    let message = Private(b"what the service wants signed".to_vec());
                    return self.net.report(Report::SignatureWanted { call, message });
                };
                Event::Registered(call, Err(error))
            }
            Action::GiveSignature(call, Private(end)) => {
                let Some((_, key)) = self.registering.take_if(|(its, _)| *its == call) else {
                    return;
                };
                let library = self.net.library().expect("there is a driver");
                let id = library.own_device_id().expect("it can be read");
                let registration = end.map(|_| {
                    Box::new(PhoneRegistration {
                        account: "01ARZ3NDEKTSV4RRFFQ69G5FA1".into(),
                        lifecycle_generation: "1".into(),
                        device_id: id.expect("it belongs to an account"),
                        approval_generation: "1".into(),
                        phone_key_id: "01ARZ3NDEKTSV4RRFFQ69G5FA2".into(),
                        p256_pubkey_hex: key.to_hex(),
                    })
                });
                let event = Event::Registered(call, registration.map_err(ApprovalError::Signer));
                if self.holds_registrations {
                    self.held = Some(event);
                    return;
                }
                event
            }
            Action::Answer(answer) => {
                let end = Private(Box::new(Err(ApprovalError::Transport)));
                Event::Answered(answer.call, end)
            }
            Action::Abandon(call) => {
                self.registering.take_if(|(its, _)| *its == call);
                return;
            }
            Action::Confirm(mark) => return self.words.push((mark, true)),
            other => panic!("{other:?} isn't for a driver"),
        };
        self.net.report(Report::Devices(event));
    }

    pub fn finishes_the_registration(&mut self) {
        let event = self.held.take().expect("one is on its way");
        self.net.report(Report::Devices(event));
    }

    fn at_named(&self, computer: &ComputerKey) -> At {
        let mut all = 0..self.computers.len();
        let at = all.find(|at| key_of(*at) == computer.as_str());
        at.expect("a computer of this world")
    }

    /// The computer of a session, if the driver still counts it as alive. An order can be for one that has ended, because
    /// the core hasn't heard of the end yet.
    pub fn known_session(&self, number: SessionId) -> Option<At> {
        let session = self.sessions.get(&number)?;
        let link = self.links.get(&session.link)?;
        (link.session == Some(number)).then_some(session.at)
    }

    pub fn ask(&mut self, session: SessionId, request: Request) {
        let at = self.now() + self.delay;
        self.put(at, Happening::AtComputer(session, request));
    }

    // The pages and the truth

    /// Every page shows exactly what is so.
    pub fn check_pages(&self) {
        let app = self.screens.app.as_ref().expect("the first page");
        assert!(self.account, "the account connection isn't open");
        self.check_fonso();
        self.check_details();
        if self.membership.computers.is_empty() {
            assert_eq!(app.stage, Stage::NoComputer);
            assert_eq!(self.screens.home.rows, []);
            assert_eq!(self.screens.bell.rows, []);
            return;
        }
        assert_eq!(app.stage, Stage::Ready);
        let ats: Vec<At> = (0..self.computers.len())
            .filter(|at| self.is_paired(*at))
            .collect();
        let several = ats.len() > 1;

        let listed = app.computers.iter().map(|row| {
            let name = row.name.name.to_string();
            (row.key.clone(), name, row.reach, row.fonsos as usize)
        });
        let paired = ats.iter().map(|at| {
            let there = self.truth.fonsos.values().filter(|its| its.at == *at);
            let key: ComputerKey = key_of(*at).into();
            (key, name_of(*at), Reach::Answering, there.count())
        });
        let paired: BTreeSet<_> = paired.map(|row| format!("{row:?}")).collect();
        let listed: BTreeSet<_> = listed.map(|row| format!("{row:?}")).collect();
        assert_eq!(listed, paired, "the paired computers");

        let rows = &self.screens.home.rows;
        let shown: BTreeSet<&str> = rows.iter().map(|row| row.fonso.as_str()).collect();
        let there: BTreeSet<&str> = self.truth.fonsos.keys().map(String::as_str).collect();
        assert_eq!(shown, there, "the Fonsos on the home page");
        for row in rows {
            let id = row.fonso.as_str();
            let fonso = &self.truth.fonsos[id];
            let is_here = ats.contains(&fonso.at);
            assert_eq!(row.name.as_deref(), Some(fonso.name.as_str()), "{id}");
            let standing = match fonso.doing {
                _ if !is_here => Standing::Elsewhere {
                    name: Some(name_of(fonso.at).into()),
                    not_paired: true,
                },
                Doing::Busy => Standing::Working,
                Doing::Idle(since) => Standing::Idle { since: Some(since) },
                Doing::NotRunning => Standing::NotRunning { ended_at: None },
            };
            assert_eq!(row.standing, standing, "{id}");
            if is_here {
                let words = fonso.words.as_deref();
                let speech = words.map_or(Speech::NothingPosted, |text| {
                    Speech::Words(Arc::new(StyledText::plain(text)))
                });
                assert_eq!(row.speech, speech, "{id}");
            }
            assert_eq!(row.reach, is_here.then_some(Reach::Answering), "{id}");
            assert_eq!(row.on, is_here.then(|| key_of(fonso.at).into()), "{id}");
            let computer = row.computer.as_ref().map(|its| its.name.to_string());
            let its_name = (is_here && several).then(|| name_of(fonso.at));
            assert_eq!(computer, its_name, "{id}");
            let kept = &self.truth.asked.kept;
            let asks = self.truth.open_questions();
            let asks = asks.filter(|(ask, its, at, _)| {
                *its == id && ats.contains(at) && !kept.contains_key(*ask)
            });
            let questions = asks.count();
            let cards = (self.truth.cards.iter()).filter(|((at, _), card)| {
                let has_ended = card.ends_at.is_some_and(|end| end <= self.real());
                ats.contains(at) && card.fonso == id && !has_ended
            });
            let waiting = questions + cards.count();
            assert_eq!(row.badge.waiting as usize, waiting, "what waits at {id}");
        }
        self.check_bell();
    }

    /// Everything that waits stands in the bell, whatever the dock shows.
    pub fn check_bell(&self) {
        let ats: Vec<At> = (0..self.computers.len())
            .filter(|at| self.is_paired(*at))
            .collect();
        let rows = &self.screens.bell.rows;
        let shown: BTreeSet<String> = (rows.iter())
            .map(|row| match &row.key {
                NeedsKey::Approval(key) => format!("{} {}", key.computer, key.id),
                NeedsKey::Feature(key) => format!("{} {}", key.feature, key.code),
                NeedsKey::Question(id) => {
                    let Words::Text(words) = &row.words else {
                        panic!("a question without words");
                    };
                    assert!(!row.moving, "{id} is still moving");
                    format!("{} {id} {words}", row.computer)
                }
            })
            .collect();
        let questions = self.truth.open_questions();
        let questions = questions.filter(|(_, _, at, _)| ats.contains(at));
        let questions = questions
            .map(|(id, _, at, revision)| format!("{} {id} {id}, version {revision}?", key_of(at)));
        let cards = (self.truth.cards.keys()).filter(|(at, _)| ats.contains(at));
        let there: BTreeSet<String> = questions
            .chain(cards.map(|(at, id)| format!("{} {id}", key_of(*at))))
            .collect();
        assert_eq!(shown, there, "what stands in the bell");
        let facts = self.screens.bell.facts.as_ref().expect("the page is there");
        assert_eq!(facts.nothing_waits, there.is_empty());
        assert!(facts.silent.is_empty());
    }

    /// Everything that can be drawn is there: each Fonso near the middle of the dock and each one that asks has exactly its
    /// picture, in its mood and in the right size, and its color.
    pub fn check_faces(&self) {
        let drawable = |id: &FonsoId| {
            let picture = self.truth.fonsos[id.as_str()].picture;
            picture.filter(|picture| picture.can_be_drawn())
        };
        let mut moods: BTreeMap<&FonsoId, Mood> = BTreeMap::new();
        let rows = &self.screens.home.rows;
        let facts = self.screens.home.facts.as_ref();
        let chosen = facts.and_then(|facts| facts.chosen.as_ref());
        let middle = rows.iter().position(|row| Some(&row.fonso) == chosen);
        for (place, row) in rows.iter().enumerate() {
            moods.insert(&row.fonso, row.mood);
            if place.abs_diff(middle.unwrap_or(0)) > 30 {
                // It's drawn when the dock comes near.
                continue;
            }
            if let Some(picture) = drawable(&row.fonso) {
                let file = picture.file(row.mood, self.sizes.dock);
                let face = Face {
                    file: Some(file.into()),
                    color: Some(picture.color()),
                };
                assert_eq!(row.face, face, "{}", row.fonso);
            } else if self.truth.fonsos[row.fonso.as_str()].picture.is_none() {
                assert_eq!(row.face, Face::default(), "{} has none", row.fonso);
            }
        }
        for asker in self.screens.bell.rows.iter().flat_map(|row| &row.fonso) {
            if let Some(picture) = drawable(&asker.fonso) {
                let file = picture.file(moods[&asker.fonso], self.sizes.list);
                assert_eq!(asker.face.file.as_deref(), Some(&*file), "{}", asker.fonso);
            }
        }
        assert!(self.looks.is_empty(), "somebody is still asked");
    }

    /// Takes the faces of those Fonsos out whose picture this version can't draw. They show what they had before, and that's
    /// different from phone to phone.
    pub fn without_old_faces(&self, screens: &mut Screens) {
        let cant_be_drawn = |id: &FonsoId| {
            let picture = self.truth.fonsos[id.as_str()].picture;
            picture.is_some_and(|picture| !picture.can_be_drawn())
        };
        let home = screens.home.rows.iter_mut();
        for row in home.filter(|row| cant_be_drawn(&row.fonso)) {
            row.face = Face::default();
        }
        for asker in screens.bell.rows.iter_mut().flat_map(|row| &mut row.fonso) {
            if cant_be_drawn(&asker.fonso) {
                asker.face = Face::default();
            }
        }
    }

    /// Notes that a computer was there until now, if a service of it has spoken in this session and it still lives.
    fn is_there_until_now(&mut self, number: SessionId) {
        let session = &self.sessions[&number];
        if session.alive && session.has_spoken {
            self.there.insert(session.at, self.clock.time().real);
        }
    }

    /// Notes what the phone surely hears at this moment, before it does.
    ///
    /// In its first minute after a return or a start, a phone can't tell a new word from one that has waited. Then only the
    /// answer to a check counts, because each return orders one.
    fn note_what_is_known(&mut self, number: SessionId, report: &Report) {
        let session = self.sessions.get_mut(&number).expect("it exists");
        let is_word = matches!(
            report,
            Report::Notice(..) | Report::Answered(..) | Report::Refused(..)
        );
        session.has_spoken |= is_word;
        let (at, link) = (session.at, session.link);
        let lives = session.has_spoken;
        if session.alive {
            self.is_there_until_now(number);
        } else if is_word && let Some(ended_at) = session.ended_at {
            // It was on its way when the session ended, and the computer was there until then.
            let there = self.there.entry(at).or_insert(ended_at);
            *there = (*there).max(ended_at);
        }
        let is_current = (self.links.get(&link)).is_some_and(|link| link.session == Some(number));
        let runs = self.core.is_some() && self.front && !self.stopped && self.is_asked;
        let awake_since = self.awake_since.max(self.clock.went_on());
        let is_awake = self.now() - awake_since > MINUTE + 20 * SECOND;
        if is_current && runs && is_awake && lives && is_word {
            let time = self.clock.time();
            self.arriving.insert(at, (time.real, time.steady));
        }
    }

    /// Somebody sets the time of day while the app may run. Whatever is on its way then counts as seen by the new time.
    pub fn sets_the_clock_ahead(&mut self, span: Millis) {
        let real = self.real() + span;
        self.clock.set_real(real);
        for at in 0..self.computers.len() {
            self.there.insert(at, real);
        }
    }

    /// Every "last seen" on the pages is true: never newer than the truth, but for what is on its way. When the page has
    /// everything that the core knows, it's never older either than what the phone surely knew.
    fn last_seen_is_true(&self, is_whole: bool) {
        let last_seen = |reach: Reach| match reach {
            Reach::Connecting { last_answer }
            | Reach::Silent { last_answer, .. }
            | Reach::Refused { last_answer }
            | Reach::NotPaired { last_answer }
            | Reach::TooOld { last_answer, .. } => last_answer,
            Reach::Answering | Reach::Updating => None,
        };
        let several = self.membership.computers.len() > 1;
        for row in &self.screens.home.rows {
            let Some(seen) = row.reach.and_then(last_seen) else {
                continue;
            };
            let named = row.computer.as_ref().map(|its| its.name.to_string());
            let mut all = 0..self.computers.len();
            let at = all.find(|at| {
                self.is_paired(*at) && (named == Some(name_of(*at)) || named.is_none() && !several)
            });
            // The page can be from before the computer was unpaired.
            let Some(at) = at else { continue };
            let lives = self.living_session(at);
            let lives = lives.filter(|number| self.sessions[number].has_spoken);
            let there = lives.map(|_| self.real()).or(self.there.get(&at).copied());
            let latest = there.expect("somebody has seen it") + ON_ITS_WAY;
            assert!(
                seen <= latest,
                "seen at {seen}, and it was there until {there:?}"
            );
            if is_whole && let Some(known) = self.known.get(&at) {
                assert!(seen >= *known, "seen at {seen}, and known at {known}");
            }
        }
    }

    /// A page that was drawn: its board was the Fonso's at some moment, and if the page names one, at that moment or
    /// later. So no old board has looked new, and none of another Fonso was there.
    fn was_so(&self, page: &FonsoPage) {
        let facts = page.board();
        if facts.state != BoardState::Board {
            assert_eq!(page.titles(), [""; 0], "lanes of nothing");
            return;
        }
        let id = page.fonso.as_str();
        let mut titles = page.titles();
        titles.sort_unstable();
        // What was so until a moment was so until a change that the phone hasn't heard of yet, because it's on its way.
        let from = facts.as_of.map(|at| at - ON_ITS_WAY);
        let history = &self.history[id];
        let ends = history.iter().skip(1).map(|(at, _)| Some(*at));
        let mut boards = history.iter().zip(ends.chain([None]));
        let was_so = boards.any(|((_, board), end)| {
            let count = (*board).min(LANES);
            let its: Vec<String> = (0..count)
                .map(|lane| format!("board {board}, lane {lane}"))
                .collect();
            its == titles && end.is_none_or(|end| from.is_none_or(|from| from <= end))
        });
        assert!(
            was_so,
            "{id} shows {titles:?} {facts:?}, and had {history:?}"
        );
    }

    /// The page of a Fonso that is shown says what is so.
    pub fn check_fonso(&self) {
        let View::Fonso(id) = &self.view else {
            return;
        };
        let page = self.screens.fonso.as_ref().expect("the page is there");
        assert_eq!(page.fonso, *id, "another Fonso's page");
        let row = page
            .lanes
            .facts
            .as_ref()
            .and_then(|facts| facts.row.as_ref());
        let of_home = self.screens.home.rows.iter().find(|row| row.fonso == *id);
        assert_eq!(row, of_home, "{id}");
        let is_its_own = |need: &&NeedsRow| need.fonso.as_ref().is_some_and(|its| its.fonso == *id);
        let needs: Vec<&NeedsRow> = self.screens.bell.rows.iter().filter(is_its_own).collect();
        assert_eq!(page.needs.rows.iter().collect::<Vec<_>>(), needs, "{id}");

        let fonso = self.truth.fonsos.get(id.as_str());
        let Some(fonso) = fonso.filter(|fonso| self.is_paired(fonso.at)) else {
            // Nobody can say anything new, and the page doesn't claim to.
            let facts = page.board();
            let is_old = facts.as_of.is_some();
            assert!(is_old || facts.state == BoardState::NotReadYet, "{facts:?}");
            return;
        };
        let answer = (self.truth.board(fonso.at, id.as_str())).expect("it's there");
        let answer = phone_board::read_board(answer.to_string().as_bytes());
        let Ok(phone_board::Reading::Board(board)) = answer else {
            panic!("a whole board");
        };
        let ats = |at: At| self.is_paired(at);
        let name = |id: &FonsoId| Some(self.truth.fonsos.get(id.as_str())?.name.as_str().into());
        let parked = |id: &QuestionId| {
            let mut fonsos = self.truth.fonsos.values();
            let is_open = fonsos.any(|its| ats(its.at) && its.questions.contains_key(id.as_str()));
            let since = self.truth.asked.kept.get(id.as_str()).filter(|_| is_open)?;
            Some(Parked {
                since: Some(*since),
            })
        };
        let so = board.page(self.real(), name, parked);
        let now = so
            .lanes
            .into_iter()
            .map(|lane| LaneRow { lane, later: None });
        let later = so.later.into_iter().map(|its| LaneRow {
            lane: its.lane,
            later: Some(its.next),
        });
        assert_eq!(
            page.lanes.rows,
            now.chain(later).collect::<Vec<_>>(),
            "{id}"
        );
        let facts = page.board();
        assert_eq!(facts.state, BoardState::Board);
        assert_eq!(facts.as_of, None, "{id} isn't up to date");
        assert_eq!(facts.trouble, None);
        assert_eq!(facts.running, so.running);
    }

    pub fn is_paired(&self, at: At) -> bool {
        let key = key_of(at);
        (self.membership.computers.iter()).any(|computer| computer.key.as_str() == key)
    }

    /// Whether something came that the pages couldn't read.
    pub fn unread(&self) -> Vec<(String, UnreadKind, String)> {
        let notes = self.notes.lock().expect("nobody panics with it");
        let unread = notes.iter().filter_map(|note| match note {
            Note::Unreadable {
                part, kind, reason, ..
            } => Some((format!("{part:?}"), *kind, reason.clone())),
            _ => None,
        });
        unread.collect()
    }

    pub fn forget_the_past(&mut self) {
        self.tally = Tally::default();
        self.read_in.clear();
        self.opened.clear();
        self.asked.clear();
        self.board_bytes = (0, 0);
        self.page_bytes = (0, 0);
        self.permitted.bytes = (0, 0);
        self.screens.batches.clear();
    }

    /// Opens the app in a world that is well, and waits until everything is there and nothing happens any more.
    pub fn comes_to_rest(&mut self) {
        self.comes_to_rest_with_its_tally();
        self.forget_the_past();
    }

    /// The same, for a test about what that has cost.
    pub fn comes_to_rest_with_its_tally(&mut self) {
        if self.core.is_none() {
            self.open();
        }
        self.run(2 * MINUTE);
        assert_eq!(self.core().wake_at(), None, "it still waits for something");
    }
}

/// A world with one computer with these many Fonsos, in which the app is open and nothing happens.
pub fn at_rest(fonsos: usize) -> World {
    let mut world = World::new(1, 1);
    world.change_truth(|truth| {
        for _ in 0..fonsos {
            truth.hire(0);
        }
    });
    world.comes_to_rest();
    world.check_pages();
    world
}
