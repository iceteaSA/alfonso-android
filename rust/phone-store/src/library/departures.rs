//! The retained material for asking a computer to forget one exact, locally removed pairing.

use std::cell::Cell;

use fed_core::identity::PublicKey;
use phone_merge::Millis;
use rusqlite::{OptionalExtension as _, Transaction, params};

use super::account::Account;
use super::{ExactPairing, LibraryStore, PairingBinding, bindings, computers, proof_keys};
use crate::error::Error;
use crate::seal::OpenKey;
use crate::sort::ForSent;

const DEPARTURE_LIFETIME: Millis = 30 * 24 * 60 * 60 * 1_000;

/// What happened to the pairing that a person confirmed removing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplicitRemoval {
    /// The local pairing number. A departure was stored for it.
    DepartureStored(i64),
    /// The local pairing number. There was not enough evidence to store a departure.
    RemovedLocally(i64),
    /// No matching pairing in this file. Nothing changed.
    NoLongerCurrent,
}

impl LibraryStore {
    /// The latest deadline among ready departures of the current account. The caller can keep this until a write changes what is ready,
    /// and compare it with its current wall clock without reading the store again. Dormant departures never call for a job of their own.
    pub fn ready_departures_until(&self) -> Result<Option<Millis>, Error> {
        if self.is_of_a_demo {
            return Ok(None);
        }
        self.sent.with_key(|key| {
            self.sent.file.read(|connection| {
                let Some(account) = Account::read(connection, key)? else {
                    return Ok(None);
                };
                let until = connection.query_row(
                    "SELECT MAX(expires_at) FROM departures WHERE account = ?1 AND state = 'ready'",
                    [&account.account],
                    |row| row.get(0),
                )?;
                Ok(until)
            })
        })
    }

    /// Removes only the confirmed pairing. If authorized by its binding, proof key and account,
    /// retains what a separate leave attempt would need. No request is sent here.
    pub fn remove_explicitly(
        &self,
        pairing: &ExactPairing,
        words: &ForSent,
    ) -> Result<ExplicitRemoval, Error> {
        if self.sent.identity().name != pairing.file_name {
            return Ok(ExplicitRemoval::NoLongerCurrent);
        }
        let computer = pairing.computer.to_hex();
        let outcome = Cell::new(None);
        // Take the key lock before waiting for the writer, just as when replacing an account token.
        let result = self.sent.with_optional_key(|key| {
            self.sent.write_and_free_before_commit(|transaction| {
                outcome.set(None);
                let query =
                    "SELECT removed_by_computer FROM computers WHERE key = ?1 AND number = ?2";
                let removed: Option<bool> = transaction
                    .query_row(query, params![computer, pairing.number], |row| row.get(0))
                    .optional()?;
                let Some(removed) = removed else {
                    // Roll back the waiting writes as well; stale confirmation must not flush them.
                    outcome.set(Some(ExplicitRemoval::NoLongerCurrent));
                    return Err(Error::OldEdition);
                };
                let stored = !removed
                    && !self.is_of_a_demo
                    && self.store_departure(transaction, pairing, &computer, key)?;
                let freed = computers::unpair(transaction, pairing.computer, words)?;
                outcome.set(Some(if stored {
                    ExplicitRemoval::DepartureStored(pairing.number)
                } else {
                    ExplicitRemoval::RemovedLocally(pairing.number)
                }));
                Ok(freed)
            }, |transaction| {
                if matches!(outcome.get(), Some(ExplicitRemoval::DepartureStored(_))) {
                    // Copying addresses and checking the last reference to each removed file
                    // can take time. Start the lifetime in the final statement before commit.
                    let expires_at = self.now().saturating_add(DEPARTURE_LIFETIME);
                    if transaction.execute(
                        "UPDATE departures SET expires_at = ?3 WHERE computer = ?1 AND pairing = ?2",
                        params![computer, pairing.number, expires_at],
                    )? != 1 {
                        return Err(Error::Damaged);
                    }
                }
                Ok(())
            })
        });
        match result {
            Ok(()) => Ok(outcome.get().expect("removal wrote its result")),
            Err(Error::OldEdition) if outcome.get() == Some(ExplicitRemoval::NoLongerCurrent) => {
                Ok(ExplicitRemoval::NoLongerCurrent)
            }
            Err(error) => Err(error),
        }
    }

    fn store_departure(
        &self,
        transaction: &Transaction,
        pairing: &ExactPairing,
        computer: &str,
        key: Option<&OpenKey>,
    ) -> Result<bool, Error> {
        let PairingBinding::Bound(remote_id) =
            bindings::read_binding(transaction, pairing.computer, pairing.number)?
        else {
            return Ok(false);
        };
        let Some(proof_key) = proof_keys::available_number(transaction, computer)? else {
            return Ok(false);
        };
        let Some(key) = key else {
            return Ok(false);
        };
        // A missing or unreadable account seal prevents a remote departure. A failed database
        // query must instead roll back the removal with the rest of the transaction.
        let account = match Account::read(transaction, key) {
            Ok(Some(account)) => account,
            Ok(None) | Err(Error::SealBroken) => return Ok(false),
            Err(error) => return Err(error),
        };
        // The row holds the proof key during cleanup. Its deadline is set before this transaction commits.
        transaction.execute(
            "INSERT INTO departures
                 (computer, pairing, remote_id, machine_id, account, proof_key, expires_at, state, attempt)
             SELECT key, number, ?2, machine_id, ?3, ?4, 0, 'ready', 0 FROM computers WHERE key = ?1",
            params![computer, remote_id, account.account, proof_key],
        )?;
        transaction.execute(
            "INSERT INTO departure_addresses (computer, position, address)
             SELECT computer, row_number() OVER (ORDER BY number DESC) - 1, address
             FROM addresses WHERE computer = ?1 ORDER BY number DESC LIMIT ?2",
            params![computer, computers::ADDRESSES],
        )?;
        Ok(true)
    }
}

/// Forgets a departure that is no longer needed, without touching any newer key for the peer.
pub(super) fn retire(transaction: &Transaction, computer: PublicKey) -> Result<(), Error> {
    let computer = computer.to_hex();
    let key: Option<i64> = transaction
        .query_row(
            "DELETE FROM departures WHERE computer = ?1 RETURNING proof_key",
            [&computer],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(key) = key {
        transaction.execute(
            "DELETE FROM departure_addresses WHERE computer = ?1",
            [&computer],
        )?;
        transaction.execute(
            "UPDATE release_keys SET standing = 'to_delete'
             WHERE number = ?1 AND computer = ?2 AND standing <> 'to_delete'",
            params![key, computer],
        )?;
    }
    Ok(())
}
