//! What the person has sent and what may not have arrived yet, in the form of the outbox.

use std::fmt;

use phone_merge::{ComputerKey, Millis};
use phone_voice::Spoken;
use rusqlite::{OptionalExtension as _, Transaction, params};

use crate::error::Error;
use crate::files::{self, SharedFile};
use crate::sent::Sent;
use crate::share;
use crate::speech;
use crate::words::{Draft, Field, change_draft, draft_in, end_draft, is_written_over, units};

/// One change of what is kept of a message.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutboxChange<'a> {
    /// The first record of a message. The words that stood in the field are in it, so the draft ends.
    Begin {
        /// The message.
        id: &'a str,
        /// What is kept of it.
        record: &'a [u8],
        /// The field that it was written in. `None` when it wasn't written in a field, because it takes the place of
        /// another message.
        field: Option<&'a Field>,
        /// The [edition](Draft::edition) of the draft that the words of the message are. When the app itself has changed the draft
        /// since then, nothing is written: [`Error::OldEdition`]. Otherwise words would be gone that nobody has sent.
        edition: u32,
        /// The words of the message. By them it's found out which of them were spoken. A message in the place of another one has that
        /// from the other one.
        text: &'a str,
        /// Its files, in their order. Exactly these go from the draft to the message, or from the other message. If one of
        /// them isn't there, nothing is written. A file that the draft has besides stays in the field.
        files: &'a [&'a str],
        /// The message that it takes the place of. Its files belong to this one from here on.
        from: Option<&'a str>,
        /// To whom the person writes with it. `None` for one that takes the place of another message.
        written: Option<Written<'a>>,
    },
    /// The first record of a message from another store. Its files must already be staged; no draft ends.
    TakeIn {
        /// The message.
        id: &'a str,
        /// The id the source used to stage the files, which may have been taken in the outbox.
        brought: &'a str,
        /// What is kept of it.
        record: &'a [u8],
        /// The files that become the message's, in their order.
        files: &'a [&'a str],
    },
    /// The first record of a message that is one of a share. The draft for whom it's written stays as it is.
    ///
    /// If one of the files isn't in the share, nothing is written. All messages of a share begin in the same write, and an
    /// [`IsShared`](Self::IsShared) ends it.
    BeginShared {
        /// The message.
        id: &'a str,
        /// What is kept of it.
        record: &'a [u8],
        /// The number of the share.
        share: &'a str,
        /// Its files, in their order.
        files: &'a [SharedFile<'a>],
        /// To whom the person writes with it.
        written: Written<'a>,
    },
    /// The person has sent this share, and all its messages are in this write. It has no files of its own any more.
    ///
    /// If it was sent before, nothing is written: a share goes once.
    IsShared {
        /// The number of the share.
        share: &'a str,
        /// To whom it went, in the caller's form. Without a word of the share.
        sent: &'a str,
        /// The time of day.
        at: Millis,
    },
    /// A new record in the place of the last one.
    Keep {
        /// The message.
        id: &'a str,
        /// What is kept of it.
        record: &'a [u8],
    },
    /// A new record in the place of the last one, and only the id is left in it. The lines of its files go, too, see
    /// [`Sent::freed_files`].
    Bare {
        /// The message.
        id: &'a str,
        /// What is kept of it.
        record: &'a [u8],
    },
    /// A new record in the place of the last one, and the words and the files go back to the field.
    ///
    /// Nothing that stands there by now is replaced, and the draft gets a new [edition](Draft::edition). These words were written earlier, so they come in front of it, with an
    /// empty line between, and these files in front of the files. Whether that is too much for one message is a question for
    /// the moment at which it's sent.
    ///
    /// The post that it answers comes back, too, unless the field answers another one by now. That it's urgent comes back only into a
    /// field without words: the person has chosen that for these words, and not for others.
    HandBack {
        /// The message.
        id: &'a str,
        /// What is kept of it.
        record: &'a [u8],
        /// The field.
        field: &'a Field,
        /// The computer where the Fonso or the room is now. The draft goes with it when it's unpaired.
        computer: &'a ComputerKey,
        /// The words.
        text: &'a str,
        /// For a post: the one that it answers.
        answers: Option<u64>,
        /// For a post: it's urgent.
        urgent: bool,
        /// The time of day.
        at: Millis,
    },
    /// Nothing is kept of this message any more, and nothing of its files.
    Forget {
        /// The message.
        id: &'a str,
    },
}

/// That the person writes to somebody now. By this the list of those to whom they have last written is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written<'a> {
    /// To whom, by the field for it.
    pub to: &'a Field,
    /// The time of day.
    pub at: Millis,
}

/// Without the words.
impl fmt::Debug for OutboxChange<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Begin { id, .. } => write!(f, "Begin({id})"),
            Self::TakeIn { id, .. } => write!(f, "TakeIn({id})"),
            Self::BeginShared { id, share, .. } => write!(f, "BeginShared({id} of {share})"),
            Self::IsShared { share, .. } => write!(f, "IsShared({share})"),
            Self::Keep { id, .. } => write!(f, "Keep({id})"),
            Self::Bare { id, .. } => write!(f, "Bare({id})"),
            Self::HandBack { id, .. } => write!(f, "HandBack({id})"),
            Self::Forget { id } => write!(f, "Forget({id})"),
        }
    }
}

/// What is kept of one message, as it was given to [`Sent::write_outbox`].
#[derive(Clone, PartialEq, Eq)]
pub struct KeptMessage {
    /// Its id.
    pub id: String,
    /// The record.
    pub record: Vec<u8>,
}

/// Without the words.
impl fmt::Debug for KeptMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "KeptMessage({}, {} bytes)", self.id, self.record.len())
    }
}

impl Sent {
    /// Makes all these changes in one transaction, or none of them.
    ///
    /// Message, draft and files change together. If the app could end between them, the person would find the words twice,
    /// or not at all.
    pub fn write_outbox(&self, changes: &[OutboxChange<'_>]) -> Result<(), Error> {
        if changes.is_empty() {
            return Ok(());
        }
        self.write_and_free(|transaction| {
            let mut freed = Vec::new();
            for change in changes {
                freed.extend(apply(transaction, change)?);
            }
            Ok(freed)
        })
    }

    /// The messages with words that the person has said.
    pub fn spoken_messages(&self) -> Result<Vec<String>, Error> {
        self.file.read(|connection| {
            let query = "SELECT id FROM outbox WHERE spoken IS NOT NULL";
            let mut statement = connection.prepare(query)?;
            let ids = statement.query_map([], |row| row.get(0))?;
            Ok(ids.collect::<Result<_, _>>()?)
        })
    }

    /// Everything that is kept of messages, in no order that means anything.
    pub fn outbox(&self) -> Result<Vec<KeptMessage>, Error> {
        self.file.read(|connection| {
            let mut statement = connection.prepare("SELECT id, record FROM outbox")?;
            let kept = statement.query_map([], |row| {
                Ok(KeptMessage {
                    id: row.get(0)?,
                    record: row.get(1)?,
                })
            })?;
            Ok(kept.collect::<Result<_, _>>()?)
        })
    }
}

/// Gives the names of the files that have no line any more.
fn apply(transaction: &Transaction, change: &OutboxChange<'_>) -> Result<Vec<String>, Error> {
    match *change {
        OutboxChange::Begin {
            id,
            record,
            field,
            edition,
            text,
            files,
            from,
            written,
        } => {
            let mut spoken = Spoken::default();
            if let Some(field) = field {
                spoken = is_written_over(transaction, field, text, edition)?.1;
                if !spoken.is_in(text) {
                    spoken.clear();
                }
            }
            if let Some(from) = from {
                spoken = spoken_in(transaction, from)?;
            }
            keep(transaction, id, record)?;
            transaction.execute(
                "UPDATE outbox SET spoken = ?2 WHERE id = ?1",
                params![id, speech::written(&spoken)],
            )?;
            match from {
                Some(from) => files::take_from_message(transaction, id, from, files)?,
                None => files::take_from_draft(transaction, id, field, files)?,
            }
            if let Some(field) = field {
                end_draft(transaction, field)?;
            }
            if let Some(written) = written {
                share::note_written(transaction, written)?;
            }
        }
        OutboxChange::TakeIn {
            id,
            brought,
            record,
            files,
        } => {
            keep(transaction, id, record)?;
            files::take_staged(transaction, id, brought, files)?;
        }
        OutboxChange::BeginShared {
            id,
            record,
            share,
            files,
            written,
        } => {
            keep(transaction, id, record)?;
            files::take_from_share(transaction, id, share, files)?;
            share::note_written(transaction, written)?;
        }
        OutboxChange::IsShared { share, sent, at } => {
            return share::is_sent(transaction, share, sent, at);
        }
        OutboxChange::Bare { id, record } => {
            keep(transaction, id, record)?;
            return files::forget_message(transaction, id);
        }
        OutboxChange::Keep { id, record } => keep(transaction, id, record)?,
        OutboxChange::HandBack {
            id,
            record,
            field,
            computer,
            text,
            answers,
            urgent,
            at,
        } => {
            keep(transaction, id, record)?;
            match draft_in(transaction, field)? {
                // Only files come back, and the words stay as they are.
                Some(there) if text.is_empty() => {
                    change_draft(transaction, field, computer, &Draft { at, ..there })?;
                }
                there => {
                    let there = there.unwrap_or_default();
                    let had_words = !there.text.is_empty();
                    let gap = if had_words { "\n\n" } else { "" };
                    let before = format!("{text}{gap}");
                    let mut behind = there.spoken;
                    behind.edited(0, 0, units(&before) as usize);
                    // They were spoken when they were sent, and still are.
                    let spoken = spoken_in(transaction, id)?.followed_by(behind);
                    let draft = Draft {
                        text: before + &there.text,
                        at,
                        edition: 0,
                        // Behind the words that have come back, because the person wants to change those.
                        cursor: Some(units(text)),
                        spoken,
                        answers: there.answers.or(answers),
                        urgent: if had_words { there.urgent } else { urgent },
                    };
                    change_draft(transaction, field, computer, &draft)?;
                }
            }
            files::hand_back(transaction, id, field)?;
        }
        OutboxChange::Forget { id } => {
            transaction.execute("DELETE FROM outbox WHERE id = ?1", [id])?;
            return files::forget_message(transaction, id);
        }
    }
    Ok(Vec::new())
}

/// Which words of a message were spoken.
fn spoken_in(transaction: &Transaction, id: &str) -> Result<Spoken, Error> {
    let query = "SELECT spoken FROM outbox WHERE id = ?1";
    let spoken = transaction.query_row(query, [id], |row| row.get::<_, Option<String>>(0));
    let spoken = spoken.optional()?.flatten();
    spoken.map_or(Ok(Spoken::default()), |its| speech::read(&its))
}

fn keep(transaction: &Transaction, id: &str, record: &[u8]) -> Result<(), Error> {
    transaction.execute(
        "INSERT INTO outbox (id, record) VALUES (?1, ?2)
         ON CONFLICT (id) DO UPDATE SET record = excluded.record",
        params![id, record],
    )?;
    Ok(())
}
