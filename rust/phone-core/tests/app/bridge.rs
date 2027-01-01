//! The five functions with their real threads. Time moves only when a test says so, and a thread that has to hang waits at
//! a gate that the test opens.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Barrier, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use cortexkit_fed_client::approvals::PendingCards;
use phone_core::phone_alerts::{self, Alerts, Message, Now};
use phone_core::phone_devices::{Action, Event, PhoneRegistration, Private};
use phone_core::{
    ChangeEnd, Command, Computers, Config, Cores, DemoKeys, Driver, End, Given, Handle, Kind,
    Leaving, LeavingStep, Library, Look, MakeDriver, Next, Note, OnLeaving, Order, Outside,
    Painter, Report, Reports, SessionId, Signal, Stage, View,
};

use crate::computer::Computer;
use crate::entrance::{is_member, joined, with_store};
use crate::library::Library as FilesOfFonsos;
use crate::screens::{Keystore, Screens, public_key};
use crate::support::{DAY, Folder, HOUR, Random, SECOND, START, TestClock};
use crate::truth::Truth;
use crate::world::member_of;

/// Only stops a test that hangs. No test passes or fails because of how long something takes.
const TOO_LONG: Duration = Duration::from_secs(30);

/// The call returns after this time in front, whatever happens.
const SIGN_OF_LIFE: i64 = 20 * SECOND;

pub fn until(what: &str, done: impl Fn() -> bool) {
    let began = Instant::now();
    while !done() {
        assert!(began.elapsed() < TOO_LONG, "never happened: {what}");
        thread::yield_now();
    }
}

/// Where a planted hang stands still until the test lets it go.
#[derive(Default)]
pub struct Gate {
    state: Mutex<(usize, bool)>,
    changed: Condvar,
}

impl Gate {
    pub fn hang(&self) {
        let mut state = self.state.lock().expect("nobody panics with it");
        state.0 += 1;
        self.changed.notify_all();
        while !state.1 {
            state = self.changed.wait(state).expect("nobody panics with it");
        }
    }

    pub fn reached(&self) {
        until("a thread hangs at the gate", || {
            self.state.lock().expect("nobody panics with it").0 > 0
        });
    }

    pub fn open(&self) {
        self.state.lock().expect("nobody panics with it").1 = true;
        self.changed.notify_all();
    }
}

/// A page for which something is watched that isn't watched otherwise.
fn a_fonso() -> View {
    View::Fonso("agent_0001".into())
}

/// What the driver does with the order to watch a board, which a test can cause with one command. It's done on the
/// thread of the work loop, so whatever goes wrong there goes wrong in the loop.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum OnBoard {
    #[default]
    Serves,
    Hangs,
    Panics,
    /// The thread that holds the reports ends.
    Dies,
}

/// A computer right behind the driver: every order is answered before `take` returns.
struct AtOnce {
    computer: Computer,
    truth: Truth,
    reports: Option<Reports>,
    on_board: OnBoard,
    gate: Arc<Gate>,
    orders: Arc<Mutex<Vec<Order>>>,
    library: Arc<Mutex<FilesOfFonsos>>,
    leave_review: Option<u64>,
}

impl AtOnce {
    fn report(&self, report: Report) {
        if let Some(reports) = &self.reports {
            reports.send(report);
        }
    }
}

impl Driver for AtOnce {
    fn take(&mut self, order: Order) {
        if let Order::OpenWatch { call, .. } = &order
            && call.operation == "board.versions_watch"
        {
            match self.on_board {
                OnBoard::Serves => {}
                OnBoard::Hangs => self.gate.hang(),
                OnBoard::Panics => panic!("asked to panic"),
                OnBoard::Dies => self.reports = None,
            }
        }
        self.orders
            .lock()
            .expect("nobody panics with it")
            .push(order.clone());
        match order {
            Order::Connect { link, .. } => self.report(Report::SessionUp(link, SessionId(1))),
            Order::Check(link) => self.report(Report::LinkAlive(link)),
            // Nobody opens a chat here.
            Order::Chat(_)
            | Order::Feature(_)
            | Order::Web { .. }
            | Order::ForgetWeb(_)
            | Order::Post { .. } => {}
            Order::Fetch { look, call, .. } => {
                let mut library = self.library.lock().expect("nobody panics with it");
                if !library.withholds(&call) {
                    let answer = library.serve(0, &call);
                    self.report(Report::Looked(look, Some(answer), None));
                }
            }
            Order::OpenWatch { watch, call, .. } => {
                for body in self.computer.open_watch(watch, &call, &self.truth) {
                    self.report(Report::Notice(watch, body));
                }
            }
            Order::Read { reading, calls, .. } => {
                let bodies = calls
                    .iter()
                    .map(|call| self.computer.read(call, &self.truth));
                let bodies = bodies.collect();
                self.report(Report::Answered(reading, bodies));
            }
            Order::Change { change, call, .. } if call.operation == "page.bundle" => {
                let mut library = self.library.lock().expect("nobody panics with it");
                let answer = library.serve(0, &call);
                self.report(Report::ChangeEnded(change, ChangeEnd::Ran(answer)));
            }
            // This computer knows nothing of approval keys.
            Order::LookInSession { look, .. } => self.report(Report::Looked(look, None, None)),
            Order::Look { look, call, .. } if call.service == "callosum" => {
                self.report(Report::Looked(look, None, None));
            }
            Order::Look { look, call, .. } => {
                let body = self.computer.read(&call, &self.truth);
                self.report(Report::Looked(
                    look,
                    Some(phone_core::Said::Body(body)),
                    None,
                ));
            }
            Order::Account(_)
            | Order::CheckAccount
            | Order::Network { .. }
            | Order::AppVersion(_)
            | Order::Named(_)
            | Order::Joining(phone_core::phone_join::Action::ListenForOffers(_)) => {}
            Order::PrepareLeave(review) => {
                self.leave_review = Some(review);
                self.report(Report::LeavePrepared(review, Ok(false)));
            }
            Order::ForgetLeave(review) => {
                self.leave_review.take_if(|number| *number == review);
            }
            Order::ConfirmLeave(review) => {
                let ready = self
                    .leave_review
                    .take_if(|number| *number == review)
                    .is_some();
                self.report(Report::Left(
                    review,
                    if ready { Leaving::Gone } else { Leaving::Stale },
                ));
            }
            Order::Devices(Action::Read(number)) => {
                let nothing = Private(Ok(PendingCards::default()));
                self.report(Report::Devices(Event::Read(
                    number,
                    nothing,
                    Box::new(Ok(None)),
                )));
            }
            Order::Disconnect(_)
            | Order::CloseWatch(_)
            | Order::ForgetReading(_)
            | Order::ForgetLook(_)
            // This driver has no service that could say what other devices have added.
            | Order::Adding(_)
            | Order::WithdrawChange(_) => {}
            Order::Change { .. }
            | Order::Proof { .. }
            | Order::Joining(_)
            | Order::Devices(_)
            | Order::Removing(_)
            | Order::Deleting(_)
            | Order::ReportContent(_)
            | Order::Route(_)
            | Order::SignLeaving(..)
            | Order::ReadSecrets { .. }
            | Order::Depart(_)
            | Order::StopDeparting(_)
            | Order::MembersChanged => unreachable!(),
        }
    }
}

/// What this phone has for alerts, in a folder beside the store's files. Nobody says here that any may be shown.
fn no_alerts(folder: &Path) -> Arc<Alerts> {
    Arc::new(Alerts::new(&folder.join("alerts"), "1.0"))
}

pub struct Test {
    alerts: Arc<Alerts>,
    pub cores: Arc<Cores>,
    pub clock: Arc<TestClock>,
    pub folder: Folder,
    pub cache: Folder,
    pub gate: Arc<Gate>,
    orders: Arc<Mutex<Vec<Order>>>,
    /// The files of the computer.
    pub library: Arc<Mutex<FilesOfFonsos>>,
    pub screens: Screens,
    /// The Fonsos have pictures.
    pub paints: bool,
    /// Draws them.
    pub painter: Arc<dyn Painter>,
    pub notes: Arc<Mutex<Vec<Note>>>,
}

impl Test {
    pub fn new() -> Self {
        let folder = Folder::new();
        is_member(folder.path(), &member_of(0..1));
        Self {
            alerts: no_alerts(folder.path()),
            cores: Arc::default(),
            clock: TestClock::new(),
            folder,
            gate: Arc::default(),
            orders: Arc::default(),
            library: Arc::default(),
            screens: Screens::default(),
            cache: Folder::new(),
            paints: false,
            painter: Arc::new(Library),
            notes: Arc::default(),
        }
    }

    /// The approval key was set up long ago, so a return to the front asks Android for nothing.
    fn has_an_approval_key(&mut self) {
        with_store(self.folder.path(), |store| {
            let id = store.own_device_id().expect("it can be read");
            let id = id.expect("it belongs to an account");
            // What Android gives begins with 26 bytes that say what kind of key it is.
            let point = &public_key()[26..];
            let hex = point.iter().map(|byte| format!("{byte:02x}"));
            let registration = PhoneRegistration {
                account: "01ARZ3NDEKTSV4RRFFQ69G5FA1".into(),
                lifecycle_generation: "1".into(),
                device_id: id.clone(),
                approval_generation: "1".into(),
                phone_key_id: "01ARZ3NDEKTSV4RRFFQ69G5FA2".into(),
                p256_pubkey_hex: hex.collect(),
            };
            let kept = store.keep_approval_key(&registration);
            kept.expect("it can be written");
            let name = format!("approval-{}", &id[..16]);
            self.screens.approval_keys.insert(name);
        });
    }

    fn config(&self, folder: &Path) -> Config {
        Config {
            starts: 1,
            phone: phone_core::phone_join::GivenNames::default(),
            computers: Computers::Real,
            folder: folder.into(),
            cache_folder: self.cache.path().into(),
            files_folder: self.cache.path().join("outgoing"),
            voice_folder: self.cache.path().join("voice"),
            has_microphone: true,
            sizes: crate::paintings::SIZES,
            app_version: "1.0".into(),
            fresh_cache: false,
            front: true,
            view: View::Home,
            network: Some(phone_core::PhoneNetwork::default()),
            seed: 7,
            on_screen: Vec::new(),
            open: None,
            decimal_mark: phone_core::phone_question::DecimalMark::Point,
        }
    }

    fn driver(&self, on_board: OnBoard) -> MakeDriver {
        let (gate, orders) = (self.gate.clone(), self.orders.clone());
        let paints = self.paints;
        let library = self.library.clone();
        Box::new(move |reports, _| {
            reports.send(joined());
            let mut truth = Truth::default();
            truth.paints = paints;
            for _ in 0..3 {
                truth.hire(0);
            }
            Box::new(AtOnce {
                leave_review: None,
                computer: Computer::new(0, &truth),
                truth,
                reports: Some(reports),
                on_board,
                gate: gate.clone(),
                orders: orders.clone(),
                library: library.clone(),
            })
        })
    }

    pub fn open(&mut self, on_board: OnBoard) -> Handle {
        let config = self.config(self.folder.path());
        let notes = self.notes.clone();
        let outside = Outside {
            demo_keys: DemoKeys::default(),
            clock: self.clock.clone(),
            driver: self.driver(on_board),
            record: Arc::new(move |note| notes.lock().expect("nobody panics with it").push(note)),
            recorder: phone_core::recorder(&config.cache_folder, self.clock.clone()),
            alerts: self.alerts.clone(),
            features: Arc::new(Vec::new),
            removes_computers: false,
        };
        let handle = (self.cores).open_with(config, outside, self.painter.clone());
        for command in self.screens.meet_a_new_core() {
            self.cores.command(handle, command);
        }
        handle
    }

    pub fn command(&mut self, handle: Handle, kind: Kind) -> u64 {
        let command = self.screens.new_command(kind);
        let id = command.id;
        self.cores.command(handle, command);
        id
    }

    fn next(&self, handle: Handle) -> Next {
        self.cores.next_batch(handle, None)
    }

    /// Takes everything until this command has its reply.
    pub fn end_of(&mut self, handle: Handle, id: u64) -> End {
        loop {
            if let Some(end) = self.screens.ends.get(&id) {
                return end.clone();
            }
            self.take_one(handle);
        }
    }

    pub fn cant_open(&self) -> bool {
        let app = self.screens.app.as_ref();
        app.is_some_and(|facts| matches!(facts.stage, Stage::CantOpen { .. }))
    }

    /// Lets the time pass until there is something for the app, and takes it.
    pub fn take_later(&mut self, handle: Handle) {
        until("something for the app", || {
            let waits = !self.look(handle).is_empty;
            if !waits {
                self.clock.advance(SECOND);
            }
            waits
        });
        self.take_one(handle);
    }

    pub fn take_one(&mut self, handle: Handle) {
        let next = self.next(handle);
        if let Some(answer) = self.screens.take(next.given) {
            self.cores.command(handle, answer);
        }
    }

    /// Takes what there is until everything has been read and nothing waits.
    pub fn comes_to_rest(&mut self, handle: Handle) {
        let is_read = |screens: &Screens| {
            let facts = screens.bell.facts.as_ref();
            screens.home.rows.len() == 3 && facts.is_some_and(|facts| facts.nothing_waits)
        };
        while !is_read(&self.screens) {
            self.take_one(handle);
        }
        // The key of the file for alerts is asked for beside all that. When the storage has it, the app hears of nothing.
        let began = Instant::now();
        while !matches!(self.alerts.key(), Ok(Some(_))) {
            assert!(began.elapsed() < TOO_LONG, "no key for the alerts");
            if self.look(handle).is_empty {
                thread::yield_now();
            } else {
                self.take_one(handle);
            }
        }
        // One answer of the computer can lead to the next reading, and that may have to wait until two seconds after the
        // last one of the same thing. Each round takes one more such step, and there are only a few.
        let mut quiet = 0;
        while quiet < 8 {
            self.clock.advance(5 * SECOND);
            self.takes_turns(handle);
            quiet += 1;
            while !self.look(handle).batches.is_empty() {
                self.take_one(handle);
                quiet = 0;
            }
        }
    }

    /// Returns when the loop has begun and ended a whole turn since. A reply alone doesn't show that: it's told in the
    /// middle of a turn, and the batches at its end.
    pub fn takes_turns(&self, handle: Handle) {
        for _ in 0..3 {
            let before = self.look(handle).turns;
            // It means nothing to the pages.
            self.cores.signal(handle, Signal::LowMemory);
            until("a turn", || self.look(handle).turns > before);
        }
    }

    pub fn look(&self, handle: Handle) -> Look {
        self.cores.look(handle).expect("it's open")
    }

    /// Starts the waiting call on a thread of its own and returns when it really waits.
    fn waiting(&self, handle: Handle) -> Receiver<Next> {
        let (to, from) = channel();
        let cores = self.cores.clone();
        thread::spawn(move || {
            let _ = to.send(cores.next_batch(handle, None));
        });
        until("the call waits", || {
            if let Ok(next) = from.try_recv() {
                panic!("the call didn't wait but returned {next:?}");
            }
            self.look(handle).callers == 1
        });
        from
    }

    fn loop_ran(&self, handle: Handle) -> i64 {
        self.look(handle).loop_ran
    }
}

fn answer(from: &Receiver<Next>) -> Next {
    from.recv_timeout(TOO_LONG)
        .expect("the call never came back")
}

#[test]
fn a_whole_app_with_real_threads_shows_what_is_so() {
    let mut test = Test::new();
    let handle = test.open(OnBoard::Serves);
    test.comes_to_rest(handle);
    assert_eq!(
        test.screens.app.as_ref().map(|facts| &facts.stage),
        Some(&Stage::Ready)
    );
    test.cores.close(handle);
    assert!(test.cores.look(handle).is_none());
}

#[test]
fn a_call_after_close_finds_nothing() {
    let mut test = Test::new();
    let handle = test.open(OnBoard::Serves);
    test.comes_to_rest(handle);
    let waiting = test.waiting(handle);
    test.cores.close(handle);
    assert_eq!(
        answer(&waiting).given,
        Given::Closed,
        "a call that waits meanwhile"
    );
    assert_eq!(test.next(handle).given, Given::Closed, "a call after that");
    assert_eq!(
        test.next(12_345).given,
        Given::Closed,
        "a number that never was a core"
    );
    test.command(handle, Kind::KeysAgain);
    test.cores.signal(handle, Signal::Front(Vec::new()));
    test.cores.close(handle);
}

#[test]
fn threads_that_close_and_call_at_the_same_time_get_an_answer() {
    let mut test = Test::new();
    for _ in 0..30 {
        let handle = test.open(OnBoard::Serves);
        let start = Barrier::new(3);
        thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| {
                    start.wait();
                    test.cores.close(handle);
                });
            }
            scope.spawn(|| {
                start.wait();
                for _ in 0..20 {
                    test.cores.signal(handle, Signal::Back);
                    test.cores.signal(handle, Signal::Front(Vec::new()));
                }
                while test.next(handle).given != Given::Closed {}
            });
        });
    }
}

#[test]
fn a_hanging_loop_holds_up_nobody_and_shows_by_its_time() {
    let mut test = Test::new();
    let handle = test.open(OnBoard::Hangs);
    test.comes_to_rest(handle);
    test.command(handle, Kind::Show(a_fonso()));
    test.gate.reached();
    let hung_since = test.loop_ran(handle);

    // The loop stands still until the gate opens below, so these return without it or never.
    for _ in 0..1_000 {
        test.command(handle, Kind::KeysAgain);
        test.cores.signal(handle, Signal::Network(None));
    }
    for _ in 0..3 {
        let waiting = test.waiting(handle);
        test.clock.advance(SIGN_OF_LIFE);
        let next = answer(&waiting);
        assert_eq!(next.given, Given::Nothing);
        assert_eq!(next.loop_ran, hung_since);
    }

    // Closing gives up after two seconds, and the other calls don't wait for it.
    let cores = test.cores.clone();
    let closing = thread::spawn(move || cores.close(handle));
    until("it's closed", || test.cores.look(handle).is_none());
    until("nobody waits for ever", || {
        test.clock.advance(SECOND);
        closing.is_finished()
    });
    // The hung thread still has the folder, so the next core doesn't get it.
    let next = test.open(OnBoard::Serves);
    loop {
        test.take_later(next);
        let stage = test.screens.app.as_ref().map(|facts| facts.stage.clone());
        if stage
            == Some(Stage::CantOpen {
                why: phone_core::Closed::InUse,
                leaves: None,
            })
        {
            break;
        }
    }
    let orders = test.orders.lock().expect("nobody panics with it").len();
    test.gate.open();
    // It wakes up, and does no more than what it was just doing.
    until("the old core is gone", || {
        Arc::strong_count(&test.gate) <= 2
    });
    assert!(test.orders.lock().expect("nobody panics with it").len() <= orders + 1);
    test.screens.home.rows.clear();
    while test.screens.home.rows.len() != 3 {
        // The old core gives the folder back a moment after its last word, and here three seconds are over in no time.
        if test.cant_open() {
            let id = test.command(next, Kind::KeysAgain);
            test.end_of(next, id);
        }
        test.take_later(next);
    }
    test.cores.close(next);
}

#[test]
fn after_a_panic_the_replies_still_come_and_the_next_core_gets_the_rest() {
    for on_board in [OnBoard::Panics, OnBoard::Dies] {
        let mut test = Test::new();
        let handle = test.open(on_board);
        test.comes_to_rest(handle);
        let before = test.command(handle, Kind::KeysAgain);
        test.command(handle, Kind::Show(a_fonso()));
        let after = test.command(handle, Kind::KeysAgain);
        until("the core is gone", || {
            test.cores
                .look(handle)
                .is_some_and(|look| look.threads == 0)
        });
        let why = loop {
            match test.next(handle).given {
                Given::Stopped { gone, why } => {
                    assert!(gone);
                    break why;
                }
                given => {
                    test.screens.take(given);
                }
            }
        };
        let expected = if on_board == OnBoard::Dies {
            "the driver has died"
        } else {
            "asked to panic"
        };
        assert_eq!(why, expected);
        assert_eq!(test.screens.ends.get(&before), Some(&End::Done));
        test.cores.close(handle);

        let handle = test.open(OnBoard::Serves);
        assert_eq!(test.end_of(handle, after), End::Done);
        test.cores.close(handle);
    }
}

#[test]
fn a_core_is_gone_only_when_its_last_thread_is() {
    let mut test = Test::new();
    let handle = test.open(OnBoard::Panics);
    test.comes_to_rest(handle);
    let waiting = test.waiting(handle);
    let command = test.screens.new_command(Kind::Show(a_fonso()));
    test.cores.command(handle, command);
    // The first word may come while the storage still finishes. The next one waits for its end.
    let mut next = answer(&waiting);
    while next.given
        != (Given::Stopped {
            gone: true,
            why: "asked to panic".into(),
        })
    {
        next = test.next(handle);
    }
    assert_eq!(test.cores.look(handle).map(|look| look.threads), Some(0));
}

#[test]
fn with_nothing_to_tell_the_call_returns_in_time_with_the_time_of_the_loop() {
    let mut test = Test::new();
    let handle = test.open(OnBoard::Serves);
    test.comes_to_rest(handle);
    // The app hears of the loop's time with each call, and counts from there.
    let id = test.command(handle, Kind::KeysAgain);
    test.end_of(handle, id);
    let mut told = test.loop_ran(handle);
    for _ in 0..3 {
        let waiting = test.waiting(handle);
        // Shortly before the end the loop is asked whether it runs.
        let asked = told + SIGN_OF_LIFE - 2 * SECOND;
        test.clock.advance(asked - test.clock.time().awake);
        until("the loop ran", || test.loop_ran(handle) > told);
        test.clock.advance(2 * SECOND);
        let next = answer(&waiting);
        assert_eq!(next.given, Given::Nothing);
        assert!(next.loop_ran > told);
        told = next.loop_ran;
    }
}

#[test]
fn an_app_that_was_busy_for_long_hears_a_new_time_at_once() {
    let mut test = Test::new();
    let handle = test.open(OnBoard::Serves);
    test.comes_to_rest(handle);
    let before = test.loop_ran(handle);
    test.clock.advance(35 * SECOND);
    let waiting = test.waiting(handle);
    // The loop is asked at once, and has two seconds for the answer.
    until("the loop ran", || test.loop_ran(handle) > before);
    test.clock.advance(2 * SECOND);
    let next = answer(&waiting);
    assert_eq!(next.given, Given::Nothing);
    assert!(next.loop_ran >= before + 35 * SECOND);
}

#[test]
fn a_day_in_the_back_is_neither_answered_nor_counted_and_wakes_nobody() {
    let mut test = Test::new();
    test.has_an_approval_key();
    let handle = test.open(OnBoard::Serves);
    test.comes_to_rest(handle);
    test.cores.signal(handle, Signal::Back);
    until("the signal was read", || !test.look(handle).front);
    // Everything is closed after half a minute. Not in one step: that would be an app that was stopped.
    until("the link is closed", || {
        test.clock.advance(SECOND);
        let orders = test.orders.lock().expect("nobody panics with it");
        (orders.iter()).any(|order| matches!(order, Order::Disconnect(_)))
    });
    let id = test.command(handle, Kind::KeysAgain);
    test.end_of(handle, id);
    while !test
        .cores
        .look(handle)
        .expect("it's open")
        .batches
        .is_empty()
    {
        test.take_one(handle);
    }
    let id = test.command(handle, Kind::KeysAgain);
    test.end_of(handle, id);

    // The end of a command is told within a turn, and only the end of that turn counts it.
    test.takes_turns(handle);

    let waiting = test.waiting(handle);
    let (turns, sleeps) = (test.look(handle).turns, test.clock.sleeps());
    // Hour by hour, because a stopped app may also run for a moment in between.
    for _ in 0..DAY / HOUR {
        test.clock.advance(HOUR);
    }
    assert!(waiting.try_recv().is_err(), "a sign of life in the back");
    assert_eq!(test.look(handle).turns, turns);
    assert_eq!(test.clock.sleeps(), sleeps, "somebody waits for a moment");

    // This driver answers so quickly that the pages are the same again before the first turn is over. So the call has
    // nothing to tell, and returns 20 seconds later.
    let back = test.clock.time().awake;
    test.cores.signal(handle, Signal::Front(Vec::new()));
    until("the loop ran", || test.loop_ran(handle) >= back);
    assert!(waiting.try_recv().is_err(), "the old time was told");
    until("the call returns", || {
        test.clock.advance(SECOND);
        test.look(handle).callers == 0
    });
    let next = answer(&waiting);
    assert_eq!(next.given, Given::Nothing);
    assert!(
        next.loop_ran >= back,
        "a healthy core looks as if it had hung for a day"
    );
}

#[test]
fn a_page_that_the_app_has_lost_comes_whole() {
    let mut test = Test::new();
    let handle = test.open(OnBoard::Serves);
    test.comes_to_rest(handle);
    let rows = std::mem::take(&mut test.screens.home.rows);
    test.screens.home.facts = None;
    let next = test.cores.next_batch(handle, Some(View::Home));
    test.screens.take(next.given);
    while test.screens.home.facts.is_none() {
        test.take_one(handle);
    }
    assert_eq!(test.screens.home.rows, rows);
}

#[test]
fn a_question_comes_once_and_again_only_from_the_next_core() {
    let mut test = Test::new();
    test.screens.answers_by_hand = true;
    let handle = test.open(OnBoard::Serves);
    while test.screens.questions.is_empty() {
        test.take_one(handle);
    }
    let id = test.command(handle, Kind::KeysAgain);
    test.end_of(handle, id);
    assert_eq!(test.screens.questions.len(), 1);
    let number = test.screens.questions[0].number;
    test.cores.close(handle);

    // Android doesn't answer at all. Everything else goes on.
    test.screens.keystore = Keystore::Fails;
    let handle = test.open(OnBoard::Serves);
    while test.screens.questions.is_empty() {
        test.take_one(handle);
    }
    let id = test.command(handle, Kind::KeysAgain);
    assert_eq!(test.end_of(handle, id), End::Done);
    let late = Command {
        ..test
            .screens
            .new_command(Kind::Answer(number + 1, phone_core::Answer::Failed))
    };
    let id = late.id;
    test.cores.command(handle, late);
    let refused = End::Refused(phone_core::Refused::TooLate);
    assert_eq!(test.end_of(handle, id), refused);
}

/// `StartOver` is told only when no thread of the old core has the folder any more, so the next core can open it at once.
#[test]
fn a_phone_that_signs_out_ends_its_core_in_an_orderly_way_and_the_next_one_is_empty() {
    let mut test = Test::new();
    let handle = test.open(OnBoard::Serves);
    test.comes_to_rest(handle);
    let ask = test.command(handle, Kind::Leave(OnLeaving::Ask));
    test.end_of(handle, ask);
    let reviewed = |test: &Test| {
        let leaving = test
            .screens
            .app
            .as_ref()
            .and_then(|app| app.leaving.clone());
        match leaving?.step {
            LeavingStep::Reviewed { review, .. } => Some(review),
            _ => None,
        }
    };
    let review = loop {
        if let Some(review) = reviewed(&test) {
            break review;
        }
        test.take_one(handle);
    };
    let yes = test.command(handle, Kind::RemovePhone(review));
    assert_eq!(test.end_of(handle, yes), End::Done);
    while !test.screens.starts_over {
        test.take_one(handle);
    }
    assert!(test.screens.cleared > 0);
    // Whoever asks once more hears the same, and never that the core has stopped.
    assert_eq!(test.next(handle).given, Given::StartOver);
    assert_eq!(test.look(handle).threads, 0);
    test.cores.close(handle);
    test.screens.begin_anew();
    let handle = test.open(OnBoard::Serves);
    let stage = |test: &Test| test.screens.app.as_ref().map(|facts| facts.stage.clone());
    while stage(&test).is_none_or(|stage| stage == Stage::Starting) {
        test.take_one(handle);
    }
    assert_eq!(stage(&test), Some(Stage::SignedOut));
    test.cores.close(handle);
}

#[test]
fn many_cores_leave_no_thread() {
    let mut test = Test::new();
    for _ in 0..100 {
        let handle = test.open(OnBoard::Serves);
        test.next(handle);
        let gate = Arc::downgrade(&test.gate);
        test.cores.close(handle);
        // The driver holds the gate. It's gone with the loop.
        assert_eq!(gate.strong_count(), 1);
    }
}

/// The folder can't be made, because a file is in its place.
#[test]
fn a_folder_that_cant_be_used_is_told_and_nothing_panics() {
    let mut test = Test::new();
    let file = test.folder.path().join("a file");
    std::fs::write(&file, "").expect("it can be written");
    let outside = Outside {
        demo_keys: DemoKeys::default(),
        clock: test.clock.clone(),
        driver: test.driver(OnBoard::Serves),
        record: Arc::new(|_| {}),
        recorder: phone_core::recorder(&file, test.clock.clone()),
        alerts: test.alerts.clone(),
        features: Arc::new(Vec::new),
        removes_computers: false,
    };
    let handle = test.cores.open(test.config(&file), outside);
    while !test.cant_open() {
        test.take_later(handle);
    }
}

/// Google brings an alert at any moment, on a thread of its own, and the core works with the same file meanwhile. Neither may ever fail
/// because the other one just has it open. For an alert that would show: without the file it gets a fixed text and no ticket.
#[test]
fn alerts_that_come_while_a_core_begins_runs_or_ends_show_once_each() {
    const ALERTS: usize = 100;
    let mut test = Test::new();
    let (alerts, cores_before) = (test.alerts.clone(), Arc::new(AtomicUsize::new(0)));
    let begun = cores_before.clone();
    let arrivals = thread::spawn(move || {
        let mut random = Random::new(5);
        let mut shown = BTreeSet::new();
        for number in 0..ALERTS {
            // Not all of them in the life of one core.
            let core = begun.load(Ordering::Relaxed);
            for _ in 0..random.below(2_000) {
                thread::yield_now();
            }
            if number % 5 == 0 {
                until("the next core", || begun.load(Ordering::Relaxed) > core);
            }
            let id = format!("notice-{number}");
            let message = Message::new([
                ("v", "1"),
                ("kind", "delivery"),
                ("id", &id),
                ("server_notice", "device_approval"),
            ]);
            let now = Now {
                steady: number as i64,
                real: START + number as i64,
            };
            let answer = alerts.alert(&message, None, &[""; 0], now);
            let phone_alerts::Action::Show(show) = answer.action else {
                panic!("{id} doesn't show: {:?}", answer.action);
            };
            assert!(show.ticket.is_some(), "{id} couldn't use the file");
            alerts.done(answer.receipt).expect("it can be written");
            assert!(shown.insert(show.tag), "{id} has the name of another one");
        }
        shown.len()
    });
    while !arrivals.is_finished() {
        let handle = test.open(OnBoard::Serves);
        let core = cores_before.fetch_add(1, Ordering::Relaxed);
        for _ in 0..core % 12 {
            if !test.look(handle).is_empty {
                test.take_one(handle);
            }
        }
        test.cores.close(handle);
    }
    assert_eq!(arrivals.join().expect("no alert has panicked"), ALERTS);
    assert_eq!(
        test.alerts.forget_others(&[]).map(|_| ()),
        Ok(()),
        "the file is whole"
    );
}
