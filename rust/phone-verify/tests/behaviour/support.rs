//! A phone with its machine, a key, and requests as the computers write them. Every name in here is invented.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::canonicalize;
use p256::ecdsa::{Signature, SigningKey, signature::Signer as _};
use phone_approval::phone_signed::{Pairing, PublicKey, Session};
use phone_approval::{Millis, NEW_BUTTONS_WAIT, Now, SignEnd, Signer, SigningHere};
use phone_verify::{
    Action, AnswerEnd, AnswerId, Body, Call, Closed, Event, Said, Sheet, Sign, StatusEnd, StatusId,
    Touch, Verify,
};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

pub const SECOND: Millis = 1_000;
/// The phone's time of day at the start of every test.
pub const REAL: Millis = 1_800_000_000_000;
/// A request has this long, as a real computer gives it.
pub const LASTS: Millis = 290 * SECOND;

pub fn studio() -> String {
    "01".repeat(32)
}

pub fn attic() -> String {
    "02".repeat(32)
}

/// The three facts of this phone's pairing with a computer.
pub fn facts(computer: &str) -> [String; 3] {
    let device = "75877bb41d393b5fb8455ce60ecd8dda".to_owned();
    [computer.to_owned(), device, format!("{}:1", &computer[..8])]
}

pub fn id(number: u64) -> String {
    format!("{number:032x}")
}

/// What a computer calls the request with this id in an alert.
pub fn reference(id: &str) -> String {
    hex(id.as_bytes())[..32].to_owned()
}

pub fn hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn key(number: u8) -> SigningKey {
    SigningKey::from_slice(&[number; 32]).expect("a key")
}

/// The public half in its 65 bytes.
pub fn public(key: &SigningKey) -> PublicKey {
    let bytes = key.verifying_key().to_encoded_point(false);
    PublicKey::new(bytes.as_bytes()).expect("a key")
}

pub fn sign(key: &SigningKey, bytes: &[u8]) -> Vec<u8> {
    let signature: Signature = key.sign(bytes);
    signature.to_der().as_bytes().to_vec()
}

/// With what this phone signs at a computer that has said these facts.
pub fn signs(key: PublicKey, [computer, device, pairing]: &[String; 3]) -> SigningHere {
    let device = Pairing::new(device).expect("a fingerprint");
    let session = Session::new(computer, device, pairing).expect("a session");
    SigningHere::Ready(Box::new(Signer {
        key,
        pairing: None,
        session: Some(session),
    }))
}

/// A request that only this phone got.
pub fn plain(computer: &str, id: &str, summary: &str) -> Value {
    let [computer, device, pairing] = facts(computer);
    json!({
        "request_id": id, "asked_by": "Agents and Projects", "summary": summary,
        "summary_sha256": format!("sha256:{}", hex(summary.as_bytes())),
        "expires_at_ms": REAL + LASTS, "computer": computer, "device_fingerprint": device,
        "pairing_id": pairing,
    })
}

/// A request that went to all devices.
pub fn any(computer: &str, id: &str, summary: &str) -> Value {
    let mut notice = plain(computer, id, summary);
    notice["any_device"] = true.into();
    notice["computer_name"] = "Workshop".into();
    notice["request_ref"] = reference(id).into();
    notice
}

/// A full review with this document. `scope` is `any` or `device`.
pub fn review_of(computer: &str, id: &str, scope: &str, document: Value) -> Value {
    let mut notice = any(computer, id, document["title"].as_str().unwrap_or("Title"));
    let members = notice.as_object_mut().expect("an object");
    members.remove("summary_sha256");
    if scope == "device" {
        members.remove("any_device");
        members.remove("request_ref");
    }
    notice["scope"] = scope.into();
    notice["opened_by"] = "Example App".into();
    notice["remaining_ms"] = LASTS.into();
    let head = json!({
        "format": "operator-review-canonical/v1", "computer_name": notice["computer_name"],
        "asked_by": notice["asked_by"], "opened_by": notice["opened_by"], "request_id": id,
        "expires_at_ms": notice["expires_at_ms"], "summary": notice["summary"], "review": document,
    });
    with_head(notice, &head)
}

/// The notice with this review in it, written as a computer writes it.
pub fn with_head(mut notice: Value, head: &Value) -> Value {
    let bytes = canonicalize(&serde_json::to_vec(head).expect("JSON")).expect("canonical");
    notice["review"] = URL_SAFE_NO_PAD.encode(&bytes).into();
    notice["review_digest"] = hex(&bytes).into();
    notice
}

/// The head of a notice's review.
pub fn head_of(notice: &Value) -> Value {
    let encoded = notice["review"].as_str().expect("a review");
    let bytes = URL_SAFE_NO_PAD.decode(encoded).expect("base64url");
    serde_json::from_slice(&bytes).expect("JSON")
}

pub fn document(title: &str) -> Value {
    json!({
        "format": "operator-review/v1", "title": title,
        "sections": [{"heading": "Lamp", "entries": [
            {"label": "Brightness", "detail": "from 1 to 4"}, {"label": "Color"},
        ]}],
    })
}

pub fn review(computer: &str, id: &str, scope: &str, title: &str) -> Value {
    review_of(computer, id, scope, document(title))
}

/// A phone with its machine and its clock.
pub struct Phone {
    pub verify: Verify,
    pub now: Now,
    pub key: SigningKey,
    /// Everything that was to be done and hasn't been looked at yet.
    pub actions: Vec<Action>,
    /// The newest list of closed requests.
    pub kept: Vec<Closed>,
}

impl Phone {
    pub fn new() -> Self {
        Self::starts(
            Vec::new(),
            Now {
                steady: 0,
                real: REAL,
            },
        )
    }

    pub fn starts(kept: Vec<Closed>, now: Now) -> Self {
        Self {
            verify: Verify::new(kept.clone(), now),
            now,
            key: key(7),
            actions: Vec::new(),
            kept,
        }
    }

    /// A phone whose watch at `studio` is open, with a key.
    pub fn ready() -> Self {
        let mut phone = Self::new();
        phone.connects(&studio(), &["presence-review-v1"]);
        phone
    }

    pub fn does(&mut self, event: Event) {
        let actions = self.verify.handle(event, self.now);
        for action in &actions {
            if let Action::Remember(all) = action {
                self.kept.clone_from(all);
            }
        }
        self.actions.extend(actions);
    }

    /// Lets the time go by, with a tick whenever the machine wants to be woken.
    pub fn passes(&mut self, span: Millis) {
        let until = self.now.steady + span;
        for _ in 0..10_000 {
            let wake = self.verify.wake_at().filter(|at| *at <= until);
            let at = wake.unwrap_or(until).max(self.now.steady);
            self.now.real += at - self.now.steady;
            self.now.steady = at;
            self.does(Event::Tick);
            if self.now.steady == until && self.verify.wake_at().is_none_or(|at| at > until) {
                return;
            }
        }
        panic!("it wants to be woken without an end");
    }

    /// A session, the key and the watch.
    pub fn connects(&mut self, computer: &str, features: &[&str]) {
        self.session(computer, features);
        self.does(Event::Key(
            computer.to_owned(),
            signs(public(&self.key), &facts(computer)),
        ));
        self.watches(computer);
    }

    pub fn session(&mut self, computer: &str, features: &[&str]) {
        self.does(Event::SessionUp {
            computer: computer.to_owned(),
            session: 1,
            features: features.iter().map(|&name| name.to_owned()).collect(),
            offers_watch: true,
        });
    }

    pub fn watch(&self, computer: &str) -> u64 {
        self.verify
            .watch(computer)
            .expect("a watch is wanted")
            .number
    }

    pub fn watches(&mut self, computer: &str) {
        let number = self.watch(computer);
        self.does(Event::WatchOpened(computer.to_owned(), number));
    }

    pub fn loses(&mut self, computer: &str) {
        self.does(Event::SessionDown(computer.to_owned()));
    }

    pub fn hears(&mut self, computer: &str, notice: &Value) {
        let number = self.watch(computer);
        let body = Body(serde_json::to_vec(notice).expect("JSON"));
        self.does(Event::Notice(computer.to_owned(), number, body));
    }

    pub fn hears_the_end(&mut self, computer: &str, id: &str, ended: &str) {
        self.hears(computer, &json!({"request_id": id, "ended": ended}));
    }

    pub fn sheet(&self) -> Sheet {
        self.verify.sheet().expect("a sheet is open")
    }

    /// Touches the open sheet as soon as it can be touched.
    pub fn touches(&mut self, touch: Touch) {
        let sheet = self.sheet();
        let wait = sheet.works_from - self.now.steady;
        if wait > 0 {
            self.passes(wait);
        }
        self.does(Event::Tap(sheet.id, touch));
    }

    /// The bytes that Android is asked to sign now.
    pub fn is_to_sign(&mut self) -> Sign {
        let mut found = self.take().into_iter().filter_map(|action| match action {
            Action::Sign(sign) => Some(sign),
            _ => None,
        });
        let sign = found.next().expect("something is to be signed");
        assert!(found.next().is_none(), "once");
        sign
    }

    /// "Approve", and the person's finger on the phone.
    pub fn approves(&mut self) -> Vec<u8> {
        self.actions.clear();
        self.touches(Touch::Approve);
        let to_sign = self.is_to_sign();
        let signature = sign(&self.key, &to_sign.bytes);
        self.does(Event::Signed(to_sign.id, SignEnd::Signature(signature)));
        to_sign.bytes
    }

    pub fn take(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// The answers that were sent since the last look.
    pub fn sent(&mut self) -> Vec<(AnswerId, Call)> {
        let sent = self.take().into_iter().filter_map(|action| match action {
            Action::Send { id, call, .. } => Some((id, call)),
            _ => None,
        });
        sent.collect()
    }

    pub fn sent_once(&mut self) -> (AnswerId, Value) {
        let sent = self.sent();
        let [(id, call)] = sent.as_slice() else {
            panic!("one answer, not {sent:?}");
        };
        (*id, serde_json::from_str(&call.params).expect("JSON"))
    }

    pub fn asked(&mut self) -> Vec<(StatusId, Call)> {
        let asked = self.take().into_iter().filter_map(|action| match action {
            Action::AskStatus(id, call) => Some((id, call)),
            _ => None,
        });
        asked.collect()
    }

    pub fn said(&mut self) -> Vec<Said> {
        let said = self.take().into_iter().filter_map(|action| match action {
            Action::Say { what, .. } => Some(what),
            _ => None,
        });
        said.collect()
    }

    pub fn is_answered(&mut self, id: AnswerId, end: AnswerEnd) {
        self.does(Event::Answered(id, end));
    }

    pub fn is_told(&mut self, id: StatusId, state: &str) {
        let body = Body(json!({"state": state}).to_string().into_bytes());
        self.does(Event::Status(id, StatusEnd::Replied(body)));
    }
}

pub fn taken() -> AnswerEnd {
    AnswerEnd::Replied(Body(b"{}".to_vec()))
}

pub fn refused(code: &str, reason: Option<&str>) -> AnswerEnd {
    AnswerEnd::Refused {
        code: code.to_owned(),
        detail: reason.map(|reason| json!({"reason": reason}).to_string().into_bytes()),
    }
}

/// As long as a new sheet doesn't take a touch.
pub const NEW: Millis = NEW_BUTTONS_WAIT;

/// A small source of random numbers, the same for the same case on every computer.
pub struct Random(u64);

impl Random {
    pub fn new(case: u64) -> Self {
        Self(case.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// From 0 up to and without `end`.
    pub fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    pub fn one_in(&mut self, count: u64) -> bool {
        self.below(count) == 0
    }

    pub fn of<'a, T>(&mut self, some: &'a [T]) -> &'a T {
        &some[usize::try_from(self.below(some.len() as u64)).expect("small")]
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_VERIFY_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_VERIFY_CASE={} cargo test --offline -p phone-verify {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_VERIFY_CASE") {
        return run(only);
    }
    let count = number("PHONE_VERIFY_CASES").unwrap_or(count);
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let run = &run;
            scope.spawn(move || {
                for case in (first..count).step_by(THREADS as usize) {
                    let repeat = Repeat(test, case);
                    run(case);
                    drop(repeat);
                }
            });
        }
    });
}
