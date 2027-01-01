//! What all tasks of the driver share, and one computer as they see it.

use std::any::Any;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use cortexkit_fed_client::control::{RelayControlHandle, RelayControlReceiver};
use cortexkit_fed_client::renewal::Renewal;
use cortexkit_fed_client::{
    AppVersion, AppliedCatalog, ClientCoordinator, OperationDelivery, OperationKind, OriginSession,
};
use fed_core::identity::{DeviceKeypair, PublicKey};
use fed_core::profile::RendezvousConfig;
use futures_util::FutureExt as _;
use phone_core::{
    AccountComputer, AccountEnd, Call, ComputerKey, LookNumber, PhoneProxy, ReadingId, Report,
    SessionId,
};
use phone_join::Unfinished;
use phone_store::LibraryStore;
use tokio::sync::OnceCell;
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::account::{AsksAccount, Standing};
use crate::approving::Approvals;
use crate::changes::Ahead;
use crate::chats::{CallOf, Stops};
use crate::confirming::Place;
use crate::departing::{Departs, Departures};
use crate::driver::Numbered;
use crate::driver::{MoreAddresses, Parts};
use crate::leaving::ToSign;
use crate::links::LinkOrder;
use crate::notices::Notices;
use crate::offers::Offers;
use crate::outlet::Outlet;
use crate::places::Places;
use crate::posts::Posts;
use crate::proofs::Proofs;
use crate::record::{AccountLine, ComputerNumber, Line, Record};
use crate::removing::Removals;
use crate::requests::Requests;
use crate::roster::{Members, Roster};
use crate::tasks::{Tasks, words_of};
use crate::watches::WatchOrder;
use crate::web::{Asked, Catalog};

/// Something to do with the store. What it gives back can be of any type.
type StoreWork = Box<dyn FnOnce(&LibraryStore) -> Box<dyn Any + Send> + Send>;

/// What all tasks share. It lives as long as the driver.
pub(crate) struct Shared {
    pub store: Arc<LibraryStore>,
    pub service: RendezvousConfig,
    pub signing_keys: crate::SigningKeys,
    /// The phone's local name. Other devices use the account's copy, which has to be updated separately.
    pub device_name: Mutex<String>,
    pub name_changed: tokio::sync::Notify,
    pub enrollment_changed: tokio::sync::watch::Sender<()>,
    /// The version of the app that each computer hears at the beginning of a session. `None` when what the app says of it is of no use for that.
    pub app_version: Mutex<Option<AppVersion>>,
    /// What the work loop has said last about the proxy of the phone's network. `None` until its first word.
    pub proxy: Mutex<Option<Option<PhoneProxy>>>,
    pub more_addresses: MoreAddresses,
    pub record: Record,
    pub numbered: Numbered,
    #[cfg(feature = "traffic")]
    pub traffic: Option<crate::TrafficObserver>,
    pub outlet: Arc<Outlet>,
    pub tasks: Tasks,
    /// The way to the account service for signing in.
    pub requests: Requests,
    /// The way to the public catalog, and the questions to it that are under way.
    pub catalog: Catalog,
    pub posts: Posts,
    pub asked: Mutex<Asked>,
    /// Who belongs to the account, as it was read last.
    pub members: Members,
    pub library: Arc<ClientCoordinator<LibraryStore>>,
    pub proofs: Arc<Proofs>,
    /// The calls about new devices.
    pub approvals: Approvals,
    /// The question for the signature with which the phone leaves its account.
    pub to_sign: ToSign,
    /// Reviews and signed retries are held only while this sign-in and registration are current.
    pub removals: Removals,
    pub adding: crate::adding::Adding,
    /// The notice of the account that waits for a word.
    pub notices: Notices,
    /// Asks the account's service for ways over its relay.
    pub relay: RelayControlHandle,
    /// The computers of the pairings that run. They get a way over the relay although they aren't paired yet.
    pub pairs_with: Mutex<Vec<PublicKey>>,
    /// The library's one place for comparing codes and for offers.
    pub place: Place,
    pub offers: Offers,
    /// Tells computers that were removed that the phone has left.
    pub departures: Departures,
    /// The computers of the account that aren't paired, as they were told last.
    pub told_account: Mutex<Option<Vec<AccountComputer>>>,
    /// What the account's device list called the phone when it last named it.
    pub told_own_name: Mutex<Option<String>>,
    /// The pairings without an answer, as they were told last.
    pub told_unfinished: Mutex<Vec<Unfinished>>,
    /// What needs the phone's own keys. There are none before the first sign-in.
    keys: OnceCell<Keys>,
    last_session: AtomicU64,
    /// The end of the account was reported.
    is_account_over: AtomicBool,
    /// When the account may be asked again whether it still has this phone.
    pub asks_account: Mutex<AsksAccount>,
    /// How the phone stands with the account's service.
    pub standing: Standing,
    /// The looks that are under way.
    pub looks: Mutex<HashMap<LookNumber, CancellationToken>>,
}

/// The phone's own keys, and what is made with them once.
pub(crate) struct Keys {
    pub pair: Arc<DeviceKeypair>,
    pub renewal: Renewal,
}

/// The library takes these one after the other for each run of the account connection.
pub(crate) type RelayRequests = RelayControlReceiver;

impl Shared {
    pub fn new(
        parts: Parts,
        roster: Roster,
        outlet: Arc<Outlet>,
        tasks: Tasks,
        relay: RelayControlHandle,
        departs: Departs,
        #[cfg(feature = "traffic")] traffic: Option<crate::TrafficObserver>,
    ) -> Self {
        let Parts {
            store,
            service,
            signing_keys,
            sign_in,
            more_addresses,
            record,
            numbered,
        } = parts;
        let proofs = Arc::new(Proofs::new(store.clone(), outlet.clone()));
        let library = ClientCoordinator::new(store.clone()).with_proof(proofs.clone());
        let adding = crate::adding::Adding::new(&service.control_url);
        Self {
            store,
            service,
            signing_keys,
            device_name: Mutex::default(),
            name_changed: tokio::sync::Notify::new(),
            enrollment_changed: tokio::sync::watch::Sender::new(()),
            app_version: Mutex::default(),
            proxy: Mutex::default(),
            more_addresses,
            record,
            numbered,
            #[cfg(feature = "traffic")]
            traffic,
            approvals: Approvals::default(),
            to_sign: ToSign::default(),
            removals: Removals::default(),
            adding,
            notices: Notices::new(outlet.clone()),
            outlet,
            tasks,
            requests: Requests::new(&sign_in),
            catalog: Catalog::new(),
            posts: Posts::default(),
            asked: Mutex::default(),
            members: Members::new(roster),
            library: Arc::new(library),
            proofs,
            relay,
            pairs_with: Mutex::default(),
            place: Place::default(),
            offers: Offers::default(),
            departures: Departures::new(departs),
            told_account: Mutex::default(),
            told_own_name: Mutex::default(),
            told_unfinished: Mutex::default(),
            keys: OnceCell::new(),
            last_session: AtomicU64::new(0),
            is_account_over: AtomicBool::new(false),
            asks_account: Mutex::default(),
            standing: Standing::default(),
            looks: Mutex::default(),
        }
    }

    pub fn note(&self, line: Line) {
        (self.record)(line);
    }

    pub fn next_session(&self) -> SessionId {
        SessionId(self.last_session.fetch_add(1, Ordering::Relaxed) + 1)
    }

    /// The phone doesn't belong to its account any more. Whoever hears of it first says so, and it's reported once.
    pub fn account_over(&self, end: AccountEnd) {
        if !self.is_account_over.swap(true, Ordering::Relaxed) {
            self.removals.end();
            self.adding.end_account();
            self.note(Line::Account(AccountLine::Over(end)));
            self.departures.are_over();
            self.outlet.tell(Report::AccountEnded(end));
        }
    }

    /// Does something with the store on a thread that may wait. A panic there ends the driver.
    pub async fn with_store<T: Send + 'static>(
        &self,
        work: impl FnOnce(&LibraryStore) -> T + Send + 'static,
    ) -> Option<T> {
        let work: StoreWork = Box::new(move |store| Box::new(work(store)));
        let done = self.run_with_store(work).await?;
        Some(*done.downcast().expect("it's what the work has given back"))
    }

    /// [`with_store`](Self::with_store) without a type that differs from work to work, because Tokio brings its code for a task
    /// once more for each type.
    async fn run_with_store(&self, work: StoreWork) -> Option<Box<dyn Any + Send>> {
        let store = self.store.clone();
        match tokio::task::spawn_blocking(move || work(&store)).await {
            Ok(done) => Some(done),
            Err(error) => {
                if error.is_panic() {
                    let words = words_of(error.into_panic().as_ref());
                    self.tasks.fail(words);
                }
                None
            }
        }
    }

    /// The phone's own keys. Whoever orders a connection has signed in, so they are there. If they aren't, nothing can be
    /// connected and nothing but a new start helps, so the driver ends instead of being silent.
    pub async fn keys(&self) -> Option<&Keys> {
        let made = self.keys.get_or_try_init(|| async {
            let store = self.store.clone();
            let read = tokio::task::spawn_blocking(move || store.device_keys()).await;
            let pair = read
                .map_err(|_| "reading the phone's own keys has panicked")?
                .map_err(|_| "the phone's own keys can't be read")?
                .ok_or("the phone has no keys of its own yet")?;
            let pair = Arc::new(pair);
            Ok::<_, &str>(Keys {
                renewal: Renewal::production(
                    self.store.clone(),
                    pair.clone(),
                    pair.clone(),
                    &self.service.control_url,
                ),
                pair,
            })
        });
        match made.await {
            Ok(keys) => Some(keys),
            Err(why) => {
                self.tasks.fail(why.to_owned());
                None
            }
        }
    }
}

/// A computer for which there was an order. It stays until the driver ends, because a change can outlive every link.
pub(crate) struct Computer {
    pub key: ComputerKey,
    pub peer: PublicKey,
    /// Its number in the record.
    pub number: ComputerNumber,
    /// To the task that does everything about its links.
    pub links: UnboundedSender<LinkOrder>,
    /// To the task that opens and closes its watches.
    pub watches: UnboundedSender<WatchOrder>,
    /// The newest change of each sequence, by its name, until it has ended.
    pub handing_over: Mutex<HashMap<Cow<'static, str>, Ahead>>,
    pub places: Places,
    session: Mutex<Option<Arc<Session>>>,
}

impl Computer {
    pub fn new(
        key: ComputerKey,
        peer: PublicKey,
        number: ComputerNumber,
        links: UnboundedSender<LinkOrder>,
        watches: UnboundedSender<WatchOrder>,
    ) -> Self {
        Self {
            key,
            peer,
            number,
            links,
            watches,
            handing_over: Mutex::default(),
            places: Places::new(),
            session: Mutex::default(),
        }
    }

    /// The session that the work loop knows of, unless it's over.
    pub fn session(&self) -> Option<Arc<Session>> {
        lock(&self.session).clone()
    }

    /// The same, if it's this one.
    pub fn session_with(&self, id: SessionId) -> Option<Arc<Session>> {
        self.session().filter(|session| session.id == id)
    }

    /// Only the task of the links calls this.
    pub fn begin(&self, session: Arc<Session>) {
        *lock(&self.session) = Some(session);
    }

    /// Ends the session, and with it everything that goes on in it. Whatever belongs to it reports nothing from now on.
    /// Only the task of the links calls this.
    pub fn end(&self) -> Option<Arc<Session>> {
        let session = lock(&self.session).take()?;
        session.over.cancel();
        lock(&session.readings).clear();
        lock(&session.chats).clear();
        Some(session)
    }
}

/// A session of which the work loop has heard, or hears in the same moment.
pub(crate) struct Session {
    pub id: SessionId,
    pub wire: OriginSession,
    /// The local pairing that opened the link, which may no longer be current.
    pub pairing: Option<i64>,
    pub since: Instant,
    /// The end was reported, or the link was closed.
    over: CancellationToken,
    /// Somebody has found out that it takes nothing any more.
    is_lost: CancellationToken,
    /// The computer's list has the watch for its offers to pair with several computers.
    pub offers_others: AtomicBool,
    /// The readings that are under way.
    pub readings: Mutex<HashMap<ReadingId, CancellationToken>>,
    /// The calls of chats and features that are under way.
    pub chats: Mutex<HashMap<CallOf, Stops>>,
}

impl Session {
    pub fn new(id: SessionId, wire: OriginSession, pairing: Option<i64>) -> Self {
        Self {
            id,
            wire,
            pairing,
            since: Instant::now(),
            over: CancellationToken::new(),
            is_lost: CancellationToken::new(),
            offers_others: AtomicBool::new(false),
            readings: Mutex::default(),
            chats: Mutex::default(),
        }
    }

    /// Waits for the end. Whatever goes on in the session stops then without a word.
    ///
    /// Everything runs on one thread, and the end is noted before it's reported. So a task that looks here first, and
    /// reports without waiting once more, never says anything after the end.
    pub async fn over(&self) {
        self.over.cancelled().await;
    }

    pub fn is_over(&self) -> bool {
        self.over.is_cancelled()
    }

    /// Says that the session takes nothing any more. The task of the links reports its end then.
    pub fn lose(&self) {
        self.is_lost.cancel();
    }

    /// Waits until somebody has called [`lose`](Self::lose).
    pub async fn lost(&self) {
        self.is_lost.cancelled().await;
    }

    /// Whether the library has closed it already. The task of the links may not have been told yet.
    pub fn is_closed(&self) -> bool {
        closed(&self.wire).now_or_never().is_some()
    }
}

/// Waits until the library has closed a session.
pub(crate) async fn closed(wire: &OriginSession) {
    // No list has a higher number than this, so only the end is left to wait for.
    while wire.wait_for_catalog_change(Some(u64::MAX)).await.is_ok() {}
}

/// Whether this call changes something, by a list of operations. `None` when the list doesn't have it as a call.
pub(crate) fn kind_in(list: &AppliedCatalog, call: &Call) -> Option<OperationKind> {
    let of_service = (list.modules.iter())
        .filter(|module| module.module_id == call.service)
        .flat_map(|module| &module.operations);
    of_service
        .filter(|its| its.name == call.operation && its.delivery == OperationDelivery::Unary)
        .map(|its| its.kind)
        .next()
}

/// The body of a call, with the parameters byte for byte as they came.
pub(crate) fn body_of(call: &Call) -> Vec<u8> {
    let operation = serde_json::Value::from(call.operation);
    format!(r#"{{"method":{operation},"params":{}}}"#, call.params).into_bytes()
}

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // Each of them holds one map or one value, which nothing leaves half changed.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whole milliseconds since a moment.
pub(crate) fn since(moment: Instant) -> u64 {
    moment.elapsed().as_millis().try_into().unwrap_or(u64::MAX)
}

/// A span as the library takes it. It refuses one outside of these bounds.
pub(crate) fn deadline(span: phone_core::Millis) -> u64 {
    use fed_core::profile::{MAX_DEADLINE_MS, MIN_DEADLINE_MS};
    let span = u64::try_from(span).unwrap_or(0);
    span.clamp(MIN_DEADLINE_MS, MAX_DEADLINE_MS)
}
