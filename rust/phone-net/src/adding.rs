//! The push service's device-authenticated routes for adding a computer. No call is retried here.

mod challenge;
mod driver;
mod orders;
mod wire;

pub(crate) use driver::Adding;
#[cfg(test)]
pub(crate) use driver::roster_of;

use phone_join::Secret;
use reqwest::{Method, Url};
use serde::Serialize;
use tokio::sync::Mutex;
use zeroize::Zeroizing;

use crate::requests::{AddCallError, CallAnswer, Requests};
use crate::routes::service;

pub use challenge::{
    ApproveChallenge, CancelChallenge, ExchangeDigests, FrozenApproval, PhoneApprover, TargetKeys,
    both_signature_text,
};
pub use wire::{
    AddState, AddView, ApprovalNetwork, ApprovedBy, ComputerPlatform, ExchangeState, ListedAdd,
    Message, Messages, ObservedNetwork, Taken,
};

const ROOT: &str = "/v1/device/adds";
const REPLY_LIMIT: usize = 64 * 1024;
const LIST_LIMIT: usize = 512 * 1024;
const M1_LIMIT: usize = 4096;
const M3_LIMIT: usize = 32768;
const STATEMENT_LIMIT: usize = 36864;

/// How a route ended without a usable success reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallError {
    /// The request could not have reached the service.
    NotSent(NotSent),
    /// There is no usable answer and the caller must not assume a write failed.
    Unknown(Unknown),
    /// The service explicitly refused the request.
    Refused(Refusal),
    /// No text from this reply may be signed.
    TranscriptMismatch,
}

/// Why a call did not leave the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotSent {
    /// Local arguments do not have the service's required form.
    InvalidInput,
    /// No usable connection, credential or service address.
    Unavailable,
    /// A read already holds this client's polling slot.
    AlreadyReading,
}

/// Why a call's effect could not be established.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unknown {
    /// The response was absent, late or cut short.
    NoAnswer,
    /// The response did not have a recognized or valid form.
    InvalidReply,
}

/// The service's refusal codes, without any text that it supplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A request did not have the required shape.
    BadRequest,
    /// Adds are not enabled for this account.
    FeatureUnavailable,
    /// The request is missing, expired or belongs to another device.
    AddNotFound,
    /// The requested step is out of turn or conflicts with bytes already kept.
    AddConflict,
    /// The account has no place left for a device.
    EnrollLimit,
    /// The account has no place left for a computer key.
    KeyLimit,
    /// Account deletion must end before a computer can be added.
    AccountDeletionPending,
    /// An installed approver with a registered approval key is required.
    DeviceApprovalRequired,
    /// The account's approval service is changing over or merging.
    ApprovalUnavailable {
        /// How long the service asks the caller to wait, when known.
        retry_after_s: Option<u64>,
    },
    /// The service does not see both devices on the same network.
    NetworkDiffers,
    /// A target key is already associated with another account.
    EnrolledElsewhere,
    /// A target key is already in use in this account.
    EnrollConflict,
    /// The target must use a new account key.
    KeyRetired,
    /// The device has reached its limit on adds from other networks.
    AddLimit {
        /// How long the service asks the caller to wait, when known.
        retry_after_s: Option<u64>,
    },
    /// The device has too many open challenges.
    ChallengeLimit {
        /// How long the service asks the caller to wait, when known.
        retry_after_s: Option<u64>,
    },
    /// This device or account has called too often.
    RateLimited {
        /// How long the service asks the caller to wait, when known.
        retry_after_s: Option<u64>,
    },
    /// The service did not authenticate the device.
    AuthFailed,
    /// The bearer has expired.
    DeviceTokenExpired,
    /// The account is not active.
    AccountNotActive,
    /// The action requires the device's registered signing key.
    ActionKeyRequired,
    /// The approval's signer no longer belongs to the account.
    ApproverRemoved,
    /// The signer's generation or registration changed during the action.
    ApproverChanged,
    /// The challenge expired or was replaced.
    ChallengeExpired,
    /// The challenge has already been used with a different signature.
    ChallengeSpent,
    /// The service did not accept the signature.
    SignatureInvalid,
    /// The enrollment changed or a key conflicts at the point of approval.
    EnrollmentConflict,
    /// The approval's enrollment no longer exists.
    EnrollmentNotFound,
    /// The enrollment has already been cancelled.
    EnrollmentCancelled,
    /// The service has already taken the enrollment for installation.
    EnrollmentAlreadyActive,
    /// The enrollment is still pending because the account is full.
    ActivationPending {
        /// How long the service asks the caller to wait, when known.
        retry_after_s: Option<u64>,
    },
    /// The service cannot advance an account sequence.
    SequenceExhausted,
    /// This app must be updated before the service accepts its calls.
    ClientTooOld,
    /// An explicit client refusal the app has no more specific meaning for.
    Other {
        /// The HTTP status, without the service's text.
        status: u16,
    },
}

/// One client per phone driver. Credentials come with each call and are never retained.
pub struct Client {
    control: Option<Url>,
    requests: Requests,
    reading: Mutex<()>,
}

impl Client {
    /// Uses the same configured push service as the phone's control connection.
    pub fn new(control_url: &str) -> Self {
        let control = service(control_url, ROOT);
        let requests = Requests::new(control.as_ref().map_or("", Url::as_str));
        Self {
            control,
            requests,
            reading: Mutex::new(()),
        }
    }

    /// Identifies the app version to that service only.
    pub fn app_version(&self, version: Option<&str>) {
        self.requests.app_version(version);
    }

    /// Claims the open request named by the four finder digits.
    pub async fn take(&self, token: &Secret, find: &str) -> Result<Taken, CallError> {
        if find.len() != 4 || !find.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(INVALID_INPUT);
        }
        #[derive(Serialize)]
        struct Find<'a> {
            find: &'a str,
        }
        let body = body(&Find { find })?;
        let answer = self
            .call(
                token,
                Method::POST,
                self.url(None, "/take")?,
                &body,
                REPLY_LIMIT,
                200,
            )
            .await?;
        wire::taken(&answer)
    }

    /// Dropping this future drops the HTTP read and frees its slot without waiting for the server.
    pub async fn read_messages(
        &self,
        token: &Secret,
        request: &str,
        after: u8,
        wait_s: u8,
    ) -> Result<Messages, CallError> {
        if after > 4 || wait_s > 25 {
            return Err(INVALID_INPUT);
        }
        let _slot = self
            .reading
            .try_lock()
            .map_err(|_| CallError::NotSent(NotSent::AlreadyReading))?;
        let mut url = self.url(Some(request), "")?;
        url.query_pairs_mut()
            .append_pair("after", &after.to_string());
        if wait_s > 0 {
            url.query_pairs_mut()
                .append_pair("wait_s", &wait_s.to_string());
        }
        let answer = self
            .call(token, Method::GET, url, &[], REPLY_LIMIT, 200)
            .await?;
        wire::messages(&answer, request, after)
    }

    /// Sends the caller's finished message 1 or 3, without encoding it again.
    pub async fn send_message(
        &self,
        token: &Secret,
        request: &str,
        message: &MessageBody,
    ) -> Result<(), CallError> {
        let answer = self
            .call(
                token,
                Method::POST,
                self.url(Some(request), "/messages")?,
                message.as_bytes(),
                REPLY_LIMIT,
                200,
            )
            .await?;
        wire::message_ack(&answer, message.number)
    }

    /// Ends the exchange without adding the computer or starting a pause.
    pub async fn decline(&self, token: &Secret, request: &str) -> Result<(), CallError> {
        self.no_content(token, request, "/decline", &[]).await
    }

    /// Requests the phone's approval challenge and checks it against the frozen facts.
    pub async fn approve_challenge(
        &self,
        token: &Secret,
        facts: &FrozenApproval<'_>,
        approver: PhoneApprover<'_>,
    ) -> Result<ApproveChallenge, CallError> {
        self.approve_challenge_for(token, facts, approver.into())
            .await
    }

    async fn approve_challenge_for(
        &self,
        token: &Secret,
        facts: &FrozenApproval<'_>,
        approver: challenge::Signer<'_>,
    ) -> Result<ApproveChallenge, CallError> {
        let check = facts.check(approver)?;
        let request_body = facts.body()?;
        let answer = self
            .call(
                token,
                Method::POST,
                self.url(Some(facts.request_id), "/challenge")?,
                &request_body,
                REPLY_LIMIT,
                200,
            )
            .await?;
        challenge::approve(&answer, check)
    }

    /// Requests a cancellation challenge for the selected add. Pass the original digests if this
    /// phone still has the exchange; another phone can verify only the facts in the account's list.
    pub async fn cancel_challenge(
        &self,
        token: &Secret,
        selected: &AddView,
        known: Option<&ExchangeDigests>,
        approver: PhoneApprover<'_>,
    ) -> Result<CancelChallenge, CallError> {
        self.cancel_challenge_for(token, selected, known, approver.into())
            .await
    }

    async fn cancel_challenge_for(
        &self,
        token: &Secret,
        selected: &AddView,
        known: Option<&ExchangeDigests>,
        approver: challenge::Signer<'_>,
    ) -> Result<CancelChallenge, CallError> {
        let check = challenge::cancel_check(selected, known, approver)?;
        let answer = self
            .call(
                token,
                Method::POST,
                self.url(Some(&selected.request_id), "/challenge")?,
                br#"{"action":"cancel"}"#,
                REPLY_LIMIT,
                200,
            )
            .await?;
        challenge::cancel(&answer, check)
    }

    /// Submits the finished approval after the caller has verified message 4.
    pub async fn approve(
        &self,
        token: &Secret,
        request: &str,
        approval: &ApproveBody,
    ) -> Result<AddView, CallError> {
        self.action(token, request, "/approve", approval.as_bytes())
            .await
    }

    /// Takes back an add that has not joined yet.
    pub async fn cancel(
        &self,
        token: &Secret,
        request: &str,
        cancellation: &CancelBody,
    ) -> Result<AddView, CallError> {
        self.action(token, request, "/cancel", cancellation.as_bytes())
            .await
    }

    /// Leaves the finished statement for other devices after the caller has verified message 4.
    pub async fn leave_statement(
        &self,
        token: &Secret,
        request: &str,
        statement: &StatementBody,
    ) -> Result<(), CallError> {
        self.no_content(token, request, "/statement", statement.as_bytes())
            .await
    }

    /// Lists the account's adds from the last seven days in the service's order, even when some
    /// additions cannot be shown by this version. Beside them how far the service's clock is ahead.
    pub async fn list(
        &self,
        token: &Secret,
        account: &str,
    ) -> Result<(Vec<ListedAdd>, Option<i64>), CallError> {
        if !wire::ulid(account) {
            return Err(INVALID_INPUT);
        }
        let answer = self
            .call(
                token,
                Method::GET,
                self.url(None, "")?,
                &[],
                LIST_LIMIT,
                200,
            )
            .await?;
        Ok((wire::list(&answer, account)?, answer.clock_ahead))
    }

    async fn action(
        &self,
        token: &Secret,
        request: &str,
        suffix: &str,
        body: &[u8],
    ) -> Result<AddView, CallError> {
        let answer = self
            .call(
                token,
                Method::POST,
                self.url(Some(request), suffix)?,
                body,
                REPLY_LIMIT,
                200,
            )
            .await?;
        wire::action(&answer, request)
    }

    async fn no_content(
        &self,
        token: &Secret,
        request: &str,
        suffix: &str,
        body: &[u8],
    ) -> Result<(), CallError> {
        let answer = self
            .call(
                token,
                Method::POST,
                self.url(Some(request), suffix)?,
                body,
                REPLY_LIMIT,
                204,
            )
            .await?;
        if !answer.body.expose().is_empty() {
            return Err(INVALID_REPLY);
        }
        Ok(())
    }

    fn url(&self, request: Option<&str>, suffix: &str) -> Result<Url, CallError> {
        let mut url = self.control.clone().ok_or(UNAVAILABLE)?;
        if let Some(id) = request {
            if !wire::ulid(id) {
                return Err(INVALID_INPUT);
            }
            url.set_path(&format!("{ROOT}/{id}{suffix}"));
        } else if !suffix.is_empty() {
            url.set_path(&format!("{ROOT}{suffix}"));
        }
        Ok(url)
    }

    async fn call(
        &self,
        token: &Secret,
        method: Method,
        url: Url,
        body: &[u8],
        limit: usize,
        success: u16,
    ) -> Result<CallAnswer, CallError> {
        let answer = self
            .requests
            .call_add(method, url, token, body, limit)
            .await
            .map_err(|error| match error {
                AddCallError::NotSent => UNAVAILABLE,
                AddCallError::NoAnswer => CallError::Unknown(Unknown::NoAnswer),
                AddCallError::InvalidReply => INVALID_REPLY,
            })?;
        if answer.status != success {
            return Err(wire::refusal(&answer));
        }
        Ok(answer)
    }
}

const INVALID_INPUT: CallError = CallError::NotSent(NotSent::InvalidInput);
const UNAVAILABLE: CallError = CallError::NotSent(NotSent::Unavailable);
const INVALID_REPLY: CallError = CallError::Unknown(Unknown::InvalidReply);

fn body(value: &impl Serialize) -> Result<Zeroizing<Vec<u8>>, CallError> {
    serde_json::to_vec(value)
        .map(Zeroizing::new)
        .map_err(|_| INVALID_INPUT)
}

macro_rules! redacted {
    ($($name:ident),+ $(,)?) => {$(
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!($name)).finish_non_exhaustive()
            }
        }
    )+};
}
use redacted;

/// Finished request bytes. Restore the exact bytes from the store rather than serializing again.
pub struct MessageBody {
    number: u8,
    bytes: Zeroizing<Vec<u8>>,
}

impl MessageBody {
    /// Encodes the first outgoing exchange message.
    pub fn first(message: &[u8]) -> Result<Self, CallError> {
        Self::new(1, message)
    }
    /// Encodes the third exchange message, which can carry more bytes than the first.
    pub fn third(message: &[u8]) -> Result<Self, CallError> {
        Self::new(3, message)
    }

    fn new(number: u8, message: &[u8]) -> Result<Self, CallError> {
        let limit = if number == 1 { M1_LIMIT } else { M3_LIMIT };
        if !(1..=limit).contains(&message.len()) {
            return Err(INVALID_INPUT);
        }
        let encoded = wire::encode(message);
        Ok(Self {
            number,
            bytes: body(&wire::MessageWire {
                n: number,
                body: &encoded,
            })?,
        })
    }

    /// Restores the exact HTTP body, rejecting anything not shaped like message 1 or 3.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, CallError> {
        let bytes = Zeroizing::new(bytes);
        let number = wire::check_message_body(&bytes)?;
        Ok(Self { number, bytes })
    }

    /// What the caller stores before sending and uses for any repeat.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Finished HTTP approval body. A repeat sends these exact bytes.
pub struct ApproveBody(Zeroizing<Vec<u8>>);
/// Finished HTTP cancellation body, not interchangeable with an approval.
pub struct CancelBody(Zeroizing<Vec<u8>>);
/// Finished HTTP statement body. A repeat sends these exact bytes.
pub struct StatementBody(Zeroizing<Vec<u8>>);

impl ApproveBody {
    /// Sets the statement digest only when the signature covers both texts.
    pub fn new(
        challenge: &ApproveChallenge,
        signature: &[u8; 64],
        statement_text: Option<&str>,
    ) -> Result<Self, CallError> {
        let signature = wire::hex(signature);
        let statement_sha256 = statement_text.map(|text| wire::sha256(text.as_bytes()));
        body(&wire::SignatureWire {
            challenge_id: challenge.id(),
            signature: &signature,
            statement_sha256: statement_sha256.as_deref(),
        })
        .map(Self)
    }

    /// Restores a previously encoded approval without changing its bytes.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, CallError> {
        let bytes = Zeroizing::new(bytes);
        wire::check_signature_body(&bytes)?;
        Ok(Self(bytes))
    }

    /// Serializes nothing; the same bytes can be stored and sent later.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl CancelBody {
    /// Encodes a signature over the cancellation challenge, never over a combined text.
    pub fn new(challenge: &CancelChallenge, signature: &[u8; 64]) -> Result<Self, CallError> {
        let signature = wire::hex(signature);
        body(&wire::SignatureWire {
            challenge_id: challenge.id(),
            signature: &signature,
            statement_sha256: None,
        })
        .map(Self)
    }

    /// Restores a previously encoded cancellation without changing its bytes.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, CallError> {
        let bytes = Zeroizing::new(bytes);
        wire::check_cancel_body(&bytes)?;
        Ok(Self(bytes))
    }

    /// The finished HTTP body.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl StatementBody {
    /// Encodes the opaque bundle of signed statements.
    pub fn new(statement: &[u8]) -> Result<Self, CallError> {
        if !(1..=STATEMENT_LIMIT).contains(&statement.len()) {
            return Err(INVALID_INPUT);
        }
        let encoded = wire::encode(statement);
        body(&wire::StatementWire {
            statement: &encoded,
        })
        .map(Self)
    }

    /// Restores the previously encoded statement without changing its bytes.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, CallError> {
        let bytes = Zeroizing::new(bytes);
        wire::check_statement_body(&bytes)?;
        Ok(Self(bytes))
    }

    /// The bytes to retain for a repeat when the outcome is unknown.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

redacted!(Client, MessageBody, ApproveBody, CancelBody, StatementBody);

#[cfg(test)]
mod tests;
