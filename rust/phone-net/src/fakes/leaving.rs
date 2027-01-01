//! A phone takes itself off the account of the [`FakeService`]: the question that it has to sign, and the signed answer.
//!
//! Neither request has a token, so one that has run out changes nothing. What the real service does and a phone can feel:
//!
//! - It wants the signature of the approval key from a phone that has registered one, and of the phone's own key from any other.
//!   **A phone that asks with the wrong one hears the same as one that isn't there.**
//! - The answer to a signature is given once more to the same request, but only until the question has run out.
//! - Afterwards nothing of the phone is good any more, and its open connection ends.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use fed_core::rdv::approval_wire::{RemovalChallenge, RemovalResult, RemovalView};
use fed_core::rdv::device_approval::{Challenge, Transcript};
use serde::Deserialize;

use super::account::{Asked, NONCE, Refused, Said, read_body, said};
use super::devices::{fingerprint, is_signed, is_signed_by_device, line_for_own_removal, recorded};
use super::service::{ACCOUNT, FakeService, State};
use crate::computer::lock;

const CHALLENGE: &str = "device/removals/self/challenge";
const REMOVAL: &str = "device/removals/self";

/// A question that a phone may sign to leave the account.
struct Question {
    phone: String,
    /// The approval key that has to sign, or `None` for the phone's own.
    approval_key: Option<String>,
    line: Transcript,
    until: Instant,
    view: RemovalView,
    /// The answer that was given to it, and what the service has said.
    settled: Option<(Vec<u8>, Said)>,
}

/// The phones that have left.
#[derive(Default)]
pub(super) struct Leaving {
    questions: HashMap<String, Question>,
    gone: HashSet<String>,
    challenges: usize,
    requests: Vec<Vec<u8>>,
}

impl Leaving {
    /// Counts wire attempts even when the script drops them before they can affect the account.
    pub fn sees(&mut self, asked: &Asked) {
        match asked.route.as_str() {
            CHALLENGE => self.challenges += 1,
            REMOVAL => self.requests.push(asked.body.clone()),
            _ => {}
        }
    }

    /// Whether this phone has left the account.
    pub fn is_gone(&self, phone: &str) -> bool {
        self.gone.contains(phone)
    }
}

impl FakeService {
    /// The number of self-removal challenge attempts and the signed removal bodies, in order.
    pub fn own_removal_requests(&self) -> (usize, Vec<Vec<u8>>) {
        let state = lock(&self.0.state);
        (state.leaving.challenges, state.leaving.requests.clone())
    }

    /// The phones that have taken themselves off the account.
    pub fn has_left(&self, phone: fed_core::identity::PublicKey) -> bool {
        lock(&self.0.state).leaving.is_gone(&phone.to_hex())
    }
}

impl State {
    /// Answers one of the two requests with which a phone leaves.
    pub fn leaves(&mut self, asked: &Asked) -> Result<Said, Refused> {
        if self.is_deleted() {
            return Err((403, "account_deleted"));
        }
        if asked.route == CHALLENGE {
            self.asks_whoever_leaves(&asked.body)
        } else {
            self.lets_go(&asked.body)
        }
    }

    fn asks_whoever_leaves(&mut self, body: &[u8]) -> Result<Said, Refused> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wants {
            account: String,
            target_roster: String,
            target_device_id: String,
            actor_key_id: String,
            kind: String,
        }
        const NOT_THERE: Refused = (404, "removal_not_found");
        const BAD: Refused = (400, "invalid_request");
        let wants: Wants = read_body(body)?;
        if wants.account != ACCOUNT || wants.target_roster != "rendezvous" || wants.kind != "revoke"
        {
            return Err(BAD);
        }
        if self.is_removed() {
            return Err(NOT_THERE);
        }
        let phone = wants.target_device_id;
        let signing_key = self.signing_key(&phone).ok_or(NOT_THERE)?;
        let registration = self.approvals.key_of(&phone);
        let key_id = registration.map_or("-", |its| &its.phone_key_id);
        if wants.actor_key_id != key_id {
            return Err(NOT_THERE);
        }
        let approval_key = registration.map(|its| its.p256_pubkey_hex.clone());

        let mut view: RemovalView = recorded("removalAuthorize");
        (view.target_approval_fingerprint, _) = fingerprint(&phone, &signing_key);
        view.account = ACCOUNT.to_owned();
        view.removal_id = self.approvals.id("GNE");
        view.target_device_id.clone_from(&phone);
        view.target_approval_generation = "1".to_owned();
        view.x25519_pubkey_hex = Some(phone.clone());
        view.ed25519_pubkey_hex = signing_key;
        view.kind = wants.kind;
        "1".clone_into(&mut view.state_version);

        let challenge_id = self.approvals.id("ASK");
        let expires_at_ms = self.approvals.expires_at_ms();
        let question = Challenge {
            id: challenge_id.parse().map_err(|_| BAD)?,
            nonce: URL_SAFE_NO_PAD.encode(NONCE).parse().map_err(|_| BAD)?,
            expires_at_ms: expires_at_ms.parse().map_err(|_| BAD)?,
        };
        let line = line_for_own_removal(&view, &wants.actor_key_id, question).ok_or(BAD)?;
        let challenge = RemovalChallenge {
            challenge_id: challenge_id.clone(),
            nonce: URL_SAFE_NO_PAD.encode(NONCE),
            expires_at_ms,
            account: view.account.clone(),
            lifecycle_generation: "0".to_owned(),
            removal_id: view.removal_id.clone(),
            removal_version: view.state_version.clone(),
            action: "authorize".to_owned(),
            kind: view.kind.clone(),
            target_roster: view.target_roster.clone(),
            target_device_id: phone.clone(),
            target_approval_generation: view.target_approval_generation.clone(),
            target_approval_fingerprint: view.target_approval_fingerprint.clone(),
            ed25519_pubkey_hex: view.ed25519_pubkey_hex.clone(),
            x25519_pubkey_hex: view.x25519_pubkey_hex.clone(),
            actor_roster: "rendezvous".to_owned(),
            actor_device_id: phone.clone(),
            actor_approval_generation: view.target_approval_generation.clone(),
            actor_key_id: wants.actor_key_id,
            transcript: line.as_str().to_owned(),
        };
        let question = Question {
            phone,
            approval_key,
            line,
            until: Instant::now() + self.approvals.life(),
            view,
            settled: None,
        };
        self.leaving.questions.insert(challenge_id, question);
        said(&challenge)
    }

    fn lets_go(&mut self, body: &[u8]) -> Result<Said, Refused> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Proof {
            challenge_id: String,
            signature: String,
        }
        let proof: Proof = read_body(body)?;
        let question = self.leaving.questions.get_mut(&proof.challenge_id);
        let question = question.ok_or((409, "challenge_spent"))?;
        if question.until <= Instant::now() {
            return Err((409, "challenge_expired"));
        }
        if let Some((answer, said)) = &question.settled {
            return if answer == body {
                Ok(said.clone())
            } else {
                Err((409, "challenge_spent"))
            };
        }
        let is_right = match &question.approval_key {
            Some(key) => is_signed(&question.line, key, &proof.signature),
            None => is_signed_by_device(
                &question.line,
                &question.view.ed25519_pubkey_hex,
                &proof.signature,
            ),
        };
        if !is_right {
            return Err((401, "signature_invalid"));
        }
        "retiring".clone_into(&mut question.view.state);
        "2".clone_into(&mut question.view.state_version);
        let said = said(&RemovalResult {
            removal: question.view.clone(),
        })?;
        question.settled = Some((body.to_owned(), said.clone()));
        let phone = question.phone.clone();
        self.is_rid_of(&phone);
        self.leaving.gone.insert(phone);
        Ok(said)
    }
}
