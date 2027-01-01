//! The two calls to a computer, and what its answers say.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cortexkit_recovery_file::Answer;
use phone_causes::Reasons;
use phone_wire::services::{CINGULATE, CLAUSTRUM};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::card::State;
use crate::events::Call;
use crate::file::{LARGEST_FILE, LockedFile};

/// The operation with which the vault makes the file.
pub const SEAL: &str = "recovery.passkey_seal_phone";

/// What an app has to declare in every call about approvals, or the computer doesn't show it such a card.
pub const FEATURE: &str = "vault-recovery-passkey";

/// Five members, each the base64url of its bytes. The vault takes no others.
#[derive(Serialize, Deserialize)]
struct Params {
    credential_id_b64url: String,
    envelope_b64url: String,
    kem_ciphertext_b64url: String,
    sealed_prf_b64url: String,
    signature_b64url: String,
}

/// The parameters of [`SEAL`]. They are written once, and every repeat is this same text.
pub(crate) fn params(envelope: &[u8], signature: &[u8], answer: &Answer) -> String {
    let params = Params {
        credential_id_b64url: URL_SAFE_NO_PAD.encode(answer.credential_id()),
        envelope_b64url: URL_SAFE_NO_PAD.encode(envelope),
        kem_ciphertext_b64url: URL_SAFE_NO_PAD.encode(answer.kem_ciphertext()),
        sealed_prf_b64url: URL_SAFE_NO_PAD.encode(answer.sealed_prf()),
        signature_b64url: URL_SAFE_NO_PAD.encode(signature),
    };
    // Five texts can always be written.
    serde_json::to_string(&params).unwrap_or_default()
}

/// The id of the passkey that stands in such parameters.
pub(crate) fn credential_in(params: &str) -> Option<Vec<u8>> {
    let params: Params = serde_json::from_str(params).ok()?;
    URL_SAFE_NO_PAD.decode(params.credential_id_b64url).ok()
}

pub(crate) fn seal(computer: &str, params: &str) -> Call {
    Call {
        computer: computer.to_owned(),
        service: CLAUSTRUM,
        operation: SEAL,
        params: params.to_owned(),
    }
}

/// A no. It goes to the service that keeps the cards, and the vault hears of it there.
pub(crate) fn decline(computer: &str, card: &str) -> Call {
    let params = json!({
        "choiceId": "decline",
        "clientFeatures": [FEATURE],
        "elicitationId": card,
    });
    Call {
        computer: computer.to_owned(),
        service: CINGULATE,
        operation: "consent.answer",
        params: params.to_string(),
    }
}

/// Why a vault has refused to make a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The code.
    pub code: Code,
    /// The computer that can do something about it, as `fed-computer:` and 32 digits, if the vault names one.
    pub remedy: Option<String>,
}

macro_rules! codes {
    ($($(#[$doc:meta])* $name:ident => $word:literal,)*) => {
        /// The word with which a vault refuses.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub enum Code {
            $($(#[$doc])* $name,)*
            /// One that this version doesn't know.
            Other(String),
        }

        impl From<&str> for Code {
            fn from(word: &str) -> Self {
                match word {
                    $($word => Self::$name,)*
                    _ => Self::Other(word.to_owned()),
                }
            }
        }

        impl Code {
            /// The vault's own word.
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$name => $word,)*
                    Self::Other(word) => word,
                }
            }
        }
    };
}

codes! {
    /// The connection isn't one of a paired phone.
    CarrierRequired => "operator_carrier_required",
    /// The vault takes nothing of this kind over this connection.
    NotFound => "not_found",
    /// The session isn't one of a genuine app.
    PhoneNotAttested => "phone_not_attested",
    /// The vault couldn't read the call.
    InvalidParams => "invalid_params",
    /// The computer can't say at the moment whether the phone is paired. It passes by itself.
    PairingUnavailable => "pairing_unavailable",
    /// The vault has no approval key of this phone for this pairing. The phone registers, and the same request goes once more.
    PhoneNotRegistered => "phone_not_registered",
    /// The computer hasn't confirmed the approval key that the vault has. The phone registers, and the same request goes once
    /// more.
    ApprovalKeyUnproven => "approval_key_unproven",
    /// The vault is kept on another computer, which [`Refusal::remedy`] names.
    HomeElsewhere => "secret_home_elsewhere",
    /// The vault isn't set up to the end.
    SetupIncomplete => "remote_setup_incomplete",
    /// The signature, its time or something else about the request isn't right.
    ApprovalInvalid => "approval_invalid",
    /// The vault doesn't wait for such a request, or not any more.
    RequestUnknown => "request_unknown",
    /// The vault is making the file at this moment. The same bytes bring it.
    InProgress => "request_in_progress",
    /// The vault couldn't open what the phone has locked for it.
    TransportInvalid => "transport_invalid",
    /// The recovery key is being changed.
    ChangeUnfinished => "recovery_change_unfinished",
    /// There's no recovery key any more.
    NoRecoveryKey => "no_recovery_key",
    /// The recovery key is another one by now.
    KeyChanged => "recovery_key_changed",
    /// The vault can't read its recovery key.
    KeyUnreadable => "recovery_key_unreadable",
    /// The vault couldn't read or write its own file.
    StoreError => "store_error",
    /// The computer has passed the call on, and the vault didn't answer in time.
    NoAnswerInTime => "module_timeout",
    /// The computer can't pass the call on at the moment.
    ProviderUnavailable => "provider_unavailable",
    /// The same.
    Warming => "module_warming",
    /// The same.
    Reloading => "module_reloading",
    /// The same.
    TargetUnavailable => "target_unavailable",
}

/// What a refusal means for the request that was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Means {
    /// The vault has this very request, and will answer it.
    IsBeingMade,
    /// It passes by itself, so the same bytes go again.
    NotNow,
    /// Nobody knows whether the vault has heard it.
    Lost,
    /// The phone has to register first.
    Register,
    /// The vault has refused it before it looked whether it knows the request. So this says nothing about an earlier sending.
    AtTheDoor,
    /// The vault had taken the request, and it's over there. No file was made.
    Failed,
    /// Nothing more comes of it.
    Over,
}

impl Code {
    pub(crate) fn has_own_sentence(&self) -> bool {
        matches!(
            self,
            Self::HomeElsewhere
                | Self::SetupIncomplete
                | Self::NoRecoveryKey
                | Self::ChangeUnfinished
                | Self::KeyChanged
        )
    }

    pub(crate) fn means(&self) -> Means {
        match self {
            Self::InProgress => Means::IsBeingMade,
            // The storage can also fail before the request was taken. If it was after, the vault says so to the repeat.
            Self::PairingUnavailable
            | Self::StoreError
            | Self::ProviderUnavailable
            | Self::Warming
            | Self::Reloading
            | Self::TargetUnavailable => Means::NotNow,
            Self::NoAnswerInTime => Means::Lost,
            Self::PhoneNotRegistered | Self::ApprovalKeyUnproven => Means::Register,
            Self::CarrierRequired
            | Self::NotFound
            | Self::PhoneNotAttested
            | Self::InvalidParams
            | Self::HomeElsewhere
            | Self::SetupIncomplete
            | Self::ApprovalInvalid => Means::AtTheDoor,
            Self::TransportInvalid
            | Self::ChangeUnfinished
            | Self::NoRecoveryKey
            | Self::KeyChanged
            | Self::KeyUnreadable => Means::Failed,
            Self::RequestUnknown | Self::Other(_) => Means::Over,
        }
    }
}

/// What the vault has answered.
pub(crate) enum Reply {
    File {
        file: LockedFile,
        name: String,
        key: String,
    },
    Refused(Refusal, Option<Reasons>),
    /// It has answered, and nobody can read it. The same request would only bring the same answer.
    Unreadable,
}

pub(crate) fn read_reply(bytes: &[u8]) -> Reply {
    let Ok(mut whole) = serde_json::from_slice::<Value>(bytes) else {
        return Reply::Unreadable;
    };
    let body = whole.get_mut("result").map(Value::take).unwrap_or(whole);
    if let Some((refusal, reasons)) = refusal_in(&body) {
        return Reply::Refused(refusal, reasons);
    }
    let text = |name: &str| body[name].as_str();
    let file = text("file_b64url")
        // What is longer can't be a file, so it isn't even decoded.
        .filter(|file| file.len() <= LARGEST_FILE * 4 / 3 + 1)
        .and_then(|file| URL_SAFE_NO_PAD.decode(file).ok());
    match (file, text("file_name"), text("recovery_key_id")) {
        // With a refusal beside it, it says two things, and neither may be believed.
        (Some(file), Some(name), Some(key)) if body.get("error").is_none() => Reply::File {
            file: LockedFile::new(file),
            name: name.to_owned(),
            key: key.to_owned(),
        },
        _ => Reply::Unreadable,
    }
}

/// Reads `{"error": {"code": …}}`, and also `{"code": …}`, which is how a call is refused that hasn't reached the vault.
fn refusal_in(body: &Value) -> Option<(Refusal, Option<Reasons>)> {
    let members = body.as_object()?;
    let error = match members.get("error") {
        Some(error) if members.len() == 1 => error,
        Some(_) => return None,
        None => body,
    };
    let refusal = Refusal {
        code: error["code"].as_str()?.into(),
        remedy: error["remedy_member"].as_str().map(str::to_owned),
    };
    Some((refusal, error.get("detail").and_then(Reasons::in_value)))
}

/// The vault's name for the file, if it has the form that the contract gives it. Any other one could hold a folder or an
/// ending that opens something else. Then the phone names the file itself.
pub(crate) fn file_name(name: String, key: &str) -> String {
    let is_hex = |text: &str| {
        text.len() == 8
            && text
                .bytes()
                .all(|sign| matches!(sign, b'0'..=b'9' | b'a'..=b'f'))
    };
    let is_right = (name.strip_prefix("cortexkit-recovery-"))
        .and_then(|rest| rest.strip_suffix(".ckrec"))
        .and_then(|rest| rest.split_once('-'))
        .is_some_and(|(key, passkey)| is_hex(key) && is_hex(passkey));
    match is_right {
        true => name,
        false => format!("cortexkit-recovery-{}.ckrec", &key[..8]),
    }
}

/// What the computer has made of a no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum No {
    Taken,
    /// The card had ended before.
    WasOver(State),
    /// The computer doesn't have the card any more.
    NotThere,
    /// It surely hasn't counted.
    Refused,
    /// Nobody knows.
    NotKnown,
}

pub(crate) fn read_no(bytes: &[u8]) -> No {
    let Ok(mut whole) = serde_json::from_slice::<Value>(bytes) else {
        return No::NotKnown;
    };
    let body = whole.get_mut("result").map(Value::take).unwrap_or(whole);
    let state = || match body["elicitation"]["state"].as_str() {
        Some("answered") => State::Answered {
            is_yes: body["elicitation"]["answeredChoiceId"] != "decline",
        },
        Some("withdrawn") => State::Withdrawn,
        Some("expired") => State::Expired,
        _ => State::Other,
    };
    match (body["ok"].as_bool(), body["code"].as_str()) {
        (Some(true), _) => No::Taken,
        (Some(false), Some("conflict")) => No::WasOver(state()),
        (_, Some(code)) => no_refused(code),
        _ => No::NotKnown,
    }
}

pub(crate) fn no_refused(code: &str) -> No {
    match code {
        "elicitation_expired" => No::WasOver(State::Expired),
        "elicitation_not_found" | "not_found" => No::NotThere,
        // The service looks at these before it touches the card.
        "elicitation_vault_recovery_passkey_required"
        | "elicitation_operator_required"
        | "elicitation_requester_refused"
        | "elicitation_invalid_request"
        | "peer_build_not_production"
        | "consent_unavailable"
        | "provider_unavailable"
        | "module_warming"
        | "module_reloading"
        | "target_unavailable" => No::Refused,
        _ => No::NotKnown,
    }
}
