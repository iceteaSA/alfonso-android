//! What the store says about the account and the paired computers, what is new in it, and who has to hear of that.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use cortexkit_fed_client::control::{RegistryStore as _, account_binding_for_pin};
use cortexkit_fed_client::remote_pairing::PairingReceipt;
use cortexkit_fed_client::{CredentialStore as _, StoreError};
use fed_core::identity::PublicKey;
use fed_core::pairing::display_safe;
use fed_core::rdv::{
    DirectAddresses, FED_SERVE_CAPABILITY, PrivateSubnet, RegistryRow, direct_addresses,
};
use phone_core::{AccountComputer, ComputerKey, Membership, PhoneAddress, Report};
use phone_devices::{RosterDevice, RosterIdentity, RosterPlatform};
use phone_join::{Event, Unfinished};
use phone_store::{LibraryStore, computer_key};
use tokio::sync::mpsc::UnboundedSender;

use crate::computer::{Shared, lock};
use crate::confirming::{account_binding, takes_phones};
use crate::links::LinkOrder;

/// The account and the computers at one moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Roster {
    /// What the work loop knows of it.
    pub membership: Membership,
    /// What the links need.
    pub computers: HashMap<ComputerKey, Whereabouts>,
}

/// Where a computer is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Whereabouts {
    pub pairing: i64,
    pub removed_by_computer: bool,
    /// The addresses that have answered at a pairing.
    learned: Vec<String>,
    /// What the account's list says about it.
    row: Option<RegistryRow>,
}

impl Roster {
    /// Reads it. This waits for the storage.
    pub fn read(store: &LibraryStore) -> Result<Self, StoreError> {
        let account = cortexkit_fed_client::CredentialStore::account_pin(store)?;
        let binding =
            (account.as_ref()).map(|(account, pin)| account_binding_for_pin(account, pin));
        let (membership, saved) =
            (store.members()).map_err(|error| StoreError::Backend(Box::new(error)))?;
        let mut computers = HashMap::new();
        for computer in saved {
            let row = match &binding {
                Some(binding) => store.registry_row(binding, computer.key)?,
                None => None,
            };
            let whereabouts = Whereabouts {
                pairing: computer.pairing,
                removed_by_computer: computer.removed_by_computer,
                learned: computer.addresses,
                row,
            };
            computers.insert(computer_key(computer.key), whereabouts);
        }
        Ok(Self {
            membership,
            computers,
        })
    }
}

/// The newest roster, and the way to the links of each computer for which there was an order.
pub(crate) struct Members {
    newest: Mutex<Roster>,
    links: Mutex<HashMap<ComputerKey, UnboundedSender<LinkOrder>>>,
    /// The networks that the phone is in.
    networks: Mutex<Vec<PrivateSubnet>>,
    /// Whoever has written something reads it again behind this. So a roster that was read earlier never takes the place of a
    /// later one.
    turn: tokio::sync::Mutex<()>,
}

impl Members {
    pub fn new(roster: Roster) -> Self {
        Self {
            newest: Mutex::new(roster),
            links: Mutex::default(),
            networks: Mutex::default(),
            turn: tokio::sync::Mutex::default(),
        }
    }

    /// There are links to this computer from now on.
    pub fn has_links(&self, computer: ComputerKey, links: UnboundedSender<LinkOrder>) {
        lock(&self.links).insert(computer, links);
    }

    /// The way to the task of its links, if there was ever an order for this computer.
    pub fn links_to(&self, computer: &ComputerKey) -> Option<UnboundedSender<LinkOrder>> {
        lock(&self.links).get(computer).cloned()
    }
}

impl Shared {
    /// Where the links look for this computer now, by the newest roster.
    pub fn addresses_of(&self, computer: &ComputerKey) -> DirectAddresses {
        self.addresses_in(&lock(&self.members.newest), computer)
    }

    /// The same by this roster. What counts, and in which order, is the library's rule.
    pub fn addresses_in(&self, roster: &Roster, computer: &ComputerKey) -> DirectAddresses {
        self.addresses_out_of(
            roster
                .computers
                .get(computer)
                .map(|its| (&*its.learned, its.row.as_ref())),
        )
    }

    /// The same for a computer of which only these addresses are known.
    pub fn addresses_learned(&self, learned: &[String]) -> DirectAddresses {
        self.addresses_out_of(Some((learned, None)))
    }

    fn addresses_out_of(
        &self,
        known: Option<(&[String], Option<&RegistryRow>)>,
    ) -> DirectAddresses {
        let networks = lock(&self.members.networks);
        let addresses = known.map_or_else(DirectAddresses::default, |(learned, row)| {
            direct_addresses(learned, row, &networks)
        });
        let more = (self.more_addresses)();
        if more.is_empty() {
            return addresses;
        }
        // Only on a computer, where the phone is a program beside the others.
        let all = addresses.iter().map(str::to_owned).chain(more);
        all.collect::<Vec<_>>().into()
    }

    /// Where a computer is that isn't paired yet: what the account's list says, by the library's rule for the networks that the phone is
    /// in.
    pub fn addresses_of_row(&self, row: &RegistryRow) -> Vec<String> {
        let networks = lock(&self.members.networks);
        let addresses = direct_addresses(&[], Some(row), &networks);
        let all = addresses.iter().map(str::to_owned);
        all.chain((self.more_addresses)()).collect()
    }

    /// What a paired computer is called.
    pub fn name_of(&self, computer: &ComputerKey) -> String {
        let newest = lock(&self.members.newest);
        let mut paired = newest.membership.computers.iter();
        let its = paired.find(|its| its.key == *computer);
        its.map_or_else(|| UNNAMED.to_owned(), |its| shown_name(&its.name))
    }

    /// The phone has these addresses in its networks now. Every link hears it.
    pub fn is_in(&self, addresses: &[PhoneAddress]) {
        let networks = addresses.iter().filter_map(|its| {
            // Without a prefix it would be a network with every address in the world.
            let prefix = Some(its.prefix).filter(|prefix| *prefix > 0)?;
            PrivateSubnet::new(its.address, prefix).ok()
        });
        *lock(&self.members.networks) = networks.collect();
        self.tells_the_links();
    }

    /// Each link finds out by itself whether it has to look for its computer elsewhere now.
    fn tells_the_links(&self) {
        for links in lock(&self.members.links).values() {
            let _ = links.send(LinkOrder::Whereabouts);
        }
    }

    /// This computer has begun a session. At the beginning of each one, a computer says in its hello by which id the others know its machine. A
    /// pairing by the code on its screen brings no such id, so the library saves the one from the first hello after it, before it gives out the
    /// session. A computer that had none may have one now, and the work loop has to hear of it.
    pub fn has_heard_a_hello(self: &Arc<Self>, computer: &ComputerKey) {
        let has_none = {
            let newest = lock(&self.members.newest);
            let mut paired = newest.membership.computers.iter();
            paired.any(|its| its.key == *computer && its.box_id.is_none())
        };
        if has_none {
            self.reads_the_members();
        }
    }

    /// Reads the roster again on a task of its own, see [`members_changed`](Self::members_changed).
    pub fn reads_the_members(self: &Arc<Self>) {
        let its = self.clone();
        self.tasks.spawn(async move {
            if its.members_changed().await.is_err() {
                its.tasks.fail("the store can't be read".to_owned());
            }
        });
    }

    /// Reads the roster again after something was written, and tells everybody what is new in it: the work loop, and the links
    /// that have to know other addresses. When it returns, all of them have been told.
    pub async fn members_changed(self: &Arc<Self>) -> Result<(), StoreError> {
        let _turn = self.members.turn.lock().await;
        let store = self.store.clone();
        let read = tokio::task::spawn_blocking(move || Roster::read(&store));
        let read = read.await;
        let new = read.map_err(|error| StoreError::Backend(Box::new(error)))??;
        let before = std::mem::replace(&mut *lock(&self.members.newest), new.clone());
        self.tells_the_links();
        // A new pairing with the same computer can retire the proof kept for its previous departure.
        let pairings_changed = new.membership.pairings != before.membership.pairings;
        if new.membership != before.membership {
            self.outlet.tell(Report::Membership(new.membership));
            // Before the first list of the account, nobody knows whom it has.
            if lock(&self.told_account).is_some() {
                self.tells_the_account(None).await;
            }
        }
        if pairings_changed {
            self.proofs.report_retirements().await;
        }
        Ok(())
    }

    /// A list of the account was taken in. From the first one on, the work loop knows which computers the account has.
    pub async fn has_a_list(self: &Arc<Self>) {
        {
            let _turn = self.members.turn.lock().await;
            self.removals.has_verified_list();
            self.tells_the_account(self.removals.registry_epoch()).await;
        }
        // The account may have removed a computer whose answer was still missing, and a name can be another one.
        self.tells_what_is_unanswered().await;
    }

    /// A removal session may start after the first list, but must never pick up rows from before a reconnect.
    pub async fn refresh_removal_registry(&self) {
        let _turn = self.members.turn.lock().await;
        if let Some(epoch) = self.removals.registry_epoch() {
            self.tells_the_account(Some(epoch)).await;
        }
    }

    /// Tells which computers of the account aren't paired, and the full roster when a verified reading is due.
    /// Whoever calls it has the turn.
    async fn tells_the_account(&self, registry_epoch: Option<u64>) {
        let read = self.with_store(move |store| {
            let (account, pin) = store.account_pin().ok()??;
            let binding = account_binding_for_pin(&account, &pin);
            let own = store.device_keys().ok()??.public().to_hex();
            let rows = store.listed_devices(&binding).ok()?;
            let registry = registry_epoch.map(|epoch| {
                let full = rows
                    .iter()
                    .filter(|row| row.x25519_pubkey_hex != own)
                    .filter_map(removal_row)
                    .collect();
                (epoch, account, full)
            });
            let mut computers: Vec<_> = (rows.iter())
                .filter(|row| takes_phones(row) && row.x25519_pubkey_hex != own)
                .filter_map(|row| {
                    let key = PublicKey::from_hex(&row.x25519_pubkey_hex).ok()?;
                    Some(AccountComputer {
                        key: computer_key(key),
                        name: shown_name(&row.name),
                        fingerprint: key.fingerprint(),
                        is_online: row.online,
                    })
                })
                .collect();
            computers.sort_by_cached_key(|its| (its.name.to_lowercase(), its.key.clone()));
            let name = rows
                .iter()
                .find(|row| row.x25519_pubkey_hex == own)
                .and_then(|row| {
                    let shown = display_safe(&row.name);
                    let name = shown.trim();
                    (!name.is_empty()).then(|| name.to_owned())
                });
            Some((computers, name, registry))
        });
        // What couldn't be read is told with the next list.
        let Some(Some((mut computers, own_name, registry))) = read.await else {
            return;
        };
        if let Some(name) = own_name {
            let mut told = lock(&self.told_own_name);
            if told.as_ref() != Some(&name) {
                *told = Some(name.clone());
                self.outlet.tell(Report::OwnName(name));
            }
        }
        {
            let newest = lock(&self.members.newest);
            computers.retain(|its| !newest.computers.contains_key(&its.key));
        }
        let mut told = lock(&self.told_account);
        if told.as_ref() != Some(&computers) {
            *told = Some(computers.clone());
            self.outlet.tell(Report::AccountComputers(computers));
        }
        if let Some((epoch, account, rows)) = registry {
            self.removals.registry(&self.outlet, epoch, account, rows);
        }
    }

    /// Tells which pairings have no answer, if that is new. **What can't be read isn't "none":** then nothing is told, and what was told
    /// before stays.
    pub async fn tells_what_is_unanswered(&self) {
        let read = self.with_store(|store| {
            let receipts = store.unanswered_pairings().ok()?;
            let binding = account_binding(store);
            let one = |receipt: PairingReceipt| {
                let key = receipt.start.target;
                let row = (binding.as_ref())
                    .and_then(|binding| store.registry_row(binding, key).ok().flatten());
                Unfinished {
                    computer: computer_key(key),
                    name: row.map_or_else(|| UNNAMED.to_owned(), |row| shown_name(&row.name)),
                }
            };
            Some(receipts.into_iter().map(one).collect::<Vec<_>>())
        });
        let Some(Some(unanswered)) = read.await else {
            return;
        };
        let mut told = lock(&self.told_unfinished);
        if *told != unanswered {
            told.clone_from(&unanswered);
            let event = Event::Unfinished(unanswered);
            self.outlet.tell(Report::Joining(event));
        }
    }
}

pub(crate) fn removal_row(row: &RegistryRow) -> Option<RosterDevice> {
    // Older rows can lack an enrollment. Without it there is no way to distinguish a replacement using the same keys.
    let identity = RosterIdentity::new(
        &row.x25519_pubkey_hex,
        &row.ed25519_pubkey_hex,
        &row.enrollment_id,
    )?;
    RosterDevice::new(
        identity,
        &row.name,
        RosterPlatform::from_registry(&row.platform),
        row.last_seen_ms.as_str(),
        row.capabilities
            .iter()
            .any(|capability| capability == FED_SERVE_CAPABILITY),
    )
}

/// What stands in the place of a name with nothing in it to read.
const UNNAMED: &str = "Unnamed computer";

/// A name from the account's list as a page shows it: without what nobody can see or what turns the text around it.
pub(crate) fn shown_name(name: &str) -> String {
    let shown = display_safe(name);
    match shown.trim() {
        "" => UNNAMED.to_owned(),
        shown => shown.to_owned(),
    }
}
