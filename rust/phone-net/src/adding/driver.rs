use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use cortexkit_add_computer::{Account, ApproverClass, ApprovingDevice, PairedComputer, clean_name};
use cortexkit_fed_client::{
    ClientStore, CredentialStore,
    added_computer::{AddedComputer, save_kept},
    control::account_binding_for_pin,
};
use fed_core::{
    frame::CallSurface,
    identity::PublicKey,
    rdv::{ADDED_VOUCH_CAPABILITY, FED_SERVE_CAPABILITY, RegistryRow},
};
use phone_add::{self as add, Answer, Work};
use phone_core::{
    AddingOnce, AddingOrder, AddingReport, AddingRoster, AddingScope, AddingTicket, ComputerKey,
    Report, can_add_computers_by_code,
};
use phone_devices::Private;
use phone_join::Secret;
use phone_store::{ExactPairing, PairingBinding, WatchedAddition};
use tokio::{
    sync::oneshot,
    time::{Duration, timeout},
};
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

use crate::{
    computer::{Computer, Session, Shared, lock},
    routes::service,
};

pub(crate) struct Adding {
    client: super::Client,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    active: Option<Active>,
    /// What the phone says about the additions of other devices. It's there as long as the phone belongs to an account, whether or not it
    /// can add computers itself.
    watching: Option<Active>,
    /// Additions of this phone that the list doesn't have any more, until the signed list of the devices says what has become of them.
    missing: Vec<WatchedAddition>,
    roster: Option<RosterReading>,
    offer_roster: Option<OfferRoster>,
    offer_revision: u64,
    ended: bool,
}

struct Active {
    scope: AddingScope,
    stop: CancellationToken,
    verified: Option<add::Identity>,
    identity: Option<add::Identity>,
    answered_offer: Option<u64>,
    calls: HashMap<u64, CancellationToken>,
    tail: Option<oneshot::Receiver<()>>,
    ready: HashMap<i64, Readiness>,
}

impl Active {
    fn new(scope: AddingScope) -> Self {
        Self {
            scope,
            stop: CancellationToken::new(),
            verified: None,
            identity: None,
            answered_offer: None,
            calls: HashMap::new(),
            tail: None,
            ready: HashMap::new(),
        }
    }
}

impl State {
    fn of(&mut self, scope: &AddingScope) -> Option<&mut Active> {
        let all = [&mut self.active, &mut self.watching];
        all.into_iter()
            .flatten()
            .find(|active| active.scope == *scope)
    }

    fn of_life(&mut self, life: u64) -> Option<&mut Active> {
        let all = [&mut self.active, &mut self.watching];
        all.into_iter()
            .flatten()
            .find(|active| active.scope.life == life)
    }

    fn roster_for(&self, account: &str) -> AddingRoster {
        self.offer_roster
            .as_ref()
            .filter(|read| read.account == account)
            .map_or(AddingRoster::Unknown, |read| read.roster)
    }

    fn advertises(&self, account: Option<&str>) -> Option<u64> {
        // Only a phone with adding enabled can issue an Inspect and own an active scope.
        let scope = &self.active.as_ref()?.scope;
        let enabled = scope.is_current() && account.is_none_or(|account| scope.account == account);
        can_add_computers_by_code(enabled, self.roster_for(&scope.account))
            .then_some(self.offer_revision)
    }
}

#[derive(Clone, PartialEq, Eq)]
struct RosterReading {
    binding: String,
    read_at: i64,
}

struct OfferRoster {
    account: String,
    roster: AddingRoster,
}

pub(crate) fn roster_of<'a>(capabilities: impl IntoIterator<Item = &'a [String]>) -> AddingRoster {
    let mut roster = AddingRoster::NoComputer;
    for words in capabilities {
        if words.iter().any(|word| word == FED_SERVE_CAPABILITY) {
            if words.iter().any(|word| word == ADDED_VOUCH_CAPABILITY) {
                return AddingRoster::HasVoucher;
            }
            roster = AddingRoster::OnlyOlderComputers;
        }
    }
    roster
}

struct Readiness {
    session: phone_core::SessionId,
    remote: String,
    key: String,
    ready: bool,
}

impl Adding {
    pub(crate) fn advertisement(&self, account: Option<&str>) -> Option<u64> {
        lock(&self.state).advertises(account)
    }

    pub(crate) fn observed_offer(shared: &Shared, account: &str, revision: u64, offered: bool) {
        let mut state = lock(&shared.adding.state);
        if state.advertises(Some(account)) != Some(revision) {
            return;
        }
        let Some(active) = &mut state.active else {
            return;
        };
        let Some(identity) = active.identity.clone() else {
            return;
        };
        active.verified = offered.then(|| identity.clone());
        active.answered_offer = Some(revision);
        tell(
            shared,
            AddingReport::Inspected {
                life: active.scope.life,
                offered: Some(offered),
                identity: Some(Box::new(identity)),
            },
        );
    }

    pub(crate) fn new(control: &str) -> Self {
        Self {
            client: super::Client::new(control),
            state: Mutex::default(),
        }
    }

    pub(crate) fn app_version(&self, version: Option<&str>) {
        self.client.app_version(version);
    }

    pub(crate) fn end_account(&self) {
        let mut state = lock(&self.state);
        state.ended = true;
        state.roster = None;
        state.offer_roster = None;
        state.missing.clear();
        for active in state.active.take().into_iter().chain(state.watching.take()) {
            active.stop.cancel();
        }
    }

    pub(crate) fn offer_roster(
        shared: &Arc<Shared>,
        binding: &str,
        snapshot: Option<bool>,
        read: Option<(String, &[RegistryRow])>,
    ) {
        let refresh = {
            let mut state = lock(&shared.adding.state);
            if state.ended {
                return;
            }
            let is_known = state
                .roster
                .as_ref()
                .is_some_and(|read| read.binding == binding);
            if snapshot.is_none() && !is_known {
                return;
            }
            let scope = state.active.as_ref().map(|active| active.scope.clone());
            let before = scope.as_ref().map(|scope| state.roster_for(&scope.account));
            state.offer_roster =
                read.filter(|_| snapshot.unwrap_or(is_known))
                    .map(|(account, rows)| OfferRoster {
                        account,
                        roster: roster_of(rows.iter().map(|row| row.capabilities.as_slice())),
                    });
            let Some((scope, before)) = scope.zip(before) else {
                return;
            };
            let after = state.roster_for(&scope.account);
            if before == after {
                return;
            }
            let was_allowed = can_add_computers_by_code(true, before);
            let is_allowed = can_add_computers_by_code(true, after);
            if was_allowed != is_allowed {
                // An in-flight answer for the earlier roster cannot decide the offer for this one.
                state.offer_revision += 1;
            }
            tell(
                shared,
                AddingReport::Roster(Private(scope.account.clone()), after),
            );
            (!was_allowed && is_allowed).then_some(scope)
        };
        if let Some(scope) = refresh {
            Self::inspect(shared, scope);
        }
    }

    /// Learns from the account control connection only after a signed list was applied.
    pub(crate) async fn verified_roster(shared: &Arc<Shared>, binding: String, complete: bool) {
        {
            let mut state = lock(&shared.adding.state);
            if state.ended {
                return;
            }
            state.roster = complete.then(|| RosterReading {
                binding,
                read_at: wall_millis(),
            });
        }
        resolve_missing_take_ins(shared).await;
    }

    pub(crate) fn connected(shared: &Arc<Shared>, peer: PublicKey, number: i64) {
        let scope = lock(&shared.adding.state)
            .active
            .as_ref()
            .map(|active| active.scope.clone());
        // Even when the sheet has ended, this session may be the first since
        // the pairing was made, and that fact is for the Computers page.
        let shared = shared.clone();
        let tasks = shared.tasks.clone();
        tasks.spawn(async move {
            let request = shared
                .with_store(move |store| {
                    let exact = ExactPairing {
                        file_name: store.local_identity().ok()?.incarnation,
                        computer: peer,
                        number,
                    };
                    if !store.added_pairing_unconnected(&exact).ok()? {
                        return None;
                    }
                    store.added_pairing_connected(&exact).ok()?
                })
                .await
                .flatten();
            if let Some(request) = request {
                if let Some(scope) = scope {
                    tell(
                        &shared,
                        AddingReport::Connected(
                            scope.life,
                            phone_store::computer_key(peer),
                            add::Bytes::new(request.into_bytes()),
                            number,
                        ),
                    );
                }
                shared.reads_the_members();
            }
        });
    }

    pub(crate) fn take(
        shared: &Arc<Shared>,
        computers: &HashMap<ComputerKey, Arc<Computer>>,
        order: AddingOrder,
    ) {
        match order {
            AddingOrder::End(life) => {
                let state = &mut *lock(&shared.adding.state);
                for place in [&mut state.active, &mut state.watching] {
                    if let Some(active) = place.take_if(|active| active.scope.life == life) {
                        active.stop.cancel();
                    }
                }
            }
            AddingOrder::Watch(scope) => Self::watch(shared, scope),
            AddingOrder::Inspect(scope) => Self::inspect(shared, scope),
            AddingOrder::Next(old, scope) => {
                let mut state = lock(&shared.adding.state);
                if let Some(active) = state.active.as_mut().filter(|active| {
                    active.scope.life == old && active.scope.account == scope.account
                }) {
                    active.stop.cancel();
                    active.scope = scope.clone();
                    active.stop = CancellationToken::new();
                    active.calls.clear();
                    active.tail = None;
                    active.ready.clear();
                }
                let refresh = state
                    .advertises(Some(&scope.account))
                    .is_some_and(|revision| {
                        state.active.as_ref().is_some_and(|active| {
                            active.scope == scope && active.answered_offer != Some(revision)
                        })
                    });
                drop(state);
                if refresh {
                    Self::inspect(shared, scope);
                }
            }
            AddingOrder::Bindings(scope) => {
                Self::bindings(shared, scope, computers.values().cloned().collect())
            }
            AddingOrder::Stop(ticket) => {
                let mut state = lock(&shared.adding.state);
                if let Some(stop) = state
                    .of_life(ticket.life)
                    .and_then(|active| active.calls.get(&ticket.number))
                {
                    stop.cancel();
                }
            }
            AddingOrder::Do(scope, order) => {
                let Some(add::Order { number, work }) = order.take() else {
                    return;
                };
                let target = match &work {
                    Work::Deliver { destination, .. } => computers
                        .values()
                        .find(|computer| computer.peer.to_hex() == destination.device_key)
                        .cloned(),
                    _ => None,
                };
                Self::run(shared, scope, number, work, target);
            }
        }
    }

    fn inspect(shared: &Arc<Shared>, scope: AddingScope) {
        let stop = {
            let mut state = lock(&shared.adding.state);
            if state.ended {
                return;
            }
            if state
                .active
                .as_ref()
                .is_some_and(|active| active.scope != scope)
            {
                return;
            }
            let first = state.active.is_none();
            let active = state
                .active
                .get_or_insert_with(|| Active::new(scope.clone()));
            let stop = active.stop.clone();
            if first {
                let roster = state.roster_for(&scope.account);
                tell(
                    shared,
                    AddingReport::Roster(Private(scope.account.clone()), roster),
                );
            }
            stop
        };
        let shared = shared.clone();
        let tasks = shared.tasks.clone();
        tasks.spawn(async move {
            let (offer, identity) = tokio::select! {
                biased;
                () = stop.cancelled() => return,
                result = inspect(&shared, &scope) => result,
            };
            {
                let mut state = lock(&shared.adding.state);
                let offer = offer.filter(|(revision, _)| {
                    state.advertises(Some(&scope.account)) == Some(*revision)
                });
                let Some(active) = state.active.as_mut().filter(|active| active.scope == scope)
                else {
                    return;
                };
                if let Some((revision, offered)) = offer {
                    active.verified = identity.as_ref().filter(|_| offered).cloned();
                    active.answered_offer = Some(revision);
                } else if active.verified != identity {
                    active.verified = None;
                }
                active.identity.clone_from(&identity);
                if !active.stop.is_cancelled() {
                    tell(
                        &shared,
                        AddingReport::Inspected {
                            life: scope.life,
                            offered: offer.map(|(_, offered)| offered),
                            identity: identity.map(Box::new),
                        },
                    );
                }
            }
        });
    }

    fn watch(shared: &Arc<Shared>, scope: AddingScope) {
        let stop = {
            let mut state = lock(&shared.adding.state);
            if state.ended {
                return;
            }
            if let Some(old) = state.watching.take_if(|active| active.scope != scope) {
                old.stop.cancel();
            }
            let active = state
                .watching
                .get_or_insert_with(|| Active::new(scope.clone()));
            active.stop.clone()
        };
        let shared = shared.clone();
        let tasks = shared.tasks.clone();
        tasks.spawn(async move {
            let way = tokio::select! {
                biased;
                () = stop.cancelled() => return,
                way = way(&shared, &scope) => way,
            };
            if let Some(way) = way {
                let own = add::Own {
                    account: scope.account.clone(),
                    device_id: way.local.to_hex(),
                    name: way.name,
                    identity: way.identity,
                };
                tell(&shared, AddingReport::Watching(scope.life, Box::new(own)));
            }
        });
    }

    fn bindings(shared: &Arc<Shared>, scope: AddingScope, computers: Vec<Arc<Computer>>) {
        let Some(stop) = shared.adding.scope_stop(&scope) else {
            return;
        };
        let shared = shared.clone();
        let tasks = shared.tasks.clone();
        tasks.spawn(async move {
            let bindings = tokio::select! {
                biased;
                () = stop.cancelled() => return,
                bindings = bindings(&shared, &scope, &computers) => bindings,
            };
            tell(&shared, AddingReport::Bindings(scope.life, bindings));
        });
    }

    fn scope_stop(&self, scope: &AddingScope) -> Option<CancellationToken> {
        lock(&self.state)
            .active
            .as_ref()
            .filter(|active| &active.scope == scope)
            .map(|active| active.stop.clone())
    }

    fn run(
        shared: &Arc<Shared>,
        scope: AddingScope,
        number: u64,
        work: Work,
        target: Option<Arc<Computer>>,
    ) {
        let ticket = AddingTicket {
            life: scope.life,
            number,
        };
        let is_poll = matches!(work, Work::ReadMessages { .. });
        let parallel = is_poll || matches!(work, Work::MakeProof { .. } | Work::Deliver { .. });
        let (stop, serial) = {
            let mut state = lock(&shared.adding.state);
            let Some(active) = state.of(&scope) else {
                return;
            };
            let stop = active.stop.child_token();
            active.calls.insert(number, stop.clone());
            let serial = (!parallel).then(|| {
                let (done, after) = oneshot::channel();
                (active.tail.replace(after), done)
            });
            (stop, serial)
        };
        let shared = shared.clone();
        let tasks = shared.tasks.clone();
        tasks.spawn(async move {
            let (after, done) = serial.map_or((None, None), |(after, done)| (after, Some(done)));
            let carry = async {
                if let Some(after) = after { let _ = after.await; }
                execute(&shared, &scope, work, target).await
            };
            let answer = tokio::select! {
                biased;
                () = stop.cancelled() => None,
                answer = async {
                    if is_poll { timeout(Duration::from_secs(35), carry).await.unwrap_or(Some(Answer::Messages(Err(add::CallError::Unknown(add::Unknown::NoAnswer))))) }
                    else { carry.await }
                } => answer,
            };
            if let Some(active) = lock(&shared.adding.state).of(&scope) {
                active.calls.remove(&number);
            }
            if let Some(answer) = answer {
                if scope.is_current() {
                    tell(&shared, AddingReport::Answer(ticket, AddingOnce::new(answer)));
                } else if let Answer::Proof(Some(proof)) = answer {
                    shared.proofs.retire_add_proof(scope.account.clone(), proof.key).await;
                }
            }
            drop(done);
            if is_poll {
                let current = lock(&shared.adding.state).active.as_ref().map(|active| active.scope.life);
                if let Some(life) = current { tell(&shared, AddingReport::PollSlotFreed(life)); }
            }
        });
    }
}

fn tell(shared: &Shared, report: AddingReport) {
    shared.outlet.tell(Report::Adding(report));
}

struct Way {
    /// `None` without a registered approval key. Reading the list needs none.
    identity: Option<add::Identity>,
    local: PublicKey,
    name: String,
    token: Secret,
}

async fn way(shared: &Shared, scope: &AddingScope) -> Option<Way> {
    let account = scope.account.clone();
    let name = clean_name(&lock(&shared.device_name));
    shared
        .with_store(move |store| {
            let (id, pin) = store.account_pin().ok()??;
            if id != account {
                return None;
            }
            let keys = store.device_keys().ok()??;
            let local = keys.public();
            let device_key = local.to_hex();
            let registration = store.approval_key().ok()?;
            let registration =
                registration.filter(|its| its.account == id && its.device_id == device_key);
            let own_name = name.clone();
            let identity = registration.and_then(|registration| {
                let registered: phone_devices::P256PublicKey =
                    registration.p256_pubkey_hex.parse().ok()?;
                let public_key = decode_hex::<65>(&registered.to_hex())?.to_vec();
                Some(add::Identity {
                    account: Account {
                        id,
                        key_id: pin.key_id,
                        public_key: pin.ed25519_pubkey_hex,
                    },
                    phone: ApprovingDevice {
                        device_key,
                        ed25519: keys.cloud_signing_public_hex()?,
                        class: ApproverClass::Phone,
                        name,
                        machine_id: None,
                    },
                    key_id: registration.phone_key_id,
                    public_key,
                })
            });
            Some(Way {
                identity,
                local,
                name: own_name,
                token: Secret::new(store.renewal_token().ok()?),
            })
        })
        .await?
}

async fn inspect(
    shared: &Arc<Shared>,
    scope: &AddingScope,
) -> (Option<(u64, bool)>, Option<add::Identity>) {
    let identity = way(shared, scope).await.and_then(|way| way.identity);
    let Some(address) = service(&shared.service.control_url, "/v1/device/record") else {
        return (None, identity);
    };
    let account = scope.account.clone();
    let token = shared
        .with_store(move |store| {
            if store.account_pin().ok()??.0 != account {
                return None;
            }
            Some(Secret::new(store.renewal_token().ok()?))
        })
        .await
        .flatten();
    let may_ask = lock(&shared.proxy).is_some()
        && shared.adding.advertisement(Some(&scope.account)).is_some();
    let offered = if let Some(token) = token.filter(|_| may_ask && scope.is_current()) {
        shared
            .device_offers(&scope.account, address, token)
            .await
            .and_then(|offers| offers.addition)
    } else {
        None
    };
    (offered, identity)
}

async fn execute(
    shared: &Arc<Shared>,
    scope: &AddingScope,
    work: Work,
    target: Option<Arc<Computer>>,
) -> Option<Answer> {
    if !scope.is_current() {
        return None;
    }
    if let Work::DropUnusedProof { key } = work {
        shared
            .proofs
            .retire_add_proof(scope.account.clone(), key)
            .await;
        return None;
    }
    let way = way(shared, scope).await;
    if !scope.is_current() {
        return None;
    }
    let verified = lock(&shared.adding.state)
        .of(scope)
        .and_then(|active| active.verified.clone());
    // The offer gates new additions, not finishing one the phone already has in storage.
    let finishing = matches!(
        work,
        Work::Approve { .. }
            | Work::CancelChallenge { .. }
            | Work::Cancel { .. }
            | Work::ListAdds { .. }
            | Work::EndPairing { .. }
    );
    // What signs nothing needs no key either.
    let needs_a_key = !matches!(work, Work::ListAdds { .. } | Work::EndPairing { .. });
    let may = |way: &Way| {
        (way.identity.is_some() || !needs_a_key) && (finishing || verified == way.identity)
    };
    let Some(way) = way.filter(may) else {
        return unavailable(work);
    };
    match work {
        Work::MakeProof {
            device_key,
            challenge,
        } => {
            let proof = match PublicKey::from_hex(&device_key) {
                Ok(computer) if computer != way.local => {
                    shared
                        .proofs
                        .addition_proof(&scope.account, computer, challenge)
                        .await
                }
                _ => None,
            };
            Some(Answer::Proof(proof))
        }
        Work::StorePairing(pairing) => {
            let ok = store_pairing(shared, scope, way.local, *pairing).await;
            Some(Answer::PairingStored(ok))
        }
        Work::EndPairing { request, device_id } => {
            let device = device_id
                .as_deref()
                .map(PublicKey::from_hex)
                .transpose()
                .ok()?;
            let account = scope.account.clone();
            if matches!(
                shared
                    .with_store(move |store| store.end_added_pairing(&account, &request, device))
                    .await,
                Some(Ok(true))
            ) {
                shared.reads_the_members();
                shared.proofs.report_retirements().await;
            }
            None
        }
        Work::Deliver { destination, array } => {
            let link = match target {
                Some(computer) => deliver(shared, scope, &computer, destination, array).await,
                None => None,
            };
            Some(Answer::Delivered(link))
        }
        work @ Work::ListAdds { .. } if lock(&shared.proxy).is_some() => {
            let watched = watch_snapshot(shared, scope).await;
            let answer = shared.adding.client.execute(&way.token, work).await;
            if let Some(Answer::Listed(Ok(listing))) = &answer {
                reconcile_take_ins(shared, scope, watched, &listing.rows).await;
                waiting_for_continue(shared, scope, &way, &listing.rows).await;
            }
            answer
        }
        work if lock(&shared.proxy).is_some() => {
            shared.adding.client.execute(&way.token, work).await
        }
        work => unavailable(work),
    }
}

fn unavailable(work: Work) -> Option<Answer> {
    let refused = add::CallError::NotSent(add::NotSent::Unavailable);
    Some(match work {
        Work::Take { .. } => Answer::Taken(Err(refused)),
        Work::SendMessage { .. } | Work::LeaveStatement { .. } | Work::Decline { .. } => {
            Answer::Sent(Err(refused))
        }
        Work::ReadMessages { .. } => Answer::Messages(Err(refused)),
        Work::Challenge(_) | Work::CancelChallenge { .. } => Answer::Challenge(Err(refused)),
        Work::Approve { .. } | Work::Cancel { .. } => Answer::AddView(Err(refused)),
        Work::ListAdds { .. } => Answer::Listed(Err(refused)),
        Work::MakeProof { .. } => Answer::Proof(None),
        Work::StorePairing(_) => Answer::PairingStored(false),
        Work::Deliver { .. } => Answer::Delivered(None),
        _ => return None,
    })
}

async fn store_pairing(
    shared: &Arc<Shared>,
    scope: &AddingScope,
    local: PublicKey,
    pairing: add::Pairing,
) -> bool {
    let Ok(key) = PublicKey::from_hex(&pairing.computer.device_key) else {
        return false;
    };
    let Some(machine_id) = decode_hex(&pairing.computer.machine_id) else {
        return false;
    };
    let computer = AddedComputer {
        key,
        name: pairing.computer.name,
        machine_id,
    };
    let watches_removal = pairing.computer.member.is_none();
    let pin = shared.store.add_pin(
        scope.account.clone(),
        pairing.request,
        local,
        computer.clone(),
        pairing.proof_key,
    );
    let view = Arc::new(if watches_removal {
        pin.watch_removal()
    } else {
        pin
    });
    let saved = save_kept(computer, local, view).await.is_ok();
    if saved {
        shared.reads_the_members();
        let driver = shared.clone();
        shared.tasks.spawn(async move {
            driver.proofs.report_retirements().await;
            tell(&driver, AddingReport::ListHasChanged(None));
        });
    }
    saved
}

/// Says which computers have joined the account through this phone and were never connected to it since.
async fn waiting_for_continue(
    shared: &Arc<Shared>,
    scope: &AddingScope,
    way: &Way,
    listed: &[add::ListedAdd],
) {
    // The sheet has a life of its own, and only it wants to know this.
    let life = lock(&shared.adding.state)
        .active
        .as_ref()
        .filter(|active| active.scope.account == scope.account)
        .map(|active| active.scope.life);
    let Some(life) = life else { return };
    let account = scope.account.clone();
    let wait = shared
        .with_store(move |store| store.unconnected_additions(&account))
        .await;
    let Some(Ok(wait)) = wait else { return };
    let own = way.local.to_hex();
    let computers = wait
        .into_iter()
        .filter(|(request, key)| {
            listed.iter().any(|row| {
                matches!(row, add::ListedAdd::Readable(row)
                    if row.account == scope.account && row.state == add::AddState::Joined
                        && row.request == *request && row.device_id == key.to_hex()
                        && row.approver_device_id == own)
            })
        })
        .map(|(_, peer)| phone_store::computer_key(peer))
        .collect();
    tell(shared, AddingReport::WaitingForContinue(life, computers));
}

async fn watch_snapshot(shared: &Shared, scope: &AddingScope) -> Vec<WatchedAddition> {
    let account = scope.account.clone();
    shared
        .with_store(move |store| store.watched_additions(&account))
        .await
        .and_then(Result::ok)
        .unwrap_or_default()
}

async fn reconcile_take_ins(
    shared: &Arc<Shared>,
    scope: &AddingScope,
    watched: Vec<WatchedAddition>,
    rows: &[add::ListedAdd],
) {
    if watched.is_empty() || !scope.is_current() {
        return;
    }
    let wall = wall_millis();
    let changes = {
        let state = &mut *lock(&shared.adding.state);
        if state.of(scope).is_none() {
            return;
        }
        let mut changes = Vec::new();
        for one in watched {
            let age = age_at(&one, wall);
            let standing = add::standing_for(
                &scope.account,
                &one.request,
                Some(&one.computer.to_hex()),
                rows,
            );
            state
                .missing
                .retain(|pending| pending.request != one.request);
            if standing == add::Standing::NotListed
                && add::afterwards(add::Standing::Waiting, age) == add::Afterwards::LetGo
            {
                // The service only lists recent additions. Absence can also mean the phone
                // slept through a cancellation. A fresh signed devices list is the tie-breaker.
                state.missing.push(one);
                continue;
            }
            match add::afterwards(standing, age) {
                add::Afterwards::KeepLooking => {}
                add::Afterwards::LetGo => changes.push((one, false)),
                add::Afterwards::TakeOut => changes.push((one, true)),
            }
        }
        changes
    };
    finish_take_ins(shared, scope, changes).await;
    resolve_missing_take_ins(shared).await;
}

pub(super) fn wall_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|now| i64::try_from(now.as_millis()).ok())
        .unwrap_or_default()
}

fn age_at(one: &WatchedAddition, wall: i64) -> u64 {
    u64::try_from(wall.saturating_sub(one.taken_in_at)).unwrap_or_default()
}

async fn resolve_missing_take_ins(shared: &Arc<Shared>) {
    let (scope, reading) = {
        let state = lock(&shared.adding.state);
        let active = state.watching.as_ref().or(state.active.as_ref());
        let Some((active, reading)) = active.zip(state.roster.as_ref()) else {
            return;
        };
        if state.missing.is_empty()
            || !(0..=180_000).contains(&wall_millis().saturating_sub(reading.read_at))
        {
            return;
        }
        (active.scope.clone(), reading.clone())
    };
    let account = scope.account.clone();
    let binding = reading.binding.clone();
    let Some(Some(rows)) = shared
        .with_store(move |store| {
            let (current, pin) = store.account_pin().ok()??;
            if current != account || account_binding_for_pin(&current, &pin) != binding {
                return None;
            }
            store.listed_devices(&binding).ok().map(|rows| {
                rows.into_iter()
                    .map(|row| (row.enrollment_id, row.x25519_pubkey_hex))
                    .collect::<Vec<_>>()
            })
        })
        .await
    else {
        return;
    };
    let changes = {
        let mut state = lock(&shared.adding.state);
        if state.roster.as_ref() != Some(&reading) {
            return;
        }
        if state.of(&scope).is_none() {
            return;
        }
        let mut waiting = Vec::new();
        let mut finished = Vec::new();
        for one in std::mem::take(&mut state.missing) {
            let age = age_at(&one, reading.read_at);
            let computer = one.computer.to_hex();
            let standing = roster_standing(Some(&rows), &one.request, &computer, age);
            match standing.map(|standing| add::afterwards(standing, age)) {
                None | Some(add::Afterwards::KeepLooking) => waiting.push(one),
                Some(add::Afterwards::LetGo) => finished.push((one, false)),
                Some(add::Afterwards::TakeOut) => finished.push((one, true)),
            }
        }
        state.missing = waiting;
        finished
    };
    finish_take_ins(shared, &scope, changes).await;
}

fn roster_standing(
    rows: Option<&[(String, String)]>,
    request: &str,
    computer: &str,
    age_at_read: u64,
) -> Option<add::Standing> {
    if add::afterwards(add::Standing::Waiting, age_at_read) != add::Afterwards::LetGo {
        return None;
    }
    // Older entries without a request id do not establish that this request joined.
    Some(
        if rows?
            .iter()
            .any(|(id, key)| id == request && key == computer)
        {
            add::Standing::Joined
        } else {
            add::Standing::Gone
        },
    )
}

#[cfg(test)]
#[test]
fn adding_checks_the_signed_roster_when_a_watched_request_ages_out_of_the_list() {
    let age = 8 * 24 * 60 * 60 * 1_000;
    let check =
        |rows: Option<&[(String, String)]>| roster_standing(rows, "addition", "computer", age);
    assert_eq!(check(None), None);
    assert_eq!(check(Some(&[])), Some(add::Standing::Gone));
    assert_eq!(
        check(Some(&[("replacement".into(), "computer".into())])),
        Some(add::Standing::Gone)
    );
    assert_eq!(
        check(Some(&[("addition".into(), "computer".into())])),
        Some(add::Standing::Joined)
    );
    assert_eq!(roster_standing(Some(&[]), "addition", "computer", 1), None);
}

async fn finish_take_ins(
    shared: &Arc<Shared>,
    scope: &AddingScope,
    changes: Vec<(WatchedAddition, bool)>,
) {
    if changes.is_empty() || !scope.is_current() {
        return;
    }
    let account = scope.account.clone();
    let removed = shared
        .with_store(move |store| {
            let mut removed = false;
            for (one, take_out) in changes {
                removed |= store
                    .finish_watched_addition(&account, &one, take_out)
                    .unwrap_or(false);
            }
            removed
        })
        .await;
    if removed == Some(true) {
        shared.reads_the_members();
        shared.proofs.report_retirements().await;
    }
}

async fn bindings(
    shared: &Shared,
    scope: &AddingScope,
    computers: &[Arc<Computer>],
) -> Vec<add::Binding> {
    let Some(identity) = way(shared, scope).await.and_then(|way| way.identity) else {
        return Vec::new();
    };
    let rows = shared
        .with_store(|store| {
            Some((
                store.local_identity().ok()?.incarnation,
                store.computers().ok()?,
            ))
        })
        .await
        .flatten();
    let Some((file_name, rows)) = rows else {
        return Vec::new();
    };
    let checks = rows.into_iter().filter_map(|row| {
        let name = row.name?;
        let machine_id = super::wire::hex(&row.machine_id?);
        let peer = row.key;
        let exact = ExactPairing {
            file_name: file_name.clone(),
            computer: peer,
            number: row.pairing,
        };
        let computer = computers
            .iter()
            .find(|computer| computer.peer == peer)
            .cloned();
        let account = scope.account.clone();
        let key = identity.key_id.clone();
        let approval_key = key.clone();
        Some(async move {
            let found = exact_binding(shared, exact.clone()).await?;
            let live = computer
                .as_ref()
                .and_then(|computer| computer.session())
                .filter(|session| session.pairing == Some(exact.number));
            let connected = live.is_some();
            let remote = found.clone();
            let ready = if let (Some(computer), Some(session)) = (computer, live) {
                let cached = lock(&shared.adding.state)
                    .active
                    .as_ref()
                    .filter(|active| active.scope == *scope)
                    .and_then(|active| active.ready.get(&exact.number))
                    .filter(|reply| {
                        reply.session == session.id && reply.remote == remote && reply.key == key
                    })
                    .map(|reply| reply.ready);
                let ready = if let Some(ready) = cached {
                    Some(ready)
                } else {
                    rpc(shared, &session, "callosum.computer_approval_ready", "{}")
                        .await
                        .and_then(|body| ready_reply(&body))
                };
                if computer.session_with(session.id).is_none()
                    || exact_binding(shared, exact.clone()).await.as_ref() != Some(&found)
                {
                    return None;
                }
                if let Some(ready) = ready.filter(|_| cached.is_none()) {
                    {
                        let mut state = lock(&shared.adding.state);
                        let active = state
                            .active
                            .as_mut()
                            .filter(|active| active.scope == *scope)?;
                        active.ready.insert(
                            exact.number,
                            Readiness {
                                session: session.id,
                                remote: remote.clone(),
                                key: key.clone(),
                                ready,
                            },
                        );
                    }
                    let remember = exact.clone();
                    let _ = shared
                        .with_store(move |store| {
                            store.add_readiness(&remember, &remote, &account, &key, Some(ready))
                        })
                        .await;
                }
                ready.unwrap_or(false)
            } else {
                let expected = exact.clone();
                shared
                    .with_store(move |store| {
                        store
                            .add_readiness(&expected, &remote, &account, &key, None)
                            .ok()
                            .flatten()
                    })
                    .await
                    .flatten()?
            };
            Some(add::Binding {
                computer: PairedComputer {
                    device_key: peer.to_hex(),
                    machine_id,
                    name: clean_name(&name),
                },
                pairing_id: found,
                local_pairing: exact.number,
                approval_key: ready.then_some(approval_key),
                connected,
            })
        })
    });
    futures_util::future::join_all(checks)
        .await
        .into_iter()
        .flatten()
        .collect()
}

fn decode_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    if !super::wire::lower_hex(text, N * 2) {
        return None;
    }
    let mut bytes = [0; N];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(bytes)
}

async fn exact_binding(shared: &Shared, exact: ExactPairing) -> Option<String> {
    shared
        .with_store(move |store| match store.pairing_binding(&exact) {
            Ok(PairingBinding::Bound(remote)) if valid_pairing_id(&remote) => Some(remote),
            _ => None,
        })
        .await?
}

fn valid_pairing_id(remote: &str) -> bool {
    (1..=96).contains(&remote.len())
        && remote
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b":._-".contains(&byte))
}

async fn rpc(
    shared: &Shared,
    session: &Session,
    method: &'static str,
    params: &str,
) -> Option<Zeroizing<Vec<u8>>> {
    let body = format!(r#"{{"method":"{method}","params":{params}}}"#).into_bytes();
    let call = shared.library.call_unary(
        &session.wire,
        phone_wire::services::CALLOSUM,
        CallSurface::Management,
        body,
        crate::computer::deadline(5_000),
    );
    tokio::select! {
        biased;
        () = session.over() => None,
        answer = call => crate::meanings::answer(answer).ok().map(Zeroizing::new),
    }
}

async fn deliver(
    shared: &Shared,
    scope: &AddingScope,
    computer: &Computer,
    destination: add::Destination,
    array: add::Bytes,
) -> Option<add::Link> {
    let session = computer.session()?;
    let number = session.pairing?;
    let peer = computer.peer;
    let owner = scope.account.clone();
    let exact = shared
        .with_store(move |store| {
            if store.account_pin().ok()??.0 != owner {
                return None;
            }
            Some(ExactPairing {
                file_name: store.local_identity().ok()?.incarnation,
                computer: peer,
                number,
            })
        })
        .await??;
    let remote = exact_binding(shared, exact.clone()).await?;
    if destination.local_pairing != number
        || destination.pairing_id != remote
        || computer.session_with(session.id).is_none()
        || !scope.is_current()
    {
        return None;
    }
    let statements = std::str::from_utf8(array.expose()).ok()?;
    #[derive(serde::Serialize)]
    struct Params<'a> {
        statements: &'a str,
    }
    let params = Zeroizing::new(serde_json::to_string(&Params { statements }).ok()?);
    let response = rpc(
        shared,
        &session,
        "callosum.computer_approval_deliver",
        &params,
    )
    .await?;
    if exact_binding(shared, exact).await.as_ref() != Some(&remote)
        || computer.session_with(session.id).is_none()
    {
        return None;
    }
    delivery_reply(&response)
}

fn ready_reply(reply: &[u8]) -> Option<bool> {
    #[derive(serde::Deserialize)]
    struct Ready<'a> {
        ready: bool,
        reason: Option<&'a str>,
    }
    let reply: Ready<'_> = serde_json::from_slice(reply).ok()?;
    Some(reply.ready && reply.reason.is_none())
}

fn delivery_reply(reply: &[u8]) -> Option<add::Link> {
    #[derive(serde::Deserialize)]
    struct Delivery<'a> {
        state: &'a str,
        reason: Option<&'a str>,
        works_at_ms: Option<serde_json::Value>,
    }
    let Delivery {
        state,
        reason,
        works_at_ms,
    } = serde_json::from_slice(reply).ok()?;
    let at = works_at_ms
        .as_ref()
        .and_then(|value| value.as_i64().or_else(|| value.as_str()?.parse().ok()));
    match (state, reason, at) {
        ("granted", None, _) | ("waiting", Some("account"), _) => Some(add::Link::Waiting),
        ("waiting", Some("time"), Some(at)) if at > 0 => Some(add::Link::LetsInAt(at)),
        ("waiting", Some("person"), _) => Some(add::Link::AsksThere),
        ("refused", _, _) => add::Link::read(state, reason, at),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adding_statement_replies_never_report_a_connection() {
        assert_eq!(
            ready_reply(br#"{"ready":true,"future_member":1}"#),
            Some(true)
        );
        assert_eq!(
            ready_reply(br#"{"ready":true,"reason":"future"}"#),
            Some(false)
        );
        assert_eq!(ready_reply(br#"{"ready":true,"ready":false}"#), None);
        assert_eq!(
            delivery_reply(br#"{"state":"granted"}"#),
            Some(add::Link::Waiting)
        );
        assert_eq!(
            delivery_reply(br#"{"state":"granted","reason":"future"}"#),
            None
        );
        assert_eq!(
            delivery_reply(br#"{"state":"waiting","reason":"future"}"#),
            None
        );
        assert_eq!(
            delivery_reply(br#"{"state":"waiting","reason":"time","works_at_ms":"123"}"#),
            Some(add::Link::LetsInAt(123))
        );
        assert_eq!(
            delivery_reply(br#"{"state":"waiting","reason":"person"}"#),
            Some(add::Link::AsksThere)
        );
        assert_eq!(delivery_reply(br#"{"state":"connected"}"#), None);
    }

    /// The answers of a computer that takes the approval directly, as the service has recorded them.
    #[test]
    fn each_recorded_answer_of_a_computer_is_read() {
        let recorded: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../fixtures/computer-approval-v1/ops.json"))
                .unwrap();
        let mut read = Vec::new();
        for case in &recorded {
            let (name, request) = (case["name"].as_str().unwrap(), &case["request"]);
            let reply = case["reply"].to_string();
            match request["method"].as_str().unwrap() {
                "callosum.computer_approval_ready" => {
                    assert_eq!(request["params"], serde_json::json!({}));
                    assert_eq!(
                        ready_reply(reply.as_bytes()),
                        Some(name == "ready"),
                        "{name}"
                    );
                }
                "callosum.computer_approval_deliver" => {
                    // The array crosses as text, exactly as it was signed.
                    assert!(request["params"]["statements"].is_string(), "{name}");
                    read.push((name, delivery_reply(reply.as_bytes()).unwrap()));
                }
                _ => {}
            }
        }
        use add::{Link, NotTaken};
        assert_eq!(
            read,
            [
                ("waiting for account", Link::Waiting),
                ("statement expired", Link::NotTaken(NotTaken::TooLate)),
                ("waiting for a person", Link::AsksThere),
                ("waiting for the time", Link::LetsInAt(1_798_744_014_085)),
                ("granted", Link::Waiting),
                ("cancelled", Link::NotTaken(NotTaken::Other)),
                ("removed", Link::NotTaken(NotTaken::RemovedThere)),
                ("changed", Link::NotTaken(NotTaken::Other)),
                (
                    "machine already paired",
                    Link::NotTaken(NotTaken::PairedAlready)
                ),
            ]
        );
    }

    #[test]
    fn adding_only_uses_remote_pairing_ids_the_recipient_can_read() {
        assert!(valid_pairing_id("Exact.ID:_-3"));
        assert!(valid_pairing_id(&"a".repeat(96)));
        for id in ["", "not an id", "too/many", "é", &"0".repeat(97)] {
            assert!(!valid_pairing_id(id));
        }
    }
}
