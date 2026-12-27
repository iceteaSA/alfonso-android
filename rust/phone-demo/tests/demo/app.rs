//! The core with the world, step by step in simulated time, and what a screen would have of it.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use phone_core::phone_alerts::Alerts;
use phone_core::phone_approval::Page as ApprovalPage;
use phone_core::phone_chat::{self, Facts as ChatFacts, Row as ChatRow, Says};
use phone_core::phone_question::{DecimalMark, Page as QuestionPage};
use phone_core::{
    AccountFacts, Alarm, Answer, AppFacts, ApprovalKeyIs, Ask, BellFacts, Change, Clock, Command,
    ComputerKey, Computers, Config, Content, DemoKeys, Driver, End, FonsoFacts, Given, HomeRow,
    Keyed, Kind, LaneRow, LibraryStore, ListChange, Millis, Moment, NeedsRow, Note, OnFeature,
    Order, Outside, PageInput, PageNumber, Painter, PhoneNetwork, ProofAnswer, Reports, RoomLine,
    RoomPageFacts, RoomPageRow, RoomsFacts, Sizes, Stepped, Time, View,
};
use phone_demo::Player;
use phone_pictures::{Color, Drawing};

/// The world's time, moved by the test.
#[derive(Default)]
struct Now(Mutex<(Millis, Millis)>);

impl Clock for Now {
    fn now(&self) -> Time {
        let (now, real) = *self.0.lock().expect("nobody panics with it");
        Time::unanchored(1_000 + now, 500 + now, real)
    }

    fn sleep(&self, _: Moment, _: &Arc<Alarm>) -> Option<Duration> {
        unreachable!("no thread sleeps here")
    }
}

/// Drawing is tried elsewhere, and it would take most of the time here.
struct NoPictures;

impl Painter for NoPictures {
    fn draw(&self, _: &Drawing) -> Option<Vec<u8>> {
        None
    }

    fn color(&self, _: &[u8], _: &str, _: u32) -> Option<Color> {
        None
    }
}

/// Only notes the orders. The test carries them to the world.
struct Notes(Arc<Mutex<VecDeque<Order>>>);

impl Driver for Notes {
    fn take(&mut self, order: Order) {
        self.0
            .lock()
            .expect("nobody panics with it")
            .push_back(order);
    }
}

/// The same number gives the same run.
pub struct Dice(pub u64);

impl Dice {
    pub fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % end
    }
}

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("phone-demo-{}-{number}", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        fs::create_dir_all(&path).expect("a folder for the test");
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub struct App {
    computers: Computers,
    core: Stepped,
    pub player: Player,
    now: Millis,
    clock: Arc<Now>,
    orders: Arc<Mutex<VecDeque<Order>>>,
    reports: Arc<Mutex<Option<Reports>>>,
    /// The store of a core that has made its driver, until the world has it.
    store: Arc<Mutex<Option<Arc<LibraryStore>>>>,
    pub home: Vec<HomeRow>,
    pub bell: Vec<NeedsRow>,
    pub bell_facts: BellFacts,
    pub app: Option<AppFacts>,
    pub rooms: Option<RoomsFacts>,
    pub room_list: Vec<RoomLine>,
    pub needs: Vec<NeedsRow>,
    pub lanes: Vec<LaneRow>,
    pub fonso: Option<FonsoFacts>,
    pub question: Option<(PageNumber, QuestionPage)>,
    pub approval: Option<(PageNumber, ApprovalPage)>,
    pub account: Option<AccountFacts>,
    pub chat: Vec<ChatRow>,
    pub chat_number: PageNumber,
    /// Batches of pages that have no place of their own here. One tap can give batches for several pages.
    pub other: Vec<Content>,
    pub features: BTreeMap<PageNumber, phone_core::phone_feature::Parcel>,
    /// Every page of a feature in the order in which the app got it.
    pub feature_pages: Vec<(Millis, PageNumber, phone_core::phone_feature::Parcel)>,
    pub chat_facts: ChatFacts,
    pub room: Vec<RoomPageRow>,
    pub room_facts: Option<RoomPageFacts>,
    /// The name of the approval key in the phone's key store.
    pub approval_key: Option<String>,
    /// How each command has ended.
    pub ends: BTreeMap<u64, End>,
    /// What Android would answer when the person is to be checked.
    pub checks: Vec<(u64, Ask)>,
    last_command: u64,
    pub taken: Vec<String>,
    pub notes: Arc<Mutex<Vec<Note>>>,
    /// How many reports the world has sent, each with its moment.
    pub arrived: Rc<RefCell<Vec<(Millis, String)>>>,
    _folder: Folder,
}

impl App {
    /// Opens the app at this moment of the world, for which the test world stands in for the real one.
    pub fn open(player: Player, now: Millis) -> Self {
        Self::with(player, now, Computers::Real, Arc::new(Vec::new))
    }

    /// Opens the app as a demo. Android isn't there: a question to it is a failure.
    pub fn demo(player: Player) -> Self {
        Self::with(player, 0, Computers::Demo, Arc::new(Vec::new))
    }

    pub fn demo_with_features(player: Player) -> Self {
        Self::with(player, 0, Computers::Demo, Arc::new(phone_all::all))
    }

    fn with(
        mut player: Player,
        now: Millis,
        computers: Computers,
        features: phone_core::MakeFeatures,
    ) -> Self {
        player.is_left();
        player.run(now);
        let folder = Folder::new();
        let clock = Arc::new(Now::default());
        *clock.0.lock().expect("nobody panics with it") = (now, player.time_of_day(now));
        let orders = Arc::<Mutex<VecDeque<Order>>>::default();
        let reports = Arc::<Mutex<Option<Reports>>>::default();
        let notes = Arc::<Mutex<Vec<Note>>>::default();
        let config = Config {
            starts: 1,
            phone: phone_core::phone_join::GivenNames::default(),
            computers,
            folder: folder.0.join("store"),
            cache_folder: folder.0.join("cache"),
            sizes: Sizes {
                dock: 96,
                sheet: 72,
                list: 48,
                call: 250,
            },
            app_version: "1".into(),
            fresh_cache: false,
            files_folder: folder.0.join("outgoing"),
            voice_folder: folder.0.join("voice"),
            has_microphone: true,
            front: true,
            view: View::Home,
            open: None,
            decimal_mark: DecimalMark::Point,
            network: Some(PhoneNetwork::default()),
            seed: 1,
            on_screen: Vec::new(),
        };
        let (its_orders, its_reports, its_notes) = (orders.clone(), reports.clone(), notes.clone());
        let store = Arc::<Mutex<Option<Arc<LibraryStore>>>>::default();
        let its_store = store.clone();
        let outside = Outside {
            demo_keys: DemoKeys::default(),
            clock: clock.clone(),
            driver: Box::new(move |reports, library| {
                *its_store.lock().expect("nobody panics with it") = Some(library);
                *its_reports.lock().expect("nobody panics with it") = Some(reports);
                Box::new(Notes(its_orders.clone()))
            }),
            record: Arc::new(move |note| {
                its_notes.lock().expect("nobody panics with it").push(note)
            }),
            recorder: phone_core::recorder(&config.cache_folder, clock.clone()),
            alerts: Arc::new(Alerts::new(&folder.0.join("alerts"), "1")),
            features,
        };
        let core = Stepped::open(config, outside, Arc::new(NoPictures));
        let mut app = Self {
            computers,
            core,
            player,
            now,
            clock,
            orders,
            reports,
            home: Vec::new(),
            bell: Vec::new(),
            bell_facts: BellFacts::default(),
            app: None,
            rooms: None,
            room_list: Vec::new(),
            needs: Vec::new(),
            lanes: Vec::new(),
            fonso: None,
            question: None,
            approval: None,
            account: None,
            chat: Vec::new(),
            chat_number: 0,
            other: Vec::new(),
            features: BTreeMap::new(),
            feature_pages: Vec::new(),
            chat_facts: ChatFacts::default(),
            room: Vec::new(),
            room_facts: None,
            approval_key: None,
            ends: BTreeMap::new(),
            checks: Vec::new(),
            // The world's own posts have the first ones.
            last_command: 100,
            taken: Vec::new(),
            store,
            notes,
            arrived: Rc::default(),
            _folder: folder,
        };
        app.settle();
        app
    }

    pub fn run_until(&mut self, end: Millis) {
        loop {
            self.settle();
            // The core counts from another beginning.
            let timer = self.core.wake_at().map(|at| at - 1_000);
            let next = self.player.wake_at().into_iter().chain(timer).min();
            let Some(next) = next.filter(|next| *next <= end) else {
                break;
            };
            self.now = self.now.max(next);
            self.tell_time();
        }
        self.now = end;
        self.tell_time();
        self.settle();
    }

    /// As on a slow phone: every thread does one thing now and then, and time goes on although something waits.
    pub fn stumbles(&mut self, end: Millis, weights: [u64; 5], dice: &mut Dice) {
        let mut idle = 0;
        while self.now < end {
            let at = dice.below(weights.iter().sum::<u64>());
            let mut sum = 0;
            let who = weights
                .iter()
                .position(|weight| {
                    sum += weight;
                    at < sum
                })
                .unwrap_or(0);
            let did = match who {
                0 => self.core.turn(),
                1 => self.core.store() | self.core.read(),
                2 => {
                    let order = self.orders.lock().expect("nobody panics").pop_front();
                    let did = order.is_some();
                    if let Some(order) = order {
                        self.taken.push(format!(
                            "{} {}",
                            self.now,
                            format!("{order:?}").chars().take(400).collect::<String>()
                        ));
                        self.player.take(order, self.now);
                    }
                    did
                }
                3 => {
                    let all = self.player.run(self.now);
                    let did = !all.is_empty();
                    for report in all {
                        self.arrived
                            .borrow_mut()
                            .push((self.now, format!("{report:?}")));
                        let reports = self.reports.lock().expect("nobody panics with it");
                        reports.as_ref().expect("there is a driver").send(report);
                    }
                    did
                }
                _ => match self.core.next(None) {
                    Some(given) => {
                        self.take(given);
                        true
                    }
                    None => false,
                },
            };
            idle = if did { 0 } else { idle + 1 };
            if idle > 60 || dice.below(8) == 0 {
                idle = 0;
                self.now = (self.now + 1 + dice.below(40) as i64).min(end);
                self.tell_time();
            }
        }
    }

    pub fn signal(&self, signal: phone_core::Signal) {
        self.core.signal(signal);
    }

    fn tell_time(&self) {
        let time = (self.now, self.player.time_of_day(self.now));
        *self.clock.0.lock().expect("nobody panics with it") = time;
    }

    fn settle(&mut self) {
        loop {
            let mut did = self.core.turn()
                | self.core.store()
                | self.core.read()
                | self.core.works_in_the_folder()
                | self.core.reads_a_document()
                | self.core.colors_code()
                | self.core.works_on_the_record();
            let library = self.store.lock().expect("nobody panics with it").take();
            if let Some(library) = library {
                self.player.begins(library, self.now);
                did = true;
            }
            while let Some(order) = {
                let mut orders = self.orders.lock().expect("nobody panics with it");
                orders.pop_front()
            } {
                self.taken.push(format!(
                    "{} {}",
                    self.now,
                    format!("{order:?}").chars().take(400).collect::<String>()
                ));
                self.player.take(order, self.now);
                did = true;
            }
            for report in self.player.run(self.now) {
                self.arrived
                    .borrow_mut()
                    .push((self.now, format!("{report:?}")));
                let reports = self.reports.lock().expect("nobody panics with it");
                reports.as_ref().expect("there is a driver").send(report);
                did = true;
            }
            for command in self.player.done_before(self.now) {
                self.core.command(command);
                did = true;
            }
            while let Some(given) = self.core.next(None) {
                self.take(given);
                did = true;
            }
            if !did {
                break;
            }
        }
    }

    fn take(&mut self, given: Given) {
        match given {
            Given::Question(question) => {
                assert_eq!(
                    self.computers,
                    Computers::Real,
                    "a demo asks Android: {question:?}"
                );
                // A phone whose key store hands everything back as it was.
                let answer = match question.ask {
                    Ask::UnwrapKeys(key) => Answer::Key(key.into()),
                    Ask::WrapKey(key) => Answer::Key(key),
                    Ask::NewProofKey { .. } => Answer::Proof(ProofAnswer::Chain(vec![vec![1]])),
                    Ask::Sign { .. } => Answer::Proof(ProofAnswer::Signature(vec![1])),
                    Ask::DeleteKey(_) => Answer::Deleted,
                    Ask::LookAtApprovalKey(_) if self.approval_key.is_none() => {
                        Answer::ApprovalKey(ApprovalKeyIs::Missing)
                    }
                    Ask::LookAtApprovalKey(key) | Ask::ApprovalKey { key, .. } => {
                        self.approval_key = Some(key);
                        Answer::ApprovalKey(ApprovalKeyIs::There {
                            key: a_public_key(),
                            chain: vec![b"a certificate".to_vec()],
                        })
                    }
                    Ask::TapKey { .. } => Answer::ApprovalKey(ApprovalKeyIs::There {
                        key: a_public_key(),
                        chain: vec![b"a certificate".to_vec()],
                    }),
                    Ask::SignApproval { .. } | Ask::SignByTap { .. } => Answer::Signed(vec![1]),
                    Ask::MakeSmaller(_) => Answer::Smaller(None),
                    // The test looks at it and answers.
                    ask @ (Ask::Check { .. }
                    | Ask::CheckFor(_)
                    | Ask::ForAFeature(_)
                    | Ask::CheckToRun(_)
                    | Ask::SignIn(_)) => {
                        return self.checks.push((question.number, ask));
                    }
                };
                self.command(None, Kind::Answer(question.number, answer));
            }
            Given::Batch(batch) => match batch.content {
                Content::App(facts) => self.app = Some(*facts),
                Content::Home(change, _) => apply(&mut self.home, change),
                Content::Bell(change, facts) => {
                    apply(&mut self.bell, change);
                    self.bell_facts = facts;
                }
                Content::Rooms { rooms, posts, .. } => {
                    apply(&mut self.room_list, rooms);
                    self.rooms = Some(posts);
                }
                Content::Fonso(news) => {
                    apply(&mut self.needs, news.needs);
                    apply(&mut self.lanes, news.lanes);
                    self.fonso = Some(news.facts);
                }
                Content::Question(number, page) => self.question = Some((number, *page)),
                Content::Approval { number, page, .. } => self.approval = Some((number, *page)),
                Content::Account(facts) => self.account = Some(*facts),
                Content::Room(news) => {
                    apply(&mut self.room, news.rows);
                    self.room_facts = Some(news.facts);
                }
                Content::Chat(number, batch) => {
                    self.chat_number = number;
                    if batch.is_new {
                        self.chat.clear();
                    }
                    // What a step means is said in one place for every screen.
                    phone_chat::apply(&mut self.chat, &batch.changes).expect("it leads on");
                    self.chat_facts = batch.facts;
                }
                Content::Feature { number, page, .. } => {
                    if let Some(page) = page {
                        self.feature_pages.push((self.now, number, page.clone()));
                        self.features.insert(number, page);
                    } else {
                        self.features.remove(&number);
                    }
                }
                other @ (Content::Permissions(..)
                | Content::Details(_)
                | Content::Notes(_)
                | Content::Document(_)
                | Content::Version(_)
                | Content::Commands(..)
                | Content::ChatPictures(..)
                | Content::ChatFaces(..)
                | Content::ChatLinks(..)
                | Content::Step(_)
                | Content::Search(_)
                | Content::Fields(_)
                | Content::Record(_)
                | Content::Storage(_)
                | Content::Calls(_)
                | Content::Share(_)
                | Content::Shortcuts(_)
                | Content::RoomLinks(_)
                | Content::Filter(_)) => self.other.push(other),
            },
            Given::Reply(reply) => _ = self.ends.insert(reply.id, reply.end),
            Given::Nothing
            | Given::DeleteTheOld { .. }
            | Given::TakeBack(_)
            | Given::TakeAway(_)
            | Given::Alert { .. }
            // Nobody speaks here.
            | Given::Recorder(_)
            | Given::Call(_) => {}
            Given::Show(place) => panic!("nobody has tapped an alert: {place:?}"),
            Given::GoTo(place) => panic!("no page beside the core is there: {place:?}"),
            Given::Opens { feature, what } => {
                self.command(None, Kind::Feature(OnFeature::Open { feature, what }));
            }
            Given::StartOver => panic!("nobody has signed out"),
            Given::Stopped { why, .. } => panic!("the core has stopped: {why}"),
            Given::Closed => panic!("nobody has closed it"),
        }
    }

    /// What stands in the open chat, by whom: the person or the Fonso.
    pub fn said(&self) -> Vec<(bool, String)> {
        let words = self.chat.iter().filter_map(|row| match &row.says {
            Says::Person(person) => Some((true, person.text.clone())),
            Says::Words(words) => Some((false, words.words.plain())),
            Says::Own(own) => panic!("it hasn't arrived: {own:?}"),
            _ => None,
        });
        words.collect()
    }

    pub fn now(&self) -> Millis {
        self.now
    }

    /// Ask for a resource as the local page viewer would, without making a network request.
    pub fn web_file(
        &self,
        page: PageNumber,
        file: u64,
    ) -> std::sync::mpsc::Receiver<Option<phone_core::phone_documents::Stored>> {
        self.core.asks_for_a_file(page, file)
    }

    /// The person does something. Returns the number of the command.
    pub fn command(&mut self, computer: Option<ComputerKey>, kind: Kind) -> u64 {
        self.last_command += 1;
        self.core.command(Command {
            id: self.last_command,
            again: false,
            computer,
            seen_revision: None,
            kind,
        });
        self.last_command
    }

    /// The person does something on the open page.
    pub fn on_page(&mut self, page: PageNumber, input: PageInput) {
        self.command(None, Kind::OnPage(page, input));
        self.run_until(self.now + 1_000);
    }

    /// The home page without its order, which depends on what was before.
    pub fn home_by_name(&self) -> BTreeMap<String, HomeRow> {
        let row = |row: &HomeRow| {
            (
                row.name.as_deref().unwrap_or_default().to_owned(),
                row.clone(),
            )
        };
        self.home.iter().map(row).collect()
    }
}

/// A public key as Android encodes it. The point is the one that the curve P-256 is defined with.
fn a_public_key() -> Vec<u8> {
    let hex = "3059301306072A8648CE3D020106082A8648CE3D030107034200\
               046B17D1F2E12C4247F8BCE6E563A440F277037D812DEB33A0F4A13945D898C296\
               4FE342E2FE1A7F9B8EE7EB4A7C0F9E162BCE33576B315ECECBB6406837BF51F5";
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).expect("two digits");
    (0..hex.len()).step_by(2).map(byte).collect()
}

fn apply<R: Keyed>(rows: &mut Vec<R>, change: ListChange<R>) {
    let steps = match change {
        ListChange::Fresh(fresh) => return *rows = fresh,
        ListChange::Changes(steps) => steps,
    };
    let place = |rows: &[R], key: &R::Key| {
        let found = rows.iter().position(|row| row.key() == key);
        found.expect("a step names a row that is there")
    };
    for step in steps {
        match step {
            Change::Remove(key) => {
                rows.remove(place(rows, &key));
            }
            Change::Put { after, row } => {
                let at = after.map_or(0, |after| place(rows, &after) + 1);
                rows.insert(at, row);
            }
            Change::Replace(row) => {
                let at = place(rows, row.key());
                rows[at] = row;
            }
        }
    }
}
