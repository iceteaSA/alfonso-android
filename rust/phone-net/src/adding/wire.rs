use std::fmt::Write as _;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use fed_core::rdv::device_approval::{PairMetadata, Ulid};
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::requests::CallAnswer;

use super::{
    CallError, INVALID_INPUT, INVALID_REPLY, M1_LIMIT, M3_LIMIT, Refusal, STATEMENT_LIMIT, redacted,
};

/// A platform the service accepts for a new computer.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ComputerPlatform {
    /// macOS.
    Macos,
    /// Windows.
    Windows,
    /// Linux.
    Linux,
}

impl ComputerPlatform {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Macos => "macos",
            Self::Windows => "windows",
            Self::Linux => "linux",
        }
    }
}

/// The network statement that goes into the signed approval.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalNetwork {
    /// The service says the devices share a network.
    Same,
    /// The approving device has its own proof of a local connection.
    SameProved,
    /// The computer comes from another network, or proximity is not known.
    Other,
}

impl ApprovalNetwork {
    /// How long the service holds back the approved computer, in milliseconds.
    pub const fn wait_ms(self) -> u64 {
        match self {
            Self::Same | Self::SameProved => 0,
            Self::Other => 600_000,
        }
    }

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::SameProved => "same_proved",
            Self::Other => "other",
        }
    }
}

/// The state of the exchange, before or apart from account membership.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ExchangeState {
    /// No approving device has claimed the request.
    Open,
    /// An approving device has claimed the request.
    Taken,
    /// The approving device said no or abandoned the exchange.
    Declined,
    /// The service holds an approval for the request.
    Approved,
    /// The new computer withdrew or an approval was taken back.
    Ended,
}

/// The account's state for an approval after it is sent.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AddState {
    /// Credentials cannot be issued until the hold ends.
    Waiting,
    /// The computer may now join.
    Ready,
    /// The computer joined, and any removal must use the ordinary removal flow.
    Joined,
    /// The approval was taken back.
    Cancelled,
    /// The time to join ran out.
    Expired,
}

/// A successful claim of the finder digits.
pub struct Taken {
    /// The ULID used on the subsequent exchange routes.
    pub request_id: String,
    /// The first message from the new computer, decoded but not interpreted.
    pub m0: Zeroizing<Vec<u8>>,
    /// The service's exchange deadline, in Unix milliseconds.
    pub expires_at_ms: u64,
}

/// A poll of the exchange held by the approving device.
pub struct Messages {
    /// The request named in the poll.
    pub request_id: String,
    /// The latest service state for the exchange.
    pub state: ExchangeState,
    /// The service's exchange deadline, in Unix milliseconds.
    pub expires_at_ms: u64,
    /// Only messages newer than the caller's cursor, in ascending order.
    pub messages: Vec<Message>,
    /// The service's observation once message 2 is available.
    pub network: Option<ObservedNetwork>,
}

/// An opaque exchange message from the new computer.
pub struct Message {
    /// Its position in the exchange, 2 or 4.
    pub number: u8,
    /// The original inner bytes, after removing the service's base64 representation.
    pub body: Zeroizing<Vec<u8>>,
}

/// What the service sees about the network, not proof of a local connection.
pub enum ObservedNetwork {
    /// The service sees the same network.
    Same,
    /// The service did not say the networks match.
    Other {
        /// A city guessed from the public address, if the service knows one.
        city: Option<String>,
        /// A country guessed from the public address, if the service knows one.
        country: Option<String>,
    },
}

/// A recorded approval as shown by the account's service.
pub struct AddView {
    /// The exchange id, also used to identify the resulting enrollment.
    pub request_id: String,
    /// The account that holds the approval.
    pub account: String,
    /// The new computer's X25519 public key.
    pub device_id: String,
    /// The approved computer name.
    pub name: String,
    /// The approved computer platform.
    pub platform: ComputerPlatform,
    /// The network statement that was signed.
    pub network: ApprovalNetwork,
    /// Whether, and when, this approval can still be used to join.
    pub state: AddState,
    /// When the service accepted the approval, in Unix milliseconds.
    pub approved_at_ms: u64,
    /// When the computer can start joining, in Unix milliseconds.
    pub works_at_ms: u64,
    /// The device that gave the approval, even after another device takes it back.
    pub approved_by: ApprovedBy,
}

/// The service's identification of the device that approved the add.
#[derive(Deserialize)]
pub struct ApprovedBy {
    /// The approver's X25519 public key.
    pub device_id: String,
    /// The approver's display name, separate from the new computer's name.
    pub name: String,
}

/// A row in the service's list, including additions from a version this phone cannot read.
pub enum ListedAdd {
    /// An addition whose fields this version can read.
    Readable(AddView),
    /// An addition exists, but this version cannot show or act on it.
    Unreadable {
        /// The request id, only if it has the required form.
        request_id: Option<String>,
    },
}

redacted!(
    Taken,
    Messages,
    Message,
    ObservedNetwork,
    AddView,
    ApprovedBy,
    ListedAdd,
);

pub(super) fn taken(answer: &CallAnswer) -> Result<Taken, CallError> {
    #[derive(Deserialize)]
    struct Reply {
        request_id: String,
        m0: String,
        #[serde(deserialize_with = "decimal_field")]
        expires_at_ms: u64,
    }
    let reply: Reply = parse(answer)?;
    if !ulid(&reply.request_id) {
        return Err(INVALID_REPLY);
    }
    let m0 = decode(&reply.m0, 4096).ok_or(INVALID_REPLY)?;
    Ok(Taken {
        request_id: reply.request_id,
        m0,
        expires_at_ms: reply.expires_at_ms,
    })
}

pub(super) fn messages(
    answer: &CallAnswer,
    expected_request: &str,
    after: u8,
) -> Result<Messages, CallError> {
    #[derive(Deserialize)]
    struct Reply {
        request_id: String,
        state: ExchangeState,
        #[serde(deserialize_with = "decimal_field")]
        expires_at_ms: u64,
        messages: Vec<Incoming>,
        #[serde(default, deserialize_with = "present")]
        network: Option<Network>,
    }
    #[derive(Deserialize)]
    struct Incoming {
        n: u8,
        body: String,
    }
    #[derive(Deserialize)]
    struct Network {
        kind: Option<String>,
        city: Option<String>,
        country: Option<String>,
    }

    let reply: Reply = parse(answer)?;
    if reply.request_id != expected_request || reply.messages.len() > 2 {
        return Err(INVALID_REPLY);
    }
    let mut previous = after;
    let mut messages = Vec::with_capacity(reply.messages.len());
    let mut saw_two = after >= 2;
    for Incoming { n, body } in reply.messages {
        if !matches!(n, 2 | 4) || n <= previous {
            return Err(INVALID_REPLY);
        }
        let body = decode(&body, 4096).ok_or(INVALID_REPLY)?;
        saw_two |= n >= 2;
        previous = n;
        messages.push(Message { number: n, body });
    }
    let network = match reply.network {
        Some(Network {
            kind,
            city,
            country,
        }) => Some(if kind.as_deref() == Some("same") {
            ObservedNetwork::Same
        } else {
            ObservedNetwork::Other { city, country }
        }),
        None if saw_two => Some(ObservedNetwork::Other {
            city: None,
            country: None,
        }),
        None => None,
    };
    Ok(Messages {
        request_id: reply.request_id,
        state: reply.state,
        expires_at_ms: reply.expires_at_ms,
        messages,
        network,
    })
}

pub(super) fn message_ack(answer: &CallAnswer, number: u8) -> Result<(), CallError> {
    #[derive(Deserialize)]
    struct Ack {
        n: u8,
    }
    if parse::<Ack>(answer)?.n != number {
        return Err(INVALID_REPLY);
    }
    Ok(())
}

pub(super) fn action(answer: &CallAnswer, request: &str) -> Result<AddView, CallError> {
    #[derive(Deserialize)]
    struct Reply {
        add: AddView,
    }
    let Reply { add } = parse(answer)?;
    if add.request_id != request {
        return Err(INVALID_REPLY);
    }
    Ok(add)
}

pub(super) fn list(answer: &CallAnswer, account: &str) -> Result<Vec<ListedAdd>, CallError> {
    #[derive(Deserialize)]
    struct Reply {
        adds: Vec<AddWire>,
    }
    let Reply { adds } = parse(answer)?;
    let mut requests = std::collections::HashSet::with_capacity(adds.len());
    if adds
        .iter()
        .any(|add| add.account != account || !requests.insert(&add.request_id))
    {
        return Err(INVALID_REPLY);
    }
    Ok(adds
        .into_iter()
        .map(|add| match add.readable() {
            Ok(add) => ListedAdd::Readable(add),
            Err(request_id) => ListedAdd::Unreadable { request_id },
        })
        .collect())
}

#[derive(Deserialize)]
struct AddWire {
    request_id: String,
    account: String,
    device_id: String,
    name: String,
    platform: String,
    network: String,
    state: String,
    #[serde(deserialize_with = "decimal_field")]
    approved_at_ms: u64,
    #[serde(deserialize_with = "decimal_field")]
    works_at_ms: u64,
    approved_by: ApprovedBy,
}

impl AddWire {
    fn readable(self) -> Result<AddView, Option<String>> {
        // Check the row's typed fields before interpreting vocabulary that can grow on the service.
        let id_is_valid = ulid(&self.request_id);
        let known = || {
            let platform = known_variant(&self.platform)?;
            let network = known_variant(&self.network)?;
            let state = known_variant(&self.state)?;
            metadata(&self.name, platform)?;
            (id_is_valid
                && ulid(&self.account)
                && lower_hex(&self.device_id, 64)
                && lower_hex(&self.approved_by.device_id, 64)
                && self.works_at_ms >= self.approved_at_ms)
                .then_some((platform, network, state))
        };
        let Some((platform, network, state)) = known() else {
            return Err(id_is_valid.then_some(self.request_id));
        };
        Ok(AddView {
            request_id: self.request_id,
            account: self.account,
            device_id: self.device_id,
            name: self.name,
            platform,
            network,
            state,
            approved_at_ms: self.approved_at_ms,
            works_at_ms: self.works_at_ms,
            approved_by: self.approved_by,
        })
    }
}

fn known_variant<T: DeserializeOwned>(text: &str) -> Option<T> {
    T::deserialize(serde::de::value::StrDeserializer::<serde::de::value::Error>::new(text)).ok()
}

impl<'de> Deserialize<'de> for AddView {
    fn deserialize<D: Deserializer<'de>>(field: D) -> Result<Self, D::Error> {
        AddWire::deserialize(field)?
            .readable()
            .map_err(|_| serde::de::Error::custom("unreadable addition"))
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MessageWire<'a> {
    pub n: u8,
    pub body: &'a str,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SignatureWire<'a> {
    pub challenge_id: &'a str,
    pub signature: &'a str,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub statement_sha256: Option<&'a str>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct StatementWire<'a> {
    pub statement: &'a str,
}

pub(super) fn check_message_body(bytes: &[u8]) -> Result<u8, CallError> {
    let MessageWire { n, body } = serde_json::from_slice(bytes).map_err(|_| INVALID_INPUT)?;
    let limit = match n {
        1 => M1_LIMIT,
        3 => M3_LIMIT,
        _ => return Err(INVALID_INPUT),
    };
    decode(body, limit).ok_or(INVALID_INPUT)?;
    Ok(n)
}

pub(super) fn check_signature_body(bytes: &[u8]) -> Result<(), CallError> {
    let SignatureWire {
        challenge_id,
        signature,
        statement_sha256,
    } = serde_json::from_slice(bytes).map_err(|_| INVALID_INPUT)?;
    if !ulid(challenge_id)
        || !lower_hex(signature, 128)
        || statement_sha256.is_some_and(|digest| !lower_hex(digest, 64))
    {
        return Err(INVALID_INPUT);
    }
    Ok(())
}

pub(super) fn check_cancel_body(bytes: &[u8]) -> Result<(), CallError> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Cancel<'a> {
        challenge_id: &'a str,
        signature: &'a str,
    }
    let cancel: Cancel<'_> = serde_json::from_slice(bytes).map_err(|_| INVALID_INPUT)?;
    if !ulid(cancel.challenge_id) || !lower_hex(cancel.signature, 128) {
        return Err(INVALID_INPUT);
    }
    Ok(())
}

pub(super) fn check_statement_body(bytes: &[u8]) -> Result<(), CallError> {
    let StatementWire { statement } = serde_json::from_slice(bytes).map_err(|_| INVALID_INPUT)?;
    decode(statement, STATEMENT_LIMIT).ok_or(INVALID_INPUT)?;
    Ok(())
}

pub(super) fn refusal(answer: &CallAnswer) -> CallError {
    #[derive(Deserialize)]
    struct Reply {
        error: String,
        // An optional delay must not make an otherwise definite refusal unreadable.
        retry_after_s: Option<Box<RawValue>>,
    }
    use Refusal::*;
    if answer.status == 426 {
        return CallError::Refused(ClientTooOld);
    }
    let Ok(reply) = parse::<Reply>(answer) else {
        return INVALID_REPLY;
    };
    let retry_after_s = reply
        .retry_after_s
        .and_then(|raw| serde_json::from_str::<u64>(raw.get()).ok())
        .or_else(|| {
            answer
                .retry_after
                .as_ref()
                .and_then(|value| decimal(value.expose()))
        });
    CallError::Refused(match (answer.status, reply.error.as_str()) {
        (400, "bad_request" | "invalid_request") => BadRequest,
        (401, "auth_failed") => AuthFailed,
        (401, "device_token_expired") => DeviceTokenExpired,
        (403, "account_not_active") => AccountNotActive,
        (403, "action_key_required") => ActionKeyRequired,
        (403, "device_approval_required") => DeviceApprovalRequired,
        (404, "not_found") => FeatureUnavailable,
        (404, "add_not_found") => AddNotFound,
        (409, "add_conflict") => AddConflict,
        (409, "enroll_limit") => EnrollLimit,
        (409, "key_limit") => KeyLimit,
        (409, "account_deletion_pending") => AccountDeletionPending,
        (409, "network_differs") => NetworkDiffers,
        (409, "enrolled_elsewhere") => EnrolledElsewhere,
        (409, "enroll_conflict") => EnrollConflict,
        (409, "key_retired") => KeyRetired,
        (429, "add_limit") => AddLimit { retry_after_s },
        (429, "challenge_limit") => ChallengeLimit { retry_after_s },
        (429, "rate_limited") => RateLimited { retry_after_s },
        (503, "approval_unavailable") => ApprovalUnavailable { retry_after_s },
        (401, "approver_removed") => ApproverRemoved,
        (409, "approver_changed") => ApproverChanged,
        (409, "challenge_expired") => ChallengeExpired,
        (409, "challenge_spent") => ChallengeSpent,
        (401, "signature_invalid") => SignatureInvalid,
        (409, "enrollment_conflict") => EnrollmentConflict,
        (404, "enrollment_not_found") => EnrollmentNotFound,
        (409, "enrollment_cancelled") => EnrollmentCancelled,
        (409, "enrollment_already_active") => EnrollmentAlreadyActive,
        (503, "activation_pending") => ActivationPending { retry_after_s },
        (409 | 503, "sequence_exhausted") => SequenceExhausted,
        (status @ 400..=499, _) if status != 408 => Other { status },
        _ => return INVALID_REPLY,
    })
}

pub(super) fn parse<T: DeserializeOwned>(answer: &CallAnswer) -> Result<T, CallError> {
    serde_json::from_str(answer.body.expose()).map_err(|_| INVALID_REPLY)
}

fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    field: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(field).map(Some)
}

fn decimal_field<'de, D: Deserializer<'de>>(field: D) -> Result<u64, D::Error> {
    let text = String::deserialize(field)?;
    decimal(&text).ok_or_else(|| serde::de::Error::custom("invalid decimal"))
}

pub(super) fn decimal(text: &str) -> Option<u64> {
    if text.is_empty()
        || (text.len() > 1 && text.starts_with('0'))
        || !text.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    text.parse().ok()
}

pub(super) fn ulid(text: &str) -> bool {
    text.parse::<Ulid>().is_ok()
}

pub(super) fn lower_hex(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

pub(super) fn hex(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(hex, "{byte:02x}").expect("writing to a string cannot fail");
    }
    hex
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(super) fn metadata(name: &str, platform: ComputerPlatform) -> Option<PairMetadata> {
    // The pair builder omits both optional members, leaving exactly name and platform.
    if fed_core::rdv::to_nfc(name) != name {
        return None;
    }
    PairMetadata::new(name, platform.as_str(), None, Vec::new()).ok()
}

pub(super) fn encode(bytes: &[u8]) -> Zeroizing<String> {
    Zeroizing::new(URL_SAFE_NO_PAD.encode(bytes))
}

pub(super) fn decode(text: &str, max: usize) -> Option<Zeroizing<Vec<u8>>> {
    if text.is_empty() || text.len() > (max * 4).div_ceil(3) {
        return None;
    }
    let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(text).ok()?);
    (bytes.len() <= max).then_some(bytes)
}
