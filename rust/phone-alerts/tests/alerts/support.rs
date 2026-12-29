//! A phone with a screen, computers that seal, and the recorded samples. All names and texts are invented.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use cortexkit_push_seal::{PresharedSecret, seal_auth, seal_auth_psk, sender_key_id};
use fed_core::identity::PushSealKeypair;
use phone_alerts::{
    Acknowledgement, Action, Alerts, Answer, Message, Now, OpenKey, PhoneKey, SenderKey,
    SenderKeys, Show, Why, Zeroizing,
};
use phone_merge::ComputerKey;
use serde_json::{Value, json};

pub use crate::english::{english, public_english};

pub const APP: &str = "1.0";
/// When the recorded messages arrive.
pub const NOW: i64 = 1_700_000_010_000;
/// The same moment on both clocks. The phone was started an hour ago.
pub const THEN: Now = Now {
    steady: HOUR,
    real: NOW,
};
pub const HOUR: i64 = 60 * 60 * 1_000;
/// The number of the pairing with each computer, unless a test pairs it again.
pub const PAIRING: i64 = 7;
/// The pinned key of the computer in the samples.
pub const STUDIO: &str = "22f952e0e97bf8e1ae553cec603b0dc30157d1f6c554c7070286474027ff0800";
pub const LAPTOP: &str = "00000000000000000000000000000000000000000000000000000000000000aa";
/// What the samples call the computer inside.
pub const MACHINE: &str = "machine-from-hello";
pub const OTHER_MACHINE: &str = "machine-from-hello-b";
/// The published key of the phone, and those of two senders.
pub const PHONE_KEY: [u8; 32] = [0x22; 32];
pub const PHONE: &str = "0faa684ed28867b97f4a6a2dee5df8ce974e76b7018e3f22a1c4cf2678570f20";

#[derive(Clone, Copy)]
pub struct Signer {
    private: [u8; 32],
    pub public: &'static str,
}

pub const FIRST: Signer = Signer {
    private: [0x11; 32],
    public: "7b4e909bbe7ffe44c465a220037d608ee35897d31ef972f07f74892cb0f73f13",
};
pub const SECOND: Signer = Signer {
    private: [0x33; 32],
    public: "7b0d47d93427f8311160781c7c733fd89f88970aef490d8aa0ee19a4cb8a1b14",
};
pub const LAPTOP_SIGNER: Signer = Signer {
    private: PHONE_KEY,
    public: PHONE,
};

impl Signer {
    pub fn id(&self) -> String {
        hex(&sender_key_id(&from_hex(self.public)))
    }

    pub fn seal(&self, text: &[u8]) -> Vec<u8> {
        self.seal_to(PHONE, text)
    }

    /// The same with a secret that only this computer and the phone have.
    pub fn seal_with(&self, phone: &str, secret: [u8; 32], text: &[u8]) -> Vec<u8> {
        let (public, phone) = (from_hex(self.public), from_hex(phone));
        let secret = PresharedSecret::from_bytes(&secret);
        seal_auth_psk(&self.private, &public, &phone, &secret, text).unwrap()
    }

    /// For another key of the phone.
    pub fn seal_to(&self, phone: &str, text: &[u8]) -> Vec<u8> {
        let (public, phone) = (from_hex(self.public), from_hex(phone));
        seal_auth(&self.private, &public, &phone, text).unwrap()
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn from_hex(text: &str) -> Vec<u8> {
    (0..text.len() / 2)
        .map(|at| u8::from_str_radix(&text[2 * at..2 * at + 2], 16).unwrap())
        .collect()
}

pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for three in bytes.chunks(3) {
        let bits = (0..3).fold(0_u32, |bits, at| {
            bits << 8 | u32::from(*three.get(at).unwrap_or(&0))
        });
        for at in 0..4 {
            let letter = LETTERS[(bits >> (18 - 6 * at)) as usize & 63] as char;
            text.push(if at <= three.len() { letter } else { '=' });
        }
    }
    text
}

/// The key that the phone's keys are sealed with here.
pub fn known_key() -> OpenKey {
    OpenKey::from_unwrapped(Zeroizing::new((100..132).collect())).unwrap()
}

pub const WRAPPED: &[u8] = b"wrapped by the phone";

pub fn computer(key: &str) -> ComputerKey {
    key.into()
}

/// A folder of its own for one test, deleted at the end.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("phone-alerts-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A phone: its file, and what is on the screen.
pub struct Phone {
    pub folder: Folder,
    pub alerts: Alerts,
    pub screen: BTreeMap<String, Show>,
    /// The time of day, and the clock that begins anew with each start of the phone.
    pub now: i64,
    pub steady: i64,
}

impl Phone {
    /// Paired with one computer.
    pub fn new() -> Self {
        let phone = Self::unpaired();
        phone.pair(STUDIO, Some(MACHINE), &[FIRST]);
        phone
    }

    pub fn unpaired() -> Self {
        let folder = Folder::new();
        let alerts = Alerts::new(folder.path(), APP);
        put_phone_key(&alerts);
        Self {
            folder,
            alerts,
            screen: BTreeMap::new(),
            now: NOW,
            steady: THEN.steady,
        }
    }

    pub fn pair(&self, name: &str, machine: Option<&str>, keys: &[Signer]) {
        pair(&self.alerts, name, machine, keys);
    }

    /// The process ends, and the next one begins.
    pub fn restart(&mut self) {
        self.alerts = Alerts::new(&self.folder.0.join("elsewhere"), APP);
        self.alerts = Alerts::new(self.folder.path(), APP);
    }

    /// Asks what to do, and does nothing yet.
    pub fn ask(&self, message: &Message) -> Answer {
        let tags: Vec<&String> = self.screen.keys().collect();
        let now = Now {
            steady: self.steady,
            real: self.now,
        };
        (self.alerts).alert(message, Some(&known_key()), &tags, now)
    }

    pub fn act(&mut self, action: &Action) {
        match action {
            Action::Show(show) => {
                self.screen.insert(show.tag.clone(), *show.clone());
            }
            Action::Remove { tag } => {
                assert!(self.screen.remove(tag).is_some(), "nothing to remove");
            }
            Action::Nothing(_) => {}
        }
    }

    /// Everything that belongs to one message.
    pub fn get(&mut self, message: &Message) -> Action {
        let answer = self.ask(message);
        self.act(&answer.action);
        self.alerts.done(answer.receipt).unwrap();
        answer.action
    }

    /// A sealed text from the first computer, under the right id.
    pub fn hear(&mut self, outer: &str, id: &str, text: &Value) -> Action {
        self.get(&message(outer, id, text))
    }

    /// What is on the screen: for each tag its text.
    pub fn texts(&self) -> Vec<(&str, String)> {
        (self.screen.iter())
            .map(|(tag, show)| (tag.as_str(), english(&show.text)))
            .collect()
    }
}

/// A key of the phone.
pub fn phone_key(secret: [u8; 32]) -> PhoneKey {
    let pair = json!({"private_key_hex": hex(&secret)}).to_string();
    let pair = PushSealKeypair::from_secret_bytes(pair.as_bytes()).unwrap();
    PhoneKey {
        public: pair.public().to_hex(),
        secret: Zeroizing::new(secret.to_vec()),
    }
}

pub fn put_phone_key(alerts: &Alerts) {
    let keys = [phone_key(PHONE_KEY)];
    alerts.put_phone_keys(&known_key(), WRAPPED, &keys).unwrap();
}

pub fn pair(alerts: &Alerts, name: &str, machine: Option<&str>, keys: &[Signer]) {
    let ids: Vec<String> = keys.iter().map(Signer::id).collect();
    let keys: Vec<SenderKey> = (ids.iter().zip(keys))
        .map(|(id, key)| SenderKey {
            id,
            public_key: key.public,
        })
        .collect();
    let kept = put(alerts, name, machine, &keys).unwrap();
    assert_eq!(kept.len(), keys.len());
}

/// The answer of a computer in its usual pairing, which knows nothing of the phone's own key. What comes back are the ids for the
/// acknowledgement.
pub fn put(
    alerts: &Alerts,
    name: &str,
    machine: Option<&str>,
    keys: &[SenderKey],
) -> Result<Vec<String>, phone_alerts::KeysRefused> {
    let answer = SenderKeys {
        computer: &computer(name),
        pairing: PAIRING,
        machine,
        keys,
        takes_seal_key: false,
        steady: THEN.steady,
    };
    alerts.put_sender_keys(&answer).map(ids_alone)
}

/// The ids of an acknowledgement that names no key of the phone.
pub fn ids_alone(what: Option<Acknowledgement>) -> Vec<String> {
    let Some(what) = what else {
        return Vec::new();
    };
    assert_eq!(what.seal_key, None, "it would be refused");
    assert_eq!(what.secret_ids, [], "it would be refused");
    what.ids
}

pub fn envelope(outer: &str, id: &str, sealed: &str) -> Message {
    Message::new([
        ("v", "1"),
        ("kind", outer),
        ("level", "active"),
        ("id", id),
        ("cks", sealed),
    ])
}

/// A message whose text the first computer has sealed.
pub fn message(outer: &str, id: &str, text: &Value) -> Message {
    signed(FIRST, outer, id, text)
}

pub fn signed(signer: Signer, outer: &str, id: &str, text: &Value) -> Message {
    let sealed = signer.seal(text.to_string().as_bytes());
    envelope(outer, id, &base64(&sealed))
}

/// A question.
pub fn question(id: &str, at: i64, words: &str) -> Value {
    json!({"kind": "delivery", "askId": id, "eventAtMs": at, "machineId": MACHINE, "question": words})
}

/// The same text with some members changed. `null` takes a member out.
pub fn with(text: &Value, changes: Value) -> Value {
    let mut text = text.clone();
    let members = text.as_object_mut().unwrap();
    for (name, value) in changes.as_object().unwrap() {
        if value.is_null() {
            members.remove(name);
        } else {
            members.insert(name.clone(), value.clone());
        }
    }
    text
}

pub struct Shown {
    pub tag: String,
    pub group: phone_alerts::Group,
    pub title: String,
    pub text: String,
    pub public_text: &'static str,
    pub fonso: Option<phone_merge::FonsoId>,
    pub face: Option<String>,
    pub ticket: Option<phone_alerts::Ticket>,
    pub target: Option<phone_alerts::Target>,
    pub timeout: Option<i64>,
    pub quiet: bool,
    pub not_opened: Option<phone_alerts::NotOpened>,
}

#[track_caller]
pub fn shown(action: Action) -> Shown {
    match action {
        Action::Show(show) => Shown {
            title: english(&show.title),
            text: english(&show.text),
            public_text: public_english(&show.public_text),
            tag: show.tag,
            group: show.group,
            fonso: show.fonso,
            face: show.face,
            ticket: show.ticket,
            target: show.target,
            timeout: show.timeout,
            quiet: show.quiet,
            not_opened: show.not_opened,
        },
        other => panic!("{other:?}"),
    }
}

#[track_caller]
pub fn nothing(action: Action) -> Why {
    match action {
        Action::Nothing(why) => why,
        other => panic!("{other:?}"),
    }
}

pub fn fixture(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// A recorded text with the id and the outer kind that it was sent with.
pub struct Sample {
    pub name: String,
    pub outer: String,
    pub id: String,
    pub text: Value,
}

/// All texts that prefrontal has recorded.
pub fn samples() -> Vec<Sample> {
    let mut samples = Vec::new();
    let mut add = |name: String, outer: &str, id: &str, text: &Value| {
        samples.push(Sample {
            name,
            outer: outer.into(),
            id: id.into(),
            text: text.clone(),
        });
    };
    for name in PLAIN {
        let text = fixture(&format!("push-plaintext-v1/{name}.json"));
        let kind = text["kind"].as_str().unwrap();
        // The folder has no ids and says the outer kinds only in its README.
        let outer = match kind {
            "elicitation" | "review_reply" => "delivery",
            "ask_resolved" => "resolved",
            kind => kind,
        };
        let id = (["notificationId", "askId", "elicitationId", "reviewId"].iter())
            .find_map(|name| text[*name].as_str().map(String::from))
            .unwrap_or_else(|| format!("{}:{}", text["roomId"].as_str().unwrap(), text["postSeq"]));
        add(name.into(), outer, &id, &text);
    }
    for name in SCOPED {
        let case = fixture(&format!("elicitation-push-scope-v1/{name}.json"));
        let text = &case["plaintext"];
        let outer = if text["kind"] == "retraction" {
            "retraction"
        } else {
            "delivery"
        };
        add(
            name.into(),
            outer,
            case["collapse_id"].as_str().unwrap(),
            text,
        );
    }
    for file in [
        "user-notice-push-v1/user-notice-push-samples.json",
        "agent-message-push-v1/agent-message-push-samples.json",
    ] {
        for case in fixture(file).as_array().unwrap() {
            if let Some(sent) = case["submit"]["params"].as_object() {
                add(
                    case["tag"].as_str().unwrap().into(),
                    sent["kind"].as_str().unwrap(),
                    sent["collapse_id"].as_str().unwrap(),
                    &case["plaintext"],
                );
            }
        }
    }
    for case in fixture("push-confirmation-waiting-v1/samples.json")
        .as_array()
        .unwrap()
    {
        for submit in case["submits"].as_array().unwrap() {
            let sent = &submit["submit"]["params"];
            add(
                format!("confirmation {}", case["tag"].as_str().unwrap()),
                sent["kind"].as_str().unwrap(),
                sent["collapse_id"].as_str().unwrap(),
                &submit["plaintext"],
            );
        }
    }
    samples
}

const PLAIN: [&str; 26] = [
    "ask-delivery",
    "ask-delivery-question",
    "ask-delivery-question-cut",
    "ask-delivery-no-question",
    "ask-delivery-question-over-budget",
    "ask-delivery-unresolved",
    "ask-thread-update",
    "ask-resolved",
    "ask-retraction",
    "elicitation-delivery",
    "elicitation-retraction",
    "card-consent-delivery",
    "card-secret-use-delivery",
    "card-quiet-delivery",
    "card-sandbox-escape-worker-delivery",
    "card-sandbox-escape-head-delivery",
    "card-retraction",
    "card-round-0-delivery",
    "card-round-0-retraction",
    "card-round-1-delivery",
    "card-round-1-retraction",
    "review-reply-one-note",
    "review-reply-multi-note",
    "room-mention",
    "room-mention-floor",
    "room-mention-unregistered",
];

const SCOPED: [&str; 9] = [
    "scoped-delivery",
    "scoped-retraction",
    "shared-a-delivery",
    "shared-a-retraction",
    "shared-b-delivery",
    "shared-b-retraction",
    "unscoped-delivery",
    "unscoped-retraction",
    "long-card-delivery",
];

/// Random numbers that are the same in each run.
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }
}
