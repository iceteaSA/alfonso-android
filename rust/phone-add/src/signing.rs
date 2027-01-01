use cortexkit_add_computer::{PreparedStatement, StatementEntry, StoredApproval, write_statements};
use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier as _};
use serde::Serialize;
use sha2::{Digest as _, Sha256};
use zeroize::Zeroizing;

use crate::record::{self, Delivery, UnsignedDelivery};
use crate::{AddView, Bytes, Challenge, Facts, Identity};

pub(crate) fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// What a question of the service has to be about.
struct Asked<'a> {
    action: &'static str,
    account: &'a str,
    request: &'a str,
    m0: Option<&'a Bytes>,
    network: &'a str,
    wait_ms: u64,
    device_id: &'a str,
    key_id: &'a str,
}

pub(crate) fn checked_challenge(challenge: &Challenge, facts: &Facts) -> bool {
    is_about(
        challenge,
        &Asked {
            action: "ck-phone-device-add-v1",
            account: &facts.account,
            request: &facts.request,
            m0: Some(&facts.m0),
            network: if facts.far { "other" } else { "same" },
            wait_ms: facts.wait_ms,
            device_id: &facts.device_id,
            key_id: &facts.key_id,
        },
    )
}

/// The same for taking an approval back. Without the exchange, the hash of its first message is the service's word. That's enough here: a
/// signature for this action can only take something away.
pub(crate) fn checked_cancel(
    challenge: &Challenge,
    view: &AddView,
    m0: Option<&Bytes>,
    identity: &Identity,
) -> bool {
    is_about(
        challenge,
        &Asked {
            action: "ck-phone-device-add-cancel-v1",
            account: &view.account,
            request: &view.request,
            m0,
            network: view.network(),
            wait_ms: if view.far { FAR_WAITS } else { 0 },
            device_id: &identity.phone.device_key,
            key_id: &identity.key_id,
        },
    )
}

/// The service holds a computer from another network back for ten minutes.
const FAR_WAITS: u64 = 600_000;

fn is_about(challenge: &Challenge, asked: &Asked<'_>) -> bool {
    if !record::request_id(&challenge.id) {
        return false;
    }
    let Ok(text) = std::str::from_utf8(challenge.text.expose()) else {
        return false;
    };
    let mut fields = text.split('|');
    // The code that calls the account service compares the complete transcript, including the
    // fingerprint of the new computer's keys. Check the operation and phone identity again here.
    fields.next() == Some(asked.action)
        && fields.next() == Some("account.cortexkit.io")
        && fields.next() == Some(asked.account)
        && fields.nth(1) == Some(asked.request)
        && fields.next().is_some_and(|hash| {
            asked
                .m0
                .is_none_or(|m0| hash == hex::encode(digest(m0.expose())))
        })
        && fields.nth(2) == Some(asked.network)
        && fields.next() == Some(asked.wait_ms.to_string().as_str())
        && fields.next() == Some(asked.device_id)
        && fields.nth(1) == Some(asked.key_id)
        && fields.next() == Some(&challenge.id)
        && fields.nth(1) == Some(challenge.expires_at_ms.to_string().as_str())
        && fields.next().is_none()
}

pub(crate) fn to_sign(
    challenge: Option<&Challenge>,
    statement: Option<&PreparedStatement>,
) -> Option<Bytes> {
    match (challenge, statement) {
        (Some(challenge), Some(statement)) => {
            let hash = digest(challenge.text.expose());
            Some(Bytes::new(statement.combined_text(&hash).into_bytes()))
        }
        (Some(challenge), None) => Some(challenge.text.clone()),
        (None, Some(statement)) => Some(Bytes::new(statement.text().to_vec())),
        (None, None) => None,
    }
}

pub(crate) fn verify(key: &[u8], text: &Bytes, der: &Bytes) -> Option<Signature> {
    let key = VerifyingKey::from_sec1_bytes(key).ok()?;
    let signature = Signature::from_der(der.expose()).ok()?;
    let signature = signature.normalize_s().unwrap_or(signature);
    key.verify(text.expose(), &signature).ok()?;
    Some(signature)
}

pub(crate) fn signature_body(
    challenge: &Challenge,
    sig: &Signature,
    statement: Option<&PreparedStatement>,
) -> Option<Bytes> {
    #[derive(Serialize)]
    struct Body<'a> {
        challenge_id: &'a str,
        signature: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        statement_sha256: Option<String>,
    }
    let raw = Zeroizing::new(<[u8; 64]>::from(sig.to_bytes()));
    let encoded = Zeroizing::new(hex::encode(raw.as_slice()));
    record::json(&Body {
        challenge_id: &challenge.id,
        signature: &encoded,
        statement_sha256: statement.map(|prepared| hex::encode(prepared.statement_sha256())),
    })
}

pub(crate) fn before_receipt(
    statement: &PreparedStatement,
    challenge: Option<&Challenge>,
    sig: &Signature,
) -> UnsignedDelivery {
    UnsignedDelivery {
        text: Bytes::new(statement.text().to_vec()),
        der: Bytes::new(sig.to_der().as_bytes().to_vec()),
        approval_hash: challenge.map(|challenge| digest(challenge.text.expose())),
    }
}

pub(crate) fn delivery(
    prepared: PreparedStatement,
    stored: &StoredApproval,
    signed: &UnsignedDelivery,
) -> Option<Delivery> {
    #[derive(Serialize)]
    struct Body<'a> {
        statement: &'a Bytes,
    }
    let statement = prepared.into_statement(stored).ok()?;
    if statement.text() != signed.text.expose() {
        return None;
    }
    let signature = signed.der.encoded();
    let array = write_statements(&[StatementEntry {
        statement: &statement,
        signature: &signature,
        approval_sha256: signed.approval_hash.as_ref(),
    }])
    .ok()
    .map(Bytes::new)?;
    let body = record::json(&Body { statement: &array })?;
    Some(Delivery { array, body })
}

pub(crate) fn message(n: u8, message: Vec<u8>) -> Option<Bytes> {
    #[derive(Serialize)]
    struct Body {
        n: u8,
        body: Bytes,
    }
    record::json(&Body {
        n,
        body: Bytes::new(message),
    })
}
