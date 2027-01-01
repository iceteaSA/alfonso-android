//! The second thread: whatever reads a document, or copies it. A video can have 256 MB, and to read it once takes a slow phone
//! some seconds. The folder's own thread mustn't stand still for so long, because pieces wait for it.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Read as _, Seek as _, SeekFrom, Write as _};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use phone_chat::RowCopy;
use phone_documents::{Facts, Seen, WriteId};
use phone_views::Millis;

use super::folder::clear;
use super::text::{self, Opened, Place};
use super::{Begins, RowsFrom, Shown, TextNumber, TextRows};
use crate::kotlin::CommandId;
use crate::left::Left;
use crate::storage_page::Round;
use crate::storing::bytes_in;

/// The folder for other apps, beside the one of the documents.
pub(crate) const COPIES: &str = "handed";
/// A copy is deleted after a day. An app that was given a file and hasn't read it by then won't.
pub(crate) const COPY_LIVES: Millis = 24 * 60 * 60 * 1_000;

/// When the person wants the room back, a younger copy stays: the other app may be reading it just now.
const IS_READ: Millis = 60 * 60 * 1_000;

/// Nobody waits for the end of a job any more.
pub(crate) type IsOver = Arc<AtomicBool>;

/// A file as the rules read it.
pub(crate) struct Bytes {
    from: Held,
    length: u64,
    is_over: Option<IsOver>,
}

enum Held {
    File(File),
    Memory(Arc<str>),
}

impl Bytes {
    pub fn of(place: &Place) -> io::Result<Self> {
        match place {
            Place::File(path) => Self::open(path),
            Place::Memory(text) => Ok(Self {
                from: Held::Memory(Arc::clone(text)),
                length: text.len() as u64,
                is_over: None,
            }),
        }
    }

    pub fn open(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        let about = file.metadata()?;
        if !about.is_file() {
            return Err(ErrorKind::InvalidInput.into());
        }
        Ok(Self {
            from: Held::File(file),
            length: about.len(),
            is_over: None,
        })
    }

    /// It breaks off with an error as soon as this is set.
    fn until(self, is_over: &IsOver) -> Self {
        Self {
            is_over: Some(is_over.clone()),
            ..self
        }
    }
}

impl phone_documents::Bytes for Bytes {
    type Error = io::Error;

    fn len(&self) -> u64 {
        self.length
    }

    fn read(&mut self, at: u64, into: &mut [u8]) -> io::Result<()> {
        let is_over = self.is_over.as_ref();
        if is_over.is_some_and(|is_over| is_over.load(Ordering::Relaxed)) {
            // Not `Interrupted`, after which others would try again.
            return Err(ErrorKind::BrokenPipe.into());
        }
        match &mut self.from {
            Held::File(file) => {
                file.seek(SeekFrom::Start(at))?;
                file.read_exact(into)
            }
            Held::Memory(text) => {
                let at = usize::try_from(at).unwrap_or(usize::MAX);
                let bytes = text.as_bytes().get(at..).unwrap_or_default();
                let bytes = bytes.get(..into.len()).ok_or(ErrorKind::UnexpectedEof)?;
                into.copy_from_slice(bytes);
                Ok(())
            }
        }
    }
}

/// Something for the second thread. Each gets one [`Done`].
pub(crate) enum Job {
    /// Look at a file as a whole, for the rules.
    Look(WriteId, PathBuf, IsOver),
    /// Read a text once and lay it out, and give its first rows.
    Open {
        text: TextNumber,
        path: PathBuf,
        is_markdown: bool,
        at: Begins,
        is_over: IsOver,
    },
    /// The same for what "Show all" opens.
    OpenCopy(TextNumber, Arc<RowCopy>),
    /// Give some rows of it.
    Rows {
        text: TextNumber,
        place: Place,
        laid: Shown,
        from: RowsFrom,
    },
    Copy(Copy),
    /// Make a file for another app of a text that is in memory.
    Write(WriteText, Millis),
    /// The same for the record of the app.
    WriteTheRecord(RecordFile, Millis),
    /// Say what a photo of the person is.
    Facts(Arc<str>, PathBuf),
    /// Delete the copies that are older than a day at this time of day.
    ClearCopies(Millis),
    /// Delete all of them.
    ClearAllCopies,
    /// Say how much room they take, in this round, and with `true` first delete those that another app has surely read by this time of day.
    Count(Round, bool, Millis),
}

/// A copy for another app.
pub(crate) struct Copy {
    /// Whose it is.
    pub page: crate::pages::PageNumber,
    pub from: PathBuf,
    /// By the rules: it's harmless.
    pub name: String,
    /// The time of day.
    pub now: Millis,
    pub is_over: IsOver,
}

/// A text that another app gets as a file.
pub(crate) struct WriteText {
    /// Whose it is.
    pub page: crate::pages::PageNumber,
    /// The file's name.
    pub name: &'static str,
    pub text: String,
    /// It also tells this file from the next one of the same page.
    pub is_over: IsOver,
}

/// The record of the app, for another app.
pub(crate) struct RecordFile {
    /// Who waits for it.
    pub command: CommandId,
    pub name: String,
    pub text: Arc<str>,
}

/// What became of a [`Job`].
pub(crate) enum Done {
    Looked(WriteId, Option<Seen>),
    /// The laid out text with its first rows, or `None` when the file can't be read.
    Opened(TextNumber, Option<Opened>),
    Rows(TextNumber, Option<TextRows>),
    Copied(crate::pages::PageNumber, Option<PathBuf>),
    /// The end of a [`Job::Write`], with its [`WriteText::is_over`].
    Written(crate::pages::PageNumber, IsOver, Option<PathBuf>),
    RecordWritten(CommandId, Option<PathBuf>),
    Facts(Arc<str>, Option<Facts>),
    /// The time of day at which the oldest copy that is left was made.
    Cleared(Option<Millis>),
    /// The answer to a [`Job::Count`], and the same moment as in [`Cleared`](Self::Cleared). `None` when nobody could look.
    Counted(Round, Option<(u64, Option<Millis>)>),
}

impl Job {
    /// What it comes to when the phone has no thread for it, or when a library has panicked.
    pub fn is_not_done(&self) -> Done {
        match self {
            Self::Look(number, ..) => Done::Looked(*number, None),
            Self::Open { text, .. } | Self::OpenCopy(text, _) => Done::Opened(*text, None),
            Self::Rows { text, .. } => Done::Rows(*text, None),
            Self::Copy(copy) => Done::Copied(copy.page, None),
            Self::Write(text, _) => Done::Written(text.page, text.is_over.clone(), None),
            Self::WriteTheRecord(file, _) => Done::RecordWritten(file.command, None),
            Self::Facts(sha256, _) => Done::Facts(Arc::clone(sha256), None),
            Self::ClearCopies(_) | Self::ClearAllCopies => Done::Cleared(None),
            Self::Count(round, ..) => Done::Counted(*round, None),
        }
    }
}

/// Does the jobs. It belongs to the thread.
#[derive(Clone)]
pub(crate) struct Reader {
    copies: PathBuf,
    left: Left,
}

impl Reader {
    pub fn below(cache_folder: &Path, left: Left) -> Self {
        Self {
            copies: cache_folder.join(COPIES),
            left,
        }
    }

    pub fn work(&self, job: Job) -> Done {
        let otherwise = job.is_not_done();
        // The libraries here read what came from outside. A mistake in one costs this one document.
        catch_unwind(AssertUnwindSafe(|| self.does(job))).unwrap_or(otherwise)
    }

    fn does(&self, job: Job) -> Done {
        match job {
            Job::Look(number, path, is_over) => {
                let bytes = Bytes::open(&path).map(|bytes| bytes.until(&is_over));
                let seen = bytes.and_then(|mut bytes| Seen::read(&mut bytes));
                Done::Looked(number, seen.ok())
            }
            Job::Open {
                text,
                path,
                is_markdown,
                at,
                is_over,
            } => {
                let bytes = Bytes::open(&path).map(|bytes| bytes.until(&is_over));
                let opened = bytes.and_then(|mut its| text::open(&mut its, is_markdown, &at));
                Done::Opened(text, opened.ok())
            }
            Job::OpenCopy(text, copy) => Done::Opened(text, text::open_copy(&copy).ok()),
            Job::Rows {
                text,
                place,
                laid,
                from,
            } => {
                let rows = Bytes::of(&place).and_then(|mut bytes| laid.rows(&mut bytes, from));
                Done::Rows(text, rows.ok())
            }
            Job::Copy(copy) => {
                let page = copy.page;
                let path = self.hands_over(&copy.name, copy.now, |to| write_copy(&copy, to));
                Done::Copied(page, path.ok())
            }
            Job::Write(text, now) => {
                let is_wanted = !text.is_over.load(Ordering::Relaxed);
                let write = |to: &Path| fs::write(to, &text.text);
                let path = is_wanted.then(|| self.hands_over(text.name, now, write));
                Done::Written(text.page, text.is_over, path.and_then(Result::ok))
            }
            Job::WriteTheRecord(file, now) => {
                let write = |to: &Path| fs::write(to, file.text.as_bytes());
                let path = self.hands_over(&file.name, now, write);
                Done::RecordWritten(file.command, path.ok())
            }
            Job::Facts(sha256, path) => {
                let facts = Bytes::open(&path).and_then(|mut bytes| Facts::read(&mut bytes));
                Done::Facts(sha256, facts.ok())
            }
            Job::ClearCopies(now) => Done::Cleared(self.clear_copies(now, COPY_LIVES)),
            Job::Count(round, clears, now) => {
                let oldest = self.clear_copies(now, if clears { IS_READ } else { COPY_LIVES });
                let folders = fs::read_dir(&self.copies).into_iter().flatten().flatten();
                let bytes = folders.map(|folder| bytes_in(&folder.path())).sum();
                Done::Counted(round, Some((bytes, oldest)))
            }
            Job::ClearAllCopies => {
                clear(&self.copies);
                Done::Cleared(None)
            }
        }
    }

    /// Each copy has a folder of its own, so that two documents with the same name don't meet. The folder is called by the
    /// moment, which says later when it has to go.
    fn hands_over(
        &self,
        name: &str,
        now: Millis,
        write: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<PathBuf> {
        self.clear_copies(now, COPY_LIVES);
        let mut number = 0;
        let folder = loop {
            let folder = self.copies.join(format!("{now}-{number}"));
            match fs::create_dir(&folder) {
                Ok(()) => break folder,
                Err(error) if error.kind() == ErrorKind::AlreadyExists => number += 1,
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    fs::create_dir_all(&self.copies)?;
                }
                Err(error) => return Err(error),
            }
        };
        let path = folder.join(name);
        let done = write(&path).and_then(|()| match self.left.is_so() {
            // It would be a document of an account that isn't on this phone any more.
            true => Err(ErrorKind::Interrupted.into()),
            false => Ok(()),
        });
        if done.is_err() {
            clear(&folder);
        }
        done.map(|()| path)
    }

    /// The clock of a phone can be set back. A copy from the far future would stay for ever then, so it goes, too.
    fn clear_copies(&self, now: Millis, lives: Millis) -> Option<Millis> {
        let entries = fs::read_dir(&self.copies).ok()?.flatten();
        let left = entries.filter_map(|entry| {
            let name = entry.file_name();
            let made = name.to_str().and_then(|name| name.split_once('-'));
            let made: Option<Millis> = made.and_then(|(made, _)| made.parse().ok());
            let made = made.filter(|made| now.abs_diff(*made) < lives.unsigned_abs());
            if made.is_none() {
                clear(&entry.path());
            }
            made
        });
        left.min()
    }
}

fn write_copy(copy: &Copy, to: &Path) -> io::Result<()> {
    let mut from = Bytes::open(&copy.from)?.until(&copy.is_over);
    let mut file = File::create(to)?;
    let mut block = vec![0; 256 * 1024];
    let mut at = 0;
    while at < from.length {
        let length = (from.length - at).min(block.len() as u64) as usize;
        phone_documents::Bytes::read(&mut from, at, &mut block[..length])?;
        file.write_all(&block[..length])?;
        at += length as u64;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A long video is still being copied when the storage has deleted everything of the account.
    #[test]
    fn a_copy_that_is_done_too_late_isnt_there() {
        let place = std::env::temp_dir().join(format!("phone-core-copies-{}", std::process::id()));
        let _ = fs::remove_dir_all(&place);
        fs::create_dir_all(&place).expect("a folder for the test");
        let left = Left::default();
        let reader = Reader::below(&place, left.clone());
        let hands_over = || reader.hands_over("walk.pdf", 1_000, |to| fs::write(to, b"a walk"));
        let copy = hands_over().expect("it's written");
        assert_eq!(fs::read(copy).expect("it's there"), b"a walk");
        // As the storage does it.
        left.now();
        clear(&reader.copies);
        hands_over().expect_err("the account is gone");
        let rest = fs::read_dir(&reader.copies).map_or(0, |entries| entries.count());
        let _ = fs::remove_dir_all(&place);
        assert_eq!(rest, 0);
    }
}
