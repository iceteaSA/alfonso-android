//! Words that the person has written and not sent.

use std::fmt;

use phone_merge::{ComputerKey, FonsoId, Millis, QuestionId, RoomId};
use phone_voice::{RecordingId, Spoken};
use rusqlite::{OptionalExtension as _, Transaction, params};
use zeroize::Zeroizing;

use crate::error::Error;
use crate::files::{self, AnswerPhotos, QuestionField};
use crate::seal::Place;
use crate::sent::Sent;
use crate::speech;

/// The field that a draft stands in. It stays the same when the Fonso or the room moves to another computer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    /// A message to a Fonso.
    Fonso(FonsoId),
    /// A message to a room.
    Room(RoomId),
}

impl Field {
    pub(crate) fn columns(&self) -> (&'static str, &str) {
        match self {
            Self::Fonso(fonso) => ("fonso", fonso.as_str()),
            Self::Room(room) => ("room", room.as_str()),
        }
    }

    pub(crate) fn from_columns(kind: &str, id: String) -> Option<Self> {
        match kind {
            "fonso" => Some(Self::Fonso(id.into())),
            "room" => Some(Self::Room(id.into())),
            _ => None,
        }
    }
}

/// Names words that were written and not sent, without the words themselves.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Words {
    /// The draft in a field.
    Draft(Field),
    /// The half-written answer to a question.
    Answer(QuestionId),
    /// The unsent notes on a document.
    Notes {
        /// The document, by the name that `phone-notes` has for it.
        document: String,
        /// The Fonso that gets them, if it's known.
        fonso: Option<FonsoId>,
    },
}

/// Words that were written and not sent, for the moment before they are thrown away.
#[derive(Clone, PartialEq, Eq)]
pub struct WrittenWords {
    /// What they are for.
    pub words: Words,
    /// The computer they were last saved for.
    pub computer: ComputerKey,
    /// The draft itself. `None` for a half-written answer, which is sealed, and for notes.
    pub text: Option<String>,
    /// For notes, all of them in the form of `phone-notes`, which can count them.
    pub notes: Option<Vec<u8>>,
}

/// Without the words.
impl fmt::Debug for WrittenWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "WrittenWords({:?} on {})", self.words, self.computer)
    }
}

/// A text that was not sent yet. It's empty when the draft has only files, see
/// [`Sent::draft_files`](crate::Sent::draft_files), or when the person has only chosen which post they answer.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Draft {
    /// The words.
    pub text: String,
    /// When they were written, in Unix milliseconds. The app keeps the words of the open field in a place of its own,
    /// too, and after a start the newer of the two counts.
    pub at: Millis,
    /// Which words of the app itself the text has in it. It goes up whenever the app puts words into the field, takes them out
    /// or gives files back, and never when the person types. In [`Sent::save_draft`] it's the one that the person's words were
    /// written over.
    pub edition: u32,
    /// Where the cursor is, in UTF-16 units. `None` when the person isn't in the field, or the screen has never
    /// said where it is.
    pub cursor: Option<u32>,
    /// Which parts of the text came from recordings. [`Sent::save_draft`] finds it out itself, by what is there, and doesn't look at
    /// this.
    pub spoken: Spoken,
    /// For a room: the number of the post that it answers.
    pub answers: Option<u64>,
    /// For a room: it wakes those whom it addresses at once. Without words nobody is addressed, so it goes with them.
    pub urgent: bool,
}

/// Without the words.
impl fmt::Debug for Draft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (bytes, at, edition) = (self.text.len(), self.at, self.edition);
        write!(f, "Draft({bytes} bytes, at {at}, edition {edition})")
    }
}

/// An answer to a question that was not sent yet.
#[derive(Clone, PartialEq, Eq)]
pub struct HalfAnswer {
    /// What was chosen and written, in the caller's own form. It is wiped from memory when it's dropped.
    pub content: Zeroizing<Vec<u8>>,
    /// When it was written, in Unix milliseconds.
    pub at: Millis,
}

/// Without the content.
impl fmt::Debug for HalfAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HalfAnswer(at {})", self.at)
    }
}

impl Sent {
    /// Keeps the words of a field in place of those that were kept before, with what was chosen for them. An empty text deletes the
    /// draft, unless it has files or answers a post.
    ///
    /// The last call counts, so save the words of one field one after the other. [`Error::OldEdition`] when the app itself has
    /// changed the draft since the person has got it: then nothing is written, and whoever shows the field reads it anew.
    ///
    /// Gives back the recordings whose words still stand there. `computer` is the one where the Fonso or
    /// the room is now: the draft goes with it when it's unpaired.
    pub fn save_draft(
        &self,
        field: &Field,
        computer: &ComputerKey,
        draft: &Draft,
    ) -> Result<Vec<RecordingId>, Error> {
        self.write(|transaction| {
            let (edition, spoken) =
                is_written_over(transaction, field, &draft.text, draft.edition)?;
            if draft.text.is_empty() && draft.answers.is_none() {
                end_draft(transaction, field)?;
                return Ok(Vec::new());
            }
            let recordings = spoken.recordings(&draft.text);
            let draft = Draft {
                edition,
                spoken,
                urgent: draft.urgent && !draft.text.is_empty(),
                ..draft.clone()
            };
            write_draft(transaction, field, computer, &draft)?;
            Ok(recordings)
        })
    }

    /// The edition of every draft that there is.
    pub fn editions(&self) -> Result<Vec<(Field, u32)>, Error> {
        self.file.read(|connection| {
            let query = "SELECT kind, id, edition FROM drafts ORDER BY rowid";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            let mut editions = Vec::new();
            while let Some(row) = rows.next()? {
                let field = Field::from_columns(&row.get::<_, String>(0)?, row.get(1)?);
                let edition = row.get(2)?;
                editions.extend(field.map(|field| (field, edition)));
            }
            Ok(editions)
        })
    }

    /// The words that were kept for a field.
    pub fn draft(&self, field: &Field) -> Result<Option<Draft>, Error> {
        let (kind, id) = field.columns();
        self.file.read(|connection| {
            let draft = connection.query_row(DRAFT, [kind, id], read_draft);
            draft.optional()?.transpose()
        })
    }

    /// Deletes the words and the files of a field.
    pub fn delete_draft(&self, field: &Field) -> Result<(), Error> {
        self.write_and_free(|transaction| {
            let freed = files::forget_draft(transaction, field)?;
            end_draft(transaction, field)?;
            Ok(freed)
        })
    }

    /// Keeps a half-written answer, sealed, in place of the one that was kept before. The key must be
    /// [open](crate::KeyState::Open).
    ///
    /// **`photos` are all photos that belong to it from now on,** in the same transaction. A new one gets its line, and its bytes
    /// have to be in the folder already. The line of one that isn't there any more goes, and its bytes can be deleted.
    ///
    /// **`recordings` are those whose words stand in it.** They're kept in the open, because they're needed before the key is.
    ///
    /// The words of the question don't belong in it. `computer` is the one that asks now: the answer goes with it when
    /// it's unpaired.
    pub fn save_answer(
        &self,
        question: &QuestionId,
        computer: &ComputerKey,
        content: &[u8],
        at: Millis,
        photos: AnswerPhotos<'_>,
        recordings: &[RecordingId],
    ) -> Result<(), Error> {
        let recordings = written_ids(recordings);
        let sealed = self.with_key(|key| key.seal(&place(question.as_str()), content))?;
        self.write_and_free(|transaction| {
            transaction.execute(
                "REPLACE INTO answers (question, computer, content, at, recordings) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![question.as_str(), computer.as_str(), sealed, at, recordings],
            )?;
            set_all_photos(transaction, question, photos)
        })
    }

    /// The app itself has put words into a half-written answer whose page is closed. Its photos stay as they are, and so does its
    /// computer. `computer` is for one that begins with these words.
    pub fn change_answer(
        &self,
        question: &QuestionId,
        computer: &ComputerKey,
        content: &[u8],
        at: Millis,
        recordings: &[RecordingId],
    ) -> Result<(), Error> {
        let recordings = written_ids(recordings);
        let sealed = self.with_key(|key| key.seal(&place(question.as_str()), content))?;
        self.write(|transaction| {
            transaction.execute(
                "INSERT INTO answers (question, computer, content, at, recordings) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (question) DO UPDATE
                 SET content = excluded.content, at = excluded.at, recordings = excluded.recordings",
                params![question.as_str(), computer.as_str(), sealed, at, recordings],
            )?;
            Ok(())
        })
    }

    /// The half-written answer to a question. The key must be [open](crate::KeyState::Open).
    ///
    /// [`Error::SealBroken`] means that this one answer is lost. Saving another one replaces it.
    pub fn answer(&self, question: &QuestionId) -> Result<Option<HalfAnswer>, Error> {
        self.with_key(|key| {
            let kept = self.file.read(|connection| {
                let query = "SELECT content, at FROM answers WHERE question = ?1";
                let kept = connection.query_row(query, [question.as_str()], |row| {
                    Ok((row.get::<_, Vec<u8>>(0)?, row.get(1)?))
                });
                Ok(kept.optional()?)
            })?;
            let Some((sealed, at)) = kept else {
                return Ok(None);
            };
            let content = key.open(&place(question.as_str()), &sealed)?;
            Ok(Some(HalfAnswer { content, at }))
        })
    }

    /// Which words were last saved for a computer. It needs no key.
    ///
    /// The Fonso, the room or the question may have moved since then, and only the caller can know that. Ask this when the
    /// computer was unpaired, and see [`ForSent::stays`](crate::ForSent::stays).
    pub fn words_on(&self, computer: &ComputerKey) -> Result<Vec<Words>, Error> {
        self.file.read(|connection| {
            let mut words = Vec::new();
            let query = "SELECT kind, id FROM drafts WHERE computer = ?1 ORDER BY rowid";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([computer.as_str()])?;
            while let Some(row) = rows.next()? {
                // A kind that nobody knows is damage. No field can show such a draft, so nobody misses it.
                let field = Field::from_columns(&row.get::<_, String>(0)?, row.get(1)?);
                words.extend(field.map(Words::Draft));
            }
            let query = "SELECT question FROM answers WHERE computer = ?1 ORDER BY rowid";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([computer.as_str()])?;
            while let Some(row) = rows.next()? {
                words.push(Words::Answer(row.get::<_, String>(0)?.into()));
            }
            let query = "SELECT document, fonso FROM notes WHERE computer = ?1 ORDER BY rowid";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([computer.as_str()])?;
            while let Some(row) = rows.next()? {
                words.push(Words::Notes {
                    document: row.get(0)?,
                    fonso: row.get::<_, Option<String>>(1)?.map(Into::into),
                });
            }
            Ok(words)
        })
    }

    /// All words that were written and not sent, first the drafts. It needs no key.
    ///
    /// Which post a field answers is no word of the person, so a field with only that isn't among them.
    pub fn written_words(&self) -> Result<Vec<WrittenWords>, Error> {
        self.file.read(|connection| {
            let mut written = Vec::new();
            let query = "SELECT kind, id, computer, text FROM drafts
                         WHERE text <> '' OR answers IS NULL ORDER BY rowid";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                // As in `words_on`: a kind that nobody knows is damage, and no field could ever show such a draft.
                if let Some(field) = Field::from_columns(&row.get::<_, String>(0)?, row.get(1)?) {
                    written.push(WrittenWords {
                        words: Words::Draft(field),
                        computer: row.get::<_, String>(2)?.into(),
                        text: Some(row.get(3)?),
                        notes: None,
                    });
                }
            }
            let query = "SELECT question, computer FROM answers ORDER BY rowid";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                written.push(WrittenWords {
                    words: Words::Answer(row.get::<_, String>(0)?.into()),
                    computer: row.get::<_, String>(1)?.into(),
                    text: None,
                    notes: None,
                });
            }
            let query = "SELECT document, fonso, computer, record FROM notes ORDER BY rowid";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                written.push(WrittenWords {
                    words: Words::Notes {
                        document: row.get(0)?,
                        fonso: row.get::<_, Option<String>>(1)?.map(Into::into),
                    },
                    computer: row.get::<_, String>(2)?.into(),
                    text: None,
                    notes: Some(row.get(3)?),
                });
            }
            Ok(written)
        })
    }

    /// Deletes a half-written answer and its photos. It needs no key.
    pub fn delete_answer(&self, question: &QuestionId) -> Result<(), Error> {
        self.write_and_free(|transaction| {
            let query = "DELETE FROM answers WHERE question = ?1";
            transaction.execute(query, [question.as_str()])?;
            set_all_photos(transaction, question, AnswerPhotos::default())
        })
    }
}

/// Null when there are none.
fn written_ids(recordings: &[RecordingId]) -> Option<String> {
    let ids = (!recordings.is_empty()).then(|| serde_json::to_string(recordings));
    ids.map(|ids| ids.expect("names can be written"))
}

fn set_all_photos(
    transaction: &Transaction,
    question: &QuestionId,
    photos: AnswerPhotos<'_>,
) -> Result<Vec<String>, Error> {
    let answer = QuestionField::Answer;
    let mut freed = files::set_photos(transaction, question, answer, photos.answer)?;
    let back = QuestionField::Back;
    freed.extend(files::set_photos(transaction, question, back, photos.back)?);
    Ok(freed)
}

const DRAFT: &str = "SELECT text, at, edition, cursor, spoken, answers, urgent FROM drafts WHERE kind = ?1 AND id = ?2";

fn read_draft(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<Draft, Error>> {
    let spoken: Option<String> = row.get(4)?;
    let spoken = match spoken.as_deref().map(speech::read) {
        Some(Err(error)) => return Ok(Err(error)),
        Some(Ok(spoken)) => spoken,
        None => Spoken::default(),
    };
    Ok(Ok(Draft {
        text: row.get(0)?,
        at: row.get(1)?,
        edition: row.get(2)?,
        cursor: row.get(3)?,
        spoken,
        answers: row
            .get::<_, Option<i64>>(5)?
            .and_then(|seq| u64::try_from(seq).ok()),
        urgent: row.get(6)?,
    }))
}

/// The draft of a field inside of a write.
pub(crate) fn draft_in(transaction: &Transaction, field: &Field) -> Result<Option<Draft>, Error> {
    let (kind, id) = field.columns();
    let draft = transaction.query_row(DRAFT, [kind, id], read_draft);
    draft.optional()?.transpose()
}

/// Looks whether this text, which was written over this edition, may take the place of the draft that is there. If it may, these are
/// the edition that it has and the parts of it that were spoken.
pub(crate) fn is_written_over(
    transaction: &Transaction,
    field: &Field,
    text: &str,
    edition: u32,
) -> Result<(u32, Spoken), Error> {
    match draft_in(transaction, field)? {
        Some(draft) if draft.edition > edition => Err(Error::OldEdition),
        Some(draft) => {
            let mut spoken = draft.spoken;
            spoken.changed(&draft.text, text);
            Ok((draft.edition, spoken))
        }
        None => Ok((edition, Spoken::default())),
    }
}

/// Writes words that the app itself has put into a field, whatever stood there. So the draft gets an edition that no field ever
/// had. This is it.
pub(crate) fn change_draft(
    transaction: &Transaction,
    field: &Field,
    computer: &ComputerKey,
    draft: &Draft,
) -> Result<u32, Error> {
    let query = "UPDATE last_edition SET edition = edition + 1 RETURNING edition";
    let edition = transaction.query_row(query, [], |row| row.get(0))?;
    let draft = Draft {
        edition,
        ..draft.clone()
    };
    write_draft(transaction, field, computer, &draft)?;
    Ok(edition)
}

pub(crate) fn write_draft(
    transaction: &Transaction,
    field: &Field,
    computer: &ComputerKey,
    draft: &Draft,
) -> Result<(), Error> {
    let (kind, id) = field.columns();
    let Draft {
        text,
        at,
        edition,
        cursor,
        spoken,
        answers,
        urgent,
    } = draft;
    let spoken = speech::written(spoken);
    // No room has more posts than this column can count.
    let answers = answers.and_then(|seq| i64::try_from(seq).ok());
    transaction.execute(
        "REPLACE INTO drafts (kind, id, computer, text, at, edition, cursor, spoken, answers, urgent)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            kind,
            id,
            computer.as_str(),
            text,
            at,
            edition,
            cursor,
            spoken,
            answers,
            urgent
        ],
    )?;
    Ok(())
}

/// How many units Android's fields count in a text.
pub(crate) fn units(text: &str) -> u32 {
    u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX)
}

/// The words of a field aren't there any more, and neither is what was chosen for them. If the draft has files, it stays with them.
pub(crate) fn end_draft(transaction: &Transaction, field: &Field) -> Result<(), Error> {
    let (kind, id) = field.columns();
    let query = if files::has_files(transaction, field)? {
        "UPDATE drafts SET text = '', cursor = NULL, spoken = NULL, answers = NULL, urgent = 0
         WHERE kind = ?1 AND id = ?2"
    } else {
        "DELETE FROM drafts WHERE kind = ?1 AND id = ?2"
    };
    transaction.execute(query, [kind, id])?;
    Ok(())
}

/// Deletes the words of computers that aren't paired any more and the files with them, except those that are on another one
/// now. Gives the names of the files.
pub(crate) fn forget(
    transaction: &Transaction,
    computers: &[ComputerKey],
    stays: &[(Words, ComputerKey)],
) -> Result<Vec<String>, Error> {
    // All that stays is moved before anything is deleted, because two computers can go at once.
    for from in computers {
        for (words, on) in stays {
            // Only from the computer that goes. Words that were saved meanwhile for a third one are newer than the
            // caller's knowledge.
            match words {
                Words::Draft(field) => {
                    let (kind, id) = field.columns();
                    transaction.execute(
                        "UPDATE drafts SET computer = ?1 WHERE kind = ?2 AND id = ?3 AND computer = ?4",
                        [on.as_str(), kind, id, from.as_str()],
                    )?
                }
                Words::Answer(question) => transaction.execute(
                    "UPDATE answers SET computer = ?1 WHERE question = ?2 AND computer = ?3",
                    [on.as_str(), question.as_str(), from.as_str()],
                )?,
                Words::Notes { document, .. } => transaction.execute(
                    "UPDATE notes SET computer = ?1 WHERE document = ?2 AND computer = ?3",
                    [on.as_str(), document, from.as_str()],
                )?,
            };
        }
    }
    let mut freed = Vec::new();
    for from in computers {
        freed.extend(files::forget_drafts_on(transaction, from)?);
        freed.extend(files::forget_answers_on(transaction, from)?);
        transaction.execute("DELETE FROM drafts WHERE computer = ?1", [from.as_str()])?;
        transaction.execute("DELETE FROM answers WHERE computer = ?1", [from.as_str()])?;
        transaction.execute("DELETE FROM notes WHERE computer = ?1", [from.as_str()])?;
    }
    Ok(freed)
}

pub(crate) fn place(question: &str) -> Place<'_> {
    Place {
        table: "answers",
        column: "content",
        row: question,
    }
}
