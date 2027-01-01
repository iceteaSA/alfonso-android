//! The deletion of the account: how it stands, and stopping it, with the phone's own token for the account. Neither needs a signature. And asking for it,
//! with the token and the proof of a sign-in that was made for that alone. **Those two come with each order and are kept nowhere here.**
//!
//! The client library has these calls, too, but only to the one real address, so no test could try them against another service. What
//! an answer means is read in `phone-devices`.

use std::sync::Arc;

use phone_core::Report;
use phone_core::phone_deletion::{Action, Event as Asking, Pass};
use phone_devices::{
    CallId, DeletionError, DeletionReadReply, DeletionRequestReply, DeletionView, Event,
    deletion_asked, deletion_cancelled, deletion_looked_at, deletion_read,
};
use phone_join::Secret;
use reqwest::Method;

use crate::computer::Shared;
use crate::record::{DevicesLine, Line};
use crate::requests::CallMode;
use crate::routes::service;

const READ: &str = "/v1/device/deletion";
const CANCEL: &str = "/v1/device/deletion/cancel";
/// At the service where the person signs in, and not at the one of the two above.
const ASK: &str = "/v1/account/deletion";
/// The service takes no calls from an app this old.
const TOO_OLD: u16 = 426;
/// The token isn't taken.
const REFUSED: u16 = 401;

impl Shared {
    /// Asks once how it stands.
    pub async fn reads_deletion(&self) -> Result<Option<DeletionView>, DeletionError> {
        let end = self
            .asks_about_the_deletion(Method::GET, READ, deletion_read)
            .await;
        self.note_deletion("deletion", end.as_ref().err());
        end
    }

    async fn asks_about_the_deletion<T>(
        &self,
        method: Method,
        path: &str,
        read: impl FnOnce(u16, &[u8]) -> Result<T, DeletionError>,
    ) -> Result<T, DeletionError> {
        let token = (self.token().await).map_err(|_| DeletionError::Transport)?;
        let address = service(&self.service.control_url, path).ok_or(DeletionError::Transport)?;
        let body = match method {
            Method::GET => Vec::new(),
            _ => b"{}".to_vec(),
        };
        let answer = self.requests.call(&method, address, &token, body).await;
        let (status, text) = answer.ok_or(DeletionError::Transport)?;
        self.was_answered(status == TOO_OLD);
        if status == REFUSED {
            self.note_refusal(token);
        }
        read(status, text.expose().as_bytes())
    }

    /// **Asks for the deletion of the account,** once.
    async fn asks_for_the_deletion(
        &self,
        pass: &Pass,
    ) -> Result<DeletionRequestReply, DeletionError> {
        let address = self.requests.address(ASK).ok_or(DeletionError::Transport)?;
        let (token, mode) = (pass.token.expose(), CallMode::WithProof(Some(&pass.proof)));
        let body = pass.target.body();
        let sent = (self.requests).call_with(&Method::POST, address, token, mode, body);
        let answer = sent.await.ok_or(DeletionError::Transport)?;
        let retry_after = answer.retry_after.as_ref().map(Secret::expose);
        deletion_asked(answer.status, retry_after, answer.body.expose().as_bytes())
    }

    async fn looks_at_the_deletion(
        &self,
        token: &Secret,
    ) -> Result<DeletionReadReply, DeletionError> {
        let address = self.requests.address(ASK).ok_or(DeletionError::Transport)?;
        let sent = (self.requests).call(&Method::GET, address, token.expose(), Vec::new());
        let (status, body) = sent.await.ok_or(DeletionError::Transport)?;
        deletion_looked_at(status, body.expose().as_bytes())
    }

    fn note_deletion(&self, what: &'static str, error: Option<&DeletionError>) {
        // The texts of these errors are the library's own, and nothing of an answer is in them.
        self.note(Line::Devices(match error {
            None => DevicesLine::Done(what),
            Some(error) => DevicesLine::NotDone(what, error.to_string()),
        }));
    }
}

/// Cancels it. **It's sent once,** and how that has ended is told once. Whoever hears that the answer was lost asks how it stands.
pub(crate) fn cancel(shared: &Arc<Shared>, call: CallId) {
    let its = shared.clone();
    shared.tasks.spawn(async move {
        let end = its
            .asks_about_the_deletion(Method::POST, CANCEL, deletion_cancelled)
            .await;
        its.note_deletion("cancel deletion", end.as_ref().err());
        let event = Event::DeletionAnswered(call, end);
        its.outlet.tell(Report::Devices(event));
    });
}

/// Something for asking for it. The end is told once.
pub(crate) fn take(shared: &Arc<Shared>, action: Action) {
    let its = shared.clone();
    let work = async move {
        let event = match action {
            Action::Send(request) => match its.sends(&request).await {
                Some(answer) => Asking::Answered(request.number, answer),
                None => Asking::NotAnswered(request.number),
            },
            Action::Request(call, pass) => {
                let end = its.asks_for_the_deletion(&pass).await;
                its.note_deletion("ask for deletion", end.as_ref().err());
                Asking::Requested(call, end)
            }
            Action::Look(call, token) => {
                let end = its.looks_at_the_deletion(&token).await;
                its.note_deletion("look at deletion", end.as_ref().err());
                Asking::Looked(call, end)
            }
            // Somebody would wait for these for ever.
            Action::Ask(..)
            | Action::Keep(_)
            | Action::Forget
            | Action::Pending(_)
            | Action::NoLongerPending(..)
            | Action::AccountEnded => {
                let why = "an action about the deletion that isn't the driver's".to_owned();
                return its.tasks.fail(why);
            }
        };
        its.outlet.tell(Report::Deleting(event));
    };
    shared.tasks.spawn(work);
}
