//! The account's service on this machine: the list of devices, the relay, and the ways in which an account ends. Signing in and
//! joining are in `account`.

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cortexkit_fed_client::control::account_binding_for_pin;
use fed_core::identity::{CloudSigner as _, DeviceKeypair, PublicKey};
use fed_core::rdv::{
    AccountSigningKeyPin, ClientMessage, canonical_payload_digest, parse_client_message,
};
use futures_util::{SinkExt as _, StreamExt as _};
use phone_devices::Private;
use serde_json::{Value, json};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWriteExt as _, duplex};
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Handle;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::task::AbortHandle;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_util::sync::CancellationToken;

use super::account::{Accounts, Member, Said};
use super::computer::FakeComputer;
use super::deleting::Deletion;
use super::devices::{Approvals, STORES_NOTICES};
use super::leaving::Leaving;
use super::removing::Removing;
use super::routes::Routes;
use super::wire::Log;
use crate::computer::lock;

/// Any account. The service's numbers have this form.
pub const ACCOUNT: &str = "01JFAKEACCT000000000000000";
const TOKEN: &str = "01JFAKETKN0000000000000000";
/// A day far ahead in Unix milliseconds, for everything that must not run out.
pub(super) const FAR_AHEAD: &str = "9000000000000";

/// A device in the account's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// Its key.
    pub key: PublicKey,
    signing_key: Option<Private<String>>,
    /// What it's called.
    pub name: String,
    /// Its addresses in a home network.
    pub at_home: Vec<String>,
    /// Its public addresses.
    pub public: Vec<String>,
    /// Whether it's connected to the service itself.
    pub online: bool,
    /// It says that it can be reached over the relay. Real computers do.
    pub says_relay: bool,
    /// What it is.
    pub platform: &'static str,
    /// Whether this entry advertises that it serves phones.
    pub serves: bool,
    /// The signed enrollment, when the service knows it.
    pub enrollment: Option<String>,
}

impl Device {
    /// A device that is online and has no address.
    pub fn new(key: PublicKey, name: &str) -> Self {
        Self {
            key,
            signing_key: None,
            name: name.to_owned(),
            at_home: Vec::new(),
            public: Vec::new(),
            online: true,
            says_relay: false,
            platform: "linux",
            serves: true,
            enrollment: None,
        }
    }

    /// An enrolled device with both of the public keys checked by the approval SDK.
    pub fn enrolled(keys: &DeviceKeypair, name: &str, enrollment: &str) -> Self {
        let mut device = Self::new(keys.public(), name);
        device.signing_key = Some(Private(hex::encode(
            keys.public_key().expect("an in-memory key can be read"),
        )));
        device.enrollment = Some(enrollment.to_owned());
        device
    }

    pub(super) fn signing_hex(&self) -> String {
        self.signing_key
            .as_ref()
            .map(|key| key.0.clone())
            .unwrap_or_else(|| self.key.to_hex())
    }

    /// The same, and it says that it can be reached over the relay.
    pub fn on_relay(mut self) -> Self {
        self.says_relay = true;
        self
    }

    /// The same with this address in a home network.
    pub fn at(mut self, address: impl Into<String>) -> Self {
        self.at_home.push(address.into());
        self
    }

    /// The same with this public address.
    pub fn at_public(mut self, address: impl Into<String>) -> Self {
        self.public.push(address.into());
        self
    }

    /// The same, not connected to the service.
    pub fn offline(mut self) -> Self {
        self.online = false;
        self
    }

    fn row(&self) -> Value {
        let at_home = self.at_home.iter().map(|its| candidate("lan", its));
        let public = self.public.iter().map(|its| candidate("public", its));
        let relay = self.says_relay.then(|| {
            json!({
                "kind": "relay", "provenance": "self_reported",
                "generation": "1", "observed_at_ms": "1", "expires_at_ms": FAR_AHEAD,
            })
        });
        let capabilities = if self.serves {
            vec!["fed-serve"]
        } else {
            Vec::new()
        };
        let mut row = json!({
            "x25519_pubkey_hex": self.key.to_hex(),
            "ed25519_pubkey_hex": self.signing_hex(),
            "name": self.name, "platform": self.platform, "capabilities": capabilities,
            "candidates": at_home.chain(public).chain(relay).collect::<Vec<_>>(),
            "last_seen_ms": "1", "online": self.online, "reenrolled_after_tombstone": false,
        });
        if let Some(enrollment) = &self.enrollment {
            row["enrollment_id"] = json!(enrollment);
            row["supersession_generation"] = json!("0");
        }
        row
    }
}

fn candidate(kind: &str, address: &String) -> Value {
    json!({
        "kind": kind, "provenance": "self_reported", "addr": address,
        "generation": "1", "observed_at_ms": "1", "expires_at_ms": FAR_AHEAD,
    })
}

/// Something that has happened at the service. Connections are counted from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceSeen {
    /// A phone is connected and has proved who it is.
    Connected(usize),
    /// Its connection is over.
    Over(usize),
    /// It has asked for a way over the relay to this computer.
    WantsRelay(PublicKey),
    /// It has gone that way.
    OnRelay(PublicKey),
    /// It has confirmed the removal of this computer.
    KnowsRemoval(PublicKey),
    /// The device name in a successful update request.
    Renamed(String),
    /// It was turned away.
    TurnedAway,
    /// A phone has sent a request to this route, see [`FakeService::instead`].
    Asked(String),
    /// The receipt for this version of a notice has come.
    Receipt(String, u64),
    /// The same, and it was lost on its way, see [`FakeService::loses_receipts`].
    ReceiptLost(String, u64),
}

/// How the service turns a phone away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum No {
    Removed,
    Deleted,
}

/// The account's service, at `127.0.0.1` and a port that the system has chosen.
#[derive(Clone)]
pub struct FakeService(pub(super) Arc<Inside>);

pub(super) struct Inside {
    /// Signs the lists.
    pub keys: DeviceKeypair,
    pub proof_keys: super::signing_keys::ProofKeys,
    address: String,
    pub log: Log<ServiceSeen>,
    pub state: Mutex<State>,
    listener: Mutex<Option<AbortHandle>>,
    /// The account is being deleted. That ends the connections over the relay, too.
    is_deleted: CancellationToken,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) devices: Vec<Device>,
    control_device_features: Vec<Option<String>>,
    /// The phones that have joined. They are in the list, too.
    members: Vec<Member>,
    pub accounts: Accounts,
    pub approvals: Approvals,
    pub routes: Routes,
    pub leaving: Leaving,
    pub removing: Removing,
    pub deletion: Deletion,
    /// The computers that can be reached over the relay.
    on_relay: HashMap<PublicKey, FakeComputer>,
    /// The versions of the protocol. `None` for the only one that there is today.
    speaks: Option<Vec<&'static str>>,
    /// The open connections, each with the key of its phone.
    connections: Vec<(String, UnboundedSender<Out>)>,
    pub no: Option<No>,
    /// The code with which it refuses a new token.
    pub renews_not: Option<&'static str>,
    /// It takes no token any more, because they are too old.
    is_too_late: bool,
    gives_short: bool,
    /// Tokens that are asked for run out in 100 days.
    gives_older: bool,
    /// Those have run out now.
    has_run_out: bool,
    /// It gives a new token to whoever asks.
    pub renews: bool,
    /// It signs with this one instead of its own.
    pub other_keys: Option<Arc<DeviceKeypair>>,
    pipes: HashMap<String, PublicKey>,
    /// The addresses that real computers have told, each by its key.
    at_home: HashMap<String, Vec<String>>,
}

enum Out {
    /// A message to be signed. It gets its number on the way out.
    Signed(Value),
    /// One that isn't signed.
    Plain(Value),
    Close(u16, &'static str),
    /// The connection dies.
    Break,
}

impl FakeService {
    /// Starts it, with an empty list.
    pub fn start(runtime: &Handle) -> Self {
        Self::start_at(runtime, "127.0.0.1:0")
    }

    /// The same at this address, for a computer and a phone that are told it before.
    pub fn start_at(runtime: &Handle, at: &str) -> Self {
        let bind = || -> io::Result<_> {
            let listener = std::net::TcpListener::bind(at)?;
            listener.set_nonblocking(true)?;
            let address = listener.local_addr()?.to_string();
            let _runtime = runtime.enter();
            Ok((TcpListener::from_std(listener)?, address))
        };
        let (listener, address) = bind().expect("the system has a free port");
        let inside = Arc::new(Inside {
            keys: DeviceKeypair::generate().expect("the system has random numbers"),
            proof_keys: super::signing_keys::ProofKeys::new(),
            address,
            log: Log::new(),
            state: Mutex::default(),
            listener: Mutex::default(),
            is_deleted: CancellationToken::new(),
        });
        let its = inside.clone();
        let task = runtime.spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let _ = stream.set_nodelay(true);
                tokio::spawn(its.clone().serve(stream));
            }
        });
        *lock(&inside.listener) = Some(task.abort_handle());
        Self(inside)
    }

    /// Its address for a phone.
    pub fn url(&self) -> String {
        format!("http://{}", self.0.address)
    }

    /// The key with which it signs the lists, as a phone keeps it.
    pub fn pin(&self) -> AccountSigningKeyPin {
        pin(&self.0.keys)
    }

    /// The mark under which a phone keeps the account's list.
    pub fn binding(&self) -> String {
        account_binding_for_pin(ACCOUNT, &self.pin())
    }

    /// A token that signs in this phone.
    pub fn token(&self, phone: PublicKey) -> String {
        const DAY: u64 = 24 * 60 * 60 * 1_000;
        let state = lock(&self.0.state);
        // The library compares these with the clock of this machine.
        let until = if state.gives_short {
            (fed_core::time::now_ms() + DAY).to_string()
        } else if state.gives_older {
            (fed_core::time::now_ms() + 100 * DAY).to_string()
        } else {
            FAR_AHEAD.to_owned()
        };
        token(phone, &until)
    }

    /// A token with which this phone belongs to another account. Only the phone's store ever takes it.
    pub fn token_of_another_account(&self, phone: PublicKey) -> String {
        token_for("01JOTHERACCT00000000000000", phone, FAR_AHEAD)
    }

    /// This phone belongs to the account, without having joined it here.
    pub(super) fn has(&self, phone: &DeviceKeypair) {
        let signing_key = phone.public_key().expect("a key in memory works");
        lock(&self.0.state).takes(Member {
            key: phone.public().to_hex(),
            signing_key: hex::encode(signing_key),
            name: "a phone".to_owned(),
            platform: "android".to_owned(),
            serves: false,
        });
    }

    /// Everything that has happened so far.
    pub fn log(&self) -> Vec<ServiceSeen> {
        self.0.log.all()
    }

    /// The feature header from each control upgrade request, in order of arrival.
    pub fn control_device_features(&self) -> Vec<Option<String>> {
        lock(&self.0.state).control_device_features.clone()
    }

    /// Waits until the log is as it should be.
    pub async fn until(&self, is_so: impl Fn(&[ServiceSeen]) -> bool) {
        self.0.log.until(is_so).await;
    }

    /// These are all devices of the account from now on, beside the phones that have joined it. Every phone that is connected hears it.
    pub fn lists(&self, devices: &[Device]) {
        let mut state = lock(&self.0.state);
        state.devices = devices.to_vec();
        let list = state.list();
        state.send(|| Out::Signed(list.clone()));
    }

    /// One device has changed, and only that is said.
    pub fn changes(&self, device: Device) {
        let mut state = lock(&self.0.state);
        let before = (state.devices.iter()).position(|its| its.key == device.key);
        let change = match before {
            Some(index) if state.devices[index].online != device.online => {
                if device.online {
                    "online"
                } else {
                    "offline"
                }
            }
            Some(_) => "updated",
            None => "added",
        };
        let row = device.row();
        match before {
            Some(index) => state.devices[index] = device,
            None => state.devices.push(device),
        }
        let news = json!({"type": "registry_delta", "device": row, "change": change});
        state.send(|| Out::Signed(news.clone()));
    }

    /// The account removes a device for good.
    pub fn removes(&self, key: PublicKey) {
        let mut state = lock(&self.0.state);
        state.devices.retain(|device| device.key != key);
        let news = json!({
            "type": "tombstone", "x25519_pubkey_hex": key.to_hex(), "enrollment_id": "",
            "generation": "1", "issued_at_ms": "1",
        });
        state.send(|| Out::Signed(news.clone()));
    }

    /// This computer can be reached over the relay.
    pub fn relays_to(&self, computer: &FakeComputer) {
        (lock(&self.0.state).on_relay).insert(computer.key(), computer.clone());
    }

    /// All connections die.
    pub fn breaks(&self) {
        lock(&self.0.state).send(|| Out::Break);
    }

    /// From now on it opens a connection only for these versions of the protocol, for example `["rdv-v2"]`. All connections end. This
    /// app speaks `rdv-v1`.
    pub fn speaks(&self, versions: &[&'static str]) {
        lock(&self.0.state).speaks = Some(versions.to_vec());
        self.breaks();
    }

    /// It has removed the phone from the account.
    pub fn removes_the_phone(&self) {
        let mut state = lock(&self.0.state);
        state.no = Some(No::Removed);
        state.send(|| Out::Close(4001, "revoked"));
    }

    /// The account is being deleted.
    pub fn deletes_the_account(&self) {
        let mut state = lock(&self.0.state);
        state.no = Some(No::Deleted);
        self.0.is_deleted.cancel();
        state.send(|| Out::Close(4011, "account_deleted"));
    }

    /// Tokens that are asked for from now on are good for one more day, so a phone wants a new one at once.
    pub fn gives_short_tokens(&self) {
        lock(&self.0.state).gives_short = true;
    }

    /// Tokens that are asked for from now on are good for a while, so no phone wants a new one by itself, until
    /// [`old_tokens_run_out`](Self::old_tokens_run_out). Whoever asks for a new one gets it.
    pub fn gives_older_tokens(&self) {
        let mut state = lock(&self.0.state);
        (state.gives_older, state.renews) = (true, true);
    }

    /// The tokens of [`gives_older_tokens`](Self::gives_older_tokens) aren't taken any more, and the connections with them end.
    /// New ones are.
    pub fn old_tokens_run_out(&self) {
        let mut state = lock(&self.0.state);
        state.has_run_out = true;
        state.send(|| Out::Close(4003, "device_token_expired"));
    }

    /// It gives nobody a new token, for this reason of the protocol, or does so again.
    pub fn renews_no_token(&self, code: Option<&'static str>) {
        lock(&self.0.state).renews_not = code;
    }

    /// All tokens have run out: all connections end, and nobody gets a new one. Or they are good again.
    pub fn takes_no_token(&self, no: bool) {
        let mut state = lock(&self.0.state);
        state.is_too_late = no;
        if no {
            state.send(|| Out::Close(4003, "device_token_expired"));
        }
    }

    /// Somebody else pretends to be the service: from now on everything is signed with another key.
    pub fn signs_with_another_key(&self) {
        let keys = DeviceKeypair::generate().expect("the system has random numbers");
        lock(&self.0.state).other_keys = Some(Arc::new(keys));
        self.breaks();
    }
}

impl Drop for Inside {
    fn drop(&mut self) {
        if let Some(listener) = lock(&self.listener).take() {
            listener.abort();
        }
    }
}

pub(super) fn pin(keys: &DeviceKeypair) -> AccountSigningKeyPin {
    let public = keys.public_key().expect("a key in memory works");
    let public = hex::encode(public);
    AccountSigningKeyPin {
        key_id: format!("key-{}", &public[..8]),
        ed25519_pubkey_hex: public,
    }
}

/// A token for the open connection of this phone.
pub(super) fn token(phone: PublicKey, until: &str) -> String {
    token_for(ACCOUNT, phone, until)
}

fn token_for(account: &str, phone: PublicKey, until: &str) -> String {
    let claims = json!({
        "account_id": account, "x25519_pubkey_hex": phone.to_hex(),
        "token_id": TOKEN, "token_version": "1", "expires_at_ms": until,
    });
    format!("{}.seal", URL_SAFE_NO_PAD.encode(claims.to_string()))
}

/// What stands in a token.
fn claims_of(token: &str) -> Option<Value> {
    let (claims, _) = token.split_once('.')?;
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(claims).ok()?).ok()
}

/// The key of the phone that has this token.
pub(super) fn phone_of(token: &str) -> Option<String> {
    let claims = claims_of(token)?;
    claims["x25519_pubkey_hex"].as_str().map(str::to_owned)
}

impl State {
    pub fn list(&self) -> Value {
        let computers = self.devices.iter().map(Device::row);
        let phones = self.members.iter().map(|its| {
            let mut row = its.row();
            row["capabilities"] = self.approvals.capabilities(&its.key).into();
            // A real computer joins by itself. It serves, and phones look only for those that do.
            if its.serves {
                row["capabilities"] = json!(["fed-serve"]);
                let at_home = self.at_home.get(&its.key).into_iter().flatten();
                row["candidates"] = at_home.map(|its| candidate("lan", its)).collect();
            }
            row
        });
        let rows: Vec<Value> = computers.chain(phones).collect();
        json!({"type": "registry_snapshot", "devices": rows})
    }

    pub fn takes(&mut self, member: Member) {
        self.members.retain(|its| its.key != member.key);
        self.members.push(member);
    }

    /// Whether the account is being deleted.
    pub fn is_deleted(&self) -> bool {
        self.no == Some(No::Deleted)
    }

    /// Somebody else has taken the phone off the account.
    pub fn is_removed(&self) -> bool {
        self.no == Some(No::Removed)
    }

    /// The deletion of the account has begun. Whoever is connected is sent away.
    pub fn is_over(&mut self) {
        self.no = Some(No::Deleted);
        self.send(|| Out::Close(4011, "account_deleted"));
    }

    /// This phone doesn't belong to the account any more.
    pub fn is_rid_of(&mut self, phone: &str) {
        self.members.retain(|its| its.key != phone);
        self.connections.retain(|(its, connection)| {
            its != phone || connection.send(Out::Close(4001, "revoked")).is_ok()
        });
    }

    fn send(&mut self, out: impl Fn() -> Out) {
        self.connections.retain(|(_, its)| its.send(out()).is_ok());
    }

    /// Something signed for every phone.
    pub fn tell(&mut self, payload: &Value) {
        self.send(|| Out::Signed(payload.clone()));
    }

    /// The same, only for those that store the notices.
    pub fn tell_capable(&mut self, payload: &Value) {
        self.tell_those_who_know(STORES_NOTICES, payload);
    }

    /// The same, only for those that have announced this word.
    pub fn tell_those_who_know(&mut self, word: &str, payload: &Value) {
        let approvals = &self.approvals;
        self.connections.retain(|(phone, its)| {
            !approvals.knows(phone, word) || its.send(Out::Signed(payload.clone())).is_ok()
        });
    }

    /// The public key with which this phone signs, if it belongs to the account.
    pub fn signing_key(&self, phone: &str) -> Option<String> {
        let its = self.members.iter().find(|its| its.key == phone);
        its.map(|its| its.signing_key.clone())
    }

    /// The refusal of a token that isn't good.
    pub fn refuses(&self, token: &str) -> Option<Said> {
        // These two come with a text, and a token that was only replaced is refused in the same way.
        let with_text = |code: &str| json!({ "error": code, "message": code }).to_string();
        let is_older = |claims: &Value| claims["expires_at_ms"] != FAR_AHEAD;
        match (self.no, claims_of(token)) {
            (Some(No::Deleted), _) => Some(refusal(self.no)),
            (Some(No::Removed), _) => Some((401, with_text("revoked"))),
            (None, None) => Some((401, with_text("auth_failed"))),
            (None, Some(_)) if phone_of(token).is_some_and(|its| self.leaving.is_gone(&its)) => {
                Some((401, with_text("revoked")))
            }
            (None, Some(claims)) if self.is_too_late || self.has_run_out && is_older(&claims) => {
                Some((401, code("device_token_expired")))
            }
            (None, Some(_)) => None,
        }
    }
}

impl Inside {
    async fn serve(self: Arc<Self>, mut stream: TcpStream) {
        // Requests without a socket behind them come to the same address.
        const REQUEST: &[u8] = b"GET /v1/device";
        const ANOTHER: &[u8] = b"GET /v1/accoun";
        const KEY_LIST: &[u8] = b"GET /.well-kno";
        let mut beginning = [0; REQUEST.len()];
        if !matches!(stream.peek(&mut beginning).await, Ok(1..)) {
            return;
        }
        let has_a_body = ["POST", "PUT", "DELETE"]
            .iter()
            .any(|method| beginning.starts_with(method.as_bytes()));
        if has_a_body || beginning == REQUEST || beginning == ANOTHER || beginning == KEY_LIST {
            let _ = self.answer(&mut stream).await;
            return;
        }
        let (mut path, mut phone) = (String::new(), None);
        let refused = {
            let state = lock(&self.state);
            let others = (state.speaks.as_ref()).filter(|speaks| !speaks.contains(&"rdv-v1"));
            match state.no {
                None if others.is_some() => {
                    let said =
                        json!({"error": "unsupported_version", "supported_versions": others});
                    Some((426, said.to_string()))
                }
                None if state.is_too_late => Some((401, code("device_token_expired"))),
                None => None,
                no => Some(refusal(no)),
            }
        };
        #[allow(clippy::result_large_err)] // The library's own type.
        let look = |request: &Request, mut response: Response| {
            path = request.uri().path().to_owned();
            let token = request.headers().get("authorization");
            let token = token.and_then(|token| token.to_str().ok()?.strip_prefix("Bearer "));
            phone = token.and_then(phone_of);
            if path == "/v1/ws" {
                let features = request.headers().get("ck-device-features").map(|value| {
                    value
                        .to_str()
                        .expect("the phone's feature token is ASCII")
                        .to_owned()
                });
                lock(&self.state).control_device_features.push(features);
            }
            let run_out = || lock(&self.state).refuses(token?);
            if let (Some((status, body)), true) = (refused.or_else(run_out), path == "/v1/ws") {
                let mut refused = ErrorResponse::new(Some(body));
                *refused.status_mut() = StatusCode::from_u16(status).expect("it's a status");
                return Err(refused);
            }
            if path == "/v1/ws" {
                let rdv = "rdv-v1".parse().expect("it's a header");
                (response.headers_mut()).insert("sec-websocket-protocol", rdv);
            }
            Ok(response)
        };
        let Ok(socket) = tokio_tungstenite::accept_hdr_async(stream, look).await else {
            self.log.push(ServiceSeen::TurnedAway);
            return;
        };
        match path.strip_prefix("/v1/pipe/") {
            Some(pipe) => self.relay(socket, pipe).await,
            None => self.control(socket, phone.unwrap_or_default()).await,
        }
    }

    /// The connection over which a phone gets the list.
    async fn control(&self, mut socket: WebSocketStream<TcpStream>, phone: String) {
        if send(&mut socket, &challenge("hello_challenge"))
            .await
            .is_none()
        {
            return;
        }
        // The proof isn't looked at: the library's own tests do that.
        if !matches!(next(&mut socket).await, Some(ClientMessage::Hello(_))) {
            return;
        }
        let (out, mut to_send) = unbounded_channel();
        let number = {
            let mut state = lock(&self.state);
            let _ = out.send(Out::Signed(state.list()));
            let deletion = state.open_deletion_notice(&phone);
            for notice in state.open_notices(&phone).into_iter().chain(deletion) {
                let _ = out.send(Out::Signed(notice));
            }
            state.connections.push((phone.clone(), out.clone()));
            // The account may have ended for this phone during the handshake. Those who said so then haven't found this connection.
            let ended = match state.no {
                Some(No::Removed) => Some(Out::Close(4001, "revoked")),
                Some(No::Deleted) => Some(Out::Close(4011, "account_deleted")),
                None => None,
            };
            if let Some(ended) = ended {
                let _ = out.send(ended);
            }
            let connected = |line: &ServiceSeen| matches!(line, ServiceSeen::Connected(_));
            let number = self.log.all().iter().filter(|its| connected(its)).count();
            self.log.push(ServiceSeen::Connected(number));
            number
        };
        let mut sequence = 0_u64;
        loop {
            tokio::select! {
                message = socket.next() => match message {
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(message) = parse_client_message(text.as_bytes()) {
                            self.take(message, &phone, &out);
                        }
                    }
                    Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                    // Tungstenite answers a ping by itself with the next flush.
                    Some(Ok(_)) => {
                        let _ = socket.flush().await;
                    }
                },
                message = to_send.recv() => {
                    sequence += 1;
                    let message = match message {
                        Some(Out::Signed(payload)) => self.sign(payload, sequence),
                        Some(Out::Plain(mut message)) => {
                            message["server_seq"] = sequence.to_string().into();
                            message
                        }
                        Some(Out::Close(code, reason)) => {
                            let close = CloseFrame { code: code.into(), reason: reason.into() };
                            let _ = socket.close(Some(close)).await;
                            break;
                        }
                        Some(Out::Break) | None => break,
                    };
                    if send(&mut socket, &message).await.is_none() {
                        break;
                    }
                }
            }
        }
        self.log.push(ServiceSeen::Over(number));
    }

    fn sign(&self, payload: Value, sequence: u64) -> Value {
        let other = lock(&self.state).other_keys.clone();
        self.sign_with(other.as_deref().unwrap_or(&self.keys), payload, sequence)
    }

    pub(super) fn sign_with(
        &self,
        keys: &DeviceKeypair,
        mut payload: Value,
        sequence: u64,
    ) -> Value {
        payload["server_seq"] = sequence.to_string().into();
        let digest = canonical_payload_digest(&payload).expect("it can be written");
        let signature = keys.sign(&digest).expect("a key in memory works");
        json!({
            "type": "signed", "key_id": pin(keys).key_id, "payload": payload,
            "sig_hex": hex::encode(signature),
        })
    }

    fn take(&self, message: ClientMessage, from: &str, out: &UnboundedSender<Out>) {
        match message {
            // Where a real computer can be reached. Everybody in the account hears it.
            ClientMessage::CandidateUpdate(update) => {
                let mut state = lock(&self.state);
                let at_home = update.lan_candidates.into_iter().map(|its| its.addr);
                state.at_home.insert(from.to_owned(), at_home.collect());
                let news = state.list();
                state.tell(&news);
            }
            ClientMessage::RelayOpen(open) => {
                let Ok(peer) = PublicKey::from_hex(&open.to) else {
                    return;
                };
                self.log.push(ServiceSeen::WantsRelay(peer));
                let mut state = lock(&self.state);
                if !state.on_relay.contains_key(&peer) {
                    let _ = out.send(Out::Plain(json!({
                        "type": "refusal", "of_type": "relay_open", "of_seq": open.seq,
                        "code": "target_offline", "message": "it isn't there",
                    })));
                    return;
                }
                let pipe = format!("01J{:023}", state.pipes.len());
                state.pipes.insert(pipe.clone(), peer);
                let _ = out.send(Out::Plain(json!({
                    "type": "relay_grant", "of_seq": open.seq, "pipe_id": pipe,
                    "relay_url": format!("ws://{}/v1/pipe/{pipe}", self.address),
                    "pipe_token": URL_SAFE_NO_PAD.encode(b"a token"), "side": "a", "peer": peer.to_hex(),
                    "issued_at_ms": "1", "expires_at_ms": "60001",
                })));
            }
            ClientMessage::TombstoneAck(ack) => {
                if let Ok(key) = PublicKey::from_hex(&ack.x25519_pubkey_hex) {
                    self.log.push(ServiceSeen::KnowsRemoval(key));
                }
            }
            message => {
                let receipt = lock(&self.state).takes_receipt(&message);
                if let Some(receipt) = receipt {
                    self.log.push(receipt);
                }
            }
        }
    }

    /// One way over the relay: hands the bytes on to the computer and back.
    async fn relay(&self, mut socket: WebSocketStream<TcpStream>, pipe: &str) {
        let (peer, computer) = {
            let state = lock(&self.state);
            let peer = state.pipes.get(pipe).copied();
            let Some(peer) = peer else { return };
            let Some(computer) = state.on_relay.get(&peer).cloned() else {
                return;
            };
            (peer, computer)
        };
        if send(&mut socket, &challenge("relay_challenge"))
            .await
            .is_none()
            || !matches!(next(&mut socket).await, Some(ClientMessage::RelayHello(_)))
            || send(&mut socket, &json!({"type": "relay_ready"}))
                .await
                .is_none()
        {
            return;
        }
        self.log.push(ServiceSeen::OnRelay(peer));
        let (near, far) = duplex(1 << 16);
        computer.serve(far);
        let (mut from_computer, mut near) = tokio::io::split(near);
        // Each record of the handshake and the session goes in one message, with its length before it.
        let (records, mut to_phone) = tokio::sync::mpsc::channel(8);
        tokio::spawn(async move {
            while let Ok(record) = read_record(&mut from_computer).await {
                if records.send(record).await.is_err() {
                    return;
                }
            }
        });
        loop {
            tokio::select! {
                () = self.is_deleted.cancelled() => {
                    let close = CloseFrame { code: 4011.into(), reason: "account_deleted".into() };
                    let _ = socket.close(Some(close)).await;
                    return;
                }
                message = socket.next() => match message {
                    Some(Ok(Message::Binary(bytes))) => {
                        if near.write_all(&bytes).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                    Some(Ok(_)) => {}
                },
                record = to_phone.recv() => match record {
                    Some(record) => {
                        if socket.send(Message::binary(record)).await.is_err() {
                            break;
                        }
                    }
                    None => break,
                },
            }
        }
        let _ = socket.close(None).await;
    }
}

async fn read_record(stream: &mut (impl AsyncRead + Unpin)) -> io::Result<Vec<u8>> {
    let length = stream.read_u32_le().await?;
    let mut record = length.to_le_bytes().to_vec();
    record.resize(4 + length as usize, 0);
    stream.read_exact(&mut record[4..]).await?;
    Ok(record)
}

pub(super) fn refusal(no: Option<No>) -> (u16, String) {
    match no {
        Some(No::Deleted) => (403, code("account_deleted")),
        _ => (401, code("device_removed")),
    }
}

/// A refusal over HTTP.
fn code(code: &str) -> String {
    json!({ "error": code }).to_string()
}

/// The question with which each connection begins.
fn challenge(kind: &str) -> Value {
    let keys = DeviceKeypair::generate().expect("the system has random numbers");
    json!({
        "type": kind, "challenge_id": "01JFAKECHA0000000000000000", "nonce": URL_SAFE_NO_PAD.encode([7; 32]),
        "server_eph_x25519_pubkey": keys.public().to_hex(), "expires_at_ms": FAR_AHEAD,
    })
}

async fn send(socket: &mut WebSocketStream<TcpStream>, message: &Value) -> Option<()> {
    let text = Message::text(message.to_string());
    socket.send(text).await.ok()
}

async fn next(socket: &mut WebSocketStream<TcpStream>) -> Option<ClientMessage> {
    loop {
        match socket.next().await?.ok()? {
            Message::Text(text) => return parse_client_message(text.as_bytes()).ok(),
            Message::Close(_) => return None,
            _ => {}
        }
    }
}
