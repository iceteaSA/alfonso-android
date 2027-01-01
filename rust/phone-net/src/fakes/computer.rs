//! A computer that does what the test says.

use std::collections::{HashMap, HashSet};
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fed_core::frame::{
    CallFrameKind, EffectRef, EffectStatusKind, EffectStatusListItem, FedFrame, FedHeader,
    HelloAnnouncement, encode_frame,
};
use fed_core::identity::{DeviceKeypair, PublicKey};
use fed_core::session::{
    CloseReason, FEATURE_ECHO_V1, FEATURE_EFFECTS_V1, FEATURE_EFFECTS_V2, FEATURE_FRAMED_CALLS_V1,
    FEATURE_MGMT_V1, FEATURE_PRESENCE_MARKS_V1, FEATURE_PRESENCE_REVIEW_V1,
    FEATURE_PRESENCE_WORDS_V1, FEATURE_SUBSCRIBE_V1, HelloParams, NegotiatedSession, OutboundFrame,
    RECIPIENT_TOMBSTONED_BYE, SessionDriver, SessionEvent, SessionHandle, bye_header,
    call_frame_header, catalog_header, effect_status_list_result_frame,
    effect_status_result_header, effect_status_running_header, encode_hello,
    exchange_hello_announcing, send_standalone_frame_bounded,
};
use serde_json::{Value, json};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite};
use tokio::net::TcpListener;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::task::AbortHandle;
use tokio::time::Instant;

use super::comparing::{Comparing, Kept, Opened, Slip};
use super::offering::Offering;
use super::pairing::{Pairing, Window};
use super::service::Device;
use super::wire::{Cut, Cuttable, Log, Pace};
use crate::computer::lock;

/// So many watches a phone can have open on one computer.
#[expect(clippy::cast_possible_truncation, reason = "it's 16")]
const MOST_WATCHES: usize = fed_core::profile::DEFAULT_MAX_SUBSCRIPTIONS as usize;
/// What a computer says to the next one.
const NO_MORE_WATCHES: &str = "fed_subscription_limit";

/// An operation that a computer offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// A call that changes nothing: the service and the operation.
    Reads(&'static str, &'static str),
    /// A call that changes something.
    Changes(&'static str, &'static str),
    /// A call that changes something and takes so many bytes along.
    Takes(&'static str, &'static str, u64),
    /// A watch.
    Watches(&'static str, &'static str),
}

/// A call that has arrived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// Its number, counted over all sessions.
    pub call: usize,
    /// The session in which it came.
    pub session: usize,
    /// The service.
    pub service: String,
    /// The operation.
    pub operation: String,
    /// The whole body as it came, without the bytes that came along.
    pub body: Vec<u8>,
    /// The bytes that came along, if any could.
    pub bytes: Option<Vec<u8>>,
    /// Whether it changes something.
    pub changes: bool,
}

/// What a computer says to a call.
#[derive(Clone, Debug)]
pub enum Reply {
    /// The answer of the service.
    Body(Vec<u8>),
    /// A refusal: its code, and its `detail` unless that is null. A code that begins with `fed_` is the computer's own.
    Refused(&'static str, Value),
    /// Nothing for now. See [`FakeComputer::reply`].
    Later,
    /// The service has done it, and the connection dies before anybody hears of it.
    DoneAndLost(Vec<u8>),
    /// The connection dies before the service has got it.
    Lost,
    /// The service has done it (`true`) or has ended it with an error (`false`), and the connection dies before anybody hears of it. And
    /// the answer is longer than the phone takes, so the computer leaves it out when it's asked what has become of the call. While the
    /// connection lives, a computer says `fed_body_too_large` instead, see [`Refused`](Self::Refused).
    LeftOut(bool),
}

/// Something that has happened at the computer. Sessions are counted from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    /// Somebody has connected.
    Knock,
    /// A handshake begins.
    Handshake,
    /// There is a session.
    Session(usize),
    /// The phone has sent this signature as its proof.
    Proof(usize, Vec<u8>),
    /// A call has come.
    Call(Asked),
    /// The phone has given up a call.
    CallGivenUp(usize),
    /// The phone wants to watch: the session, the number of the watch in it, the operation and the parameters.
    Watch(usize, u64, String, Vec<u8>),
    /// The phone has said goodbye to a watch.
    WatchGoodbye(usize, u64),
    /// The phone has said goodbye, with this code.
    Goodbye(usize, String),
    /// A session is over.
    Over(usize),
    /// This phone has scanned the code that is shown, and waits for the person at the computer.
    Pairing(PublicKey),
    /// The phone has sent these certificates as its proof.
    Certificates(Vec<Vec<u8>>),
    /// The connection of the pairing is over.
    PairingOver,
    /// The computers show this code for a phone that somebody adds here from another one.
    Comparing(String),
    /// The person at the phone has said whether the codes are the same.
    CodesMatch(bool),
    /// That is over, whichever way.
    ComparingOver,
    /// A phone has asked what became of it.
    AskedAgain,
}

/// A computer on this machine. It listens on `127.0.0.1` at a port that the system has chosen.
#[derive(Clone)]
pub struct FakeComputer(pub(super) Arc<Inside>);

type Conduct = Box<dyn FnMut(&Asked) -> Reply + Send>;

pub(super) struct Inside {
    runtime: Handle,
    pub keys: Arc<DeviceKeypair>,
    pub log: Log<Seen>,
    pub state: Mutex<State>,
    calls: AtomicU64,
    pace: Pace,
}

pub(super) struct State {
    address: String,
    listener: Option<AbortHandle>,
    pub phones: HashSet<PublicKey>,
    removed_phones: HashSet<PublicKey>,
    /// The code that it shows.
    pub window: Option<Window>,
    /// How many it has shown.
    pub codes: u8,
    /// The phone that has scanned it.
    pub pairing: Option<Pairing>,
    /// The phone for which it waits, because somebody at another computer adds it.
    pub opened: Option<Opened>,
    /// How many times that has happened.
    pub windows: u64,
    /// The code of it, while the two people compare it.
    pub comparing: Option<Comparing>,
    pub kept: Vec<Kept>,
    pub slip: Slip,
    /// The other computers that it offers to a phone.
    pub offering: Option<Offering>,
    /// It takes connections and says nothing.
    is_mute: bool,
    offers: Vec<Offer>,
    words: HashMap<&'static str, Vec<&'static str>>,
    /// The number of the newest list of operations.
    generation: u64,
    incarnation: u64,
    ledger_epoch: u64,
    /// The versions of the protocol. `None` for those that this library speaks.
    speaks: Option<Vec<u64>>,
    reviews_presence: bool,
    marks_presence: bool,
    words_presence: bool,
    /// It offers the second key exchange, the one that a quantum computer can't undo.
    offers_safe_links: bool,
    /// What its hello calls its machine, in 32 hex digits.
    machine_id: Option<String>,
    /// The version of the app that the phone has named in its last hello, and the number of the build.
    app_version: Option<(String, String)>,
    conducts: HashMap<String, Conduct>,
    /// A refused watch: the operation and the code. An empty code says nothing at all.
    refused_watches: HashMap<String, &'static str>,
    /// What was done, by the number that the phone gave it. `None` while it's being done.
    ledger: HashMap<EffectRef, Option<Done>>,
    pub sessions: Vec<Session>,
    calls: Vec<(Asked, EffectRef)>,
    /// The chats that it has, if any.
    pub chats: Option<phone_chat::fakes::Computer>,
}

/// The end of a call. `None` for an answer that is longer than the phone takes.
type Done = (CallFrameKind, Option<Vec<u8>>);

pub(super) struct Session {
    out: UnboundedSender<Out>,
    cut: Cut,
    /// The open watches by their numbers.
    pub watches: HashMap<u64, String>,
    is_over: bool,
}

/// What a session sends, in this order.
pub(super) enum Out {
    Frame(OutboundFrame),
    Goodbye(&'static str),
    Restarting,
    /// Ends the connection without a word.
    Break,
}

pub(super) fn frame(header: &Value, body: Vec<u8>) -> Out {
    Out::Frame(OutboundFrame {
        header_json: header.to_string().into_bytes(),
        body,
    })
}

impl FakeComputer {
    /// Starts a computer with keys of its own. It knows no phone and offers nothing yet.
    pub fn start(runtime: &Handle) -> Self {
        // Its key has to sort above that of a phone, or the phone may not open the way over the relay. An app's own kind of
        // key sorts below every other one.
        let keys = DeviceKeypair::generate().expect("the system has random numbers");
        let computer = Self(Arc::new(Inside {
            runtime: runtime.clone(),
            keys: Arc::new(keys),
            log: Log::new(),
            calls: AtomicU64::new(0),
            pace: Pace::default(),
            state: Mutex::new(State {
                address: String::new(),
                listener: None,
                phones: HashSet::new(),
                removed_phones: HashSet::new(),
                window: None,
                codes: 0,
                pairing: None,
                opened: None,
                windows: 0,
                comparing: None,
                kept: Vec::new(),
                slip: Slip::default(),
                offering: None,
                is_mute: false,
                offers: Vec::new(),
                words: HashMap::new(),
                generation: 1,
                incarnation: 1,
                ledger_epoch: 1,
                speaks: None,
                reviews_presence: false,
                marks_presence: false,
                words_presence: false,
                offers_safe_links: false,
                machine_id: None,
                app_version: None,
                conducts: HashMap::new(),
                refused_watches: HashMap::new(),
                ledger: HashMap::new(),
                sessions: Vec::new(),
                calls: Vec::new(),
                chats: None,
            }),
        }));
        computer.listen().expect("the system has a free port");
        computer
    }

    /// Its key.
    pub fn key(&self) -> PublicKey {
        self.0.keys.public()
    }

    /// Its entry in the account's list, with both of its keys and this enrollment.
    pub fn enrolled(&self, name: &str, enrollment: &str) -> Device {
        Device::enrolled(&self.0.keys, name, enrollment)
    }

    /// Where it listens.
    pub fn address(&self) -> String {
        self.state().address.clone()
    }

    /// Everything that has happened so far.
    pub fn log(&self) -> Vec<Seen> {
        self.0.log.all()
    }

    /// Waits until the log is as it should be.
    pub async fn until(&self, is_so: impl Fn(&[Seen]) -> bool) {
        self.0.log.until(is_so).await;
    }

    // What it is

    /// It accepts this phone from now on.
    pub fn knows(&self, phone: PublicKey) {
        let mut state = self.state();
        state.removed_phones.remove(&phone);
        state.phones.insert(phone);
    }

    /// It has removed this phone: the next connection is closed without a word, and those that are open end.
    pub fn forgets(&self, phone: PublicKey) {
        self.state().phones.remove(&phone);
        self.breaks();
    }

    /// Like [`Self::forgets`], but sends the authenticated goodbye before closing.
    pub fn unpairs(&self, phone: PublicKey) {
        let mut state = self.state();
        state.phones.remove(&phone);
        for session in &state.sessions {
            session.send(Out::Goodbye("fed_tombstoned"));
        }
    }

    /// Remembers an earlier removal and tells the phone at its next handshake, before sending hello.
    pub fn remembers_removing(&self, phone: PublicKey) {
        let mut state = self.state();
        state.phones.remove(&phone);
        state.removed_phones.insert(phone);
    }

    /// It speaks these versions of the protocol from now on, or, with `None`, the same as this app. All connections end.
    pub fn speaks(&self, versions: Option<&[u64]>) {
        self.state().speaks = versions.map(<[u64]>::to_vec);
        self.breaks();
    }

    /// It offers these operations from now on, and tells everybody who is connected.
    pub fn offers(&self, offers: &[Offer]) {
        let mut state = self.state();
        state.offers = offers.to_vec();
        state.tell_offers();
    }

    /// The same, beside those that it offers already.
    pub fn offers_also(&self, offers: &[Offer]) {
        let mut state = self.state();
        state.offers.extend_from_slice(offers);
        state.tell_offers();
    }

    /// Advertises these capability words alongside the operations of the service.
    pub fn provides(&self, service: &'static str, words: &[&'static str]) {
        let mut state = self.state();
        state.words.insert(service, words.to_vec());
        state.tell_offers();
    }

    /// A service has restarted: the list of operations has a new number and is the same.
    pub fn offers_the_same_again(&self) {
        self.state().tell_offers();
    }

    /// Sends a catalog fixture through an open session without reserializing its modules.
    pub fn sends_catalog(&self, body: Vec<u8>) {
        let mut state = self.state();
        state.generation += 1;
        for session in &state.sessions {
            session.send(Out::Frame(OutboundFrame {
                header_json: catalog_header(state.generation),
                body: body.clone(),
            }));
        }
    }

    /// Says what the service does with the calls of an operation. Without it, every call is answered with `{"result":{}}`.
    pub fn answers(&self, operation: &str, conduct: impl FnMut(&Asked) -> Reply + Send + 'static) {
        let conduct: Conduct = Box::new(conduct);
        self.state().conducts.insert(operation.to_owned(), conduct);
    }

    /// Answers a call that was put off with [`Reply::Later`].
    pub fn reply(&self, call: usize, reply: Reply) {
        self.0.reply(call, reply);
    }

    /// Refuses the watches of an operation with this code. With an empty one it never says anything to them.
    pub fn refuses_watches(&self, operation: &str, code: &'static str) {
        (self.state().refused_watches).insert(operation.to_owned(), code);
    }

    /// Serves the watches of an operation again.
    pub fn serves_watches(&self, operation: &str) {
        self.state().refused_watches.remove(operation);
    }

    /// Sends a notice to every open watch of an operation. Returns how many there were.
    pub fn notify(&self, operation: &str, body: &[u8]) -> usize {
        let state = self.state();
        let mut told = 0;
        for session in &state.sessions {
            for id in session.watching(operation) {
                session.send(frame(&json!({"type": "notice", "id": id}), body.to_vec()));
                told += 1;
            }
        }
        told
    }

    /// Ends every open watch of an operation, for this reason.
    pub fn ends_watches(&self, operation: &str, reason: &str, body: &[u8]) {
        for session in &mut self.state().sessions {
            for id in session.watching(operation).collect::<Vec<_>>() {
                session.watches.remove(&id);
                let header = json!({"type": "end", "id": id, "reason": reason});
                session.send(frame(&header, body.to_vec()));
            }
        }
    }

    /// From the next session on, its hello says that a phone may review what it asks the person for.
    pub fn reviews_presence(&self) {
        self.state().reviews_presence = true;
    }

    /// From the next session on, its hello says whether it knows `marks` on the watch for these requests.
    pub fn marks_presence(&self, does: bool) {
        self.state().marks_presence = does;
    }

    /// From the next session on, its hello says whether it sends the phrase of such a request beside its English.
    pub fn words_presence(&self, does: bool) {
        self.state().words_presence = does;
    }

    /// Whether it offers the second key exchange from the next session on. The phone then does its half of it by itself. An older
    /// computer never offers it, and on every other one it can be switched off.
    pub fn offers_safe_links(&self, does: bool) {
        self.state().offers_safe_links = does;
    }

    /// From the next session on, its hello calls its machine this, in 32 hex digits.
    pub fn calls_its_machine(&self, id: &str) {
        self.state().machine_id = Some(id.to_owned());
    }

    /// The version of the app and the number of its build, as the phone has named them in its last hello.
    pub fn app_version(&self) -> Option<(String, String)> {
        self.state().app_version.clone()
    }

    // What happens to it

    /// All connections die, and both sides notice it.
    pub fn breaks(&self) {
        for session in &self.state().sessions {
            session.send(Out::Break);
        }
    }

    /// All connections die, and nobody notices it.
    pub fn falls_silent(&self) {
        for session in &self.state().sessions {
            session.cut.cut();
        }
    }

    /// It announces a restart in all sessions and ends them. With the next one, its services begin anew.
    pub fn restarts(&self) {
        let mut state = self.state();
        state.incarnation += 1;
        state.generation = 1;
        for session in &state.sessions {
            session.send(Out::Restarting);
        }
    }

    /// Replaces the keys of all connections: it says goodbye to each, and the phone connects anew at once.
    pub fn rotates(&self) {
        for session in &self.state().sessions {
            session.send(Out::Goodbye("fed_rekey_needed"));
        }
    }

    /// Its record of changes is gone, for example because it was set up anew from an old copy.
    pub fn loses_its_records(&self) {
        self.state().ledger.clear();
    }

    /// It has begun a new record of changes, under a new name.
    pub fn begins_new_records(&self) {
        let mut state = self.state();
        state.ledger.clear();
        state.ledger_epoch += 1;
    }

    /// It's off: nobody can connect, and all connections die.
    pub fn is_off(&self) {
        if let Some(listener) = self.state().listener.take() {
            listener.abort();
        }
        self.breaks();
    }

    /// It's on again, at another address than before.
    pub fn is_on(&self) {
        self.listen().expect("the system has a free port");
    }

    /// Takes connections and says nothing in them, or answers new ones again.
    pub fn is_mute(&self, mute: bool) {
        self.state().is_mute = mute;
    }

    /// It can send only so many bytes in a second from now on, as over a weak mobile network. 0 is as many as it likes.
    pub fn sends_slowly(&self, bytes: u64) {
        self.0.pace.is(bytes);
    }

    /// Serves a connection that has come some other way than through its own address, for example over a relay.
    pub fn serve<S>(&self, stream: S)
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        self.0.runtime.spawn(self.0.clone().serve(stream));
    }

    fn listen(&self) -> io::Result<()> {
        // Bound here and not in the task, so that the address is known at once.
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?.to_string();
        let _runtime = self.0.runtime.enter();
        let listener = TcpListener::from_std(listener)?;
        let inside = self.0.clone();
        let task = self.0.runtime.spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let _ = stream.set_nodelay(true);
                tokio::spawn(inside.clone().serve(stream));
            }
        });
        let mut state = self.state();
        state.address = address;
        state.listener = Some(task.abort_handle());
        Ok(())
    }

    pub(super) fn state(&self) -> std::sync::MutexGuard<'_, State> {
        lock(&self.0.state)
    }
}

impl State {
    fn tell_offers(&mut self) {
        self.generation += 1;
        for session in &self.sessions {
            session.send(self.list());
        }
    }

    /// The list of operations.
    fn list(&self) -> Out {
        let mut services: Vec<&str> = Vec::new();
        let mut operations: HashMap<&str, Vec<Value>> = HashMap::new();
        for offer in &self.offers {
            let (service, operation) = match offer {
                Offer::Reads(service, name) => (service, json!({"name": name, "kind": "query"})),
                Offer::Changes(service, name) => (service, json!({"name": name, "kind": "mutate"})),
                Offer::Takes(service, name, most) => (
                    service,
                    json!({"name": name, "kind": "mutate", "payload": {"max_bytes": most}}),
                ),
                Offer::Watches(service, name) => (
                    service,
                    json!({"name": name, "kind": "query", "delivery": "watch"}),
                ),
            };
            if !services.contains(service) {
                services.push(service);
            }
            operations.entry(service).or_default().push(operation);
        }
        let modules: Vec<Value> = (services.iter())
            .map(|service| {
                let mut module = json!({
                    "module_id": service, "module_version": "1",
                    "management": {"operations": operations[service]},
                });
                if let Some(words) = self.words.get(service) {
                    module["provides"] = json!(words);
                }
                module
            })
            .collect();
        Out::Frame(OutboundFrame {
            header_json: catalog_header(self.generation),
            body: json!({ "modules": modules }).to_string().into_bytes(),
        })
    }
}

impl Session {
    pub fn send(&self, out: Out) {
        // When the session is over, nobody reads it.
        let _ = self.out.send(out);
    }

    fn watching(&self, operation: &str) -> impl Iterator<Item = u64> {
        let its = self
            .watches
            .iter()
            .filter(move |(_, its)| *its == operation);
        its.map(|(id, _)| *id)
    }
}

impl Inside {
    /// One connection from the handshake to its end.
    async fn serve<S>(self: Arc<Self>, stream: S)
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        self.log.push(Seen::Knock);
        let cut = Cut::default();
        let mut stream = Cuttable {
            inner: stream,
            cut: cut.clone(),
            pace: self.pace.clone(),
            sending: None,
        };
        let (is_mute, phones) = {
            let state = lock(&self.state);
            (
                state.is_mute,
                state
                    .phones
                    .union(&state.removed_phones)
                    .copied()
                    .collect::<Vec<_>>(),
            )
        };
        if is_mute {
            // Holds the connection open for as long as the runtime lives.
            return std::future::pending().await;
        }
        self.log.push(Seen::Handshake);
        let Some(mut noise) = self.shakes_hands(&mut stream, &phones).await else {
            return;
        };
        let was_removed = lock(&self.state)
            .removed_phones
            .contains(&noise.peer_static());
        if was_removed {
            let header = bye_header(RECIPIENT_TOMBSTONED_BYE, "");
            let frame = encode_frame(&header, &[]).expect("the goodbye is short");
            let soon = Instant::now() + Duration::from_secs(5);
            let _ = send_standalone_frame_bounded(&mut stream, &mut noise, &frame, soon).await;
            let _ = stream.read_to_end(&mut Vec::new()).await;
            return;
        }
        let (ours, announcement, speaks) = {
            let state = lock(&self.state);
            let mut ours = hello(state.incarnation, state.ledger_epoch);
            if state.reviews_presence {
                ours.features.push(FEATURE_PRESENCE_REVIEW_V1.into());
            }
            if state.marks_presence {
                ours.features.push(FEATURE_PRESENCE_MARKS_V1.into());
            }
            if state.words_presence {
                ours.features.push(FEATURE_PRESENCE_WORDS_V1.into());
            }
            ours.quantum_safe_link = state.offers_safe_links;
            let announcement = HelloAnnouncement {
                machine_id: state.machine_id.clone(),
                hub_detached: false,
                ..HelloAnnouncement::default()
            };
            (ours, announcement, state.speaks.clone())
        };
        if let Some(versions) = speaks {
            // The library's own hello names its own versions, so this one is written by hand. The phone finds out by itself that
            // it has none of them.
            let hello = encode_hello(&ours, &announcement);
            let mut hello: Value = serde_json::from_slice(&hello).expect("it's JSON");
            hello["versions"] = versions.into();
            let hello = encode_frame(hello.to_string().as_bytes(), &[]).expect("it's short");
            let soon = Instant::now() + Duration::from_secs(5);
            let _ = send_standalone_frame_bounded(&mut stream, &mut noise, &hello, soon).await;
            let mut rest = Vec::new();
            let _ = stream.read_to_end(&mut rest).await;
            return;
        }
        let r = exchange_hello_announcing(&mut stream, &mut noise, &ours, &announcement).await;
        let Ok(negotiated) = r else {
            return;
        };
        let (driver, handle, events) = SessionDriver::new(stream, noise, negotiated.clone(), ours);
        tokio::spawn(driver.run());
        let (out, to_send) = unbounded_channel();
        tokio::spawn(send_all(handle, to_send));
        let session = {
            let mut state = lock(&self.state);
            let version = negotiated.peer_app_version.as_ref();
            state.app_version =
                version.map(|its| (its.version().to_owned(), its.build().to_owned()));
            let session = Session {
                out,
                cut,
                watches: HashMap::new(),
                is_over: false,
            };
            // The phone takes no list with a number that it has seen already, also not in a new session.
            state.generation += 1;
            session.send(state.list());
            state.sessions.push(session);
            state.sessions.len() - 1
        };
        self.log.push(Seen::Session(session));
        self.listen_to(session, &negotiated, events).await;
        {
            let mut state = lock(&self.state);
            state.sessions[session].is_over = true;
            let watches = std::mem::take(&mut state.sessions[session].watches);
            state.nobody_watches(session, watches.into_keys());
        }
        self.log.push(Seen::Over(session));
    }

    async fn listen_to(
        self: &Arc<Self>,
        session: usize,
        negotiated: &NegotiatedSession,
        mut events: tokio::sync::mpsc::Receiver<SessionEvent>,
    ) {
        while let Some(event) = events.recv().await {
            match event {
                SessionEvent::Frame(frame) => self.take(session, negotiated, frame),
                SessionEvent::AndroidSessionSignature { signature } => {
                    self.log.push(Seen::Proof(session, signature));
                }
                SessionEvent::Closed(reason) => {
                    if let CloseReason::PeerBye { code } = reason {
                        self.log.push(Seen::Goodbye(session, code));
                    }
                    return;
                }
                _ => {}
            }
        }
    }

    fn take(self: &Arc<Self>, session: usize, negotiated: &NegotiatedSession, its: FedFrame) {
        match its.header {
            FedHeader::Call {
                effect,
                module,
                mutating,
                framed,
                ..
            } => {
                let (body, bytes) = if framed {
                    let (head, bytes) = split(&its.body);
                    (head, Some(bytes))
                } else {
                    (its.body, None)
                };
                let document: Value = serde_json::from_slice(&body).unwrap_or_default();
                let number = self.calls.fetch_add(1, Ordering::Relaxed) as usize;
                let asked = Asked {
                    call: number,
                    session,
                    service: module,
                    operation: document["method"].as_str().unwrap_or_default().to_owned(),
                    body,
                    bytes,
                    changes: mutating == Some(true),
                };
                // Taken out while it's asked, because it may want to know something of the computer.
                let mut conduct = {
                    let mut state = lock(&self.state);
                    if asked.changes {
                        state.ledger.insert(effect.clone(), None);
                    }
                    state.calls.push((asked.clone(), effect));
                    state.conducts.remove(&asked.operation)
                };
                self.log.push(Seen::Call(asked.clone()));
                let reply = match &mut conduct {
                    Some(conduct) => conduct(&asked),
                    None => (self.asks_the_chats(&asked))
                        .or_else(|| self.asks_about_the_offer(&asked))
                        .unwrap_or_else(|| Reply::Body(br#"{"result":{}}"#.to_vec())),
                };
                let operation = asked.operation.clone();
                if let Some(conduct) = conduct {
                    let mut state = lock(&self.state);
                    state.conducts.entry(asked.operation).or_insert(conduct);
                }
                self.reply(number, reply);
                FakeComputer(self.clone()).goes_on_with_the_offer(&operation);
                self.chats_say_what_is_new();
            }
            FedHeader::CallCancel { effect } => {
                let call = {
                    let state = lock(&self.state);
                    let call = state.calls.iter().find(|(_, its)| *its == effect);
                    call.map(|(asked, _)| asked.call)
                };
                self.log.extend(call.map(Seen::CallGivenUp));
            }
            FedHeader::Subscribe { id, op, .. } => {
                {
                    let mut state = lock(&self.state);
                    // A real computer counts them over all sessions of a phone.
                    let open: usize = state.sessions.iter().map(|its| its.watches.len()).sum();
                    let refused = state.refused_watches.get(&op).copied();
                    let refused = refused.or((open >= MOST_WATCHES).then_some(NO_MORE_WATCHES));
                    let its = &mut state.sessions[session];
                    match refused {
                        Some("") => {}
                        Some(code) => its.send(frame(
                            &json!({"type": "subscription_refused", "id": id, "code": code}),
                            Vec::new(),
                        )),
                        None => {
                            its.watches.insert(id, op.clone());
                            its.send(frame(&json!({"type": "open", "id": id}), Vec::new()));
                        }
                    }
                }
                self.watches_a_chat(session, id, &op, &its.body);
                FakeComputer(self.clone()).watches_the_offers(session, id, &op);
                self.log.push(Seen::Watch(session, id, op, its.body));
            }
            FedHeader::Unsubscribe { id } => {
                {
                    let mut state = lock(&self.state);
                    let its = &mut state.sessions[session];
                    if its.watches.remove(&id).is_some() {
                        its.send(frame(
                            &json!({"type": "end", "id": id, "reason": "unsubscribed"}),
                            Vec::new(),
                        ));
                    }
                }
                self.leaves_a_chat(session, id);
                self.log.push(Seen::WatchGoodbye(session, id));
            }
            FedHeader::EffectStatus { effect } => {
                let state = lock(&self.state);
                let (item, body) = state.what_became_of(effect);
                let (its, epoch) = (&item.effect, epoch(state.ledger_epoch));
                let header_json = if item.running {
                    effect_status_running_header(&its.incarnation, its.seq, &epoch)
                } else {
                    let (status, k) = (item.status, item.k);
                    let is_omitted = item.body_omitted;
                    effect_status_result_header(
                        &its.incarnation,
                        its.seq,
                        &epoch,
                        status,
                        k,
                        is_omitted,
                        item.ledger_complete,
                    )
                };
                state.sessions[session].send(Out::Frame(OutboundFrame { header_json, body }));
            }
            FedHeader::EffectStatusList { query_id, effects } => {
                let state = lock(&self.state);
                let entries: Vec<_> = (effects.into_iter())
                    .map(|effect| state.what_became_of(effect))
                    .collect();
                state.sessions[session].send(Out::Frame(effect_status_list_result_frame(
                    query_id,
                    &epoch(state.ledger_epoch),
                    Some(&entries),
                    negotiated.peer_max_body_bytes,
                )));
            }
            _ => {}
        }
    }

    fn reply(&self, call: usize, reply: Reply) {
        let mut state = lock(&self.state);
        let Some((asked, effect)) =
            (state.calls.iter().find(|(asked, _)| asked.call == call)).cloned()
        else {
            return;
        };
        let (kind, body, is_lost, was_done) = match reply {
            Reply::Later => return,
            Reply::Body(body) => (CallFrameKind::Response, Some(body), false, true),
            Reply::DoneAndLost(body) => (CallFrameKind::Response, Some(body), true, true),
            Reply::Lost => (CallFrameKind::Response, None, true, false),
            Reply::LeftOut(true) => (CallFrameKind::Response, None, true, true),
            Reply::LeftOut(false) => (CallFrameKind::Error, None, true, true),
            Reply::Refused(code, detail) => {
                let mut body = json!({"code": code, "message": "no"});
                if !detail.is_null() {
                    body["detail"] = detail;
                }
                let is_its_own = !code.starts_with("fed_");
                let body = body.to_string().into_bytes();
                (CallFrameKind::Error, Some(body), false, is_its_own)
            }
        };
        if asked.changes {
            if was_done {
                state
                    .ledger
                    .insert(effect.clone(), Some((kind, body.clone())));
            } else {
                state.ledger.remove(&effect);
            }
        }
        let session = &state.sessions[asked.session];
        if is_lost {
            return session.send(Out::Break);
        }
        let header = call_frame_header(
            &effect.incarnation,
            effect.seq,
            kind.as_str(),
            false,
            true,
            false,
        );
        session.send(Out::Frame(OutboundFrame {
            header_json: header,
            body: body.unwrap_or_default(),
        }));
    }
}

impl State {
    /// What the record of changes says about one.
    fn what_became_of(&self, effect: EffectRef) -> (EffectStatusListItem, Vec<u8>) {
        let known = self.ledger.get(&effect);
        let (status, k, body) = match known {
            Some(Some((kind, body))) => (EffectStatusKind::Recorded, Some(*kind), body.clone()),
            _ => (EffectStatusKind::NotFound, None, Some(Vec::new())),
        };
        // It has no end of one that is still being done, and says so.
        let running = known == Some(&None);
        let body_omitted = body.is_none();
        let body = body.unwrap_or_default();
        let item = EffectStatusListItem {
            effect,
            status,
            ledger_complete: !running,
            running,
            k,
            body_omitted,
            body_deferred: false,
            body_len: body.len() as u64,
        };
        (item, body)
    }
}

/// A body with bytes behind it: the length of the JSON in four bytes, the highest first, the JSON, and the bytes.
fn split(body: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let (length, rest) = body.split_first_chunk().expect("it has a length");
    let (head, bytes) = rest.split_at(u32::from_be_bytes(*length) as usize);
    (head.to_vec(), bytes.to_vec())
}

impl<T: Clone> Log<T> {
    fn extend(&self, line: Option<T>) {
        if let Some(line) = line {
            self.push(line);
        }
    }
}

async fn send_all(handle: SessionHandle, mut to_send: UnboundedReceiver<Out>) {
    while let Some(out) = to_send.recv().await {
        let sent = match out {
            Out::Frame(frame) => handle.send(frame).await.is_ok(),
            Out::Goodbye(code) => handle.bye(code).await.is_ok(),
            Out::Restarting => handle.bye_restarting().await.is_ok(),
            Out::Break => {
                handle.fence();
                false
            }
        };
        if !sent {
            return;
        }
    }
}

fn hello(incarnation: u64, ledger_epoch: u64) -> HelloParams {
    HelloParams {
        max_body_bytes: fed_core::profile::DEFAULT_MAX_BODY_BYTES,
        max_in_flight: fed_core::profile::DEFAULT_MAX_IN_FLIGHT,
        max_subscriptions: fed_core::profile::DEFAULT_MAX_SUBSCRIPTIONS,
        keepalive_interval_ms: fed_core::profile::DEFAULT_KEEPALIVE_MS,
        incarnation: format!("00000000-0000-4000-8000-{incarnation:012}"),
        ledger_epoch: epoch(ledger_epoch),
        device_name: "studio".to_owned(),
        features: [
            FEATURE_MGMT_V1,
            FEATURE_EFFECTS_V1,
            FEATURE_EFFECTS_V2,
            FEATURE_SUBSCRIBE_V1,
            FEATURE_ECHO_V1,
            FEATURE_FRAMED_CALLS_V1,
        ]
        .map(str::to_owned)
        .to_vec(),
        connection_attempt_id: None,
        quantum_safe_link: false,
        app_version: None,
    }
}

fn epoch(number: u64) -> String {
    format!("epoch-{number}")
}
