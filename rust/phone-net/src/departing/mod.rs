//! Tells a computer that was removed on this phone that the phone has left, so that it doesn't go on listing a phone that never comes back.
//!
//! The store has already deleted the pairing by then. What it keeps for this one purpose is a *departure*: the old pairing's id on the
//! computer, its addresses and the name of its proof key, for thirty days. The person has long seen the computer go, so nothing in here
//! is ever told to them.
//!
//! **What must never happen:** a later pairing with the same computer that ends because of this, and a second request when nobody knows what
//! became of the first one. So there is one task for all of it in a driver ([`owner`]), and it goes in this order for each computer:
//!
//! 1. Nobody pairs, joins or leaves the account, see [`gate`]. Whoever wants to do that ends a running attempt and waits for it first.
//! 2. The link of the computer has said goodbye. Its own task says so, because only that one knows, see `LinkOrder::Barrier`.
//! 3. The store notes the attempt, and only then it's made. When the app ends in the middle, the note stays, and nobody tries again.
//! 4. The attempt has ended with everything of it. Only then the store hears what came of it, and may give up the key.
//!
//! After each wait everything that allows the attempt is looked at once more, because any of it can have changed meanwhile.
//!
//! [`rounds`] has the occasions: when it's worth trying. On each one every computer is tried once at most.
//!
//! The driver and the work loop share [`phone_core::DEPARTS`] so the work loop doesn't ask for a departure the driver won't send.
//! [`the_library`] has the client library's call, and [`Leaver`] is what a test puts in its place.

mod gate;
mod owner;
mod proof;
mod rounds;
mod the_library;

use std::sync::Arc;

use async_trait::async_trait;
use cortexkit_fed_client::LeafDialConfig;
use cortexkit_fed_client::proof::AppProof;
use fed_core::identity::PublicKey;
use phone_core::{DepartureNumber, PhoneAddress, PhoneProxy};
use phone_store::{DepartureOutcome, DepartureView};
use tokio_util::sync::CancellationToken;

use gate::Gate;
use rounds::Rounds;

pub(crate) use gate::Alone;
pub(crate) use owner::run;

/// Everything for one attempt. All of it comes from the departure and nothing from a pairing that is there now.
pub(crate) struct Attempt {
    /// The store for the library's part that makes the attempt. It allows this one request to this one computer.
    pub view: Arc<DepartureView>,
    pub config: LeafDialConfig,
    pub proof: Arc<dyn AppProof>,
    /// What the computer calls the old pairing, unchanged.
    pub pairing_id: String,
    /// For the connection and the request together, in milliseconds.
    pub time: u64,
}

/// Makes one attempt.
///
/// - It sends the request once at most, and nothing else.
/// - When `stop` is cancelled it ends as soon as it can. What was sent before that can't be taken back, so the outcome is
///   [`Unknown`](DepartureOutcome::Unknown) then.
/// - **It returns only when everything of the attempt has ended,** also after a stop: no connection, no task, nobody who still writes. It's
///   never dropped before that, unless the whole driver goes.
/// - Whatever isn't surely "it wasn't sent" is [`Unknown`](DepartureOutcome::Unknown). An error of the store while it notes the request is, too.
#[async_trait]
pub(crate) trait Leaver: Send + Sync {
    async fn leave(&self, attempt: Attempt, stop: &CancellationToken) -> DepartureOutcome;
}

/// The call for it in the client library.
fn of_the_library() -> Option<Arc<dyn Leaver>> {
    Some(Arc::new(the_library::TheLibrary))
}

/// Who makes the attempts, if anybody does.
#[derive(Clone)]
pub(crate) struct Departs(Option<Arc<dyn Leaver>>);

impl Departs {
    pub fn in_the_app() -> Self {
        Self::with(phone_core::DEPARTS, None)
    }

    /// For tests: with this switch, and with somebody else in the library's place.
    pub fn with(is_on: bool, leaver: Option<Arc<dyn Leaver>>) -> Self {
        Self(leaver.or_else(of_the_library).filter(|_| is_on))
    }
}

/// What the other tasks of the driver see of it.
pub(crate) struct Departures {
    departs: Departs,
    gate: Gate,
    rounds: Rounds,
}

impl Departures {
    pub fn new(departs: Departs) -> Self {
        Self {
            departs,
            gate: Gate::default(),
            rounds: Rounds::default(),
        }
    }

    /// Who makes the attempts. `None` when nobody does, and then nothing of this part does anything.
    pub fn leaver(&self) -> Option<Arc<dyn Leaver>> {
        self.departs.0.clone()
    }

    pub fn are_on(&self) -> bool {
        self.departs.0.is_some()
    }

    // For whoever pairs, joins or leaves the account

    /// Ends a running attempt, waits until nothing of it is left, and lets none begin as long as what it returns is there.
    ///
    /// It can be given up while it waits. The desk never calls it: an attempt may be waiting for an answer that the desk has to hand on.
    pub async fn stand_aside(&self) -> Alone {
        let alone = self.gate.closes();
        alone.waits().await;
        alone
    }

    /// The phone doesn't belong to its account any more, or the driver ends. No attempt begins from now on.
    pub fn are_over(&self) {
        self.gate.ends();
    }

    /// The driver ends, and with it the task.
    pub fn end(&self) {
        self.gate.ends();
        self.rounds.close();
    }

    // For the links

    /// Whether an attempt with this computer runs.
    pub fn is_leaving(&self, computer: PublicKey) -> bool {
        self.gate.is_dialing(computer)
    }

    /// Waits until none does.
    pub async fn has_left(&self, computer: PublicKey) {
        self.gate.is_done_with(computer).await;
    }

    // For the desk

    /// The connection to the account's service is wanted from now on, or isn't.
    pub fn account(&self, is_open: bool) {
        self.rounds.account(is_open);
    }

    pub fn network(&self, addresses: Vec<PhoneAddress>, proxy: Option<PhoneProxy>) {
        self.rounds.network(addresses, proxy);
    }

    pub fn job(&self, number: DepartureNumber) {
        self.rounds.job(number);
    }

    pub fn stop_job(&self, number: DepartureNumber) {
        self.rounds.stop_job(number);
    }
}
