//! What the thread of the storage does for calls.

use phone_call::CallNumber;
use phone_store::{Error, KeptCallEnd, Sent};

use super::consent;

/// Something for the storage. The jobs are done in the order in which `phone_call` has given them: a line that is deleted mustn't come
/// back by a write from before.
pub(crate) enum CallJob {
    /// Keep the end of this call. The computer is asked for the call only when that has worked.
    Keep(CallNumber, KeptCallEnd),
    /// The end with this id isn't owed any more.
    Forget(String),
    /// Keep that the person has agreed that their voice goes to this company.
    KeepConsent(String),
}

/// What became of it.
pub(crate) enum CallStored {
    Kept(CallNumber, Result<(), Error>),
    /// It's still there. The next start finds it, and then the computer is told once more, which does no harm.
    NotForgotten(Error),
    ConsentKept(String, Result<(), Error>),
}

pub(crate) fn work(job: CallJob, sent: Result<&Sent, Error>) -> Option<CallStored> {
    match job {
        CallJob::Keep(call, end) => {
            let kept = sent.and_then(|sent| sent.keep_call_end(&end));
            Some(CallStored::Kept(call, kept))
        }
        CallJob::Forget(call) => {
            let gone = sent.and_then(|sent| sent.forget_call_end(&call));
            gone.err().map(CallStored::NotForgotten)
        }
        CallJob::KeepConsent(provider) => {
            let kept = consent::kept(&provider);
            let kept = sent.and_then(|sent| sent.keep_for_a_feature(&kept));
            Some(CallStored::ConsentKept(provider, kept))
        }
    }
}
