//! The driver's thread, its orders and its end.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Once};
use std::thread;
use std::time::Duration;

use cortexkit_fed_client::AppVersion;
use cortexkit_fed_client::control::relay_control_channel;
use fed_core::identity::PublicKey;
use fed_core::profile::RendezvousConfig;
use phone_core::phone_chat::Number;
use phone_core::{
    ChatOrder, ComputerKey, Driver, Leaving, LinkId, MakeDriver, Order, Report, Reports, SessionId,
};
use phone_devices::{Action as DevicesAction, Private};
use phone_join::Action;
use phone_store::LibraryStore;
use tokio::runtime;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout_at};
use tracing::Dispatch;

use crate::account::{self, AccountOrder};
use crate::approving;
use crate::changes;
use crate::chats::{self, CallOf};
use crate::computer::{Computer, Session, Shared, lock};
use crate::content_reporting;
use crate::deleting;
use crate::departing::{self, Departs};
use crate::enrolling::{EnrollOrder, Enrolling};
use crate::links::{self, LinkOrder};
use crate::offers;
use crate::outlet::Outlet;
use crate::pairing::{self, PairOrder};
use crate::places::Who;
use crate::posts;
use crate::readings;
use crate::record::{ComputerNumber, Library, Line, Record};
use crate::requests;
use crate::roster::Roster;
use crate::routes;
use crate::secrets;
use crate::tasks::{Failure, Tasks, words_of};
use crate::watches::{self, WatchOrder, Whose};
use crate::web;

/// Threads for what blocks. The store needs two. The same threads look up the names of servers, and in the network of a
/// hotel such a look-up can hang for half a minute; with two threads, two of them would stop the store and every connection.
const BLOCKING_THREADS: usize = 8;
/// After this time without work a blocking thread ends.
const IDLE: Duration = Duration::from_secs(5);
/// The whole end takes no longer than this.
const END: Duration = Duration::from_millis(1_500);

/// What the driver needs.
#[derive(Clone)]
pub struct Parts {
    /// The library's part of the open store. **There is only one for each open `Sent`,** and everybody shares it.
    pub store: Arc<LibraryStore>,
    /// Where the account's service is that has the list of devices and the relay. The phone joins the account there.
    pub service: RendezvousConfig,
    /// The public trust root for enrollment. The app uses CortexKit's built-in root and list.
    pub signing_keys: crate::SigningKeys,
    /// The address of the account service where the person signs in, for example `https://account.example`. It isn't the same
    /// service as the one above.
    pub sign_in: String,
    /// Addresses that each pairing and each link tries after its own. **In the app there are none.** They are for a program without
    /// screens and for tests, which run on the same computer as what they talk to: neither a code nor the account's list may name
    /// `127.0.0.1`, and the library throws such an address away. At the address of another computer the handshake fails, and that is
    /// all.
    pub more_addresses: MoreAddresses,
    /// Takes the lines for the app's record.
    pub record: Record,
    /// Hears which computer has which number in the lines from now on, before the first line about it. The number alone would mean another
    /// computer in the next run of the driver.
    pub numbered: Numbered,
}

/// See [`Parts::numbered`]. It's called on the driver's threads, so it must not wait for anything.
pub type Numbered = Arc<dyn Fn(ComputerNumber, &ComputerKey) + Send + Sync>;

/// Asked at the beginning of each pairing and each link, and whenever a link may have to look elsewhere.
pub type MoreAddresses = Arc<dyn Fn() -> Vec<String> + Send + Sync>;

/// Makes the driver that talks to real computers. It's for [`Outside::driver`](phone_core::Outside::driver).
///
/// `parts` gets the store, which the work loop opens itself, and adds everything else.
pub fn maker(parts: impl Fn(Arc<LibraryStore>) -> Parts + Send + 'static) -> MakeDriver {
    Box::new(move |reports, store| Box::new(NetDriver::start(parts(store), reports)))
}

/// Gives a probe one measurement for each answer and each successful watch opening, without keeping any on the driver.
#[cfg(feature = "traffic")]
pub fn maker_with_traffic(
    parts: impl Fn(Arc<LibraryStore>) -> Parts + Send + 'static,
    traffic: crate::TrafficObserver,
) -> MakeDriver {
    Box::new(move |reports, store| {
        Box::new(NetDriver::start_with_traffic(
            parts(store),
            reports,
            traffic.clone(),
        ))
    })
}

/// The driver as the work loop sees it: a list of orders. All the work is done on a thread of its own.
pub struct NetDriver {
    orders: UnboundedSender<Issued>,
    outlet: Arc<Outlet>,
    waiting: changes::Waiting,
}

struct Issued {
    order: Order,
    change: Option<changes::Pending>,
}

/// Chooses what does the encryption for the driver's own requests (`requests`, `web` and `posts`), once for each process: `reqwest` is
/// built without a choice of its own and panics when there is none. The client library names its own and needs nothing of this.
pub(crate) fn has_a_provider() {
    static TLS: Once = Once::new();
    TLS.call_once(|| {
        // Somebody else may have installed one before. That one stays.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    });
}

/// The version of the app as the computers take it, from the text with which the app names it everywhere: `1.1 (553)`, what the person sees
/// and then the number of the build. The error says what is wrong. Updating it does not start a connection.
fn app_version(said: &str) -> Result<AppVersion, &'static str> {
    let parts = said
        .strip_suffix(')')
        .and_then(|said| said.rsplit_once(" ("));
    let (version, build) = parts.ok_or("it has no build")?;
    AppVersion::new(version, build).map_err(|bad| bad.member)
}

impl NetDriver {
    /// Starts the thread. If there is none, the work loop hears that the driver is gone.
    pub fn start(parts: Parts, reports: Reports) -> Self {
        Self::start_observing(
            parts,
            reports,
            Departs::in_the_app(),
            #[cfg(feature = "traffic")]
            None,
        )
    }

    /// Starts the driver with an observer for completed questions and successful watch openings.
    #[cfg(feature = "traffic")]
    pub fn start_with_traffic(
        parts: Parts,
        reports: Reports,
        traffic: crate::TrafficObserver,
    ) -> Self {
        Self::start_observing(parts, reports, Departs::in_the_app(), Some(traffic))
    }

    /// Starts the driver with somebody who tells removed computers that the phone has left, or with the client library's call for it, if it has
    /// one. In place of [`phone_core::DEPARTS`] this says whether it's on.
    #[doc(hidden)]
    #[cfg(feature = "fakes")]
    pub fn start_departing(
        parts: Parts,
        reports: Reports,
        leaver: Option<&crate::fakes::FakeLeaver>,
        is_on: bool,
    ) -> Self {
        Self::start_observing(
            parts,
            reports,
            Departs::with(is_on, leaver.map(|leaver| leaver.shared())),
            #[cfg(feature = "traffic")]
            None,
        )
    }

    fn start_observing(
        parts: Parts,
        reports: Reports,
        departs: Departs,
        #[cfg(feature = "traffic")] traffic: Option<crate::TrafficObserver>,
    ) -> Self {
        let (orders, to_do) = unbounded_channel();
        let outlet = Arc::new(Outlet::new(reports));
        let its = outlet.clone();
        let thread = thread::Builder::new().name("net".to_owned());
        if thread
            .spawn(move || {
                work(
                    parts,
                    to_do,
                    &its,
                    departs,
                    #[cfg(feature = "traffic")]
                    traffic,
                )
            })
            .is_err()
        {
            outlet.shut();
        }
        Self {
            orders,
            outlet,
            waiting: changes::Waiting::default(),
        }
    }

    /// The driver without its thread. The second part is its work, to be run in a runtime of the caller, for example one with
    /// a clock that stands still.
    #[doc(hidden)]
    pub fn without_thread(
        parts: Parts,
        reports: Reports,
    ) -> (Self, impl Future<Output = ()> + Send) {
        Self::without_thread_observing(
            parts,
            reports,
            Departs::in_the_app(),
            #[cfg(feature = "traffic")]
            None,
        )
    }

    /// Lets a test count traffic with the same clock as its fake computer.
    #[doc(hidden)]
    #[cfg(feature = "traffic")]
    pub fn without_thread_with_traffic(
        parts: Parts,
        reports: Reports,
        traffic: crate::TrafficObserver,
    ) -> (Self, impl Future<Output = ()> + Send) {
        Self::without_thread_observing(parts, reports, Departs::in_the_app(), Some(traffic))
    }

    /// [`start_departing`](Self::start_departing) without a thread.
    #[doc(hidden)]
    #[cfg(feature = "fakes")]
    pub fn without_thread_departing(
        parts: Parts,
        reports: Reports,
        leaver: Option<&crate::fakes::FakeLeaver>,
        is_on: bool,
    ) -> (Self, impl Future<Output = ()> + Send + use<>) {
        Self::without_thread_observing(
            parts,
            reports,
            Departs::with(is_on, leaver.map(|leaver| leaver.shared())),
            #[cfg(feature = "traffic")]
            None,
        )
    }

    fn without_thread_observing(
        parts: Parts,
        reports: Reports,
        departs: Departs,
        #[cfg(feature = "traffic")] traffic: Option<crate::TrafficObserver>,
    ) -> (Self, impl Future<Output = ()> + Send) {
        let (orders, to_do) = unbounded_channel();
        let outlet = Arc::new(Outlet::new(reports));
        let its = outlet.clone();
        let work = async move {
            drive(
                parts,
                to_do,
                its.clone(),
                departs,
                #[cfg(feature = "traffic")]
                traffic,
            )
            .await;
            its.shut();
        };
        (
            Self {
                orders,
                outlet,
                waiting: changes::Waiting::default(),
            },
            work,
        )
    }
}

impl Driver for NetDriver {
    fn take(&mut self, order: Order) {
        let change = match &order {
            Order::WithdrawChange(number) => return self.waiting.withdraw(*number),
            Order::Change { change, .. } => Some(self.waiting.accepts(*change)),
            _ => None,
        };
        // When the thread has died, the work loop hears of that and not of the order.
        let _ = self.orders.send(Issued { order, change });
    }
}

/// The end begins, and nobody waits for it. The thread hears it because its list of orders has ended.
impl Drop for NetDriver {
    fn drop(&mut self) {
        self.outlet.silence();
    }
}

/// Everything that the thread does.
fn work(
    parts: Parts,
    orders: UnboundedReceiver<Issued>,
    outlet: &Arc<Outlet>,
    departs: Departs,
    #[cfg(feature = "traffic")] traffic: Option<crate::TrafficObserver>,
) {
    /// Whatever happens, the work loop hears when the thread is at its end.
    struct Last<'a>(&'a Outlet);
    impl Drop for Last<'_> {
        fn drop(&mut self) {
            self.0.shut();
        }
    }
    let _last = Last(outlet);

    let record = parts.record.clone();
    let library = Dispatch::new(Library::new(record.clone()));
    let on_blocking = library.clone();
    let runtime = runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(BLOCKING_THREADS)
        .thread_keep_alive(IDLE)
        .on_thread_start(move || {
            // For the rest of this thread, which works only for this driver.
            std::mem::forget(tracing::dispatcher::set_default(&on_blocking));
        })
        .build();
    let Ok(runtime) = runtime else {
        return record(Line::Died("no runtime".to_owned()));
    };
    let until = tracing::dispatcher::with_default(&library, || {
        let work = AssertUnwindSafe(|| {
            runtime.block_on(drive(
                parts,
                orders,
                outlet.clone(),
                departs,
                #[cfg(feature = "traffic")]
                traffic,
            ))
        });
        catch_unwind(work).unwrap_or_else(|panic| {
            record(Line::Died(words_of(panic.as_ref())));
            Instant::now()
        })
    });
    // Whatever still hangs, for example the look-up of a name, is left behind. Dropping the runtime would wait for it.
    runtime.shutdown_timeout(until.saturating_duration_since(Instant::now()));
    record(Line::Ended);
}

/// Works off the orders until there are no more, or until something has died. Then it says goodbye everywhere. Returns until
/// when the end may take.
async fn drive(
    parts: Parts,
    mut orders: UnboundedReceiver<Issued>,
    outlet: Arc<Outlet>,
    departs: Departs,
    #[cfg(feature = "traffic")] traffic: Option<crate::TrafficObserver>,
) -> Instant {
    has_a_provider();
    let record = parts.record.clone();
    record(Line::Begun);
    let (tasks, mut failure) = Tasks::new();
    let store = parts.store.clone();
    let roster = tokio::task::spawn_blocking(move || Roster::read(&store)).await;
    let Ok(Ok(roster)) = roster else {
        record(Line::Died("the store can't be read".to_owned()));
        return Instant::now() + END;
    };
    let (relay, requests) = relay_control_channel();
    let shared = Arc::new(Shared::new(
        parts,
        roster,
        outlet,
        tasks,
        relay,
        departs,
        #[cfg(feature = "traffic")]
        traffic,
    ));
    // Before anything else is told or done.
    let mut enrolling = Enrolling::new(shared.clone());
    let account = enrolling.stands().await;
    shared.outlet.tell(Report::Standing(account));
    if enrolling.has_installed() && shared.members_changed().await.is_err() {
        record(Line::Died("the store can't be read".to_owned()));
        return Instant::now() + END;
    }
    // What the last run of the app has left without an answer.
    shared.tells_what_is_unanswered().await;
    let (account_orders, account_to_do) = unbounded_channel();
    let (enroll_orders, to_enroll) = unbounded_channel();
    let (pair_orders, to_pair) = unbounded_channel();
    let account = account::run(shared.clone(), requests, account_to_do);
    let leaver = shared.departures.leaver();
    let departing = leaver.map(|leaver| departing::run(shared.clone(), leaver));
    let mut desk = Desk {
        account: shared.tasks.spawn(account),
        account_orders,
        enrolling: shared.tasks.spawn(enrolling.run(to_enroll)),
        enroll_orders,
        pairing: shared.tasks.spawn(pairing::run(shared.clone(), to_pair)),
        pair_orders,
        departing: departing.map(|work| shared.tasks.spawn(work)),
        computers: HashMap::new(),
        links: HashMap::new(),
        shared: shared.clone(),
    };
    let died = desk.serve(&mut orders, &mut failure).await;
    shared.removals.end();
    shared.outlet.stop_content_reports();
    if let Some(why) = died {
        record(Line::Died(why));
    }
    let until = Instant::now() + END;
    // A second panic on the way out changes nothing any more.
    let _ = timeout_at(until, desk.end()).await;
    until
}

/// Gives each order to the task that it's for.
struct Desk {
    shared: Arc<Shared>,
    account: JoinHandle<()>,
    account_orders: UnboundedSender<AccountOrder>,
    enrolling: JoinHandle<()>,
    enroll_orders: UnboundedSender<EnrollOrder>,
    pairing: JoinHandle<()>,
    pair_orders: UnboundedSender<PairOrder>,
    /// Only when removed computers are told that the phone has left.
    departing: Option<JoinHandle<()>>,
    computers: HashMap<ComputerKey, Arc<Computer>>,
    /// Which computer a link leads to.
    links: HashMap<LinkId, Arc<Computer>>,
}

impl Desk {
    /// Returns when there will be no more orders, or with the reason why it can't go on.
    async fn serve(
        &mut self,
        orders: &mut UnboundedReceiver<Issued>,
        failure: &mut Failure,
    ) -> Option<String> {
        loop {
            tokio::select! {
                biased;
                why = failure.happens() => return Some(why),
                order = orders.recv() => self.take(order?),
            }
        }
    }

    /// Does something for an open chat or a feature. An order for a session that is over is thrown away.
    fn chat(
        &mut self,
        order: ChatOrder,
        call_of: fn(Number) -> CallOf,
        watch_of: fn(Number) -> Whose,
    ) {
        match order {
            ChatOrder::Call {
                number,
                session,
                call,
                patience,
                ..
            } => {
                if let Some((computer, session)) = self.session(session) {
                    chats::begin(
                        &self.shared,
                        computer.clone(),
                        session,
                        call_of(number),
                        call,
                        patience,
                    );
                }
            }
            ChatOrder::Forget(number) => {
                for session in (self.computers.values()).filter_map(|its| its.session()) {
                    if let Some(stops) = lock(&session.chats).remove(&call_of(number)) {
                        stops.gives_up();
                    }
                }
            }
            ChatOrder::TakeBack(number) => {
                for session in (self.computers.values()).filter_map(|its| its.session()) {
                    if let Some(stops) = lock(&session.chats).get(&call_of(number)) {
                        stops.takes_back();
                    }
                }
            }
            ChatOrder::Watch {
                number,
                session,
                call,
                ..
            } => {
                if let Some((computer, _)) = self.session(session) {
                    let order = WatchOrder::Open(watch_of(number), session, call);
                    let _ = computer.watches.send(order);
                }
            }
            ChatOrder::Close(number) => {
                // Only one of them has it.
                for computer in self.computers.values() {
                    let _ = computer.watches.send(WatchOrder::Close(watch_of(number)));
                }
            }
        }
    }

    fn take(
        &mut self,
        Issued {
            order,
            change: pending,
        }: Issued,
    ) {
        match order {
            Order::Account(open) => {
                self.to_account(AccountOrder::Open(open));
                self.shared.departures.account(open);
            }
            Order::CheckAccount => self.to_account(AccountOrder::Check),
            Order::Connect { link, computer } => {
                if let Some(computer) = self.computer(&computer) {
                    let _ = computer.links.send(LinkOrder::Open(link));
                    self.links.insert(link, computer);
                }
            }
            Order::Disconnect(link) => {
                if let Some(computer) = self.links.remove(&link) {
                    let _ = computer.links.send(LinkOrder::Close(link));
                }
            }
            Order::Check(link) => {
                if let Some(computer) = self.links.get(&link) {
                    let _ = computer.links.send(LinkOrder::Check(link));
                }
            }
            Order::OpenWatch {
                watch,
                session,
                call,
            } => {
                if let Some((computer, _)) = self.session(session) {
                    let _ = computer.watches.send(WatchOrder::Open(
                        Whose::Keeper(watch),
                        session,
                        call,
                    ));
                }
            }
            Order::CloseWatch(watch) => {
                // Only one of them has it.
                for computer in self.computers.values() {
                    let _ = computer
                        .watches
                        .send(WatchOrder::Close(Whose::Keeper(watch)));
                }
            }
            Order::Read {
                reading,
                session,
                calls,
                patience,
            } => {
                if let Some((computer, session)) = self.session(session) {
                    readings::begin(&self.shared, computer, session, reading, calls, patience);
                }
            }
            Order::ReadSecrets {
                session,
                call,
                patience,
            } => {
                if let Some((computer, session)) = self.session(session) {
                    secrets::begin(&self.shared, computer, session, call, patience);
                }
            }
            Order::ForgetReading(reading) => {
                for session in (self.computers.values()).filter_map(|its| its.session()) {
                    if let Some(given_up) = lock(&session.readings).remove(&reading) {
                        given_up.cancel();
                    }
                }
            }
            Order::Chat(order) => self.chat(order, CallOf::Chat, Whose::Chat),
            Order::Feature(order) => self.chat(order, CallOf::Feature, Whose::Feature),
            Order::Web {
                number,
                path,
                patience,
            } => web::begin(&self.shared, number, path, patience),
            Order::ForgetWeb(number) => web::forget(&self.shared, number),
            Order::Post {
                post,
                address,
                body,
            } => posts::begin(&self.shared, post, address, body),
            Order::Change {
                session,
                report_handoff,
                change,
                computer,
                sequence,
                call,
                piece,
                time,
            } => {
                let mut pending = pending.expect("every accepted change has a slot");
                if !pending.was_withdrawn()
                    && let Some(computer) = self.computer(&computer)
                {
                    let what = (call, piece);
                    changes::begin(
                        &self.shared,
                        &computer,
                        pending,
                        sequence,
                        what,
                        time,
                        (session, report_handoff),
                    );
                } else {
                    pending.take_slot();
                    let why = if pending.was_withdrawn() {
                        phone_core::NotRun::NotDispatched
                    } else if session.is_some() || report_handoff {
                        phone_core::NotRun::NoConnection
                    } else {
                        return;
                    };
                    self.shared.outlet.tell(Report::ChangeEnded(
                        change,
                        phone_core::ChangeEnd::DidNotRun(why),
                    ));
                }
            }
            Order::WithdrawChange(_) => unreachable!("withdrawals don't wait in the order channel"),
            Order::Look {
                look,
                computer,
                call,
                time,
            } => {
                if let Some(computer) = self.computer(&computer) {
                    readings::look(&self.shared, computer, look, call, time, Who::Look, None);
                }
            }
            Order::LookInSession {
                look,
                computer,
                session,
                call,
                time,
            } => {
                if let Some(computer) = self.computers.get(&computer) {
                    readings::look(
                        &self.shared,
                        computer.clone(),
                        look,
                        call,
                        time,
                        Who::Look,
                        Some(session),
                    );
                } else {
                    self.shared.outlet.tell(Report::LookNotSent(look));
                }
            }
            Order::Fetch {
                look,
                computer,
                call,
                time,
                rank,
            } => {
                if let Some(computer) = self.computer(&computer) {
                    let who = Who::Fetch(rank);
                    readings::look(&self.shared, computer, look, call, time, who, None);
                }
            }
            Order::ForgetLook(look) => {
                if let Some(given_up) = lock(&self.shared.looks).remove(&look) {
                    given_up.cancel();
                }
            }
            Order::Proof { proof, answer } => self.shared.proofs.answer(proof, answer),
            Order::Joining(action) => self.join(action),
            Order::MembersChanged => self.shared.reads_the_members(),
            Order::Devices(action) => self.approve(action),
            Order::Removing(order) => crate::removing::Removals::take(&self.shared, order),
            Order::Adding(order) => {
                crate::adding::Adding::take(&self.shared, &self.computers, order)
            }
            Order::Deleting(action) => deleting::take(&self.shared, action),
            Order::ReportContent(report) => content_reporting::send(&self.shared, report),
            Order::Route(address) => routes::begin(&self.shared, address),
            Order::PrepareLeave(review) => {
                let _ = self.enroll_orders.send(EnrollOrder::PrepareLeave(review));
            }
            Order::ForgetLeave(review) => {
                let _ = self.enroll_orders.send(EnrollOrder::ForgetLeave(review));
            }
            Order::ConfirmLeave(review) => {
                // An older review is already spent. It needn't wait for Android to answer a newer one. A duplicate of the
                // current review does wait, so its Stale can't arrive before the real confirmation's end for the same number.
                if self.shared.to_sign.is_older_than_waiter(review) {
                    self.shared
                        .outlet
                        .tell(Report::Left(review, Leaving::Stale));
                } else {
                    let _ = self.enroll_orders.send(EnrollOrder::ConfirmLeave(review));
                }
            }
            // The task that has asked for it waits, so it doesn't go through the list of orders for that one.
            Order::SignLeaving(review, Private(end)) => self.shared.to_sign.give(review, end),
            Order::Network { addresses, proxy } => {
                // Nothing may go to the internet before this, and a new address makes the links try at once.
                if let Some(order) = self.shared.has_a_proxy(proxy.clone()) {
                    self.to_account(order);
                }
                self.shared.is_in(&addresses);
                self.shared.departures.network(addresses, proxy);
            }
            Order::Depart(number) => {
                if self.departing.is_some() {
                    self.shared.departures.job(number);
                } else {
                    self.shared.outlet.tell(Report::Departed(number));
                }
            }
            Order::StopDeparting(number) => self.shared.departures.stop_job(number),
            Order::Named(name) => {
                let mut wanted = lock(&self.shared.device_name);
                if *wanted != name {
                    *wanted = name;
                    self.shared.name_changed.notify_one();
                }
            }
            Order::AppVersion(said) => {
                let version = app_version(&said);
                if let Err(what) = version {
                    self.shared.note(Line::NoVersion(what));
                }
                self.shared
                    .requests
                    .app_version(version.as_ref().ok().map(AppVersion::version));
                self.shared
                    .adding
                    .app_version(version.as_ref().ok().map(AppVersion::version));
                *lock(&self.shared.app_version) = version.ok();
            }
        }
    }

    /// Something of signing in, joining the account and pairing.
    fn join(&self, action: Action) {
        let enroll = |order| {
            let _ = self.enroll_orders.send(order);
        };
        let pair = |order| {
            let _ = self.pair_orders.send(order);
        };
        match action {
            Action::Send(request) => requests::begin(&self.shared, request),
            Action::Join {
                join,
                account_id,
                token,
                context,
            } => enroll(EnrollOrder::Join {
                join,
                account_id,
                token,
                context,
            }),
            Action::AskAgain { join, errors } => enroll(EnrollOrder::AskAgain(join, errors)),
            Action::Withdraw(join) => enroll(EnrollOrder::Withdraw(join)),
            Action::LookAt(look, code) => pairing::look(&self.shared, look, code),
            Action::Pair { pairing, code } => pair(PairOrder::Pair(pairing, code)),
            Action::Confirm { pairing, computer } => {
                let first = self.shared.place.goes_first();
                self.shared.offers.makes_way();
                pair(PairOrder::Confirm(pairing, computer, first));
            }
            Action::LookAgain(pairing, computer) => pair(PairOrder::LookAgain(pairing, computer)),
            Action::ListenForOffers(listens) => offers::listens(&self.shared, listens),
            Action::AnswerOffer(offer, computers) => {
                self.shared.offers.answer(offer, &computers);
            }
            Action::DropOffer(offer) => self.shared.offers.gives_up(offer),
            Action::CancelPairing(pairing) => pair(PairOrder::Cancel(pairing)),
            Action::AnswerPairing(pairing, yes) => pair(PairOrder::Answer(pairing, yes)),
            // Somebody would wait for these for ever.
            Action::Keep(_)
            | Action::Forget
            | Action::Ask(..)
            | Action::NoteUsed(_)
            | Action::KeepName(_)
            | Action::KeepAddress { .. }
            | Action::ConnectAnew(_) => {
                let why = "an action of joining that isn't the driver's".to_owned();
                self.shared.tasks.fail(why);
            }
        }
    }

    /// Something about new devices and removals of the account.
    fn approve(&self, action: DevicesAction) {
        let shared = &self.shared;
        match action {
            DevicesAction::Read(number) => approving::read(shared, number),
            DevicesAction::Renew => approving::renew(shared),
            DevicesAction::Register(call, key) => approving::register(shared, call, key),
            DevicesAction::Answer(answer) => approving::answer(shared, *answer),
            DevicesAction::GiveSignature(call, Private(end)) => shared.approvals.give(call, end),
            DevicesAction::Abandon(call) => shared.approvals.abandon(call),
            DevicesAction::CancelDeletion(call) => deleting::cancel(shared, call),
            DevicesAction::Confirm(mark) => shared.notices.confirm(&mark),
            // Somebody would wait for these for ever.
            DevicesAction::LookAtKey
            | DevicesAction::MakeKey(_)
            | DevicesAction::KeepRegistration(_)
            | DevicesAction::RemovalKeyed(..)
            | DevicesAction::KeepDeletion(_)
            | DevicesAction::ForgetRegistration
            | DevicesAction::ForgetKey
            | DevicesAction::OpenPrompt(..)
            | DevicesAction::ClosePrompt(_)
            | DevicesAction::Show(_)
            | DevicesAction::ClearAlerts
            | DevicesAction::AccountEnded(_) => {
                let why = "an action about new devices that isn't the driver's".to_owned();
                shared.tasks.fail(why);
            }
        }
    }

    fn to_account(&self, order: AccountOrder) {
        let _ = self.account_orders.send(order);
    }

    /// The session with this number, unless it's over.
    fn session(&self, id: SessionId) -> Option<(&Arc<Computer>, Arc<Session>)> {
        (self.computers.values()).find_map(|computer| Some((computer, computer.session_with(id)?)))
    }

    /// A computer, with its tasks. They are started at the first order for it.
    fn computer(&mut self, key: &ComputerKey) -> Option<Arc<Computer>> {
        if let Some(computer) = self.computers.get(key) {
            return Some(computer.clone());
        }
        let Ok(peer) = PublicKey::from_hex(key.as_str()) else {
            // The work loop would wait for a computer that can't exist, and nobody would ever say anything about it.
            let why = "the key of a computer is none".to_owned();
            self.shared.tasks.fail(why);
            return None;
        };
        let number = self.computers.len() as u32 + 1;
        let (links, link_orders) = unbounded_channel();
        let (watches, watch_orders) = unbounded_channel();
        self.shared.members.has_links(key.clone(), links.clone());
        (self.shared.numbered)(number, key);
        let computer = Arc::new(Computer::new(key.clone(), peer, number, links, watches));
        let tasks = &self.shared.tasks;
        tasks.spawn(links::run(
            self.shared.clone(),
            computer.clone(),
            link_orders,
        ));
        tasks.spawn(watches::run(
            self.shared.clone(),
            computer.clone(),
            watch_orders,
        ));
        self.computers.insert(key.clone(), computer.clone());
        Some(computer)
    }

    /// Says goodbye to everybody, and waits until nothing is written any more.
    async fn end(self) {
        // Closes the connection to the account's service, which finishes what it is writing.
        drop(self.account_orders);
        // An attempt that runs is told to end, and what comes of it is still written down.
        self.shared.departures.end();
        // A pairing with the person's yes is saved, and an answer that is on its way about joining the account is taken in.
        drop((self.enroll_orders, self.pair_orders));
        // The library says goodbye in all sessions, and waits for the answers and for the store.
        let library = self.shared.library.clone();
        let _ = tokio::join!(
            library.shutdown(),
            self.account,
            self.enrolling,
            self.pairing,
            async {
                if let Some(departing) = self.departing {
                    let _ = departing.await;
                }
            }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_that_the_computers_dont_take_is_left_out() {
        for (said, expected) in [
            ("1.1 (553)", Ok(("1.1", "553"))),
            ("0.1.0-beta+7 (12)", Ok(("0.1.0-beta+7", "12"))),
            ("1.1", Err("it has no build")),
            ("1.1 ()", Err("build")),
            ("(553)", Err("it has no build")),
            (" (553)", Err("version")),
            ("1.1 for Ada (553)", Err("version")),
            ("1.1 (55\n3)", Err("build")),
            ("", Err("it has no build")),
        ] {
            let version = app_version(said);
            let found = version.as_ref().map(|its| (its.version(), its.build()));
            assert_eq!(found, expected.as_ref().copied(), "{said:?}");
        }
        let long = format!("{} (1)", "1".repeat(33));
        assert_eq!(app_version(&long), Err("version"));
    }
}
