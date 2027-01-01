//! The way of the proof that this is a genuine app: from the library to the work loop, and back.
//!
//! Only Android can make a key and sign with it. At a pairing the library asks for the certificates of a new key, and in each new
//! session for a signature with it. It waits 15 and 2 seconds, and goes on without the proof then.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use cortexkit_fed_client::added_computer::prepare_proof;
use cortexkit_fed_client::proof::{
    AppProof, PairingProof, PairingProofOutcome, ProofChallenge, ProofError, SessionProof,
};
use fed_core::identity::PublicKey;
use phone_core::{ProofAnswer, ProofNumber, Report};
use phone_store::{LibraryStore, Standing};
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::computer::lock;
use crate::outlet::Outlet;
use crate::signatures::small;

/// **A guard:** after this time Android will never answer. It's much longer than the library waits, on purpose. A key that comes
/// too late for the library is still told to be deleted, and that only works when somebody hears that it's there.
const NEVER: Duration = Duration::from_secs(120);

/// The questions that are open.
pub(crate) struct Proofs {
    store: Arc<LibraryStore>,
    outlet: Arc<Outlet>,
    last: AtomicU64,
    open: Mutex<HashMap<ProofNumber, oneshot::Sender<Option<ProofAnswer>>>>,
    reported: Arc<Mutex<HashSet<String>>>,
}

impl Proofs {
    pub fn new(store: Arc<LibraryStore>, outlet: Arc<Outlet>) -> Self {
        Self {
            store,
            outlet,
            last: AtomicU64::new(0),
            open: Mutex::default(),
            reported: Arc::default(),
        }
    }

    /// Takes an answer. One that nobody waits for any more is thrown away.
    pub fn answer(&self, proof: ProofNumber, answer: Option<ProofAnswer>) {
        if let Some(waits) = lock(&self.open).remove(&proof) {
            let _ = waits.send(answer);
        }
    }

    pub(crate) async fn addition_proof(
        self: &Arc<Self>,
        account: &str,
        computer: PublicKey,
        challenge: [u8; 32],
    ) -> Option<phone_add::MadeProof> {
        use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
        let hook = Arc::new(AddProof {
            offered: Arc::new(OfferedAddProof {
                proofs: self.clone(),
                account: account.into(),
                name: Mutex::default(),
                runtime: tokio::runtime::Handle::current(),
            }),
        });
        let prepared = prepare_proof(computer, challenge, hook.clone()).await?;
        let cortexkit_add_computer::Proof::AndroidKeyAttestation { chain } = prepared.proof()
        else {
            return None;
        };
        let chain = chain
            .iter()
            .map(|cert| URL_SAFE_NO_PAD.decode(cert).ok().map(phone_add::Bytes::new))
            .collect::<Option<_>>()?;
        // The state machine now owns the usable key; until then the offer
        // retires itself, also when the future was dropped.
        let key = lock(&hook.offered.name).take()?;
        Some(phone_add::MadeProof { key, chain })
    }

    pub(crate) async fn retire_add_proof(&self, account: String, key: String) {
        let store = self.store.clone();
        if matches!(
            tokio::task::spawn_blocking(move || store.drop_add_proof(&account, &key)).await,
            Ok(Ok(()))
        ) {
            self.report_retirements().await;
        }
    }

    /// Asks Android by way of the work loop, and waits. The question ends with whoever waits here.
    async fn ask(&self, question: impl FnOnce(ProofNumber) -> Report) -> Option<ProofAnswer> {
        let number = ProofNumber(self.last.fetch_add(1, Ordering::Relaxed) + 1);
        let (answer, answered) = oneshot::channel();
        lock(&self.open).insert(number, answer);
        let _open = Open {
            proofs: self,
            number,
        };
        self.outlet.tell(question(number));
        answered.await.ok().flatten()
    }

    /// Has Android sign for a session with this key. `None` when it gives no signature.
    pub async fn signs(&self, key: String, challenge: ProofChallenge) -> Option<SessionProof> {
        let answer = self.ask(|proof| Report::ProofWanted {
            proof,
            key,
            challenge: *challenge.as_bytes(),
        });
        match answer.await {
            Some(ProofAnswer::Signature(signature)) => {
                small(&signature).map(|signature| SessionProof::AndroidKey { signature })
            }
            // Certificates are no answer to this question.
            Some(ProofAnswer::Chain(_)) | None => None,
        }
    }

    /// Proof settlement and a roster refresh can observe the same retired key.
    /// Compare the actual pending keys, not the number of computers: a replacement
    /// can retire a key without changing that number. Only the store authorizes deletion.
    pub(crate) async fn report_retirements(&self) {
        let reported = self.reported.clone();
        let store = self.store.clone();
        let outlet = self.outlet.clone();
        let check = tokio::task::spawn_blocking(move || {
            // Serialize snapshots so a slower read cannot replace a newer one.
            let mut last = lock(&reported);
            let Ok(keys) = store.proof_keys() else {
                // Ask the work loop for a fresh read rather than assuming there is no work.
                return outlet.tell(Report::ProofKeysAreOver);
            };
            let pending: HashSet<_> = keys
                .into_iter()
                .filter(|key| key.standing == Standing::ToDelete)
                .map(|key| key.name)
                .collect();
            let added = !pending.is_subset(&last);
            *last = pending;
            // Report here too: cancellation of the waiter must not hide an observed key.
            if added {
                outlet.tell(Report::ProofKeysAreOver);
            }
        });
        if check.await.is_err() {
            self.outlet.tell(Report::ProofKeysAreOver);
        }
    }

    /// Takes in what became of the key that was made for this challenge.
    async fn settle(&self, challenge: ProofChallenge, outcome: PairingProofOutcome) {
        let store = self.store.clone();
        let settle = move || store.settle_proof_key(challenge.as_bytes(), outcome);
        // When it can't be written, the key stays in the list as one that was offered. It costs nothing there, and the next pairing
        // with this computer gives it up.
        if let Ok(Ok(true)) = tokio::task::spawn_blocking(settle).await {
            self.report_retirements().await;
        }
    }

    async fn make(
        &self,
        computer: PublicKey,
        challenge: ProofChallenge,
    ) -> Result<Option<PairingProof>, ProofError> {
        let store = self.store.clone();
        let offer = move || store.offer_proof_key(computer, challenge.as_bytes());
        // The name is on the storage before Android makes the key.
        let key = tokio::task::spawn_blocking(offer).await??;
        if let Some(proof) = self.proof_for_key(key, challenge).await {
            return Ok(Some(proof));
        }
        self.settle(challenge, PairingProofOutcome::NotUsed).await;
        Ok(None)
    }

    async fn proof_for_key(&self, key: String, challenge: ProofChallenge) -> Option<PairingProof> {
        let answer = self.ask(|proof| Report::NewProofKeyWanted {
            proof,
            key,
            challenge: *challenge.as_bytes(),
        });
        if let Ok(Some(ProofAnswer::Chain(chain))) = timeout(NEVER, answer).await {
            return Some(PairingProof::AndroidKey { chain });
        }
        None
    }
}

struct AddProof {
    offered: Arc<OfferedAddProof>,
}

struct OfferedAddProof {
    proofs: Arc<Proofs>,
    account: String,
    name: Mutex<Option<String>>,
    runtime: tokio::runtime::Handle,
}

impl Drop for OfferedAddProof {
    fn drop(&mut self) {
        if let Some(key) = lock(&self.name).take() {
            let account = std::mem::take(&mut self.account);
            let proofs = self.proofs.clone();
            self.runtime
                .spawn(async move { proofs.retire_add_proof(account, key).await });
        }
    }
}

#[async_trait]
impl AppProof for AddProof {
    async fn pairing_proof(
        &self,
        computer: PublicKey,
        challenge: ProofChallenge,
    ) -> Result<Option<PairingProof>, ProofError> {
        let offered = self.offered.clone();
        let key = tokio::task::spawn_blocking(move || {
            let key = offered.proofs.store.offer_add_proof_key(
                &offered.account,
                computer,
                challenge.as_bytes(),
            )?;
            *lock(&offered.name) = Some(key.clone());
            Ok::<_, phone_store::Error>(key)
        })
        .await??;
        Ok(self.offered.proofs.proof_for_key(key, challenge).await)
    }

    async fn pairing_proof_settled(&self, _: PublicKey, _: ProofChallenge, _: PairingProofOutcome) {
        // The exact alias is retired by OfferedAddProof or the addition's store transaction.
    }

    async fn session_proof(
        &self,
        _: PublicKey,
        _: ProofChallenge,
    ) -> Result<Option<SessionProof>, ProofError> {
        Ok(None)
    }
}

/// A question that is open. The library drops it when its time is up.
struct Open<'a> {
    proofs: &'a Proofs,
    number: ProofNumber,
}

impl Drop for Open<'_> {
    fn drop(&mut self) {
        lock(&self.proofs.open).remove(&self.number);
    }
}

/// The hook for the pairings and the sessions.
#[async_trait]
impl AppProof for Proofs {
    async fn pairing_proof(
        &self,
        computer: PublicKey,
        challenge: ProofChallenge,
    ) -> Result<Option<PairingProof>, ProofError> {
        self.make(computer, challenge).await
    }

    /// The end of a pairing can come when the next one with the same computer has begun, for example when Android was slow with
    /// the key. The challenge says whose key it is.
    async fn pairing_proof_settled(
        &self,
        _computer: PublicKey,
        challenge: ProofChallenge,
        outcome: PairingProofOutcome,
    ) {
        self.settle(challenge, outcome).await;
    }

    async fn session_proof(
        &self,
        computer: PublicKey,
        challenge: ProofChallenge,
    ) -> Result<Option<SessionProof>, ProofError> {
        let store = self.store.clone();
        let key = tokio::task::spawn_blocking(move || store.proof_key(computer)).await??;
        // Without a key there is nothing to ask for.
        let Some(key) = key else {
            return Ok(None);
        };
        Ok(self.signs(key, challenge).await)
    }
}
