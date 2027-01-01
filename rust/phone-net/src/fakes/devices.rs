//! New devices, removals and links at the [`FakeService`]: the lists, the questions to be signed, the answers, and the notices.
//!
//! It keeps to the rules of the service's contract that a phone can feel:
//!
//! - **An answer counts once.** The same answer again gets the stored reply once more, also after its question has run out.
//! - A question lives for a while, see [`FakeService::questions_live`].
//! - A signature is checked with the key that the phone has registered. For each signature there's a second one that is right, too,
//!   and only the one with the smaller number `s` is taken.
//! - **A notice without a receipt comes again** with the next connection, in the state that its request has by then.
//!
//! The requests are made from recorded ones, with keys, names and ids of their own.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cortexkit_fed_client::approvals::{EnrollmentView, PhoneRegistration, RemovalView};
use fed_core::identity::{CloudSigner as _, DeviceKeypair};
use fed_core::rdv::ClientMessage;
use fed_core::rdv::approval_key::{P256PublicKey, P256Signature};
use fed_core::rdv::approval_wire::{
    ActionChallenge, EnrollmentResult, MergeChallenge, MergeResult, MergeView,
    RegistrationChallenge, RemovalChallenge, RemovalResult, fingerprint_code,
};
use fed_core::rdv::device_approval::{
    Approval, ApprovalAction, Challenge, DeviceId, MergeCancel, Predecessor, Removal,
    RemovalAction, Transcript,
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::account::{Asked, NONCE, Refused, Said, read_body, said};
use super::service::{ACCOUNT, FAR_AHEAD, FakeService, ServiceSeen, State};
use crate::computer::lock;

/// The recorded requests and answers of the real service.
const RECORDED: &str =
    include_str!("../../../phone-devices/fixtures/device-approval-phone/routes.json");

/// What each answer about a question says as the time of the service. Only the span to the end of the question counts.
pub(super) const NOW: &str = "Wed, 23 Dec 2026 10:00:00 GMT";
const NOW_MS: u64 = 1_798_020_000_000;
/// So long a question lives at the real service.
const LIFE: Duration = Duration::from_secs(300);
/// The word with which a phone says that it stores the notices.
pub(super) const STORES_NOTICES: &str = "device-approval-v1";

/// Something that waits for an answer, as the person at the other device knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    /// The id of the request.
    pub id: String,
    /// The 12 digits that the other device shows. Empty for two accounts that are being linked.
    pub code: String,
    /// The id of the notice about it.
    pub notice: String,
}

enum View {
    Device(EnrollmentView),
    Removal(RemovalView),
    Link(MergeView),
}

struct Request {
    view: View,
    notice: String,
    /// The version for which the receipt has come.
    receipt: u64,
}

/// A question that a phone may sign.
struct Question {
    about: About,
    /// The phone that has asked for it.
    phone: String,
    line: Transcript,
    until: Instant,
    /// The answer that was given to it, and what the service has said.
    settled: Option<(Vec<u8>, Said)>,
}

enum About {
    Key {
        registration: PhoneRegistration,
        device_line: Transcript,
    },
    /// The request, the operation, and the version of the request at that time.
    Request(String, String, u64),
}

/// What the service knows of new devices, of removals and of who may answer.
#[derive(Default)]
pub(super) struct Approvals {
    requests: Vec<Request>,
    keys: HashMap<String, PhoneRegistration>,
    questions: HashMap<String, Question>,
    capabilities: HashMap<String, Vec<String>>,
    life: Option<Duration>,
    loses_receipts: bool,
    last_number: u64,
}

impl FakeService {
    /// Somebody signs in on a new device with this name, which has to be approved.
    pub fn somebody_joins(&self, name: &str) -> Waiting {
        let mut view: EnrollmentView = recorded("cancel");
        let [x25519, ed25519] = new_keys();
        (view.fingerprint, _) = fingerprint(&x25519, &ed25519);
        view.device_id.clone_from(&x25519);
        view.x25519_pubkey_hex = Some(x25519);
        view.ed25519_pubkey_hex = ed25519;
        name.clone_into(&mut view.device_name);
        self.is_asked(|id| {
            view.enrollment_id = id;
            view.account = ACCOUNT.to_owned();
            View::Device(view)
        })
    }

    /// Somebody wants to remove the device with this name.
    pub fn somebody_removes(&self, name: &str) -> Waiting {
        let mut view: RemovalView = recorded("removalAuthorize");
        let [x25519, ed25519] = new_keys();
        (view.target_approval_fingerprint, _) = fingerprint(&x25519, &ed25519);
        view.target_device_id.clone_from(&x25519);
        view.x25519_pubkey_hex = Some(x25519);
        view.ed25519_pubkey_hex = ed25519;
        name.clone_into(&mut view.device_name);
        "revoke".clone_into(&mut view.kind);
        self.is_asked(|id| {
            view.removal_id = id;
            view.account = ACCOUNT.to_owned();
            View::Removal(view)
        })
    }

    /// Somebody links this account with another one.
    pub fn somebody_links(&self) -> Waiting {
        self.is_asked(|id| {
            View::Link(MergeView {
                merge_id: id,
                primary_account: ACCOUNT.to_owned(),
                primary_lifecycle_generation: "0".to_owned(),
                secondary_account: "01JFAKE0THER00000000000000".to_owned(),
                secondary_lifecycle_generation: "0".to_owned(),
                state: "pending".to_owned(),
                state_version: "1".to_owned(),
                created_at_ms: NOW_MS.to_string(),
                execute_after_ms: FAR_AHEAD.to_owned(),
                automatic_hold: None,
                owner_fenced: false,
                external_cleanup_pending: false,
            })
        })
    }

    fn is_asked(&self, view: impl FnOnce(String) -> View) -> Waiting {
        let state = &mut *lock(&self.0.state);
        let request = Request {
            view: view(state.approvals.id("REQ")),
            notice: state.approvals.id("NTC"),
            receipt: 0,
        };
        let waiting = Waiting {
            id: request.view.id().to_owned(),
            code: request.view.code(),
            notice: request.notice.clone(),
        };
        state.tell_capable(&request.payload());
        state.approvals.requests.push(request);
        waiting
    }

    /// Another device has decided this request, or its time has come: it's in this state now.
    pub fn becomes(&self, id: &str, state: &str) {
        let its = &mut *lock(&self.0.state);
        its.change(id, |view| view.becomes(state));
    }

    /// Something about this request is different now, and it still waits: the account holds it back.
    pub fn holds(&self, id: &str) {
        let state = &mut *lock(&self.0.state);
        state.change(id, View::is_held);
    }

    /// Every request that there ever was, with its state and its version. Each answer that counts makes the version one higher.
    pub fn requests(&self) -> Vec<(String, String, u64)> {
        let state = lock(&self.0.state);
        let all = state.approvals.requests.iter().map(|its| {
            let (state, version) = its.view.state();
            (its.view.id().to_owned(), state.to_owned(), version)
        });
        all.collect()
    }

    /// This phone has registered this approval key, long ago.
    pub fn knows_key(
        &self,
        phone: fed_core::identity::PublicKey,
        key: &P256PublicKey,
    ) -> PhoneRegistration {
        let approvals = &mut lock(&self.0.state).approvals;
        let registration = approvals.registration(&phone.to_hex(), key.to_hex());
        (approvals.keys).insert(phone.to_hex(), registration.clone());
        registration
    }

    /// The approval key that this phone has registered.
    pub fn key_of(&self, phone: fed_core::identity::PublicKey) -> Option<PhoneRegistration> {
        let state = lock(&self.0.state);
        state.approvals.keys.get(&phone.to_hex()).cloned()
    }

    /// Questions that are asked for from now on are good for so long. A phone learns it from the answer.
    pub fn questions_live(&self, life: Duration) {
        lock(&self.0.state).approvals.life = Some(life);
    }

    /// Receipts for notices get lost from now on, or arrive again.
    pub fn loses_receipts(&self, loses: bool) {
        lock(&self.0.state).approvals.loses_receipts = loses;
    }

    /// The abilities that this phone has announced.
    pub fn capabilities(&self, phone: fed_core::identity::PublicKey) -> Vec<String> {
        lock(&self.0.state).approvals.capabilities(&phone.to_hex())
    }

    /// Something signed, whatever it is, for every phone that is connected.
    pub fn says(&self, payload: &Value) {
        lock(&self.0.state).tell(payload);
    }
}

impl State {
    fn change(&mut self, id: &str, change: impl FnOnce(&mut View)) {
        let all = &mut self.approvals.requests;
        let its = all.iter_mut().find(|its| its.view.id() == id);
        let its = its.expect("somebody has asked for it");
        change(&mut its.view);
        let payload = its.payload();
        self.tell_capable(&payload);
    }

    /// What a phone gets behind the list with each new connection: every notice in its newest state for which there is no
    /// receipt.
    pub fn open_notices(&self, phone: &str) -> Vec<Value> {
        if !self.approvals.stores_notices(phone) {
            return Vec::new();
        }
        let is_open = |its: &&Request| its.receipt < its.view.state().1;
        let open = self.approvals.requests.iter().filter(is_open);
        open.map(Request::payload).collect()
    }

    /// Answers a request about new devices, removals or the approval key.
    pub fn approves(&mut self, asked: &Asked, phone: &str) -> Result<Said, Refused> {
        let signing_key = (self.signing_key(phone)).ok_or((401, "auth_failed"))?;
        let number = asked.number.as_deref().unwrap_or_default();
        let approvals = &mut self.approvals;
        let said = match asked.route.as_str() {
            "device/approvals" => Ok(approvals.devices()),
            "device/removals" => Ok(approvals.removals()),
            // One of them, whatever became of it.
            "device/merges" if !number.is_empty() => match approvals.request(number)? {
                View::Link(view) => said(&MergeResult {
                    merge: view.clone(),
                }),
                _ => Err((404, "merge_not_found")),
            },
            "device/merges" => Ok(approvals.links()),
            "device-action-keys/challenge" => approvals.asks_for_key(phone, &asked.body),
            "device/approvals/challenge"
            | "device/removals/challenge"
            | "device/merges/challenge" => approvals.asks(phone, number, &asked.body),
            "device-action-keys/register"
            | "device/approvals/approve"
            | "device/approvals/cancel"
            | "device/removals/authorize"
            | "device/removals/cancel"
            | "device/merges/cancel" => {
                approvals
                    .settles(asked, &signing_key)
                    .map(|(said, changed)| {
                        if let Some(payload) = changed {
                            self.tell_capable(&payload);
                        }
                        said
                    })
            }
            _ => Err((404, "not_found")),
        };
        // Each list has a word of its own for what it doesn't have.
        said.map_err(|refused| match refused {
            (404, _) if asked.route.starts_with("device/removals") => (404, "removal_not_found"),
            (404, _) if asked.route.starts_with("device/merges") => (404, "merge_not_found"),
            refused => refused,
        })
    }

    /// A phone has announced what it can do.
    pub fn announces(&mut self, phone: &str, body: &[u8]) -> Result<Said, Refused> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Update {
            capabilities: Vec<String>,
        }
        let update: Update = read_body(body)?;
        fed_core::rdv::validate_capabilities(&update.capabilities)
            .map_err(|_| (400, "bad_request"))?;
        (self.approvals.capabilities).insert(phone.to_owned(), update.capabilities);
        Ok((200, json!({ "ok": true }).to_string()))
    }

    /// Takes the receipt for a notice.
    pub fn takes_receipt(&mut self, message: &ClientMessage) -> Option<ServiceSeen> {
        let (notice, version) = match message {
            ClientMessage::DeviceApprovalAck(ack) => (&ack.notice_id, &ack.state_version),
            ClientMessage::DeviceRemovalAck(ack) => (&ack.notice_id, &ack.state_version),
            ClientMessage::DeviceMergeAck(ack) => (&ack.notice_id, &ack.state_version),
            ClientMessage::AccountDeletionAck(ack) => (&ack.notice_id, &ack.state_version),
            // It has no versions: an end is a notice of its own.
            ClientMessage::ComputerAddedAck(ack) => {
                return Some(ServiceSeen::Receipt(ack.notice_id.clone(), 0));
            }
            _ => return None,
        };
        let version = version.parse().ok()?;
        if self.approvals.loses_receipts {
            return Some(ServiceSeen::ReceiptLost(notice.clone(), version));
        }
        if self.deletion_has_its_receipt(notice) {
            return Some(ServiceSeen::Receipt(notice.clone(), version));
        }
        let mut all = self.approvals.requests.iter_mut();
        let its = all.find(|its| its.notice == *notice)?;
        its.receipt = its.receipt.max(version);
        Some(ServiceSeen::Receipt(notice.clone(), version))
    }
}

impl Approvals {
    /// A new id. All of the service's have this form.
    pub fn id(&mut self, kind: &str) -> String {
        self.last_number += 1;
        format!("01J{kind}{:020}", self.last_number)
    }

    /// The approval key that this phone has registered.
    pub fn key_of(&self, phone: &str) -> Option<&PhoneRegistration> {
        self.keys.get(phone)
    }

    pub fn capabilities(&self, phone: &str) -> Vec<String> {
        self.capabilities.get(phone).cloned().unwrap_or_default()
    }

    /// What a phone can do as it has said at its enrollment.
    pub fn joins_with(&mut self, phone: String, capabilities: Vec<String>) {
        self.capabilities.insert(phone, capabilities);
    }

    pub fn stores_notices(&self, phone: &str) -> bool {
        self.knows(phone, STORES_NOTICES)
    }

    /// Whether this phone has announced this word.
    pub fn knows(&self, phone: &str, word: &str) -> bool {
        let has = |its: &Vec<String>| its.iter().any(|its| its == word);
        self.capabilities.get(phone).is_some_and(has)
    }

    /// Only what waits. What was decided just leaves this list.
    fn devices(&self) -> Said {
        let all = self.requests.iter().filter_map(|its| match &its.view {
            View::Device(view) if view.state == "pending" => Some(view),
            _ => None,
        });
        let said = json!({ "enrollments": all.collect::<Vec<_>>(), "cursor": null });
        (200, said.to_string())
    }

    /// This one keeps those that were decided, too.
    fn removals(&self) -> Said {
        let all = self.requests.iter().filter_map(|its| match &its.view {
            View::Removal(view) => Some(view),
            _ => None,
        });
        let said = json!({ "removals": all.collect::<Vec<_>>(), "cursor": null });
        (200, said.to_string())
    }

    /// Only what waits, as with the devices.
    fn links(&self) -> Said {
        let all = self.requests.iter().filter_map(|its| match &its.view {
            View::Link(view) if view.state == "pending" => Some(view),
            _ => None,
        });
        let said = json!({ "merges": all.collect::<Vec<_>>(), "cursor": null });
        (200, said.to_string())
    }

    fn registration(&mut self, phone: &str, key: String) -> PhoneRegistration {
        PhoneRegistration {
            account: ACCOUNT.to_owned(),
            lifecycle_generation: "0".to_owned(),
            device_id: phone.to_owned(),
            approval_generation: "1".to_owned(),
            phone_key_id: self.id("KEY"),
            p256_pubkey_hex: key,
        }
    }

    /// How long a question is good.
    pub fn life(&self) -> Duration {
        self.life.unwrap_or(LIFE)
    }

    fn asks_for_key(&mut self, phone: &str, body: &[u8]) -> Result<Said, Refused> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Start {
            p256_pubkey_hex: String,
        }
        let start: Start = read_body(body)?;
        let key: P256PublicKey =
            (start.p256_pubkey_hex.parse()).map_err(|_| (400, "invalid_request"))?;
        let registration = match self.keys.get(phone) {
            Some(known) if known.p256_pubkey_hex != start.p256_pubkey_hex => {
                return Err((409, "phone_action_key_conflict"));
            }
            Some(known) => known.clone(),
            None => self.registration(phone, start.p256_pubkey_hex),
        };
        let challenge = RegistrationChallenge {
            account: registration.account.clone(),
            lifecycle_generation: registration.lifecycle_generation.clone(),
            challenge_id: self.id("ASK"),
            nonce: URL_SAFE_NO_PAD.encode(NONCE),
            expires_at_ms: self.expires_at_ms(),
            device_id: registration.device_id.clone(),
            approval_generation: registration.approval_generation.clone(),
            phone_key_id: registration.phone_key_id.clone(),
            p256_pubkey_hex: registration.p256_pubkey_hex.clone(),
        };
        let lines = challenge.build(ACCOUNT, phone, &key);
        let lines = lines.map_err(|_| (400, "invalid_request"))?;
        let about = About::Key {
            registration,
            device_line: lines.device,
        };
        let id = challenge.challenge_id.clone();
        self.has_asked(id, phone, about, lines.approval_key);
        said(&challenge)
    }

    /// Gives a phone the question about one request.
    fn asks(&mut self, phone: &str, id: &str, body: &[u8]) -> Result<Said, Refused> {
        let registration = self.keys.get(phone).cloned();
        let registration = registration.ok_or((403, "device_approval_required"))?;
        let question = Challenge {
            id: self.id("ASK").parse().expect("it has the form"),
            nonce: URL_SAFE_NO_PAD
                .encode(NONCE)
                .parse()
                .expect("it has the form"),
            expires_at_ms: self.expires_at_ms().parse().expect("it's a number"),
        };
        let challenge_id = format!("01JASK{:020}", self.last_number);
        let expires_at_ms = self.expires_at_ms();
        let (action, line, said) = match self.request(id)? {
            View::Device(view) => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Wants {
                    action: String,
                    target_roster: String,
                    target_approval_fingerprint: String,
                    enrollment_version: String,
                }
                let wants: Wants = read_body(body)?;
                match view.state.as_str() {
                    "pending" => {}
                    "active" => return Err((409, "enrollment_already_active")),
                    _ => return Err((409, "enrollment_cancelled")),
                }
                if wants.target_roster != view.roster
                    || wants.target_approval_fingerprint != view.fingerprint
                    || wants.enrollment_version != view.state_version
                {
                    return Err((400, "invalid_request"));
                }
                let line = line_for_device(view, &wants.action, &registration, question);
                let line = line.ok_or((400, "invalid_request"))?;
                let challenge = ActionChallenge {
                    challenge_id: challenge_id.clone(),
                    nonce: URL_SAFE_NO_PAD.encode(NONCE),
                    expires_at_ms,
                    account: view.account.clone(),
                    lifecycle_generation: registration.lifecycle_generation,
                    enrollment_id: view.enrollment_id.clone(),
                    enrollment_version: view.state_version.clone(),
                    action: wants.action.clone(),
                    target_roster: view.roster.clone(),
                    target_device_id: view.device_id.clone(),
                    target_approval_fingerprint: view.fingerprint.clone(),
                    ed25519_pubkey_hex: view.ed25519_pubkey_hex.clone(),
                    x25519_pubkey_hex: view.x25519_pubkey_hex.clone(),
                    approver_roster: "rendezvous".to_owned(),
                    approver_device_id: registration.device_id,
                    approver_generation: registration.approval_generation,
                    actor_key_id: registration.phone_key_id,
                    predecessor: None,
                    machine: None,
                    transcript: line.as_str().to_owned(),
                };
                (wants.action, line, said(&challenge)?)
            }
            View::Removal(view) => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Wants {
                    action: String,
                    removal_version: String,
                    target_approval_fingerprint: String,
                }
                let wants: Wants = read_body(body)?;
                if view.state != "pending" {
                    return Err((409, "removal_already_decided"));
                }
                if wants.target_approval_fingerprint != view.target_approval_fingerprint
                    || wants.removal_version != view.state_version
                {
                    return Err((400, "invalid_request"));
                }
                let line = line_for_removal(view, &wants.action, &registration, question);
                let line = line.ok_or((400, "invalid_request"))?;
                let challenge = RemovalChallenge {
                    challenge_id: challenge_id.clone(),
                    nonce: URL_SAFE_NO_PAD.encode(NONCE),
                    expires_at_ms,
                    account: view.account.clone(),
                    lifecycle_generation: registration.lifecycle_generation,
                    removal_id: view.removal_id.clone(),
                    removal_version: view.state_version.clone(),
                    action: wants.action.clone(),
                    kind: view.kind.clone(),
                    target_roster: view.target_roster.clone(),
                    target_device_id: view.target_device_id.clone(),
                    target_approval_generation: view.target_approval_generation.clone(),
                    target_approval_fingerprint: view.target_approval_fingerprint.clone(),
                    ed25519_pubkey_hex: view.ed25519_pubkey_hex.clone(),
                    x25519_pubkey_hex: view.x25519_pubkey_hex.clone(),
                    actor_roster: "rendezvous".to_owned(),
                    actor_device_id: registration.device_id,
                    actor_approval_generation: registration.approval_generation,
                    actor_key_id: registration.phone_key_id,
                    transcript: line.as_str().to_owned(),
                };
                (wants.action, line, said(&challenge)?)
            }
            View::Link(view) => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Wants {
                    merge_version: String,
                }
                let wants: Wants = read_body(body)?;
                if view.state != "pending" {
                    // The service says the same whether it was stopped or has happened.
                    return Err((409, "merge_already_committed"));
                }
                if wants.merge_version != view.state_version {
                    return Err((400, "invalid_request"));
                }
                let line = line_for_link(view, &registration, question);
                let line = line.ok_or((400, "invalid_request"))?;
                let challenge = MergeChallenge {
                    challenge_id: challenge_id.clone(),
                    nonce: URL_SAFE_NO_PAD.encode(NONCE),
                    expires_at_ms,
                    merge_id: view.merge_id.clone(),
                    merge_version: view.state_version.clone(),
                    primary_account: view.primary_account.clone(),
                    primary_lifecycle_generation: view.primary_lifecycle_generation.clone(),
                    secondary_account: view.secondary_account.clone(),
                    secondary_lifecycle_generation: view.secondary_lifecycle_generation.clone(),
                    actor_account: registration.account,
                    actor_roster: "rendezvous".to_owned(),
                    actor_device_id: registration.device_id,
                    actor_approval_generation: registration.approval_generation,
                    actor_key_id: registration.phone_key_id,
                    transcript: line.as_str().to_owned(),
                };
                ("cancel".to_owned(), line, said(&challenge)?)
            }
        };
        let version = self.request(id)?.state().1;
        let about = About::Request(id.to_owned(), action, version);
        self.has_asked(challenge_id, phone, about, line);
        Ok(said)
    }

    pub fn expires_at_ms(&self) -> String {
        let life = u64::try_from(self.life().as_millis()).expect("it's a short time");
        (NOW_MS + life).to_string()
    }

    fn has_asked(&mut self, id: String, phone: &str, about: About, line: Transcript) {
        let question = Question {
            about,
            phone: phone.to_owned(),
            line,
            until: Instant::now() + self.life(),
            settled: None,
        };
        self.questions.insert(id, question);
    }

    fn request(&self, id: &str) -> Result<&View, Refused> {
        let its = self.requests.iter().find(|its| its.view.id() == id);
        its.map(|its| &its.view)
            .ok_or((404, "enrollment_not_found"))
    }

    /// Takes a signed answer. Returns what is said to it, and the notice about what has changed.
    fn settles(
        &mut self,
        asked: &Asked,
        signing_key: &str,
    ) -> Result<(Said, Option<Value>), Refused> {
        #[derive(Deserialize)]
        struct Named {
            challenge_id: String,
        }
        let named: Named = read_body(&asked.body)?;
        let question = self.questions.get_mut(&named.challenge_id);
        let question = question.ok_or((409, "challenge_spent"))?;
        // Looked at before anything else: this is what makes it safe to send an answer twice.
        if let Some((answer, said)) = &question.settled {
            return if *answer == asked.body {
                Ok((said.clone(), None))
            } else {
                Err((409, "challenge_spent"))
            };
        }
        if question.until <= Instant::now() {
            return Err((409, "challenge_expired"));
        }
        let (said, changed) = match &question.about {
            About::Key {
                registration,
                device_line,
            } => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Proofs {
                    #[serde(rename = "challenge_id")]
                    _challenge_id: String,
                    ed25519_sig_hex: String,
                    p256_sig_hex: String,
                }
                let proofs: Proofs = read_body(&asked.body)?;
                let is_right =
                    is_signed_by_device(device_line, signing_key, &proofs.ed25519_sig_hex)
                        && is_signed(
                            &question.line,
                            &registration.p256_pubkey_hex,
                            &proofs.p256_sig_hex,
                        );
                if !is_right {
                    return Err((401, "signature_invalid"));
                }
                (self.keys).insert(question.phone.clone(), registration.clone());
                (said(registration)?, None)
            }
            About::Request(id, action, version) => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Proof {
                    #[serde(rename = "challenge_id")]
                    _challenge_id: String,
                    signature: String,
                }
                let proof: Proof = read_body(&asked.body)?;
                let is_its = asked.number.as_deref() == Some(id)
                    && asked.route.rsplit('/').next() == Some(action);
                if !is_its {
                    return Err((400, "invalid_request"));
                }
                let key = self.keys.get(&question.phone);
                let key = key.ok_or((403, "device_approval_required"))?;
                if !is_signed(&question.line, &key.p256_pubkey_hex, &proof.signature) {
                    return Err((401, "signature_invalid"));
                }
                let its = self.requests.iter_mut().find(|its| its.view.id() == id);
                let its = its.ok_or((404, "enrollment_not_found"))?;
                if its.view.state() != ("pending", *version) {
                    return Err((409, its.view.already_decided()));
                }
                let state = its.view.after(action);
                its.view.becomes(state);
                (its.view.said()?, Some(its.payload()))
            }
        };
        question.settled = Some((asked.body.clone(), said.clone()));
        Ok((said, changed))
    }
}

impl Request {
    /// The notice about the state that it has now, with the same id for all of them.
    fn payload(&self) -> Value {
        let (state, version) = self.view.state();
        let (family, id, field) = match &self.view {
            View::Device(_) => ("approval", "enrollment_id", "enrollment"),
            View::Removal(_) => ("removal", "removal_id", "removal"),
            View::Link(_) => ("merge", "merge_id", "merge"),
        };
        if state == "pending" {
            let mut payload =
                json!({ "type": format!("device_{family}_pending"), "notice_id": self.notice });
            payload[field] = self.view.json();
            return payload;
        }
        let mut payload = json!({
            "type": format!("device_{family}_resolved"), "notice_id": self.notice, "state": state,
            "state_version": version.to_string(),
        });
        payload[id] = self.view.id().into();
        payload
    }
}

impl View {
    fn id(&self) -> &str {
        match self {
            Self::Device(view) => &view.enrollment_id,
            Self::Removal(view) => &view.removal_id,
            Self::Link(view) => &view.merge_id,
        }
    }

    fn json(&self) -> Value {
        let json = match self {
            Self::Device(view) => serde_json::to_value(view),
            Self::Removal(view) => serde_json::to_value(view),
            Self::Link(view) => serde_json::to_value(view),
        };
        json.expect("it can be written")
    }

    fn code(&self) -> String {
        let code = match self {
            Self::Device(view) => view.validate(),
            Self::Removal(view) => view.validate(),
            Self::Link(_) => Ok(String::new()),
        };
        code.expect("it's a good one")
    }

    /// The state and its version.
    fn state(&self) -> (&str, u64) {
        let (state, version) = match self {
            Self::Device(view) => (&view.state, &view.state_version),
            Self::Removal(view) => (&view.state, &view.state_version),
            Self::Link(view) => (&view.state, &view.state_version),
        };
        (state, version.parse().expect("it's a number"))
    }

    fn becomes(&mut self, new: &str) {
        let next = (self.state().1 + 1).to_string();
        let (state, version) = match self {
            Self::Device(view) => (&mut view.state, &mut view.state_version),
            Self::Removal(view) => (&mut view.state, &mut view.state_version),
            Self::Link(view) => (&mut view.state, &mut view.state_version),
        };
        new.clone_into(state);
        *version = next;
    }

    fn is_held(&mut self) {
        let hold = match self {
            Self::Device(view) => &mut view.automatic_hold,
            Self::Removal(view) => &mut view.automatic_hold,
            Self::Link(view) => &mut view.automatic_hold,
        };
        *hold = Some("coverage_incomplete".to_owned());
        self.becomes("pending");
    }

    /// The state to which this answer leads.
    fn after(&self, action: &str) -> &'static str {
        match (self, action) {
            (Self::Device(_), "approve") => "active",
            (Self::Removal(view), "authorize") if view.kind == "rotate-token" => "rotated",
            (Self::Removal(_), "authorize") => "removed",
            _ => "cancelled",
        }
    }

    /// The refusal of an answer that comes after another device's.
    fn already_decided(&self) -> &'static str {
        match self {
            Self::Removal(_) => "removal_already_decided",
            Self::Link(_) => "merge_already_committed",
            Self::Device(_) => "enrollment_conflict",
        }
    }

    fn said(&self) -> Result<Said, Refused> {
        match self {
            Self::Device(view) => said(&EnrollmentResult {
                enrollment: view.clone(),
            }),
            Self::Removal(view) => said(&RemovalResult {
                removal: view.clone(),
            }),
            Self::Link(view) => said(&MergeResult {
                merge: view.clone(),
            }),
        }
    }
}

fn line_for_device(
    view: &EnrollmentView,
    action: &str,
    phone: &PhoneRegistration,
    challenge: Challenge,
) -> Option<Transcript> {
    let approval = Approval {
        account: view.account.parse().ok()?,
        lifecycle_generation: phone.lifecycle_generation.parse().ok()?,
        target: DeviceId::parse(view.roster.parse().ok()?, &view.device_id).ok()?,
        enrollment_id: view.enrollment_id.parse().ok()?,
        enrollment_version: view.state_version.parse().ok()?,
        target_approval_fingerprint: view.fingerprint.parse().ok()?,
        predecessor: Predecessor::Addition,
        approver: phone.device_id.parse().ok()?,
        approver_generation: phone.approval_generation.parse().ok()?,
        actor_key_id: phone.phone_key_id.parse().ok()?,
        challenge,
    };
    let action = match action {
        "approve" => ApprovalAction::Approve,
        "cancel" => ApprovalAction::Cancel,
        _ => return None,
    };
    approval.build(action).ok()
}

pub(super) fn line_for_removal(
    view: &RemovalView,
    action: &str,
    phone: &PhoneRegistration,
    challenge: Challenge,
) -> Option<Transcript> {
    let action = match action {
        "authorize" => RemovalAction::Authorize,
        "cancel" => RemovalAction::Cancel,
        _ => return None,
    };
    let removal = Removal {
        account: view.account.parse().ok()?,
        lifecycle_generation: phone.lifecycle_generation.parse().ok()?,
        removal_id: view.removal_id.parse().ok()?,
        removal_version: view.state_version.parse().ok()?,
        kind: view.kind.parse().ok()?,
        target: DeviceId::parse(view.target_roster.parse().ok()?, &view.target_device_id).ok()?,
        target_approval_generation: view.target_approval_generation.parse().ok()?,
        target_approval_fingerprint: view.target_approval_fingerprint.parse().ok()?,
        actor: phone.device_id.parse().ok()?,
        actor_approval_generation: phone.approval_generation.parse().ok()?,
        actor_key_id: phone.phone_key_id.parse().ok()?,
        challenge,
    };
    removal.build(action).ok()
}

fn line_for_link(
    view: &MergeView,
    phone: &PhoneRegistration,
    challenge: Challenge,
) -> Option<Transcript> {
    let line = MergeCancel {
        merge_id: view.merge_id.parse().ok()?,
        merge_version: view.state_version.parse().ok()?,
        primary_account: view.primary_account.parse().ok()?,
        primary_lifecycle_generation: view.primary_lifecycle_generation.parse().ok()?,
        secondary_account: view.secondary_account.parse().ok()?,
        secondary_lifecycle_generation: view.secondary_lifecycle_generation.parse().ok()?,
        actor_account: phone.account.parse().ok()?,
        actor: phone.device_id.parse().ok()?,
        actor_approval_generation: phone.approval_generation.parse().ok()?,
        phone_key_id: phone.phone_key_id.parse().ok()?,
        challenge,
    };
    Some(line.build())
}

/// The line with which a phone removes itself. The key is `-` when it's the phone's own.
pub(super) fn line_for_own_removal(
    view: &RemovalView,
    key_id: &str,
    challenge: Challenge,
) -> Option<Transcript> {
    let phone = PhoneRegistration {
        account: view.account.clone(),
        lifecycle_generation: "0".to_owned(),
        device_id: view.target_device_id.clone(),
        approval_generation: view.target_approval_generation.clone(),
        phone_key_id: key_id.to_owned(),
        p256_pubkey_hex: String::new(),
    };
    line_for_removal(view, "authorize", &phone, challenge)
}

/// Whether this approval key has signed the line, in the only form that the service takes.
pub(super) fn is_signed(line: &Transcript, key: &str, signature: &str) -> bool {
    let check = || {
        let key: P256PublicKey = key.parse().ok()?;
        let signature: P256Signature = signature.parse().ok()?;
        key.verify(line.as_bytes(), &signature).ok()
    };
    check().is_some()
}

pub(super) fn is_signed_by_device(line: &Transcript, key: &str, signature: &str) -> bool {
    let check = || {
        let key: [u8; 32] = hex::decode(key).ok()?.try_into().ok()?;
        let signature: [u8; 64] = hex::decode(signature).ok()?.try_into().ok()?;
        line.verify_ed25519(&key, &signature).ok()
    };
    check().is_some()
}

/// The request of a recorded exchange with the real service.
pub(super) fn recorded<T: serde::de::DeserializeOwned>(route: &str) -> T {
    let mut all: Value = serde_json::from_str(RECORDED).expect("it's a good file");
    let routes = all["routes"].as_array_mut().expect("it's a list");
    let its = routes.iter_mut().find(|its| its["route"] == route);
    let view = its.expect("it's recorded")["view"].take();
    serde_json::from_value(view).expect("it's one of these")
}

/// The two public keys of a new device.
fn new_keys() -> [String; 2] {
    let keys = DeviceKeypair::generate().expect("the system has random numbers");
    let ed25519 = keys.public_key().expect("a key in memory works");
    [keys.public().to_hex(), hex::encode(ed25519)]
}

pub(super) fn fingerprint(x25519: &str, ed25519: &str) -> (String, String) {
    fingerprint_code("rendezvous", x25519, ed25519, Some(x25519)).expect("the keys are good")
}
