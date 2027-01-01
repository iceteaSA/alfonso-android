//! Loopback routes for a phone removing another device, including a stored answer to the same signed request.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use fed_core::identity::PublicKey;
use fed_core::rdv::approval_wire::{RemovalChallenge, RemovalView};
use fed_core::rdv::device_approval::{Challenge, Transcript};
use fed_core::rdv::device_record::{DeviceRecord, DeviceRecordEnvelope, FedCloudSigningKeyPair};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::account::{Asked, NONCE, Refused, Said, read_body, said};
use super::devices::{fingerprint, is_signed, line_for_removal};
use super::service::{ACCOUNT, FakeService, State, phone_of};
use crate::computer::lock;

const RECORD: &str = "device/record";
const CHALLENGE: &str = "device/removals/other/challenge";
const DECIDE: &str = "device/removals/other";
const FEATURE: &str = "removals-other";
const BAD: Refused = (400, "invalid_request");
const SPENT: Refused = (409, "challenge_spent");
const MISSING: Refused = (404, "target_not_found");
const GONE: Refused = (404, "removal_not_found");
const CHANGED: Refused = (409, "removal_changed");

type Headers = Vec<(String, String)>;

pub(super) fn handles(asked: &Asked) -> bool {
    matches!(
        (asked.method.as_str(), asked.route.as_str()),
        ("GET", RECORD) | ("POST", CHALLENGE | DECIDE)
    )
}

#[derive(Serialize, PartialEq, Eq)]
struct Entry {
    roster: &'static str,
    device_id: String,
}

struct Question {
    actor: String,
    key_id: String,
    line: Transcript,
    until: Instant,
    view: RemovalView,
    enrollment: Option<String>,
    scope: &'static str,
    entries: Vec<Entry>,
    settled: Option<(String, Said, Instant)>,
}

pub(super) struct Removing {
    features: Option<String>,
    machine: bool,
    linked: Vec<String>,
    questions: HashMap<String, Question>,
    challenges: usize,
    submissions: usize,
    decisions: usize,
}

impl Default for Removing {
    fn default() -> Self {
        Self {
            features: Some(FEATURE.to_owned()),
            machine: true,
            linked: Vec::new(),
            questions: HashMap::new(),
            challenges: 0,
            submissions: 0,
            decisions: 0,
        }
    }
}

impl Removing {
    pub fn sees(&mut self, asked: &Asked) {
        match asked.route.as_str() {
            CHALLENGE => self.challenges += 1,
            DECIDE => self.submissions += 1,
            _ => {}
        }
    }

    fn entries(&self, target: &str) -> Vec<Entry> {
        let device = |id: &str| Entry {
            roster: "rendezvous",
            device_id: id.to_owned(),
        };
        let mut entries = vec![device(target)];
        if self.machine {
            entries.push(Entry {
                roster: "machine",
                device_id: "01JFAKEMACH000000000000000".to_owned(),
            });
        }
        entries.extend(self.linked.iter().map(|id| device(id)));
        entries
    }
}

impl FakeService {
    /// What the device record advertises. Without the feature token the removal routes are absent.
    pub fn removal_features(&self, features: Option<&str>) {
        lock(&self.0.state).removing.features = features.map(str::to_owned);
    }

    /// Set the scope and the additional rendezvous entries that go with the target.
    pub fn other_removal_entries(&self, machine: bool, linked: &[PublicKey]) {
        let mut state = lock(&self.0.state);
        state.removing.machine = machine;
        state.removing.linked = linked.iter().copied().map(PublicKey::to_hex).collect();
        state.removing.linked.sort();
    }

    /// Challenge attempts, signed submissions and decisions that counted. Replays do not count twice.
    pub fn other_removal_counts(&self) -> (usize, usize, usize) {
        let state = lock(&self.0.state);
        (
            state.removing.challenges,
            state.removing.submissions,
            state.removing.decisions,
        )
    }
}

impl State {
    pub fn removes_other(&mut self, asked: &Asked) -> (Said, Headers) {
        if let Some(refused) = self.refuses(&asked.bearer) {
            return (refused, Vec::new());
        }
        let result = match (asked.route.as_str(), phone_of(&asked.bearer)) {
            (_, None) => Err((401, "auth_failed")),
            (RECORD, Some(phone)) => self.removal_record(phone),
            (_, Some(_))
                if !self
                    .removing
                    .features
                    .as_deref()
                    .is_some_and(remove_computer::offered) =>
            {
                Err(GONE)
            }
            (CHALLENGE, Some(phone)) => self.other_removal_challenge(phone, &asked.body),
            (DECIDE, Some(phone)) => self
                .decides_other_removal(&phone, &asked.body)
                .map(|answer| (answer, Vec::new())),
            _ => Err(GONE),
        };
        result.unwrap_or_else(|(status, code)| {
            ((status, json!({ "error": code }).to_string()), Vec::new())
        })
    }

    fn removal_record(&self, phone: String) -> Result<(Said, Headers), Refused> {
        let record =
            DeviceRecord::new(ACCOUNT, phone, 0, fed_core::time::now_ms()).map_err(|_| BAD)?;
        let key = FedCloudSigningKeyPair::from_seed("fake-record", [7; 32]);
        let envelope = DeviceRecordEnvelope::sign(record, &key).map_err(|_| BAD)?;
        let headers = self
            .removing
            .features
            .iter()
            .map(|features| ("ck-account-features".to_owned(), features.clone()))
            .collect();
        Ok((said(&envelope)?, headers))
    }

    fn other_removal_challenge(
        &mut self,
        actor: String,
        body: &[u8],
    ) -> Result<(Said, Headers), Refused> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Target {
            target_device_id: String,
        }
        let Target {
            target_device_id: id,
        } = read_body(body)?;
        if id == actor || self.removing.linked.contains(&actor) {
            return Err((409, "removal_self"));
        }
        let target = self
            .devices
            .iter()
            .find(|row| row.key.to_hex() == id)
            .ok_or(MISSING)?;
        if matches!(target.platform, "android" | "ios") {
            return Err((403, "target_not_allowed"));
        }
        let enrollment = target.enrollment.clone();
        let device_name = target.name.clone();
        let platform = target.platform.to_owned();
        let signing_key = target.signing_hex();
        let registration = self
            .approvals
            .key_of(&actor)
            .ok_or((403, "action_key_required"))?
            .clone();
        let now = fed_core::time::now_ms();
        let view = RemovalView {
            removal_id: self.approvals.id("RMV"),
            account: ACCOUNT.to_owned(),
            target_roster: "rendezvous".to_owned(),
            target_device_id: id.clone(),
            target_approval_generation: "1".to_owned(),
            target_approval_fingerprint: fingerprint(&id, &signing_key).0,
            ed25519_pubkey_hex: signing_key,
            x25519_pubkey_hex: Some(id.clone()),
            kind: "revoke".to_owned(),
            device_name,
            platform,
            signin_method: "email".to_owned(),
            created_at_ms: now.to_string(),
            execute_after_ms: (now + 172_800_000).to_string(),
            state: "retiring".to_owned(),
            state_version: "1".to_owned(),
            automatic_hold: None,
            owner_fenced: false,
            external_cleanup_pending: true,
        };
        let challenge_id = self.approvals.id("ASK");
        let nonce = URL_SAFE_NO_PAD.encode(NONCE);
        let expires_at_ms = self.approvals.expires_at_ms();
        let question = Challenge {
            id: challenge_id.parse().map_err(|_| BAD)?,
            nonce: nonce.parse().map_err(|_| BAD)?,
            expires_at_ms: expires_at_ms.parse().map_err(|_| BAD)?,
        };
        let line = line_for_removal(&view, "authorize", &registration, question).ok_or(BAD)?;
        let challenge = RemovalChallenge {
            challenge_id: challenge_id.clone(),
            nonce,
            expires_at_ms,
            account: view.account.clone(),
            lifecycle_generation: registration.lifecycle_generation,
            removal_id: view.removal_id.clone(),
            removal_version: view.state_version.clone(),
            action: "authorize".to_owned(),
            kind: view.kind.clone(),
            target_roster: view.target_roster.clone(),
            target_device_id: id.clone(),
            target_approval_generation: view.target_approval_generation.clone(),
            target_approval_fingerprint: view.target_approval_fingerprint.clone(),
            ed25519_pubkey_hex: view.ed25519_pubkey_hex.clone(),
            x25519_pubkey_hex: view.x25519_pubkey_hex.clone(),
            actor_roster: "rendezvous".to_owned(),
            actor_device_id: actor.clone(),
            actor_approval_generation: registration.approval_generation,
            actor_key_id: registration.phone_key_id.clone(),
            transcript: line.as_str().to_owned(),
        };
        let scope = if self.removing.machine {
            "account"
        } else {
            "entry"
        };
        let entries = self.removing.entries(&id);
        let headers = vec![
            ("ck-removal-scope".to_owned(), scope.to_owned()),
            (
                "ck-removal-entries".to_owned(),
                entries
                    .iter()
                    .map(|entry| format!("{}:{}", entry.roster, entry.device_id))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        ];
        // A new challenge for the pair spends an earlier unsigned one, not a stored decision.
        self.removing.questions.retain(|_, old| {
            old.actor != actor || old.view.target_device_id != id || old.settled.is_some()
        });
        self.removing.questions.insert(
            challenge_id,
            Question {
                actor,
                key_id: registration.phone_key_id,
                line,
                until: Instant::now() + self.approvals.life(),
                view,
                enrollment,
                scope,
                entries,
                settled: None,
            },
        );
        Ok((said(&challenge)?, headers))
    }

    fn decides_other_removal(&mut self, actor: &str, body: &[u8]) -> Result<Said, Refused> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Proof {
            challenge_id: String,
            signature: String,
        }
        let Proof {
            challenge_id,
            signature,
        } = read_body(body)?;
        let question = self
            .removing
            .questions
            .get(&challenge_id)
            .filter(|q| q.actor == actor)
            .ok_or(SPENT)?;
        let registration = self
            .approvals
            .key_of(actor)
            .filter(|key| key.phone_key_id == question.key_id)
            .ok_or((409, "approver_changed"))?;
        let now = Instant::now();
        if let Some((original, answer, at)) = &question.settled {
            return if original == &signature
                && now.duration_since(*at) < Duration::from_secs(86_400)
            {
                Ok(answer.clone())
            } else {
                Err(SPENT)
            };
        }
        if question.until <= now {
            return Err((409, "challenge_expired"));
        }
        if !is_signed(&question.line, &registration.p256_pubkey_hex, &signature) {
            return Err((401, "signature_invalid"));
        }
        let target = self
            .devices
            .iter()
            .find(|row| row.key.to_hex() == question.view.target_device_id)
            .ok_or(CHANGED)?;
        if target.enrollment != question.enrollment
            || target.signing_hex() != question.view.ed25519_pubkey_hex
            || target.platform != question.view.platform
            || self.removing.entries(&question.view.target_device_id) != question.entries
        {
            return Err(CHANGED);
        }
        let question = self
            .removing
            .questions
            .get_mut(&challenge_id)
            .ok_or(SPENT)?;
        let answer = said(
            &json!({"removal": question.view, "scope": question.scope, "entries": question.entries}),
        )?;
        question.settled = Some((signature, answer.clone(), now));
        self.removing.decisions += 1;
        self.devices.retain(|row| {
            !question
                .entries
                .iter()
                .any(|entry| entry.roster == "rendezvous" && entry.device_id == row.key.to_hex())
        });
        self.tell(&self.list());
        Ok(answer)
    }
}
