//! Files of the person: from a path of this computer into the app's folder, and from there beside a message or an answer.

use std::fs::{self, DirBuilder, File as OnDisk};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, FileExt as _};
use std::path::{Path, PathBuf};

use phone_core::chat_files::File;
use phone_core::chat_outbox::FileId;
use phone_core::phone_documents::{Bytes, Facts, Format, Kind as DocumentKind, Seen};
use phone_core::{CommandId, ComputerKey, End as Ended, FileField, Kind};

use crate::kept::random;
use crate::lines::Refusal;
use crate::phone::{Came, Phone, refusal_code};

/// A file that is read piece by piece, because a video can be larger than the memory.
struct Read(OnDisk, u64);

impl Bytes for Read {
    type Error = io::Error;

    fn len(&self) -> u64 {
        self.1
    }

    fn read(&mut self, at: u64, into: &mut [u8]) -> io::Result<()> {
        self.0.read_exact_at(into, at)
    }
}

fn open(path: &Path) -> io::Result<Read> {
    let file = OnDisk::open(path)?;
    let about = file.metadata()?;
    if !about.is_file() {
        return Err(io::Error::other("it's no file"));
    }
    Ok(Read(file, about.len()))
}

/// The checksum of the bytes that lie there, and how many there are.
pub fn sum_of(path: &Path) -> io::Result<(String, u64)> {
    let mut read = open(path)?;
    let seen = Seen::read(&mut read)?;
    Ok((seen.sha256().to_owned(), read.1))
}

/// The type of a file by the end of its name, as Android would say it.
fn type_of(name: &str) -> &'static str {
    let ending = Path::new(name).extension().unwrap_or_default();
    match ending.to_string_lossy().to_lowercase().as_str() {
        "txt" | "log" => "text/plain",
        "md" => "text/markdown",
        "csv" => "text/csv",
        "html" | "htm" => "text/html",
        "json" => "application/json",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "heic" => "image/heic",
        "mp4" => "video/mp4",
        _ => "application/octet-stream",
    }
}

fn copy(path: &Path, folder: &Path) -> io::Result<File> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let id = format!("{:016x}", random()?);
    let stored_as = match path.extension().and_then(|its| its.to_str()) {
        Some(ending) if ending.bytes().all(|byte| byte.is_ascii_alphanumeric()) => {
            format!("{id}.{ending}")
        }
        _ => id.clone(),
    };
    open(path)?;
    let copy = folder.join(&stored_as);
    fs::copy(path, &copy)?;
    // Of the copy, because the script may be writing to its own file.
    let mut read = open(&copy)?;
    let sha256 = Seen::read(&mut read)?.sha256().to_owned();
    let kind = Facts::read(&mut read)?.kind(&name, None, false);
    let (mime, long_side) = match kind {
        DocumentKind::Picture {
            format,
            width,
            height,
        } => {
            let mime = match format {
                Format::Png => "image/png",
                Format::Jpeg => "image/jpeg",
                Format::Gif => "image/gif",
                Format::WebP => "image/webp",
            };
            (mime, Some(u64::from(width.max(height))))
        }
        _ => (type_of(&name), None),
    };
    Ok(File {
        id: FileId::new(id),
        stored_as,
        name: name.into_owned(),
        mime: mime.to_owned(),
        size: read.1,
        sha256,
        long_side,
    })
}

/// Copies these files into the app's folder, as Kotlin does with what the person chooses. All of them or none.
pub fn copies(paths: &[String], folder: &Path) -> Result<Vec<File>, Refusal> {
    let mut made = Vec::new();
    let its_folder = DirBuilder::new().recursive(true).mode(0o700).create(folder);
    for (number, path) in paths.iter().enumerate() {
        let copied = match &its_folder {
            Ok(()) => copy(&PathBuf::from(path), folder),
            Err(_) => Err(io::Error::other("no folder")),
        };
        match copied {
            Ok(file) => made.push(file),
            Err(_) => {
                for file in made {
                    // When this fails, the app deletes the copy after an hour, because no command has named it.
                    let _ = fs::remove_file(folder.join(file.stored_as));
                }
                let why = Refusal::new("cannot_read_file", "this file can't be read or copied");
                return Err(why.with("number", number));
            }
        }
    }
    Ok(made)
}

/// Brings files to a field, in which afterwards nothing else stands.
pub struct Attaching {
    field: FileField,
    computer: Option<ComputerKey>,
    paths: Vec<String>,
    step: Step,
    /// Those that stand there now because of this.
    pub files: Vec<FileId>,
}

enum Step {
    /// What stands there from before has to go.
    Clears(Vec<FileId>),
    Copies,
    Adds(Vec<CommandId>),
    IsDone,
}

impl Attaching {
    /// `before` are the files that stand there already. An earlier run or a message that was taken back has left them.
    pub fn new(
        field: FileField,
        computer: Option<ComputerKey>,
        paths: Vec<String>,
        before: Vec<FileId>,
    ) -> Self {
        Self {
            field,
            computer,
            paths,
            step: Step::Clears(before),
            files: Vec::new(),
        }
    }

    fn removes(&self, phone: &mut Phone, files: &[FileId]) {
        for file in files {
            let kind = Kind::RemoveFile {
                field: self.field.clone(),
                file: file.clone(),
            };
            phone.command_about(self.computer.clone(), kind);
        }
    }

    /// `Some` when they stand there. The core does everything in the order in which it's told, so nobody has to wait until a file
    /// is out of the field before the next one goes in.
    pub fn goes_on(&mut self, phone: &mut Phone, id: u64) -> Option<Result<(), Refusal>> {
        if let Step::Clears(before) = &self.step {
            self.removes(phone, before);
            if self.paths.is_empty() {
                self.step = Step::IsDone;
            } else {
                phone.copies(id, std::mem::take(&mut self.paths));
                self.step = Step::Copies;
            }
        }
        if let Step::Copies = &self.step {
            let Came::Files(copied) = phone.take_what_came(id)? else {
                return None;
            };
            let copied = match copied {
                Ok(copied) => copied,
                Err(why) => return Some(Err(why)),
            };
            let mut commands = Vec::new();
            for file in copied {
                self.files.push(file.id.clone());
                let kind = Kind::AddFile {
                    field: self.field.clone(),
                    file,
                };
                commands.push(phone.asks(self.computer.clone(), kind));
            }
            self.step = Step::Adds(commands);
        }
        while let Step::Adds(commands) = &mut self.step {
            let Some(first) = commands.first() else {
                self.step = Step::IsDone;
                break;
            };
            let end = phone.take_end(*first)?;
            let number = self.files.len() - commands.len();
            commands.remove(0);
            if end != Ended::Done {
                // The others don't go without this one.
                self.removes(phone, &self.files);
                let message = "the app doesn't take this file here";
                let why = Refusal::new(refusal_code(&end), message);
                return Some(Err(why.with("number", number)));
            }
        }
        Some(Ok(()))
    }
}
