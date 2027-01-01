//! The connection to the account's service: when it's open, what it brings, and how it ends.

use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use cortexkit_fed_client::control::{
    ControlClient, ControlCredential, ControlCredentials, ControlError, ControlHooks,
    ControlStatus, RegistryUpdate, RelayControlError, RelayGrantTicket, account_binding_for_pin,
};
use cortexkit_fed_client::device_name::{DeviceNameError, checked_device_name, update_device_name};
use cortexkit_fed_client::renewal::{CredentialStanding, TerminalReason};
use cortexkit_fed_client::{ClientStore as _, CredentialStore as _, OlderSide, StoreError};
use fed_core::identity::PublicKey;
use fed_core::rdv::SignedPayload;
use phone_core::{AccountEnd, AccountTrouble, Older, ProxyTrouble, Report};
use phone_devices::{Device, Event as DevicesEvent};
use phone_join::Event as JoinEvent;
use phone_store::LibraryStore;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::{Instant, sleep_until};
use tokio_util::sync::CancellationToken;

use crate::computer::{RelayRequests, Shared, lock};
use crate::confirming;
use crate::notices;
use crate::record::{AccountLine, Line};

/// What the task of the account has to do.
#[derive(Clone, Copy, Debug)]
pub(crate) enum AccountOrder {
    Open(bool),
    Check,
}

/// Opens and closes the connection. Each opening is one run of the library's client. It's always waited for, because a list
/// may be on its way into the store.
pub(crate) async fn run(
    shared: Arc<Shared>,
    requests: RelayRequests,
    orders: UnboundedReceiver<AccountOrder>,
) {
    tokio::select! {
        () = connections(shared.clone(), requests, orders) => {}
        () = sync_name(&shared) => {}
    }
}

async fn connections(
    shared: Arc<Shared>,
    mut requests: RelayRequests,
    mut orders: UnboundedReceiver<AccountOrder>,
) {
    let host = Host {
        shared: shared.clone(),
        closing: Mutex::default(),
        names: Mutex::default(),
    };
    let note = |line| shared.note(Line::Account(line));
    while let Some(order) = orders.recv().await {
        // Without a connection there's nothing to check and nothing to close.
        let AccountOrder::Open(true) = order else {
            continue;
        };
        let Some(keys) = shared.keys().await else {
            return;
        };
        note(AccountLine::Opened);
        shared.stands(|its| its.connection = Connection::Trying);
        let stop = CancellationToken::new();
        *lock(&host.closing) = stop.clone();
        let client = ControlClient::new(
            &shared.service,
            &*keys.pair,
            &*keys.pair,
            Arc::new(Credentials(shared.clone())),
            &host,
            &stop,
        );
        let mut refusals = keys.renewal.terminal_changes();
        let mut run = pin!(client.run(&keys.renewal, &mut requests, None));
        loop {
            tokio::select! {
                biased;
                order = orders.recv() => match order {
                    Some(AccountOrder::Open(true)) => {}
                    Some(AccountOrder::Check) => {
                        let (relay, shared) = (shared.relay.clone(), shared.clone());
                        shared.tasks.clone().spawn(async move {
                            let found = relay.check_now().await;
                            shared.note(Line::Account(AccountLine::Checked(found)));
                        });
                    }
                    Some(AccountOrder::Open(false)) | None => {
                        shared.stands(|its| its.connection = Connection::NotWanted);
                        stop.cancel();
                        run.await;
                        note(AccountLine::Closed);
                        break;
                    }
                },
                Ok(()) = refusals.changed() => {
                    // Not every one of them is an end. After the others the library goes on trying.
                    let reason = refusals.borrow_and_update().clone();
                    if let Some(reason) = &reason {
                        note(AccountLine::Refused(format!("{reason:?}")));
                    }
                    shared.stands(|its| {
                        its.refused = reason.as_ref().and_then(trouble_for);
                        its.takes_no_calls = reason == Some(TerminalReason::AppTooOld);
                    });
                }
                () = &mut run => {
                    // Nothing here has stopped it: the account is over, and that was reported. The order to close it may
                    // still come, and an order to open it begins anew.
                    note(AccountLine::GivenUp);
                    break;
                }
            }
        }
    }
}

/// Keep one request at a time: an older name must not arrive after a newer one.
async fn sync_name(shared: &Shared) {
    let mut refused = None;
    loop {
        shared.name_changed.notified().await;
        let wanted = lock(&shared.device_name).clone();
        if refused.as_ref() == Some(&wanted) {
            continue;
        }
        refused = None;
        if !shared.reaches_the_account() {
            continue;
        }
        let Ok(name) = checked_device_name(&wanted) else {
            refused = Some(wanted);
            continue;
        };
        let Some(Ok(Some((token, known, last_refused)))) =
            shared.with_store(LibraryStore::for_device_rename).await
        else {
            continue;
        };
        if last_refused.as_ref() == Some(&name) {
            refused = Some(wanted);
            continue;
        }
        if last_refused.is_some() {
            let _ = shared
                .with_store(LibraryStore::forget_refused_device_name)
                .await;
        }
        if known.as_ref() == Some(&name) {
            continue;
        }
        match update_device_name(&shared.service, token.as_str(), &name).await {
            Ok(()) => {
                let _ = shared
                    .with_store(move |store| store.keep_device_rename_answer(&token, &name, true))
                    .await;
            }
            Err(DeviceNameError::BadRequest) => {
                let _ = shared
                    .with_store(move |store| store.keep_device_rename_answer(&token, &name, false))
                    .await;
                refused = Some(wanted);
            }
            Err(_) => {
                // Until the next connection there is no reason to think another attempt would go any better.
            }
        }
    }
}

/// Computers can refuse the phone as often as they like, and the account is asked at most once in this time.
const BETWEEN_QUESTIONS: Duration = Duration::from_secs(60);

/// The question to the account whether it still has this phone.
#[derive(Default)]
pub(crate) struct AsksAccount {
    /// One is going to be asked, and it's for every refusal until then.
    is_due: bool,
    not_before: Option<Instant>,
}

/// A computer has refused the phone. Perhaps the phone was removed from the account, and the computer has heard it first. A computer can't
/// decide that, so the account is asked at once. Only its word ends anything here. If it still has the phone, or doesn't answer, nothing
/// happens.
///
/// It isn't a renewal of the token: the library doesn't ask for one again soon after the last, and the service refuses a second one within
/// the hour.
pub(crate) fn is_the_phone_in_it(shared: &Arc<Shared>) {
    let at = {
        let mut asks = lock(&shared.asks_account);
        if std::mem::replace(&mut asks.is_due, true) {
            return;
        }
        let now = Instant::now();
        let at = asks.not_before.map_or(now, |at| at.max(now));
        asks.not_before = Some(at + BETWEEN_QUESTIONS);
        at
    };
    let its = shared.clone();
    shared.tasks.spawn(async move {
        sleep_until(at).await;
        // A refusal from now on can be about something that this question is too early for.
        lock(&its.asks_account).is_due = false;
        let Some(keys) = its.keys().await else {
            return;
        };
        let end = match keys.renewal.standing().await {
            CredentialStanding::Removed(_) => AccountEnd::DeviceRemoved,
            CredentialStanding::AccountDeleted(_) => AccountEnd::AccountDeleted,
            CredentialStanding::Accepted => {
                return its.note(Line::Account(AccountLine::StillIn(true)));
            }
            // Refused for another reason, no answer, or something that a later version of the library brings.
            _ => return its.note(Line::Account(AccountLine::StillIn(false))),
        };
        its.account_over(end);
    });
}

/// Whether the account is over for good with this reason of the library.
pub(crate) fn end_for(reason: &TerminalReason) -> Option<AccountEnd> {
    match reason {
        TerminalReason::DeviceRemoved => Some(AccountEnd::DeviceRemoved),
        TerminalReason::AccountDeleted => Some(AccountEnd::AccountDeleted),
        _ => None,
    }
}

pub(crate) fn older_of(older: OlderSide) -> Older {
    match older {
        OlderSide::Us => Older::ThisApp,
        OlderSide::Them => Older::TheOther,
    }
}

/// What the person has to do about this reason, if it isn't an end and doesn't pass by itself either.
fn trouble_for(reason: &TerminalReason) -> Option<AccountTrouble> {
    match reason {
        TerminalReason::Revoked | TerminalReason::SignatureInvalid => {
            Some(AccountTrouble::SignInAgain)
        }
        TerminalReason::AccountNotActive => Some(AccountTrouble::NotActive),
        _ => None,
    }
}

/// How the phone stands with the service, and what the work loop has heard of it.
#[derive(Default)]
pub(crate) struct Standing(Mutex<Stands>);

#[derive(Default)]
struct Stands {
    /// The service gives no new token, for this reason. The old one can still be good for days.
    refused: Option<AccountTrouble>,
    connection: Connection,
    /// The connection was refused, because it and this app have no version in common.
    older: Option<Older>,
    /// The last attempts ended at the proxy of the network. The library says so only from the second one on, because a single one can
    /// happen when the network changes.
    proxy: Option<ProxyTrouble>,
    /// The last call that was answered had only one answer: this app is too old.
    takes_no_calls: bool,
    /// What the work loop has heard.
    told: Option<AccountTrouble>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Connection {
    /// Nobody has ordered one, so that there is none says nothing.
    #[default]
    NotWanted,
    /// The first attempt since the order is under way.
    Trying,
    Open,
    Down,
}

impl Stands {
    /// Takes in what the library says about the connection.
    fn hears(&mut self, status: ControlStatus) {
        match status {
            ControlStatus::Connected => {
                self.connection = Connection::Open;
                (self.older, self.proxy) = (None, None);
            }
            // When a connection is closed by order, the library reports that with one of the states for a lost one. That's no failure.
            _ if self.connection == Connection::NotWanted => {}
            // Nothing was tried yet, so nobody can say that anything is wrong. The phone has no network of which it could say whether that has
            // a proxy, and as soon as it has one, the library goes on by itself.
            ControlStatus::ProxyNotProvided => self.connection = Connection::Trying,
            status => {
                self.connection = Connection::Down;
                self.older = match status {
                    ControlStatus::NoCommonVersion(older) => Some(older_of(older)),
                    _ => None,
                };
                self.proxy = match status {
                    ControlStatus::ProxyFault(fault) => Some(crate::proxy::trouble_for(fault)),
                    _ => None,
                };
            }
        }
    }

    /// What the person has to know. `None` while nobody can say it yet.
    fn trouble(&self) -> Option<Option<AccountTrouble>> {
        // Nothing but an update helps then, whatever else there is, and whether or not the connection is there.
        if self.takes_no_calls || self.older == Some(Older::ThisApp) {
            return Some(Some(AccountTrouble::NoCommonVersion(Older::ThisApp)));
        }
        // Before whatever the service has refused: until somebody gets past the proxy, signing in again leads nowhere either.
        if let Some(proxy) = self.proxy {
            // With a new order the phone may be in another network. What was said stays until an attempt has ended.
            let is_down = self.connection == Connection::Down;
            return is_down.then_some(Some(AccountTrouble::Proxy(proxy)));
        }
        Some(match (self.connection, self.refused) {
            (Connection::Open, _) => None,
            // An old token can go on working for days, so only a connection that is down makes it a trouble.
            (Connection::Down, Some(trouble)) => Some(trouble),
            (Connection::NotWanted | Connection::Trying, Some(_)) => return None,
            (_, None) => self.older.map(AccountTrouble::NoCommonVersion),
        })
    }
}

impl Shared {
    /// Takes in how the phone stands, and tells what the person has to know of it, if that is new.
    fn stands(&self, change: impl FnOnce(&mut Stands)) {
        let mut stands = lock(&self.standing.0);
        change(&mut stands);
        if let Some(trouble) = stands.trouble()
            && stands.told != trouble
        {
            stands.told = trouble;
            self.outlet.tell(Report::AccountTrouble(trouble));
        }
    }

    /// Whether the connection to the service is open. So the phone has internet, and ways over the relay can be had.
    pub fn reaches_the_account(&self) -> bool {
        lock(&self.standing.0).connection == Connection::Open
    }

    /// The service has answered a call of its own, beside the connection. **Each answer counts, also a refusal:** one that isn't
    /// about the age of this app says that it still takes its calls.
    pub fn was_answered(&self, is_app_too_old: bool) {
        self.stands(|its| its.takes_no_calls = is_app_too_old);
    }
}

/// The answers to what the library asks during a run.
struct Host {
    shared: Arc<Shared>,
    /// Cancelled when the connection of this run is to be closed.
    closing: Mutex<CancellationToken>,
    /// The devices that the work loop was told last.
    names: Mutex<Option<Vec<Device>>>,
}

impl Host {
    /// Tells which devices the account has, if they're others than before or have other names.
    async fn tell_names(&self, binding: String, snapshot: Option<bool>) {
        let its = binding.clone();
        let read = self
            .shared
            .with_store(move |store| {
                let rows = store.listed_devices(&its)?;
                let account = store
                    .account_pin()
                    .ok()
                    .flatten()
                    .filter(|(account, pin)| account_binding_for_pin(account, pin) == its)
                    .map(|(account, _)| account);
                Ok::<_, phone_store::Error>((rows, account))
            })
            .await;
        crate::adding::Adding::offer_roster(
            &self.shared,
            &binding,
            snapshot,
            read.as_ref()
                .and_then(|read| read.as_ref().ok())
                .and_then(|(rows, account)| Some((account.clone()?, rows.as_slice()))),
        );
        // The names only help to say which device a new one replaces. Without them the page says it by its id.
        let Some(Ok((rows, _))) = read else {
            return;
        };
        let devices = rows.into_iter().map(|row| Device {
            x25519_hex: row.x25519_pubkey_hex,
            ed25519_hex: row.ed25519_pubkey_hex,
            name: row.name,
        });
        let devices: Vec<Device> = devices.collect();
        let mut told = lock(&self.names);
        if told.as_ref() != Some(&devices) {
            *told = Some(devices.clone());
            let event = DevicesEvent::Names(devices);
            self.shared.outlet.tell(Report::Devices(event));
        }
    }
}

#[async_trait]
impl ControlHooks for Host {
    /// A phone is never dialed, so it has no address to tell.
    type Candidates = ();

    fn status(&self, status: ControlStatus) {
        self.shared.note(Line::Account(AccountLine::Is(status)));
        match status {
            ControlStatus::AccountKeyMismatch => {
                self.shared.stands(|its| its.hears(status));
                self.shared.removals.end();
                self.shared
                    .outlet
                    .tell(Report::AccountEnded(AccountEnd::OtherKey));
            }
            ControlStatus::Connected => {
                self.shared.stands(|its| its.hears(status));
                self.shared.removals.reconnected();
                self.shared.name_changed.notify_one();
                let event = DevicesEvent::Connected;
                self.shared.outlet.tell(Report::Devices(event));
            }
            status => self.shared.stands(|its| its.hears(status)),
        }
    }

    async fn apply_registry(
        &self,
        account_binding: Option<&str>,
        _local_key: PublicKey,
        update: RegistryUpdate,
    ) -> Result<(), ControlError> {
        let binding = account_binding
            .ok_or_else(|| ControlError::Protocol("a list without an account".to_owned()))?
            .to_owned();
        let (store, its) = (self.shared.store.clone(), binding.clone());
        let applied =
            tokio::task::spawn_blocking(move || store.apply_verified_registry(&its, update));
        let full_list = match applied.await {
            // The library connects anew after an error and gets the whole list once more. So nothing is missed when the list was
            // written and only couldn't be read afterwards.
            Ok(applied) => applied.map_err(ControlError::Store)?,
            Err(error) => {
                if error.is_panic() {
                    // The library would only try again, for ever.
                    let why = "taking in the account's list has panicked";
                    self.shared.tasks.fail(why.to_owned());
                }
                return Err(ControlError::Worker(error));
            }
        };
        self.shared.note(Line::Account(AccountLine::List));
        let told = self.shared.members_changed().await;
        told.map_err(ControlError::Store)?;
        self.tell_names(binding.clone(), full_list).await;
        self.shared.has_a_list().await;
        if let Some(complete) = full_list {
            crate::adding::Adding::verified_roster(&self.shared, binding, complete).await;
        }
        self.shared
            .outlet
            .tell(Report::Joining(JoinEvent::ListThere));
        Ok(())
    }

    /// A computer that this phone wants to pair with may be the one that has to open the way over the relay. Every other grant that
    /// nobody has asked for is refused.
    async fn unsolicited_grant(&self, ticket: RelayGrantTicket) {
        confirming::takes_the_relay(&self.shared, ticket).await;
    }

    /// The library announces to the service that this phone stores the notices about new devices, removals and linked accounts.
    fn device_approval_notices(&self) -> bool {
        true
    }

    /// The same about the deletion of the account. Its notices come only with a word of their own.
    fn account_deletion_notices(&self) -> bool {
        true
    }

    fn can_add_computers_by_code(&self) -> bool {
        self.shared.adding.advertisement(None).is_some()
    }

    async fn notice(
        &self,
        _binding: Option<&str>,
        payload: SignedPayload,
    ) -> Result<bool, ControlError> {
        let closing = lock(&self.closing).clone();
        notices::take_in(&self.shared, &payload, &closing).await
    }

    async fn terminal(&self, _account: &str, reason: TerminalReason) -> bool {
        // An end makes the app forget the account with everything that waits to be sent. So a reason that isn't surely one
        // is only noted.
        match end_for(&reason) {
            Some(end) => self.shared.account_over(end),
            None => {
                let refused = AccountLine::Refused(format!("{reason:?}"));
                self.shared.note(Line::Account(refused));
            }
        }
        // Signing out is the work loop's matter. "Not handled" lets the library stop by itself.
        false
    }

    /// Only for a paired computer, or for one that is being paired just now.
    async fn before_relay_open(&self, peer: PublicKey) -> Result<(), RelayControlError> {
        let store = self.shared.store.clone();
        let is_new = lock(&self.shared.pairs_with).contains(&peer);
        let may = tokio::task::spawn_blocking(move || {
            Ok::<_, StoreError>((is_new || store.is_pinned(peer)?) && !store.is_tombstoned(peer)?)
        });
        match may.await {
            Ok(Ok(true)) => Ok(()),
            _ => Err(RelayControlError::AdmissionRefused),
        }
    }
}

/// The token of the account with the key that signs the account's lists.
struct Credentials(Arc<Shared>);

impl ControlCredentials for Credentials {
    fn credential(&self) -> Result<ControlCredential, ControlError> {
        let read = || -> Result<_, StoreError> {
            loop {
                let pin = self.0.store.account_pin()?;
                let Some((account, account_signing_key)) = pin else {
                    return Ok(None);
                };
                let device_token = self.0.store.renewal_token()?;
                // A sign-in can come in between. Then the token would stand beside the key of another account.
                if self.0.store.account_pin()? == Some((account, account_signing_key.clone())) {
                    return Ok(Some(ControlCredential {
                        device_token,
                        account_signing_key,
                    }));
                }
            }
        };
        match read() {
            Ok(Some(credential)) => Ok(credential),
            Ok(None) => Err(ControlError::NotEnrolled),
            Err(error) => Err(ControlError::LocalCredential(error.to_string())),
        }
    }

    fn enrollment_changes(&self) -> Option<tokio::sync::watch::Receiver<()>> {
        Some(self.0.enrollment_changed.subscribe())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortexkit_fed_client::control::Fault;

    fn tried() -> Stands {
        Stands {
            connection: Connection::Trying,
            ..Stands::default()
        }
    }

    /// Android tells the library only on a phone that it has to wait for a word about the proxy, so no test on a computer hears that from a real
    /// connection.
    #[test]
    fn a_connection_that_waits_for_a_word_about_the_proxy_is_no_trouble() {
        let mut stands = tried();
        stands.hears(ControlStatus::ProxyNotProvided);
        assert!(stands.connection == Connection::Trying);
        assert_eq!(stands.trouble(), Some(None));
        // What the service has refused before counts only when an attempt has failed.
        stands.refused = Some(AccountTrouble::SignInAgain);
        stands.hears(ControlStatus::ProxyNotProvided);
        assert_eq!(stands.trouble(), None);
        stands.hears(ControlStatus::Unreachable);
        assert_eq!(stands.trouble(), Some(Some(AccountTrouble::SignInAgain)));
        // One that nobody wants stays so.
        let mut stands = Stands::default();
        stands.hears(ControlStatus::ProxyNotProvided);
        assert!(stands.connection == Connection::NotWanted);
    }

    #[test]
    fn each_fault_of_a_proxy_has_its_word() {
        for (fault, trouble) in [
            (Fault::ProxyUnreachable, ProxyTrouble::NoAnswer),
            (Fault::ProxyRefused, ProxyTrouble::Refuses),
            (Fault::ProxyWantsSignIn, ProxyTrouble::WantsSignIn),
            (Fault::Other, ProxyTrouble::CannotBeUsed),
        ] {
            let mut stands = tried();
            stands.hears(ControlStatus::ProxyFault(fault));
            let expected = Some(Some(AccountTrouble::Proxy(trouble)));
            assert_eq!(stands.trouble(), expected, "{fault:?}");
        }
    }
}
