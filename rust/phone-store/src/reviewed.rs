//! What the removal of a computer would throw away, so that nothing goes that the person hasn't read about.

use std::fmt;

use fed_core::identity::PublicKey;
use rusqlite::{Connection, types::ValueRef};
use sha2::{Digest as _, Sha256};

use crate::error::Error;

/// Stands for everything that the phone keeps for one computer and would lose with it. Two are equal when nothing has joined, gone or
/// changed in between. It says nothing about what that is.
#[derive(Clone, PartialEq, Eq)]
pub struct LossMark([u8; 32]);

/// The digest stays out of every record, because it's made from the person's words.
impl fmt::Debug for LossMark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LossMark(..)")
    }
}

/// Every table with something of the person's for one computer, `?1`. Not the place of the cursor or the time of a draft, which are no
/// words, and not the outbox: its lines don't say for whom they are, and whoever removes a computer knows them.
const KEPT: &[&str] = &[
    "SELECT kind, id, text, answers, urgent FROM drafts WHERE computer = ?1 ORDER BY kind, id",
    "SELECT question, content FROM answers WHERE computer = ?1 ORDER BY question",
    "SELECT document, fonso, record FROM notes WHERE computer = ?1 ORDER BY document",
    "SELECT files.id, files.kind, files.owner FROM message_files AS files
     WHERE EXISTS (SELECT 1 FROM drafts
                   WHERE drafts.kind = files.kind AND drafts.id = files.owner AND drafts.computer = ?1)
        OR files.kind IN ('answer', 'back')
           AND EXISTS (SELECT 1 FROM answers WHERE question = files.owner AND computer = ?1)
     ORDER BY files.id",
    "SELECT computer, card, round, content FROM vault_answers WHERE computer = ?1 OR vault = ?1
     ORDER BY computer, card, round",
    "SELECT key, content FROM signed_records WHERE computer = ?1 ORDER BY key",
    "SELECT key, content FROM hires WHERE computer = ?1 ORDER BY key",
];

/// `ended` are the commands whose reply is known although their line doesn't have it yet.
pub(crate) fn mark(
    connection: &Connection,
    computer: PublicKey,
    ended: &[String],
) -> Result<LossMark, Error> {
    let key = computer.to_hex();
    let mut all = Sha256::new();
    for query in KEPT {
        let mut statement = connection.prepare(query)?;
        let columns = statement.column_count();
        let mut rows = statement.query([&key])?;
        while let Some(row) = rows.next()? {
            for column in 0..columns {
                add(&mut all, row.get_ref(column)?);
            }
        }
        // So that the last row of one table can't stand for the first one of the next.
        all.update([0xFF]);
    }
    let query = "SELECT id FROM commands WHERE computer = ?1 AND reply IS NULL ORDER BY id";
    let mut statement = connection.prepare(query)?;
    let mut rows = statement.query([&key])?;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        if !ended.contains(&id) {
            add(&mut all, ValueRef::Text(id.as_bytes()));
        }
    }
    Ok(LossMark(all.finalize().into()))
}

/// Each value with its kind and its length, so that two neighbors can't be read as one.
fn add(all: &mut Sha256, value: ValueRef<'_>) {
    let mut part = |kind: u8, bytes: &[u8]| {
        all.update([kind]);
        all.update((bytes.len() as u64).to_le_bytes());
        all.update(bytes);
    };
    match value {
        ValueRef::Null => part(0, &[]),
        ValueRef::Integer(number) => part(1, &number.to_le_bytes()),
        ValueRef::Real(number) => part(2, &number.to_le_bytes()),
        ValueRef::Text(text) => part(3, text),
        ValueRef::Blob(bytes) => part(4, bytes),
    }
}
