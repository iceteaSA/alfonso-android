//! Signing in and joining the account at the [`FakeService`]: its answers over HTTP.
//!
//! The answers have the form of the recorded ones in `phone-join/fixtures`, and those about joining are made with the types of
//! `cortexkit-fed-core`. All signatures of the phone are checked here, because nothing else would notice a wrong one.

use std::collections::{HashMap, HashSet};
use std::io;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use fed_core::identity::{DeviceKeypair, PublicKey};
use fed_core::rdv::approval_wire::{
    EnrollmentResult, EnrollmentStatus, EnrollmentView, PossessionChallenge, RefreshedToken,
    fingerprint_code,
};
use fed_core::rdv::device_approval::{Challenge, Possession, PossessionPurpose};
use fed_core::rdv::{
    AccountSigningKeyPin, EnrollChallengeRequest, EnrollPopContext, EnrollRequest,
    verify_payload_signature,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

use super::devices::NOW;
use super::service::{
    ACCOUNT, FAR_AHEAD, FakeService, Inside, No, ServiceSeen, phone_of, pin, refusal,
};
use super::signing_keys::{Certificate, KEY_LIST_ROUTE};
use crate::computer::lock;

/// The code in each mail, and the one with which a passkey ends.
pub const MAILED: &str = "04711234";
/// So many wrong codes are too many.
const TRIES: u32 = 5;
/// When each request to join was made, in Unix milliseconds: a day in December 2026.
const MADE_AT: &str = "1798000000000";
/// So long the phone should wait before it asks once more.
const ASK_AGAIN_S: u64 = 15;
pub(super) const NONCE: [u8; 32] = [7; 32];

/// What the service does with the next request to a route, instead of what it would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instead {
    /// It says this and does nothing: the HTTP code, headers, and the body.
    Says(u16, Vec<(String, String)>, String),
    /// It answers normally with these extra headers, preserving repeated names.
    WithHeaders(Vec<(String, String)>),
    /// It waits before answering normally.
    After(Duration),
    /// It does what it was asked for, and the connection dies before the answer.
    IsLost,
    /// The connection dies before the request has reached it.
    NeverArrives,
    /// It says nothing and keeps the connection open.
    IsSilent,
}

impl Instead {
    /// An answer without headers.
    pub fn says(status: u16, body: &str) -> Self {
        Self::Says(status, Vec::new(), body.to_owned())
    }

    /// A refusal with this code.
    pub fn refuses(status: u16, code: &str) -> Self {
        Self::says(status, &json!({ "error": code }).to_string())
    }
}

/// A sign-in that was begun.
enum Begun {
    Mail {
        wrong: u32,
    },
    Passkey {
        has_answered: bool,
    },
    /// At GitHub's or at Apple's page.
    Browser {
        challenge: String,
        has_code: bool,
    },
    Google {
        nonce: String,
    },
}

/// A request to join, or a phone that has joined.
struct Enrollment {
    view: EnrollmentView,
    /// It's a computer that serves others, as a real one says when it joins.
    serves: bool,
    tokens: HashSet<String>,
}

/// What the service knows about signing in and joining.
#[derive(Default)]
pub(super) struct Accounts {
    wants_approval: bool,
    is_away: bool,
    /// It takes no calls from an app this old.
    takes_no_calls: bool,
    instead: Vec<(String, Instead)>,
    date: Option<String>,
    begun: HashMap<String, Begun>,
    /// The tokens of finished sign-ins, each with its context.
    passes: HashMap<String, String>,
    /// The sign-ins that were begun to ask for the deletion of the account, by their handles, each with its way.
    to_delete: HashMap<String, &'static str>,
    /// What came out of those: the tokens, and the proofs with their way.
    pub deleting_tokens: HashSet<String>,
    pub proofs: HashMap<String, &'static str>,
    /// Whoever signs in signs in to this account.
    signs_in_to: Option<String>,
    /// The address of whoever signs in has an account already, to which these ways lead, and none is open to the way that they take.
    has_account: Option<Vec<String>>,
    /// For each request that would have finished a sign-in, whether it said that a second account may be opened.
    finishing: Vec<bool>,
    challenges: HashMap<String, (EnrollChallengeRequest, String)>,
    enrollments: Vec<Enrollment>,
    /// What was answered to each request to join, by its challenge. The very same one gets it once more.
    answered: HashMap<String, (Vec<u8>, Said)>,
    /// Which request to join each challenge is about.
    possessions: HashMap<String, PossessionChallenge>,
    last_number: u64,
    pub newer_certifier: bool,
    pub certificate: Certificate,
    proof_requests: Vec<(bool, Vec<u8>)>,
    enrollment_challenges: Vec<Vec<u8>>,
}

/// A phone that has joined.
#[derive(Clone)]
pub(super) struct Member {
    pub key: String,
    pub signing_key: String,
    pub name: String,
    pub platform: String,
    pub serves: bool,
}

impl Member {
    pub fn row(&self) -> Value {
        json!({
            "x25519_pubkey_hex": self.key, "ed25519_pubkey_hex": self.signing_key,
            "name": self.name, "platform": self.platform, "candidates": [],
            "last_seen_ms": "1", "online": true, "reenrolled_after_tombstone": false,
        })
    }
}

/// A request as it came.
pub(super) struct Asked {
    pub method: String,
    /// The path without the version and without the number that is in it, for example `device/enrollments/collect`.
    pub route: String,
    /// The number of a request to join, of a new device or of a removal.
    pub number: Option<String>,
    pub bearer: String,
    /// The proof that the person has signed in just now.
    pub proof: Option<String>,
    account_key_proof: bool,
    pub body: Vec<u8>,
}

/// An answer: the HTTP code and the body.
pub(super) type Said = (u16, String);

/// A refusal: the HTTP code and the service's word for it, for example `challenge_expired`.
pub(super) type Refused = (u16, &'static str);

impl FakeService {
    /// Each request that can return a certificate: whether it asked for proof, and its body.
    pub fn account_key_requests(&self) -> Vec<(bool, Vec<u8>)> {
        lock(&self.0.state).accounts.proof_requests.clone()
    }

    /// The enrollment intent each challenge was asked to sign.
    pub fn enrollment_challenges(&self) -> Vec<Vec<u8>> {
        lock(&self.0.state).accounts.enrollment_challenges.clone()
    }
    /// From now on another device has to approve each phone that wants to join, or no longer. At first nobody has to.
    pub fn wants_approval(&self, wants: bool) {
        lock(&self.0.state).accounts.wants_approval = wants;
    }

    /// Another device approves all phones that wait.
    pub fn approves(&self) {
        self.decides("active");
    }

    /// Another device declines all phones that wait.
    pub fn declines(&self) {
        self.decides("cancelled");
    }

    fn decides(&self, decision: &str) {
        let mut state = lock(&self.0.state);
        let mut approved = Vec::new();
        for enrollment in &mut state.accounts.enrollments {
            if enrollment.view.state == "pending" {
                enrollment.becomes(decision);
                if decision == "active" {
                    approved.push(enrollment.member());
                }
            }
        }
        // The account has the phone as soon as it approves it, before the phone collects a token.
        for phone in approved {
            state.takes(phone);
        }
    }

    /// The phones that have ever asked to join, each with the state of its request: `pending`, `active` or `cancelled`.
    pub fn enrollments(&self) -> Vec<(PublicKey, String)> {
        let state = lock(&self.0.state);
        let all = state.accounts.enrollments.iter().map(|its| {
            let key = PublicKey::from_hex(&its.view.device_id).expect("it was checked");
            (key, its.view.state.clone())
        });
        all.collect()
    }

    /// The next request to this route goes otherwise. A route is a path without `/v1/` and without the number of a request to join,
    /// for example `login/verify` or `device/enrollments/collect`.
    pub fn instead(&self, route: &str, instead: Instead) {
        let accounts = &mut lock(&self.0.state).accounts;
        accounts.instead.push((route.to_owned(), instead));
    }

    /// No request reaches it any more, or all do again. The connections that are open stay.
    pub fn is_away(&self, away: bool) {
        lock(&self.0.state).accounts.is_away = away;
    }

    /// It takes no calls from an app this old any more, or does so again. The connections are a matter of
    /// [`speaks`](FakeService::speaks).
    pub fn takes_no_calls(&self, none: bool) {
        lock(&self.0.state).accounts.takes_no_calls = none;
    }

    /// Each answer over HTTP says from now on that it's this time, in the form of the header `date`.
    pub fn says_the_time(&self, date: &str) {
        lock(&self.0.state).accounts.date = Some(date.to_owned());
    }

    /// The person signs in at GitHub's or Apple's page, which the app has opened with this address. Returns the address with which the browser
    /// comes back to the app.
    pub fn returns_from(&self, page: &str) -> String {
        let handle = page.split_once("state=").map_or("", |(_, handle)| handle);
        let handle = handle.strip_prefix("app.").unwrap_or(handle);
        let accounts = &mut lock(&self.0.state).accounts;
        let result = match accounts.begun.get_mut(handle) {
            Some(Begun::Browser { has_code, .. }) => {
                *has_code = true;
                format!("code={}", code_for(handle))
            }
            _ => "error=expired".to_owned(),
        };
        format!("https://account.cortexkit.io/v1/login/app-return?login_handle={handle}&{result}")
    }

    /// Whoever signs in from now on does so to this other account, for example with another address.
    pub fn signs_in_to(&self, account: &str) {
        lock(&self.0.state).accounts.signs_in_to = Some(account.to_owned());
    }

    /// The address of whoever signs in from now on has an account already, and these ways lead to it. Any other way but a passkey would open
    /// a new one, and the service does that only when it's told that it may.
    pub fn address_has_account(&self, methods: &[&str]) {
        let methods = methods.iter().map(|&method| method.to_owned());
        lock(&self.0.state).accounts.has_account = Some(methods.collect());
    }

    /// For each request that was to finish a sign-in, in their order, whether it said that a second account may be opened.
    pub fn second_accounts(&self) -> Vec<bool> {
        lock(&self.0.state).accounts.finishing.clone()
    }

    /// Somebody has signed in without the app, for example with a tool on their computer. Returns the token and its context.
    pub fn signs_somebody_in(&self) -> (String, String) {
        let (_, said) = lock(&self.0.state).accounts.complete("");
        let said: Value = serde_json::from_str(&said).expect("it was made just now");
        let text = |name: &str| said[name].as_str().unwrap_or_default().to_owned();
        (text("account_jwt"), text("signin_context"))
    }

    /// The ID token that Google gives for this nonce.
    pub fn google_token(nonce: &str) -> String {
        format!("google.{nonce}.signature")
    }
}

/// The one-time code for a sign-in in the browser.
fn code_for(handle: &str) -> String {
    format!("code-of-{handle}")
}

impl Inside {
    /// Answers one request, and ends the connection.
    pub(super) async fn answer(&self, stream: &mut TcpStream) -> io::Result<()> {
        let Some(asked) = read(stream).await? else {
            return Ok(());
        };
        let (instead, date) = {
            let state = &mut *lock(&self.state);
            let accounts = &mut state.accounts;
            if accounts.is_away {
                return Ok(());
            }
            state.leaving.sees(&asked);
            state.removing.sees(&asked);
            if matches!(
                asked.route.as_str(),
                "device/enroll" | "device/enrollments/collect"
            ) {
                accounts
                    .proof_requests
                    .push((asked.account_key_proof, asked.body.clone()));
            }
            if asked.route == "device/enroll/challenge" {
                accounts.enrollment_challenges.push(asked.body.clone());
            }
            let its = |(route, _): &(String, Instead)| *route == asked.route;
            let at = accounts.instead.iter().position(its);
            let instead = match accounts.takes_no_calls {
                true => Some(Instead::refuses(426, "client_too_old")),
                false => at.map(|at| accounts.instead.remove(at).1),
            };
            (instead, accounts.date.clone())
        };
        if instead != Some(Instead::NeverArrives) {
            self.log.push(ServiceSeen::Asked(asked.route.clone()));
        }
        let (status, headers, body) = match instead {
            Some(Instead::NeverArrives) => return Ok(()),
            Some(Instead::IsSilent) => return std::future::pending().await,
            Some(Instead::Says(status, headers, body)) => (status, headers, body),
            Some(Instead::IsLost) => {
                self.does_with_headers(&asked);
                return Ok(());
            }
            other => {
                let mut headers = match other {
                    Some(Instead::WithHeaders(headers)) => headers,
                    Some(Instead::After(delay)) => {
                        tokio::time::sleep(delay).await;
                        Vec::new()
                    }
                    None => Vec::new(),
                    _ => unreachable!(),
                };
                let ((status, body), more) = self.does_with_headers(&asked);
                headers.extend(more);
                let body = if status == 200
                    && asked.account_key_proof
                    && matches!(
                        asked.route.as_str(),
                        "device/enroll" | "device/enrollments/collect"
                    ) {
                    self.with_certificate(body)
                } else {
                    body
                };
                (status, headers, body)
            }
        };
        let mut answer = format!(
            "HTTP/1.1 {status} So\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n",
            body.len()
        );
        // The questions about new devices have an end, and a phone counts it from this time.
        let date = date.or_else(|| asked.is_about_devices().then(|| NOW.to_owned()));
        let date = date.map(|date| ("date".to_owned(), date));
        for (name, value) in headers.iter().chain(&date) {
            answer.push_str(&format!("{name}: {value}\r\n"));
        }
        answer.push_str("\r\n");
        answer.push_str(&body);
        stream.write_all(answer.as_bytes()).await?;
        stream.shutdown().await
    }

    fn does_with_headers(&self, asked: &Asked) -> (Said, Vec<(String, String)>) {
        if super::removing::handles(asked) {
            lock(&self.state).removes_other(asked)
        } else {
            (self.does(asked), Vec::new())
        }
    }

    fn does(&self, asked: &Asked) -> Said {
        let said = match (asked.method.as_str(), asked.route.as_str()) {
            ("GET", KEY_LIST_ROUTE) if asked.bearer.is_empty() && asked.proof.is_none() => {
                let newer = lock(&self.state).accounts.newer_certifier;
                Ok((200, self.proof_keys.list(if newer { 2 } else { 1 })))
            }
            ("POST", route) if route.starts_with("device/token/") => return self.renews(asked),
            ("POST", route) if route.starts_with("device/removals/self") => {
                lock(&self.state).leaves(asked)
            }
            _ if asked.is_about_devices() => self.approves(asked),
            (method @ ("GET" | "POST"), "account/deletion") => {
                lock(&self.state).is_asked_for_the_deletion(method, asked)
            }
            (method @ ("POST" | "DELETE"), "push/route") => self.routes(method, asked),
            ("PUT", "device/name") => (|| {
                if let Some(refused) = lock(&self.state).refuses(&asked.bearer) {
                    return Ok(refused);
                }
                let body: Value =
                    serde_json::from_slice(&asked.body).map_err(|_| (400, "bad_request"))?;
                let name = body["name"].as_str().ok_or((400, "bad_request"))?;
                self.log.push(ServiceSeen::Renamed(name.to_owned()));
                Ok((200, r#"{"ok":true}"#.to_owned()))
            })(),
            ("POST", route) if route.starts_with("login/") => self.signs_in(asked),
            (_, route) if route.starts_with("device/") => self.enrolls(asked),
            _ => Err((404, "not_found")),
        };
        said.unwrap_or_else(|(status, code)| (status, json!({ "error": code }).to_string()))
    }

    fn with_certificate(&self, body: String) -> String {
        // The signed proof goes on the reply, not the service's record of the request.
        let mut reply: Value = serde_json::from_str(&body).expect("an enrollment reply is JSON");
        let Ok(pin) =
            serde_json::from_value::<AccountSigningKeyPin>(reply["account_signing_key"].clone())
        else {
            return body;
        };
        let state = lock(&self.state);
        let accounts = &state.accounts;
        if let Some(proof) =
            self.proof_keys
                .certificate(accounts.certificate, accounts.newer_certifier, &pin)
        {
            reply["account_key_certificate"] = proof;
        }
        reply.to_string()
    }

    /// Something with the token of a phone that belongs to the account.
    fn approves(&self, asked: &Asked) -> Result<Said, Refused> {
        let state = &mut *lock(&self.state);
        if let Some(refused) = state.refuses(&asked.bearer) {
            return Ok(refused);
        }
        let phone = phone_of(&asked.bearer).ok_or((401, "auth_failed"))?;
        if asked.route == "device/capabilities" {
            state.announces(&phone, &asked.body)
        } else if asked.route.starts_with("device/deletion") {
            state.answers_about_the_deletion(asked)
        } else {
            state.approves(asked, &phone)
        }
    }

    /// Where Google finds the app of a phone.
    fn routes(&self, method: &str, asked: &Asked) -> Result<Said, Refused> {
        let state = &mut *lock(&self.state);
        if let Some(refused) = state.refuses(&asked.bearer) {
            return Ok(refused);
        }
        let phone = phone_of(&asked.bearer).ok_or((401, "auth_failed"))?;
        state.routes.takes(method, &phone, &asked.body)
    }

    fn signs_in(&self, asked: &Asked) -> Result<Said, (u16, &'static str)> {
        let accounts = &mut lock(&self.state).accounts;
        let body: Value = serde_json::from_slice(&asked.body).map_err(|_| (400, "bad_request"))?;
        let word = |name: &str| body[name].as_str().unwrap_or_default().to_owned();
        let handle = word("login_handle");
        let second = match &body["second_account"] {
            Value::Null => false,
            Value::Bool(second) => *second,
            _ => return Err((400, "bad_request")),
        };
        let answer = Self::steps(accounts, asked, &word, &handle, second)?;
        // What it's for is said with the first request, and the service remembers it.
        if word("intent") == "account_delete"
            && let Ok(said) = serde_json::from_str::<Value>(&answer.1)
            && let Some(handle) = said["login_handle"].as_str()
        {
            let ways = ["email", "passkey", "github", "apple", "google"];
            let way = ways.into_iter().find(|way| asked.route.contains(way));
            (accounts.to_delete).insert(handle.to_owned(), way.unwrap_or_default());
        }
        Ok(answer)
    }

    fn steps(
        accounts: &mut Accounts,
        asked: &Asked,
        word: &impl Fn(&str) -> String,
        handle: &str,
        second: bool,
    ) -> Result<Said, (u16, &'static str)> {
        let status = |status: &str| Ok((200, json!({ "status": status }).to_string()));
        match asked.route.as_str() {
            "login/email/start" => {
                if !word("email").contains('@') {
                    return Err((400, "invalid_email"));
                }
                let handle = accounts.begins(Begun::Mail { wrong: 0 });
                let said = json!({"login_handle": handle, "status": "sent", "expires_in": 600});
                Ok((200, said.to_string()))
            }
            "login/passkey/start" => {
                let has_answered = false;
                let handle = accounts.begins(Begun::Passkey { has_answered });
                let options =
                    json!({"challenge": URL_SAFE_NO_PAD.encode(NONCE), "rpId": "cortexkit.io"});
                let said = json!({"login_handle": handle, "options": options, "expires_in": 600});
                Ok((200, said.to_string()))
            }
            "login/passkey/callback" => match accounts.begun.get_mut(handle) {
                Some(Begun::Passkey { has_answered }) if asked.has("response") => {
                    *has_answered = true;
                    let said = json!({"status": "code_ready", "code": MAILED});
                    Ok((200, said.to_string()))
                }
                _ => Err((401, "provider_error")),
            },
            "login/github/app/start" | "login/apple/app/start" => {
                let begun = Begun::Browser {
                    challenge: word("code_challenge"),
                    has_code: false,
                };
                let handle = accounts.begins(begun);
                // Apple's page carries the handle in another form than GitHub's.
                let page = if asked.route.contains("apple") {
                    format!("https://apple.example.test/authorize?state=app.{handle}")
                } else {
                    format!("https://github.example.test/authorize?state={handle}")
                };
                let said =
                    json!({"login_handle": handle, "authorize_url": page, "expires_in": 600});
                Ok((200, said.to_string()))
            }
            "login/google/native/start" => {
                let nonce = URL_SAFE_NO_PAD.encode(NONCE);
                let begun = Begun::Google {
                    nonce: nonce.clone(),
                };
                let handle = accounts.begins(begun);
                let said = json!({"login_handle": handle, "nonce": nonce, "expires_in": 600});
                Ok((200, said.to_string()))
            }
            "login/google/native/complete" => match accounts.begun.remove(handle) {
                Some(Begun::Google { nonce })
                    if word("id_token") == FakeService::google_token(&nonce) =>
                {
                    Ok(accounts.finishes(handle, second, false))
                }
                _ => Err((401, "provider_error")),
            },
            "login/verify" => {
                let code = word("code");
                let is_right = match accounts.begun.get_mut(handle) {
                    Some(Begun::Mail { wrong }) => {
                        *wrong += u32::from(code != MAILED);
                        if *wrong >= TRIES {
                            accounts.begun.remove(handle);
                            return status("too_many_attempts");
                        }
                        code == MAILED
                    }
                    Some(Begun::Passkey { has_answered }) => *has_answered && code == MAILED,
                    Some(Begun::Browser {
                        challenge,
                        has_code,
                    }) => {
                        let verifier = Sha256::digest(word("code_verifier"));
                        *has_code
                            && code == code_for(handle)
                            && URL_SAFE_NO_PAD.encode(verifier) == *challenge
                    }
                    Some(Begun::Google { .. }) => false,
                    // Used up, or never there.
                    None => return status("expired"),
                };
                if !is_right {
                    return status("invalid");
                }
                let begun = accounts.begun.remove(handle);
                let is_passkey = matches!(begun, Some(Begun::Passkey { .. }));
                Ok(accounts.finishes(handle, second, is_passkey))
            }
            _ => Err((404, "not_found")),
        }
    }

    fn enrolls(&self, asked: &Asked) -> Result<Said, (u16, &'static str)> {
        let state = &mut *lock(&self.state);
        if let Some(no) = state.no {
            return Ok(refusal(Some(no)));
        }
        let accounts = &mut state.accounts;
        if let Some(id) = &asked.number {
            let its = (accounts.enrollments.iter_mut()).find(|its| its.view.enrollment_id == *id);
            let its = its.ok_or((404, "enrollment_not_found"))?;
            if state.leaving.is_gone(&its.view.device_id) {
                return Err((404, "enrollment_not_found"));
            }
            if !its.tokens.contains(&asked.bearer) {
                return Err((401, "auth_failed"));
            }
            return match asked.route.as_str() {
                "device/enrollments" => said(&EnrollmentStatus {
                    enrollment: its.view.clone(),
                    retry_after_s: ASK_AGAIN_S,
                }),
                "device/enrollments/proof/challenge" => {
                    let body: Value = read_body(&asked.body)?;
                    accounts.last_number += 1;
                    let purpose = body["purpose"].as_str().unwrap_or_default();
                    let challenge = possession(&its.view, purpose, accounts.last_number)?;
                    let id = challenge.challenge_id.clone();
                    accounts.possessions.insert(id, challenge.clone());
                    said(&challenge)
                }
                operation => {
                    let body: Value = read_body(&asked.body)?;
                    let challenge = body["challenge_id"].as_str().unwrap_or_default();
                    let challenge = accounts.possessions.remove(challenge);
                    let challenge = challenge.ok_or((409, "challenge_spent"))?;
                    let signature = body["ed25519_sig_hex"].as_str().unwrap_or_default();
                    let is_right = |purpose| signed(&challenge, &its.view, purpose, signature);
                    match operation {
                        "device/enrollments/collect" if is_right("collect") => {
                            if its.view.state != "active" {
                                return Err((409, "device_pending"));
                            }
                            let member = its.member();
                            Ok(self.lets_in(state, member, id))
                        }
                        "device/enrollments/cancel" if is_right("withdraw") => {
                            if its.view.state != "pending" {
                                return Err((409, "enrollment_already_active"));
                            }
                            its.becomes("cancelled");
                            let enrollment = its.view.clone();
                            said(&EnrollmentResult { enrollment })
                        }
                        "device/enrollments/refresh" if is_right("refresh") => {
                            let enrollment_token = format!("{id}-{}", its.tokens.len());
                            its.tokens.insert(enrollment_token.clone());
                            said(&RefreshedToken {
                                enrollment_token,
                                expires_at_ms: FAR_AHEAD.to_owned(),
                            })
                        }
                        _ => Err((401, "auth_failed")),
                    }
                }
            };
        }
        let Some(context) = accounts.passes.get(&asked.bearer) else {
            return Err((401, "auth_failed"));
        };
        match asked.route.as_str() {
            "device/enroll/challenge" => {
                let request: EnrollChallengeRequest = read_body(&asked.body)?;
                if request.signin_context.as_ref() != Some(context) {
                    return Err((401, "auth_failed"));
                }
                accounts.last_number += 1;
                let id = format!("01JCHA{:020}", accounts.last_number);
                let server = DeviceKeypair::generate().expect("the system has random numbers");
                let server = server.public().to_hex();
                let challenge = json!({
                    "challenge_id": id, "nonce": URL_SAFE_NO_PAD.encode(NONCE),
                    "server_eph_x25519_pubkey": server, "expires_at_ms": FAR_AHEAD,
                });
                accounts.challenges.insert(id, (request, server));
                Ok((200, challenge.to_string()))
            }
            "device/enroll" => {
                let submitted: EnrollRequest = read_body(&asked.body)?;
                if let Some((body, said)) = accounts.answered.get(&submitted.challenge_id)
                    && *body == asked.body
                {
                    return Ok(said.clone());
                }
                let challenge = accounts.challenges.remove(&submitted.challenge_id);
                let (request, server) = challenge.ok_or((409, "challenge_spent"))?;
                if !is_signed(&request, server, &submitted) {
                    return Err((401, "auth_failed"));
                }
                let said = self.takes_in(state, &request)?;
                let answered = (asked.body.clone(), said.clone());
                (state.accounts.answered).insert(submitted.challenge_id, answered);
                Ok(said)
            }
            _ => Err((404, "not_found")),
        }
    }

    /// The phone has proved its keys and wants to join. The service recognizes a phone by its keys, as the real one does: when the same
    /// one asks again, it gets the same answer once more, because the first one may have been lost.
    fn takes_in(
        &self,
        state: &mut super::service::State,
        request: &EnrollChallengeRequest,
    ) -> Result<Said, (u16, &'static str)> {
        let accounts = &mut state.accounts;
        let is_its = |its: &Enrollment| {
            its.view.device_id == request.x25519_pubkey_hex && its.view.state != "cancelled"
        };
        let at = match accounts.enrollments.iter().position(is_its) {
            Some(at) => at,
            None => {
                accounts.last_number += 1;
                let id = format!("01JENR{:020}", accounts.last_number);
                let standing = if accounts.wants_approval {
                    "pending"
                } else {
                    "active"
                };
                let view = view(id, request, standing).ok_or((400, "bad_request"))?;
                let key = request.push_seal_pubkey_hex.as_deref();
                if let Some(key) = key.and_then(|key| PublicKey::from_hex(key).ok()) {
                    state.routes.joins(&request.x25519_pubkey_hex, key);
                }
                let phone = request.x25519_pubkey_hex.clone();
                (state.approvals).joins_with(phone, request.capabilities.clone());
                accounts.enrollments.push(Enrollment {
                    view,
                    serves: request.capabilities.iter().any(|its| its == "fed-serve"),
                    tokens: HashSet::new(),
                });
                accounts.enrollments.len() - 1
            }
        };
        let its = &mut accounts.enrollments[at];
        let id = its.view.enrollment_id.clone();
        if its.view.state == "active" {
            let member = its.member();
            return Ok(self.lets_in(state, member, &id));
        }
        let token = format!("{id}-{}", its.tokens.len());
        its.tokens.insert(token.clone());
        let said = json!({
            "status": "pending", "enrollment": its.view, "enrollment_token": token,
            "retry_after_s": ASK_AGAIN_S,
        });
        Ok((202, said.to_string()))
    }

    /// The phone belongs to the account, and gets its token and the list.
    fn lets_in(&self, state: &mut super::service::State, member: Member, id: &str) -> Said {
        let key = PublicKey::from_hex(&member.key).expect("it was checked");
        state.takes(member);
        // A real computer pairs only with devices of the list that it has.
        let news = state.list();
        state.tell(&news);
        let keys = state.other_keys.clone();
        let list = self.sign_with(keys.as_deref().unwrap_or(&self.keys), state.list(), 1);
        let said = json!({
            "status": "active", "enrollment_id": id, "device_token": super::service::token(key, FAR_AHEAD),
            "token_expires_at_ms": FAR_AHEAD,
            "account_signing_key": pin(keys.as_deref().unwrap_or(&self.keys)),
            "registry_snapshot": {
                "key_id": list["key_id"], "payload": list["payload"], "sig_hex": list["sig_hex"],
            },
        });
        (200, said.to_string())
    }

    fn renews(&self, asked: &Asked) -> Said {
        let (no, renews_not, renews) = {
            let state = lock(&self.state);
            let is_gone = phone_of(&asked.bearer).is_some_and(|its| state.leaving.is_gone(&its));
            let no = state.no.or(is_gone.then_some(No::Removed));
            (no, state.renews_not, state.renews)
        };
        let code = |status, code: &str| (status, json!({ "error": code }).to_string());
        match (no, renews_not) {
            (Some(No::Removed | No::Deleted), _) => refusal(no),
            (None, Some("account_not_active")) => code(403, "account_not_active"),
            (None, Some(why)) => code(401, why),
            // The proof isn't looked at: the library's own tests do that.
            (None, None) if renews && asked.route.ends_with("/challenge") => {
                let challenge = json!({
                    "challenge_id": "01JRENEW000000000000000000", "nonce": URL_SAFE_NO_PAD.encode(NONCE),
                    "expires_at_ms": FAR_AHEAD,
                });
                (200, challenge.to_string())
            }
            (None, None) if renews => match phone_of(&asked.bearer) {
                Some(phone) => {
                    let key = PublicKey::from_hex(&phone).expect("the token is ours");
                    let token = super::service::token(key, FAR_AHEAD);
                    let said = json!({ "device_token": token, "token_expires_at_ms": FAR_AHEAD });
                    (200, said.to_string())
                }
                None => code(401, "auth_failed"),
            },
            // Any other answer makes the phone try again later.
            (None, None) => code(503, "busy"),
        }
    }
}

impl Accounts {
    fn begins(&mut self, begun: Begun) -> String {
        self.last_number += 1;
        // 43 letters, as a handle of the real service has.
        let handle = format!("handle-{:036}", self.last_number);
        self.begun.insert(handle.clone(), begun);
        handle
    }

    /// The end of a sign-in at which the person has proven who they are. A passkey never opens an account.
    fn finishes(&mut self, handle: &str, second: bool, is_passkey: bool) -> Said {
        self.finishing.push(second);
        if let Some(methods) = &self.has_account
            && !second
            && !is_passkey
        {
            self.to_delete.remove(handle);
            let said = json!({ "error": "address_has_account", "methods": methods });
            return (409, said.to_string());
        }
        self.complete(handle)
    }

    /// The end of each sign-in with an account.
    fn complete(&mut self, handle: &str) -> Said {
        self.last_number += 1;
        let number = self.last_number;
        let account = self.signs_in_to.as_deref().unwrap_or(ACCOUNT);
        let claims = json!({"sub": account, "account_id": account, "jti": number.to_string()});
        let claims = URL_SAFE_NO_PAD.encode(claims.to_string());
        let token = format!("head.{claims}.signature");
        if let Some(way) = self.to_delete.remove(handle) {
            // It has no context, so nobody joins the account with it.
            let proof = format!("proof-{number}.{way}.signature");
            self.deleting_tokens.insert(token.clone());
            self.proofs.insert(proof.clone(), way);
            let said = json!({"status": "complete", "account_jwt": token, "attestation": proof});
            return (200, said.to_string());
        }
        let context = format!("context-{number}.tag");
        self.passes.insert(token.clone(), context.clone());
        let said = json!({"status": "complete", "account_jwt": token, "signin_context": context});
        (200, said.to_string())
    }
}

impl Enrollment {
    fn becomes(&mut self, state: &str) {
        self.view.state = state.to_owned();
        self.view.state_version = "2".to_owned();
        self.view.access_ready = state == "active";
    }

    fn member(&self) -> Member {
        Member {
            key: self.view.device_id.clone(),
            signing_key: self.view.ed25519_pubkey_hex.clone(),
            name: self.view.device_name.clone(),
            platform: self.view.platform.clone(),
            serves: self.serves,
        }
    }
}

impl Asked {
    /// Whether the body has such an object.
    fn has(&self, name: &str) -> bool {
        let body: Result<Value, _> = serde_json::from_slice(&self.body);
        body.is_ok_and(|body| body[name].is_object())
    }

    /// Whether it's about new devices, removals, or what a phone needs for them.
    fn is_about_devices(&self) -> bool {
        let beginnings = [
            "device/approvals",
            "device/removals",
            "device/merges",
            "device-action-keys/",
            "device/capabilities",
            "device/deletion",
        ];
        beginnings.iter().any(|its| self.route.starts_with(its))
    }
}

pub(super) fn said(what: &impl Serialize) -> Result<Said, (u16, &'static str)> {
    let text = serde_json::to_string(what).map_err(|_| (500, "internal"))?;
    Ok((200, text))
}

pub(super) fn read_body<T: DeserializeOwned>(body: &[u8]) -> Result<T, (u16, &'static str)> {
    serde_json::from_slice(body).map_err(|_| (400, "bad_request"))
}

fn view(id: String, request: &EnrollChallengeRequest, state: &str) -> Option<EnrollmentView> {
    let (x25519, ed25519) = (&request.x25519_pubkey_hex, &request.ed25519_pubkey_hex);
    let (fingerprint, _) = fingerprint_code("rendezvous", x25519, ed25519, Some(x25519)).ok()?;
    let view = EnrollmentView {
        enrollment_id: id,
        account: ACCOUNT.to_owned(),
        roster: "rendezvous".to_owned(),
        device_id: x25519.clone(),
        fingerprint,
        ed25519_pubkey_hex: ed25519.clone(),
        x25519_pubkey_hex: Some(x25519.clone()),
        device_name: request.device_name.clone(),
        platform: request.platform.clone(),
        signin_method: "email".to_owned(),
        created_at_ms: MADE_AT.to_owned(),
        activate_after_ms: FAR_AHEAD.to_owned(),
        state: state.to_owned(),
        state_version: "1".to_owned(),
        installation_acknowledged: false,
        access_ready: state == "active",
        automatic_hold: None,
        predecessor: None,
        projection_failure: None,
        machine: None,
    };
    view.validate().is_ok().then_some(view)
}

/// Whether the phone has signed exactly what it has asked for.
fn is_signed(request: &EnrollChallengeRequest, server: String, submitted: &EnrollRequest) -> bool {
    let context = EnrollPopContext {
        domain: "rdv-v1/enroll".to_owned(),
        account_id: ACCOUNT.to_owned(),
        challenge_id: submitted.challenge_id.clone(),
        nonce: URL_SAFE_NO_PAD.encode(NONCE),
        server_eph_x25519_pubkey: server,
        x25519_pubkey_hex: request.x25519_pubkey_hex.clone(),
        ed25519_pubkey_hex: request.ed25519_pubkey_hex.clone(),
        device_name: request.device_name.clone(),
        platform: request.platform.clone(),
        push_seal_pubkey_hex: request.push_seal_pubkey_hex.clone(),
        capabilities: (!request.capabilities.is_empty()).then(|| request.capabilities.clone()),
    };
    let phone = AccountSigningKeyPin {
        key_id: "the phone".to_owned(),
        ed25519_pubkey_hex: request.ed25519_pubkey_hex.clone(),
    };
    let context = serde_json::to_value(context).expect("it can be written");
    let signature = &submitted.ed25519_sig_hex;
    verify_payload_signature(&phone, "the phone", &context, signature).is_ok()
}

/// What the phone has to sign so that it may collect, refresh or withdraw.
fn possession(
    view: &EnrollmentView,
    purpose: &str,
    number: u64,
) -> Result<PossessionChallenge, (u16, &'static str)> {
    let mut challenge = PossessionChallenge {
        purpose: purpose.to_owned(),
        challenge_id: format!("01JPVS{number:020}"),
        nonce: URL_SAFE_NO_PAD.encode(NONCE),
        expires_at_ms: FAR_AHEAD.to_owned(),
        account: view.account.clone(),
        lifecycle_generation: "1".to_owned(),
        enrollment_id: view.enrollment_id.clone(),
        enrollment_version: view.state_version.clone(),
        target_approval_generation: "1".to_owned(),
        owner_generation: "1".to_owned(),
        target_roster: view.roster.clone(),
        target_device_id: view.device_id.clone(),
        target_approval_fingerprint: view.fingerprint.clone(),
        ed25519_pubkey_hex: view.ed25519_pubkey_hex.clone(),
        x25519_pubkey_hex: view.x25519_pubkey_hex.clone(),
        machine: None,
        transcript: String::new(),
    };
    challenge.transcript = transcript(&challenge, purpose).ok_or((400, "bad_request"))?;
    Ok(challenge)
}

fn transcript(its: &PossessionChallenge, purpose: &str) -> Option<String> {
    let purpose = match purpose {
        "collect" => PossessionPurpose::Collect,
        "refresh" => PossessionPurpose::Refresh,
        "withdraw" => PossessionPurpose::Withdraw,
        _ => return None,
    };
    let possession = Possession {
        account: its.account.parse().ok()?,
        lifecycle_generation: its.lifecycle_generation.parse().ok()?,
        enrollment_id: its.enrollment_id.parse().ok()?,
        enrollment_version: its.enrollment_version.parse().ok()?,
        target_approval_generation: its.target_approval_generation.parse().ok()?,
        owner_generation: its.owner_generation.parse().ok()?,
        target_approval_fingerprint: its.target_approval_fingerprint.parse().ok()?,
        challenge: Challenge {
            id: its.challenge_id.parse().ok()?,
            nonce: its.nonce.parse().ok()?,
            expires_at_ms: its.expires_at_ms.parse().ok()?,
        },
    };
    Some(possession.build(purpose).as_str().to_owned())
}

fn signed(
    challenge: &PossessionChallenge,
    view: &EnrollmentView,
    purpose: &str,
    signature: &str,
) -> bool {
    let check = || {
        let transcript = challenge.build(view, purpose).ok()?;
        let key: [u8; 32] = hex::decode(&view.ed25519_pubkey_hex)
            .ok()?
            .try_into()
            .ok()?;
        let signature: [u8; 64] = hex::decode(signature).ok()?.try_into().ok()?;
        transcript.verify_ed25519(&key, &signature).ok()
    };
    check().is_some()
}

/// Reads a request. `None` when the phone has gone before it was whole.
async fn read(stream: &mut TcpStream) -> io::Result<Option<Asked>> {
    let mut request = Vec::new();
    let head = loop {
        if let Some(end) = request.windows(4).position(|its| its == b"\r\n\r\n") {
            break end;
        }
        if stream.read_buf(&mut request).await? == 0 {
            return Ok(None);
        }
    };
    let text = String::from_utf8_lossy(&request[..head]).into_owned();
    let mut lines = text.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (method, path) = (
        first.next().unwrap_or_default(),
        first.next().unwrap_or_default(),
    );
    let headers: HashMap<String, &str> = lines
        .filter_map(|line| line.split_once(": "))
        .map(|(name, value)| (name.to_ascii_lowercase(), value))
        .collect();
    let length = headers
        .get("content-length")
        .and_then(|its| its.parse().ok());
    let mut body = request.split_off(head + 4);
    while body.len() < length.unwrap_or(0) {
        if stream.read_buf(&mut body).await? == 0 {
            return Ok(None);
        }
    }
    let path = path.split('?').next().unwrap_or_default();
    let mut parts: Vec<&str> = path.trim_start_matches("/v1/").split('/').collect();
    let numbered = ["enrollments", "approvals", "removals", "merges"];
    // The direct removal routes have a fixed name where a card would have a number.
    let has_number = parts.len() > 2
        && numbered.contains(&parts[1])
        && !(parts[1] == "removals" && matches!(parts[2], "self" | "other"));
    let number = has_number.then(|| parts.remove(2).to_owned());
    let bearer = headers.get("authorization").copied().unwrap_or_default();
    Ok(Some(Asked {
        method: method.to_owned(),
        route: if path == KEY_LIST_ROUTE {
            path.to_owned()
        } else {
            parts.join("/")
        },
        number,
        bearer: bearer.trim_start_matches("Bearer ").to_owned(),
        proof: headers.get("ck-step-up").map(|&proof| proof.to_owned()),
        account_key_proof: headers.get("ck-account-key") == Some(&"1"),
        body,
    }))
}
