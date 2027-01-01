//! Durable, phone-wide run limits and the signed-in account's sealed addition.

use std::fmt;

use phone_merge::Millis;
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};
use zeroize::Zeroizing;

use super::{LibraryStore, account::Account};
use crate::error::Error;
use crate::seal::{OpenKey, Place};

const HOUR: Millis = 60 * 60 * 1_000;
const DAY: Millis = 24 * HOUR;

/// Only `Started` permits a message for this run to leave the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddRunStart {
    /// The run is committed to storage.
    Started,
    /// This random run was already attempted, regardless of how its code was entered.
    AlreadyTried,
    /// The run was not started because a rolling limit is still in effect.
    Limited {
        /// How long until both limits clear, as of the caller's clock reading.
        retry_after_ms: Millis,
    },
}

/// What ended a recorded run. An unfinished run counts the same as one without a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddRunOutcome {
    /// A valid message 2 proved the exchange, so this run no longer counts against the limit.
    Good,
    /// The attempt ended without a valid exchange.
    WithoutResult,
}

/// An opaque record whose phase and revision are authenticated along with its bytes.
pub struct CurrentAdd {
    /// The caller's phase.
    pub phase: u32,
    /// The revision that guards a later update or deletion.
    pub revision: i64,
    /// The caller's opened bytes, wiped when this record is dropped.
    pub content: Zeroizing<Vec<u8>>,
}

impl fmt::Debug for CurrentAdd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CurrentAdd")
            .field("phase", &self.phase)
            .field("revision", &self.revision)
            .finish_non_exhaustive()
    }
}

/// Result of comparing and replacing the account's addition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddWrite {
    /// A row was written and now has this revision.
    Written(i64),
    /// The comparison succeeded and no row remains.
    Deleted,
    /// Nothing changed because the caller did not hold the current revision.
    Conflict,
}

impl LibraryStore {
    /// Counts and starts a run in the same transaction. The digest identifies the random run in
    /// message 0, not the digits or the way the person entered the code.
    pub fn begin_add_run(&self, digest: &[u8; 32], now: Millis) -> Result<AddRunStart, Error> {
        self.add_scope()?;
        self.sent
            .write_isolated(|transaction| Self::start_run(transaction, digest, now))
    }

    /// Begin a phone-wide run only if the expected account still owns the file.
    pub fn begin_account_add_run(
        &self,
        account: &str,
        digest: &[u8; 32],
        now: Millis,
    ) -> Result<AddRunStart, Error> {
        self.add_scope()?;
        self.sent.with_key(|key| {
            self.sent.write_isolated(|transaction| {
                check_account(transaction, key, account)?;
                Self::start_run(transaction, digest, now)
            })
        })
    }

    fn start_run(
        transaction: &Transaction,
        digest: &[u8; 32],
        now: Millis,
    ) -> Result<AddRunStart, Error> {
        let tried: bool = transaction.query_row(
            "SELECT EXISTS (SELECT 1 FROM add_runs WHERE digest = ?1)",
            [digest],
            |row| row.get(0),
        )?;
        if tried {
            return Ok(AddRunStart::AlreadyTried);
        }
        let remaining = |offset: i64, window: Millis| -> Result<Millis, Error> {
            let at: Option<Millis> = transaction
                .query_row(
                    "SELECT started_at FROM add_runs WHERE outcome <> 1
                         ORDER BY started_at DESC LIMIT 1 OFFSET ?1",
                    [offset],
                    |row| row.get(0),
                )
                .optional()?;
            // Future starts are no older than a start at the caller's current time.
            Ok(at
                .map_or(0, |at| window - now.saturating_sub(at.min(now)))
                .max(0))
        };
        let retry_after_ms = remaining(9, HOUR)?.max(remaining(29, DAY)?);
        if retry_after_ms > 0 {
            return Ok(AddRunStart::Limited { retry_after_ms });
        }
        transaction.execute(
            "INSERT INTO add_runs (digest, started_at, outcome) VALUES (?1, ?2, 0)",
            params![digest, now],
        )?;
        Ok(AddRunStart::Started)
    }

    /// Finishes a started run. A delayed or repeated result cannot change a finished one.
    pub fn finish_add_run(&self, digest: &[u8; 32], outcome: AddRunOutcome) -> Result<bool, Error> {
        self.add_scope()?;
        self.sent
            .write_isolated(|transaction| Self::finish_run(transaction, digest, outcome))
    }

    /// Finish a run whose result belongs to this signed-in account.
    pub fn finish_account_add_run(
        &self,
        account: &str,
        digest: &[u8; 32],
        outcome: AddRunOutcome,
    ) -> Result<bool, Error> {
        self.add_scope()?;
        self.sent.with_key(|key| {
            self.sent.write_isolated(|transaction| {
                check_account(transaction, key, account)?;
                Self::finish_run(transaction, digest, outcome)
            })
        })
    }

    fn finish_run(
        transaction: &Transaction,
        digest: &[u8; 32],
        outcome: AddRunOutcome,
    ) -> Result<bool, Error> {
        let outcome = match outcome {
            AddRunOutcome::Good => 1,
            AddRunOutcome::WithoutResult => 2,
        };
        Ok(transaction.execute(
            "UPDATE add_runs SET outcome = ?2 WHERE digest = ?1 AND outcome = 0",
            params![digest, outcome],
        )? == 1)
    }

    /// Reads the single addition only while its account is still signed in.
    pub fn read_current_add(&self, account: &str) -> Result<Option<CurrentAdd>, Error> {
        self.add_scope()?;
        self.sent.with_key(|key| {
            self.sent.file.read(|connection| {
                check_account(connection, key, account)?;
                read_current(connection, key, account)
            })
        })
    }

    /// Writes or deletes the single addition in a durable transaction.
    pub fn write_current_add(
        &self,
        account: &str,
        value: Option<(u32, &[u8])>,
    ) -> Result<(), Error> {
        self.change_current_add(account, None, value).map(|_| ())
    }

    /// Writes or deletes only if the stored revision still matches. `None` expects no row.
    pub fn compare_current_add(
        &self,
        account: &str,
        expected: Option<i64>,
        value: Option<(u32, &[u8])>,
    ) -> Result<AddWrite, Error> {
        self.change_current_add(account, Some(expected), value)
    }

    fn change_current_add(
        &self,
        account: &str,
        expected: Option<Option<i64>>,
        value: Option<(u32, &[u8])>,
    ) -> Result<AddWrite, Error> {
        self.add_scope()?;
        self.sent.with_key(|key| {
            self.sent.write_isolated(|transaction| {
                check_account(transaction, key, account)?;
                let current = read_current(transaction, key, account)?;
                if expected.is_some_and(|revision| current.as_ref().map(|row| row.revision) != revision) {
                    return Ok(AddWrite::Conflict);
                }
                if let Some((phase, bytes)) = value {
                    let revision: i64 = transaction.query_row(
                        "UPDATE last_add_revision SET revision = revision + 1 WHERE id = 1 RETURNING revision",
                        [],
                        |row| row.get(0),
                    )?;
                    let sealed = key.seal(&place(&binding(account, phase, revision)), bytes)?;
                    transaction.execute(
                        "INSERT INTO current_add (id, account, phase, revision, content) VALUES (1, ?1, ?2, ?3, ?4)
                         ON CONFLICT(id) DO UPDATE SET phase = excluded.phase, revision = excluded.revision, content = excluded.content",
                        params![account, phase, revision, sealed],
                    )?;
                    return Ok(AddWrite::Written(revision));
                }
                if current.is_some() {
                    transaction.execute("DELETE FROM current_add WHERE id = 1", [])?;
                }
                Ok(AddWrite::Deleted)
            })
        })
    }

    pub(super) fn add_scope(&self) -> Result<(), Error> {
        if self.is_of_a_demo {
            return Err(Error::System(
                "computer additions aren't kept in a demo".into(),
            ));
        }
        Ok(())
    }
}

pub(super) fn check_account(
    connection: &Connection,
    key: &OpenKey,
    account: &str,
) -> Result<(), Error> {
    if !account.is_empty()
        && Account::read(connection, key)?.is_some_and(|kept| kept.account == account)
    {
        Ok(())
    } else {
        Err(Error::System(
            "the computer addition account isn't signed in".into(),
        ))
    }
}

fn read_current(
    connection: &Connection,
    key: &OpenKey,
    account: &str,
) -> Result<Option<CurrentAdd>, Error> {
    let saved: Option<(String, u32, i64, Vec<u8>)> = connection
        .query_row(
            "SELECT account, phase, revision, content FROM current_add WHERE id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;
    let Some((owner, phase, revision, sealed)) = saved else {
        return Ok(None);
    };
    if owner != account {
        return Err(Error::SealBroken);
    }
    let content = key.open(&place(&binding(account, phase, revision)), &sealed)?;
    Ok(Some(CurrentAdd {
        phase,
        revision,
        content,
    }))
}

fn binding(account: &str, phase: u32, revision: i64) -> String {
    // Neither changing the account nor advancing the phase or revision can authorize old bytes.
    format!("{account}|{phase}|{revision}")
}

fn place(binding: &str) -> Place<'_> {
    Place {
        table: "current_add",
        column: "content",
        row: binding,
    }
}

/// Run digests belong to the phone and survive replacement of otherwise readable stores.
pub(crate) struct AddRunRow {
    digest: Vec<u8>,
    started_at: Millis,
    outcome: i64,
}

impl AddRunRow {
    pub(crate) fn read_for_new_file(connection: &Connection) -> Result<Vec<Self>, Error> {
        let mut read = connection.prepare("SELECT digest, started_at, outcome FROM add_runs")?;
        let rows = read.query_map([], |row| {
            Ok(Self {
                digest: row.get(0)?,
                started_at: row.get(1)?,
                outcome: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub(crate) fn insert(&self, connection: &Connection) -> Result<(), Error> {
        connection.execute(
            "INSERT INTO add_runs (digest, started_at, outcome) VALUES (?1, ?2, ?3)",
            params![self.digest, self.started_at, self.outcome],
        )?;
        Ok(())
    }
}
