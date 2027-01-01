//! What the features of the app keep, each under its name.
//!
//! There are two places. What only saves a moment stands in `cache.db`, which each new version of the app begins anew. The few
//! things that must outlive that stand in `sent.db`: a choice of the person, or what a computer was asked to do and hasn't
//! said the end of. Nothing here looks into a value. How much a feature may keep is up to the caller.

use std::fmt;

use phone_merge::ComputerKey;
use rusqlite::{Connection, Transaction, params};
use zeroize::Zeroizing;

use crate::error::Error;
use crate::seal::Place;
use crate::sent::Sent;

/// One thing that a feature has kept.
#[derive(Clone, PartialEq, Eq)]
pub struct KeptOfFeature {
    /// The feature.
    pub feature: String,
    /// What the feature calls it. A new one takes the place of the last one with the same key.
    pub key: String,
    /// The computer that it's about. It goes with it when that is unpaired.
    pub computer: Option<ComputerKey>,
    /// The thing.
    pub value: Vec<u8>,
}

/// Without the value, whose meaning nobody knows here.
impl fmt::Debug for KeptOfFeature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (feature, key, bytes) = (&self.feature, &self.key, self.value.len());
        write!(f, "KeptOfFeature({feature} {key}, {bytes} bytes)")
    }
}

/// One thing that a feature has kept sealed.
#[derive(Clone, PartialEq, Eq)]
pub struct SealedOfFeature {
    /// The feature.
    pub feature: String,
    /// What the feature calls it.
    pub key: String,
    /// The computer that it's about.
    pub computer: Option<ComputerKey>,
    /// The thing. `None` when the seal is broken: then it's lost, and only that it was there is known.
    pub value: Option<Zeroizing<Vec<u8>>>,
}

/// Without the value.
impl fmt::Debug for SealedOfFeature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = match self.value {
            Some(_) => "",
            None => ", the seal is broken",
        };
        write!(f, "SealedOfFeature({} {}{state})", self.feature, self.key)
    }
}

impl Sent {
    /// Keeps something sealed, for longer than one version of the app. The key must be [open](crate::KeyState::Open).
    pub fn seal_for_a_feature(&self, kept: &KeptOfFeature) -> Result<(), Error> {
        let row = row(&kept.feature, &kept.key);
        let sealed = self.with_key(|key| key.seal(&place(&row), &kept.value))?;
        self.write(|transaction| {
            transaction.execute(
                "REPLACE INTO sealed_for_features (feature, key, computer, value) VALUES (?1, ?2, ?3, ?4)",
                params![
                    kept.feature,
                    kept.key,
                    kept.computer.as_ref().map(|computer| computer.as_str()),
                    sealed
                ],
            )?;
            Ok(())
        })
    }

    /// Deletes what a feature has kept sealed under this key. It needs no key of the store.
    pub fn drop_sealed_for_a_feature(&self, feature: &str, key: &str) -> Result<(), Error> {
        self.write(|transaction| {
            let query = "DELETE FROM sealed_for_features WHERE feature = ?1 AND key = ?2";
            transaction.execute(query, [feature, key])?;
            Ok(())
        })
    }

    /// Everything that the features have kept sealed. To be asked at each start, once the key is [open](crate::KeyState::Open).
    pub fn sealed_for_features(&self) -> Result<Vec<SealedOfFeature>, Error> {
        self.with_key(|open| {
            let lines = self.file.read(|connection| {
                let query =
                    "SELECT feature, key, computer, value FROM sealed_for_features ORDER BY rowid";
                let mut statement = connection.prepare(query)?;
                let lines = statement.query_map([], |line| {
                    let computer = line.get::<_, Option<String>>(2)?.map(Into::into);
                    let sealed: Vec<u8> = line.get(3)?;
                    Ok((line.get(0)?, line.get(1)?, computer, sealed))
                })?;
                Ok(lines.collect::<Result<Vec<(String, String, _, _)>, _>>()?)
            })?;
            let kept = |(feature, key, computer, sealed): (String, String, _, Vec<u8>)| {
                let value = open.open(&place(&row(&feature, &key)), &sealed).ok();
                SealedOfFeature {
                    feature,
                    key,
                    computer,
                    value,
                }
            };
            Ok(lines.into_iter().map(kept).collect())
        })
    }

    /// Keeps something for longer than one version of the app. It needs no key.
    pub fn keep_for_a_feature(&self, kept: &KeptOfFeature) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "REPLACE INTO kept_for_features (feature, key, computer, value) VALUES (?1, ?2, ?3, ?4)",
                params![
                    kept.feature,
                    kept.key,
                    kept.computer.as_ref().map(|computer| computer.as_str()),
                    kept.value
                ],
            )?;
            Ok(())
        })
    }

    /// Deletes what a feature has kept under this key.
    pub fn drop_for_a_feature(&self, feature: &str, key: &str) -> Result<(), Error> {
        self.write(|transaction| {
            let query = "DELETE FROM kept_for_features WHERE feature = ?1 AND key = ?2";
            transaction.execute(query, [feature, key])?;
            Ok(())
        })
    }

    /// Everything that the features have kept here. It's little, so it's read at the start.
    pub fn kept_for_features(&self) -> Result<Vec<KeptOfFeature>, Error> {
        self.file.read(|connection| {
            let query =
                "SELECT feature, key, computer, value FROM kept_for_features ORDER BY rowid";
            let mut statement = connection.prepare(query)?;
            let rows = statement.query_map([], |row| {
                Ok(KeptOfFeature {
                    feature: row.get(0)?,
                    key: row.get(1)?,
                    computer: row.get::<_, Option<String>>(2)?.map(Into::into),
                    value: row.get(3)?,
                })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }
}

/// Old versions kept all deposit attempts under this key. Don't load that value into the app again.
pub(crate) fn has_old_savings(connection: &Connection) -> Result<bool, Error> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM kept_for_features WHERE feature = 'secrets' AND key = 'savings')",
        [],
        |row| row.get(0),
    )?)
}

pub(crate) fn drop_old_savings(transaction: &Transaction) -> Result<(), Error> {
    transaction.execute(
        "DELETE FROM kept_for_features WHERE feature = 'secrets' AND key = 'savings'",
        [],
    )?;
    Ok(())
}

/// Deletes what is about these computers.
pub(crate) fn forget(transaction: &Transaction, computers: &[ComputerKey]) -> Result<(), Error> {
    for computer in computers {
        let query = "DELETE FROM kept_for_features WHERE computer = ?1";
        transaction.execute(query, [computer.as_str()])?;
        let query = "DELETE FROM sealed_for_features WHERE computer = ?1";
        transaction.execute(query, [computer.as_str()])?;
    }
    Ok(())
}

/// The feature stands before the key, because only the key can have a blank in it.
fn row(feature: &str, key: &str) -> String {
    format!("{feature} {key}")
}

fn place(row: &str) -> Place<'_> {
    Place {
        table: "sealed_for_features",
        column: "value",
        row,
    }
}
