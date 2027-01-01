//! The proof for a computer that isn't paired any more.

use std::sync::Arc;

use async_trait::async_trait;
use cortexkit_fed_client::proof::{
    AppProof, PairingProof, PairingProofOutcome, ProofChallenge, ProofError, SessionProof,
};
use fed_core::identity::PublicKey;
use phone_store::DepartureView;

use crate::proofs::Proofs;

/// Signs with the key that was kept for the departure. The usual hook looks for the key of a pairing, and there is none, or the one of a
/// later pairing, which has nothing to do with this.
///
/// The question goes to Android in the usual way, and [`Proofs`] numbers it like those of the usual sessions. So a late answer to one of
/// them never counts for this one.
pub(super) struct DepartureProof {
    pub proofs: Arc<Proofs>,
    pub view: Arc<DepartureView>,
}

impl DepartureProof {
    async fn key(&self, computer: PublicKey) -> Result<String, ProofError> {
        let view = self.view.clone();
        Ok(tokio::task::spawn_blocking(move || view.proof_key(computer)).await??)
    }
}

#[async_trait]
impl AppProof for DepartureProof {
    /// Nobody pairs here, so no key is ever made.
    async fn pairing_proof(
        &self,
        _: PublicKey,
        _: ProofChallenge,
    ) -> Result<Option<PairingProof>, ProofError> {
        Ok(None)
    }

    async fn pairing_proof_settled(&self, _: PublicKey, _: ProofChallenge, _: PairingProofOutcome) {
    }

    async fn session_proof(
        &self,
        computer: PublicKey,
        challenge: ProofChallenge,
    ) -> Result<Option<SessionProof>, ProofError> {
        let key = self.key(computer).await?;
        let proof = self.proofs.signs(key.clone(), challenge).await;
        // Android can take a while. The departure may be over by now, or the phone in another account.
        let is_still_the_key = self.key(computer).await? == key;
        Ok(proof.filter(|_| is_still_the_key))
    }
}
