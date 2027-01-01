//! Alerts: the keys on both sides, Google's address at the account's service, and the alerts on the screen that are over.
//!
//! The computers here really seal, and the phone really opens it with what the core has put into `alerts.db`. So
//! [`World::check_alerts`] says what counts: whether an alert that is sent now can be read.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::sync::Arc;

use cortexkit_fed_client::enrollment::PushSealProvider as _;
use cortexkit_push_seal::{PresharedSecret, seal_auth, seal_auth_psk, sender_key_id};
use phone_core::phone_alerts::{Action, AlertText, Alerts, Fixed, Message, Now, OpenKey, Ticket};
use phone_core::phone_approval::State;
use phone_core::phone_changes::Answer;
use phone_core::phone_devices::Private;
use phone_core::phone_feature::Offers;
use phone_core::{
    AlertsAre, AlertsNote, Announced, Answer as PhoneAnswer, Ask, Call, Kind, Millis, NotTaken,
    Note, OnLeaving, OnMessage, Order, PushAddress, Refusal, Report, RouteEnd, Said, SessionId,
    Signal, View, Zeroizing,
};
use phone_devices::Event;
use serde_json::{Value, json};

use crate::asked::refused;
use crate::changing::Manner;
use crate::chats::talking;
use crate::computer::{Service, bytes, params};
use crate::guards::Sort;
use crate::screens::turned;
use crate::support::{DAY, Folder, HOUR, MINUTE, SECOND, cases};
use crate::truth::{At, Card, box_of, key_of};
use crate::world::{Conduct, Happening, World, at_rest, member_of};

const APP: &str = "1.0";
const ADDRESS: &str = "an-installation_01";

/// A key with which a computer signs its alerts. These two are from the samples of the computers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signer {
    private: [u8; 32],
    public: &'static str,
}

const SIGNERS: [Signer; 2] = [
    Signer {
        private: [0x11; 32],
        public: "7b4e909bbe7ffe44c465a220037d608ee35897d31ef972f07f74892cb0f73f13",
    },
    Signer {
        private: [0x33; 32],
        public: "7b0d47d93427f8311160781c7c733fd89f88970aef490d8aa0ee19a4cb8a1b14",
    },
];

impl Signer {
    fn id(&self) -> String {
        let id = sender_key_id(&from_hex(self.public));
        id.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

fn from_hex(text: &str) -> Vec<u8> {
    let byte = |at| u8::from_str_radix(&text[at..at + 2], 16).expect("two digits");
    (0..text.len()).step_by(2).map(byte).collect()
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for three in bytes.chunks(3) {
        let byte = |at: usize| u32::from(*three.get(at).unwrap_or(&0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for at in 0..4 {
            let letter = LETTERS[(bits >> (18 - 6 * at)) as usize & 63] as char;
            text.push(if at <= three.len() { letter } else { '=' });
        }
    }
    text
}

/// Without the filling at the end, as a vault writes it.
fn base64url(bytes: &[u8]) -> String {
    let text = base64(bytes).replace('+', "-").replace('/', "_");
    text.trim_end_matches('=').to_owned()
}

/// What a computer calls a secret.
fn id_of(secret: &Secret) -> String {
    let id = PresharedSecret::from_bytes(secret).id();
    id.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// What an alert is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum About {
    Question(String),
    Card(String),
    /// A post in a room.
    Post(String, u64),
    Account,
    /// Messages of the person that have stopped. The app itself has made it.
    Stopped,
}

/// A notification on the screen.
#[derive(Clone, Debug)]
pub struct OnScreen {
    pub ticket: Option<Ticket>,
    /// The computer that has sent it.
    at: Option<At>,
    /// `None` when the phone couldn't open it, or it wasn't sent by one of these tests.
    about: Option<About>,
    /// At some moment since it arrived, the thing didn't wait anywhere.
    was_over: bool,
}

impl OnScreen {
    /// One that the app itself has made.
    pub fn of_the_app(ticket: Option<Ticket>) -> Self {
        Self {
            ticket,
            at: None,
            about: Some(About::Stopped),
            was_over: false,
        }
    }
}

pub type Secret = [u8; 32];

/// What the vault of a computer has for this phone, and how it behaves.
#[derive(Clone, Debug)]
pub struct Vault {
    /// The next sessions are safe from quantum computers.
    is_safe: bool,
    /// The secret for the key with this id.
    secrets: BTreeMap<String, Secret>,
    /// It's offered so long after the beginning of a session.
    starts_after: Millis,
    answers: Vaults,
}

/// What comes of the question for the secrets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Vaults {
    /// They come after this time.
    After(Millis),
    /// The driver gives up when its patience is over.
    Never,
    Refuse,
    /// An answer that can't be read, with the secrets in it.
    Garble,
    /// The session ends just before the answer is there.
    Break,
}

/// What this world has for alerts beside the core.
pub struct Alerting {
    vaults: BTreeMap<At, Vault>,
    /// The sessions that are safe from quantum computers. In no other one a vault may be asked.
    safe: BTreeSet<SessionId>,
    /// How often each vault was asked.
    asked: BTreeMap<At, u32>,
    /// Every secret that a vault has ever had, with the id of its key.
    all_secrets: Vec<(At, String, Secret)>,
    /// The secrets that each computer has taken an id of, by the ids of their keys. An older version doesn't look at them.
    secret_notes: BTreeMap<At, BTreeMap<String, Secret>>,
    last_secret: u8,
    folder: Folder,
    /// The one of this process.
    pub alerts: Arc<Alerts>,
    /// What Kotlin says at each start and at each return.
    pub says: Option<AlertsAre>,
    /// The keys that each computer names, the current one first.
    keys: BTreeMap<At, Vec<Signer>>,
    /// The ids that each computer has heard from the phone.
    heard: BTreeMap<At, Vec<String>>,
    /// The computers whose version doesn't know what the phone's own key is, or the other way round for those that did before. Of all
    /// others the first one takes it, the second doesn't, and so on.
    others: BTreeSet<At>,
    /// The key of the phone that each computer has taken. An older version doesn't look at it and doesn't lose it either.
    noted: BTreeMap<At, String>,
    /// Until when each paired computer could have sealed with each key of the phone, and with which secret.
    sealed: BTreeMap<(At, String, Option<Secret>), Millis>,
    /// How often each of them was told.
    pub acknowledged: BTreeMap<At, u32>,
    /// A computer changes its key after each of so many readings.
    changes_keys: u32,
    /// A computer names a key under a wrong id.
    names_a_wrong_id: bool,
    /// What the account's service has.
    pub route: Option<String>,
    /// Everything that it was told, in its order.
    pub told: Vec<Option<String>>,
    is_routing: bool,
    /// What it says to the next ones, instead of taking them.
    pub route_ends: VecDeque<RouteEnd>,
    last_alert: u64,
    /// The texts of all alerts that the app itself has made and shown.
    own: Vec<AlertText>,
    /// How far the person has read each room on this phone, whether or not the core has made something of it.
    read: BTreeMap<String, u64>,
}

impl Default for Alerting {
    fn default() -> Self {
        let folder = Folder::new();
        Self {
            vaults: BTreeMap::new(),
            safe: BTreeSet::new(),
            asked: BTreeMap::new(),
            all_secrets: Vec::new(),
            secret_notes: BTreeMap::new(),
            last_secret: 0,
            alerts: Arc::new(Alerts::new(folder.path(), APP)),
            folder,
            says: None,
            keys: BTreeMap::new(),
            heard: BTreeMap::new(),
            others: BTreeSet::new(),
            noted: BTreeMap::new(),
            sealed: BTreeMap::new(),
            acknowledged: BTreeMap::new(),
            changes_keys: 0,
            names_a_wrong_id: false,
            route: None,
            told: Vec::new(),
            is_routing: false,
            route_ends: VecDeque::new(),
            last_alert: 0,
            own: Vec::new(),
            read: BTreeMap::new(),
        }
    }
}

impl Alerting {
    fn keys_of(&mut self, at: At) -> &mut Vec<Signer> {
        let first = SIGNERS[at % SIGNERS.len()];
        self.keys.entry(at).or_insert_with(|| vec![first])
    }

    fn takes_a_key(&self, at: At) -> bool {
        at.is_multiple_of(2) != self.others.contains(&at)
    }

    pub fn reads(&mut self, room: &str, through: u64) {
        let read = self.read.entry(room.to_owned()).or_default();
        *read = through.max(*read);
    }

    /// The process has ended, and nobody has the file open any more.
    pub fn process_ends(&mut self) {
        self.is_routing = false;
        self.alerts = Arc::new(Alerts::new(self.folder.path(), APP));
    }
}

impl World {
    /// Kotlin says how alerts stand, now and from now on.
    pub fn alerts_are(&mut self, says: AlertsAre) {
        self.alerting.says = Some(says);
        self.says_how_alerts_are();
    }

    pub fn says_how_alerts_are(&mut self) {
        if let Some(says) = self.alerting.says.clone() {
            self.signal(Signal::Alerts(says));
        }
    }

    pub fn may_alert(&mut self) {
        self.alerts_are(address(ADDRESS));
    }

    pub fn tags_on_screen(&self) -> Vec<String> {
        self.screens.on_screen.keys().cloned().collect()
    }

    // The computers

    /// The computer's services change their key. The old one is still good.
    pub fn changes_its_key(&mut self, at: At) {
        let keys = self.alerting.keys_of(at);
        let old = keys[0];
        let new = SIGNERS.into_iter().find(|key| *key != old);
        *keys = vec![new.expect("there are two"), old];
    }

    /// The same, and the old one is gone.
    pub fn has_lost_its_old_key(&mut self, at: At) {
        self.alerting.keys_of(at).truncate(1);
    }

    /// The computer comes back from a backup and has forgotten what the phone has told it.
    pub fn is_restored(&mut self, at: At) {
        self.alerting.heard.remove(&at);
        self.alerting.noted.remove(&at);
        self.alerting.secret_notes.remove(&at);
        self.break_session(at, 0);
    }

    /// Another version of its services starts there.
    fn has_another_version(&mut self, at: At) {
        if !self.alerting.others.insert(at) {
            self.alerting.others.remove(&at);
        }
        self.break_session(at, 0);
    }

    pub fn names_its_keys(&mut self, at: At) -> Vec<u8> {
        let is_wrong = self.alerting.names_a_wrong_id;
        let key = |(place, key): (usize, &Signer)| {
            let state = if place == 0 { "current" } else { "retiring" };
            let id = if is_wrong { "00".repeat(8) } else { key.id() };
            json!({"keyId": id, "publicKey": key.public, "state": state})
        };
        let keys: Vec<Value> = self
            .alerting
            .keys_of(at)
            .iter()
            .enumerate()
            .map(key)
            .collect();
        if self.alerting.changes_keys > 0 {
            self.alerting.changes_keys -= 1;
            self.changes_its_key(at);
            self.has_lost_its_old_key(at);
        }
        if !self.alerting.takes_a_key(at) {
            return bytes(&json!({"result": {"keys": keys}}));
        }
        // This app doesn't know the last one and has to ignore it.
        let members = ["sealKey", "secretIds", "color"];
        bytes(&json!({"result": {"ack_members": members, "keys": keys}}))
    }

    // The vault

    /// The vault of this computer has another secret for each of its keys.
    fn makes_a_secret(&mut self, at: At) {
        let ids: Vec<String> = self.alerting.keys_of(at).iter().map(Signer::id).collect();
        for id in ids {
            self.alerting.last_secret += 1;
            // Marked, so that it's found wherever it lies.
            let number = self.alerting.last_secret;
            let secret: Secret =
                std::array::from_fn(|place| (place as u8 ^ 0xA5).wrapping_add(number));
            self.has_the_secret(at, &id, secret);
        }
    }

    fn has_the_secret(&mut self, at: At, key: &str, secret: Secret) {
        self.alerting.all_secrets.push((at, key.to_owned(), secret));
        let vault = self.alerting.vaults.get_mut(&at).expect("it has a vault");
        vault.secrets.insert(key.to_owned(), secret);
    }

    /// This computer has a vault that serves the phone, in sessions that are safe from quantum computers.
    fn has_a_vault(&mut self, at: At) {
        let vault = Vault {
            is_safe: true,
            secrets: BTreeMap::new(),
            starts_after: 0,
            answers: Vaults::After(0),
        };
        self.alerting.vaults.insert(at, vault);
        self.makes_a_secret(at);
    }

    fn vault(&mut self, at: At) -> &mut Vault {
        self.alerting.vaults.get_mut(&at).expect("it has a vault")
    }

    pub fn says_what_the_vault_offers(&mut self, at: At, session: SessionId) {
        let Some(vault) = self.alerting.vaults.get(&at).cloned() else {
            return;
        };
        if vault.is_safe {
            self.alerting.safe.insert(session);
        }
        let says = |is_there: bool| {
            let known = is_there.then_some(("claustrum", "push.secrets_read"));
            let announced = Announced {
                offers: Offers::new(known, is_there),
                is_quantum_safe: vault.is_safe,
                ..Announced::default()
            };
            Report::Offers(session, announced)
        };
        self.report(says(vault.starts_after == 0));
        if vault.starts_after > 0 {
            self.send_after(vault.starts_after, session, says(true));
        }
    }

    /// The core asks for the secrets. The answer has to be wiped by whoever gets it, so nothing here notes it.
    pub fn asks_the_vault(&mut self, session: SessionId, call: &Call, patience: Millis) {
        assert_eq!(
            (call.service, call.operation),
            ("claustrum", "push.secrets_read")
        );
        assert_eq!(call.params, "{}");
        assert!(self.alerting.safe.contains(&session), "somebody records it");
        let Some(at) = self.known_session(session) else {
            return;
        };
        *self.alerting.asked.entry(at).or_default() += 1;
        let vault = self.vault(at).clone();
        let secrets = vault.secrets.iter();
        let secrets: Vec<Value> = secrets
            .map(|(key, secret)| json!({"key_id": key, "psk": base64url(secret)}))
            .collect();
        let answer = match vault.answers {
            Vaults::Refuse => {
                json!({"result": {"error": {"code": "store_error", "class": "transient"}}})
            }
            Vaults::Garble => json!({"result": {"secrets": [secrets]}}),
            _ => json!({"result": {"secrets": secrets}}),
        };
        let answer = Report::Secrets(session, Some(Private(Zeroizing::new(bytes(&answer)))));
        match vault.answers {
            Vaults::After(span) => self.send_after(span, session, answer),
            Vaults::Refuse | Vaults::Garble => self.send_after(0, session, answer),
            Vaults::Never => self.send_after(patience, session, Report::Secrets(session, None)),
            Vaults::Break => {
                self.break_session(at, 0);
                // It crosses the end of the session, and the core gets it all the same.
                let late = self.now() + self.delay;
                self.put(late, Happening::AtPhoneAnyway(answer));
            }
        }
    }

    pub fn hears_an_acknowledgement(&mut self, at: At, call: &Call) -> Answer {
        let mut params = params(call, &["keyIds", "sealKey", "secretIds"]);
        let secrets = params.remove("secretIds");
        assert!(
            secrets.is_none() || self.alerting.takes_a_key(at),
            "{call:?}"
        );
        let secrets: BTreeMap<String, String> = secrets.map_or_else(BTreeMap::new, |secrets| {
            serde_json::from_value(secrets).expect("ids for ids")
        });
        // An id is only known to whoever has its secret.
        let secrets = secrets.into_iter().map(|(key, id)| {
            let mut all = self.alerting.all_secrets.iter().rev();
            let its = all.find(|(its, of, secret)| *its == at && *of == key && id_of(secret) == id);
            let (.., secret) = its.expect("the computer has never had such a secret");
            (key, *secret)
        });
        let secrets: BTreeMap<String, Secret> = secrets.collect();
        let ids = params.remove("keyIds").expect("the ids");
        let named = params.remove("sealKey");
        let named = named.map(|key| key.as_str().expect("a text").to_owned());
        assert_eq!(named.is_some(), self.alerting.takes_a_key(at), "{call:?}");
        let ids: Vec<String> = serde_json::from_value(ids).expect("a list of texts");
        assert!(!ids.is_empty(), "the computer refuses that");
        if let Some(named) = &named
            && self.has_driver()
            && self.is_paired(at)
        {
            assert!(
                self.can_open(at, &ids, named, None),
                "nobody can open what is sealed with it"
            );
            for (key, secret) in &secrets {
                assert!(ids.contains(key), "the computer refuses that");
                assert!(
                    self.can_open(at, std::slice::from_ref(key), named, Some(*secret)),
                    "nobody can open what is sealed with this secret"
                );
            }
        }
        *self.alerting.acknowledged.entry(at).or_default() += 1;
        let served: Vec<String> = self.alerting.keys_of(at).iter().map(Signer::id).collect();
        if ids.iter().any(|id| !served.contains(id)) {
            return refused("unknown_sender_key");
        }
        let seal_with = served.into_iter().find(|id| ids.contains(id));
        self.notes_who_seals();
        self.alerting.heard.insert(at, ids);
        if let Some(named) = named {
            self.alerting.noted.insert(at, named);
            self.alerting.secret_notes.insert(at, secrets);
        }
        Said::Body(bytes(&json!({"result": {"sealWith": seal_with}})))
    }

    // The account's service

    pub fn routes(&mut self, address: Option<PushAddress>) {
        assert!(!self.alerting.is_routing, "two at a time");
        assert!(self.membership.signed_in, "nobody has joined");
        self.alerting.is_routing = true;
        let address = address.map(|address| address.0);
        self.alerting.told.push(address.clone());
        let end = if self.has_network() {
            self.alerting
                .route_ends
                .pop_front()
                .unwrap_or(RouteEnd::Done)
        } else {
            RouteEnd::NoAnswer
        };
        if end == RouteEnd::Done {
            self.alerting.route = address;
        }
        let at = self.now() + 2 * self.delay;
        self.put(at, Happening::AtPhoneAnyway(Report::Routed(end)));
    }

    pub fn is_routed(&mut self) {
        self.alerting.is_routing = false;
    }

    // What arrives

    fn opens(&self, message: &Message) -> phone_core::phone_alerts::Answer {
        let alerts = &self.alerting.alerts;
        let key = alerts.key().expect("it can be read");
        let key = key.map(|key| OpenKey::from_unwrapped(turned(&key)).expect("a key"));
        let time = self.clock.time();
        let now = Now {
            steady: time.steady,
            real: time.real,
        };
        let in_front = self.card_in_front();
        let on_screen = self.tags_on_screen();
        alerts.alert_beside(message, key.as_ref(), &on_screen, in_front.as_ref(), now)
    }

    /// The key of the phone that the account's service has.
    fn key_at_the_service(&self) -> String {
        let phone = self.net.library().expect("there is a driver");
        let phone = phone.alert_key_names().expect("they can be read");
        phone.into_iter().next().expect("the phone has joined")
    }

    /// The key of the phone with which this computer seals: the one that it was told, or else that of the service.
    fn seals_to(&self, at: At) -> String {
        let noted = self.alerting.noted.get(&at);
        let noted = noted.filter(|_| self.alerting.takes_a_key(at));
        noted.cloned().unwrap_or_else(|| self.key_at_the_service())
    }

    /// The secret with which this computer seals as well, when it signs with the key with this id.
    fn seals_with(&self, at: At, key: &str) -> Option<Secret> {
        let noted = self.alerting.secret_notes.get(&at);
        let noted = noted.filter(|_| self.alerting.takes_a_key(at));
        noted.and_then(|noted| noted.get(key).copied())
    }

    /// Every computer that has heard of the phone could seal something right now.
    fn notes_who_seals(&mut self) {
        if !self.has_driver() {
            return;
        }
        let now = self.now();
        for at in 0..self.computers.len() {
            if self.is_paired(at) && self.alerting.heard.contains_key(&at) {
                let key = self.seals_to(at);
                let secret = self.seals_with(at, &self.alerting.heard[&at][0]);
                self.alerting.sealed.insert((at, key, secret), now);
            }
        }
    }

    /// Whether an alert that this computer seals with this key of the phone, and signs with one of its own that have these ids, shows
    /// its text.
    fn can_open(&mut self, at: At, ids: &[String], phone: &str, secret: Option<Secret>) -> bool {
        let mut keys = SIGNERS.into_iter();
        let key = keys
            .find(|key| ids.contains(&key.id()))
            .expect("one of its keys");
        self.alerting.last_alert += 1;
        let about = About::Question(format!("test-{}", self.alerting.last_alert));
        let message = self.sealed_for(phone, secret, at, key, &about);
        // It's only looked at, so there's no receipt and nothing on the screen.
        match self.opens(&message).action {
            Action::Show(show) => show.not_opened.is_none(),
            other => panic!("computer {at}: {other:?}"),
        }
    }

    /// The same with what the computer has heard from the phone.
    fn opens_what_comes(&mut self, at: At, phone: &str, secret: Option<Secret>) -> bool {
        let ids = self.alerting.heard[&at].clone();
        self.can_open(at, &ids, phone, secret)
    }

    /// The phone has joined its account anew, and the service has another key of it.
    fn replaces_its_key(&mut self) {
        self.notes_who_seals();
        let old = self.key_at_the_service();
        let library = self.net.library().expect("there is a driver");
        let new = library.stage().expect("it can be written").to_hex();
        library.activate(&new).expect("it's there");
        // As the library does it, which knows nothing of computers that are away.
        library.prune(&new, Some(&old), &[]).expect("it's there");
    }

    /// The computer seals it for this phone with this key, and Google brings it.
    fn sealed_by(&mut self, at: At, key: Signer, about: &About) -> Message {
        let phone = self.seals_to(at);
        let secret = self.seals_with(at, &key.id());
        self.sealed_for(&phone, secret, at, key, about)
    }

    fn sealed_for(
        &mut self,
        phone: &str,
        secret: Option<Secret>,
        at: At,
        key: Signer,
        about: &About,
    ) -> Message {
        let real = self.real();
        let post_id;
        let (id, text) = match about {
            About::Question(id) => (
                id,
                json!({"kind": "delivery", "askId": id, "eventAtMs": real, "machineId": box_of(at),
                       "question": "Which?"}),
            ),
            About::Card(id) => (
                id,
                json!({"kind": "elicitation", "elicitationId": id, "eventAtMs": real,
                       "machineId": box_of(at)}),
            ),
            About::Post(room, seq) => {
                post_id = format!("{room}:{seq}");
                let text = json!({"kind": "room_mention", "roomId": room, "postSeq": seq, "eventAtMs": real,
                                  "machineId": box_of(at), "excerpt": "Look."});
                (&post_id, text)
            }
            About::Account | About::Stopped => unreachable!("it comes from no computer"),
        };
        let phone = from_hex(phone);
        let public = from_hex(key.public);
        let text = text.to_string();
        let sealed = match secret {
            Some(secret) => {
                let secret = PresharedSecret::from_bytes(&secret);
                seal_auth_psk(&key.private, &public, &phone, &secret, text.as_bytes())
            }
            None => seal_auth(&key.private, &public, &phone, text.as_bytes()),
        };
        let sealed = base64(&sealed.expect("it can be sealed"));
        Message::new([
            ("v", "1"),
            ("kind", "delivery"),
            ("level", "active"),
            ("id", id.as_str()),
            ("cks", sealed.as_str()),
        ])
    }

    fn shows(&mut self, message: &Message, at: Option<At>, about: About) -> Option<String> {
        let answer = self.opens(message);
        self.alerting
            .alerts
            .done(answer.receipt)
            .expect("it can be written");
        let Action::Show(show) = answer.action else {
            return None;
        };
        let new = OnScreen {
            ticket: show.ticket,
            at,
            about: show.not_opened.is_none().then_some(about),
            was_over: false,
        };
        self.screens.on_screen.insert(show.tag.clone(), new);
        self.notes_what_is_over();
        Some(show.tag)
    }

    /// An alert of a computer arrives, sealed with what that one would take. Returns its tag.
    pub fn alert(&mut self, at: At, about: About) -> Option<String> {
        // Without an acknowledgement it seals nothing for this phone.
        let heard = self.alerting.heard.get(&at)?.clone();
        let keys = self.alerting.keys_of(at).clone();
        let key = keys.into_iter().find(|key| heard.contains(&key.id()))?;
        let message = self.sealed_by(at, key, &about);
        self.shows(&message, Some(at), about)
    }

    fn account_alert(&mut self, id: &str) -> Option<String> {
        let message = Message::new([
            ("v", "1"),
            ("kind", "delivery"),
            ("id", id),
            ("server_notice", "device_approval"),
        ]);
        let tag = self.shows(&message, None, About::Account);
        self.signal(Signal::AccountAlert);
        tag
    }

    /// The app has shown them.
    pub fn remembers_own_alerts(&mut self) {
        for (show, receipt) in std::mem::take(&mut self.screens.own_alerts) {
            self.alerting.own.push(show.text);
            let done = self.alerting.alerts.done_with(receipt);
            done.expect("it can be written");
        }
    }

    /// Something of the truth waits on a paired computer or doesn't.
    fn waits(&self, on_screen: &OnScreen) -> bool {
        match (&on_screen.about, on_screen.at) {
            // Where nobody is paired, nobody can answer it from here, and the bell doesn't have it either.
            (Some(About::Question(id)), _) => (self.truth.fonsos.values())
                .any(|fonso| self.is_paired(fonso.at) && fonso.questions.contains_key(id)),
            (Some(About::Card(id)), Some(at)) => {
                let card = self.truth.cards.get(&(at, id.clone()));
                card.is_some_and(|card| card.ends_at.is_none_or(|end| end > self.real()))
            }
            (Some(About::Post(room, seq)), _) => {
                // The computer also reports a read position after the person posts, even without an explicit read from the room page.
                self.alerting
                    .read
                    .get(room)
                    .is_none_or(|through| through < seq)
                    && self
                        .truth
                        .read
                        .get(room)
                        .is_none_or(|through| through < seq)
            }
            _ => true,
        }
    }

    /// The truth has changed, or time has gone by.
    pub fn notes_what_is_over(&mut self) {
        let shown = self.screens.on_screen.iter();
        let over: Vec<String> = shown
            .filter(|(_, its)| !self.waits(its))
            .map(|(tag, _)| tag.clone())
            .collect();
        for tag in over {
            if let Some(its) = self.screens.on_screen.get_mut(&tag) {
                its.was_over = true;
            }
        }
    }

    /// The pairing with this computer has just ended. The core may take away the alerts that it has on the screen now, at any time from here
    /// on, also when the same computer is paired once more. Alerts that are shown under the next pairing aren't touched by this, and have
    /// to stay as long as they wait.
    pub fn alerts_lose_their_pairing(&mut self, at: At) {
        for its in self.screens.on_screen.values_mut() {
            its.was_over |= its.at == Some(at);
        }
    }

    /// The core has said that these are over. None of them may have waited all the time.
    pub fn takes_away(&mut self) {
        self.notes_what_is_over();
        for (tag, its) in std::mem::take(&mut self.screens.taken_away) {
            let is_paired = its.at.is_none_or(|at| self.is_paired(at));
            // An unpairing takes everything of that computer, and when it's paired again soon, that is no news here.
            let was_unpaired = !is_paired || self.alerting.was_unpaired(&its);
            let is_of_the_account = matches!(its.about, Some(About::Account | About::Stopped));
            let is_in_front = self.card_in_front().is_some_and(|card| {
                its.about == Some(About::Card(card.id.to_string()))
                    && its
                        .at
                        .is_some_and(|at| key_of(at) == card.computer.as_str())
            });
            // Nobody can know of a move that no computer tells.
            let hides_moves = self.hides_moves();
            assert!(
                hides_moves || its.was_over || was_unpaired || is_of_the_account || is_in_front,
                "{tag} was taken away, and it still waits: {its:?}"
            );
        }
    }

    // What has to be so

    /// Everything that has to be true before an alert can come: section 1 of the way of an alert, for each computer.
    pub fn check_alerts(&mut self) {
        match self.alerting.says.clone() {
            Some(AlertsAre::Address(address)) if self.membership.signed_in => {
                assert_eq!(self.alerting.route, Some(address.0), "the address");
            }
            Some(AlertsAre::NotAllowed) => return assert_eq!(self.alerting.route, None),
            _ => return,
        }
        let library = self.net.library().expect("there is a driver");
        let names = library.alert_key_names().expect("they can be read");
        let alerts = self.alerting.alerts.clone();
        assert_eq!(alerts.has_phone_keys(&names), Ok(true), "the phone's keys");
        for at in 0..self.computers.len() {
            if !self.is_paired(at) {
                continue;
            }
            let keys = self.alerting.keys_of(at).clone();
            let mut ids: Vec<String> = keys.iter().map(Signer::id).collect();
            let mut heard = self.alerting.heard.get(&at).cloned().unwrap_or_default();
            ids.sort();
            heard.sort();
            assert_eq!(heard, ids, "what computer {at} has heard");
            assert_eq!(
                self.seals_to(at),
                names[0],
                "the key of the phone at computer {at}"
            );
            if let Some(vault) = self.alerting.vaults.get(&at)
                && vault.is_safe
                && matches!(vault.answers, Vaults::After(_))
                && self.alerting.takes_a_key(at)
            {
                let secrets = ids
                    .iter()
                    .filter_map(|id| Some((id.clone(), *vault.secrets.get(id)?)));
                let noted = self.alerting.secret_notes[&at].clone();
                for (id, secret) in secrets {
                    assert_eq!(noted.get(&id), Some(&secret), "the secret at computer {at}");
                }
            }
            for key in keys {
                self.alerting.last_alert += 1;
                let about = About::Question(format!("test-{}", self.alerting.last_alert));
                let message = self.sealed_by(at, key, &about);
                // It's only looked at, so there's no receipt and nothing on the screen.
                match self.opens(&message).action {
                    Action::Show(show) => assert_eq!(show.not_opened, None, "computer {at}"),
                    other => panic!("computer {at}: {other:?}"),
                }
            }
        }
    }

    /// Nothing that is over is on the screen. It's looked at after each return to the front, so there has to have been one since.
    pub fn check_old_alerts(&mut self) {
        self.notes_what_is_over();
        // A question of a Fonso that is out of reach can't be told from one that is over.
        let all_are_here = self.truth.fonsos.values().all(|its| self.is_paired(its.at));
        for (tag, its) in &self.screens.on_screen {
            let is_certain = match &its.about {
                // One whose own time is over goes by Android's clock. The computer may still list it.
                Some(About::Card(id)) => {
                    let at = its.at.expect("a computer has sent it");
                    !self.truth.cards.contains_key(&(at, id.clone()))
                }
                Some(About::Question(_)) => all_are_here,
                _ => false,
            };
            assert!(!is_certain || self.waits(its), "{tag} is over: {its:?}");
        }
    }

    fn notes_about_alerts(&self) -> Vec<AlertsNote> {
        let notes = self.notes.lock().expect("nobody panics with it");
        let notes = notes.iter().filter_map(|note| match note {
            Note::Alerts(note) => Some(note.clone()),
            _ => None,
        });
        notes.collect()
    }

    /// One random thing about alerts.
    pub fn something_about_alerts(&mut self, at: At) {
        match self.random.below(12) {
            0 => {
                let says = [
                    address(ADDRESS),
                    address("another"),
                    AlertsAre::NotAllowed,
                    AlertsAre::NotAvailable,
                ];
                let says = self.random.one_of(&says);
                self.alerts_are(says);
            }
            1 => self.changes_its_key(at),
            2 => self.has_lost_its_old_key(at),
            3 => self.is_restored(at),
            4 => self.alerting.changes_keys = 1,
            5 => {
                let ends = [
                    RouteEnd::NoAnswer,
                    RouteEnd::NotTaken(NotTaken::NoWayToGoogle),
                ];
                let end = self.random.one_of(&ends);
                self.alerting.route_ends.push_back(end);
            }
            6 => self.loses_the_file(),
            7 => self.has_another_version(at),
            8 => {
                if self.has_driver() && self.membership.signed_in {
                    self.replaces_its_key();
                    // It's put in place at the start of a driver, if the app has ended in the middle of joining.
                    self.end_core();
                    self.open();
                }
            }
            _ => {
                if self.has_driver() && self.membership.signed_in {
                    self.a_random_alert(at);
                }
            }
        }
    }

    fn a_random_alert(&mut self, at: At) {
        let fonsos = self.truth.fonsos.values().filter(|fonso| fonso.at == at);
        let questions = fonsos.flat_map(|fonso| fonso.questions.keys().cloned());
        let cards = self.truth.cards.keys().filter(|(its, _)| *its == at);
        let cards = cards.map(|(_, id)| About::Card(id.clone()));
        let rooms = self.truth.rooms.iter().filter(|((its, _), _)| *its == at);
        let posts = rooms.flat_map(|((_, room), head)| {
            let last = (head.saturating_sub(3)..=*head).filter(|seq| *seq > 0);
            let posts = last.filter(|seq| self.truth.is_post(room, *seq));
            posts.map(|seq| About::Post(room.clone(), seq))
        });
        let questions = questions.map(About::Question);
        let about: Vec<About> = questions.chain(cards).chain(posts).collect();
        if !about.is_empty() {
            let about = self.random.one_of(&about);
            self.alert(at, about);
        }
    }

    /// The app ends, and the file is gone or nobody can read it any more.
    pub fn loses_the_file(&mut self) {
        let is_open = self.has_a_core();
        self.end_core();
        // Nobody knows any more what these are about, so they stay until the person or their own time takes them away.
        for its in self.screens.on_screen.values_mut() {
            its.about = None;
        }
        let file = self.alerting.folder.path().join("alerts.db");
        if self.random.once_in(2) {
            let files = fs::read_dir(self.alerting.folder.path()).expect("the folder is there");
            for file in files {
                let _ = fs::remove_file(file.expect("a file").path());
            }
        } else {
            fs::write(file, "this was a file once").expect("it can be written");
        }
        if is_open {
            self.open();
        }
    }
}

impl Alerting {
    fn was_unpaired(&self, its: &OnScreen) -> bool {
        // Whoever was unpaired and paired again has other keys to hear, so it isn't among those that were told.
        its.at.is_some_and(|at| !self.heard.contains_key(&at))
    }

    /// This computer isn't paired any more, and what it has heard counts for nothing.
    pub fn is_unpaired(&mut self, at: At) {
        self.heard.remove(&at);
        self.noted.remove(&at);
        self.secret_notes.remove(&at);
        self.sealed.retain(|(its, ..), _| *its != at);
    }
}

fn address(text: &str) -> AlertsAre {
    AlertsAre::Address(PushAddress(text.to_owned()))
}

/// A phone at rest that may show alerts and has everything for them.
fn with_alerts(computers: usize) -> World {
    let mut world = World::new(computers, 1);
    world.change_truth(|truth| {
        for at in 0..computers {
            truth.hire(at);
        }
    });
    world.alerting.says = Some(address(ADDRESS));
    world.comes_to_rest();
    world.check_alerts();
    world
}

#[test]
fn posting_in_a_room_clears_its_read_mentions_without_a_read_command() {
    let mut world = with_alerts(1);
    let room = crate::talks::ROOM;
    world.talk(0, room, 5);
    let tag = world.alert(0, About::Post(room.into(), 5)).unwrap();
    world.show_room(room);
    world.run(MINUTE);
    assert!(world.screens.on_screen.contains_key(&tag));

    world.post(0, room);
    world.run(MINUTE);
    assert!(world.truth.read[room] > 5);
    assert!(!world.screens.on_screen.contains_key(&tag));
}

fn ask(world: &mut World, id: &str) -> About {
    world.change_truth(|truth| {
        let fonso = truth.fonsos.values_mut().next().expect("somebody");
        fonso.questions.insert(id.to_owned(), 1);
    });
    world.run(SECOND);
    About::Question(id.to_owned())
}

fn answered_elsewhere(world: &mut World) {
    world.change_truth(|truth| {
        for fonso in truth.fonsos.values_mut() {
            fonso.questions.clear();
        }
    });
}

fn reads(world: &World) -> u32 {
    let readings = &world.tally.readings;
    readings.get(&Service::SenderKeys).copied().unwrap_or(0)
}

// The app's own alert

/// The person has written to somebody whose computer is off, and it stays off until the message gives up.
fn with_a_message_that_stops(looks: bool) -> (World, String) {
    let mut world = with_alerts(1);
    let fonso = world.truth.fonsos.keys().next().expect("somebody").clone();
    world.vanish(0, 0);
    world.says(&fonso);
    world.run(MINUTE);
    if looks {
        world.opens_the_chat(&fonso);
    }
    world.run(MINUTE);
    assert!(world.alerting.own.is_empty(), "it only waits");
    (world, fonso)
}

const WEEK: i64 = 7 * 24 * 60 * MINUTE;

#[test]
fn a_message_that_stops_is_told_once_and_goes_when_its_chat_is_shown() {
    let (mut world, fonso) = with_a_message_that_stops(false);
    world.go_back();
    world.run(WEEK);
    assert_eq!(world.alerting.own.len(), 1);
    let AlertText::Fixed(Fixed::UnsentTo { name: Some(name) }) = &world.alerting.own[0] else {
        panic!("the alert names the intended recipient");
    };
    assert!(!name.is_empty() && name != "Alfonso", "{name}");

    // Neither a return nor another start tells it again.
    world.go_front();
    world.run(MINUTE);
    world.end_core();
    world.open();
    world.run(MINUTE);
    assert_eq!(world.alerting.own.len(), 1);
    assert_eq!(world.screens.on_screen.len(), 1);

    world.opens_the_chat(&fonso);
    world.run(SECOND);
    assert!(world.screens.on_screen.is_empty());
}

#[test]
fn whoever_looks_at_the_chat_needs_no_alert_about_it() {
    let (mut world, _) = with_a_message_that_stops(true);
    world.run(WEEK);
    world.show(View::Home);
    world.run(MINUTE);
    world.end_core();
    world.open();
    world.run(MINUTE);
    assert!(world.alerting.own.is_empty());
}

/// What becomes of it at the computer is said in the chat alone.
#[test]
fn a_message_that_its_computer_had_taken_stops_without_an_alert() {
    let (mut world, ids) = talking(1, 1, 9);
    let ada = ids[0].as_str();
    world.may_alert();
    world.opens_the_chat(ada);
    world.says(ada);
    world.run(2 * SECOND);
    world.show(View::Home);
    world.in_the_chat(ada, |chat| assert!(chat.gives_up()));
    world.run(MINUTE);
    let messages = world.core().messages_of(&ada.into());
    let state = &messages[0].message.state;
    assert!(matches!(
        state,
        phone_core::chat_outbox::State::Stopped { .. }
    ));
    assert!(world.alerting.own.is_empty());
}

#[test]
fn whoever_reads_the_transcript_of_a_work_hears_of_the_message_to_its_fonso() {
    let (mut world, fonso) = with_a_message_that_stops(false);
    let work = world.gives_work(&fonso);
    world.opens_the_work(&work);
    world.run(WEEK);
    assert_eq!(world.alerting.own.len(), 1);
}

/// A second message to the same Fonso has the same notification.
#[test]
fn an_alert_that_the_end_of_the_app_has_swallowed_comes_with_the_next_start() {
    let (mut world, fonso) = with_a_message_that_stops(false);
    world.says(&fonso);
    world.go_back();
    world.screens.ends_before_showing = true;
    world.run(WEEK);
    world.end_core();
    world.screens.ends_before_showing = false;
    assert!(world.alerting.own.is_empty());
    world.open();
    world.run(MINUTE);
    assert_eq!(world.alerting.own.len(), 1);
    assert_eq!(world.screens.on_screen.len(), 1);
}

#[test]
fn an_alert_goes_with_the_last_message_that_has_stopped() {
    let (mut world, fonso) = with_a_message_that_stops(false);
    world.go_back();
    world.run(WEEK);
    assert_eq!(world.screens.on_screen.len(), 1);
    world.go_front();
    let fonso = fonso.as_str().into();
    let messages = world.core().messages_of(&fonso);
    assert_eq!(messages.len(), 1);
    for its in messages {
        world.does_with_own(&its.message.id, OnMessage::Delete);
    }
    world.run(MINUTE);
    assert!(world.screens.on_screen.is_empty());
}

// The keys

#[test]
fn until_an_alert_can_be_shown_nobody_is_asked_for_anything() {
    let mut world = at_rest(1);
    assert_eq!(reads(&world), 0);
    for says in [AlertsAre::NotAvailable, AlertsAre::NotAllowed] {
        world.alerts_are(says);
        world.run(MINUTE);
        world.break_sessions(0);
        world.run(MINUTE);
    }
    assert_eq!(reads(&world), 0);
    assert_eq!(world.alerting.acknowledged.get(&0), None);
    // The person allows them.
    world.may_alert();
    world.run(MINUTE);
    assert_eq!(reads(&world), 1);
    world.check_alerts();
}

#[test]
fn each_session_reads_the_keys_and_says_once_that_they_are_there() {
    let mut world = with_alerts(2);
    let first = world.alerting.acknowledged.clone();
    assert_eq!(first, BTreeMap::from([(0, 1), (1, 1)]));
    // It has forgotten everything, and nothing else would ever tell it again.
    world.is_restored(0);
    world.changes_its_key(1);
    world.break_session(1, 0);
    world.run(MINUTE);
    assert_eq!(
        world.alerting.acknowledged,
        BTreeMap::from([(0, 2), (1, 2)])
    );
    world.check_alerts();
    let seals = world.notes_about_alerts();
    let with =
        |at: At, key: usize| AlertsNote::SealsWith(key_of(at).into(), Some(SIGNERS[key].id()));
    assert!(
        seals.contains(&with(0, 0)) && seals.contains(&with(1, 0)),
        "{seals:?}"
    );
}

#[test]
fn a_refusal_or_an_answer_that_cant_be_read_keeps_what_is_there() {
    let mut world = with_alerts(1);
    for (conduct, note) in [
        (
            Conduct::RefusesReadings(Refusal::NotNow),
            AlertsNote::KeysNotNamed(key_of(0).into(), Refusal::NotNow),
        ),
        (
            Conduct::GarbledAnswers,
            AlertsNote::KeysUnreadable(key_of(0).into(), String::new()),
        ),
    ] {
        world.forget_the_past();
        world.behave(0, Service::SenderKeys, conduct);
        world.break_session(0, 0);
        world.run(20 * MINUTE);
        assert_eq!(reads(&world), 1, "{conduct:?} isn't asked again");
        assert_eq!(world.alerting.acknowledged[&0], 1, "{conduct:?}");
        let is_it = |its: &AlertsNote| match (its, &note) {
            (AlertsNote::KeysUnreadable(..), AlertsNote::KeysUnreadable(..)) => true,
            (its, note) => its == note,
        };
        assert!(world.notes_about_alerts().iter().any(is_it), "{note:?}");
        // The keys from before still open everything.
        world.check_alerts();
    }
}

/// The phone would say that it has a key which it can never find again.
#[test]
fn a_key_under_a_wrong_id_is_never_acknowledged() {
    let mut world = with_alerts(1);
    world.alerting.names_a_wrong_id = true;
    world.is_restored(0);
    world.run(20 * MINUTE);
    assert_eq!(world.alerting.heard.get(&0), None);
    assert_eq!(world.alerting.acknowledged[&0], 1);
    let notes = world.notes_about_alerts();
    assert!(
        notes
            .iter()
            .any(|note| matches!(note, AlertsNote::NotTaken(..))),
        "{notes:?}"
    );
}

#[test]
fn a_computer_that_changes_its_key_in_between_is_read_once_more_and_not_in_a_circle() {
    let mut world = with_alerts(1);
    world.alerting.changes_keys = 1;
    world.forget_the_past();
    world.break_session(0, 0);
    world.run(20 * MINUTE);
    assert_eq!(reads(&world), 2);
    world.check_alerts();
    // This one changes it after each reading.
    world.alerting.changes_keys = 100;
    world.forget_the_past();
    world.break_session(0, 0);
    world.run(20 * MINUTE);
    assert_eq!(reads(&world), 2);
    world.alerting.changes_keys = 0;
    world.break_session(0, 0);
    world.run(MINUTE);
    world.check_alerts();
}

/// An acknowledgement is about what the computer has said in this session. In the next one it may be another computer in the same
/// place.
#[test]
fn what_was_read_in_one_session_is_never_acknowledged_in_the_next() {
    let mut world = with_alerts(1);
    world.alerting.heard.clear();
    world.storage_hangs = true;
    world.break_session(0, 0);
    world.run(10 * SECOND);
    world.behave(0, Service::SenderKeys, Conduct::Hangs);
    world.break_session(0, 0);
    world.run(10 * SECOND);
    world.storage_hangs = false;
    world.run(5 * SECOND);
    assert_eq!(world.alerting.heard.get(&0), None);
    world.is_good_at(0, Service::SenderKeys);
    world.break_session(0, 0);
    world.run(MINUTE);
    world.check_alerts();
}

#[test]
fn a_file_that_was_lost_is_whole_again_after_the_next_start() {
    for seed in 0..4 {
        let mut world = with_alerts(2);
        world.random = crate::support::Random::new(seed);
        world.loses_the_file();
        world.run(MINUTE);
        world.check_alerts();
    }
}

#[test]
fn a_start_that_finds_everything_asks_android_for_nothing_more() {
    let mut world = with_alerts(1);
    world.end_core();
    world.screens.answers_by_hand = true;
    world.open();
    world.settle();
    let asked = std::mem::take(&mut world.screens.questions);
    assert_eq!(asked.len(), 1, "the key of the store: {asked:?}");
    let answer = world.screens.answer(&asked[0].ask);
    world.command(Kind::Answer(asked[0].number, answer));
    world.run(MINUTE);
    assert_eq!(world.screens.questions, []);
    world.check_alerts();
}

// The phone's own key

/// The computers of an even number take the phone's key, and the others are older.
#[test]
fn a_computer_that_takes_the_phones_key_hears_it_and_believes_the_service_no_more() {
    let world = with_alerts(2);
    let phone = world.key_at_the_service();
    assert_eq!(world.alerting.noted, BTreeMap::from([(0, phone)]));
}

#[test]
fn a_new_key_of_the_phone_is_told_at_once_in_every_open_session() {
    let mut world = with_alerts(5);
    let before = world.key_at_the_service();
    world.replaces_its_key();
    let new = world.key_at_the_service();
    assert_ne!(before, new);
    // The session with the second computer is a new one, and there the phone looks at its keys. The others go on.
    world.forget_the_past();
    world.break_session(1, 0);
    world.run(MINUTE);
    assert_eq!(reads(&world), 1);
    let noted = [0, 2, 4].map(|at| (at, new.clone()));
    assert_eq!(world.alerting.noted, BTreeMap::from(noted));
    let told = [(0, 2), (1, 2), (2, 2), (3, 1), (4, 2)];
    assert_eq!(world.alerting.acknowledged, BTreeMap::from(told));
    world.check_alerts();
}

#[test]
fn an_earlier_key_stays_for_a_computer_that_is_away_and_goes_when_it_was_back_for_a_week() {
    let mut world = with_alerts(3);
    let first = world.key_at_the_service();
    world.vanish(2, 0);
    world.run(MINUTE);
    for _ in 0..2 {
        world.replaces_its_key();
        world.closes_for(20 * DAY);
        world.run(MINUTE);
    }
    let keys = |world: &World| {
        let library = world.net.library().expect("there is a driver");
        library.alert_key_names().expect("they can be read").len()
    };
    // The one in between was never told to it, but nobody can know that: an answer may have been lost.
    assert_eq!(keys(&world), 3);
    assert_eq!(world.seals_to(2), first);
    assert!(world.opens_what_comes(2, &first, None));
    world.come_back(2);
    world.run(MINUTE);
    assert_eq!(world.seals_to(2), world.key_at_the_service());
    world.closes_for(7 * DAY - HOUR);
    world.run(MINUTE);
    assert_eq!(keys(&world), 3);
    assert!(world.opens_what_comes(2, &first, None));
    // Somebody sets the date to next month. That isn't a month.
    world.end_core();
    world.clock.set_real(world.real() + 30 * DAY);
    world.open();
    world.run(MINUTE);
    assert_eq!(keys(&world), 3);
    world.closes_for(2 * HOUR);
    world.run(MINUTE);
    assert_eq!(keys(&world), 1);
    assert!(!world.opens_what_comes(2, &first, None));
    world.check_alerts();
}

/// Without the key in it, an acknowledgement would make the computer ask the service again. So it waits until Android has wrapped
/// the key for the file.
#[test]
fn while_the_file_has_no_key_a_computer_that_takes_one_hears_nothing() {
    let mut world = with_alerts(2);
    world.end_core();
    world
        .alerting
        .alerts
        .delete_everything()
        .expect("it's free");
    world.alerting.acknowledged.clear();
    world.screens.answers_by_hand = true;
    world.open();
    world.settle();
    let asked = std::mem::take(&mut world.screens.questions);
    let answer = world.screens.answer(&asked[0].ask);
    world.command(Kind::Answer(asked[0].number, answer));
    world.run(MINUTE);
    // The older one hears what it always did.
    assert_eq!(world.alerting.acknowledged, BTreeMap::from([(1, 1)]));
    let asked = std::mem::take(&mut world.screens.questions);
    assert_eq!(asked.len(), 1, "the key of the file: {asked:?}");
    let answer = world.screens.answer(&asked[0].ask);
    world.command(Kind::Answer(asked[0].number, answer));
    world.run(MINUTE);
    assert_eq!(
        world.alerting.acknowledged,
        BTreeMap::from([(0, 1), (1, 1)])
    );
    world.check_alerts();
}

impl World {
    /// The app is closed for so long, and then opened again.
    fn closes_for(&mut self, span: Millis) {
        self.end_core();
        self.clock.advance(span);
        self.open();
        self.settle();
    }

    /// Everything that a computer could have sealed in the last seven days shows its text.
    fn check_what_was_sealed(&mut self, copied: &mut BTreeSet<String>) {
        self.notes_who_seals();
        let since = self.now() - 7 * DAY;
        let sealed = std::mem::take(&mut self.alerting.sealed);
        for ((at, key, secret), last) in &sealed {
            // Before a new key is in the file of the alerts, an alert shows its fixed text.
            if self.opens_what_comes(*at, key, *secret) {
                copied.insert(key.clone());
            } else {
                assert!(
                    *last <= since || !copied.contains(key),
                    "computer {at}, {key}, {secret:?}"
                );
            }
        }
        self.alerting.sealed = sealed;
    }

    /// One random thing about the phone's own keys.
    fn something_about_its_keys(&mut self) {
        let at = self.random.below(self.computers.len());
        match self.random.below(18) {
            0..3 => {
                self.break_session(at, 0);
                let span = self.random.between(0, MINUTE);
                self.run(span);
            }
            3 => {
                let span = self.random.between(HOUR, 4 * DAY);
                self.closes_for(span);
            }
            4 => {
                self.replaces_its_key();
                if self.random.once_in(2) {
                    self.closes_for(0);
                }
            }
            5 | 6 => {
                self.break_session(at, 0);
                let span = self.random.between(0, 2 * SECOND);
                self.run(span);
                let steps = self.random.below(20);
                self.half_settle(steps);
                self.closes_for(0);
            }
            7 => {
                let manners = [Manner::LosesTheAnswer, Manner::Vanishes, Manner::FindsOut];
                let manner = self.random.one_of(&manners);
                if self.manners.remove(&at).is_none() {
                    self.manners.insert(at, manner);
                }
            }
            8 => {
                if self.reaches(at) {
                    self.vanish(at, 0);
                } else {
                    self.come_back(at);
                }
            }
            9 => {
                // Whoever is paired comes last. In any other order, the others would get a new pairing as well.
                let is = |its: &At| {
                    let all = &self.membership.computers;
                    all.iter().position(|one| one.key.as_str() == key_of(*its))
                };
                let mut paired: Vec<At> = (0..self.computers.len())
                    .filter(|its| is(its).is_some())
                    .collect();
                paired.sort_by_key(is);
                if self.is_paired(at) {
                    paired.retain(|its| *its != at);
                } else {
                    paired.push(at);
                }
                self.join(member_of(paired));
            }
            10 => {
                // Somebody sets the date forward, by up to two months. Not back, because this world checks by the time of day
                // when a computer was last seen.
                self.end_core();
                let real = self.real() + self.random.between(0, 60 * DAY);
                self.clock.set_real(real);
                self.closes_for(0);
            }
            11 => self.has_another_version(at),
            _ => self.something_about_its_vault(at),
        }
    }

    fn something_about_its_vault(&mut self, at: At) {
        match self.random.below(6) {
            0 | 1 => self.makes_a_secret(at),
            2 => self.vault(at).secrets.clear(),
            3 => self.vault(at).is_safe ^= true,
            4 => {
                let late = [0, SECOND, 40 * SECOND];
                self.vault(at).starts_after = self.random.one_of(&late);
            }
            _ => {
                let answers = [
                    Vaults::After(0),
                    Vaults::After(30 * SECOND),
                    Vaults::Never,
                    Vaults::Refuse,
                    Vaults::Garble,
                    Vaults::Break,
                ];
                self.vault(at).answers = self.random.one_of(&answers);
            }
        }
        if self.random.once_in(2) {
            self.break_session(at, 0);
            let span = self.random.between(0, MINUTE);
            self.run(span);
        }
    }
}

#[test]
fn whatever_happens_no_key_goes_with_which_a_computer_could_have_sealed_for_seven_days() {
    let name = "alerting::whatever_happens_no_key_goes_with_which_a_computer_could_have_sealed_for_seven_days";
    cases(name, 60, |case| {
        let mut world = with_alerts(2 + case as usize % 2);
        world.random = crate::support::Random::new(case);
        for at in 0..world.computers.len() {
            world.has_a_vault(at);
        }
        let mut copied = BTreeSet::new();
        for _ in 0..40 {
            world.notes_who_seals();
            world.something_about_its_keys();
            world.check_what_was_sealed(&mut copied);
        }
        // Everybody meets, and a week later only one key is left.
        world.manners.clear();
        for at in 0..world.computers.len() {
            world.come_back(at);
        }
        world.alerting.others = (1..world.computers.len()).step_by(2).collect();
        for at in 0..world.computers.len() {
            let vault = world.vault(at);
            (vault.is_safe, vault.starts_after) = (true, 0);
            vault.answers = Vaults::After(0);
            world.makes_a_secret(at);
        }
        world.closes_for(0);
        world.run(5 * MINUTE);
        world.closes_for(7 * DAY);
        world.run(5 * MINUTE);
        world.check_alerts();
        world.check_what_was_sealed(&mut copied);
        let library = world.net.library().expect("there is a driver");
        let left = library.alert_key_names().expect("they can be read");
        assert_eq!(left.len(), 1, "{left:?}");
    });
}

// The secrets

/// A phone at rest whose first computer has a vault. The second one is older.
fn with_a_vault() -> World {
    let mut world = with_alerts(2);
    world.has_a_vault(0);
    world.has_a_vault(1);
    world
}

fn begins_a_session(world: &mut World) {
    world.forget_the_past();
    world.alerting.acknowledged.clear();
    world.alerting.asked.clear();
    world.break_session(0, 0);
}

fn asked(world: &World) -> u32 {
    world.alerting.asked.get(&0).copied().unwrap_or(0)
}

fn told(world: &World) -> u32 {
    world.alerting.acknowledged.get(&0).copied().unwrap_or(0)
}

/// Whether the first computer seals with the secret that its vault has now.
fn seals_with_it(world: &World) -> bool {
    let vault = &world.alerting.vaults[&0].secrets;
    world.alerting.secret_notes.get(&0) == Some(vault)
}

#[test]
fn a_computer_hears_once_and_with_its_secret() {
    let mut world = with_a_vault();
    world.break_session(1, 0);
    begins_a_session(&mut world);
    world.run(MINUTE);
    assert_eq!((asked(&world), told(&world)), (1, 1));
    assert!(seals_with_it(&world));
    // One that doesn't seal with a secret isn't asked for any.
    assert_eq!(world.alerting.asked.get(&1), None);
    world.check_alerts();
}

/// Whoever records the session today could read the secret later.
#[test]
fn a_session_that_isnt_safe_brings_no_secret_and_names_the_one_that_is_there() {
    let mut world = with_a_vault();
    world.vault(0).is_safe = false;
    begins_a_session(&mut world);
    world.run(MINUTE);
    assert_eq!((asked(&world), told(&world)), (0, 1));
    assert_eq!(world.alerting.secret_notes[&0], BTreeMap::new());
    world.vault(0).is_safe = true;
    begins_a_session(&mut world);
    world.run(MINUTE);
    assert!(seals_with_it(&world));
    world.vault(0).is_safe = false;
    world.closes_for(HOUR);
    begins_a_session(&mut world);
    world.run(MINUTE);
    assert_eq!((asked(&world), told(&world)), (0, 1));
    assert!(seals_with_it(&world));
}

#[test]
fn an_acknowledgement_waits_twenty_seconds_and_not_for_ever() {
    let mut world = with_a_vault();
    for (answers, late) in [(Vaults::After(30 * SECOND), true), (Vaults::Never, false)] {
        world.makes_a_secret(0);
        world.vault(0).answers = answers;
        begins_a_session(&mut world);
        world.run(19 * SECOND);
        assert_eq!((asked(&world), told(&world)), (1, 0), "{answers:?}");
        world.run(5 * SECOND);
        assert_eq!(told(&world), 1, "{answers:?}");
        assert!(!seals_with_it(&world));
        // What comes later in the same session still counts.
        world.run(5 * MINUTE);
        assert_eq!((asked(&world), told(&world)), (1, 1 + u32::from(late)));
        assert_eq!(seals_with_it(&world), late);
    }
}

#[test]
fn a_vault_that_starts_later_is_asked_then_and_nobody_waits_for_it() {
    let mut world = with_a_vault();
    world.vault(0).starts_after = 40 * SECOND;
    begins_a_session(&mut world);
    world.run(5 * SECOND);
    assert_eq!((asked(&world), told(&world)), (0, 1));
    world.run(MINUTE);
    assert_eq!((asked(&world), told(&world)), (1, 2));
    assert!(seals_with_it(&world));
    // The next time it has nothing new, so the second one isn't needed.
    begins_a_session(&mut world);
    world.run(2 * MINUTE);
    assert_eq!((asked(&world), told(&world)), (1, 1));
}

#[test]
fn a_refusal_or_an_answer_that_cant_be_read_costs_no_secret() {
    let mut world = with_a_vault();
    begins_a_session(&mut world);
    world.run(MINUTE);
    let before = world.alerting.secret_notes[&0].clone();
    for answers in [Vaults::Refuse, Vaults::Garble, Vaults::Never] {
        world.makes_a_secret(0);
        world.vault(0).answers = answers;
        begins_a_session(&mut world);
        world.run(MINUTE);
        assert_eq!((asked(&world), told(&world)), (1, 1), "{answers:?}");
        assert_eq!(world.alerting.secret_notes[&0], before, "{answers:?}");
    }
    // An empty list is an ordinary answer, and changes nothing either.
    world.vault(0).answers = Vaults::After(0);
    world.vault(0).secrets.clear();
    begins_a_session(&mut world);
    world.run(MINUTE);
    assert_eq!(world.alerting.secret_notes[&0], before);
    let notes = world.notes_about_alerts();
    let refused = AlertsNote::SecretsRefused(key_of(0).into(), "store_error".to_owned());
    assert!(notes.contains(&refused), "{notes:?}");
    let is_unreadable = |note: &AlertsNote| matches!(note, AlertsNote::SecretsUnreadable(..));
    assert!(notes.iter().any(is_unreadable), "{notes:?}");
}

/// The answer crosses the end of its session. It counts for no other one.
#[test]
fn an_answer_from_a_session_that_is_over_is_thrown_away() {
    let mut world = with_a_vault();
    world.vault(0).answers = Vaults::Break;
    begins_a_session(&mut world);
    while asked(&world) == 0 {
        world.run(10);
    }
    world.vault(0).is_safe = false;
    world.run(MINUTE);
    assert_eq!((asked(&world), told(&world)), (1, 1));
    assert_eq!(world.alerting.secret_notes[&0], BTreeMap::new());
}

/// The acknowledgement after the first reading was refused, so the secrets of the new keys are needed, too.
#[test]
fn when_the_keys_are_read_twice_so_are_the_secrets() {
    let mut world = with_a_vault();
    for signer in SIGNERS {
        world.has_the_secret(0, &signer.id(), [signer.private[0]; 32]);
    }
    world.alerting.changes_keys = 1;
    begins_a_session(&mut world);
    world.run(MINUTE);
    assert_eq!((reads(&world), asked(&world), told(&world)), (2, 2, 2));
    world.check_alerts();
}

/// What the app asks Android, beginning with the key of the store.
fn opens_by_hand(world: &mut World) {
    world.end_core();
    world.screens.answers_by_hand = true;
    world.open();
    world.settle();
    let asked = std::mem::take(&mut world.screens.questions);
    assert_eq!(asked.len(), 1, "the key of the store: {asked:?}");
    let answer = world.screens.answer(&asked[0].ask);
    world.command(Kind::Answer(asked[0].number, answer));
}

/// Under a new key for the file, no alert could be opened any more that is on its way with a secret.
#[test]
fn a_new_key_of_the_phone_costs_no_secret() {
    let mut world = with_a_vault();
    begins_a_session(&mut world);
    world.run(MINUTE);
    let phone = world.key_at_the_service();
    let secret = world.alerting.vaults[&0].secrets.values().next().copied();
    world.replaces_its_key();
    opens_by_hand(&mut world);
    world.settle();
    let asked = std::mem::take(&mut world.screens.questions);
    let [question] = &asked[..] else {
        panic!("{asked:?}");
    };
    assert!(matches!(question.ask, Ask::UnwrapKeys(_)), "{asked:?}");
    let answer = world.screens.answer(&question.ask);
    world.command(Kind::Answer(question.number, answer));
    world.run(MINUTE);
    // Once in this run, although there was a new key of the phone and a secret to name.
    assert_eq!(world.screens.questions, []);
    assert!(world.opens_what_comes(0, &phone, secret));
    assert!(seals_with_it(&world));
    world.check_alerts();
}

/// Android has trouble with the key of the file. The computer goes back to sealing without a secret, and no alert is lost.
#[test]
fn when_android_cant_open_the_files_key_no_secret_is_named() {
    let mut world = with_a_vault();
    begins_a_session(&mut world);
    world.run(MINUTE);
    let phone = world.key_at_the_service();
    let secret = world.alerting.vaults[&0].secrets.values().next().copied();
    // In a moment it may work again.
    opens_by_hand(&mut world);
    world.vault(0).is_safe = false;
    world.run(5 * SECOND);
    let asked = std::mem::take(&mut world.screens.questions);
    assert!(matches!(asked[..], [_]), "{asked:?}");
    world.command(Kind::Answer(asked[0].number, PhoneAnswer::Failed));
    world.run(5 * SECOND);
    assert_eq!(world.alerting.secret_notes[&0], BTreeMap::new());
    assert!(
        world.opens_what_comes(0, &phone, secret),
        "it's still there"
    );
    world.screens.questions.clear();
    // It's gone for good. There's a new key for the file, and the next session that may brings the secret again.
    opens_by_hand(&mut world);
    world.run(5 * SECOND);
    let asked = std::mem::take(&mut world.screens.questions);
    world.command(Kind::Answer(asked[0].number, PhoneAnswer::Gone));
    world.settle();
    let asked = std::mem::take(&mut world.screens.questions);
    assert!(matches!(asked[..], [_]), "{asked:?}");
    assert!(matches!(asked[0].ask, Ask::WrapKey(_)), "{asked:?}");
    let answer = world.screens.answer(&asked[0].ask);
    world.command(Kind::Answer(asked[0].number, answer));
    world.run(MINUTE);
    assert_eq!(world.alerting.secret_notes[&0], BTreeMap::new());
    assert!(world.opens_what_comes(0, &phone, None));
    assert!(!world.opens_what_comes(0, &phone, secret));
    world.vault(0).is_safe = true;
    world.break_session(0, 0);
    world.run(MINUTE);
    assert!(seals_with_it(&world));
    world.check_alerts();
}

/// A marked secret, and everything that is ever written down or could be: the record, the files of the app, and what the core and the driver
/// say to each other. Also when the session breaks in the middle of the answer.
#[test]
fn nobody_ever_writes_a_secret_down() {
    let mut world = with_a_vault();
    for answers in [
        Vaults::After(0),
        Vaults::After(30 * SECOND),
        Vaults::Garble,
        Vaults::Break,
    ] {
        world.makes_a_secret(0);
        world.vault(0).answers = answers;
        begins_a_session(&mut world);
        world.run(MINUTE);
    }
    world.end_core();
    let mut written = format!("{:?}", world.notes.lock().expect("nobody panics with it"));
    let secrets: Vec<Secret> = world.alerting.all_secrets.iter().map(|its| its.2).collect();
    let answer = Private(Zeroizing::new(secrets[0].to_vec()));
    written += &format!("{:?}", Report::Secrets(SessionId(1), Some(answer)));
    let mut files = vec![written.into_bytes()];
    let mut folders = vec![
        world.alerting.folder.path().to_path_buf(),
        world.folder.path().to_path_buf(),
        world.cache.path().to_path_buf(),
        world.outgoing.path().to_path_buf(),
    ];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).expect("the folder is there") {
            let path = entry.expect("it can be read").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.push(fs::read(path).expect("it can be read"));
            }
        }
    }
    assert!(files.len() > 3, "{}", files.len());
    for secret in secrets {
        let hex: String = secret.iter().map(|byte| format!("{byte:02x}")).collect();
        let numbers = format!("{:?}", &secret[4..12]);
        let forms = [
            secret[4..12].to_vec(),
            hex.as_bytes()[8..24].to_vec(),
            base64url(&secret).as_bytes()[8..20].to_vec(),
            numbers.trim_matches(['[', ']']).as_bytes().to_vec(),
        ];
        for form in forms {
            for file in &files {
                let is_there = file.windows(form.len()).any(|part| part == form);
                assert!(!is_there, "a part of a secret is there");
            }
        }
    }
}

// Unpairing and signing out

#[test]
fn an_unpaired_computer_takes_its_alerts_along_and_can_come_back() {
    let mut world = with_alerts(2);
    let card = |id: &str| About::Card(id.to_owned());
    world.change_truth(|truth| {
        let fonso = truth.fonsos.keys().next().expect("somebody").clone();
        for (at, id) in [(0, "one"), (1, "two")] {
            let card = Card {
                is_elsewhere: false,
                fonso: fonso.clone(),
                ends_at: None,
                needs_check: false,
                signed: None,
                text: None,
            };
            truth.cards.insert((at, id.to_owned()), card);
        }
    });
    world.run(SECOND);
    world.alert(0, card("one"));
    let other = world.alert(1, card("two")).unwrap();
    world.command_at(0, Kind::Unpair(OnLeaving::Ask));
    world.settle();
    world.command_at(0, Kind::Unpair(OnLeaving::Yes));
    world.membership = member_of(1..2);
    world.alerting.is_unpaired(0);
    world.settle();
    assert_eq!(world.tags_on_screen(), [other]);
    world.run(MINUTE);
    world.check_alerts();
    // It begins with a higher number, and the file takes it.
    world.join(member_of([1, 0]));
    world.run(MINUTE);
    world.check_alerts();
}

#[test]
fn an_app_that_ends_just_after_an_unpairing_takes_the_alerts_away_later() {
    let mut world = with_alerts(2);
    let about = ask(&mut world, "ask-1");
    world.alert(0, about).unwrap();
    // The app fetches nothing any more, and then it ends.
    world.is_slow = true;
    world.join(member_of(1..2));
    world.run(SECOND);
    assert_eq!(world.tags_on_screen().len(), 1);
    world.end_core();
    world.is_slow = false;
    world.open();
    world.run(MINUTE);
    assert_eq!(world.tags_on_screen(), [""; 0]);
}

/// The numbers of the pairings begin anew with a new `sent.db`. The old file of the alerts would refuse every answer for good.
#[test]
fn after_signing_out_alerts_work_for_the_next_account() {
    let mut world = with_alerts(1);
    // So that the number of the pairing is higher than the first one of the next account.
    for _ in 0..3 {
        world.join(member_of([]));
        world.alerting.is_unpaired(0);
        world.run(SECOND);
        world.join(member_of([0]));
        world.run(MINUTE);
    }
    world.check_alerts();
    world.alert(0, About::Card("one".to_owned()));
    world.command(Kind::Leave(OnLeaving::Ask));
    world.settle();
    world.remove_phone();
    world.alerting.is_unpaired(0);
    world.run(MINUTE);
    assert_eq!(world.started_over, 1);
    assert_eq!(world.tags_on_screen(), [""; 0]);
    assert_eq!(world.alerting.alerts.key(), Ok(None));
    world.alerting.route = None;
    world.join(member_of([0]));
    world.run(MINUTE);
    world.check_alerts();
}

// Google's address

#[test]
fn the_address_is_told_at_each_occasion_and_never_before_joining() {
    let mut world = World::with_an_empty_phone(1);
    world.may_alert();
    world.run(MINUTE);
    assert_eq!(world.alerting.told, []);

    let mut world = with_alerts(1);
    let here = Some(ADDRESS.to_owned());
    assert_eq!(world.alerting.told, std::slice::from_ref(&here));
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.alerting.told, [here.clone(), here.clone()]);
    world.alerts_are(address("another"));
    world.run(SECOND);
    assert_eq!(world.alerting.told[2].as_deref(), Some("another"));
    world.end_core();
    world.open();
    world.run(SECOND);
    assert_eq!(world.alerting.told.len(), 4);
    // A session alone is no occasion.
    world.break_session(0, 0);
    world.run(MINUTE);
    assert_eq!(world.alerting.told.len(), 4);
}

/// `routes` asserts that there are never two at a time.
#[test]
fn while_one_is_on_its_way_only_the_newest_waits() {
    let mut world = with_alerts(1);
    world.alerting.told.clear();
    for text in ["a", "b", "c", "d"] {
        world.alerts_are(address(text));
        world.settle();
    }
    world.run(SECOND);
    let told: Vec<_> = world.alerting.told.iter().flatten().collect();
    assert_eq!(told, ["a", "d"]);
    world.check_alerts();
}

#[test]
fn an_occasion_that_comes_while_a_call_fails_is_a_new_try() {
    for end in [
        RouteEnd::NoAnswer,
        RouteEnd::NotTaken(NotTaken::NoWayToGoogle),
    ] {
        let mut world = with_alerts(1);
        world.alerting.route_ends = VecDeque::from([end]);
        world.alerts_are(address("another"));
        world.settle();
        world.alerts_are(address("another"));
        world.run(MINUTE);
        world.check_alerts();
    }
}

#[test]
fn an_address_without_an_answer_is_told_again_with_the_next_session() {
    let mut world = with_alerts(1);
    world.alerting.told.clear();
    world.alerting.route_ends = VecDeque::from([RouteEnd::NoAnswer, RouteEnd::NoAnswer]);
    world.alerts_are(address("another"));
    world.run(MINUTE);
    assert_eq!(world.alerting.told.len(), 1);
    for told in 2..4 {
        world.break_session(0, 0);
        world.run(MINUTE);
        assert_eq!(world.alerting.told.len(), told);
    }
    world.check_alerts();
    world.break_session(0, 0);
    world.run(MINUTE);
    assert_eq!(world.alerting.told.len(), 3);
}

#[test]
fn whoever_doesnt_allow_alerts_is_taken_off_once_and_until_it_was_heard() {
    let mut world = with_alerts(1);
    world.alerting.told.clear();
    world.alerting.route_ends = VecDeque::from([RouteEnd::NoAnswer]);
    world.alerts_are(AlertsAre::NotAllowed);
    world.run(SECOND);
    assert_eq!(world.alerting.route.as_deref(), Some(ADDRESS));
    for _ in 0..3 {
        world.alerts_are(AlertsAre::NotAllowed);
        world.run(SECOND);
    }
    assert_eq!(world.alerting.told, [None, None]);
    world.check_alerts();
    world.may_alert();
    world.run(MINUTE);
    world.check_alerts();
}

#[test]
fn a_phone_that_has_lost_its_key_says_so_and_doesnt_ask_in_a_circle() {
    let mut world = with_alerts(1);
    let cant = |world: &World| world.screens.app.as_ref().unwrap().alerts_cant_reach;
    assert!(!cant(&world));
    world.alerting.told.clear();
    world.alerting.route_ends = VecDeque::from([RouteEnd::OtherKey]);
    for _ in 0..3 {
        world.may_alert();
        world.run(MINUTE);
        assert!(cant(&world));
    }
    assert_eq!(world.alerting.told.len(), 1);
    // The next start looks whether it's still so.
    world.end_core();
    world.open();
    world.run(MINUTE);
    assert_eq!(world.alerting.told.len(), 2);
    assert!(!cant(&world));
}

/// Neither is anything that the person could do something about.
#[test]
fn an_address_that_isnt_taken_is_only_a_line_in_the_record() {
    let mut world = with_alerts(1);
    for why in [NotTaken::NoWayToGoogle, NotTaken::NotAnAddress] {
        world.alerting.route_ends = VecDeque::from([RouteEnd::NotTaken(why)]);
        world.may_alert();
        world.run(MINUTE);
        let notes = world.notes_about_alerts();
        assert!(
            notes.contains(&AlertsNote::AddressNotTaken(why)),
            "{notes:?}"
        );
        assert!(!world.screens.app.as_ref().unwrap().alerts_cant_reach);
    }
}

// Old alerts

#[test]
fn what_was_settled_elsewhere_goes_at_the_next_return() {
    let mut world = with_alerts(1);
    let about = ask(&mut world, "ask-1");
    let tag = world.alert(0, about).unwrap();
    world.go_back();
    world.run(10 * MINUTE);
    answered_elsewhere(&mut world);
    world.go_front();
    world.run(MINUTE);
    assert_eq!(world.tags_on_screen(), [""; 0], "{tag}");
}

/// The watch goes on from where it was and says nothing, because nothing has changed since. No list ever comes after the return.
#[test]
fn a_list_that_needs_no_reading_after_the_return_counts_too() {
    let mut world = with_alerts(1);
    world.is_asked = true;
    let about = ask(&mut world, "ask-1");
    world.alert(0, about).unwrap();
    // Longer than a moment: the notice counts for half a minute less than it says.
    world.run(2 * MINUTE);
    answered_elsewhere(&mut world);
    world.run(MINUTE);
    assert_eq!(
        world.tags_on_screen().len(),
        1,
        "it's looked at after a return"
    );
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.tags_on_screen(), [""; 0]);
}

/// Google can bring an alert late, when the list has long lost the thing. Then the list is older than the alert, and as nothing changes
/// in it, no newer one would ever come by itself.
#[test]
fn an_alert_that_comes_after_the_end_of_its_thing_goes_too() {
    for in_front in [true, false] {
        let mut world = with_alerts(1);
        world.is_asked = true;
        let about = ask(&mut world, "ask-1");
        world.run(2 * MINUTE);
        answered_elsewhere(&mut world);
        world.run(2 * MINUTE);
        world.alert(0, about).unwrap();
        world.forget_the_past();
        if in_front {
            world.go_back();
            world.run(SECOND);
        } else {
            world.go_back();
            world.run(10 * MINUTE);
        }
        world.go_front();
        world.run(MINUTE);
        assert_eq!(world.tags_on_screen(), [""; 0], "{in_front}");
        if !in_front {
            // After so long everything is read again anyway.
            continue;
        }
        // Once is enough, and only of the list that it's about.
        let read = |service| world.tally.readings.get(&service).copied().unwrap_or(0);
        assert_eq!((read(Service::Questions), read(Service::Approvals)), (1, 0));
    }
}

#[test]
fn a_question_whose_move_is_heard_of_last_stays() {
    let mut world = with_alerts(2);
    let about = ask(&mut world, "ask-1");
    let at = world.truth.fonsos.values().next().unwrap().at;
    let tag = world.alert(at, about).unwrap();
    world.go_back();
    world.run(10 * MINUTE);
    let to = 1 - at;
    world.change_truth(|truth| {
        let fonso = truth.fonsos.values_mut().next().unwrap();
        fonso.at = to;
        fonso.epoch += 1;
    });
    // Its old computer has the shorter list at once, and says only later where the Fonso is. The new one is slow, too.
    for its in [at, to] {
        world.behave(its, Service::Places, Conduct::Slow(20 * SECOND));
    }
    world.behave(to, Service::Questions, Conduct::Slow(20 * SECOND));
    world.go_front();
    world.run(2 * MINUTE);
    assert_eq!(world.tags_on_screen(), [tag]);
}

#[test]
fn a_list_from_before_the_alert_takes_nothing_away() {
    let mut world = with_alerts(1);
    world.behave(0, Service::Questions, Conduct::GarbledNotices);
    world.go_back();
    world.run(SECOND);
    // The phone hears of the question by the alert first: its list doesn't have it.
    world.behave(0, Service::Questions, Conduct::Hangs);
    let about = ask(&mut world, "ask-1");
    let tag = world.alert(0, about).unwrap();
    world.go_front();
    world.run(MINUTE);
    assert_eq!(world.tags_on_screen(), [tag]);
}

#[test]
fn a_list_that_fails_or_a_computer_that_isnt_there_takes_nothing_away() {
    let mut world = with_alerts(1);
    let about = ask(&mut world, "ask-1");
    let tag = world.alert(0, about).unwrap();
    world.go_back();
    world.run(10 * MINUTE);
    answered_elsewhere(&mut world);
    world.behave(0, Service::Questions, Conduct::Hangs);
    world.go_front();
    world.run(2 * MINUTE);
    assert_eq!(world.tags_on_screen(), std::slice::from_ref(&tag));
    world.go_back();
    world.run(10 * MINUTE);
    world.vanish(0, 0);
    world.go_front();
    world.run(2 * MINUTE);
    assert_eq!(world.tags_on_screen(), [tag]);
    world.is_well();
    world.run(2 * MINUTE);
    assert_eq!(world.tags_on_screen(), [""; 0]);
}

#[test]
fn a_question_that_has_moved_with_its_fonso_stays() {
    let mut world = with_alerts(2);
    let about = ask(&mut world, "ask-1");
    let at = world.truth.fonsos.values().next().unwrap().at;
    let tag = world.alert(at, about).unwrap();
    // The app starts anew and has no memory of the question. The computer to which the Fonso has gone can't be read.
    world.end_core();
    let to = 1 - at;
    world.change_truth(|truth| {
        let fonso = truth.fonsos.values_mut().next().unwrap();
        fonso.at = to;
        fonso.epoch += 1;
    });
    world.behave(to, Service::Questions, Conduct::Hangs);
    world.open();
    world.run(2 * MINUTE);
    assert_eq!(world.tags_on_screen(), std::slice::from_ref(&tag));
    // There it's answered.
    answered_elsewhere(&mut world);
    world.is_well();
    world.run(2 * MINUTE);
    assert_eq!(world.tags_on_screen(), [""; 0]);
}

/// Another alert has taken the place of the one that is over, a moment before Kotlin hears of it.
#[test]
fn what_goes_is_named_with_its_ticket() {
    let mut world = with_alerts(1);
    let about = ask(&mut world, "ask-1");
    let tag = world.alert(0, about).unwrap();
    let ticket = world.screens.on_screen[&tag].ticket;
    world.go_back();
    world.run(10 * MINUTE);
    answered_elsewhere(&mut world);
    world.screens.keeps_tickets = true;
    world.go_front();
    world.run(MINUTE);
    assert_eq!(world.screens.named_tickets, [(tag, ticket.unwrap())]);
}

#[test]
fn the_accounts_own_alerts_go_when_nothing_waits_there() {
    let mut world = with_alerts(1);
    world.go_back();
    world.run(10 * MINUTE);
    world.account_alert("01ARZ3NDEKTSV4RRFFQ69G5FA1").unwrap();
    // A list that can't be read says nothing.
    world.refuses = Some(cortexkit_fed_client::approvals::ApprovalError::Transport);
    world.go_front();
    world.run(MINUTE);
    assert_eq!(world.tags_on_screen().len(), 1);
    world.refuses = None;
    world.report(Report::Devices(Event::Connected));
    world.go_back();
    world.run(MINUTE);
    world.go_front();
    world.run(MINUTE);
    assert_eq!(world.tags_on_screen(), [""; 0]);
}

/// Each further change of the settings comes as a new card with an alert, and the page goes over to that card by itself.
#[test]
fn changed_settings_that_are_on_the_screen_need_no_alert() {
    let mut world = with_alerts(1);
    let first = world.opens_a_signed(0, 0, Sort::Settings);
    assert_eq!(world.alert(0, About::Card(first.clone())), None);
    // Google is quicker than the computer's own notice, and the page is still about the first card.
    let second = world.settings_change(&first);
    let about = About::Card(second.clone());
    assert_eq!(world.alert(0, about.clone()), Some(second.clone()));
    world.run(SECOND);
    assert_eq!(world.approval().id, second);
    assert_eq!(world.tags_on_screen(), [""; 0]);
    assert_eq!(world.alert(0, about.clone()), None);

    // Another card isn't on the screen, and neither is this one when the app is in the back.
    let other = world.files_a_card(0, 0, Sort::Settings);
    world.run(SECOND);
    assert!(world.alert(0, About::Card(other)).is_some());
    world.go_back();
    world.run(SECOND);
    assert!(world.alert(0, about).is_some());
    assert_eq!(world.tags_on_screen().len(), 2);
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.tags_on_screen().len(), 1, "the page is still open");
}

/// A tap on an alert that is still about the first card.
#[test]
fn an_old_alert_opens_the_newest_settings() {
    let mut world = with_alerts(1);
    let first = world.files_a_card(0, 0, Sort::Settings);
    world.run(SECOND);
    let second = world.settings_change(&first);
    let third = world.settings_change(&second);
    world.run(MINUTE);
    world.open_approval(0, &first);
    world.run(SECOND);
    let page = world.approval();
    assert_eq!((&page.id, &page.line), (&third, &None));
    assert_eq!(page.state, State::Open { without: None });
}

#[test]
fn nothing_about_alerts_is_ordered_that_names_the_address_in_a_text() {
    let order = Order::Route(Some(PushAddress(ADDRESS.to_owned())));
    let signal = Signal::Alerts(address(ADDRESS));
    for text in [format!("{order:?}"), format!("{signal:?}")] {
        assert!(!text.contains(ADDRESS), "{text}");
    }
}
