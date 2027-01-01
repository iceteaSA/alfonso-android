//! Carries a lost computer's removal between the work loop and the account service.

mod calls;

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use cortexkit_fed_client::approvals::{ApprovalClient, OtherRemovalRetry, PreparedOtherRemoval};
use phone_core::{RemovingOrder, RemovingReport, Report};
use phone_devices::account_removal::{
    Account, AccountLifetime, Correlation, DecisionEnd, DecisionResult, DeviceRecordOffer,
    DeviceRecordRead, DriverHandle, DriverRequest, GateAnswer, GateRequest, HandleDiscard,
    HandleSlot, PrepareEnd, PrepareResult, RegistrationRevision,
};
use phone_devices::{PhoneRegistration, Private, RosterDevice, SignerError};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

use crate::computer::{Shared, lock};
use crate::outlet::Outlet;

type Signed = Result<Vec<u8>, SignerError>;

#[derive(Default)]
pub(crate) struct Removals(Mutex<Lifetime>);

#[derive(Default)]
struct Lifetime {
    active: Option<Arc<Session>>,
    // A previous connection's roster is not evidence that the first list of this connection arrived.
    verified: bool,
    epoch: u64,
    told: Option<Vec<RosterDevice>>,
}

struct Session {
    account: Account,
    registration: RegistrationRevision,
    ended: CancellationToken,
    inner: Mutex<SessionState>,
}

#[derive(Default)]
struct SessionState {
    client: Option<(PhoneRegistration, Arc<ApprovalClient>)>,
    replaced: bool,
    calls: HashMap<Correlation, Call>,
    handles: HashMap<DriverHandle, (Correlation, Material)>,
}

#[derive(Default)]
struct Call {
    abandoned: CancellationToken,
    waiting: Option<Waiting>,
}

enum Waiting {
    Gate(GateRequest, oneshot::Sender<GateAnswer>),
    Signature(oneshot::Sender<Signed>),
}

enum Material {
    Prepared(Box<PreparedOtherRemoval>),
    Retry(OtherRemovalRetry),
}

impl Material {
    fn slot(&self) -> HandleSlot {
        match self {
            Self::Prepared(_) => HandleSlot::Preparation,
            Self::Retry(_) => HandleSlot::Retry,
        }
    }
}

impl Removals {
    pub fn take(shared: &Arc<Shared>, order: RemovingOrder) {
        let this = &shared.removals;
        match order {
            RemovingOrder::Start {
                account,
                registration,
            } => {
                let mut life = lock(&this.0);
                if life.active.as_ref().is_some_and(|active| {
                    active.account == account && active.registration == registration
                }) {
                    return;
                }
                life.stop();
                life.active = Some(Arc::new(Session {
                    account,
                    registration,
                    ended: CancellationToken::new(),
                    inner: Mutex::default(),
                }));
                if life.verified {
                    refreshes_the_registry(shared);
                }
            }
            RemovingOrder::End => this.end(),
            RemovingOrder::TellRegistry => {
                let mut life = lock(&this.0);
                if life.active.is_some() {
                    life.told = None;
                    if life.verified {
                        refreshes_the_registry(shared);
                    }
                }
            }
            RemovingOrder::ReadOffer(read) => {
                if let Some(session) = this.session(read.account) {
                    reads_offer(shared, session, read);
                } else {
                    report(
                        &shared.outlet,
                        RemovingReport::Offered(read, DeviceRecordOffer::Unavailable),
                    );
                }
            }
            RemovingOrder::Do(order) => this.request(shared, order),
            RemovingOrder::Sign(correlation, Private(end)) => {
                if let Some(session) = this.session(correlation.sheet.account) {
                    session.sign(correlation, end);
                }
            }
        }
    }

    pub fn end(&self) {
        lock(&self.0).stop();
    }

    pub fn reconnected(&self) {
        let mut life = lock(&self.0);
        life.epoch += 1;
        life.verified = false;
        life.told = None;
    }

    pub fn has_verified_list(&self) {
        lock(&self.0).verified = true;
    }

    pub fn registry_epoch(&self) -> Option<u64> {
        let life = lock(&self.0);
        (life.verified && life.active.is_some()).then_some(life.epoch)
    }

    pub fn registry(&self, outlet: &Outlet, epoch: u64, account: String, rows: Vec<RosterDevice>) {
        let mut life = lock(&self.0);
        if life.epoch == epoch
            && life
                .active
                .as_ref()
                .is_some_and(|session| session.account.id.0 == account)
            && life.told.as_ref() != Some(&rows)
        {
            life.told = Some(rows.clone());
            report(
                outlet,
                RemovingReport::Registry(Private(account), Private(rows)),
            );
        }
    }

    fn session(&self, account: AccountLifetime) -> Option<Arc<Session>> {
        lock(&self.0)
            .active
            .as_ref()
            .filter(|s| s.account.lifetime == account)
            .cloned()
    }

    fn request(&self, shared: &Arc<Shared>, order: DriverRequest) {
        match order {
            DriverRequest::Prepare {
                correlation,
                registration,
                target,
            } => {
                let session = self.session(correlation.sheet.account);
                if let Some(session) = session.filter(|s| s.registration == registration) {
                    session.begin(shared, correlation, move |shared, session| async move {
                        let end = calls::prepare(&shared, &session, target).await;
                        session.finish(&shared.outlet, correlation, |state| {
                            let result = match end {
                                Ok(prepared) if !state.replaced => {
                                    let handle = SessionState::next_handle();
                                    let preview = calls::preview(&prepared, handle.number());
                                    state.handles.insert(
                                        handle,
                                        (correlation, Material::Prepared(Box::new(prepared))),
                                    );
                                    PrepareResult::Preview(preview)
                                }
                                Ok(_) => PrepareResult::Unreachable,
                                Err(end) => end.into(),
                            };
                            RemovingReport::Prepared(PrepareEnd {
                                correlation,
                                result,
                            })
                        });
                    });
                } else {
                    report(
                        &shared.outlet,
                        RemovingReport::Prepared(PrepareEnd {
                            correlation,
                            result: PrepareResult::Unreachable,
                        }),
                    );
                }
            }
            DriverRequest::Confirm {
                correlation,
                registration,
                prepared,
            } => {
                self.decide(
                    shared,
                    correlation,
                    registration,
                    prepared,
                    HandleSlot::Preparation,
                );
            }
            DriverRequest::Retry {
                correlation,
                registration,
                retry,
            } => {
                self.decide(shared, correlation, registration, retry, HandleSlot::Retry);
            }
            DriverRequest::Gate { request, answer } => {
                if let Some(session) = self.session(request.correlation.sheet.account) {
                    session.gate(request, answer);
                }
            }
            DriverRequest::Abandon(correlation) => {
                if let Some(session) = self.session(correlation.sheet.account)
                    && let Some(call) = lock(&session.inner).calls.remove(&correlation)
                {
                    call.abandoned.cancel();
                }
            }
            DriverRequest::ClosePrompt(correlation) => {
                if let Some(session) = self.session(correlation.sheet.account) {
                    session.sign(correlation, Err(SignerError::Cancelled));
                }
            }
            DriverRequest::Discard(discard) => {
                if let Some(session) = self.session(discard.origin.sheet.account) {
                    lock(&session.inner).discard(discard);
                }
            }
        }
    }

    fn decide(
        &self,
        shared: &Arc<Shared>,
        correlation: Correlation,
        registration: RegistrationRevision,
        handle: DriverHandle,
        slot: HandleSlot,
    ) {
        if let Some(session) = self
            .session(correlation.sheet.account)
            .filter(|s| s.registration == registration)
        {
            if lock(&session.inner).calls.contains_key(&correlation) {
                return;
            }
            let material = lock(&session.inner).take(correlation, handle, slot);
            if let Some(material) = material {
                session.begin(shared, correlation, move |shared, session| async move {
                    let (result, retry) = match material {
                        Material::Prepared(prepared) => {
                            calls::confirm(&shared, &session, correlation, *prepared).await
                        }
                        Material::Retry(retry) => calls::retry(&shared, &session, retry).await,
                    };
                    session.finish(&shared.outlet, correlation, |state| {
                        let retry = retry
                            .filter(|_| !state.replaced)
                            .map(|retry| state.keep(correlation, Material::Retry(retry)));
                        RemovingReport::Decided(DecisionEnd {
                            correlation,
                            registration,
                            result,
                            retry,
                        })
                    });
                });
                return;
            }
        }
        let result = match slot {
            HandleSlot::Preparation => DecisionResult::CancelledOrLost,
            HandleSlot::Retry => DecisionResult::Unknown,
        };
        report(
            &shared.outlet,
            RemovingReport::Decided(DecisionEnd {
                correlation,
                registration,
                result,
                retry: None,
            }),
        );
    }
}

impl Lifetime {
    fn stop(&mut self) {
        self.epoch += 1;
        self.told = None;
        if let Some(session) = self.active.take() {
            let mut state = lock(&session.inner);
            session.ended.cancel();
            state.handles.clear();
            state.calls.clear();
        }
    }
}

impl SessionState {
    fn keep(&mut self, origin: Correlation, material: Material) -> DriverHandle {
        let handle = Self::next_handle();
        self.handles.insert(handle, (origin, material));
        handle
    }

    fn next_handle() -> DriverHandle {
        // The work loop can survive a replacement driver, so a new driver cannot start at one again.
        static LAST_HANDLE: AtomicU64 = AtomicU64::new(0);
        let last = LAST_HANDLE
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |last| {
                last.checked_add(1)
            })
            .expect("removal handle space exhausted");
        DriverHandle::new(last + 1)
    }

    fn take(
        &mut self,
        now: Correlation,
        handle: DriverHandle,
        slot: HandleSlot,
    ) -> Option<Material> {
        let (origin, material) = self.handles.get(&handle)?;
        if origin.sheet == now.sheet && material.slot() == slot {
            self.handles.remove(&handle).map(|(_, material)| material)
        } else {
            None
        }
    }

    fn discard(&mut self, discard: HandleDiscard) {
        if self
            .handles
            .get(&discard.handle)
            .is_some_and(|(origin, material)| {
                *origin == discard.origin && material.slot() == discard.slot
            })
        {
            self.handles.remove(&discard.handle);
        }
    }
}

impl Session {
    fn begin<F, Work>(self: Arc<Self>, shared: &Arc<Shared>, correlation: Correlation, work: F)
    where
        F: FnOnce(Arc<Shared>, Arc<Self>) -> Work + Send + 'static,
        Work: std::future::Future<Output = ()> + Send + 'static,
    {
        let abandoned = {
            let mut state = lock(&self.inner);
            let std::collections::hash_map::Entry::Vacant(slot) = state.calls.entry(correlation)
            else {
                return;
            };
            slot.insert(Call::default()).abandoned.clone()
        };
        let shared = shared.clone();
        shared.tasks.clone().spawn(async move {
            tokio::select! {
                biased;
                () = self.ended.cancelled() => {},
                () = abandoned.cancelled() => {},
                () = work(shared, self.clone()) => {},
            }
        });
    }

    fn finish(
        &self,
        outlet: &Outlet,
        correlation: Correlation,
        end: impl FnOnce(&mut SessionState) -> RemovingReport,
    ) {
        let mut state = lock(&self.inner);
        if state.calls.remove(&correlation).is_some() {
            report(outlet, end(&mut state));
        }
    }

    fn wait(
        &self,
        outlet: &Outlet,
        correlation: Correlation,
        waiting: Waiting,
        question: RemovingReport,
    ) -> Result<(), SignerError> {
        let mut state = lock(&self.inner);
        if state.replaced {
            return Err(SignerError::KeyLost);
        }
        let call = state
            .calls
            .get_mut(&correlation)
            .ok_or(SignerError::Cancelled)?;
        call.waiting = Some(waiting);
        report(outlet, question);
        Ok(())
    }

    fn gate(&self, request: GateRequest, answer: GateAnswer) {
        let mut state = lock(&self.inner);
        if let Some(call) = state.calls.get_mut(&request.correlation)
            && let Some(Waiting::Gate(_, give)) = call.waiting.take_if(
                |waiting| matches!(waiting, Waiting::Gate(expected, _) if *expected == request),
            )
        {
            let _ = give.send(answer);
        }
    }

    fn sign(&self, correlation: Correlation, answer: Signed) {
        let mut state = lock(&self.inner);
        if let Some(call) = state.calls.get_mut(&correlation)
            && let Some(Waiting::Signature(give)) = call
                .waiting
                .take_if(|waiting| matches!(waiting, Waiting::Signature(_)))
        {
            let _ = give.send(answer);
        }
    }
}

fn refreshes_the_registry(shared: &Arc<Shared>) {
    let shared = shared.clone();
    shared
        .tasks
        .clone()
        .spawn(async move { shared.refresh_removal_registry().await });
}

fn reads_offer(shared: &Arc<Shared>, session: Arc<Session>, read: DeviceRecordRead) {
    let shared = shared.clone();
    shared.tasks.clone().spawn(async move {
        let offer = tokio::select! {
            biased;
            () = session.ended.cancelled() => return,
            offer = calls::offer(&shared, &session.account) => offer,
        };
        if !session.ended.is_cancelled() {
            report(
                &shared.outlet,
                RemovingReport::Offered(read, offer.unwrap_or(DeviceRecordOffer::Unavailable)),
            );
        }
    });
}

fn report(outlet: &Outlet, end: RemovingReport) {
    outlet.tell(Report::Removing(end));
}
