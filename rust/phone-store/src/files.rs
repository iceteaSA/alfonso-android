//! The files of messages, of drafts, of half-written answers and of what another app has shared: their lines in `message_files`.
//!
//! The bytes lie in a folder of their own beside the app's other files. Only the names are here, and what the bytes have to
//! be. A file on the disk goes after its line, never before, so no line ever names a file that was deleted on purpose.
//!
//! **Several lines can name the same bytes.** A share goes to several at once, and each message has lines of its own, because
//! each has its own way to a computer. The bytes go with the last line that names them.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use phone_merge::{ComputerKey, Millis, QuestionId};
use rusqlite::{Row, Transaction, params};

use crate::error::Error;
use crate::sent::{Sent, lock};
use crate::words::Field;

/// A file that no line names stays for so long, because it's copied first and told of afterwards.
const NEW: Millis = 60 * 60 * 1_000;

/// The kind of an owner that is a message. The others are those of [`Field`].
const MESSAGE: &str = "message";

/// The kind of an owner that is a share.
pub(crate) const STAGED: &str = "staged";

/// Whom a file belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FileOwner {
    /// A message, by its id in the outbox.
    Message(String),
    /// The draft in a field.
    Draft(Field),
    /// What another app has shared and the person hasn't sent yet, by the number of the share.
    Staged(String),
    /// What is half written of the answer to a question, beside one of its two fields.
    Question(QuestionId, QuestionField),
}

/// A field of a question's page that can have photos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum QuestionField {
    /// The answer.
    Answer,
    /// The question back.
    Back,
}

impl QuestionField {
    fn kind(self) -> &'static str {
        match self {
            Self::Answer => "answer",
            Self::Back => "back",
        }
    }
}

/// The photos of a half-written answer, those of each field in their order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnswerPhotos<'a> {
    /// Beside the answer.
    pub answer: &'a [SentFile],
    /// Beside the question back.
    pub back: &'a [SentFile],
}

impl FileOwner {
    fn from_columns(kind: &str, id: String) -> Option<Self> {
        if kind == MESSAGE {
            return Some(Self::Message(id));
        }
        if kind == STAGED {
            return Some(Self::Staged(id));
        }
        for field in [QuestionField::Answer, QuestionField::Back] {
            if kind == field.kind() {
                return Some(Self::Question(id.into(), field));
            }
        }
        Field::from_columns(kind, id).map(Self::Draft)
    }
}

/// A file as its line describes it.
#[derive(Clone, PartialEq, Eq)]
pub struct SentFile {
    /// Its id. It stays the same when the file goes from a draft to a message and back, and when a photo is made smaller.
    pub id: String,
    /// Its name in the folder. The same bytes can belong to several messages of one share, and then each has a file with an
    /// id of its own and with this name.
    pub stored_as: String,
    /// The name that the person knows.
    pub name: String,
    /// Its type, for example `image/jpeg`.
    pub mime: String,
    /// Its bytes.
    pub size: u64,
    /// The SHA-256 of its bytes: 64 small hex digits.
    pub sha256: String,
    /// The longest side of a photo in pixels.
    pub long_side: Option<u64>,
}

/// Without the name, which can be private.
impl fmt::Debug for SentFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "SentFile({}, {}, {} bytes)",
            self.id, self.stored_as, self.size
        )
    }
}

/// A line with everything in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptFile {
    /// Whom it belongs to.
    pub owner: FileOwner,
    /// The file.
    pub file: SentFile,
    /// The upload history encoded by `chat-files`. A draft never has one.
    pub upload: Option<Vec<u8>>,
}

/// One change of a file that belongs to a message or to a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileChange<'a> {
    /// What is known of its upload.
    Upload {
        /// The file's id.
        file: &'a str,
        /// The upload history encoded by `chat-files`.
        upload: &'a [u8],
    },
    /// A smaller photo takes the place of the one that the line has named.
    Replaced {
        /// The new one, under the same id and with another name in the folder.
        file: &'a SentFile,
        /// What is kept of its upload.
        upload: &'a [u8],
    },
}

/// A file of a share as one of its messages gets it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SharedFile<'a> {
    /// The id of the file in the share.
    pub staged: &'a str,
    /// Its new id, which no other file has: each message has its own way to a computer.
    pub id: &'a str,
    /// The name under which the Fonso gets it.
    pub name: &'a str,
}

/// Without the name, which can be private.
impl fmt::Debug for SharedFile<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SharedFile({} of {})", self.id, self.staged)
    }
}

impl Sent {
    /// Adds a file to the draft in a field, behind those that are there. Its bytes have to be in the folder already.
    ///
    /// A draft can have files and no words. `computer` is the one where the Fonso or the room is now, as in
    /// [`save_draft`](Self::save_draft).
    ///
    /// A file whose line is there already stays where it is, also when it belongs to a message by now: the same command
    /// can come twice.
    pub fn add_file(
        &self,
        field: &Field,
        computer: &ComputerKey,
        file: &SentFile,
        at: Millis,
    ) -> Result<(), Error> {
        let (kind, id) = field.columns();
        self.write(|transaction| {
            if has_line(transaction, &file.id)? {
                return Ok(());
            }
            transaction.execute(
                "INSERT INTO drafts (kind, id, computer, text, at) VALUES (?1, ?2, ?3, '', ?4)
                 ON CONFLICT (kind, id) DO UPDATE SET computer = excluded.computer",
                params![kind, id, computer.as_str(), at],
            )?;
            add_line(transaction, kind, id, file)
        })
    }

    /// Takes a file out of the draft in a field. One that belongs to a message by now stays.
    pub fn remove_file(&self, field: &Field, file: &str) -> Result<(), Error> {
        let (kind, id) = field.columns();
        self.write_and_free(|transaction| {
            let query = "DELETE FROM message_files WHERE id = ?1 AND kind = ?2 AND owner = ?3
                         RETURNING stored_as";
            let freed = names(transaction, query, &[file, kind, id])?;
            // A draft without words, files and a post that it answers is none.
            transaction.execute(
                "DELETE FROM drafts WHERE kind = ?1 AND id = ?2 AND text = '' AND answers IS NULL AND NOT EXISTS
                 (SELECT 1 FROM message_files WHERE kind = ?1 AND owner = ?2)",
                [kind, id],
            )?;
            Ok(freed)
        })
    }

    /// Every file, those of one owner together and in their order.
    pub fn files(&self) -> Result<Vec<KeptFile>, Error> {
        self.file.read(|connection| {
            let query =
                "SELECT id, stored_as, name, mime, size, sha256, long_side, kind, owner, upload
                         FROM message_files ORDER BY kind, owner, position";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            let mut files = Vec::new();
            while let Some(row) = rows.next()? {
                let owner = FileOwner::from_columns(&row.get::<_, String>(7)?, row.get(8)?);
                files.push(KeptFile {
                    owner: owner.ok_or(Error::Damaged)?,
                    file: read_file(row)?,
                    upload: row.get(9)?,
                });
            }
            Ok(files)
        })
    }

    /// The files of the draft in a field, in their order.
    pub fn draft_files(&self, field: &Field) -> Result<Vec<SentFile>, Error> {
        let (kind, id) = field.columns();
        self.files_of(kind, id)
    }

    /// The files of an owner of this kind, in their order.
    pub(crate) fn files_of(&self, kind: &str, owner: &str) -> Result<Vec<SentFile>, Error> {
        self.file.read(|connection| {
            let query = "SELECT id, stored_as, name, mime, size, sha256, long_side
                         FROM message_files WHERE kind = ?1 AND owner = ?2 ORDER BY position";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([kind, owner])?;
            let mut files = Vec::new();
            while let Some(row) = rows.next()? {
                files.push(read_file(row)?);
            }
            Ok(files)
        })
    }

    /// Makes all these changes in one transaction, or none of them.
    ///
    /// A file that doesn't belong to a message or a question any more is left out: its message has ended, or its answer was
    /// recorded, while its upload was still being told of.
    pub fn write_files(&self, changes: &[FileChange<'_>]) -> Result<(), Error> {
        if changes.is_empty() {
            return Ok(());
        }
        self.write_and_free(|transaction| {
            let mut freed = Vec::new();
            for change in changes {
                match *change {
                    FileChange::Upload { file, upload } => {
                        transaction.execute(
                            "UPDATE message_files SET upload = ?2
                             WHERE id = ?1 AND kind IN ('message', 'answer', 'back')",
                            params![file, upload],
                        )?;
                    }
                    FileChange::Replaced { file, upload } => {
                        let query = "SELECT stored_as FROM message_files
                                     WHERE id = ?1 AND kind = 'message' AND stored_as <> ?2";
                        freed.extend(names(transaction, query, &[&file.id, &file.stored_as])?);
                        transaction.execute(
                            "UPDATE message_files
                             SET stored_as = ?2, name = ?3, mime = ?4, size = ?5, sha256 = ?6,
                                 long_side = ?7, upload = ?8
                             WHERE id = ?1 AND kind = 'message'",
                            params![
                                file.id,
                                file.stored_as,
                                file.name,
                                file.mime,
                                signed(file.size),
                                file.sha256,
                                file.long_side.map(signed),
                                upload,
                            ],
                        )?;
                    }
                }
            }
            Ok(freed)
        })
    }

    /// The names in the folder of files whose last line has gone since this was asked last. Their bytes can be deleted now.
    ///
    /// Ask it after each write that can end a message or a draft. If the app ends before the bytes are deleted,
    /// [`files_of_nobody`](Self::files_of_nobody) finds them.
    pub fn freed_files(&self) -> Vec<String> {
        std::mem::take(&mut *lock(&self.freed))
    }

    /// The files in this folder that no line names and that are older than an hour. Their bytes can be deleted. Ask it at a
    /// start.
    ///
    /// Newer ones stay, because a file is copied first and told of afterwards. One whose time is more than an hour ahead
    /// goes, too: somebody has set the clock back since it was made. Folders in it aren't looked at.
    pub fn files_of_nobody(&self, folder: &Path, now: Millis) -> Result<Vec<PathBuf>, Error> {
        let entries = match fs::read_dir(folder) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries?,
        };
        let mut old = Vec::new();
        for entry in entries {
            let entry = entry?;
            let about = entry.metadata()?;
            let since = about.modified()?.duration_since(UNIX_EPOCH);
            let since = since.map_or(0, |since| Millis::try_from(since.as_millis()).unwrap_or(0));
            if about.is_file() && now.abs_diff(since) > NEW.unsigned_abs() {
                old.push(entry);
            }
        }
        // The lines are read after the folder. The other way round, a file that gets its line in between would count as one
        // of nobody.
        let named: BTreeSet<String> = self.file.read(|connection| {
            let mut statement = connection.prepare("SELECT stored_as FROM message_files")?;
            let named = statement.query_map([], |row| row.get(0))?;
            Ok(named.collect::<Result<_, _>>()?)
        })?;
        let is_named = |name: &std::ffi::OsStr| name.to_str().is_some_and(|it| named.contains(it));
        let of_nobody = old
            .into_iter()
            .filter(|entry| !is_named(&entry.file_name()));
        Ok(of_nobody.map(|entry| entry.path()).collect())
    }

    /// Changes something in one transaction, and remembers the names of the files that have no line any more.
    ///
    /// `change` names the files of all lines that it has taken away. **Only here it's decided whose bytes can go:** those that
    /// no other line names when everything is changed.
    pub(crate) fn write_and_free(
        &self,
        change: impl Fn(&Transaction) -> Result<Vec<String>, Error>,
    ) -> Result<(), Error> {
        self.write_and_free_before_commit(change, |_| Ok(()))
    }

    /// Run the last statement after counting file references, still in the same transaction.
    pub(crate) fn write_and_free_before_commit(
        &self,
        change: impl Fn(&Transaction) -> Result<Vec<String>, Error>,
        finish: impl Fn(&Transaction) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let freed = self.write(|transaction| {
            let mut seen = HashSet::new();
            let mut freed = Vec::new();
            for name in change(transaction)? {
                let query = "SELECT EXISTS (SELECT 1 FROM message_files WHERE stored_as = ?1)";
                let is_needed: bool = transaction.query_row(query, [&name], |row| row.get(0))?;
                if !is_needed && seen.insert(name.clone()) {
                    freed.push(name);
                }
            }
            finish(transaction)?;
            Ok(freed)
        })?;
        lock(&self.freed).extend(freed);
        Ok(())
    }
}

/// Whether there is a line for the file with this id, whoever it belongs to.
pub(crate) fn has_line(transaction: &Transaction, file: &str) -> Result<bool, Error> {
    let query = "SELECT EXISTS (SELECT 1 FROM message_files WHERE id = ?1)";
    Ok(transaction.query_row(query, [file], |row| row.get(0))?)
}

/// Adds a file behind those that its owner has already.
pub(crate) fn add_line(
    transaction: &Transaction,
    kind: &str,
    owner: &str,
    file: &SentFile,
) -> Result<(), Error> {
    transaction.execute(
        "INSERT INTO message_files
         (id, kind, owner, position, stored_as, name, mime, size, sha256, long_side)
         VALUES (?1, ?2, ?3,
                 (SELECT COALESCE(MAX(position) + 1, 0) FROM message_files
                  WHERE kind = ?2 AND owner = ?3),
                 ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            file.id,
            kind,
            owner,
            file.stored_as,
            file.name,
            file.mime,
            signed(file.size),
            file.sha256,
            file.long_side.map(signed),
        ],
    )?;
    Ok(())
}

/// One of several messages gets these files of a share, in this order, each under an id and a shown name of its own. The
/// share keeps its lines, because the other messages take the same files.
pub(crate) fn take_from_share(
    transaction: &Transaction,
    message: &str,
    share: &str,
    files: &[SharedFile<'_>],
) -> Result<(), Error> {
    for (position, file) in (0_i64..).zip(files) {
        let taken = transaction.execute(
            "INSERT INTO message_files
             (id, kind, owner, position, stored_as, name, mime, size, sha256, long_side)
             SELECT ?1, 'message', ?2, ?3, stored_as, ?4, mime, size, sha256, long_side
             FROM message_files WHERE id = ?5 AND kind = 'staged' AND owner = ?6",
            params![file.id, message, position, file.name, file.staged, share],
        )?;
        if taken != 1 {
            return Err(missing());
        }
    }
    Ok(())
}

/// A message from another store takes staged files, not files that already belong to a draft or message.
pub(crate) fn take_staged(
    transaction: &Transaction,
    message: &str,
    brought: &str,
    files: &[&str],
) -> Result<(), Error> {
    for (position, file) in (0_i64..).zip(files) {
        let taken = transaction.execute(
            "UPDATE message_files SET kind = 'message', owner = ?1, position = ?2
             WHERE id = ?3 AND kind = 'staged' AND owner = ?4",
            params![message, position, file, brought],
        )?;
        if taken != 1 {
            return Err(Error::System(
                "a file of the imported message isn't staged".into(),
            ));
        }
    }
    Ok(())
}

/// A message takes exactly these files out of the draft, in this order. If one of them isn't there, nothing is written:
/// without it, it would be another message than the one that the person has sent.
pub(crate) fn take_from_draft(
    transaction: &Transaction,
    message: &str,
    field: Option<&Field>,
    files: &[&str],
) -> Result<(), Error> {
    let Some(field) = field else {
        return if files.is_empty() {
            Ok(())
        } else {
            Err(missing())
        };
    };
    let (kind, id) = field.columns();
    for (position, file) in (0_i64..).zip(files) {
        let taken = transaction.execute(
            "UPDATE message_files SET kind = 'message', owner = ?1, position = ?2
             WHERE id = ?3 AND kind = ?4 AND owner = ?5",
            params![message, position, file, kind, id],
        )?;
        if taken != 1 {
            return Err(missing());
        }
    }
    Ok(())
}

/// The photos beside a field of a question are exactly these from now on. Gives the names of those that were there before and
/// aren't any more.
pub(crate) fn set_photos(
    transaction: &Transaction,
    question: &QuestionId,
    field: QuestionField,
    photos: &[SentFile],
) -> Result<Vec<String>, Error> {
    let (kind, owner) = (field.kind(), question.as_str());
    let mut before = {
        let query = "SELECT id, stored_as FROM message_files WHERE kind = ?1 AND owner = ?2";
        let mut statement = transaction.prepare(query)?;
        let lines = statement.query_map([kind, owner], |row| Ok((row.get(0)?, row.get(1)?)))?;
        lines.collect::<Result<BTreeMap<String, String>, _>>()?
    };
    for (position, photo) in (0_i64..).zip(photos) {
        if before.remove(&photo.id).is_none() {
            add_line(transaction, kind, owner, photo)?;
        }
        let query = "UPDATE message_files SET position = ?2 WHERE id = ?1";
        transaction.execute(query, params![photo.id, position])?;
    }
    for id in before.keys() {
        transaction.execute("DELETE FROM message_files WHERE id = ?1", [id])?;
    }
    Ok(before.into_values().collect())
}

/// Deletes the lines of all photos of half-written answers on a computer. To be done before the answers themselves go.
pub(crate) fn forget_answers_on(
    transaction: &Transaction,
    computer: &ComputerKey,
) -> Result<Vec<String>, Error> {
    let query = "DELETE FROM message_files WHERE kind IN ('answer', 'back') AND owner IN
                 (SELECT question FROM answers WHERE computer = ?1) RETURNING stored_as";
    names(transaction, query, &[computer.as_str()])
}

/// The files of a message are those of the message that takes its place.
pub(crate) fn take_from_message(
    transaction: &Transaction,
    message: &str,
    from: &str,
    files: &[&str],
) -> Result<(), Error> {
    let query = "UPDATE message_files SET owner = ?1 WHERE kind = 'message' AND owner = ?2";
    let taken = transaction.execute(query, [message, from])?;
    if taken == files.len() {
        Ok(())
    } else {
        Err(missing())
    }
}

/// The files of a message join those that the draft has by now, in front of them. What was known of their uploads goes:
/// whoever sends them again sends another message.
pub(crate) fn hand_back(
    transaction: &Transaction,
    message: &str,
    field: &Field,
) -> Result<(), Error> {
    let (kind, id) = field.columns();
    transaction.execute(
        "UPDATE message_files
         SET position = position + (SELECT COALESCE(MAX(position) + 1, 0) FROM message_files
                                    WHERE kind = 'message' AND owner = ?3)
         WHERE kind = ?1 AND owner = ?2",
        [kind, id, message],
    )?;
    transaction.execute(
        "UPDATE message_files SET kind = ?1, owner = ?2, upload = NULL
         WHERE kind = 'message' AND owner = ?3",
        [kind, id, message],
    )?;
    Ok(())
}

/// Deletes the lines of a message's files, and gives the names of the files.
pub(crate) fn forget_message(
    transaction: &Transaction,
    message: &str,
) -> Result<Vec<String>, Error> {
    let query =
        "DELETE FROM message_files WHERE kind = 'message' AND owner = ?1 RETURNING stored_as";
    names(transaction, query, &[message])
}

/// The same for a share.
pub(crate) fn forget_share(transaction: &Transaction, share: &str) -> Result<Vec<String>, Error> {
    let query =
        "DELETE FROM message_files WHERE kind = 'staged' AND owner = ?1 RETURNING stored_as";
    names(transaction, query, &[share])
}

/// The same for the draft in a field.
pub(crate) fn forget_draft(transaction: &Transaction, field: &Field) -> Result<Vec<String>, Error> {
    let (kind, id) = field.columns();
    let query = "DELETE FROM message_files WHERE kind = ?1 AND owner = ?2 RETURNING stored_as";
    names(transaction, query, &[kind, id])
}

/// The same for all drafts on a computer. To be done before the drafts themselves go.
pub(crate) fn forget_drafts_on(
    transaction: &Transaction,
    computer: &ComputerKey,
) -> Result<Vec<String>, Error> {
    let query = "DELETE FROM message_files WHERE (kind, owner) IN
                 (SELECT kind, id FROM drafts WHERE computer = ?1) RETURNING stored_as";
    names(transaction, query, &[computer.as_str()])
}

/// Whether the draft in a field has files.
pub(crate) fn has_files(transaction: &Transaction, field: &Field) -> Result<bool, Error> {
    let (kind, id) = field.columns();
    let query = "SELECT EXISTS (SELECT 1 FROM message_files WHERE kind = ?1 AND owner = ?2)";
    Ok(transaction.query_row(query, [kind, id], |row| row.get(0))?)
}

fn names(transaction: &Transaction, query: &str, about: &[&str]) -> Result<Vec<String>, Error> {
    let mut statement = transaction.prepare(query)?;
    let names = statement.query_map(rusqlite::params_from_iter(about), |row| row.get(0))?;
    Ok(names.collect::<Result<_, _>>()?)
}

fn read_file(row: &Row<'_>) -> Result<SentFile, Error> {
    let unsigned = |number: i64| u64::try_from(number).map_err(|_| Error::Damaged);
    Ok(SentFile {
        id: row.get(0)?,
        stored_as: row.get(1)?,
        name: row.get(2)?,
        mime: row.get(3)?,
        size: unsigned(row.get(4)?)?,
        sha256: row.get(5)?,
        long_side: row.get::<_, Option<i64>>(6)?.map(unsigned).transpose()?,
    })
}

/// SQLite knows only numbers with a sign. No file is so large that it matters.
fn signed(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

fn missing() -> Error {
    Error::System("a file of the message isn't in the field any more".into())
}
