//! Only the SDK checks the challenge and receipt and owns the signed retry bytes.

use std::sync::Arc;

use async_trait::async_trait;
use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::approvals::{
    ApprovalClient, ApprovalError, ApprovalKey, ApprovalSigner, LastApproverWarning, OtherRemoval,
    OtherRemovalRetry, OtherRemovalTarget, P256PublicKey, PreparedOtherRemoval, RemovalEntry,
    RemovalRoster, RemovalScope,
};
use cortexkit_fed_client::control::{RegistryStore as _, account_binding_for_pin};
use fed_core::identity::PublicKey;
use fed_core::rdv::RegistryRow;
use phone_core::RemovingReport;
use phone_devices::account_removal::{
    Account, CheckedConfirmation, CheckedPreview, CheckedTarget, ConfirmGate, Correlation,
    DecisionResult, DeviceRecordOffer, GateAnswer, GateRequest, PrepareResult, ReviewedTarget,
};
use phone_devices::{PhoneRegistration, Private, RosterPlatform, SignerError};
use remove_computer::{Decision, Entry, Preview, Refusal, Roster};
use tokio::sync::oneshot;
use zeroize::Zeroizing;

use super::{Session, Signed, Waiting};
use crate::computer::{Shared, lock};
use crate::roster::removal_row;
use crate::routes::service;
use crate::signatures::small_and_right;

pub(super) async fn offer(shared: &Arc<Shared>, account: &Account) -> Option<DeviceRecordOffer> {
    if lock(&shared.proxy).is_none() {
        return None;
    }
    let address = service(&shared.service.control_url, "/v1/device/record")?;
    let account = account.id.0.clone();
    let id = account.clone();
    let token = shared
        .with_store(move |store| {
            let (owner, _) = store.account_pin().ok()??;
            if owner != id {
                return None;
            }
            store.renewal_token().ok().map(Zeroizing::new)
        })
        .await??;
    shared
        .device_offers(&account, address, phone_join::Secret::new(token.as_str()))
        .await
        .map(|offers| offers.removal)
}

pub(super) async fn prepare(
    shared: &Shared,
    session: &Session,
    target: ReviewedTarget,
) -> Result<PreparedOtherRemoval, PrepareFailure> {
    let Way {
        client,
        registration,
        token,
        row,
    } = way(shared, session, Some(&target))
        .await
        .map_err(prepare_failed)?
        // The SDK requires a registration even to prepare. Don't send an unchecked challenge request.
        .ok_or(PrepareFailure::Refused(Refusal::NoKey))?;
    let row = row.ok_or(PrepareFailure::Refused(Refusal::Gone))?;
    let reviewed = removal_row(&row).as_ref().map(ReviewedTarget::from);
    if reviewed.as_ref() != Some(&target) {
        return Err(PrepareFailure::Refused(Refusal::Changed));
    }
    let target =
        OtherRemovalTarget::from_registry(&session.account.id.0, &row).map_err(prepare_failed)?;
    client
        .prepare_other_removal(&token, &registration, target)
        .await
        .map_err(prepare_failed)
}

pub(super) fn preview(prepared: &PreparedOtherRemoval, handle: u64) -> CheckedPreview {
    let target = prepared.target();
    CheckedPreview {
        target: checked_target(
            target.account(),
            target.device_id(),
            target.ed25519_pubkey_hex(),
            target.platform(),
        ),
        value: Private(Preview {
            prepared: handle,
            whole: prepared.scope() == RemovalScope::Account,
            entries: entries(prepared.entries()),
            last_approver: prepared.last_approver_warning() == LastApproverWarning::Warned,
        }),
    }
}

pub(super) async fn confirm(
    shared: &Shared,
    session: &Session,
    correlation: Correlation,
    prepared: PreparedOtherRemoval,
) -> (DecisionResult, Option<OtherRemovalRetry>) {
    let end = async {
        let Way {
            client,
            registration,
            token,
            ..
        } = way(shared, session, None)
            .await?
            .ok_or(ApprovalError::InvalidRegistration)?;
        let key = registration
            .validate()
            .map_err(|_| ApprovalError::InvalidRegistration)?;
        let signer = Signer {
            shared,
            session,
            correlation,
            registration: &registration,
            key,
        };
        let approval = ApprovalKey {
            registration: &registration,
            signer: &signer,
        };
        client
            .confirm_other_removal(&token, approval, prepared)
            .await
    }
    .await;
    match end {
        Ok(end) => decision(end),
        Err(error) => (decision_failed(error), None),
    }
}

pub(super) async fn retry(
    shared: &Shared,
    session: &Session,
    retry: OtherRemovalRetry,
) -> (DecisionResult, Option<OtherRemovalRetry>) {
    let Ok(Some(Way {
        client,
        registration,
        token,
        ..
    })) = way(shared, session, None).await
    else {
        // Nothing was sent, so the signed request can still be repeated. A replaced registration drops it, see `invalidate`.
        return (DecisionResult::Unknown, Some(retry));
    };
    decision(
        client
            .retry_other_removal(&token, &registration, retry)
            .await,
    )
}

fn decision(end: OtherRemoval) -> (DecisionResult, Option<OtherRemovalRetry>) {
    match end {
        OtherRemoval::Removed(receipt) => {
            let view = &receipt.removal;
            let confirmed = view.x25519_pubkey_hex.as_deref().and_then(|device| {
                CheckedConfirmation::new(
                    checked_target(
                        &view.account,
                        device,
                        &view.ed25519_pubkey_hex,
                        &view.platform,
                    ),
                    Decision::Confirmed {
                        whole: receipt.scope == RemovalScope::Account,
                        entries: entries(&receipt.entries),
                        finished: view.state == "removed",
                    },
                )
            });
            (
                confirmed.map_or(DecisionResult::Unknown, DecisionResult::Confirmed),
                None,
            )
        }
        // Even a definite refusal to repeat the request says nothing about the first attempt.
        OtherRemoval::Unconfirmed { retry, .. } => (DecisionResult::Unknown, retry),
    }
}

fn checked_target(owner: &str, x: &str, ed: &str, platform: &str) -> CheckedTarget {
    CheckedTarget {
        owner: Private(owner.to_owned()),
        x25519_pubkey_hex: Private(x.to_owned()),
        ed25519_pubkey_hex: Private(ed.to_owned()),
        platform: Private(RosterPlatform::from_registry(platform)),
    }
}

fn entries(entries: &[RemovalEntry]) -> Vec<Entry> {
    entries
        .iter()
        .map(|entry| Entry {
            roster: match entry.roster() {
                RemovalRoster::Rendezvous => Roster::Devices,
                RemovalRoster::Machine => Roster::Keys,
            },
            id: entry.device_id().to_owned(),
        })
        .collect()
}

pub(super) enum PrepareFailure {
    Unreachable,
    Refused(Refusal),
    ServiceWithdrawn,
}

impl From<PrepareFailure> for PrepareResult {
    fn from(failure: PrepareFailure) -> Self {
        match failure {
            PrepareFailure::Unreachable => Self::Unreachable,
            PrepareFailure::Refused(no) => Self::Refused(no),
            PrepareFailure::ServiceWithdrawn => Self::ServiceWithdrawn,
        }
    }
}

fn prepare_failed(error: ApprovalError) -> PrepareFailure {
    match error {
        ApprovalError::Refused(no) if no.status == 404 && no.code == "removal_not_found" => {
            PrepareFailure::ServiceWithdrawn
        }
        ApprovalError::Refused(no) => PrepareFailure::Refused(Refusal::of(no.status, no.code)),
        ApprovalError::UnsupportedRemovalTarget => PrepareFailure::Refused(Refusal::NotAllowed),
        ApprovalError::RemovalIsSelf => PrepareFailure::Refused(Refusal::Other),
        // An unknown refusal and a malformed reply look the same to the SDK. Neither proves withdrawal.
        _ => PrepareFailure::Unreachable,
    }
}

fn decision_failed(error: ApprovalError) -> DecisionResult {
    match error {
        ApprovalError::Refused(no) if no.status == 404 && no.code == "removal_not_found" => {
            DecisionResult::ServiceWithdrawn
        }
        ApprovalError::Refused(no) => DecisionResult::Refused(Refusal::of(no.status, no.code)),
        ApprovalError::Signer(SignerError::Cancelled) => DecisionResult::CancelledOrLost,
        ApprovalError::TooLate => DecisionResult::Refused(Refusal::TooLate),
        ApprovalError::Signer(_) | ApprovalError::WrongSignature => {
            DecisionResult::Refused(Refusal::Other)
        }
        _ => DecisionResult::Unknown,
    }
}

struct Way {
    client: Arc<ApprovalClient>,
    registration: PhoneRegistration,
    token: Zeroizing<String>,
    row: Option<RegistryRow>,
}

async fn way(
    shared: &Shared,
    session: &Session,
    target: Option<&ReviewedTarget>,
) -> Result<Option<Way>, ApprovalError> {
    if lock(&shared.proxy).is_none() {
        return Err(ApprovalError::Transport);
    }
    let id = session.account.id.0.clone();
    let target = target.map(|target| target.identity.0.clone());
    let read = shared
        .with_store(move |store| {
            let pin = store.account_pin().map_err(|_| ApprovalError::Transport)?;
            let Some((account, pin)) = pin.filter(|(account, _)| *account == id) else {
                return Err(ApprovalError::InvalidRegistration);
            };
            let registration = store.approval_key().map_err(|_| ApprovalError::Transport)?;
            let Some(registration) = registration else {
                return Ok(None);
            };
            if registration.account != account {
                return Err(ApprovalError::InvalidRegistration);
            }
            let own = store
                .device_keys()
                .map_err(|_| ApprovalError::DeviceKey)?
                .ok_or(ApprovalError::DeviceKey)?
                .public();
            let row = if let Some(target) = target {
                let key = PublicKey::from_hex(target.x25519_pubkey_hex())
                    .map_err(|_| ApprovalError::InvalidRemovalTarget)?;
                if key == own {
                    return Err(ApprovalError::RemovalIsSelf);
                }
                let binding = account_binding_for_pin(&account, &pin);
                store
                    .registry_row(&binding, key)
                    .map_err(|_| ApprovalError::Transport)?
                    .filter(|row| {
                        row.ed25519_pubkey_hex == target.ed25519_pubkey_hex()
                            && row.enrollment_id == target.enrollment_id()
                    })
            } else {
                None
            };
            let token = store
                .renewal_token()
                .map_err(|_| ApprovalError::Transport)?;
            Ok(Some((own, registration, row, Zeroizing::new(token))))
        })
        .await
        .ok_or(ApprovalError::Transport)?;
    let mut state = lock(&session.inner);
    if session.ended.is_cancelled() {
        return Err(ApprovalError::Signer(SignerError::Cancelled));
    }
    let (own, registration, row, token) = match read {
        Ok(None) => {
            state.invalidate();
            return Ok(None);
        }
        Err(ApprovalError::InvalidRegistration) => {
            state.invalidate();
            return Err(ApprovalError::InvalidRegistration);
        }
        Err(error) => return Err(error),
        Ok(Some(way)) => way,
    };
    if state.replaced
        || state
            .client
            .as_ref()
            .is_some_and(|(saved, _)| *saved != registration)
    {
        state.invalidate();
        return Err(ApprovalError::InvalidRegistration);
    }
    let client = match &state.client {
        Some((_, client)) => client.clone(),
        None => {
            let client = Arc::new(ApprovalClient::new(&shared.service, own)?);
            state.client = Some((registration.clone(), client.clone()));
            client
        }
    };
    Ok(Some(Way {
        client,
        registration,
        token,
        row,
    }))
}

impl super::SessionState {
    fn invalidate(&mut self) {
        self.replaced = true;
        self.handles.clear();
        self.client = None;
        for call in self.calls.values_mut() {
            call.waiting = None;
        }
    }
}

struct Signer<'a> {
    shared: &'a Shared,
    session: &'a Session,
    correlation: Correlation,
    registration: &'a PhoneRegistration,
    key: P256PublicKey,
}

impl Signer<'_> {
    async fn pass(&self, gate: ConfirmGate) -> Result<(), SignerError> {
        let request = GateRequest {
            correlation: self.correlation,
            gate,
        };
        let (give, given) = oneshot::channel();
        self.session.wait(
            &self.shared.outlet,
            self.correlation,
            Waiting::Gate(request, give),
            RemovingReport::Gate(request),
        )?;
        if given.await != Ok(GateAnswer::Allow) {
            return Err(SignerError::Cancelled);
        }
        // The store may have replaced the key while Android was asking. Do not hand over its old signature.
        let (owner, key) = (self.session.account.id.0.clone(), self.registration.clone());
        let current = self
            .shared
            .with_store(move |store| {
                let account = store.account_pin().ok()?;
                let saved = store.approval_key().ok()?;
                Some(
                    account.is_some_and(|(account, _)| account == owner)
                        && saved.as_ref() == Some(&key),
                )
            })
            .await
            .flatten();
        match current {
            Some(true) => Ok(()),
            Some(false) => {
                lock(&self.session.inner).invalidate();
                Err(SignerError::KeyLost)
            }
            None => Err(SignerError::Failed),
        }
    }
}

#[async_trait]
impl ApprovalSigner for Signer<'_> {
    async fn sign(&self, message: &[u8]) -> Signed {
        self.pass(ConfirmGate::BeforePrompt).await?;
        let (give, given) = oneshot::channel();
        self.session.wait(
            &self.shared.outlet,
            self.correlation,
            Waiting::Signature(give),
            RemovingReport::ToSign(self.correlation, Private(message.to_vec())),
        )?;
        let signature = Zeroizing::new(given.await.unwrap_or(Err(SignerError::Cancelled))?);
        let signature =
            small_and_right(&signature, message, &self.key).ok_or(SignerError::Failed)?;
        let mut signature = Zeroizing::new(signature);
        self.pass(ConfirmGate::BeforeSignature).await?;
        Ok(std::mem::take(&mut *signature))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_route_withdrawal_is_not_a_missing_target() {
        let not_found = |code| {
            ApprovalError::Refused(cortexkit_fed_client::approvals::Refusal {
                code,
                status: 404,
                retry_after_s: None,
            })
        };
        assert_eq!(
            PrepareResult::from(prepare_failed(not_found("removal_not_found"))),
            PrepareResult::ServiceWithdrawn
        );
        assert_eq!(
            decision_failed(not_found("removal_not_found")),
            DecisionResult::ServiceWithdrawn
        );
        assert_eq!(
            PrepareResult::from(prepare_failed(not_found("target_not_found"))),
            PrepareResult::Refused(Refusal::Gone)
        );
        assert_eq!(
            decision_failed(not_found("target_not_found")),
            DecisionResult::Refused(Refusal::Gone)
        );
    }
}
