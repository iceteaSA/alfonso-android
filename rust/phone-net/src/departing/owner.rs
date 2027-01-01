//! The one task that makes the attempts, one after the other.

use std::sync::Arc;

use cortexkit_fed_client::LeafDialConfig;
use fed_core::identity::PublicKey;
use phone_core::Report;
use phone_store::{
    DepartureCleanup, DepartureOutcome, DepartureReservation, DepartureState, DepartureView,
    ExactPairing, LibraryStore, computer_key,
};
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

use super::gate::Pass;
use super::proof::DepartureProof;
use super::rounds::Round;
use super::{Attempt, Leaver};
use crate::computer::{Shared, lock};
use crate::links::{LARGEST_ANSWER, LinkOrder};
use crate::pairing::MayBeRelayed;

/// So long the connection and the request may take together, in milliseconds. A computer that is there needs a second or two. One that isn't
/// holds up the others, and a job of Android's with them.
const TIME: u64 = 20_000;

/// Works until the driver ends. It has the store's right to do so for as long, so another driver over the same store does nothing of it
/// before this one has ended its last attempt.
pub(crate) async fn run(shared: Arc<Shared>, leaver: Arc<dyn Leaver>) {
    let mut right = None;
    while let Some(round) = shared.departures.rounds.next().await {
        if right.is_none() {
            right = shared.store.own_departures();
        }
        let tried = right.is_some() && goes_round(&shared, &*leaver, &round).await;
        let jobs = shared.departures.rounds.is_over();
        if tried && jobs.is_empty() {
            shared.outlet.tell(Report::DepartureRoundEnded);
        }
        for number in jobs {
            shared.outlet.tell(Report::Departed(number));
        }
    }
}

async fn goes_round(shared: &Arc<Shared>, leaver: &dyn Leaver, round: &Round) -> bool {
    cleans_up(shared).await;
    let gate = &shared.departures.gate;
    let mut after = None;
    while may_dial(shared, &round.stop)
        && let Some(pairing) = next_after(shared, after).await
        && let Some(pass) = gate.enters(&round.stop).await
    {
        // Behind this one, whatever comes of it. So a round ends, and each computer has one attempt in it.
        after = Some(pairing.computer);
        one(shared, leaver, pairing, &pass).await;
    }
    after.is_some()
}

/// Deletes what is older than thirty days, whichever account it belongs to. It needs no network, and nobody waits for it.
async fn cleans_up(shared: &Shared) {
    let deleted = shared.with_store(|store| {
        let mut deleted = false;
        let mut after = None;
        while let Ok(page) = store.list_expired_departures(after)
            && let Some(last) = page.last()
        {
            after = Some(last.computer);
            for pairing in &page {
                let end = store.cleanup_expired_departure(pairing);
                // After an error it may be written all the same.
                deleted |= !matches!(end, Ok(DepartureCleanup::Held | DepartureCleanup::NotDue));
            }
        }
        deleted
    });
    if deleted.await == Some(true) {
        shared.proofs.report_retirements().await;
    }
}

fn may_dial(shared: &Shared, stop: &CancellationToken) -> bool {
    !stop.is_cancelled() && shared.departures.rounds.may_dial()
}

/// The next departure of the current account that can be tried, by computer key. Dormant ones can be probed because the round is already
/// running; a later session may offer the operation. Only a prior attempt of unknown outcome rules out another try.
async fn next_after(shared: &Shared, after: Option<PublicKey>) -> Option<ExactPairing> {
    let next = shared.with_store(move |store| first_ready(store, after));
    next.await.flatten()
}

fn first_ready(store: &LibraryStore, mut after: Option<PublicKey>) -> Option<ExactPairing> {
    loop {
        let page = store.list_departures(after).ok()?;
        after = Some(page.last()?.pairing.computer);
        let mut ready = page.into_iter().filter(|its| can_try(its.state));
        if let Some(its) = ready.next() {
            return Some(its.pairing);
        }
    }
}

/// One computer, with everything else kept out.
async fn one(shared: &Arc<Shared>, leaver: &dyn Leaver, pairing: ExactPairing, pass: &Pass) {
    let stop = &pass.stop;
    let may_dial = || may_dial(shared, stop);
    // While this waited to come in, the computer may have been paired again, and its new link must stay open. From here on nobody can pair
    // without having waited for the end of this.
    let its = pairing.clone();
    let readiness = shared.with_store(move |store| ready_state(store, &its));
    let Some(state) = readiness.await.flatten().filter(|_| may_dial()) else {
        return;
    };
    let links = shared.members.links_to(&computer_key(pairing.computer));
    if !has_no_link(links, stop).await || !may_dial() {
        return;
    }
    // In the same step in which the last link is surely closed.
    pass.dials(pairing.computer);
    let Some(keys) = shared.keys().await.map(|keys| keys.pair.clone()) else {
        return;
    };
    if !may_dial() {
        return;
    }
    let Some((reservation, material)) = reserves(shared, pairing.clone(), state).await else {
        return;
    };
    let outcome = match material {
        Some(Material { view, addresses }) if may_dial() => {
            let relay = shared.departures.rounds.has_account();
            let _way = relay.then(|| MayBeRelayed::new(shared, pairing.computer));
            let attempt = Attempt {
                config: LeafDialConfig {
                    identity: keys.clone(),
                    device_name: lock(&shared.device_name).clone(),
                    app_version: lock(&shared.app_version).clone(),
                    peer: pairing.computer,
                    direct: shared.addresses_learned(&addresses),
                    relay: relay.then(|| (shared.relay.clone(), keys as _)),
                    max_body_bytes: LARGEST_ANSWER,
                },
                proof: Arc::new(DepartureProof {
                    proofs: shared.proofs.clone(),
                    view: view.clone(),
                }),
                view,
                pairing_id: reservation.remote_id().to_owned(),
                time: TIME,
            };
            leaver.leave(attempt, stop).await
        }
        // Nobody was dialed.
        _ => DepartureOutcome::NotDispatched,
    };
    settles(shared, reservation, outcome).await;
}

fn can_try(state: DepartureState) -> bool {
    matches!(state, DepartureState::Ready | DepartureState::Dormant)
}

fn ready_state(store: &LibraryStore, pairing: &ExactPairing) -> Option<DepartureState> {
    let mut after = None;
    while let Ok(page) = store.list_departures(after)
        && let Some(last) = page.last()
    {
        after = Some(last.pairing.computer);
        let its = page.iter().find(|its| its.pairing == *pairing);
        if let Some(its) = its {
            return can_try(its.state).then_some(its.state);
        }
    }
    None
}

/// Whether surely no link to the computer is open. The task of its links says so when the last one has said goodbye.
///
/// Without a task there was never a link. A task that is gone without a word says nothing: its link may still be there.
async fn has_no_link(links: Option<UnboundedSender<LinkOrder>>, stop: &CancellationToken) -> bool {
    let Some(links) = links else {
        return true;
    };
    let (say, said) = oneshot::channel();
    if links.send(LinkOrder::Barrier(say)).is_err() {
        return false;
    }
    tokio::select! {
        biased;
        () = stop.cancelled() => false,
        said = said => said.is_ok(),
    }
}

/// What an attempt works with.
struct Material {
    view: Arc<DepartureView>,
    addresses: Vec<String>,
}

/// Writes down that there is an attempt. After this nothing but [`settles`] allows another one, also after a new start of the app.
///
/// When that can't be written, nobody knows whether it was. Then there's no attempt now, and none later if it was.
async fn reserves(
    shared: &Shared,
    pairing: ExactPairing,
    state: DepartureState,
) -> Option<(DepartureReservation, Option<Material>)> {
    let store = shared.store.clone();
    let reserved = shared.with_store(move |_| {
        let reservation = match state {
            DepartureState::Ready => store.reserve_departure(&pairing),
            DepartureState::Dormant => store.reserve_dormant_departure(&pairing),
            _ => return None,
        }
        .ok()??;
        let view = store.departure_view(&reservation).ok().flatten();
        let material = view.and_then(|view| {
            let addresses = view.direct_addresses(pairing.computer).ok()?;
            let view = Arc::new(view);
            Some(Material { view, addresses })
        });
        Some((reservation, material))
    });
    reserved.await.flatten()
}

/// Tells the store what came of an attempt of which nothing runs any more, and Android whether a key can go.
async fn settles(shared: &Shared, reservation: DepartureReservation, outcome: DepartureOutcome) {
    let settled = shared.with_store(move |store| {
        // The same once more is all that is allowed after an error. If that fails, too, the store goes on saying that there was an attempt,
        // and it's never made again.
        if store.settle_departure(&reservation, outcome).is_err() {
            let _ = store.settle_departure(&reservation, outcome);
        }
        reservation.release();
    });
    settled.await;
    if let DepartureOutcome::Confirmed
    | DepartureOutcome::PairingChanged
    | DepartureOutcome::RemovedByComputer = outcome
    {
        shared.proofs.report_retirements().await;
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt as _;
    use tokio::sync::mpsc::unbounded_channel;

    use super::*;

    #[tokio::test]
    async fn only_a_word_of_the_links_says_that_none_is_open() {
        let never = CancellationToken::new();
        assert!(has_no_link(None, &never).await, "there was never one");

        let (links, mut orders) = unbounded_channel();
        let mut asks = std::pin::pin!(has_no_link(Some(links.clone()), &never));
        assert!(asks.as_mut().now_or_never().is_none(), "it's being closed");
        let Some(LinkOrder::Barrier(say)) = orders.recv().await else {
            panic!("the task of the links is asked");
        };
        say.send(()).unwrap();
        assert!(asks.await);

        // The task has ended with the question, or before it.
        let mut asks = std::pin::pin!(has_no_link(Some(links.clone()), &never));
        assert!(asks.as_mut().now_or_never().is_none());
        drop(orders.recv().await);
        assert!(!asks.await, "a question that was dropped is no answer");
        drop(orders);
        assert!(!has_no_link(Some(links), &never).await);
    }

    #[tokio::test]
    async fn nobody_waits_for_a_link_when_the_time_is_over() {
        let (links, _orders) = unbounded_channel();
        let stop = CancellationToken::new();
        let mut asks = std::pin::pin!(has_no_link(Some(links), &stop));
        assert!(asks.as_mut().now_or_never().is_none());
        stop.cancel();
        assert!(!asks.await);
    }
}
