//! One sealed checklist collection for the signed-in account, independent of pairing.

use rusqlite::{Connection, OptionalExtension as _, params};
use zeroize::Zeroizing;

use super::{LibraryStore, account::Account};
use crate::error::Error;
use crate::seal::{OpenKey, Place};

impl LibraryStore {
    /// Reads the current account's opaque collection. Only a verified absence returns `None`.
    pub fn read_checklists(&self, expected_account: &str) -> Result<Option<Vec<u8>>, Error> {
        self.check_checklist_scope(expected_account)?;
        self.sent.with_key(|key| {
            self.sent.file.read(|connection| {
                // The reader holds one snapshot, so a sign-in cannot separate the two SELECTs.
                check_account(connection, key, expected_account)?;
                let content = read_collection(connection, key, expected_account)?;
                Ok(content.map(|mut bytes| std::mem::take(&mut *bytes)))
            })
        })
    }

    /// Replaces the current account's collection, or deletes it when `content` is `None`.
    /// A collection that can't be authenticated is never silently replaced or deleted.
    pub fn write_checklists(
        &self,
        expected_account: &str,
        content: Option<&[u8]>,
    ) -> Result<(), Error> {
        self.check_checklist_scope(expected_account)?;
        if content.is_some_and(<[u8]>::is_empty) {
            return Err(Error::System(
                "a checklist collection can't be empty".into(),
            ));
        }
        self.sent.with_key(|key| {
            self.sent.write(|transaction| {
                check_account(transaction, key, expected_account)?;
                let exists = read_collection(transaction, key, expected_account)?.is_some();
                if let Some(content) = content {
                    let sealed = key.seal(&place(expected_account), content)?;
                    transaction.execute(
                        "INSERT INTO checklists (id, account, content) VALUES (1, ?1, ?2)
                         ON CONFLICT(id) DO UPDATE SET content = excluded.content",
                        params![expected_account, sealed],
                    )?;
                } else if exists {
                    transaction.execute("DELETE FROM checklists WHERE id = 1", [])?;
                }
                Ok(())
            })
        })
    }

    fn check_checklist_scope(&self, expected_account: &str) -> Result<(), Error> {
        if self.is_of_a_demo || expected_account.is_empty() {
            return Err(Error::System(
                "there is no account scope for checklists".into(),
            ));
        }
        Ok(())
    }
}

fn check_account(connection: &Connection, key: &OpenKey, expected: &str) -> Result<(), Error> {
    if Account::read(connection, key)?.is_some_and(|account| account.account == expected) {
        Ok(())
    } else {
        Err(Error::System(
            "the checklist account isn't signed in".into(),
        ))
    }
}

fn read_collection(
    connection: &Connection,
    key: &OpenKey,
    expected: &str,
) -> Result<Option<Zeroizing<Vec<u8>>>, Error> {
    let saved: Option<(String, Vec<u8>)> = connection
        .query_row(
            "SELECT account, content FROM checklists WHERE id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((account, sealed)) = saved else {
        return Ok(None);
    };
    if account != expected {
        return Err(Error::SealBroken);
    }
    let bytes = key.open(&place(expected), &sealed)?;
    if bytes.is_empty() {
        return Err(Error::SealBroken);
    }
    Ok(Some(bytes))
}

fn place(account: &str) -> Place<'_> {
    // The row's account is visible for sign-in cleanup, but editing it can't transfer the seal.
    Place {
        table: "checklists",
        column: "content",
        row: account,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_an_authenticated_empty_collection_is_corrupt() {
        let database = Connection::open_in_memory().unwrap();
        database
            .execute_batch(include_str!("../sent-4.sql"))
            .unwrap();
        let account = "fixture-account";
        let key = OpenKey::random().unwrap();
        let content = key.seal(&place(account), b"").unwrap();
        database
            .execute(
                "INSERT INTO checklists (id, account, content) VALUES (1, ?1, ?2)",
                params![account, content],
            )
            .unwrap();
        assert!(matches!(
            read_collection(&database, &key, account),
            Err(Error::SealBroken)
        ));
    }
}
