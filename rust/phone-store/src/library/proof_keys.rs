//! The keys with which this app proves to a computer that it is a real one. Android makes and holds them. This is the
//! list of them, so that none is used by mistake and none is left behind.

use cortexkit_fed_client::proof::PairingProofOutcome;
use fed_core::identity::PublicKey;
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

use super::{LibraryStore, computers};
use crate::error::Error;

/// Where a key for the proof stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Made for a pairing whose result isn't known, or isn't known yet.
    Offered,
    /// The pairing has succeeded. It signs the sessions.
    Kept,
    /// Nobody uses it again. Android still has to delete it.
    ToDelete,
}

impl Standing {
    const ALL: [Self; 3] = [Self::Offered, Self::Kept, Self::ToDelete];

    fn name(self) -> &'static str {
        match self {
            Self::Offered => "offered",
            Self::Kept => "kept",
            Self::ToDelete => "to_delete",
        }
    }
}

/// A key for the proof, as the store knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofKey {
    /// What it's called in Android's Keystore.
    pub name: String,
    /// The only computer that it's for.
    pub computer: PublicKey,
    /// Where it stands.
    pub standing: Standing,
}

impl LibraryStore {
    /// The name for a new key, for the pairing with a computer that is under way. **Call it before Android makes the
    /// key.** The name is on the storage then, so whenever the app ends, the key isn't forgotten.
    ///
    /// `challenge` is what the key is made for. No two pairings have the same one, and the end of the pairing is told by it.
    ///
    /// No name is given twice, also not after signing out: a part of it is the name of this `sent.db`.
    pub fn offer_proof_key(
        &self,
        computer: PublicKey,
        challenge: &[u8; 32],
    ) -> Result<String, Error> {
        let number = self.sent.write(|transaction| {
            transaction.execute(
                "INSERT INTO release_keys (computer, challenge, standing) VALUES (?1, ?2, ?3)",
                params![computer.to_hex(), challenge, Standing::Offered.name()],
            )?;
            Ok(transaction.last_insert_rowid())
        })?;
        Ok(format!("{}{number}", self.beginning()))
    }

    /// An addition proof is never used by an existing session while it is merely offered.
    pub fn offer_add_proof_key(
        &self,
        account: &str,
        computer: PublicKey,
        challenge: &[u8; 32],
    ) -> Result<String, Error> {
        let number = self.sent.with_key(|key| self.sent.write_isolated(|transaction| {
            super::adding::check_account(transaction, key, account)?;
            transaction.execute("INSERT INTO release_keys (computer, challenge, standing) VALUES (?1, ?2, 'offered')", params![computer.to_hex(), challenge])?;
            let number = transaction.last_insert_rowid();
            transaction.execute("INSERT INTO add_proof_offers (proof, account) VALUES (?1, ?2)", params![number, account])?;
            Ok(number)
        }))?;
        Ok(format!("{}{number}", self.beginning()))
    }

    /// Takes in what became of the pairing whose key was made for this challenge. `Accepted` keeps this key and gives up the
    /// older ones for its computer. Says whether there is a key now that Android may delete.
    ///
    /// The end of an earlier pairing can come after a later one has begun, also with the same computer. So it's the challenge
    /// that finds the key, and never "the newest". For a challenge that isn't known, nothing happens.
    ///
    /// When the library has said `Unknown` and later finds out how the pairing has ended, it tells nobody. The key stays
    /// [`Offered`](Standing::Offered) until the next pairing with the computer.
    ///
    /// A key that is to be deleted stays so, because Android may have deleted it already.
    pub fn settle_proof_key(
        &self,
        challenge: &[u8; 32],
        outcome: PairingProofOutcome,
    ) -> Result<bool, Error> {
        let standing = match outcome {
            PairingProofOutcome::Accepted => Standing::Kept,
            PairingProofOutcome::Refused | PairingProofOutcome::NotUsed => Standing::ToDelete,
            PairingProofOutcome::Unknown => return Ok(false),
        };
        self.sent.write(|transaction| {
            let query = "UPDATE release_keys SET standing = ?2
                         WHERE challenge = ?1 AND standing <> 'to_delete'
                             AND NOT EXISTS (SELECT 1 FROM add_proof_offers WHERE proof = release_keys.number)
                             AND NOT EXISTS (SELECT 1 FROM departures WHERE computer = release_keys.computer
                                             AND proof_key = release_keys.number)
                         RETURNING number, computer";
            let key: Option<(i64, String)> = transaction
                .query_row(query, params![challenge, standing.name()], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })
                .optional()?;
            let Some((number, computer)) = key else {
                return Ok(false);
            };
            if standing == Standing::ToDelete {
                return Ok(true);
            }
            // A newer one can only be offered. Its own pairing is still under way.
            let given_up = transaction.execute(
                "UPDATE release_keys SET standing = 'to_delete'
                 WHERE computer = ?1
                     AND (standing = 'kept' AND number <> ?2 OR standing = 'offered' AND number < ?2)
                     AND NOT EXISTS (SELECT 1 FROM departures WHERE computer = release_keys.computer
                                     AND proof_key = release_keys.number)",
                params![computer, number],
            )?;
            Ok(given_up > 0)
        })
    }

    /// The name of the key that signs a session with a computer. It is the kept one. When there is none, the end of the
    /// pairing was never heard, and it's the newest that was offered.
    pub fn proof_key(&self, computer: PublicKey) -> Result<Option<String>, Error> {
        let number = self
            .sent
            .file
            .read(|connection| available_number(connection, &computer.to_hex()))?;
        Ok(number.map(|number| format!("{}{number}", self.beginning())))
    }

    /// All keys that Android has or may have, the oldest first.
    ///
    /// Android deletes those that are [`ToDelete`](Standing::ToDelete), and the caller says so with
    /// [`proof_key_is_deleted`](Self::proof_key_is_deleted). **Nothing else is ever deleted there,** also not a key that isn't in
    /// this list: one that stays by mistake costs nothing and goes with the app, and a wrong comparison would take the proof
    /// away from a computer, which only pairing again brings back.
    pub fn proof_keys(&self) -> Result<Vec<ProofKey>, Error> {
        let beginning = self.beginning();
        self.sent.file.read(|connection| {
            let query = "SELECT number, computer, standing FROM release_keys ORDER BY number";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            let mut keys = Vec::new();
            while let Some(row) = rows.next()? {
                let standing: String = row.get(2)?;
                keys.push(ProofKey {
                    name: format!("{beginning}{}", row.get::<_, i64>(0)?),
                    computer: computers::saved_key(&row.get::<_, String>(1)?)?,
                    standing: Standing::ALL
                        .into_iter()
                        .find(|known| known.name() == standing)
                        .ok_or(Error::Damaged)?,
                });
            }
            Ok(keys)
        })
    }

    /// Forgets a key that Android has deleted. One that isn't to be deleted stays.
    pub fn proof_key_is_deleted(&self, name: &str) -> Result<(), Error> {
        let Some(number) = self.number_of(name) else {
            return Ok(());
        };
        self.sent.write(|transaction| {
            transaction.execute("DELETE FROM add_proof_offers WHERE proof = ?1 AND EXISTS (SELECT 1 FROM release_keys WHERE number = ?1 AND standing = 'to_delete')", [number])?;
            let query = "DELETE FROM release_keys WHERE number = ?1 AND standing = 'to_delete'";
            transaction.execute(query, [number])?;
            Ok(())
        })
    }

    /// How the names of this file's keys begin.
    pub(super) fn beginning(&self) -> String {
        let file = self.sent.identity().name;
        format!("release-{}-", file.get(..8).unwrap_or(&file))
    }

    pub(super) fn number_of(&self, name: &str) -> Option<i64> {
        name.strip_prefix(&self.beginning())?.parse().ok()
    }
}

/// A kept key takes precedence. An offered key is usable when the result of its pairing never arrived.
pub(super) fn available_number(
    connection: &Connection,
    computer: &str,
) -> Result<Option<i64>, Error> {
    let query = "SELECT number FROM release_keys
                 WHERE computer = ?1 AND standing IN ('kept', 'offered')
                     AND (standing = 'kept' OR NOT EXISTS (SELECT 1 FROM add_proof_offers WHERE proof = release_keys.number))
                     AND NOT EXISTS (SELECT 1 FROM departures WHERE computer = release_keys.computer
                                     AND proof_key = release_keys.number)
                 ORDER BY standing = 'kept' DESC, number DESC LIMIT 1";
    Ok(connection
        .query_row(query, [computer], |row| row.get(0))
        .optional()?)
}

/// Marks keys for a computer whose pairing has ended, except a key that a departure still needs.
pub(super) fn give_up(transaction: &Transaction, computer: PublicKey) -> Result<(), Error> {
    transaction.execute(
        "UPDATE release_keys SET standing = 'to_delete'
         WHERE computer = ?1 AND standing <> 'to_delete'
             AND NOT EXISTS (SELECT 1 FROM departures WHERE computer = release_keys.computer
                             AND proof_key = release_keys.number)",
        [computer.to_hex()],
    )?;
    Ok(())
}
