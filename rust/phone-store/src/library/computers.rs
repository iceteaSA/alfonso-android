//! The paired computers.

use fed_core::cpair::MachineId;
use fed_core::identity::PublicKey;
use phone_merge::{BoxId, ComputerKey, Millis};
use phone_views::PairedComputer;
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

use super::{ExactPairing, LibraryStore, bindings, departures, pairing, proof_keys, registry};
use crate::LossMark;
use crate::error::Error;
use crate::sort::ForSent;
use crate::{calls, features, hires, owed, quiet, records, reviewed, runs, vault, words};

/// So many addresses of a computer are kept, the newest ones. A computer at home gets another one now and then, and each
/// old one costs time when it's tried.
pub(super) const ADDRESSES: i64 = 8;

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedComputer {
    /// Its public key.
    pub key: PublicKey,
    /// The number of this pairing. A later pairing has a higher one, also with the same computer, and none is given twice as
    /// long as `sent.db` is the same file. A new file begins at 1 again. So whenever there is a new one, `alerts.db`, which
    /// remembers these numbers, has to be deleted, too: see [`AlertStore::delete`](crate::AlertStore::delete).
    pub pairing: i64,
    /// The last name that the account's list gave it, also when it has left the list since. It is safe to show: characters
    /// that could make it look like another name are gone. `None` if it was never in a list that this phone has seen.
    pub name: Option<String>,
    /// What it called its machine when it was paired, or else in its first hello after that. It's never replaced, so that a computer that
    /// somebody has taken over can't take the id of another one later. `None` before that hello, and for an older computer that names none.
    pub machine_id: Option<MachineId>,
    /// When it was paired last, in Unix milliseconds.
    pub paired_at: Millis,
    /// The computer said that it removed this phone from this pairing.
    pub removed_by_computer: bool,
    /// Where this phone has reached it, the newest address first. The addresses in the account's list aren't among them.
    pub addresses: Vec<String>,
}

/// Whether the phone is signed in, and with which computers it's paired.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Membership {
    /// The phone belongs to an account.
    pub signed_in: bool,
    /// The paired computers in the order of pairing.
    pub computers: Vec<PairedComputer>,
    /// The number of each pairing, in the same order: [`SavedComputer::pairing`]. So a computer that is paired once more makes this a
    /// new membership, although everything else is as before.
    pub pairings: Vec<i64>,
}

/// What the pages and the rest of the store call a computer.
pub fn computer_key(key: PublicKey) -> ComputerKey {
    key.to_hex().into()
}

/// The key that a [`computer_key`] was made from. [`Error::Damaged`] for a text that isn't a key.
pub fn public_key(computer: &ComputerKey) -> Result<PublicKey, Error> {
    saved_key(computer.as_str())
}

impl LibraryStore {
    /// A delayed event from a link to the old pairing must not change the new pairing.
    pub fn keep_computer_refusal(&self, pairing: i64, refused: bool) -> Result<(), Error> {
        self.sent.write(|transaction| {
            transaction.execute(
                "UPDATE computers SET removed_by_computer = ?2 WHERE number = ?1 AND removed_by_computer != ?2",
                params![pairing, refused],
            )?;
            Ok(())
        })
    }

    /// The paired computers, in the order of pairing.
    pub fn computers(&self) -> Result<Vec<SavedComputer>, Error> {
        self.sent.file.read(read_computers)
    }

    /// Whether the phone belongs to an account, and its computers, both as the pages want them and with all that is saved. It
    /// needs no key.
    pub fn members(&self) -> Result<(Membership, Vec<SavedComputer>), Error> {
        self.sent.file.read(read_members)
    }

    /// Keeps an address at which this phone has just reached a paired computer: the one that answered at the pairing, or
    /// one found at home. It says whether the computer is paired; if not, nothing is kept.
    ///
    /// When the address is the newest one already, nothing is written, so it may be called after each connection.
    pub fn learn_address(&self, computer: PublicKey, address: &str) -> Result<bool, Error> {
        let key = computer.to_hex();
        let is_newest = |connection: &Connection| {
            let query = "SELECT address FROM addresses WHERE computer = ?1
                         ORDER BY number DESC LIMIT 1";
            let newest: Option<String> = connection
                .query_row(query, [&key], |row| row.get(0))
                .optional()?;
            Ok(newest.as_deref() == Some(address))
        };
        // Only a paired computer has addresses.
        if self.sent.file.read(is_newest)? {
            return Ok(true);
        }
        self.sent.write(|transaction| {
            if !is_paired(transaction, computer)? {
                return Ok(false);
            }
            transaction.execute(
                "REPLACE INTO addresses (number, computer, address)
                 VALUES ((SELECT ifnull(max(number), 0) + 1 FROM addresses), ?1, ?2)",
                [&key, address],
            )?;
            transaction.execute(
                "DELETE FROM addresses WHERE computer = ?1 AND number NOT IN (
                     SELECT number FROM addresses WHERE computer = ?1 ORDER BY number DESC LIMIT ?2)",
                params![key, ADDRESSES],
            )?;
            Ok(true)
        })
    }

    /// Ends the pairing with a computer, because the person wants it: the saved key and name, its addresses, a pairing that
    /// isn't finished, the words that were written for it, what it's owed, every signed yes on its way to it, the ends of calls
    /// that it hasn't heard of, and what the features have kept about it, all in one step. Its keys for the proof are marked for deletion, see [`proof_keys`](Self::proof_keys).
    ///
    /// Of `words` only [`ForSent::stays`] counts: words that belong to another computer by now. Ask
    /// [`Sent::words_on`](crate::Sent::words_on) for them just before.
    ///
    /// What was sent to the computer and what became of it stays, because the same computer may be paired again. `cache.db`
    /// is another file, so its parts have to be deleted afterwards. A
    /// [`StoreAction::Forget`](phone_views::StoreAction::Forget) does that. It never ends a pairing: it can come late, when
    /// the computer is paired anew.
    pub fn unpair(&self, computer: PublicKey, words: &ForSent) -> Result<(), Error> {
        self.sent
            .write_and_free(|transaction| unpair(transaction, computer, words))
    }

    /// Local cleanup only. A replacement pairing must keep its words, even if the driver
    /// has not yet told the phone about it. A stale check rolls back pending writes too.
    pub fn unpair_local(&self, pairing: &ExactPairing, words: &ForSent) -> Result<(), Error> {
        self.is_of_this_file(pairing)?;
        self.sent.write_and_free(|transaction| {
            is_current(transaction, pairing)?;
            unpair(transaction, pairing.computer, words)
        })
    }

    /// What a removal of exactly this pairing would throw away now, as a mark to compare with later.
    /// [`Error::OldEdition`] when the pairing isn't the current one.
    pub fn loss_mark(&self, pairing: &ExactPairing) -> Result<LossMark, Error> {
        self.is_of_this_file(pairing)?;
        // An end that waits for the next write is in the file as soon as anything is written, so it counts already.
        let ended = self.sent.ended_commands();
        self.sent.file.read(|connection| {
            is_current(connection, pairing)?;
            reviewed::mark(connection, pairing.computer, &ended)
        })
    }

    /// [`unpair_local`](Self::unpair_local) after the account has confirmed the removal of this computer. **Nobody is asked again,**
    /// so it removes nothing when the pairing is another one by now or when it holds anything else than the person has read about.
    /// Both are [`Error::OldEdition`], looked at in the same transaction that removes.
    pub fn unpair_reviewed(
        &self,
        pairing: &ExactPairing,
        words: &ForSent,
        reviewed: &LossMark,
    ) -> Result<(), Error> {
        self.is_of_this_file(pairing)?;
        self.sent.write_and_free(|transaction| {
            is_current(transaction, pairing)?;
            // What waited for a write is in the file by now.
            if reviewed::mark(transaction, pairing.computer, &[])? != *reviewed {
                return Err(Error::OldEdition);
            }
            unpair(transaction, pairing.computer, words)
        })
    }

    fn is_of_this_file(&self, pairing: &ExactPairing) -> Result<(), Error> {
        if self.sent.identity().name == pairing.file_name {
            Ok(())
        } else {
            Err(Error::OldEdition)
        }
    }
}

fn is_current(connection: &Connection, pairing: &ExactPairing) -> Result<(), Error> {
    let query = "SELECT EXISTS(SELECT 1 FROM computers WHERE key = ?1 AND number = ?2)";
    let key = pairing.computer.to_hex();
    let is: bool = connection.query_row(query, params![key, pairing.number], |row| row.get(0))?;
    if is { Ok(()) } else { Err(Error::OldEdition) }
}

pub(super) fn unpair(
    transaction: &Transaction,
    computer: PublicKey,
    words: &ForSent,
) -> Result<Vec<String>, Error> {
    end_pairing(transaction, computer)?;
    let its = [computer_key(computer)];
    let freed = words::forget(transaction, &its, &words.stays)?;
    owed::forget(transaction, &its)?;
    // Signed approvals for this pairing must not be sent in the next one.
    vault::forget(transaction, &its)?;
    records::forget(transaction, &its)?;
    hires::forget(transaction, &its)?;
    features::forget(transaction, &its)?;
    calls::forget(transaction, &its)?;
    if let Some(addition) = &words.addition {
        addition.write(transaction)?;
    }
    Ok(freed)
}

// Every query sees the same state, because each read is one transaction.
fn read_computers(connection: &Connection) -> Result<Vec<SavedComputer>, Error> {
    let mut statement = connection.prepare(
        "SELECT key, name, machine_id, paired_at, number, removed_by_computer FROM computers ORDER BY number",
    )?;
    let mut addresses = connection
        .prepare("SELECT address FROM addresses WHERE computer = ?1 ORDER BY number DESC")?;
    let mut rows = statement.query([])?;
    let mut computers = Vec::new();
    while let Some(row) = rows.next()? {
        let key: String = row.get(0)?;
        computers.push(SavedComputer {
            addresses: addresses
                .query_map([&key], |row| row.get(0))?
                .collect::<Result<_, _>>()?,
            key: saved_key(&key)?,
            name: row.get(1)?,
            machine_id: row.get(2)?,
            paired_at: row.get(3)?,
            pairing: row.get(4)?,
            removed_by_computer: row.get(5)?,
        });
    }
    Ok(computers)
}

pub(crate) fn read_members(
    connection: &Connection,
) -> Result<(Membership, Vec<SavedComputer>), Error> {
    let query = "SELECT EXISTS (SELECT 1 FROM account)";
    let signed_in = connection.query_row(query, [], |row| row.get(0))?;
    let computers = read_computers(connection)?;
    let membership = Membership {
        signed_in,
        pairings: computers.iter().map(|computer| computer.pairing).collect(),
        computers: (computers.iter())
            .map(|computer| PairedComputer {
                key: computer_key(computer.key),
                // A computer that was paired by its code can be older than the first list.
                name: computer.name.clone().unwrap_or_default(),
                box_id: computer.machine_id.as_ref().map(box_id),
            })
            .collect(),
    };
    Ok((membership, computers))
}

/// The service that knows where each Fonso is calls a computer by the same id as the computer itself does at a pairing, and
/// writes it in small hex digits.
fn box_id(machine: &MachineId) -> BoxId {
    let digits: String = machine.iter().map(|byte| format!("{byte:02x}")).collect();
    digits.into()
}

/// The id of a machine in hex digits.
pub(super) fn machine_of(digits: &str) -> Option<MachineId> {
    let byte = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    let bytes: Option<Vec<u8>> = (0..digits.len()).step_by(2).map(byte).collect();
    bytes?.try_into().ok()
}

/// Reads a key that this crate has written.
pub(super) fn saved_key(hex: &str) -> Result<PublicKey, Error> {
    PublicKey::from_hex(hex).map_err(|_| Error::Damaged)
}

pub(super) fn is_paired(connection: &Connection, computer: PublicKey) -> Result<bool, Error> {
    let query = "SELECT EXISTS (SELECT 1 FROM computers WHERE key = ?1)";
    Ok(connection.query_row(query, [computer.to_hex()], |row| row.get(0))?)
}

/// Saves the result of a new pairing. An older one with the same computer is replaced: the new one gets a number of its own
/// and is the last in the order. The addresses that were learned stay: it is the same computer. The id of its machine doesn't: each pairing
/// begins without the one of the last, so that pairing once more puts a wrong one right.
pub(super) fn pair(
    transaction: &Transaction,
    computer: PublicKey,
    machine: Option<&MachineId>,
    at: Millis,
) -> Result<(), Error> {
    let key = computer.to_hex();
    let query = "SELECT name FROM computers WHERE key = ?1";
    let old_name: Option<Option<String>> = transaction
        .query_row(query, [&key], |row| row.get(0))
        .optional()?;
    let name = registry::newest_name(transaction, computer)?.or(old_name.flatten());
    departures::retire(transaction, computer)?;
    bindings::forget(transaction, &key)?;
    // Only a new line gets a number that was never used. An update would keep the old one.
    transaction.execute("DELETE FROM computers WHERE key = ?1", [&key])?;
    transaction.execute(
        "INSERT INTO computers (key, name, machine_id, paired_at) VALUES (?1, ?2, ?3, ?4)",
        params![key, name, machine, at],
    )?;
    Ok(())
}

/// Deletes everything that makes a computer a paired one, whether the bell lists it, and the runs there whose end the person hasn't seen.
/// What was sent to
/// it stays, and so do poisoned epochs: a change that is still open may have run, and must never turn into one that surely didn't.
pub(super) fn end_pairing(transaction: &Transaction, computer: PublicKey) -> Result<(), Error> {
    let key = computer.to_hex();
    bindings::forget(transaction, &key)?;
    transaction.execute("DELETE FROM computers WHERE key = ?1", [&key])?;
    transaction.execute("DELETE FROM addresses WHERE computer = ?1", [&key])?;
    pairing::delete_record(transaction, computer)?;
    runs::forget(transaction, &key)?;
    quiet::forget(transaction, &key)?;
    proof_keys::give_up(transaction, computer)
}

/// Takes a name from the account's list. For a computer that isn't paired it does nothing.
pub(super) fn rename(
    transaction: &Transaction,
    computer: PublicKey,
    name: &str,
) -> Result<(), Error> {
    transaction.execute(
        "UPDATE computers SET name = ?2 WHERE key = ?1 AND name IS NOT ?2",
        [&computer.to_hex(), name],
    )?;
    Ok(())
}
