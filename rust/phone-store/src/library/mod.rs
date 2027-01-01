//! The client library's part of `sent.db`.
//!
//! The library that talks to the computers keeps nothing by itself. It asks for a store through six traits, and
//! [`LibraryStore`] has all of them, because they share transactions: a granted pairing saves the computer and deletes the
//! receipt in one step or not at all.
//!
//! What each function of a trait has to promise is written at the trait in `cortexkit-fed-client`. The comments here say
//! only what isn't there: how it's done, and where this store goes further.

mod account;
mod added_pairing;
mod adding;
mod alert_keys;
mod approvals;
mod bindings;
mod changes;
mod checklists;
mod computers;
mod departures;
#[cfg(feature = "fakes")]
mod fakes;
mod invented;
mod noticed;
mod pairing;
mod proof_keys;
mod registry;
mod reservations;
mod scoped_view;
mod seals;
mod signing_keys;
mod tidy;

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use cortexkit_fed_client::StoreError;
use phone_merge::Millis;

use crate::error::Error;
use crate::sent::Sent;
use account::UnsavedRenewal;

pub use added_pairing::{AddPin, WatchedAddition};
pub(crate) use adding::AddRunRow;
pub use adding::{AddRunOutcome, AddRunStart, AddWrite, CurrentAdd};
pub use approvals::{SeenNotice, TapKey};
pub use bindings::{ExactPairing, PairingBinding};
pub(crate) use computers::read_members;
pub use computers::{Membership, SavedComputer, computer_key, public_key};
pub use departures::ExplicitRemoval;
pub use noticed::{NoticedAdditions, SealedAddition};
pub use proof_keys::{ProofKey, Standing};
pub(crate) use reservations::LiveDepartures;
pub use reservations::{
    DepartureCleanup, DepartureOutcome, DepartureOwner, DepartureReservation, DepartureState,
    ListedDeparture,
};
pub use scoped_view::DepartureView;
pub use seals::Seals;
pub(crate) use signing_keys::KeyListRow;
pub use signing_keys::SigningKeyStore;

/// The time of day in Unix milliseconds. It can jump.
pub type Clock = Arc<dyn Fn() -> Millis + Send + Sync>;

/// What the client library keeps on this phone: the paired computers, what was sent and what became of it, and the
/// signed-in account. It lies in `sent.db` beside everything else in [`Sent`].
///
/// It implements `ClientStore`, `RegistryStore`, `RemotePairingStore`, `CredentialStore`, `EnrollmentStore` and
/// `PushSealProvider`.
///
/// **Make one for each open [`Sent`], and share that one.** It remembers a few things only in memory: a new token that
/// couldn't be saved, and which changes were settled a moment ago.
///
/// All functions wait for the storage, so the library calls them on threads that may wait, several at once. The secrets
/// need the key, see [`Sent::key_state`]. Until it's there, whatever needs them gives [`Error::Locked`] and never says that
/// there is nothing.
pub struct LibraryStore {
    sent: Arc<Sent>,
    clock: Clock,
    steady: Steady,
    unsaved_renewal: Mutex<Option<UnsavedRenewal>>,
    /// When this process has settled which change. See [`tidy`](LibraryStore::tidy).
    settled_here: Mutex<HashMap<i64, Instant>>,
    /// Whether invented computers may stand in it.
    is_of_a_demo: bool,
}

/// A clock that only runs forward.
type Steady = Arc<dyn Fn() -> Instant + Send + Sync>;

impl LibraryStore {
    /// The library's part of an open store.
    pub fn new(sent: Arc<Sent>, clock: Clock) -> Self {
        Self::with_steady_clock(sent, clock, Arc::new(Instant::now))
    }

    /// The library's part of the store of a demo. It's the only one that takes invented computers, see
    /// [`belongs_to_an_invented_account`](Self::belongs_to_an_invented_account).
    pub fn of_a_demo(sent: Arc<Sent>, clock: Clock) -> Self {
        Self {
            is_of_a_demo: true,
            ..Self::new(sent, clock)
        }
    }

    /// Like [`new`](Self::new), for tests that let an hour pass.
    #[doc(hidden)]
    pub fn with_steady_clock(sent: Arc<Sent>, clock: Clock, steady: Steady) -> Self {
        Self {
            sent,
            clock,
            steady,
            unsaved_renewal: Mutex::default(),
            settled_here: Mutex::default(),
            is_of_a_demo: false,
        }
    }

    fn now(&self) -> Millis {
        (self.clock)()
    }
}

/// Without anything from the file.
impl fmt::Debug for LibraryStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LibraryStore").finish_non_exhaustive()
    }
}

/// An error as the library wants it. The original is inside, so the core can still ask which one it is.
fn failed(error: Error) -> StoreError {
    StoreError::Backend(Box::new(error))
}

/// A refusal that has nothing to do with the file.
fn refused(why: &'static str) -> StoreError {
    StoreError::Backend(why.into())
}

const REMOVED: &str = "the account has removed this computer";
