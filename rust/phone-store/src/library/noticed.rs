//! What this phone keeps about additions that it reads in the account's list: what the person has decided, and up to where the list was read.

use std::fmt;

use phone_merge::Millis;
use rusqlite::{OptionalExtension as _, Transaction, params};
use zeroize::Zeroizing;

use super::{LibraryStore, account::Account, adding::check_account};
use crate::error::Error;
use crate::seal::Place;

/// Everything that is kept for the signed-in account.
#[derive(Default)]
pub struct NoticedAdditions {
    /// The caller's bytes, by request.
    pub additions: Vec<(String, Zeroizing<Vec<u8>>)>,
    /// When the phone joined the account, by its own clock. `None` if an older version of the app has signed it in.
    pub joined_at: Option<Millis>,
    /// What was kept with [`LibraryStore::keep_additions_read`].
    pub since: Option<Millis>,
    /// How many marks there were so far.
    pub marks: i64,
    /// The last one that came before a reading of the list.
    pub answered: i64,
}

impl fmt::Debug for NoticedAdditions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NoticedAdditions")
            .field("additions", &self.additions.len())
            .field("marks", &self.marks)
            .field("answered", &self.answered)
            .finish_non_exhaustive()
    }
}

/// Finished bytes about one addition, for the transaction that ends a pairing. See [`ForSent::with_addition`](crate::ForSent::with_addition).
#[derive(Clone, PartialEq)]
pub struct SealedAddition {
    request: String,
    account: String,
    content: Vec<u8>,
}

impl fmt::Debug for SealedAddition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SealedAddition(..)")
    }
}

impl SealedAddition {
    pub(crate) fn write(&self, transaction: &Transaction) -> Result<(), Error> {
        transaction.execute(
            "INSERT INTO noticed_additions (request, account, content) VALUES (?1, ?2, ?3)
             ON CONFLICT (request) DO UPDATE SET account = excluded.account, content = excluded.content",
            params![self.request, self.account, self.content],
        )?;
        Ok(())
    }
}

impl LibraryStore {
    /// Reads everything. What can't be opened any more is left out: then the list says anew what there is.
    pub fn noticed_additions(&self, account: &str) -> Result<NoticedAdditions, Error> {
        self.sent.with_key(|key| {
            self.sent.file.read(|connection| {
                check_account(connection, key, account)?;
                let read = "SELECT joined_at, since, marks, answered FROM additions_read WHERE account = ?1";
                let kept = connection.query_row(read, [account], |row| {
                    Ok(NoticedAdditions {
                        additions: Vec::new(),
                        joined_at: row.get(0)?,
                        since: row.get(1)?,
                        marks: row.get(2)?,
                        answered: row.get(3)?,
                    })
                });
                let mut kept = kept.optional()?.unwrap_or_default();
                let query = "SELECT request, content FROM noticed_additions WHERE account = ?1 ORDER BY request";
                let mut statement = connection.prepare(query)?;
                let mut rows = statement.query([account])?;
                while let Some(row) = rows.next()? {
                    let (request, sealed): (String, Vec<u8>) = (row.get(0)?, row.get(1)?);
                    let binding = binding(account, &request);
                    if let Ok(content) = key.open(&place(&binding), &sealed) {
                        kept.additions.push((request, content));
                    }
                }
                Ok(kept)
            })
        })
    }

    /// Seals bytes about one addition, and writes nothing yet.
    pub fn seal_addition(
        &self,
        account: &str,
        request: &str,
        content: &[u8],
    ) -> Result<SealedAddition, Error> {
        self.add_scope()?;
        self.sent.with_key(|key| {
            self.sent
                .file
                .read(|connection| check_account(connection, key, account))?;
            Ok(SealedAddition {
                request: request.to_owned(),
                account: account.to_owned(),
                content: key.seal(&place(&binding(account, request)), content)?,
            })
        })
    }

    /// Keeps the bytes in place of those from before, or deletes them.
    pub fn keep_addition(
        &self,
        account: &str,
        request: &str,
        content: Option<&[u8]>,
    ) -> Result<(), Error> {
        let Some(content) = content else {
            return self.sent.write_isolated(|transaction| {
                transaction.execute(
                    "DELETE FROM noticed_additions WHERE request = ?1 AND account = ?2",
                    [request, account],
                )?;
                Ok(())
            });
        };
        let sealed = self.seal_addition(account, request, content)?;
        self.sent.with_key(|key| {
            self.sent.write_isolated(|transaction| {
                check_account(transaction, key, account)?;
                sealed.write(transaction)
            })
        })
    }

    /// The service has said that the list has changed. The mark stays until a reading that has begun after it is kept with
    /// [`keep_additions_read`](Self::keep_additions_read). Gives how many marks there were so far.
    pub fn mark_additions(&self) -> Result<i64, Error> {
        self.add_scope()?;
        self.sent.with_key(|key| {
            self.sent.write_isolated(|transaction| {
                let account = Account::read(transaction, key)?
                    .ok_or_else(|| Error::System("nobody is signed in".into()))?;
                Ok(transaction.query_row(
                    "INSERT INTO additions_read (id, account, marks) VALUES (1, ?1, 1)
                     ON CONFLICT (id) DO UPDATE SET marks = marks + 1
                     RETURNING marks",
                    [&account.account],
                    |row| row.get(0),
                )?)
            })
        })
    }

    /// The list was read. Additions up to `since` are older than the phone, and the first `marks` marks are answered.
    pub fn keep_additions_read(
        &self,
        account: &str,
        since: Millis,
        marks: i64,
    ) -> Result<(), Error> {
        self.add_scope()?;
        self.sent.with_key(|key| {
            self.sent.write_isolated(|transaction| {
                check_account(transaction, key, account)?;
                transaction.execute(
                    "INSERT INTO additions_read (id, account, since, marks, answered) VALUES (1, ?1, ?2, ?3, ?3)
                     ON CONFLICT (id) DO UPDATE SET since = excluded.since, answered = max(answered, min(marks, excluded.answered))",
                    params![account, since, marks],
                )?;
                Ok(())
            })
        })
    }
}

/// A phone that joins an account knows nothing of an earlier one, and remembers when it came. Signing in once more to the same one changes
/// nothing.
pub(super) fn joins(transaction: &Transaction, account: &str, now: Millis) -> Result<(), Error> {
    transaction.execute(
        "DELETE FROM noticed_additions WHERE account <> ?1",
        [account],
    )?;
    transaction.execute("DELETE FROM additions_read WHERE account <> ?1", [account])?;
    transaction.execute(
        "INSERT INTO additions_read (id, account, joined_at) VALUES (1, ?1, ?2) ON CONFLICT (id) DO NOTHING",
        params![account, now],
    )?;
    Ok(())
}

fn binding(account: &str, request: &str) -> String {
    format!("{account}|{request}")
}

fn place(binding: &str) -> Place<'_> {
    Place {
        table: "noticed_additions",
        column: "content",
        row: binding,
    }
}
