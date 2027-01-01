//! What the library's errors mean for the person.

use cortexkit_fed_client::approvals::{ApprovalError, SignerError};
use cortexkit_fed_client::renewal::TerminalReason;

use crate::facts::Line;

/// What an error leads to.
#[derive(Debug, PartialEq)]
pub(crate) enum Failure {
    /// The person has closed the prompt. There's nothing to say about it.
    Cancelled,
    /// This phone's key can't answer any more, and no other one of it will be taken.
    KeyLost,
    /// The account knows no key of this phone.
    NotRegistered,
    /// The token was too old. Nothing was sent that counts.
    Renew,
    /// The account is over.
    AccountEnded(TerminalReason),
    /// Only a sentence.
    Say(Line),
}

/// Reads an error of an answer or of a registration.
pub(crate) fn read(error: &ApprovalError) -> Failure {
    Failure::Say(match error {
        ApprovalError::Signer(SignerError::Cancelled) => return Failure::Cancelled,
        ApprovalError::Signer(SignerError::KeyLost) => return Failure::KeyLost,
        // A reason that a later version of the library names is no signature either.
        ApprovalError::Signer(_) | ApprovalError::WrongSignature | ApprovalError::DeviceKey => {
            Line::CouldNotSign
        }
        ApprovalError::RenewToken => return Failure::Renew,
        ApprovalError::Terminal(reason) => return Failure::AccountEnded(reason.clone()),
        // The registration in the store is damaged, or it's of another account or another membership.
        ApprovalError::InvalidRegistration | ApprovalError::AccountMismatch => {
            return Failure::NotRegistered;
        }
        ApprovalError::TooLate => Line::TookTooLong,
        ApprovalError::WrongCredential => Line::NotSignedIn,
        ApprovalError::Refused(refusal) => return refused(refusal.code),
        ApprovalError::InvalidReply | ApprovalError::ChallengeMismatch => Line::UnreadableReply,
        ApprovalError::AppTooOld => Line::AppTooOld,
        // Nobody can tap a yes to one. Nothing was sent.
        ApprovalError::LinkCanOnlyBeStopped => Line::Refused,
        // These belong to a removal flow, not to answering approvals or registering a key.
        // Keep the generic failure if one is ever returned here.
        ApprovalError::InvalidRemovalTarget // The row does not name a valid account or device key.
        | ApprovalError::UnsupportedRemovalTarget // Direct removal cannot target another phone.
        | ApprovalError::RemovalIsSelf // This target needs the own-removal flow.
        | ApprovalError::PreparedRemovalMismatch // The client or key changed after preparation.
        | ApprovalError::OtherRemovalRetryMismatch // The retry needs the original client and registration.
        | ApprovalError::OtherRemovalRetryExpired // The removal may have counted, but its retry window has expired.
        | ApprovalError::RemovalReviewRequired // The last-approver warning must be reviewed before signing.
        => Line::Unreachable,
        _ => Line::Unreachable,
    })
}

/// Reads a refusal by its code. The library passes on only codes that belong to the call.
fn refused(code: &str) -> Failure {
    Failure::Say(match code {
        "device_approval_required" => return Failure::NotRegistered,
        "phone_action_key_conflict" => return Failure::KeyLost,
        "account_not_active" => Line::AccountNotActive,
        "auth_failed" => Line::SignInAgain,
        "signature_invalid" => Line::SignatureRefused,
        "approver_removed" => Line::PhoneRemoved,
        "approver_changed" | "challenge_expired" | "challenge_spent" => Line::TookTooLong,
        "enrollment_not_found" | "removal_not_found" | "merge_not_found" => Line::RequestGone,
        // It only says that the link doesn't wait any more. Perhaps somebody has stopped it.
        "merge_already_committed" => Line::RequestGone,
        "enrollment_conflict" | "removal_conflict" => Line::RequestChanged,
        "enrollment_cancelled" | "enrollment_already_active" | "removal_already_decided" => {
            Line::AlreadyDecided
        }
        "activation_pending" => Line::NoRoom,
        "rate_limited" | "challenge_limit" | "approval_unavailable" => Line::Busy,
        "sequence_exhausted" => Line::NotNow,
        _ => Line::Refused,
    })
}
