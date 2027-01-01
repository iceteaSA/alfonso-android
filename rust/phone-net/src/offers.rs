//! What paired computers offer: to pair this phone with others, too.
//!
//! One task for each session listens, as long as the work loop wants to hear of offers. The library listens once: after an offer has
//! ended it's told to listen again.
//!
//! **This watch gives way to all others.** A computer has places for sixteen, and they can all be wanted, see the head of this crate. So it's
//! opened some seconds after the session or the return of the app, when the lists and the chat have theirs. When it finds no place, it
//! tries again after a pause. The library says `BatchChannelError::Closed` for that and also for a computer that knows no offers, so only the
//! computer's own list says whether trying again makes sense. Nothing spins.
//!
//! **An offer that was given up without an answer comes again,** as long as the computer has it. That's the way in which one waits behind a
//! pairing by comparing, or behind the offer of another computer: the library has one place for all of them. While a comparing is wanted or
//! runs, nobody listens, and an offer that comes all the same is given up before anybody hears of it.

use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use cortexkit_fed_client::CauseTarget;
use cortexkit_fed_client::remote_pairing::{
    BatchAlert, BatchChannelError, BatchConsentTarget, BatchDecision, BatchEnd, BatchHooks,
    BatchProgress, BatchTarget, BatchTargetState, PairingDetails, PairingHooks, PairingStartError,
};
use fed_core::identity::PublicKey;
use fed_core::remote_pair::{Class, Decision};
use fed_core::remote_pair_batch::{ExclusionReason, LowerHex};
use phone_core::{ComputerKey, Report};
use phone_join::{Event, LeftOut, Offer, OfferId, OfferState};
use phone_store::computer_key;
use tokio::sync::{oneshot, watch};
use tokio::time::sleep;
use tokio_util::sync::CancellationToken;

use crate::computer::{Computer, Session, Shared, lock};
use crate::confirming::{account_binding, library};
use crate::departing::Alone;
use crate::meanings;
use crate::pairing::MayBeRelayed;
use crate::record::{JoiningLine, Line};
use crate::roster::shown_name;

/// The offers that the work loop knows of.
#[derive(Default)]
pub(crate) struct Offers {
    /// It wants to hear of them.
    listens: watch::Sender<bool>,
    last: AtomicU64,
    open: Mutex<HashMap<OfferId, Open>>,
}

struct Open {
    /// Until it's answered.
    answer: Option<oneshot::Sender<BatchDecision>>,
    has_yes: bool,
    given_up: CancellationToken,
}

impl Offers {
    /// The person's answer. Only the first one counts.
    pub fn answer(&self, offer: OfferId, computers: &[ComputerKey]) {
        let mut offers = lock(&self.open);
        let Some(open) = offers.get_mut(&offer) else {
            return;
        };
        let Some(answer) = open.answer.take() else {
            return;
        };
        let keys = computers.iter().filter_map(|computer| {
            let key = PublicKey::from_hex(computer.as_str()).ok()?;
            Some(LowerHex(*key.as_bytes()))
        });
        let keys: Vec<_> = keys.collect();
        open.has_yes = !keys.is_empty();
        let _ = answer.send(if keys.is_empty() {
            BatchDecision::Decline
        } else {
            BatchDecision::Selected(keys)
        });
    }

    /// Ends one without an answer, or what still runs of it.
    pub fn gives_up(&self, offer: OfferId) {
        if let Some(open) = lock(&self.open).get(&offer) {
            open.given_up.cancel();
        }
    }

    /// Gives up all that have no yes, for a comparing that is wanted. The work loop does it for those that it knows of, but one can be on
    /// its way to it. Whichever comes after this finds the place taken.
    pub fn makes_way(&self) {
        for open in lock(&self.open).values().filter(|open| !open.has_yes) {
            open.given_up.cancel();
        }
    }

    fn has_yes(&self, offer: OfferId) -> bool {
        lock(&self.open)
            .get(&offer)
            .is_some_and(|open| open.has_yes)
    }

    fn next(&self) -> OfferId {
        OfferId(self.last.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

/// The work loop wants to hear of offers from now on, or doesn't.
pub(crate) fn listens(shared: &Shared, listens: bool) {
    shared.offers.listens.send_replace(listens);
}

/// There is a session with this computer.
pub(crate) fn begin(shared: &Arc<Shared>, computer: &Arc<Computer>, session: &Arc<Session>) {
    let (its, computer, session) = (shared.clone(), computer.clone(), session.clone());
    shared.tasks.spawn(async move {
        hears(&its, &computer, &session).await;
    });
}

/// So long the other watches of a session have to take their places.
const OTHERS_FIRST: Duration = Duration::from_secs(5);
/// The first pause after the computer had no place for this one. It doubles each time, up to the longest.
const PAUSE: Duration = Duration::from_secs(60);
const LONGEST_PAUSE: Duration = Duration::from_secs(600);

/// Notes whether the computer's list has the watch for its offers.
pub(crate) fn is_listed(session: &Session, names: &BTreeSet<(String, String)>) {
    let its = ("callosum", "callosum.remote_pairing_offer_watch");
    let has = names
        .iter()
        .any(|(service, name)| (&**service, &**name) == its);
    session.offers_others.store(has, Ordering::Relaxed);
}

/// When the computer is asked again.
enum Again {
    /// At once.
    Now,
    /// After a pause, because it may have had no place.
    Later,
    /// When something has ended that has the library's place.
    WhenFree,
    /// Not in this session.
    Never,
}

async fn hears(shared: &Arc<Shared>, computer: &Computer, session: &Session) {
    let read = shared.with_store(account_binding);
    let Some(Some(account)) = read.await else {
        return;
    };
    let mut listens = shared.offers.listens.subscribe();
    let mut is_first = true;
    let mut pause = PAUSE;
    loop {
        if is_first || !*listens.borrow() {
            tokio::select! {
                biased;
                () = session.over() => return,
                () = becomes(&mut listens, true) => {}
            }
            tokio::select! {
                biased;
                () = session.over() => return,
                () = becomes(&mut listens, false) => continue,
                () = sleep(OTHERS_FIRST) => {}
            }
            is_first = false;
        }
        tokio::select! {
            biased;
            () = session.over() => return,
            () = shared.place.is_for_offers() => {}
        }
        let mut ends = shared.place.ends();
        match one(shared, computer, session, &account).await {
            Again::Now => pause = PAUSE,
            Again::Later => {
                tokio::select! {
                    biased;
                    () = session.over() => return,
                    () = sleep(pause) => {}
                }
                pause = (pause * 2).min(LONGEST_PAUSE);
            }
            Again::Never => return,
            Again::WhenFree => tokio::select! {
                biased;
                () = session.over() => return,
                _ = ends.changed() => {}
            },
        }
    }
}

/// Waits until the work loop wants to hear of offers, or doesn't.
async fn becomes(listens: &mut watch::Receiver<bool>, wanted: bool) {
    if (listens.wait_for(|listens| *listens == wanted).await).is_err() {
        // The driver ends, and this task with it.
        std::future::pending::<()>().await;
    }
}

/// Listens until one offer has ended, or until there's no reason to listen any more.
async fn one(shared: &Arc<Shared>, computer: &Computer, session: &Session, account: &str) -> Again {
    let Some(keys) = shared.keys().await else {
        return Again::Never;
    };
    let id = shared.offers.next();
    let given_up = CancellationToken::new();
    let hooks = Arc::new(Hooks {
        shared: shared.clone(),
        id,
        from: shared.name_of(&computer.key),
        given_up: given_up.clone(),
        ways: Mutex::default(),
        alone: Mutex::default(),
    });
    let library = library(shared, keys, Arc::new(AsksNobody));
    let begun = library.run_batch(
        session.wire.clone(),
        account.to_owned(),
        Class::Phone,
        hooks.clone(),
    );
    let Ok(handle) = begun else {
        return Again::Never;
    };
    let mut listens = shared.offers.listens.subscribe();
    let mut states = handle.states();
    let mut told = Told::default();
    let mut is_cancelled = false;
    let last = loop {
        tokio::select! {
            biased;
            () = given_up.cancelled(), if !is_cancelled => {
                is_cancelled = true;
                handle.cancel();
            }
            // Nobody hears of a new one now. One that has the person's yes goes on.
            () = becomes(&mut listens, false), if !is_cancelled && !shared.offers.has_yes(id) => {
                // The yes can have come while this was waiting.
                if !shared.offers.has_yes(id) {
                    is_cancelled = true;
                    handle.cancel();
                }
            }
            changed = states.changed() => {
                let progress = states.borrow_and_update().clone();
                if changed.is_err() || progress.end.is_some() {
                    break progress;
                }
                if shared.offers.has_yes(id) {
                    told.goes_on(shared, id, &progress).await;
                }
            }
        }
    };
    // The ways over the relay go with it.
    drop(hooks);
    let was_offered = lock(&shared.offers.open).remove(&id).is_some();
    if last.batch_id.is_some() {
        shared.place.may_be_free();
    }
    if was_offered {
        told.takes_in(shared, &last).await;
        shared.tells_what_is_unanswered().await;
        shared.note(Line::Joining(JoiningLine::Offer("over")));
        let event = Event::OfferEnded(id, states_of(&last));
        shared.outlet.tell(Report::Joining(event));
    }
    match last.end {
        Some(BatchEnd::CouldNotStart(PairingStartError::Busy)) => Again::WhenFree,
        _ if last.batch_id.is_some() => Again::Now,
        // Nobody listens just now, or it was given up in the moment in which it came.
        Some(BatchEnd::Cancelled) => Again::Now,
        Some(BatchEnd::Channel(BatchChannelError::Closed))
            if session.offers_others.load(Ordering::Relaxed) =>
        {
            Again::Later
        }
        _ => Again::Never,
    }
}

/// What the work loop has heard of an offer.
#[derive(Default)]
struct Told {
    states: Vec<(ComputerKey, OfferState)>,
    paired: usize,
}

impl Told {
    async fn goes_on(&mut self, shared: &Arc<Shared>, id: OfferId, progress: &BatchProgress) {
        self.takes_in(shared, progress).await;
        let states = states_of(progress);
        if states != self.states {
            self.states.clone_from(&states);
            let event = Event::OfferGoesOn(id, states);
            shared.outlet.tell(Report::Joining(event));
        }
    }

    /// Whoever hears that a computer is paired finds it there.
    async fn takes_in(&mut self, shared: &Arc<Shared>, progress: &BatchProgress) {
        let is_paired = |state: &BatchTargetState| *state == BatchTargetState::Granted;
        let states = progress.targets.iter().map(|target| target.state);
        let paired = states.filter(is_paired).count();
        if paired != std::mem::replace(&mut self.paired, paired)
            && shared.members_changed().await.is_err()
        {
            shared.tasks.fail("the store can't be read".to_owned());
        }
    }
}

fn states_of(progress: &BatchProgress) -> Vec<(ComputerKey, OfferState)> {
    let is_over = progress.end.is_some();
    let one = |target: &BatchTarget| {
        let key = PublicKey::try_from_bytes(target.computer.target_key.0).ok()?;
        let computer = computer_key(key);
        let about = CauseTarget::new(computer.as_str(), target.computer.name.as_deref());
        let state = meanings::offered(target.state, is_over, &about);
        Some((computer, state))
    };
    progress.targets.iter().filter_map(one).collect()
}

/// An offer is compared by the computers, so no code is ever asked about.
struct AsksNobody;

#[async_trait]
impl PairingHooks for AsksNobody {
    async fn confirm(&self, _: PairingDetails) -> Decision {
        Decision::Decline
    }
}

struct Hooks {
    shared: Arc<Shared>,
    id: OfferId,
    from: String,
    given_up: CancellationToken,
    /// The computers that have the person's yes may be reached over the relay until the offer is over.
    ways: Mutex<Vec<MayBeRelayed>>,
    /// From the person's yes on, no removed computer is told that the phone has left. The library's own work has this, too, so it stays
    /// until all of that is over.
    alone: Mutex<Option<Alone>>,
}

impl Hooks {
    /// Takes the offer in, unless the place is for a comparing. Looking and taking in are one step, see [`Offers::makes_way`].
    fn opens(&self) -> Option<oneshot::Receiver<BatchDecision>> {
        let (answer, answered) = oneshot::channel();
        let mut offers = lock(&self.shared.offers.open);
        if self.shared.place.is_for_a_comparing() {
            return None;
        }
        let open = Open {
            answer: Some(answer),
            has_yes: false,
            given_up: self.given_up.clone(),
        };
        offers.insert(self.id, open);
        Some(answered)
    }
}

#[async_trait]
impl BatchHooks for Hooks {
    async fn accept(&self, targets: Vec<BatchConsentTarget>) -> BatchDecision {
        let mut offer = Offer {
            from: self.from.clone(),
            computers: Vec::new(),
            left_out: Vec::new(),
        };
        for target in targets {
            let key = PublicKey::try_from_bytes(target.target_key.0);
            match (target.excluded, target.name, key) {
                (None, Some(name), Ok(key)) => {
                    (offer.computers).push((computer_key(key), shown_name(&name)));
                }
                // The phone has it already, or its answer to an earlier pairing is missing.
                (Some(ExclusionReason::AlreadyPaired), ..) => {}
                _ => offer.left_out.push(LeftOut {
                    claimed: target.offered_name,
                    fingerprint: target.short_fingerprint,
                }),
            }
        }
        let Some(answered) = self.opens() else {
            // Without an answer, so that the computer keeps it.
            self.given_up.cancel();
            return std::future::pending().await;
        };
        self.shared
            .note(Line::Joining(JoiningLine::Offer("offered")));
        let event = Event::Offered(self.id, offer);
        self.shared.outlet.tell(Report::Joining(event));
        let decision = answered.await.unwrap_or(BatchDecision::Decline);
        if let BatchDecision::Selected(keys) = &decision {
            // Not while nobody has answered yet, which can take minutes.
            let alone = self.shared.departures.stand_aside().await;
            *lock(&self.alone) = Some(alone);
            let ways = keys
                .iter()
                .filter_map(|key| PublicKey::try_from_bytes(key.0).ok());
            let ways = ways.map(|key| MayBeRelayed::new(&self.shared, key));
            lock(&self.ways).extend(ways);
        }
        decision
    }

    /// What it's about stands in the states of the offer.
    fn alert(&self, _: &BatchConsentTarget, kind: BatchAlert) {
        self.shared
            .note(Line::Joining(JoiningLine::Offer(match kind {
                BatchAlert::KeyDisagrees => "a key that isn't in the list",
                BatchAlert::Mismatch => "the codes differ",
            })));
    }
}
