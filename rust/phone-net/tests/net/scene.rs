//! A phone with its driver, some computers and the account's service.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use phone_core::{
    Call, ChangeNumber, ComputerKey, Driver, FilePiece, Heard, LinkId, LookNumber, Order,
    ReadingId, Report, Reports, Sequence, SessionId, Told, WatchId,
};
use phone_devices::Event as News;
use phone_join::{Account, Event};
use phone_net::fakes::{
    FakeComputer, FakeHost, FakeLeaver, FakePhone, FakeService, Offer, Seen, ServiceSeen,
};
use phone_net::{Line, NetDriver};
use tokio::runtime::{Builder, Runtime};

use crate::numbers::Numbers;

/// Nothing takes so long. It only stops a test that hangs.
const LIMIT: Duration = Duration::from_secs(60);
/// Longer than any test. For an order whose time doesn't matter.
pub const LONG: i64 = 600_000;

/// What the phone is called.
pub const NAME: &str = "a phone";

pub const READ: Offer = Offer::Reads("prefrontal", "ask.list");
pub const READ_TOO: Offer = Offer::Reads("prefrontal", "rooms.list");
pub const CHANGE: Offer = Offer::Changes("prefrontal", "ask.answer");
pub const WATCH: Offer = Offer::Watches("prefrontal", "ask.watch");
pub const OFFERS: [Offer; 4] = [READ, READ_TOO, CHANGE, WATCH];

pub fn call(offer: Offer, params: &str) -> Call {
    let (Offer::Reads(service, operation)
    | Offer::Changes(service, operation)
    | Offer::Takes(service, operation, _)
    | Offer::Watches(service, operation)) = offer;
    Call {
        service,
        operation,
        params: params.to_owned(),
    }
}

pub struct Scene {
    // The driver goes first and the runtime last.
    driver: Option<NetDriver>,
    /// Keeps the clock still. Tokio moves a paused clock on by itself when nothing is left to do, but not while blocking work
    /// is under way. One such piece of work waits for the end of this. `None` when the test runs in the time of this machine.
    clock: Option<Sender<()>>,
    pub heard: Heard,
    pub phone: FakePhone,
    pub service: FakeService,
    pub numbers: Numbers,
    looks: u64,
    changes: u64,
    /// What the driver has said first.
    standing: RefCell<Option<Account>>,
    /// It has told its end.
    is_gone: Cell<bool>,
    /// Most tests don't ask about joining. They needn't hear that there's a list each time.
    pub hears_lists: bool,
    /// The same about what a computer offers, which is told in each session.
    pub hears_offers: bool,
    /// The same about the devices of the account, and that the connection to its service is there.
    pub hears_devices: bool,
    /// The same about the computers of the account that aren't paired.
    pub hears_account: bool,
    /// The same about what the account calls this phone.
    pub hears_own_name: bool,
    /// Reports of unsuccessful dial attempts are only relevant to connection-status tests.
    pub hears_away: bool,
    /// Who tells removed computers that the phone has left, also in the next driver.
    departs: Option<Option<FakeLeaver>>,
    runtime: Runtime,
}

impl Scene {
    /// Time stands still until [`pass`](Self::pass), and nothing happens while the test itself does something. The driver
    /// doesn't have a thread of its own here.
    pub fn still() -> Self {
        Self::still_with(FakePhone::new)
    }

    /// The same with a phone on which the app was opened for the first time.
    pub fn still_and_empty() -> Self {
        Self::still_with(FakePhone::empty)
    }

    fn still_with(phone: fn(&FakeService, &Path) -> FakePhone) -> Self {
        Self::still_using(phone, |parts, reports, runtime| {
            let (driver, work) = NetDriver::without_thread(parts, reports);
            runtime.spawn(work);
            driver
        })
    }

    /// A still one whose driver tells removed computers that the phone has left, if this is on. Without a leaver, the client library
    /// itself has to do it.
    pub fn departing(leaver: Option<&FakeLeaver>, is_on: bool) -> Self {
        let leaver = leaver.cloned();
        let its = leaver.clone();
        let mut scene = Self::still_using(FakePhone::new, move |parts, reports, runtime| {
            let (driver, work) =
                NetDriver::without_thread_departing(parts, reports, its.as_ref(), is_on);
            runtime.spawn(work);
            driver
        });
        scene.departs = is_on.then_some(leaver);
        scene
    }

    /// The same with a thread and the time of this machine, so that the app can be started again.
    pub fn departing_and_real(leaver: &FakeLeaver) -> Self {
        let mut runtime = Builder::new_multi_thread();
        let runtime = runtime.worker_threads(1).enable_all().build().unwrap();
        let its = leaver.clone();
        let mut scene = Self::with(runtime, FakePhone::new, None, move |parts, reports, _| {
            NetDriver::start_departing(parts, reports, Some(&its), true)
        });
        scene.departs = Some(Some(leaver.clone()));
        scene
    }

    #[cfg(feature = "traffic")]
    pub fn with_traffic(traffic: phone_net::TrafficObserver) -> Self {
        Self::still_using(FakePhone::new, |parts, reports, runtime| {
            let (driver, work) = NetDriver::without_thread_with_traffic(parts, reports, traffic);
            runtime.spawn(work);
            driver
        })
    }

    fn still_using(
        phone: fn(&FakeService, &Path) -> FakePhone,
        start: impl FnOnce(phone_net::Parts, Reports, &Runtime) -> NetDriver,
    ) -> Self {
        let mut runtime = Builder::new_current_thread();
        // One of the two blocking threads keeps the clock still. With only one for the work, this comes one after the other.
        let runtime = (runtime.enable_all().start_paused(true))
            .max_blocking_threads(2)
            .build()
            .unwrap();
        let (hold, held) = channel::<()>();
        runtime.spawn_blocking(move || held.recv());
        Self::with(runtime, phone, Some(hold), start)
    }

    /// The driver as it is in the app, with its thread and the time of this machine.
    pub fn real() -> Self {
        Self::dying(|_| false)
    }

    /// The same, and whichever of the driver's tasks writes such a line into the record panics there.
    pub fn dying(at: impl Fn(&Line) -> bool + Send + Sync + 'static) -> Self {
        Self::dying_with(FakePhone::new, at)
    }

    pub fn real_and_empty() -> Self {
        Self::dying_with(FakePhone::empty, |_| false)
    }

    pub fn dying_and_empty(at: impl Fn(&Line) -> bool + Send + Sync + 'static) -> Self {
        Self::dying_with(FakePhone::empty, at)
    }

    fn dying_with(
        phone: fn(&FakeService, &Path) -> FakePhone,
        at: impl Fn(&Line) -> bool + Send + Sync + 'static,
    ) -> Self {
        let mut runtime = Builder::new_multi_thread();
        let runtime = runtime.worker_threads(1).enable_all().build().unwrap();
        Self::with(runtime, phone, None, |mut parts, reports, _| {
            let record = parts.record;
            parts.record = Arc::new(move |line| {
                let dies = at(&line);
                record(line);
                assert!(!dies, "this one dies");
            });
            NetDriver::start(parts, reports)
        })
    }

    fn with(
        runtime: Runtime,
        phone: fn(&FakeService, &Path) -> FakePhone,
        clock: Option<Sender<()>>,
        start: impl FnOnce(phone_net::Parts, Reports, &Runtime) -> NetDriver,
    ) -> Self {
        let service = FakeService::start(runtime.handle());
        let phone = phone(&service, Path::new(env!("CARGO_TARGET_TMPDIR")));
        let (reports, heard) = Reports::heard();
        let mut driver = start(phone.parts(), reports, &runtime);
        driver.take(Order::Named(NAME.to_owned()));
        Self {
            driver: Some(driver),
            clock,
            heard,
            phone,
            service,
            numbers: Numbers::new(),
            looks: 0,
            changes: 0,
            standing: RefCell::default(),
            is_gone: Cell::new(false),
            hears_lists: false,
            hears_offers: false,
            hears_devices: false,
            hears_account: false,
            hears_own_name: false,
            hears_away: false,
            departs: None,
            runtime,
        }
    }

    /// A host in the web.
    pub fn host(&self) -> FakeHost {
        FakeHost::start(self.runtime.handle())
    }

    // Time

    /// Runs everything until this is ready.
    pub fn until<T>(&self, work: impl Future<Output = T>) -> T {
        self.runtime.block_on(async {
            let end = Instant::now() + LIMIT;
            let mut work = std::pin::pin!(work);
            loop {
                tokio::select! {
                    biased;
                    done = &mut work => return done,
                    () = tokio::task::yield_now() => {
                        assert!(Instant::now() < end, "it hangs; the record: {:#?}", self.record());
                        // Real threads need a moment. The others are the ones that this one lets go first.
                        if self.clock.is_none() {
                            std::thread::yield_now();
                        }
                    }
                }
            }
        })
    }

    /// Lets this much time pass, a little at a time, so that everything happens in its order.
    pub fn pass(&self, time: Duration) {
        assert!(self.clock.is_some(), "real time can't be hurried");
        let step = if time > Duration::from_secs(1_000) {
            Duration::from_secs(5)
        } else if time > Duration::from_secs(20) {
            Duration::from_secs(1)
        } else {
            Duration::from_millis(100)
        };
        self.until(async {
            let mut left = time;
            while !left.is_zero() {
                let now = left.min(step);
                tokio::time::advance(now).await;
                left -= now;
                settle().await;
            }
        });
    }

    // Orders

    pub fn order(&mut self, order: Order) {
        let driver = self.driver.as_mut().expect("it's there");
        driver.take(order);
    }

    /// The work loop drops the driver.
    pub fn drop_driver(&mut self) {
        self.driver = None;
    }

    pub fn connect(&mut self, computer: &ComputerKey) -> LinkId {
        let link = self.numbers.link();
        self.order(Order::Connect {
            link,
            computer: computer.clone(),
        });
        link
    }

    pub fn read(&mut self, session: SessionId, calls: &[Call], patience: i64) -> ReadingId {
        let reading = self.numbers.reading();
        self.order(Order::Read {
            reading,
            session,
            calls: calls.to_vec(),
            patience,
        });
        reading
    }

    pub fn watch(&mut self, session: SessionId, params: &str) -> WatchId {
        let watch = self.numbers.watch();
        self.order(Order::OpenWatch {
            watch,
            session,
            call: call(WATCH, params),
        });
        watch
    }

    pub fn change(&mut self, computer: &ComputerKey, call: Call, time: i64) -> ChangeNumber {
        self.change_in(Sequence::room("rm_1"), computer, call, time)
    }

    pub fn change_in(
        &mut self,
        sequence: Sequence,
        computer: &ComputerKey,
        call: Call,
        time: i64,
    ) -> ChangeNumber {
        self.orders_change(sequence, computer, call, None, time)
    }

    /// A call about a file, with a piece of it or without one.
    pub fn uploads(
        &mut self,
        computer: &ComputerKey,
        call: Call,
        piece: Option<FilePiece>,
        time: i64,
    ) -> ChangeNumber {
        self.orders_change(Sequence::UPLOADS, computer, call, piece, time)
    }

    fn orders_change(
        &mut self,
        sequence: Sequence,
        computer: &ComputerKey,
        call: Call,
        piece: Option<FilePiece>,
        time: i64,
    ) -> ChangeNumber {
        self.changes += 1;
        let change = ChangeNumber(self.changes);
        self.order(Order::Change {
            report_handoff: false,
            session: None,
            change,
            computer: computer.clone(),
            sequence,
            call,
            piece,
            time,
        });
        change
    }

    pub fn look(&mut self, computer: &ComputerKey, call: Call, time: i64) -> LookNumber {
        self.looks += 1;
        let look = LookNumber(self.looks);
        self.order(Order::Look {
            look,
            computer: computer.clone(),
            call,
            time,
        });
        look
    }

    // Reports

    /// The next thing that the driver tells, whatever it is.
    ///
    /// A still clock goes on by itself when nothing has come for a while. On a machine with a lot to do, a test's time can run ahead of
    /// what goes through a socket, so that an attempt is given up which would have had its answer. The driver tries again later,
    /// and without this nobody would let that time pass.
    fn heard(&self) -> Told {
        self.until(async {
            let patient_until = Instant::now() + Duration::from_secs(3);
            loop {
                if let Some(told) = self.heard.next(Duration::ZERO) {
                    self.is_gone.set(told == Told::DriverGone);
                    return told;
                }
                tokio::task::yield_now().await;
                if self.clock.is_some() && Instant::now() > patient_until {
                    tokio::time::advance(Duration::from_millis(100)).await;
                    settle().await;
                }
            }
        })
    }

    /// The next thing that the driver tells, after how the phone stands.
    pub fn told(&self) -> Told {
        loop {
            match self.heard() {
                Told::Report(Report::Standing(account)) => {
                    let before = self.standing.replace(Some(account));
                    assert_eq!(before, None, "it's told once");
                }
                Told::Report(Report::Joining(Event::ListThere)) if !self.hears_lists => {}
                Told::Report(Report::Devices(News::Connected | News::Names(_)))
                    if !self.hears_devices => {}
                Told::Report(Report::Offers(..)) if !self.hears_offers => {}
                Told::Report(Report::AccountComputers(_)) if !self.hears_account => {}
                Told::Report(Report::OwnName(_)) if !self.hears_own_name => {}
                Told::Report(Report::LinkAway(..)) if !self.hears_away => {}
                told => {
                    let is_first = self.standing.borrow().is_none();
                    assert!(!is_first || told == Told::DriverGone, "{told:?} came first");
                    return told;
                }
            }
        }
    }

    /// The first thing that the driver tells: how the phone stands with its account.
    pub fn standing(&mut self) -> Account {
        let first = self.heard();
        let Told::Report(Report::Standing(account)) = first else {
            panic!("{first:?} came first; the record: {:#?}", self.record());
        };
        self.standing = RefCell::new(Some(account.clone()));
        account
    }

    /// The app has ended, and is started again. Only for a driver with its own thread.
    pub fn starts_again(&mut self) {
        self.drop_driver();
        while !self.is_gone.get() {
            self.heard();
        }
        self.phone.starts_again();
        self.driver_starts();
    }

    /// A new driver for the phone as it is now.
    pub fn driver_starts(&mut self) {
        let (reports, heard) = Reports::heard();
        self.standing = RefCell::default();
        self.is_gone.set(false);
        self.heard = heard;
        let parts = self.phone.parts();
        self.driver = Some(match &self.departs {
            Some(leaver) => NetDriver::start_departing(parts, reports, leaver.as_ref(), true),
            None => NetDriver::start(parts, reports),
        });
        self.order(Order::Named(NAME.to_owned()));
    }

    pub fn next(&self) -> Report {
        match self.told() {
            Told::Report(report) => report,
            Told::DriverGone => panic!("the driver is gone; the record: {:#?}", self.record()),
        }
    }

    /// Everything that the driver has told since. A look at a computer without a link is answered at once, and whatever was
    /// told before it is there before its answer.
    pub fn all(&mut self) -> Vec<Report> {
        let end = self.asks_nobody();
        std::iter::from_fn(|| Some(self.next()).filter(|report| *report != end)).collect()
    }

    /// Asks a computer that isn't there. Returns the answer.
    fn asks_nobody(&mut self) -> Report {
        let nobody: ComputerKey = "09".repeat(32).as_str().into();
        let look = self.look(&nobody, call(READ, "{}"), LONG);
        Report::Looked(look, None, None)
    }

    /// The same with everything that the others don't hear about.
    pub fn all_as_it_came(&mut self) -> Vec<Report> {
        let end = self.asks_nobody();
        let next = || match self.heard() {
            Told::Report(report) => Some(report).filter(|report| *report != end),
            Told::DriverGone => panic!("the driver is gone; the record: {:#?}", self.record()),
        };
        std::iter::from_fn(next).collect()
    }

    /// The driver has told nothing since.
    pub fn nothing(&mut self) {
        assert_eq!(self.all(), []);
    }

    pub fn record(&self) -> Vec<Line> {
        self.phone.record.lock().unwrap().clone()
    }

    // The usual beginning

    pub fn computer(&self) -> FakeComputer {
        let computer = FakeComputer::start(self.runtime.handle());
        computer.offers(&OFFERS);
        computer
    }

    /// A computer that is paired and has a session.
    pub fn connected(&mut self) -> At {
        let computer = self.computer();
        let key = self.phone.pairs(&computer);
        let link = self.connect(&key);
        let session = self.up(link);
        At {
            computer,
            key,
            link,
            session,
        }
    }

    /// The next report is a new session in this link.
    pub fn up(&self, link: LinkId) -> SessionId {
        match self.next() {
            Report::SessionUp(its, session) if its == link => session,
            other => panic!("{other:?} instead of a session"),
        }
    }

    /// Waits until the service's log is as it should be.
    pub fn service_sees(&self, is_so: impl Fn(&[ServiceSeen]) -> bool) {
        self.until(self.service.until(is_so));
    }

    /// Waits until the computer's log is as it should be.
    pub fn sees(&self, computer: &FakeComputer, is_so: impl Fn(&[Seen]) -> bool) {
        self.until(computer.until(is_so));
    }

    /// Waits until this many calls have come, and returns the number of the last one.
    pub fn asked(&self, computer: &FakeComputer, count: usize) -> usize {
        self.sees(computer, |log| calls_in(log).len() >= count);
        calls_in(&computer.log())[count - 1]
    }
}

/// Lets everything happen that can happen without time, however slow this machine is.
///
/// What is sent on this machine is there at once. Only the storage takes real time. All its work waits in one line, so when
/// something that is put at the end of it is done, everything before it is done, too. One thing leads to the next one, so
/// that is done several times.
async fn settle() {
    for _ in 0..4 {
        // Tokio looks at the sockets after 61 of them.
        for _ in 0..70 {
            tokio::task::yield_now().await;
        }
        tokio::task::spawn_blocking(|| {}).await.unwrap();
    }
}

/// The numbers of the calls that have come.
pub fn calls_in(log: &[Seen]) -> Vec<usize> {
    let calls = log.iter().filter_map(|line| match line {
        Seen::Call(asked) => Some(asked.call),
        _ => None,
    });
    calls.collect()
}

/// A computer with its session.
pub struct At {
    pub computer: FakeComputer,
    pub key: ComputerKey,
    pub link: LinkId,
    pub session: SessionId,
}
