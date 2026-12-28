//! Pairing with a computer by comparing a code on another one, and asking a computer whose answer is missing.
//!
//! **The library asks once whether the codes are the same,** and its question gets its answer from one single place in here. Nothing but the
//! person's word for the very pairing that has asked is a yes.
//!
//! The order of what is told after an end: who is paired, whose answers are missing, and then the end itself. So a pairing that is just
//! ending has written its receipt before anybody looks for one.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use cortexkit_fed_client::control::{
    RegistryStore as _, RelayGrantTicket, account_binding_for_pin,
};
use cortexkit_fed_client::remote_pairing::{
    PairingDetails, PairingHandle, PairingHooks, PairingStartError, PairingState, PairingStatus,
    PairingTarget, RemotePairing,
};
use cortexkit_fed_client::{CauseTarget, CredentialStore as _};
use fed_core::identity::PublicKey;
use fed_core::rdv::{CandidateKind, FED_SERVE_CAPABILITY, RegistryRow};
use fed_core::remote_pair::{Class, Decision};
use phone_causes::Reasons;
use phone_core::{ComputerKey, Report};
use phone_join::{ConfirmProgress, ConfirmResult, Event, Looked, PairingId};
use phone_store::LibraryStore;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::{oneshot, watch};
use tokio::time::{Instant, timeout_at};

use crate::computer::{Keys, Shared};
use crate::meanings;
use crate::pairing::{MayBeRelayed, PairOrder, Waiting};
use crate::record::{JoiningLine, Line};

/// An offer that was given up a moment ago still has the library's place while it ends.
const FREES_ITS_PLACE: Duration = Duration::from_secs(10);

/// The library pairs by comparing a code, or with the computers of one offer, but never both. Whoever finds its place taken waits here
/// until something has ended.
///
/// **A comparing goes first.** The person has asked for it, and an offer comes by itself: one that was given up for a comparing comes again at
/// once, as long as its computer has it, and would take the place before the comparing has it.
#[derive(Default)]
pub(crate) struct Place {
    ends: watch::Sender<u64>,
    /// So many comparings are wanted or run.
    comparings: watch::Sender<usize>,
}

impl Place {
    /// Something has ended that may have had it.
    pub fn may_be_free(&self) {
        self.ends.send_modify(|ends| *ends = ends.wrapping_add(1));
    }

    /// Changes with each end from now on.
    pub fn ends(&self) -> watch::Receiver<u64> {
        self.ends.subscribe()
    }

    /// To be called as soon as the person wants a comparing. No offer comes until what it returns is gone.
    pub fn goes_first(&self) -> GoesFirst {
        self.comparings.send_modify(|count| *count += 1);
        GoesFirst(self.comparings.clone())
    }

    pub fn is_for_a_comparing(&self) -> bool {
        *self.comparings.borrow() > 0
    }

    /// Waits until an offer may come.
    pub async fn is_for_offers(&self) {
        // This has a sender itself, so the wait never fails.
        let _ = self
            .comparings
            .subscribe()
            .wait_for(|count| *count == 0)
            .await;
    }
}

/// A comparing that is wanted or runs, as long as this lives.
pub(crate) struct GoesFirst(watch::Sender<usize>);

impl Drop for GoesFirst {
    fn drop(&mut self) {
        self.0.send_modify(|count| *count -= 1);
    }
}

/// The library's question, with the way back to it.
struct Question {
    details: PairingDetails,
    answer: oneshot::Sender<Decision>,
}

struct Asks(UnboundedSender<Question>);

#[async_trait]
impl PairingHooks for Asks {
    async fn confirm(&self, details: PairingDetails) -> Decision {
        let (answer, answered) = oneshot::channel();
        let _ = self.0.send(Question { details, answer });
        // Whoever goes away without a word has said no.
        answered.await.unwrap_or(Decision::Decline)
    }
}

/// The library's part for this. Each one is only a handle: what is pending, and that there's one at a time, belongs to the library's
/// engine, of which the driver has one.
pub(crate) fn library(
    shared: &Shared,
    keys: &Keys,
    hooks: Arc<dyn PairingHooks>,
) -> RemotePairing<LibraryStore> {
    let relay = (shared.relay.clone(), keys.pair.clone() as _);
    RemotePairing::new(
        shared.library.clone(),
        keys.pair.clone(),
        Some(relay),
        hooks,
    )
}

/// For whatever asks nobody.
fn silent(shared: &Shared, keys: &Keys) -> RemotePairing<LibraryStore> {
    library(shared, keys, Arc::new(Asks(unbounded_channel().0)))
}

/// Whether phones can be paired with the device of this row. It's the library's own rule for the computers of an offer.
pub(crate) fn takes_phones(row: &RegistryRow) -> bool {
    matches!(row.platform.as_str(), "macos" | "linux" | "windows")
        && (row.capabilities.iter()).any(|its| its == FED_SERVE_CAPABILITY)
}

/// The mark under which the store has the account's list.
pub(crate) fn account_binding(store: &LibraryStore) -> Option<String> {
    let (account, pin) = store.account_pin().ok()??;
    Some(account_binding_for_pin(&account, &pin))
}

/// The computer as the account's list has it now. `None` when it isn't there: only the list says whom the phone dials.
async fn target(shared: &Shared, key: PublicKey) -> Option<PairingTarget> {
    let read = shared.with_store(move |store| {
        let binding = account_binding(store)?;
        store.registry_row(&binding, key).ok()?
    });
    let row = read.await?.filter(takes_phones)?;
    let relay = |kind| kind == CandidateKind::Relay;
    Some(PairingTarget {
        key,
        direct: shared.addresses_of_row(&row),
        relay: row.candidates.iter().any(|its| relay(its.kind)),
        name: row.name,
    })
}

/// One comparing of a code. `None` when the driver ends.
pub(crate) async fn one(
    shared: &Arc<Shared>,
    pairing: PairingId,
    computer: &ComputerKey,
    orders: &mut UnboundedReceiver<PairOrder>,
    waiting: &mut Waiting,
) -> Option<ConfirmResult> {
    let note = |line| shared.note(Line::Joining(line));
    note(JoiningLine::ComparingBegun);
    let result = compares(shared, pairing, computer, orders, waiting).await;
    shared.place.may_be_free();
    note(JoiningLine::ComparingEnded(result.clone()));
    if result == Some(ConfirmResult::Paired) && shared.members_changed().await.is_err() {
        shared.tasks.fail("the store can't be read".to_owned());
    }
    shared.tells_what_is_unanswered().await;
    result
}

async fn compares(
    shared: &Arc<Shared>,
    pairing: PairingId,
    computer: &ComputerKey,
    orders: &mut UnboundedReceiver<PairOrder>,
    waiting: &mut Waiting,
) -> Option<ConfirmResult> {
    let keys = shared.keys().await?;
    let Ok(key) = PublicKey::from_hex(computer.as_str()) else {
        return Some(ConfirmResult::Failed(None));
    };
    let Some(target) = target(shared, key).await else {
        return Some(ConfirmResult::Failed(None));
    };
    let name = target.name.clone();
    let which = Report::PairingWith(pairing, computer.clone());
    shared.outlet.tell(which);
    let _way = MayBeRelayed::new(shared, key);
    let (ask, mut questions) = unbounded_channel();
    let library = library(shared, keys, Arc::new(Asks(ask)));
    let handle = match begins(shared, &library, target).await {
        Ok(handle) => handle,
        Err(PairingStartError::Store) => return Some(ConfirmResult::NotSaved),
        Err(why) => {
            let reasons = why.cause().map(Reasons::of_the_library);
            return Some(ConfirmResult::Failed(reasons));
        }
    };
    let mut states = handle.states();
    let mut question = None;
    let mut was_asked = false;
    let tell = |word, progress| {
        shared.note(Line::Joining(JoiningLine::Comparing(word)));
        let event = Event::Confirming(pairing, progress);
        shared.outlet.tell(Report::Joining(event));
    };
    loop {
        tokio::select! {
            biased;
            order = orders.recv() => match order? {
                PairOrder::Answer(its, yes) if its == pairing => {
                    // An answer to a question that wasn't asked is none, and the question takes only one.
                    let answer = if yes { Decision::Confirm } else { Decision::Decline };
                    if let Some(question) = question.take() {
                        let question: oneshot::Sender<Decision> = question;
                        let _ = question.send(answer);
                    }
                }
                // What it has come to by then, the library says itself: the computer can be saved in this very moment.
                PairOrder::Cancel(its) if its == pairing => handle.cancel(),
                order => waiting.takes(shared, order),
            },
            Some(asked) = questions.recv() => {
                let Question { details, answer } = asked;
                if std::mem::replace(&mut was_asked, true) {
                    // The page shows the first code, so the person's word can't be about this one. Without an answer it's a no.
                    continue;
                }
                question = Some(answer);
                tell("compare", ConfirmProgress::Compare {
                    code: details.code.render(),
                    confirmer: details.confirmer_name,
                });
            }
            changed = states.changed() => {
                let state = states.borrow_and_update().clone();
                let about = CauseTarget::new(computer.as_str(), Some(&name));
                if let Some(result) = meanings::compared(&state, &about) {
                    return Some(result);
                }
                match state {
                    PairingState::MakingProof => tell("getting ready", ConfirmProgress::GettingReady),
                    // The library's task is gone without an end.
                    _ if changed.is_err() => return Some(ConfirmResult::Failed(None)),
                    _ => {}
                }
            }
        }
    }
}

/// Begins as soon as the library's place is free.
async fn begins(
    shared: &Shared,
    library: &RemotePairing<LibraryStore>,
    target: PairingTarget,
) -> Result<PairingHandle, PairingStartError> {
    let until = Instant::now() + FREES_ITS_PLACE;
    let mut ends = shared.place.ends();
    loop {
        let begun = library.start(target.clone(), Class::Phone).await;
        if !matches!(begun, Err(PairingStartError::Busy)) {
            return begun;
        }
        if !matches!(timeout_at(until, ends.changed()).await, Ok(Ok(()))) {
            return begun;
        }
    }
}

/// Asks a computer what has become of a pairing. Another pairing doesn't wait for it: then nobody knows, and it can be asked again.
/// `None` when the driver ends.
pub(crate) async fn looks_again(
    shared: &Arc<Shared>,
    pairing: PairingId,
    computer: &ComputerKey,
    orders: &mut UnboundedReceiver<PairOrder>,
    waiting: &mut Waiting,
) -> Option<Looked> {
    let looked = {
        let mut asks = std::pin::pin!(asks(shared, computer));
        loop {
            tokio::select! {
                biased;
                order = orders.recv() => {
                    waiting.takes(shared, order?);
                    if !waiting.is_empty() {
                        break Looked::NotKnown;
                    }
                }
                looked = &mut asks => break looked,
            }
        }
    };
    shared.note(Line::Joining(JoiningLine::LookedAgain(looked)));
    if looked == Looked::Paired {
        if shared.members_changed().await.is_err() {
            shared.tasks.fail("the store can't be read".to_owned());
        }
        let which = Report::PairingWith(pairing, computer.clone());
        shared.outlet.tell(which);
    }
    shared.tells_what_is_unanswered().await;
    Some(looked)
}

async fn asks(shared: &Arc<Shared>, computer: &ComputerKey) -> Looked {
    let Ok(key) = PublicKey::from_hex(computer.as_str()) else {
        return Looked::NothingLeft;
    };
    let Some(keys) = shared.keys().await else {
        return Looked::NotKnown;
    };
    let library = silent(shared, keys);
    let receipt = match library.receipt(key).await {
        Ok(Some(receipt)) => receipt,
        Ok(None) => return Looked::NothingLeft,
        // It may well be there.
        Err(_) => return Looked::NotKnown,
    };
    // The store deletes the receipt of a computer that was removed. Without a row it may only not have come yet.
    let Some(target) = target(shared, key).await else {
        return Looked::NotKnown;
    };
    let _way = MayBeRelayed::new(shared, key);
    match library.status(&target, receipt.start).await {
        PairingStatus::Granted => Looked::Paired,
        PairingStatus::NotGranted => Looked::NotAdded,
        PairingStatus::Unknown => Looked::NotKnown,
    }
}

/// A grant of the relay that this phone hasn't asked for. The library takes it only from a computer with which a pairing has just
/// begun, and opens nothing for anybody else.
pub(crate) async fn takes_the_relay(shared: &Arc<Shared>, ticket: RelayGrantTicket) {
    if let Some(keys) = shared.keys().await {
        // The library follows it on a task of its own.
        let _ = silent(shared, keys).route_relay(ticket);
    }
}
