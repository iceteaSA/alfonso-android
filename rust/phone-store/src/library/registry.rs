//! The account's list of devices, and which computers the account has removed.

use std::collections::HashMap;

use cortexkit_fed_client::StoreError;
use cortexkit_fed_client::control::{RegistryStore, RegistryUpdate, RegistryUpdateView};
use fed_core::identity::PublicKey;
use fed_core::pairing::display_safe;
use fed_core::rdv::{DecimalString, LocalTombstoneRecord, RegistryChange, RegistryRow};
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

use super::{LibraryStore, computers, failed};
use crate::error::Error;

impl RegistryStore for LibraryStore {
    fn apply_registry(
        &self,
        account_binding: &str,
        _local_key: PublicKey,
        update: RegistryUpdate,
    ) -> Result<(), StoreError> {
        self.apply_verified_registry(account_binding, update)
            .map(|_| ())
    }

    fn registry_row(
        &self,
        account_binding: &str,
        peer: PublicKey,
    ) -> Result<Option<RegistryRow>, StoreError> {
        let row = self.sent.file.read(|connection| {
            // A removal deletes the row, and no old one gets in afterwards. This looks again, because a row is what opens
            // the way to a new pairing.
            let query = format!(
                "SELECT content, {IS_REMOVED} FROM registry WHERE computer = ?1 AND account = ?2"
            );
            let row: Option<(String, bool)> = connection
                .query_row(&query, [&peer.to_hex(), account_binding], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })
                .optional()?;
            match row {
                Some((content, false)) => Ok(Some(read(&content)?)),
                _ => Ok(None),
            }
        });
        row.map_err(failed)
    }
}

impl LibraryStore {
    /// Applies a verified update. Says whether a snapshot was complete, or `None` for an increment.
    /// Only a complete snapshot can establish that a device is absent.
    pub fn apply_verified_registry(
        &self,
        account_binding: &str,
        update: RegistryUpdate,
    ) -> Result<Option<bool>, StoreError> {
        // A signed removal has the same storage effect whether or not it names its requester.
        let view = update.into_view();
        self.apply_unverified(account_binding, &view)
            .map_err(failed)?;
        Ok(match view {
            RegistryUpdateView::Snapshot { retained, .. } => Some(retained.is_empty()),
            _ => None,
        })
    }

    /// Every device in the account's list, this phone included, in the order of their keys.
    pub fn listed_devices(&self, account_binding: &str) -> Result<Vec<RegistryRow>, Error> {
        self.sent.file.read(|connection| {
            let mut rows: Vec<_> = kept_rows(connection, account_binding)?
                .into_iter()
                .collect();
            rows.sort();
            rows.iter().map(|(_, content)| read(content)).collect()
        })
    }

    /// Does the work of `apply_registry`. It stands alone for tests, because only the library can make a
    /// [`RegistryUpdate`], and does so after it has checked the account's signature.
    #[doc(hidden)]
    pub fn apply_unverified(
        &self,
        account: &str,
        update: &RegistryUpdateView,
    ) -> Result<(), Error> {
        self.sent.write(|transaction| match update {
            RegistryUpdateView::Snapshot { rows, retained, .. } => {
                let mut gone = kept_rows(transaction, account)?;
                for row in rows {
                    let computer = key_of(&row.x25519_pubkey_hex)?;
                    let before = gone.remove(&computer.to_hex());
                    take_row(transaction, account, computer, row, before.as_deref())?;
                }
                for computer in retained {
                    gone.remove(&computer.to_hex());
                }
                for computer in gone.keys() {
                    delete_row(transaction, account, computer)?;
                }
                Ok(())
            }
            RegistryUpdateView::Delta {
                change: RegistryChange::Removed,
                row,
                ..
            } => {
                let computer = key_of(&row.x25519_pubkey_hex)?;
                delete_row(transaction, account, &computer.to_hex())
            }
            RegistryUpdateView::Delta { row, .. } => {
                let computer = key_of(&row.x25519_pubkey_hex)?;
                let query = "SELECT content FROM registry WHERE account = ?1 AND computer = ?2";
                let before: Option<String> = transaction
                    .query_row(query, [account, &computer.to_hex()], |row| row.get(0))
                    .optional()?;
                take_row(transaction, account, computer, row, before.as_deref())
            }
            RegistryUpdateView::Tombstone(record) => take_tombstone(transaction, account, record),
        })
    }
}

/// Whether an account has removed the computer `?1` and it hasn't joined that account again since. A tombstone without a lineage
/// is final.
///
/// It holds also when the phone belongs to another account by now, until that one names the computer: see
/// [`forget_other_accounts`].
const IS_REMOVED: &str = "EXISTS (
    SELECT 1 FROM tombstones LEFT JOIN joined_again USING (computer, account)
    WHERE computer = ?1 AND (tombstones.lineage IS NULL OR joined_again.lineage IS NULL
                             OR joined_again.lineage <= tombstones.lineage))";

pub(super) fn is_removed(connection: &Connection, computer: PublicKey) -> Result<bool, Error> {
    let query = format!("SELECT {IS_REMOVED}");
    Ok(connection.query_row(&query, [computer.to_hex()], |row| row.get(0))?)
}

/// The name in the newest row of a computer, safe to show.
pub(super) fn newest_name(
    connection: &Connection,
    computer: PublicKey,
) -> Result<Option<String>, Error> {
    let query = "SELECT content FROM registry WHERE computer = ?1 ORDER BY rowid DESC LIMIT 1";
    let content: Option<String> = connection
        .query_row(query, [computer.to_hex()], |row| row.get(0))
        .optional()?;
    // A row that can't be read must not keep the person from pairing. The next list brings the name.
    let row = content.and_then(|content| read(&content).ok());
    Ok(row.map(|row| display_safe(&row.name)))
}

/// All rows of an account, as they are written, by the key of their computer.
fn kept_rows(connection: &Connection, account: &str) -> Result<HashMap<String, String>, Error> {
    let query = "SELECT computer, content FROM registry WHERE account = ?1";
    let mut statement = connection.prepare(query)?;
    let rows = statement.query_map([account], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Takes in one row. `before` is what is written for the computer now.
///
/// Each connection to the account begins with the whole list, and mostly nothing in it is new. Rows that haven't changed
/// aren't written, and a transaction without a write costs nothing.
fn take_row(
    transaction: &Transaction,
    account: &str,
    computer: PublicKey,
    row: &RegistryRow,
    before: Option<&str>,
) -> Result<(), Error> {
    let key = computer.to_hex();
    forget_other_accounts(transaction, account, &key)?;
    if let (true, Some(lineage)) = (row.reenrolled_after_tombstone, &row.supersession_generation) {
        // Kept also without a tombstone, because the tombstone can come later than the row that lifts it.
        transaction.execute(
            "INSERT INTO joined_again (computer, account, lineage) VALUES (?1, ?2, ?3)
             ON CONFLICT (computer) DO UPDATE SET lineage = excluded.lineage
                 WHERE excluded.lineage > lineage",
            params![key, account, number(lineage)?],
        )?;
    }
    // A late row of a removed computer brings nothing back.
    if is_removed(transaction, computer)? {
        return Ok(());
    }
    let content = serde_json::to_string(row)
        .map_err(|_| Error::System("a row of the account's list can't be written".into()))?;
    if before != Some(&content) {
        transaction.execute(
            "REPLACE INTO registry (account, computer, content) VALUES (?1, ?2, ?3)",
            [account, &key, &content],
        )?;
    }
    computers::rename(transaction, computer, &display_safe(&row.name))
}

/// Forgets what other accounts have counted about a computer that this one names now. **To be done before anything of this
/// account is taken in about it.**
///
/// Each account counts removals and lineages by itself, from 1. A phone can change its account and keep this file, for example
/// when somebody joins two accounts into one. Then a computer that was removed under the lineage 40 would count as removed for
/// good in an account that has only got to 1, and the first removal there would be taken for one that was heard already.
///
/// Its saved pairing doesn't come back: that went with the removal. A removal without a lineage is final everywhere, so it stays.
fn forget_other_accounts(
    transaction: &Transaction,
    account: &str,
    computer: &str,
) -> Result<(), Error> {
    transaction.execute(
        "DELETE FROM tombstones WHERE computer = ?1 AND account <> ?2 AND lineage IS NOT NULL",
        [computer, account],
    )?;
    transaction.execute(
        "DELETE FROM joined_again WHERE computer = ?1 AND account <> ?2",
        [computer, account],
    )?;
    Ok(())
}

fn delete_row(transaction: &Transaction, account: &str, computer: &str) -> Result<(), Error> {
    transaction.execute(
        "DELETE FROM registry WHERE account = ?1 AND computer = ?2",
        [account, computer],
    )?;
    Ok(())
}

/// Takes in that the account has removed a computer. That ends the pairing for good.
fn take_tombstone(
    transaction: &Transaction,
    account: &str,
    record: &LocalTombstoneRecord,
) -> Result<(), Error> {
    let computer = key_of(&record.x25519_pubkey_hex)?;
    forget_other_accounts(transaction, account, &computer.to_hex())?;
    let lineage = record
        .supersession_generation
        .as_ref()
        .map(number)
        .transpose()?;
    let new = transaction.execute(
        "INSERT INTO tombstones (computer, account, generation, lineage) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT DO NOTHING",
        params![
            computer.to_hex(),
            account,
            number(&record.generation)?,
            lineage
        ],
    )?;
    if new == 0 {
        // The service repeats a tombstone until it hears that it has arrived, and the person may have paired again since
        // the first time. One that contradicts the first changes nothing either: the first one counts.
        return Ok(());
    }
    super::departures::retire(transaction, computer)?;
    computers::end_pairing(transaction, computer)?;
    // The row under which the computer has joined again can come before the tombstone of its old one. Then it stays.
    if is_removed(transaction, computer)? {
        transaction.execute(
            "DELETE FROM registry WHERE computer = ?1",
            [computer.to_hex()],
        )?;
    }
    Ok(())
}

fn read(content: &str) -> Result<RegistryRow, Error> {
    serde_json::from_str(content).map_err(|_| Error::Damaged)
}

/// The library has checked these before it hands them on. Whatever isn't as it should be is refused all the same, because
/// a removal that is taken in wrongly would be lost: the library tells the service that it has arrived.
fn key_of(hex: &str) -> Result<PublicKey, Error> {
    PublicKey::from_hex(hex).map_err(|_| Error::System("not the key of a computer".into()))
}

/// SQLite's numbers end at half of what the wire allows. No counter gets there, so a higher one is refused.
fn number(text: &DecimalString) -> Result<i64, Error> {
    (text.parse_u64().ok())
        .and_then(|number| i64::try_from(number).ok())
        .ok_or_else(|| Error::System("a number in the account's list is too high".into()))
}
