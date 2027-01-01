//! Taking this phone off its account.
//!
//! The library prepares a review without signing. Only confirmation spends it and asks for a signature. A phone with a registered
//! approval key asks the person once; otherwise the library signs with the phone's own key. Neither request uses an account token.

use std::sync::Mutex;

use async_trait::async_trait;
use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::approvals::{
    ApprovalError, ApprovalKey, ApprovalSigner, LastApproverWarning, OwnRemoval, P256PublicKey,
    PhoneRegistration, PreparedOwnRemoval, SignerError,
};
use phone_core::{Leaving, Report};
use phone_devices::Private;
use tokio::sync::oneshot;

use crate::account::end_for;
use crate::computer::{Shared, lock};
use crate::enrolling::read_pending;
use crate::meanings;
use crate::record::{JoiningLine, Line};
use crate::signatures::small_and_right;

type Signed = Result<Vec<u8>, SignerError>;

struct Waiting {
    review: u64,
    sender: oneshot::Sender<Signed>,
}

/// The question for the signature, while the library waits for the answer.
#[derive(Default)]
pub(crate) struct ToSign(Mutex<Option<Waiting>>);

impl ToSign {
    /// Hands over the end of Android's prompt. When nobody waits for one, it's thrown away.
    pub fn give(&self, review: u64, end: Signed) {
        if let Some(asks) = self.take(review) {
            let _ = asks.send(end);
        }
    }

    /// An older review cannot be in the slot while a newer one is being signed.
    pub fn is_older_than_waiter(&self, review: u64) -> bool {
        lock(&self.0)
            .as_ref()
            .is_some_and(|waiting| review < waiting.review)
    }

    fn take(&self, review: u64) -> Option<oneshot::Sender<Signed>> {
        lock(&self.0)
            .take_if(|waiting| waiting.review == review)
            .map(|waiting| waiting.sender)
    }
}

#[derive(PartialEq)]
struct Target {
    account: String,
    /// `None` when the account is installed; otherwise the ID of the pending enrollment.
    pending: Option<String>,
    registration: Option<PhoneRegistration>,
}

enum Prepared {
    Local,
    Remote(Box<PreparedRemote>),
}

struct PreparedRemote {
    target: Target,
    removal: PreparedOwnRemoval,
}

impl Prepared {
    fn target(&self) -> Option<&Target> {
        match self {
            Self::Local => None,
            Self::Remote(remote) => Some(&remote.target),
        }
    }

    fn warned(&self) -> bool {
        match self {
            Self::Local => false,
            Self::Remote(remote) => {
                remote.removal.last_approver_warning() == LastApproverWarning::Warned
            }
        }
    }
}

/// A review belongs only to the enrolling task that prepared it. Even a failed or forgotten one uses up its number.
#[derive(Default)]
pub(crate) struct Reviews {
    latest: u64,
    slot: Option<(u64, Prepared)>,
}

impl Reviews {
    pub async fn prepare(&mut self, shared: &Shared, review: u64) {
        if review <= self.latest {
            return;
        }
        self.latest = review;
        self.slot = None;
        let prepared = match prepare(shared).await {
            Ok(prepared) => {
                let warned = prepared.warned();
                self.slot = Some((review, prepared));
                Ok(warned)
            }
            Err(error) => {
                if matches!(error, ApprovalError::AppTooOld) {
                    shared.was_answered(true);
                }
                note_error(shared, "prepare leave", &error);
                Err(meanings::leave_preparation_failed(&error))
            }
        };
        shared.outlet.tell(Report::LeavePrepared(review, prepared));
    }

    pub fn forget(&mut self, review: u64) {
        self.take(review);
    }

    pub async fn confirm(&mut self, shared: &Shared, review: u64) {
        let end = match self.take(review) {
            Some(prepared) => confirm(shared, review, prepared).await,
            None => Leaving::Stale,
        };
        shared.outlet.tell(Report::Left(review, end));
    }

    /// Enrollment can change the target even when it stays in the same account.
    pub async fn check_target(&mut self, shared: &Shared) {
        if let Some((_, prepared)) = &self.slot
            && !matches!(read_target(shared).await, Ok(target) if target.as_ref() == prepared.target())
        {
            self.slot = None;
        }
    }

    fn take(&mut self, review: u64) -> Option<Prepared> {
        self.slot
            .take_if(|(number, _)| *number == review)
            .map(|(_, prepared)| prepared)
    }
}

async fn prepare(shared: &Shared) -> Result<Prepared, ApprovalError> {
    let Some(target) = read_target(shared).await? else {
        return Ok(Prepared::Local);
    };
    let keys = shared.keys().await.ok_or(ApprovalError::DeviceKey)?;
    let client = shared.approvals.client(&shared.service, keys)?;
    let removal = client
        .prepare_own_removal(&target.account, &*keys.pair, target.registration.as_ref())
        .await?;
    Ok(Prepared::Remote(Box::new(PreparedRemote {
        target,
        removal,
    })))
}

async fn confirm(shared: &Shared, review: u64, prepared: Prepared) -> Leaving {
    if !matches!(read_target(shared).await, Ok(target) if target.as_ref() == prepared.target()) {
        return Leaving::Stale;
    }
    let Prepared::Remote(remote) = prepared else {
        return Leaving::Gone;
    };
    let end = confirm_remote(shared, review, *remote).await;
    note_end(shared, review, &end);
    meanings::confirmed_leave(end)
}

async fn confirm_remote(
    shared: &Shared,
    review: u64,
    PreparedRemote { target, removal }: PreparedRemote,
) -> Result<OwnRemoval, ApprovalError> {
    let keys = shared.keys().await.ok_or(ApprovalError::DeviceKey)?;
    let client = shared.approvals.client(&shared.service, keys)?;
    let Some(registration) = target.registration else {
        return client.confirm_own_removal(&*keys.pair, None, removal).await;
    };
    let key = registration
        .validate()
        .map_err(|_| ApprovalError::InvalidRegistration)?;
    let approval = ApprovalKey {
        registration: &registration,
        signer: &Signer {
            shared,
            key,
            review,
        },
    };
    client
        .confirm_own_removal(&*keys.pair, Some(approval), removal)
        .await
}

fn note_end(shared: &Shared, review: u64, end: &Result<OwnRemoval, ApprovalError>) {
    if matches!(end, Err(ApprovalError::AppTooOld)) {
        shared.was_answered(true);
    }
    // A signature that comes now belongs to nothing any more, least of all to the next try.
    shared.to_sign.take(review);
    // An account that is being deleted is over for the phone, too, whatever it has asked for.
    match end {
        Err(why) | Ok(OwnRemoval::Unconfirmed { cause: why }) => note_error(shared, "leave", why),
        Ok(OwnRemoval::Removed) => {
            shared.note(Line::Joining(JoiningLine::Done("leave")));
            shared.departures.are_over();
        }
    }
}

fn note_error(shared: &Shared, what: &'static str, why: &ApprovalError) {
    // The library's texts are its own, and a refusal has a code of its own table.
    shared.note(Line::Joining(JoiningLine::NotDone(what, why.to_string())));
    if let ApprovalError::Terminal(reason) = why
        && let Some(end) = end_for(reason)
    {
        shared.account_over(end);
    }
}

async fn read_target(shared: &Shared) -> Result<Option<Target>, ApprovalError> {
    let read = shared.with_store(|store| {
        if let Some((account, _)) = store.account_pin().map_err(|_| ())? {
            return Ok(Some(Target {
                account,
                pending: None,
                registration: store.approval_key().map_err(|_| ())?,
            }));
        }
        // An approved enrollment may not have installed an account pin. Its device key is enough to leave.
        let pending = read_pending(store).map_err(|_| ())?;
        Ok::<_, ()>(pending.map(|pending| Target {
            account: pending.enrollment.account,
            pending: Some(pending.enrollment.enrollment_id),
            registration: None,
        }))
    });
    read.await
        .and_then(Result::ok)
        .ok_or(ApprovalError::Transport)
}

/// Asks Android for the signature, by way of the work loop.
struct Signer<'a> {
    shared: &'a Shared,
    key: P256PublicKey,
    review: u64,
}

#[async_trait]
impl ApprovalSigner for Signer<'_> {
    async fn sign(&self, message: &[u8]) -> Signed {
        let (give, given) = oneshot::channel();
        *lock(&self.shared.to_sign.0) = Some(Waiting {
            review: self.review,
            sender: give,
        });
        let message_to_sign = Private(message.to_vec());
        (self.shared.outlet).tell(Report::LeavingToSign(self.review, message_to_sign));
        let signature = given.await.unwrap_or(Err(SignerError::Cancelled))?;
        // A wrong one would only be refused, by the library or by the service. Here it doesn't get as far.
        small_and_right(&signature, message, &self.key).ok_or(SignerError::Failed)
    }
}
