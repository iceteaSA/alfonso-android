//! What stands in for the client library when a removed computer is told that the phone has left.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use cortexkit_fed_client::proof::{ProofChallenge, SessionProof};
use fed_core::identity::PublicKey;
use phone_store::DepartureOutcome;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use crate::computer::lock;
use crate::departing::{Attempt, Leaver};

/// Whom an attempt was for, and with what.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dialed {
    /// The computer.
    pub computer: PublicKey,
    /// What the computer calls the pairing that is over.
    pub pairing_id: String,
    /// Where it's looked for, in this order.
    pub addresses: Vec<String>,
    /// It may take the way over the account's relay.
    pub has_relay: bool,
}

/// What has happened in an attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeaverSeen {
    /// It has begun.
    Began(Dialed),
    /// Android's signature has come. It's empty when there was none.
    Signed(Vec<u8>),
    /// The driver wants it to end.
    Stopped,
    /// Nothing of it runs any more.
    Ended(DepartureOutcome),
}

type AtTheBeginning = Box<dyn Fn(&Dialed) + Send + Sync>;

/// Makes no connection. The test says what comes of each attempt and when it ends.
#[derive(Clone)]
pub struct FakeLeaver(Arc<Fake>);

struct Fake {
    log: Mutex<Vec<LeaverSeen>>,
    /// What comes of the next attempts, one after the other. After the last one nothing reaches a computer.
    outcomes: Mutex<VecDeque<DepartureOutcome>>,
    /// What comes of one that was stopped.
    stopped: Mutex<DepartureOutcome>,
    asks_android: Mutex<bool>,
    /// While it holds, no attempt ends by itself. With the second word none ends after a stop either.
    holds: watch::Sender<(bool, bool)>,
    at_the_beginning: Mutex<Option<AtTheBeginning>>,
}

impl Default for FakeLeaver {
    fn default() -> Self {
        Self(Arc::new(Fake {
            log: Mutex::default(),
            outcomes: Mutex::default(),
            stopped: Mutex::new(DepartureOutcome::NotDispatched),
            asks_android: Mutex::default(),
            holds: watch::Sender::default(),
            at_the_beginning: Mutex::default(),
        }))
    }
}

impl FakeLeaver {
    pub(crate) fn shared(&self) -> Arc<dyn Leaver> {
        self.0.clone()
    }

    /// Everything so far.
    pub fn log(&self) -> Vec<LeaverSeen> {
        lock(&self.0.log).clone()
    }

    /// The attempts so far.
    pub fn attempts(&self) -> Vec<Dialed> {
        let began = |line| match line {
            LeaverSeen::Began(dialed) => Some(dialed),
            _ => None,
        };
        self.log().into_iter().filter_map(began).collect()
    }

    /// This comes of the next attempt that has no other outcome yet.
    pub fn then(&self, outcome: DepartureOutcome) {
        lock(&self.0.outcomes).push_back(outcome);
    }

    /// This comes of every attempt that is stopped.
    pub fn when_stopped(&self, outcome: DepartureOutcome) {
        *lock(&self.0.stopped) = outcome;
    }

    /// Each attempt asks Android for the proof first.
    pub fn asks_android(&self) {
        *lock(&self.0.asks_android) = true;
    }

    /// No attempt ends until the driver stops it, or, with `also_when_stopped`, until [`lets_go`](Self::lets_go).
    pub fn holds(&self, also_when_stopped: bool) {
        self.0.holds.send_replace((true, also_when_stopped));
    }

    /// Whatever was held ends.
    pub fn lets_go(&self) {
        self.0.holds.send_replace((false, false));
    }

    /// Looks at something in the moment in which an attempt begins.
    pub fn at_the_beginning(&self, look: impl Fn(&Dialed) + Send + Sync + 'static) {
        *lock(&self.0.at_the_beginning) = Some(Box::new(look));
    }
}

impl Fake {
    fn sees(&self, line: LeaverSeen) {
        lock(&self.log).push(line);
    }

    async fn attempts(&self, attempt: &Attempt) -> DepartureOutcome {
        let peer = attempt.config.peer;
        if *lock(&self.asks_android) {
            let challenge = ProofChallenge::session(b"an invented handshake");
            let proof = attempt.proof.session_proof(peer, challenge).await;
            self.sees(LeaverSeen::Signed(match proof {
                Ok(Some(SessionProof::AndroidKey { signature })) => signature,
                _ => Vec::new(),
            }));
        }
        let _ = self.holds.subscribe().wait_for(|holds| !holds.0).await;
        let outcome = lock(&self.outcomes).pop_front();
        outcome.unwrap_or(DepartureOutcome::NotDispatched)
    }
}

#[async_trait]
impl Leaver for Fake {
    async fn leave(&self, attempt: Attempt, stop: &CancellationToken) -> DepartureOutcome {
        assert!(attempt.time > 0);
        let peer = attempt.config.peer;
        // The real one opens its connection only if the store still allows it.
        assert!(attempt.view.proof_key(peer).is_ok());
        let dialed = Dialed {
            computer: peer,
            pairing_id: attempt.pairing_id.clone(),
            addresses: attempt.config.direct.iter().map(str::to_owned).collect(),
            has_relay: attempt.config.relay.is_some(),
        };
        if let Some(look) = &*lock(&self.at_the_beginning) {
            look(&dialed);
        }
        self.sees(LeaverSeen::Began(dialed));
        let outcome = tokio::select! {
            biased;
            () = stop.cancelled() => {
                self.sees(LeaverSeen::Stopped);
                let _ = self.holds.subscribe().wait_for(|holds| !holds.1).await;
                *lock(&self.stopped)
            }
            outcome = self.attempts(&attempt) => outcome,
        };
        self.sees(LeaverSeen::Ended(outcome));
        outcome
    }
}
