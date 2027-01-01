//! What the library's words mean for the work loop. The meaning of a computer's own words is in `phone-link`.

use cortexkit_fed_client::approvals::{ApprovalError, OwnRemoval, SignerError};
use cortexkit_fed_client::control::Fault;
use cortexkit_fed_client::enrollment::{EnrollmentError, TerminalReason};
use cortexkit_fed_client::qr_pairing::QrPairingResult;
use cortexkit_fed_client::remote_pairing::{BatchTargetState, PairingFailure, PairingState};
use cortexkit_fed_client::{
    CauseTarget, CoordinatorError, MutationVerdict, OriginCallError, StoreError, Terminal,
    UnknownCause as Cause, WatchError,
};
use fed_core::frame::CallFrameKind;
use fed_core::remote_pair_batch::TargetCode;
use phone_causes::Reasons;
use phone_core::phone_permissions::Why;
use phone_core::{
    ChangeEnd, ChatRefusal, ComputerKey, LeavePreparationFailure, Leaving, NotRun, Refusal,
    RefusalDetail, Said, UnknownCause, WatchEnd,
};
use phone_join::{
    ConfirmResult, JoinFailure, Millis, OfferState, PairingResult, Refusal as JoinRefusal,
    WhyNotPaired,
};
use serde::Deserialize;
use serde_json::value::RawValue;

/// The code of a refusal that the computer didn't have to say itself, because its list of operations says it already. It's the word
/// that a service has for an operation that it doesn't know.
const NOT_OFFERED: &str = "unknown_method";

/// The code with which a computer says that a call has run, and that its answer is longer than this phone takes.
const ANSWER_TOO_LARGE: &str = "fed_body_too_large";

/// How one call of a reading ended when it brought no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NoAnswer {
    /// What the refusal means, its code, and the reason beside it, unread.
    Refused(Refusal, String, Option<Why>),
    TooSlow,
    Failed,
    /// The session takes nothing any more. Its end is what has to be reported, and not that of the call.
    SessionOver,
}

/// How a watch ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WatchOver {
    Ended(WatchEnd),
    /// The session takes nothing any more. Its end is what has to be reported, and not that of the watch.
    SessionOver,
}

/// The body of a refusal.
#[derive(Deserialize)]
struct Refused<'a> {
    code: String,
    // As it came: a message that is no text mustn't cost the code.
    #[serde(borrow)]
    message: Option<&'a RawValue>,
    #[serde(borrow)]
    detail: Option<&'a RawValue>,
}

/// What is in the details about a service that couldn't be reached.
#[derive(Default, Deserialize)]
struct Detail {
    host_refusal: Option<String>,
    host_reason: Option<String>,
}

impl Refused<'_> {
    fn meaning(&self) -> Refusal {
        // Details in another form than this one say nothing.
        let detail = (self.detail)
            .and_then(|detail| serde_json::from_str::<Detail>(detail.get()).ok())
            .unwrap_or_default();
        Refusal::from_word(
            &self.code,
            RefusalDetail {
                host_refusal: detail.host_refusal.as_deref(),
                host_reason: detail.host_reason.as_deref(),
            },
        )
    }

    fn why(&self) -> Option<Why> {
        Why::of_detail(self.detail?.get().as_bytes())
    }
}

/// The answer to one call that changes nothing.
pub(crate) fn answer(result: Result<Terminal, OriginCallError>) -> Result<Vec<u8>, NoAnswer> {
    match result {
        Ok(terminal) if terminal.kind != CallFrameKind::Error => Ok(terminal.body),
        Ok(terminal) => Err(match serde_json::from_slice::<Refused>(&terminal.body) {
            // The computer has a clock for the same call, and it can be the first one to run out.
            Ok(refused) if refused.code == "fed_deadline" => NoAnswer::TooSlow,
            Ok(refused) => {
                let (meaning, why) = (refused.meaning(), refused.why());
                NoAnswer::Refused(meaning, refused.code, why)
            }
            Err(_) => NoAnswer::Refused(Refusal::NotNow, String::new(), None),
        }),
        Err(error) => Err(no_answer(&error)),
    }
}

/// How a call of an open chat ended when it brought no answer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum NoChatAnswer {
    /// The service has said so.
    Refused(ChatRefusal),
    TooSlow,
    /// The call didn't reach the service, or nobody knows.
    WayLost(ChatRefusal),
    SessionOver,
}

/// Why the computer has refused a call that was for this service: by the service's own causes, or else by those that the library knows for
/// the code.
fn reasons_for(
    terminal: &Terminal,
    detail: Option<&serde_json::Value>,
    computer: &ComputerKey,
    service: &str,
) -> Option<Reasons> {
    let from_the_library = || {
        let target = CauseTarget::new(computer.as_str(), None);
        let cause = terminal.cause(&target, Some(service), false)?;
        Some(Reasons::of_the_library(cause))
    };
    (detail.and_then(Reasons::in_value)).or_else(from_the_library)
}

/// The answer to a call of an open chat or of a feature. Their own rules read the words of the service, so they come as they are. A refusal
/// that the computer has made itself gets the causes that the library knows for it, unless it brought some.
pub(crate) fn chat_answer(
    result: Result<Terminal, OriginCallError>,
    computer: &ComputerKey,
    service: &str,
) -> Result<Vec<u8>, NoChatAnswer> {
    match result {
        Ok(terminal) if terminal.kind != CallFrameKind::Error => Ok(terminal.body),
        Ok(terminal) => Err(match refusal_in(&terminal.body) {
            Some(ChatRefusal::Service { code, .. }) if code == "fed_deadline" => {
                NoChatAnswer::TooSlow
            }
            Some(ChatRefusal::Service { code, detail, .. }) if is_no_way(&code) => {
                NoChatAnswer::WayLost(
                    match reasons_for(&terminal, detail.as_ref(), computer, service) {
                        Some(reasons) => ChatRefusal::NotThere {
                            code,
                            detail: detail.map(Box::new),
                            reasons,
                        },
                        None => ChatRefusal::WayLost(code),
                    },
                )
            }
            Some(ChatRefusal::Service {
                code,
                message,
                detail,
            }) if code.starts_with("fed_") => {
                let reasons = reasons_for(&terminal, detail.as_ref(), computer, service);
                let detail = match reasons {
                    Some(reasons) => Some(reasons.add_to(detail)),
                    None => detail,
                };
                NoChatAnswer::Refused(ChatRefusal::Service {
                    code,
                    message,
                    detail,
                })
            }
            Some(refusal) => NoChatAnswer::Refused(refusal),
            None => NoChatAnswer::WayLost(ChatRefusal::WayLost("unreadable".to_owned())),
        }),
        Err(error) => Err(match no_answer(&error) {
            NoAnswer::TooSlow => NoChatAnswer::TooSlow,
            NoAnswer::SessionOver => NoChatAnswer::SessionOver,
            NoAnswer::Refused(..) => NoChatAnswer::Refused(not_offered()),
            NoAnswer::Failed => NoChatAnswer::WayLost(ChatRefusal::WayLost("failed".to_owned())),
        }),
    }
}

/// The words of a service about a refusal.
fn refusal_in(body: &[u8]) -> Option<ChatRefusal> {
    let refused: Refused = serde_json::from_slice(body).ok()?;
    let message = refused.message.map(RawValue::get);
    let detail = refused.detail.map(RawValue::get);
    Some(ChatRefusal::Service {
        code: refused.code,
        message: message
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default(),
        detail: detail.and_then(|detail| serde_json::from_str(detail).ok()),
    })
}

/// Whether the computer itself says by this code that the service can't be reached just now. The service has said nothing then.
fn is_no_way(code: &str) -> bool {
    let meaning = || Refusal::from_word(code, RefusalDetail::default());
    code.starts_with("fed_") && matches!(meaning(), Refusal::Updating | Refusal::NotNow)
}

fn not_offered() -> ChatRefusal {
    ChatRefusal::Service {
        code: "fed_not_exposed".to_owned(),
        message: String::new(),
        detail: None,
    }
}

fn no_answer(error: &OriginCallError) -> NoAnswer {
    match error {
        OriginCallError::Deadline => NoAnswer::TooSlow,
        OriginCallError::SessionClosed => NoAnswer::SessionOver,
        // Not in the list of operations, or there as one that changes something.
        OriginCallError::MutationRequired | OriginCallError::SurfaceUnsupported => {
            NoAnswer::Refused(Refusal::NotAllowed, NOT_OFFERED.to_owned(), None)
        }
        OriginCallError::OutcomeUnknown { cause, .. } => match cause {
            Cause::DeadlinePassed => NoAnswer::TooSlow,
            Cause::ConnectionEnded => NoAnswer::SessionOver,
            _ => NoAnswer::Failed,
        },
        _ => NoAnswer::Failed,
    }
}

/// The answer to a look: also a refusal is one, if a service has said it.
pub(crate) fn look(result: Result<Terminal, OriginCallError>) -> Option<Said> {
    result.ok().and_then(|terminal| said(&terminal))
}

/// The words of a service. `None` for an error that can't be read.
fn said(terminal: &Terminal) -> Option<Said> {
    if terminal.kind != CallFrameKind::Error {
        return Some(Said::Body(terminal.body.clone()));
    }
    let refused: Refused = serde_json::from_slice(&terminal.body).ok()?;
    Some(Said::Refused {
        code: refused.code,
        message: (refused.message).and_then(|text| serde_json::from_str(text.get()).ok()),
        detail: (refused.detail).map(|detail| detail.get().as_bytes().to_vec()),
    })
}

/// The end of a change.
pub(crate) fn change(result: Result<(Terminal, MutationVerdict), OriginCallError>) -> ChangeEnd {
    match result {
        Ok((terminal, MutationVerdict::Ran)) => match said(&terminal) {
            // It looks like a refusal, and nothing was refused. When the connection was lost first, the library has an error of its own
            // for the same.
            Some(Said::Refused { code, .. }) if code == ANSWER_TOO_LARGE => {
                ChangeEnd::Unknown(UnknownCause::AnswerLeftOut)
            }
            Some(answer) => ChangeEnd::Ran(answer),
            None => ChangeEnd::Unknown(UnknownCause::NoReadableAnswer),
        },
        Ok((terminal, MutationVerdict::DidNotRun)) => {
            let refused = serde_json::from_slice::<Refused>(&terminal.body);
            let meaning = refused.map_or(Refusal::NotNow, |refused| match &*refused.code {
                // The words for an attachment, which only a change has.
                "fed_payload_too_large" => Refusal::TooLarge,
                "fed_payload_not_accepted" => Refusal::NotAllowed,
                _ => refused.meaning(),
            });
            ChangeEnd::DidNotRun(match meaning {
                Refusal::Updating => NotRun::Updating,
                Refusal::Restoring => NotRun::Restoring,
                Refusal::TooLarge => NotRun::TooLarge,
                Refusal::NotAllowed => NotRun::NotOffered,
                Refusal::NotUnderstood | Refusal::NotNow => NotRun::NotReady,
            })
        }
        // The computer has answered that it doesn't know.
        Ok((_, MutationVerdict::Unknown)) => ChangeEnd::Unknown(UnknownCause::NobodyKnows),
        // The library alone knows whether it's certain that nothing has happened.
        Err(error) => match error.verdict() {
            MutationVerdict::DidNotRun => ChangeEnd::DidNotRun(not_run(&error)),
            MutationVerdict::Ran | MutationVerdict::Unknown => ChangeEnd::Unknown(cause(&error)),
        },
    }
}

/// Why nobody knows what has become of a change.
fn cause(error: &OriginCallError) -> UnknownCause {
    let OriginCallError::OutcomeUnknown { cause, .. } = error else {
        // The answer was there, and something on this phone has failed with it.
        return UnknownCause::PhoneFailed;
    };
    match cause {
        Cause::DeadlinePassed => UnknownCause::DeadlinePassed,
        Cause::ConnectionEnded => UnknownCause::ConnectionEnded,
        Cause::NobodyKnows => UnknownCause::NobodyKnows,
        Cause::Stopped => UnknownCause::Stopped,
        Cause::AnswerLeftOut => UnknownCause::AnswerLeftOut,
        // Also for causes that a later version of the library brings.
        _ => UnknownCause::PhoneFailed,
    }
}

/// The end of a question that had its place among the changes. It has changed nothing, whatever became of it. A
/// refusal whose code begins with `fed_` comes from the computer itself and not from the service, so then it didn't run.
pub(crate) fn question(result: Result<Terminal, OriginCallError>) -> ChangeEnd {
    change(result.map(|terminal| {
        let refused = serde_json::from_slice::<Refused>(&terminal.body);
        let is_error = terminal.kind == CallFrameKind::Error;
        let is_its_own = refused.is_ok_and(|refused| refused.code.starts_with("fed_"));
        let verdict = if is_error && is_its_own {
            MutationVerdict::DidNotRun
        } else {
            MutationVerdict::Ran
        };
        (terminal, verdict)
    }))
}

fn not_run(error: &OriginCallError) -> NotRun {
    match error {
        OriginCallError::BodyTooLarge | OriginCallError::PayloadTooLarge => NotRun::TooLarge,
        OriginCallError::NotMutating
        | OriginCallError::MutationRequired
        | OriginCallError::SurfaceUnsupported
        | OriginCallError::FramingUnsupported
        | OriginCallError::PayloadUnsupported
        | OriginCallError::Coordinator(CoordinatorError::EffectsUnsupported) => NotRun::NotOffered,
        OriginCallError::SessionClosed
        | OriginCallError::CatalogNotReady
        // A later session has found out that the change never got there.
        | OriginCallError::NotSent
        | OriginCallError::Coordinator(
            CoordinatorError::Stopped
            // It has waited for its turn, and its session was over first.
            | CoordinatorError::SessionReplaced
            | CoordinatorError::RecoveryRequired
            | CoordinatorError::WriteTimedOut
            | CoordinatorError::Send(_),
        ) => NotRun::NoConnection,
        // Also when its time was over before it had its turn.
        _ => NotRun::NotReady,
    }
}

/// The end of a watch. `None` is an end without a word.
pub(crate) fn watch(error: Option<&WatchError>) -> WatchOver {
    WatchOver::Ended(match error {
        None => WatchEnd::NotNow,
        Some(WatchError::SessionClosed) => return WatchOver::SessionOver,
        Some(WatchError::Ended { reason, body }) => match reason.as_str() {
            // The session is replaced by a new one and takes nothing any more. It stays only for what is under way.
            "rotating" => return WatchOver::SessionOver,
            "module_error" => match serde_json::from_slice::<Refused>(body) {
                Ok(refused) if WatchEnd::from_word(&refused.code) == WatchEnd::TooLarge => {
                    WatchEnd::TooLarge
                }
                _ => WatchEnd::NotNow,
            },
            word => WatchEnd::from_word(word),
        },
        Some(WatchError::Refused { code }) => WatchEnd::from_refusal(code),
        Some(WatchError::Unsupported | WatchError::MissingServingLimit) => WatchEnd::NotAllowed,
        Some(
            WatchError::Limit
            | WatchError::IdExhausted
            | WatchError::WriteTimedOut
            | WatchError::Send(_)
            | WatchError::StateUnavailable,
        ) => WatchEnd::NotSent,
    })
}

/// The end of a watch for an open chat. What is no clean end and no word of the service is a way that was lost: the chat goes on
/// from what it holds then. Whether the session is over says [`watch`].
pub(crate) fn chat_watch(error: Option<&WatchError>) -> Result<(), ChatRefusal> {
    let refused = |code: &str| ChatRefusal::Service {
        code: code.to_owned(),
        message: String::new(),
        detail: None,
    };
    let lost = |why: &str| ChatRefusal::WayLost(why.to_owned());
    Err(match error {
        None => return Ok(()),
        Some(WatchError::Ended { reason, body }) => match reason.as_str() {
            "completed" => return Ok(()),
            "module_error" => refusal_in(body).unwrap_or_else(|| lost("unreadable")),
            word if matches!(
                WatchEnd::from_word(word),
                WatchEnd::TooLarge | WatchEnd::NotAllowed
            ) =>
            {
                refused(word)
            }
            word => lost(word),
        },
        Some(WatchError::Refused { code }) if is_no_way(code) => lost(code),
        Some(WatchError::Refused { code }) => refused(code),
        Some(WatchError::Unsupported | WatchError::MissingServingLimit) => not_offered(),
        Some(_) => lost("not sent"),
    })
}

/// Why a call of the joining has ended with nothing, and the same for the record.
///
/// The library sees to it that no text of the service is in its errors, only codes of small letters. `now` is the phone's time of day, a moment
/// after the answer: what the service says to wait counts from there, whatever its own clock says.
pub(crate) fn not_joined(error: &EnrollmentError, now: Millis) -> (JoinFailure, String) {
    match error {
        EnrollmentError::Transport(fault) => {
            let failure = match fault {
                Fault::ProxyUnreachable
                | Fault::ProxyRefused
                | Fault::ProxyWantsSignIn
                | Fault::Untrusted
                | Fault::Expired
                | Fault::WrongHost => JoinFailure::Proxy(crate::proxy::trouble_for(*fault)),
                _ => JoinFailure::NoConnection,
            };
            (failure, format!("no connection: {fault:?}"))
        }
        EnrollmentError::AppTooOld => (JoinFailure::AppTooOld, "426".to_owned()),
        EnrollmentError::Refusal {
            code,
            status,
            retry,
        } => {
            let failure = if *status == 503 && *retry > 0 {
                JoinFailure::ServiceBusy {
                    wait: Millis::try_from(retry.saturating_mul(1_000)).unwrap_or(Millis::MAX),
                }
            } else {
                refused(*status, code)
            };
            (failure, format!("{status} {code}"))
        }
        EnrollmentError::StartRefusal {
            code,
            status,
            retry,
            ..
        } => {
            let code = code.as_deref().unwrap_or("no code");
            let wait = retry.map(|wait| Millis::try_from(wait.as_millis()).unwrap_or(Millis::MAX));
            let until = wait.map(|wait| now.saturating_add(wait));
            let means = match (*status, wait, not_yet(code, until)) {
                (429, _, Some(refusal)) => JoinFailure::Refused(refusal),
                (503, Some(wait), _) => JoinFailure::ServiceBusy { wait },
                _ => refused(*status, code),
            };
            (means, format!("{status} {code}"))
        }
        EnrollmentError::Terminal { reason, .. } => {
            let refusal = match reason {
                TerminalReason::Cancelled | TerminalReason::AlreadyCancelled => {
                    JoinRefusal::Declined
                }
                TerminalReason::AccountNotActive => JoinRefusal::AccountNotActive,
                TerminalReason::AccountDeleted => JoinRefusal::AccountDeleted,
                TerminalReason::AccountDeletionPending => JoinRefusal::AccountDeletionPending,
                TerminalReason::NotFound => JoinRefusal::RequestNotFound,
                TerminalReason::Unconfirmed => JoinRefusal::Unconfirmed,
                // Also for reasons that a later version of the library brings.
                _ => JoinRefusal::Refused,
            };
            (JoinFailure::Refused(refusal), format!("{reason:?}"))
        }
        // The account has another key than the one that this phone knows.
        EnrollmentError::AccountKeyMismatch { .. } => (
            JoinFailure::Refused(JoinRefusal::Refused),
            "account_key_mismatch".to_owned(),
        ),
        EnrollmentError::AlreadyActive => (JoinFailure::AlreadyIn, "approved already".to_owned()),
        EnrollmentError::SealingKeyLost => (JoinFailure::SignInLost, "a key is gone".to_owned()),
        EnrollmentError::ActiveCredentialMismatch => {
            (JoinFailure::Broken, "another account or device".to_owned())
        }
        EnrollmentError::Invalid(_) => (JoinFailure::Broken, "without sense".to_owned()),
        EnrollmentError::AccountKeyUnproven(reason) => (
            JoinFailure::AccountKeyUnproven,
            format!("account_key_unproven: {reason}"),
        ),
        EnrollmentError::Provider(_) => (JoinFailure::Broken, "the phone's own keys".to_owned()),
        EnrollmentError::Task(_) => (JoinFailure::Broken, "a task has ended".to_owned()),
        EnrollmentError::Store(error) => {
            // The errors of the store hold no values.
            let why = own(error).map_or("the store".to_owned(), ToString::to_string);
            (JoinFailure::Broken, why)
        }
    }
}

/// Why the account doesn't take a request of the phone just now, if trying again at once can't help. **Only for the beginning.** Later on the
/// library waits by itself when it asks how a request stands, and a request that couldn't be withdrawn still waits. `until` is when it takes
/// the next one, if it has said so.
fn not_yet(code: &str, until: Option<Millis>) -> Option<JoinRefusal> {
    match code {
        "enrollment_cooldown" => Some(JoinRefusal::AskedBefore { until }),
        "pending_limit" => Some(JoinRefusal::TooManyWaiting),
        "rate_limited" => Some(JoinRefusal::TooManyTries { until }),
        _ => None,
    }
}

fn refused(status: u16, code: &str) -> JoinFailure {
    if status == 429 || status >= 500 {
        return JoinFailure::NoConnection;
    }
    JoinFailure::Refused(match code {
        "account_not_active" => JoinRefusal::AccountNotActive,
        "account_deleted" => JoinRefusal::AccountDeleted,
        "account_deletion_pending" => JoinRefusal::AccountDeletionPending,
        "enrollment_not_found" => JoinRefusal::RequestNotFound,
        "enrollment_cancelled" => JoinRefusal::Declined,
        "enrolled_elsewhere" => JoinRefusal::InAnotherAccount,
        "enroll_limit" => JoinRefusal::AccountFull,
        _ => JoinRefusal::Refused,
    })
}

/// Whether this refusal says that there is nothing left to withdraw.
pub(crate) fn is_over(error: &EnrollmentError) -> bool {
    let EnrollmentError::Refusal { status, code, .. } = error else {
        return false;
    };
    // The library ends a request for these when it asks how it stands.
    matches!(
        (*status, code.as_str()),
        (403, "account_not_active") | (404, "enrollment_not_found") | (409, "enrollment_cancelled")
    )
}

/// Whether a record of the library is at fault, and not the storage, the key of the file, or a connection. No later try will ever
/// read it. For errors of a function that only reads what is saved.
pub(crate) fn is_unreadable(error: &EnrollmentError) -> bool {
    match error {
        EnrollmentError::Invalid(_) | EnrollmentError::AccountKeyMismatch { .. } => true,
        EnrollmentError::Store(error) => own(error) == Some(&phone_store::Error::SealBroken),
        _ => false,
    }
}

/// The error of the phone's own store inside of one of the library's.
fn own(error: &StoreError) -> Option<&phone_store::Error> {
    match error {
        StoreError::Backend(error) => error.downcast_ref(),
        StoreError::Unsupported => None,
    }
}

/// How it has ended that this phone takes itself off its account. After an error, nothing has changed.
pub(crate) fn left(end: Result<OwnRemoval, ApprovalError>) -> Leaving {
    match end {
        Ok(OwnRemoval::Removed) => Leaving::Gone,
        // Without a connection nothing has changed. But for the person it's the same as an answer that got lost: they can only try
        // again, or sign out without the account's word.
        Ok(OwnRemoval::Unconfirmed { .. }) => Leaving::NotConfirmed,
        // The service says this of a phone that is gone, and also of one that has named the wrong one of its two keys.
        Err(error) if no_removal_answer(&error) => Leaving::NotConfirmed,
        Err(ApprovalError::Signer(SignerError::Cancelled)) => Leaving::Cancelled,
        Err(error) => Leaving::Refused(leave_refusal(&error).to_owned()),
    }
}

pub(crate) fn leave_preparation_failed(error: &ApprovalError) -> LeavePreparationFailure {
    if no_removal_answer(error) {
        LeavePreparationFailure::NotConfirmed
    } else {
        LeavePreparationFailure::Refused(leave_refusal(error).to_owned())
    }
}

pub(crate) fn confirmed_leave(end: Result<OwnRemoval, ApprovalError>) -> Leaving {
    // The same refusal in Ok(Unconfirmed) cannot tell whether an earlier signed request counted.
    match end {
        Err(ApprovalError::TooLate | ApprovalError::PreparedRemovalMismatch) => Leaving::Stale,
        Err(ApprovalError::Refused(refusal))
            if matches!(
                refusal.code,
                "challenge_expired" | "challenge_spent" | "removal_changed"
            ) =>
        {
            Leaving::Stale
        }
        end => left(end),
    }
}

fn no_removal_answer(error: &ApprovalError) -> bool {
    matches!(error, ApprovalError::Transport)
        || matches!(error, ApprovalError::Refused(refusal) if refusal.code == "removal_not_found")
}

fn leave_refusal(error: &ApprovalError) -> &'static str {
    match error {
        ApprovalError::Refused(refusal) => refusal.code,
        ApprovalError::Terminal(_) => "account_deleted",
        ApprovalError::Signer(SignerError::KeyLost) => "key_lost",
        ApprovalError::Signer(SignerError::Failed)
        | ApprovalError::WrongSignature
        | ApprovalError::DeviceKey => "not_signed",
        ApprovalError::TooLate => "too_late",
        ApprovalError::InvalidReply => "invalid_reply",
        ApprovalError::AppTooOld => "client_too_old",
        // Also for errors that a later version of the library brings.
        _ => "failed",
    }
}

/// How a pairing has ended, and whether the phone was connected to its account's service then.
pub(crate) fn paired(result: &QrPairingResult, account_reached: bool) -> PairingResult {
    match result {
        QrPairingResult::Paired(_) => PairingResult::Paired,
        QrPairingResult::Proved(_) => PairingResult::Proved,
        QrPairingResult::NotConfirmed => PairingResult::NotConfirmed,
        QrPairingResult::NotInAccount => PairingResult::NotInAccount,
        QrPairingResult::NotReady => PairingResult::NotReady,
        QrPairingResult::Declined => PairingResult::Declined,
        QrPairingResult::Expired => PairingResult::Expired,
        QrPairingResult::NoAnswer => PairingResult::NoAnswer,
        // Whether Android allows it is known only where Android can be asked. The work loop puts it in.
        QrPairingResult::NoNetworkPath => PairingResult::NoNetworkPath {
            local_network_allowed: true,
            account_reached,
        },
        QrPairingResult::ComputerOffline => PairingResult::ComputerOffline,
        QrPairingResult::NotAPairingCode => PairingResult::NotAPairingCode,
        QrPairingResult::NewerVersion => PairingResult::NewerVersion,
        // Also for results that a later version of the library brings.
        _ => PairingResult::Failed,
    }
}

/// How the comparing of a code has ended. `None` while it goes on.
///
/// **What the library calls `ResultNotReceived` is never a no:** the person has said that the codes are the same, and the computer may
/// have added this phone.
pub(crate) fn compared(state: &PairingState, target: &CauseTarget<'_>) -> Option<ConfirmResult> {
    Some(match state {
        PairingState::Granted => ConfirmResult::Paired,
        PairingState::ResultNotReceived { .. } => ConfirmResult::NoAnswer,
        PairingState::Cancelled => ConfirmResult::Cancelled,
        PairingState::NotGranted { reason, .. } => match reason {
            PairingFailure::ClassNotAllowed => ConfirmResult::PhonesNotAccepted,
            PairingFailure::Declined => ConfirmResult::Declined,
            PairingFailure::Expired => ConfirmResult::Expired,
            PairingFailure::PeerRefused => ConfirmResult::Refused,
            PairingFailure::Store => ConfirmResult::NotSaved,
            PairingFailure::Transport => ConfirmResult::NoConnection,
            PairingFailure::NotAdmitted
            | PairingFailure::Provider(_)
            | PairingFailure::Protocol
            | PairingFailure::WrongTarget
            | PairingFailure::Entropy => {
                ConfirmResult::Failed(reason.cause(target).map(Reasons::of_the_library))
            }
        },
        // Also for steps that a later version of the library brings. The page stays at the one it shows.
        _ => return None,
    })
}

/// How far a computer of an offer is.
pub(crate) fn offered(
    state: BatchTargetState,
    is_over: bool,
    target: &CauseTarget<'_>,
) -> OfferState {
    let failed =
        |why: PairingFailure| WhyNotPaired::Failed(why.cause(target).map(Reasons::of_the_library));
    OfferState::NotPaired(match state {
        BatchTargetState::Waiting => return OfferState::Waiting,
        BatchTargetState::Pairing => return OfferState::Pairing,
        // The phone's half of the yes is on its way.
        BatchTargetState::AwaitingGrant if !is_over => return OfferState::Pairing,
        BatchTargetState::AwaitingGrant | BatchTargetState::ResultNotReceived => {
            return OfferState::NoAnswer;
        }
        BatchTargetState::Granted => return OfferState::Paired,
        BatchTargetState::Mismatch => WhyNotPaired::Intercepted,
        BatchTargetState::KeyDisagrees => WhyNotPaired::NotInAccount,
        BatchTargetState::AlreadyPaired => WhyNotPaired::PairedAlready,
        BatchTargetState::Expired | BatchTargetState::Skipped(TargetCode::Expired) => {
            WhyNotPaired::RanOutOfTime
        }
        BatchTargetState::Skipped(code) => match code {
            TargetCode::NotAllowed => WhyNotPaired::NotAllowed,
            TargetCode::ClassNotAllowed => WhyNotPaired::PhonesNotAccepted,
            TargetCode::TargetUnavailable => WhyNotPaired::NotReached,
            // The computers have said no more than this code.
            _ => WhyNotPaired::Failed(None),
        },
        BatchTargetState::NotGranted(PairingFailure::ClassNotAllowed) => {
            WhyNotPaired::PhonesNotAccepted
        }
        BatchTargetState::NotGranted(PairingFailure::Expired) => WhyNotPaired::RanOutOfTime,
        BatchTargetState::NotGranted(why) => failed(why),
        BatchTargetState::Declined => failed(PairingFailure::Declined),
        BatchTargetState::Cancelled => WhyNotPaired::Failed(None),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use phone_store::Error;

    #[test]
    fn a_prepared_removal_mismatch_spends_only_a_known_failed_attempt() {
        // The driver normally rejects a changed target before the SDK gets as far as the binding check.
        assert_eq!(
            confirmed_leave(Err(ApprovalError::PreparedRemovalMismatch)),
            Leaving::Stale
        );
        assert_eq!(
            confirmed_leave(Ok(OwnRemoval::Unconfirmed {
                cause: ApprovalError::PreparedRemovalMismatch,
            })),
            Leaving::NotConfirmed
        );
    }

    #[test]
    fn a_wait_that_the_service_names_becomes_a_moment() {
        use std::time::Duration;
        const NOW: Millis = 1_798_000_000_000;
        let refused = |status, code: &str, retry| {
            let error = EnrollmentError::StartRefusal {
                stage: "enrollment",
                status,
                code: Some(code.to_owned()),
                retry,
            };
            not_joined(&error, NOW).0
        };
        let day = Some(Duration::from_secs(86_400));
        let until = Some(NOW + 86_400_000);
        for (status, code, retry, expected) in [
            (
                429,
                "enrollment_cooldown",
                day,
                JoinFailure::Refused(JoinRefusal::AskedBefore { until }),
            ),
            (
                429,
                "enrollment_cooldown",
                None,
                JoinFailure::Refused(JoinRefusal::AskedBefore { until: None }),
            ),
            (
                429,
                "rate_limited",
                day,
                JoinFailure::Refused(JoinRefusal::TooManyTries { until }),
            ),
            // Nobody waits for ever, and nothing overflows.
            (
                429,
                "rate_limited",
                Some(Duration::MAX),
                JoinFailure::Refused(JoinRefusal::TooManyTries {
                    until: Some(Millis::MAX),
                }),
            ),
            // Too many requests of this account wait for an answer. That's over as soon as one is answered on another device, so the time that
            // the service names isn't passed on.
            (
                429,
                "pending_limit",
                day,
                JoinFailure::Refused(JoinRefusal::TooManyWaiting),
            ),
            (
                503,
                "busy",
                day,
                JoinFailure::ServiceBusy { wait: 86_400_000 },
            ),
            (503, "busy", None, JoinFailure::NoConnection),
        ] {
            assert_eq!(refused(status, code, retry), expected, "{status} {code}");
        }
    }

    /// Throwing away what is only locked would make a request to join wait at the service for ever.
    #[test]
    fn only_a_record_that_no_later_try_can_read_counts_as_unreadable() {
        let own = |error: Error| EnrollmentError::Store(StoreError::Backend(Box::new(error)));
        assert!(is_unreadable(&own(Error::SealBroken)));
        assert!(is_unreadable(&EnrollmentError::Invalid(
            "no sense".to_owned()
        )));
        for error in [
            Error::Locked,
            Error::WrongKey,
            Error::Full,
            Error::Damaged,
            Error::System("a read error".to_owned()),
        ] {
            assert!(!is_unreadable(&own(error.clone())), "{error:?}");
        }
        assert!(!is_unreadable(&EnrollmentError::Transport(Fault::Other)));
        let other = StoreError::Backend("nobody is signed in".into());
        assert!(!is_unreadable(&EnrollmentError::Store(other)));
    }
}
#[test]
fn enrollment_transport_faults_keep_the_network_explanation() {
    use phone_join::ProxyTrouble;

    for (fault, why) in [
        (Fault::ProxyUnreachable, ProxyTrouble::NoAnswer),
        (Fault::ProxyRefused, ProxyTrouble::Refuses),
        (Fault::ProxyWantsSignIn, ProxyTrouble::WantsSignIn),
        (Fault::Untrusted, ProxyTrouble::Untrusted),
        (Fault::Expired, ProxyTrouble::Expired),
        (Fault::WrongHost, ProxyTrouble::WrongHost),
    ] {
        let (failure, _) = not_joined(&EnrollmentError::Transport(fault), 0);
        assert_eq!(failure, JoinFailure::Proxy(why));
    }
    let (failure, _) = not_joined(&EnrollmentError::Transport(Fault::Other), 0);
    assert_eq!(failure, JoinFailure::NoConnection);
}
