//! The remote id of a live local pairing, learned from authenticated replies.

use fed_core::identity::PublicKey;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

use super::LibraryStore;
use crate::Error;

/// A pairing number identifies one generation only within the file that issued it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactPairing {
    /// The full [`Sent::identity`](crate::Sent::identity) name, not a path or a key-name prefix.
    pub file_name: String,
    /// The transport key of the paired computer.
    pub computer: PublicKey,
    /// The local pairing number, never the id reported by the computer.
    pub number: i64,
}

/// What the store knows about the remote id of an exact pairing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PairingBinding {
    /// The file, computer or number no longer identifies a live pairing.
    NotCurrent,
    /// Nothing has been recorded for this live pairing.
    Missing,
    /// The first remote id, with its original bytes.
    Bound(String),
    /// There is a conflict, or the stored value is not a valid id.
    Unusable,
}

impl LibraryStore {
    /// Returns only evidence for a current pairing of this file.
    pub fn pairing_binding(&self, pairing: &ExactPairing) -> Result<PairingBinding, Error> {
        if self.sent.identity().name != pairing.file_name {
            return Ok(PairingBinding::NotCurrent);
        }
        self.sent
            .file
            .read(|connection| read_binding(connection, pairing.computer, pairing.number))
    }

    /// Records authenticated evidence without ever replacing the first id. Neither stale evidence nor an invalid id
    /// changes the file.
    pub fn remember_pairing_binding(
        &self,
        pairing: &ExactPairing,
        remote_id: &str,
    ) -> Result<(), Error> {
        // Demo accounts also have local pairing numbers, but no authenticated remote pairing.
        if self.is_of_a_demo
            || !valid_id(remote_id)
            || self.sent.identity().name != pairing.file_name
        {
            return Ok(());
        }
        // A no-op here should not flush unrelated pending writes.
        self.sent.write_isolated(|transaction| {
            match read_binding(transaction, pairing.computer, pairing.number)? {
                PairingBinding::Missing => {
                    transaction.execute(
                        "INSERT INTO pairing_bindings (pairing, remote_id) VALUES (?1, ?2)",
                        params![pairing.number, remote_id],
                    )?;
                }
                PairingBinding::Bound(original) if original != remote_id => {
                    transaction.execute(
                        "UPDATE pairing_bindings SET conflicted = 1 WHERE pairing = ?1",
                        [pairing.number],
                    )?;
                }
                PairingBinding::NotCurrent
                | PairingBinding::Bound(_)
                | PairingBinding::Unusable => (),
            }
            Ok(())
        })
    }
}

pub(super) fn valid_id(id: &str) -> bool {
    (1..=128).contains(&id.len()) && id.bytes().all(|byte| (b' '..=b'~').contains(&byte))
}

/// Keep the pairing check and the binding read in the same snapshot, even outside a write transaction.
pub(super) fn read_binding(
    connection: &Connection,
    computer: PublicKey,
    pairing: i64,
) -> Result<PairingBinding, Error> {
    let query = "SELECT b.pairing, b.remote_id, b.conflicted FROM computers AS c
                 LEFT JOIN pairing_bindings AS b ON b.pairing = c.number
                 WHERE c.key = ?1 AND c.number = ?2 AND c.removed_by_computer = 0";
    let binding = connection
        .query_row(query, params![computer.to_hex(), pairing], |row| {
            if matches!(row.get_ref(0)?, ValueRef::Null) {
                return Ok(PairingBinding::Missing);
            }
            if matches!(row.get_ref(2)?, ValueRef::Integer(0))
                && let ValueRef::Text(bytes) = row.get_ref(1)?
                && let Ok(id) = std::str::from_utf8(bytes)
                && valid_id(id)
            {
                return Ok(PairingBinding::Bound(id.to_owned()));
            }
            Ok(PairingBinding::Unusable)
        })
        .optional()?;
    Ok(binding.unwrap_or(PairingBinding::NotCurrent))
}

/// The binding belongs to the old pairing, not to the peer's next one.
pub(super) fn forget(transaction: &Transaction, computer: &str) -> Result<(), Error> {
    for table in ["added_pairings", "add_readiness"] {
        transaction.execute(
            &format!(
                "DELETE FROM {table} WHERE pairing = (SELECT number FROM computers WHERE key = ?1)"
            ),
            [computer],
        )?;
    }
    transaction.execute(
        "DELETE FROM pairing_bindings WHERE pairing = (SELECT number FROM computers WHERE key = ?1)",
        [computer],
    )?;
    Ok(())
}
