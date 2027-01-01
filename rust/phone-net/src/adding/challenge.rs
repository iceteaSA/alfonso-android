use fed_core::rdv::device_approval::PairApprovalFingerprint;
use phone_join::Secret;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::requests::CallAnswer;

use super::{
    AddView, ApprovalNetwork, CallError, ComputerPlatform, INVALID_INPUT, body, redacted, wire,
};

const AUDIENCE: &str = "account.cortexkit.io";
const MISMATCH: CallError = CallError::TranscriptMismatch;

/// The installed phone and its registered key, known before asking the service.
pub struct PhoneApprover<'a> {
    /// The phone's device id, its X25519 public key in lowercase hex.
    pub device_id: &'a str,
    /// The ULID of the approval key that the phone will use to sign.
    pub actor_key_id: &'a str,
}

/// All three keys that identify the computer's pair enrollment.
#[derive(Clone, Copy)]
pub struct TargetKeys<'a> {
    /// The computer's Connected Devices X25519 key.
    pub x25519_pubkey_hex: &'a str,
    /// The computer's Connected Devices Ed25519 key.
    pub ed25519_pubkey_hex: &'a str,
    /// The computer's account machine key.
    pub machine_ed25519_pubkey_hex: &'a str,
}

/// Facts from the exchange and the question that the service cannot change in its challenge.
pub struct FrozenApproval<'a> {
    /// The request that this device claimed.
    pub request_id: &'a str,
    /// The signed-in account that will receive the computer.
    pub account: &'a str,
    /// Exact bytes of message 0, not its base64 wrapper.
    pub m0: &'a [u8],
    /// The computer's keys from the exchange.
    pub keys: TargetKeys<'a>,
    /// The name shown to the person.
    pub name: &'a str,
    /// The platform shown to the person.
    pub platform: ComputerPlatform,
    /// The network statement frozen with the rest of the facts.
    pub network: ApprovalNetwork,
    /// The wait shown to the person, in milliseconds.
    pub wait_ms: u64,
}

/// Locally derived digests, available again if this phone cancels its own add.
pub struct ExchangeDigests {
    m0: String,
    target: String,
}

impl ExchangeDigests {
    /// Hashes the first message and derives the target pair's approval fingerprint.
    pub fn from_exchange(m0: &[u8], keys: TargetKeys<'_>) -> Result<Self, CallError> {
        if !(1..=4096).contains(&m0.len()) {
            return Err(INVALID_INPUT);
        }
        let pair = PairApprovalFingerprint::new(
            keys.machine_ed25519_pubkey_hex
                .parse()
                .map_err(|_| INVALID_INPUT)?,
            keys.x25519_pubkey_hex.parse().map_err(|_| INVALID_INPUT)?,
            keys.ed25519_pubkey_hex.parse().map_err(|_| INVALID_INPUT)?,
        )
        .map_err(|_| INVALID_INPUT)?;
        Ok(Self {
            m0: wire::sha256(m0),
            target: pair.approval_fingerprint_hex(),
        })
    }
}

/// A checked challenge that can be used to approve the add.
pub struct ApproveChallenge(Checked);
/// A checked challenge that can only be used to take back the add.
pub struct CancelChallenge(Checked);

struct Checked {
    id: String,
    transcript: Secret,
    expires_at_ms: u64,
}

macro_rules! challenge_access {
    ($name:ident) => {
        impl $name {
            /// The challenge id that the phone submits with its signature.
            pub fn id(&self) -> &str {
                &self.0.id
            }
            /// The service's signing deadline in Unix milliseconds.
            pub fn expires_at_ms(&self) -> u64 {
                self.0.expires_at_ms
            }
            /// The exact text rebuilt locally and checked against the service's reply.
            pub fn signing_text(&self) -> &str {
                self.0.transcript.expose()
            }
        }
    };
}
challenge_access!(ApproveChallenge);
challenge_access!(CancelChallenge);
redacted!(ApproveChallenge, CancelChallenge, ExchangeDigests);

/// Exact bytes to sign once when the account and the recipients use the same approval key.
pub fn both_signature_text(approval_text: &str, statement_text: &str) -> Secret {
    Secret::new(format!(
        "ck-phone-device-add-both-v1|{}|{}",
        wire::sha256(approval_text.as_bytes()),
        wire::sha256(statement_text.as_bytes())
    ))
}

#[derive(Clone, Copy)]
pub(super) enum Signer<'a> {
    Phone {
        device_id: &'a str,
        actor_key_id: &'a str,
    },
    #[cfg(test)]
    Computer { device_id: &'a str },
}

impl<'a> From<PhoneApprover<'a>> for Signer<'a> {
    fn from(approver: PhoneApprover<'a>) -> Self {
        Self::Phone {
            device_id: approver.device_id,
            actor_key_id: approver.actor_key_id,
        }
    }
}

impl<'a> Signer<'a> {
    fn fields(self, action: Action) -> Result<(&'static str, &'a str, &'a str), CallError> {
        match self {
            Self::Phone {
                device_id,
                actor_key_id,
            } if wire::lower_hex(device_id, 64) && wire::ulid(actor_key_id) => {
                let tag = match action {
                    Action::Approve => "ck-phone-device-add-v1",
                    Action::Cancel => "ck-phone-device-add-cancel-v1",
                };
                Ok((tag, device_id, actor_key_id))
            }
            #[cfg(test)]
            Self::Computer { device_id } if wire::lower_hex(device_id, 64) => {
                let tag = match action {
                    Action::Approve => "ck-device-add-v1",
                    Action::Cancel => "ck-device-add-cancel-v1",
                };
                Ok((tag, device_id, "-"))
            }
            _ => Err(INVALID_INPUT),
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    Approve,
    Cancel,
}

impl Action {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::Cancel => "cancel",
        }
    }
}

pub(super) struct Check<'a, D> {
    request: &'a str,
    account: &'a str,
    name: &'a str,
    platform: ComputerPlatform,
    network: ApprovalNetwork,
    wait_ms: u64,
    metadata: String,
    signer: Signer<'a>,
    digests: D,
}

impl FrozenApproval<'_> {
    pub(super) fn check<'a>(
        &'a self,
        signer: Signer<'a>,
    ) -> Result<Check<'a, ExchangeDigests>, CallError> {
        if !wire::ulid(self.account)
            || !wire::ulid(self.request_id)
            || self.wait_ms != self.network.wait_ms()
        {
            return Err(INVALID_INPUT);
        }
        signer.fields(Action::Approve)?;
        let metadata = wire::metadata(self.name, self.platform)
            .ok_or(INVALID_INPUT)?
            .sha256_hex();
        Ok(Check {
            request: self.request_id,
            account: self.account,
            name: self.name,
            platform: self.platform,
            network: self.network,
            wait_ms: self.wait_ms,
            metadata,
            signer,
            digests: ExchangeDigests::from_exchange(self.m0, self.keys)?,
        })
    }

    pub(super) fn body(&self) -> Result<Zeroizing<Vec<u8>>, CallError> {
        #[derive(Serialize)]
        struct Request<'a> {
            action: &'static str,
            x25519_pubkey_hex: &'a str,
            ed25519_pubkey_hex: &'a str,
            machine_ed25519_pubkey_hex: &'a str,
            name: &'a str,
            platform: ComputerPlatform,
            network: ApprovalNetwork,
        }
        body(&Request {
            action: Action::Approve.as_str(),
            x25519_pubkey_hex: self.keys.x25519_pubkey_hex,
            ed25519_pubkey_hex: self.keys.ed25519_pubkey_hex,
            machine_ed25519_pubkey_hex: self.keys.machine_ed25519_pubkey_hex,
            name: self.name,
            platform: self.platform,
            network: self.network,
        })
    }
}

pub(super) fn cancel_check<'a>(
    selected: &'a AddView,
    known: Option<&'a ExchangeDigests>,
    signer: Signer<'a>,
) -> Result<Check<'a, Option<&'a ExchangeDigests>>, CallError> {
    if !wire::ulid(&selected.account) || !wire::ulid(&selected.request_id) {
        return Err(INVALID_INPUT);
    }
    signer.fields(Action::Cancel)?;
    let metadata = wire::metadata(&selected.name, selected.platform)
        .ok_or(INVALID_INPUT)?
        .sha256_hex();
    Ok(Check {
        request: &selected.request_id,
        account: &selected.account,
        name: &selected.name,
        platform: selected.platform,
        network: selected.network,
        wait_ms: selected.network.wait_ms(),
        metadata,
        signer,
        digests: known,
    })
}

pub(super) fn approve(
    answer: &CallAnswer,
    check: Check<'_, ExchangeDigests>,
) -> Result<ApproveChallenge, CallError> {
    verify(answer, &check, Some(&check.digests), Action::Approve).map(ApproveChallenge)
}

pub(super) fn cancel(
    answer: &CallAnswer,
    check: Check<'_, Option<&ExchangeDigests>>,
) -> Result<CancelChallenge, CallError> {
    verify(answer, &check, check.digests, Action::Cancel).map(CancelChallenge)
}

#[derive(Deserialize)]
struct Reply {
    challenge_id: String,
    nonce: String,
    expires_at_ms: String,
    account: String,
    lifecycle_generation: String,
    request_id: String,
    action: String,
    name: String,
    platform: String,
    network: String,
    wait_ms: String,
    m0_sha256: String,
    target_approval_fingerprint: String,
    approver_device_id: String,
    approver_generation: String,
    actor_key_id: String,
    transcript: String,
}

fn verify<D>(
    answer: &CallAnswer,
    check: &Check<'_, D>,
    digests: Option<&ExchangeDigests>,
    action: Action,
) -> Result<Checked, CallError> {
    let reply: Reply = wire::parse(answer)?;
    let (tag, device_id, actor_key_id) = check.signer.fields(action)?;
    let expires_at_ms = wire::decimal(&reply.expires_at_ms).ok_or(MISMATCH)?;
    let wait = check.wait_ms.to_string();
    if reply.account != check.account
        || reply.request_id != check.request
        || reply.action != action.as_str()
        || reply.name != check.name
        || reply.platform != check.platform.as_str()
        || reply.network != check.network.as_str()
        || reply.wait_ms != wait
        || reply.approver_device_id != device_id
        || reply.actor_key_id != actor_key_id
        || !wire::ulid(&reply.challenge_id)
        || wire::decode(&reply.nonce, 32).is_none_or(|nonce| nonce.len() != 32)
        || wire::decimal(&reply.lifecycle_generation).is_none()
        || wire::decimal(&reply.approver_generation).is_none_or(|generation| generation == 0)
    {
        return Err(MISMATCH);
    }
    let (m0, target) = if let Some(known) = digests {
        if reply.m0_sha256 != known.m0 || reply.target_approval_fingerprint != known.target {
            return Err(MISMATCH);
        }
        (known.m0.as_str(), known.target.as_str())
    } else {
        // A different cancelling device has no exchange. Its selection still binds the request,
        // account and visible facts, and the digest fields must have the signed wire form.
        if !wire::lower_hex(&reply.m0_sha256, 64)
            || !wire::lower_hex(&reply.target_approval_fingerprint, 64)
        {
            return Err(MISMATCH);
        }
        (
            reply.m0_sha256.as_str(),
            reply.target_approval_fingerprint.as_str(),
        )
    };
    let transcript = Secret::new(
        [
            tag,
            AUDIENCE,
            check.account,
            &reply.lifecycle_generation,
            check.request,
            m0,
            target,
            &check.metadata,
            check.network.as_str(),
            &wait,
            device_id,
            &reply.approver_generation,
            actor_key_id,
            &reply.challenge_id,
            &reply.nonce,
            &reply.expires_at_ms,
        ]
        .join("|"),
    );
    if transcript.expose() != reply.transcript {
        return Err(MISMATCH);
    }
    Ok(Checked {
        id: reply.challenge_id,
        transcript,
        expires_at_ms,
    })
}
