//! The client library's call for it.

use std::sync::Arc;

use async_trait::async_trait;
use cortexkit_fed_client::{ClientCoordinator, LeaveComputerOutcome};
use phone_store::DepartureOutcome;
use tokio_util::sync::CancellationToken;

use super::{Attempt, Leaver};

/// Each attempt has a coordinator of its own over the departure's store, which allows this one request to this one computer. The driver's
/// usual one never hears of it, and nobody gets a session out of it.
pub(super) struct TheLibrary;

#[async_trait]
impl Leaver for TheLibrary {
    async fn leave(&self, attempt: Attempt, stop: &CancellationToken) -> DepartureOutcome {
        let client = ClientCoordinator::new(attempt.view).with_proof(attempt.proof);
        let client = Arc::new(client);
        let outcome = client
            .leave_computer(&attempt.config, &attempt.pairing_id, attempt.time, stop)
            .await;
        // The call has waited for its own tasks. What the coordinator has begun beside them ends here, and only then the key may go.
        client.shutdown().await;
        means(&outcome)
    }
}

fn means(outcome: &LeaveComputerOutcome) -> DepartureOutcome {
    match outcome {
        LeaveComputerOutcome::Confirmed => DepartureOutcome::Confirmed,
        LeaveComputerOutcome::PairingChanged => DepartureOutcome::PairingChanged,
        LeaveComputerOutcome::RemovedByComputer => DepartureOutcome::RemovedByComputer,
        LeaveComputerOutcome::Unsupported => DepartureOutcome::Unsupported,
        // The library says this only when the request surely wasn't sent. An error of the store while it notes the request isn't among them.
        LeaveComputerOutcome::Failed(_) => DepartureOutcome::NotDispatched,
        // Also whatever a later version of the library brings.
        _ => DepartureOutcome::Unknown,
    }
}
