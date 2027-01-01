//! Which commands may have gone out, and what became of them.

use std::fmt;

use phone_merge::{ComputerKey, Millis};
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

use crate::error::Error;
use crate::sent::{Sent, Waiting, lock};

/// How long a reply is kept after the end of its command, in milliseconds. The app asks for it again only right after a
/// new start.
const REPLIES_ARE_KEPT: Millis = 24 * 60 * 60 * 1000;

/// A command that is about to go out.
#[derive(Clone, Copy, Debug)]
pub struct NewCommand<'a> {
    /// The random number that the app has given it, as text.
    pub id: &'a str,
    /// What it does. The app makes a sentence of it for a command whose end nobody knows.
    pub kind: &'a str,
    /// The computer it goes to, if it goes to one.
    pub computer: Option<&'a ComputerKey>,
    /// The time of day.
    pub at: Millis,
}

/// What [`Sent::start_command`] has found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start {
    /// Its line is on the storage now. It may go out.
    First,
    /// It has a line from before, so it may have gone out already. It must not simply go out again.
    Again(Known),
}

/// What is known of a command that has a line.
#[derive(Clone, PartialEq, Eq)]
pub enum Known {
    /// It may have arrived. Nobody has said what became of it.
    Started,
    /// It has ended with this reply, as it was given to [`Sent::end_command`].
    Ended(Vec<u8>),
}

/// Without the reply, which can hold the words of a person.
impl fmt::Debug for Known {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Started => f.write_str("Started"),
            Self::Ended(reply) => write!(f, "Ended({} bytes)", reply.len()),
        }
    }
}

/// A command that may have gone out and has no reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unfinished {
    /// Its id.
    pub id: String,
    /// What it does.
    pub kind: String,
    /// The computer it went to.
    pub computer: Option<ComputerKey>,
    /// When it was started, in Unix milliseconds.
    pub started_at: Millis,
}

/// The end of a command that isn't on the storage yet.
#[derive(Clone)]
pub(crate) struct WaitingEnd {
    id: String,
    reply: Vec<u8>,
    at: Millis,
}

impl WaitingEnd {
    pub fn write(&self, transaction: &Transaction) -> Result<(), Error> {
        // The first end is the one that the app has got.
        transaction.execute(
            "UPDATE commands SET reply = ?2, ended_at = ?3 WHERE id = ?1 AND reply IS NULL",
            params![self.id, self.reply, self.at],
        )?;
        Ok(())
    }
}

impl Sent {
    /// Writes down that a command is about to go out. **Not one byte of it may leave before this has returned
    /// [`Start::First`]**, or a crash could make it go out twice.
    ///
    /// A command that waits for a connection isn't started yet.
    pub fn start_command(&self, command: &NewCommand<'_>) -> Result<Start, Error> {
        self.start_with(command, |_| Ok(()))
    }

    /// The same, with something that has to be there together with the line.
    pub(crate) fn start_with(
        &self,
        command: &NewCommand<'_>,
        also: impl Fn(&Transaction) -> Result<(), Error>,
    ) -> Result<Start, Error> {
        if let Some(known) = self.command(command.id)? {
            return Ok(Start::Again(known));
        }
        self.write(|transaction| {
            if let Some(known) = read(transaction, command.id)? {
                return Ok(Start::Again(known));
            }
            // This write comes anyway, so tidying up costs nothing here.
            transaction.execute(
                "DELETE FROM commands WHERE ended_at < ?1",
                [command.at.saturating_sub(REPLIES_ARE_KEPT)],
            )?;
            transaction.execute(
                "INSERT INTO commands (id, kind, computer, started_at) VALUES (?1, ?2, ?3, ?4)",
                params![
                    command.id,
                    command.kind,
                    command.computer.map(ComputerKey::as_str),
                    command.at
                ],
            )?;
            also(transaction)?;
            Ok(Start::First)
        })
    }

    /// Notes the reply to a command. **It isn't on the storage yet when this returns.** It goes along with the next
    /// write that comes anyway, and the caller calls [`write_waiting`](Self::write_waiting) after a second at the latest.
    /// When the app ends before that, the command counts as [`Known::Started`].
    ///
    /// The first reply stays. A command that was never started has no line, and gets none.
    pub fn end_command(&self, id: &str, reply: &[u8], at: Millis) {
        lock(&self.waiting).push(Waiting::End(WaitingEnd {
            id: id.into(),
            reply: reply.into(),
            at,
        }));
    }

    /// Writes the ends of commands and the [owed](Self::owe) things that still wait for a write. Without any, it writes
    /// nothing.
    pub fn write_waiting(&self) -> Result<(), Error> {
        if lock(&self.waiting).is_empty() {
            return Ok(());
        }
        self.write(|_| Ok(()))
    }

    /// What is known of a command. `None` means that surely nothing of it has gone out.
    pub fn command(&self, id: &str) -> Result<Option<Known>, Error> {
        // First the ones that wait: an end is taken from there only once it's in the file.
        let waiting = (lock(&self.waiting).iter().filter_map(Waiting::end))
            .find(|end| end.id == id)
            .map(|end| end.reply.clone());
        let known = self.file.read(|connection| read(connection, id))?;
        Ok(match (known, waiting) {
            (Some(Known::Started), Some(reply)) => Some(Known::Ended(reply)),
            (known, _) => known,
        })
    }

    /// The commands whose reply is known although their line doesn't have it yet.
    pub(crate) fn ended_commands(&self) -> Vec<String> {
        (lock(&self.waiting).iter().filter_map(Waiting::end))
            .map(|end| end.id.clone())
            .collect()
    }

    /// The commands that may have gone out and have no reply, the oldest first. Before `sent.db` is given up, the person
    /// has to hear of them, because nobody can find out afterwards what became of them.
    pub fn unfinished_commands(&self) -> Result<Vec<Unfinished>, Error> {
        let ended = self.ended_commands();
        self.file.read(|connection| {
            let mut statement = connection.prepare(
                "SELECT id, kind, computer, started_at FROM commands WHERE reply IS NULL
                 ORDER BY started_at, rowid",
            )?;
            let mut rows = statement.query([])?;
            let mut unfinished = Vec::new();
            while let Some(row) = rows.next()? {
                let id: String = row.get(0)?;
                if !ended.contains(&id) {
                    unfinished.push(Unfinished {
                        id,
                        kind: row.get(1)?,
                        computer: row.get::<_, Option<String>>(2)?.map(Into::into),
                        started_at: row.get(3)?,
                    });
                }
            }
            Ok(unfinished)
        })
    }
}

fn read(connection: &Connection, id: &str) -> Result<Option<Known>, Error> {
    let reply = connection
        .query_row("SELECT reply FROM commands WHERE id = ?1", [id], |row| {
            row.get::<_, Option<Vec<u8>>>(0)
        })
        .optional()?;
    Ok(reply.map(|reply| reply.map_or(Known::Started, Known::Ended)))
}
