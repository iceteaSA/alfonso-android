use std::{io, sync::Arc};

use cortexkit_trust::{
    KeyListStore, Loaded, Replace, StoreError, TrustError, TrustRoot, VerifiedKeyList,
    check_successor, verify,
};
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

use super::LibraryStore;
use crate::{Error, Sent};

/// A separate record for each pinned root, including its public key. Two services
/// that give their roots the same name must not share a list.
#[derive(Clone)]
pub struct SigningKeyStore {
    sent: Arc<Sent>,
    root: TrustRoot,
}

impl LibraryStore {
    /// The public signing key list for this root, without opening any of the phone's secrets.
    pub fn signing_key_store(&self, root: TrustRoot) -> SigningKeyStore {
        SigningKeyStore {
            sent: self.sent.clone(),
            root,
        }
    }
}

pub(crate) struct KeyListRow {
    root_id: String,
    root_key: Vec<u8>,
    slot: u8,
    sequence: Vec<u8>,
    digest: Vec<u8>,
    envelope: Vec<u8>,
}

impl KeyListRow {
    pub(crate) fn read(connection: &Connection) -> Result<Vec<Self>, Error> {
        let mut query = connection.prepare(
            "SELECT root_id, root_key, slot, sequence, digest, envelope FROM signing_key_lists
             ORDER BY slot",
        )?;
        Ok(query
            .query_map([], Self::from_row)?
            .collect::<Result<_, _>>()?)
    }

    /// The lists for a new file that takes the place of this one. When they can't be read any more, the new file begins with
    /// the signed list bundled with the app: nobody should have to stay signed in or lose access to the app because of them.
    pub(crate) fn read_for_new_file(connection: &Connection) -> Result<Vec<Self>, Error> {
        match Self::read(connection) {
            Err(Error::Damaged) => Ok(Vec::new()),
            read => read,
        }
    }

    fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            root_id: row.get(0)?,
            root_key: row.get(1)?,
            slot: row.get(2)?,
            sequence: row.get(3)?,
            digest: row.get(4)?,
            envelope: row.get(5)?,
        })
    }

    pub(crate) fn insert(&self, transaction: &Transaction<'_>) -> Result<(), Error> {
        transaction.execute(
            "INSERT INTO signing_key_lists (root_id, root_key, slot, sequence, digest, envelope)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                self.root_id,
                self.root_key,
                self.slot,
                self.sequence,
                self.digest,
                self.envelope
            ],
        )?;
        Ok(())
    }

    fn verified(&self, root: &TrustRoot) -> Result<VerifiedKeyList, StoreError> {
        let list = verify(&self.envelope, root).map_err(|_| StoreError::Damaged)?;
        if self.sequence != list.seq().to_be_bytes()
            || self.digest.as_slice() != list.document_digest()
        {
            return Err(StoreError::Damaged);
        }
        Ok(list)
    }

    fn newer(&self, root: &TrustRoot, next: &VerifiedKeyList) -> Result<(), TrustError> {
        // Even when the envelope cannot be read, never go back past the sequence we kept.
        if let Ok(sequence) = self.sequence.as_slice().try_into().map(u64::from_be_bytes) {
            if next.seq() < sequence {
                return Err(TrustError::OlderList);
            }
            if next.seq() == sequence && self.digest.as_slice() != next.document_digest() {
                return Err(TrustError::ConflictingList);
            }
        }
        if let Ok(list) = verify(&self.envelope, root) {
            check_successor(&list, next)?;
        }
        Ok(())
    }
}

impl KeyListStore for SigningKeyStore {
    fn load(&self) -> Result<Loaded, StoreError> {
        let rows = self
            .sent
            .file
            .read(|connection| self.rows(connection))
            .map_err(store_error)?;
        match rows.into_iter().next() {
            None => Ok(Loaded::Empty),
            Some(row) if row.slot == 0 => {
                row.verified(&self.root)?;
                Ok(Loaded::Record(row.envelope))
            }
            Some(_) => Err(StoreError::Damaged),
        }
    }

    fn revision(&self) -> Result<Option<[u8; 32]>, StoreError> {
        let digest: Option<Vec<u8>> = self
            .sent
            .file
            .read(|connection| {
                Ok(connection
                    .query_row(
                        "SELECT digest FROM signing_key_lists
                 WHERE root_id = ?1 AND root_key = ?2 AND slot = 0",
                        params![self.root.key_id, self.root.public_key.as_bytes()],
                        |row| row.get(0),
                    )
                    .optional()?)
            })
            .map_err(store_error)?;
        digest
            .map(|digest| digest.try_into().map_err(|_| StoreError::Damaged))
            .transpose()
    }

    fn conflicts(&self) -> Result<Vec<Vec<u8>>, StoreError> {
        let rows = self
            .sent
            .file
            .read(|connection| self.rows(connection))
            .map_err(store_error)?;
        rows.into_iter()
            .filter(|row| row.slot != 0)
            .map(|row| {
                row.verified(&self.root)?;
                Ok(row.envelope)
            })
            .collect()
    }

    fn replace(
        &self,
        expected: Option<&[u8; 32]>,
        next: &VerifiedKeyList,
    ) -> Result<Replace, StoreError> {
        self.check_root(next)?;
        self.sent
            .write(|transaction| {
                let rows = self.rows(transaction)?;
                let current = rows
                    .first()
                    .filter(|row| row.slot == 0)
                    .map(|row| row.digest.as_slice());
                if current != expected.map(|digest| digest.as_slice()) {
                    return Ok(Ok(Replace::LostRace));
                }
                // A conflicting list may have arrived without changing the current digest.
                for row in rows {
                    let result = row
                        .verified(&self.root)
                        .and_then(|list| check_successor(&list, next).map_err(StoreError::Refused));
                    if let Err(error) = result {
                        return Ok(Err(error));
                    }
                }
                self.write(next, 0, transaction).map(Ok)
            })
            .map_err(store_error)?
    }

    fn keep_conflict(&self, refused: &VerifiedKeyList) -> Result<Replace, StoreError> {
        self.check_root(refused)?;
        self.sent
            .write(|transaction| {
                let rows = self.rows(transaction)?;
                let Some(current) = rows.first().filter(|row| row.slot == 0) else {
                    return Ok(Ok(Replace::LostRace));
                };
                let current = match current.verified(&self.root) {
                    Ok(current) => current,
                    Err(error) => return Ok(Err(error)),
                };
                if current.seq() != refused.seq()
                    || current.document_digest() == refused.document_digest()
                {
                    return Ok(Ok(Replace::LostRace));
                }
                if rows.len() == 5
                    || rows
                        .iter()
                        .any(|row| row.digest.as_slice() == refused.document_digest())
                {
                    return Ok(Ok(Replace::Written));
                }
                let slot = (1..=4)
                    .find(|slot| rows.iter().all(|row| row.slot != *slot))
                    .expect("free conflict slot");
                self.write(refused, slot, transaction).map(Ok)
            })
            .map_err(store_error)?
    }

    fn repair(
        &self,
        current: Option<&VerifiedKeyList>,
        conflicts: &[VerifiedKeyList],
        next: &VerifiedKeyList,
    ) -> Result<Replace, StoreError> {
        self.check_root(next)?;
        for earlier in current.into_iter().chain(conflicts) {
            check_successor(earlier, next).map_err(StoreError::Refused)?;
        }
        self.sent
            .write(|transaction| {
                let rows = self.rows(transaction)?;
                for row in &rows {
                    if let Err(error) = row.newer(&self.root, next) {
                        return Ok(Err(StoreError::Refused(error)));
                    }
                }
                let record = rows
                    .first()
                    .filter(|row| row.slot == 0)
                    .and_then(|row| row.verified(&self.root).ok());
                let is_sound = record.is_some_and(|record| {
                    current.is_none_or(|current| check_successor(current, &record).is_ok())
                        && conflicts.iter().all(|list| fits_record(list, &record))
                        && rows.iter().skip(1).all(|row| {
                            row.verified(&self.root)
                                .is_ok_and(|list| fits_record(&list, &record))
                        })
                });
                if is_sound {
                    return Ok(Ok(Replace::LostRace));
                }
                self.write(next, 0, transaction).map(Ok)
            })
            .map_err(store_error)?
    }
}

fn fits_record(list: &VerifiedKeyList, record: &VerifiedKeyList) -> bool {
    matches!(
        check_successor(list, record),
        Ok(()) | Err(TrustError::ConflictingList)
    )
}

fn store_error(error: Error) -> StoreError {
    match error {
        Error::InUse => StoreError::Busy,
        Error::Damaged => StoreError::Damaged,
        error => StoreError::Io(io::Error::other(error)),
    }
}

impl SigningKeyStore {
    /// Breaks the envelope without changing its recorded sequence or digest.
    #[cfg(feature = "fakes")]
    pub fn damage_envelope(&self) -> Result<(), Error> {
        self.sent.write(|transaction| {
            let rows = transaction.execute(
                "UPDATE signing_key_lists SET envelope = x'00'
                 WHERE root_id = ?1 AND root_key = ?2 AND slot = 0",
                params![self.root.key_id, self.root.public_key.as_bytes()],
            )?;
            assert_eq!(rows, 1);
            Ok(())
        })
    }

    fn rows(&self, connection: &Connection) -> Result<Vec<KeyListRow>, Error> {
        let mut query = connection.prepare(
            "SELECT root_id, root_key, slot, sequence, digest, envelope FROM signing_key_lists
             WHERE root_id = ?1 AND root_key = ?2 ORDER BY slot",
        )?;
        Ok(query
            .query_map(
                params![self.root.key_id, self.root.public_key.as_bytes()],
                KeyListRow::from_row,
            )?
            .collect::<Result<_, _>>()?)
    }

    fn write(
        &self,
        list: &VerifiedKeyList,
        slot: u8,
        transaction: &Transaction<'_>,
    ) -> Result<Replace, Error> {
        if slot == 0 {
            transaction.execute(
                "DELETE FROM signing_key_lists WHERE root_id = ?1 AND root_key = ?2",
                params![self.root.key_id, self.root.public_key.as_bytes()],
            )?;
        }
        KeyListRow {
            root_id: self.root.key_id.clone(),
            root_key: self.root.public_key.to_bytes().into(),
            slot,
            sequence: list.seq().to_be_bytes().into(),
            digest: list.document_digest().to_vec(),
            envelope: list.envelope_bytes().to_vec(),
        }
        .insert(transaction)?;
        Ok(Replace::Written)
    }

    fn check_root(&self, list: &VerifiedKeyList) -> Result<(), StoreError> {
        if list.root() != &self.root {
            return Err(StoreError::Refused(TrustError::WrongRoot));
        }
        Ok(())
    }
}
