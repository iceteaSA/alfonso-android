//! Durable attempt numbers and live ownership of leave attempts.

use std::collections::HashSet;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use fed_core::identity::PublicKey;
use phone_merge::Millis;
use rusqlite::types::ValueRef;
use rusqlite::{OptionalExtension as _, params};

use super::account::Account;
use super::{ExactPairing, LibraryStore, bindings, computers, departures, registry};
use crate::Error;
use crate::sent::lock;

const PAGE_SIZE: i64 = 32;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DepartureAttempt {
    pub(super) computer: PublicKey,
    pub(super) pairing: i64,
    pub(super) number: i64,
}

/// Take the file name before the key lock, then take this lock before entering a database transaction.
/// Keep it through commit and publication of live ownership so cleanup cannot see an in-flight row without its owner.
/// Never acquire it from inside a write transaction or hold it across an await.
pub(crate) type LiveDepartures = Mutex<HashSet<DepartureAttempt>>;

/// A committed attempt at one exact departure. Dropping it ends live ownership, not the durable attempt.
#[must_use = "dropping a reservation leaves the durable attempt in flight"]
pub struct DepartureReservation {
    pairing: ExactPairing,
    account: String,
    remote_id: String,
    attempt: DepartureAttempt,
    before: &'static str,
    failed_outcome: OnceLock<DepartureOutcome>,
    // The open instance matters as well as the attempt tuple: reopening does not restore ownership.
    live: Weak<LiveDepartures>,
}

impl DepartureReservation {
    /// The exact pairing that was removed.
    pub fn pairing(&self) -> &ExactPairing {
        &self.pairing
    }

    /// The signed-in account that owned the departure when it was reserved.
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The original remote pairing id, with its stored bytes unchanged.
    pub fn remote_id(&self) -> &str {
        &self.remote_id
    }

    /// A number that is never reused for this departure.
    pub fn attempt(&self) -> i64 {
        self.attempt.number
    }

    /// Identifies the attempt only in its original open file. Check live ownership under the lock before using it.
    pub(super) fn attempt_in(&self, store: &LibraryStore) -> Option<DepartureAttempt> {
        (self
            .live
            .ptr_eq(&Arc::downgrade(&store.sent.live_departures))
            && self.pairing.file_name == store.sent.identity().name)
            .then_some(self.attempt)
    }

    /// Ends live ownership without clearing the durable in-flight mark. Wait for the scoped leave task to finish
    /// before releasing, so cleanup cannot retire a proof key it still uses.
    pub fn release(self) {
        drop(self);
    }
}

impl Drop for DepartureReservation {
    fn drop(&mut self) {
        if let Some(live) = self.live.upgrade() {
            lock(&live).remove(&self.attempt);
        }
    }
}

impl fmt::Debug for DepartureReservation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DepartureReservation")
            .finish_non_exhaustive()
    }
}

/// The right to send departures from one open store. There is one at a time, and dropping it gives the right back.
///
/// A reservation protects one departure. This protects the order around all of them: a second driver over the same store
/// would close other links and let other pairings wait than the first one, which may still be ending an attempt. Hold it
/// until every attempt has been joined.
#[derive(Debug)]
#[must_use = "dropping it lets somebody else send departures"]
pub struct DepartureOwner(Arc<AtomicBool>);

impl Drop for DepartureOwner {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// What the driver knows after joining one leave attempt. Map unrecognized outcomes to [`Self::Unknown`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureOutcome {
    /// The computer recorded the departure.
    Confirmed,
    /// The computer no longer recognizes the original pairing generation.
    PairingChanged,
    /// The computer authenticated its own removal of the pairing.
    RemovedByComputer,
    /// This attempt was proven not dispatched. A general busy or not-ready status is not enough.
    NotDispatched,
    /// This session did not offer departure. It can be checked again on a later occasion.
    Unsupported,
    /// The driver cannot prove what happened. Do not retry.
    Unknown,
}

/// Delivery state as observed by the current open store, independent of expiry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureState {
    /// Can be reserved by the ordinary call before expiry.
    Ready,
    /// This open store still has a live reservation for the attempt.
    InFlight,
    /// Can be tried on an occasion that would happen anyway, but does not call for a background job of its own.
    Dormant,
    /// There is no live owner and the store cannot offer another attempt.
    Unknown,
}

/// A departure for the current account. A listing does not grant trust or reserve an attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedDeparture {
    /// Identifies the removed pairing, not a current pairing for this peer.
    pub pairing: ExactPairing,
    /// The current delivery state. Expiry does not change it.
    pub state: DepartureState,
    /// Unix milliseconds. The row is expired when the store's time reaches this instant.
    pub expires_at: Millis,
}

/// Local expiry cleanup never says whether the computer received a departure request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureCleanup {
    /// Deleted the expired departure and retired its retained proof key.
    Removed,
    /// The expired departure still has a live reservation. Join and release before cleaning it up.
    Held,
    /// No matching expired departure in this file. Nothing changed.
    NotDue,
}

impl LibraryStore {
    /// Takes the right to send departures from this open store, or `None` while somebody else has it.
    pub fn own_departures(&self) -> Option<DepartureOwner> {
        let owned = &self.sent.departures_owned;
        let is_mine = !owned.swap(true, Ordering::AcqRel);
        is_mine.then(|| DepartureOwner(owned.clone()))
    }

    /// Durably reserves a ready departure for this exact pairing. No request is sent here.
    pub fn reserve_departure(
        &self,
        pairing: &ExactPairing,
    ) -> Result<Option<DepartureReservation>, Error> {
        self.reserve_from(pairing, "ready")
    }

    /// Durably reserves a dormant departure in a round that would happen even without it.
    pub fn reserve_dormant_departure(
        &self,
        pairing: &ExactPairing,
    ) -> Result<Option<DepartureReservation>, Error> {
        self.reserve_from(pairing, "dormant")
    }

    fn reserve_from(
        &self,
        pairing: &ExactPairing,
        state: &'static str,
    ) -> Result<Option<DepartureReservation>, Error> {
        if self.is_of_a_demo || self.sent.identity().name != pairing.file_name {
            return Ok(None);
        }
        let computer = pairing.computer.to_hex();
        self.sent.with_optional_key(|key| {
            let Some(key) = key else { return Ok(None) };
            let mut live = lock(&self.sent.live_departures);
            // A refusal must not flush unrelated pending writes.
            let reserved = self.sent.write_isolated(|transaction| {
                let account = match Account::read(transaction, key) {
                    Ok(Some(account)) => account,
                    Ok(None) | Err(Error::SealBroken) => return Ok(None),
                    Err(error) => return Err(error),
                };
                let query = "SELECT remote_id, attempt FROM departures AS d
                             WHERE computer = ?1 AND pairing = ?2 AND account = ?3 AND state = ?4
                               AND expires_at > ?5
                               AND NOT EXISTS (SELECT 1 FROM pairings WHERE computer = d.computer)
                               AND NOT EXISTS (SELECT 1 FROM computers WHERE key = d.computer)
                               AND NOT EXISTS (SELECT 1 FROM pairing_bindings WHERE pairing = d.pairing
                                               AND conflicted <> 0)
                               AND EXISTS (SELECT 1 FROM release_keys WHERE computer = d.computer
                                           AND number = d.proof_key AND standing IN ('kept', 'offered'))";
                let found = transaction
                    .query_row(
                        query,
                        params![computer, pairing.number, account.account, state, self.now()],
                        |row| {
                            let id = match row.get_ref(0)? {
                                ValueRef::Text(bytes) => std::str::from_utf8(bytes)
                                    .ok()
                                    .filter(|id| bindings::valid_id(id))
                                    .map(str::to_owned),
                                _ => None,
                            };
                            Ok((id, row.get::<_, i64>(1)?))
                        },
                    )
                    .optional()?;
                let Some((Some(remote_id), number)) = found else {
                    return Ok(None);
                };
                let previous = DepartureAttempt {
                    computer: pairing.computer,
                    pairing: pairing.number,
                    number,
                };
                if live.contains(&previous) || registry::is_removed(transaction, pairing.computer)? {
                    return Ok(None);
                }
                let Some(next) = number.checked_add(1) else {
                    return Ok(None);
                };
                let changed = transaction.execute(
                    "UPDATE departures SET state = 'in_flight', attempt = ?2 WHERE computer = ?1",
                    params![computer, next],
                )?;
                Ok((changed == 1).then(|| (remote_id, account.account.clone(), next)))
            })?;
            Ok(reserved.map(|(remote_id, account, number)| {
                let attempt = DepartureAttempt {
                    computer: pairing.computer,
                    pairing: pairing.number,
                    number,
                };
                live.insert(attempt);
                DepartureReservation {
                    pairing: pairing.clone(),
                    account,
                    remote_id,
                    attempt,
                    before: state,
                    failed_outcome: OnceLock::new(),
                    live: Arc::downgrade(&self.sent.live_departures),
                }
            }))
        })
    }

    /// Applies an outcome to its exact live reservation after the leave task has joined.
    /// `true` means the transition committed and the reservation was consumed. `false` means nothing changed.
    /// After a storage error, only the same outcome can be retried with this reservation.
    pub fn settle_departure(
        &self,
        reservation: &DepartureReservation,
        outcome: DepartureOutcome,
    ) -> Result<bool, Error> {
        if self.is_of_a_demo {
            return Ok(false);
        }
        let Some(attempt) = reservation.attempt_in(self) else {
            return Ok(false);
        };
        let computer = attempt.computer.to_hex();
        self.sent.with_optional_key(|key| {
            let Some(key) = key else { return Ok(false) };
            // Serialize outcome selection, commit and consumption with reserve and release.
            let mut live = lock(&self.sent.live_departures);
            if !live.contains(&attempt)
                || reservation
                    .failed_outcome
                    .get()
                    .is_some_and(|&old| old != outcome)
            {
                return Ok(false);
            }
            let result = self.sent.write_isolated(|transaction| {
                match Account::read(transaction, key) {
                    Ok(Some(account)) if account.account == reservation.account => {}
                    Ok(_) | Err(Error::SealBroken) => return Ok(false),
                    Err(error) => return Err(error),
                }
                let query = "SELECT EXISTS (SELECT 1 FROM departures
                                 WHERE computer = ?1 AND pairing = ?2 AND account = ?3
                                   AND attempt = ?4 AND state = 'in_flight')";
                let matches: bool = transaction.query_row(
                    query,
                    params![
                        computer,
                        attempt.pairing,
                        reservation.account,
                        attempt.number
                    ],
                    |row| row.get(0),
                )?;
                if !matches {
                    return Ok(false);
                }
                let state = match outcome {
                    DepartureOutcome::Confirmed
                    | DepartureOutcome::PairingChanged
                    | DepartureOutcome::RemovedByComputer => {
                        departures::retire(transaction, attempt.computer)?;
                        return Ok(true);
                    }
                    // A probe that didn't send anything hasn't shown that a dormant computer is now supported.
                    DepartureOutcome::NotDispatched => reservation.before,
                    DepartureOutcome::Unsupported => "dormant",
                    DepartureOutcome::Unknown => "unknown",
                };
                let changed = transaction.execute(
                    "UPDATE departures SET state = ?2 WHERE computer = ?1",
                    params![computer, state],
                )?;
                Ok(changed == 1)
            });
            match result {
                Ok(true) => {
                    live.remove(&attempt);
                }
                Err(_) => {
                    // A failed commit leaves the attempt live, but must not let a different outcome replace it.
                    reservation.failed_outcome.get_or_init(|| outcome);
                }
                Ok(false) => {}
            }
            result
        })
    }

    /// Lists one bounded page for the current account in peer-key order, including expired rows.
    /// Continue with the last peer key returned, even if its row was deleted. An empty page ends the listing.
    pub fn list_departures(&self, after: Option<PublicKey>) -> Result<Vec<ListedDeparture>, Error> {
        if self.is_of_a_demo {
            return Ok(Vec::new());
        }
        let file_name = self.sent.identity().name;
        let after = after.map_or_else(String::new, |key| key.to_hex());
        self.sent.with_key(|key| {
            let live = lock(&self.sent.live_departures);
            self.sent.file.read(|connection| {
                let Some(account) = Account::read(connection, key)? else {
                    return Ok(Vec::new());
                };
                let mut statement = connection.prepare(
                    "SELECT computer, pairing, expires_at, state, attempt FROM departures
                     WHERE computer > ?1 AND account = ?2 ORDER BY computer LIMIT ?3",
                )?;
                let mut rows = statement.query(params![after, account.account, PAGE_SIZE])?;
                let mut page = Vec::new();
                while let Some(row) = rows.next()? {
                    let key: String = row.get(0)?;
                    let computer = computers::saved_key(&key)?;
                    let pairing = row.get(1)?;
                    let attempt = DepartureAttempt {
                        computer,
                        pairing,
                        number: row.get(4)?,
                    };
                    let state = match row.get_ref(3)? {
                        ValueRef::Text(b"ready") => DepartureState::Ready,
                        ValueRef::Text(b"dormant") => DepartureState::Dormant,
                        ValueRef::Text(b"in_flight") if live.contains(&attempt) => {
                            DepartureState::InFlight
                        }
                        _ => DepartureState::Unknown,
                    };
                    page.push(ListedDeparture {
                        pairing: ExactPairing {
                            file_name: file_name.clone(),
                            computer,
                            number: pairing,
                        },
                        state,
                        expires_at: row.get(2)?,
                    });
                }
                Ok(page)
            })
        })
    }

    /// Lists one bounded page of expired departures in peer-key order, across all accounts and states.
    /// Continue with the last peer key returned, even if its row was deleted. An empty page ends the listing.
    pub fn list_expired_departures(
        &self,
        after: Option<PublicKey>,
    ) -> Result<Vec<ExactPairing>, Error> {
        if self.is_of_a_demo {
            return Ok(Vec::new());
        }
        let file_name = self.sent.identity().name;
        let after = after.map_or_else(String::new, |key| key.to_hex());
        self.sent.file.read(|connection| {
            let mut statement = connection.prepare(
                "SELECT computer, pairing FROM departures
                 WHERE computer > ?1 AND expires_at <= ?2 ORDER BY computer LIMIT ?3",
            )?;
            let mut rows = statement.query(params![after, self.now(), PAGE_SIZE])?;
            let mut page = Vec::new();
            while let Some(row) = rows.next()? {
                let key: String = row.get(0)?;
                page.push(ExactPairing {
                    file_name: file_name.clone(),
                    computer: computers::saved_key(&key)?,
                    number: row.get(1)?,
                });
            }
            Ok(page)
        })
    }

    /// Rechecks the exact pairing and its expiry, then removes only expired material without a live owner.
    pub fn cleanup_expired_departure(
        &self,
        pairing: &ExactPairing,
    ) -> Result<DepartureCleanup, Error> {
        if self.is_of_a_demo {
            return Ok(DepartureCleanup::NotDue);
        }
        let file_name = self.sent.identity().name;
        let live = lock(&self.sent.live_departures);
        self.sent.write_isolated(|transaction| {
            if pairing.file_name != file_name {
                return Ok(DepartureCleanup::NotDue);
            }
            let number: Option<i64> = transaction
                .query_row(
                    "SELECT attempt FROM departures
                     WHERE computer = ?1 AND pairing = ?2 AND expires_at <= ?3",
                    params![pairing.computer.to_hex(), pairing.number, self.now()],
                    |row| row.get(0),
                )
                .optional()?;
            let Some(number) = number else {
                return Ok(DepartureCleanup::NotDue);
            };
            // An account change can end trust and change the state before the attempt releases its key.
            if live.contains(&DepartureAttempt {
                computer: pairing.computer,
                pairing: pairing.number,
                number,
            }) {
                return Ok(DepartureCleanup::Held);
            }
            departures::retire(transaction, pairing.computer)?;
            Ok(DepartureCleanup::Removed)
        })
    }
}
