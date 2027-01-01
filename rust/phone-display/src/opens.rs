//! What a tap on a part of a page opens.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use phone_wire::paths;

use crate::limits::TITLE;
use crate::seen;

/// A thing of the app that a card may lead to. There is nothing else: no address, and nothing outside the app.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Opens {
    /// A question to the person, by its id.
    Question(String),
    /// Something that a Fonso has made or sent, by its id.
    Artifact(String),
    /// A piece of work, by its id.
    Work(String),
    /// What this chat's Fonso and another one have written to each other, by the other one's id.
    Fonso(String),
    /// A command that runs or ran in the background, by its id.
    Shell(String),
    /// A file on the computer of this chat, with the place in it that the page is about.
    File {
        /// The file.
        file: CallFile,
        /// The place. `None` for the file as a whole.
        spot: Option<Spot>,
    },
}

/// A file that the page of a call names. Only [`file_to_open`] makes one that opens.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallFile {
    /// Where it is on its computer, letter for letter as the call has it. The screen shows [`name`](Self::name) and
    /// [`folder`](Self::folder) instead.
    pub path: String,
    /// The id of the computer on which the call ran.
    pub computer: String,
    /// The last part of the path, for the screen.
    pub name: String,
    /// The folder as the call names it, for the screen. Empty for a file right in the folder of the project.
    pub folder: String,
}

/// Without the path, which belongs into no record.
impl fmt::Debug for CallFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CallFile(..)")
    }
}

/// A place in a file.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Spot {
    /// The number of the line, counted from one.
    pub line: u64,
    /// All of that line, without its end, as it was when the call read it. `None` when the call has less than the whole line, or something
    /// else in its place. Then nobody can say whether the line is still the same.
    pub found: Option<String>,
}

/// Without the text of the line.
impl fmt::Debug for Spot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let compares = if self.found.is_some() { ", found" } else { "" };
        write!(f, "Spot({}{compares})", self.line)
    }
}

/// What the computer of the chat can do for somebody who wants to read a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileReader {
    /// Its CortexKit id. `None` when the phone doesn't know it.
    pub computer: Option<String>,
    /// There's a connection to it, and it answers.
    pub answers: bool,
    /// It gives files to this phone.
    pub offers: bool,
}

/// What a call says about where its files are.
#[derive(Clone, Copy, Debug, Default)]
pub struct CallOrigin<'a> {
    /// The folder of the project.
    pub root: Option<&'a str>,
    /// The CortexKit id of the computer on which it ran.
    pub computer: Option<&'a str>,
}

/// The file to which a value of a page leads. `None` if it leads to none, or if it can't be read now: then the page has no button and no tap
/// for it.
///
/// A relative path belongs to the root of the call and has to stay in it. An absolute one is taken as it is, and its computer decides
/// whether it may be read.
///
/// ```
/// use phone_display::{CallOrigin, FileReader, file_to_open};
///
/// let origin = CallOrigin { root: Some("/work/harbor"), computer: Some("0123") };
/// let reader = FileReader { computer: Some("0123".into()), answers: true, offers: true };
/// let file = file_to_open("file:src/gauge.rs", origin, &reader).unwrap();
/// assert_eq!((&*file.path, &*file.name, &*file.folder), ("/work/harbor/src/gauge.rs", "gauge.rs", "src"));
/// assert_eq!(file_to_open("file:../other/gauge.rs", origin, &reader), None);
/// ```
pub fn file_to_open(open: &str, origin: CallOrigin, reader: &FileReader) -> Option<CallFile> {
    let raw = open.strip_prefix(FILE)?;
    let computer = origin.computer.filter(|id| !id.is_empty())?;
    let is_here = reader.computer.as_deref() == Some(computer);
    if !(is_here && reader.answers && reader.offers) {
        return None;
    }
    let path = if paths::is_absolute(raw) {
        (!paths::is_root(raw)).then(|| raw.to_owned())?
    } else {
        within(origin.root?, raw)?
    };
    let (name, folder) = name_and_folder(raw, origin.root);
    Some(CallFile {
        path,
        computer: computer.to_owned(),
        name,
        folder,
    })
}

const FILE: &str = "file:";

/// The path that a page names as a file, whether or not it can be opened.
pub(crate) fn path_in(open: Option<&str>) -> Option<&str> {
    open?.strip_prefix(FILE).filter(|path| !path.is_empty())
}

/// Whether both slashes stand between the names of the paths below this one.
fn has_both_slashes(root: &str) -> bool {
    paths::is_absolute(root) && !root.starts_with('/')
}

/// This relative path below the root, or `None` when it leads out of it or names nothing in it.
fn within(root: &str, raw: &str) -> Option<String> {
    let both = has_both_slashes(root);
    let is_between = |c: char| c == '/' || both && c == '\\';
    // On Windows a slash at the beginning, or a letter with a colon, leaves the folder without any `..`.
    let begins_elsewhere = both
        && (raw.starts_with(is_between)
            || matches!(raw.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic()));
    if !paths::is_absolute(root) || begins_elsewhere || raw.contains("://") {
        return None;
    }
    let mut depth = 0_usize;
    for part in raw.split(is_between) {
        match part {
            "" | "." => {}
            ".." => depth = depth.checked_sub(1)?,
            _ => depth += 1,
        }
    }
    if depth == 0 {
        return None;
    }
    let slash = if both && root.contains('\\') {
        "\\"
    } else {
        "/"
    };
    let slash = if root.ends_with(is_between) {
        ""
    } else {
        slash
    };
    Some(format!("{root}{slash}{raw}"))
}

/// The last part of a path and what stands before it, for the screen.
pub(crate) fn name_and_folder(raw: &str, root: Option<&str>) -> (String, String) {
    let both = root.is_some_and(has_both_slashes) && !paths::is_absolute(raw);
    // The rule for the last part knows by the beginning of a path which slashes count.
    let name = if both {
        let whole = format!("C:\\{raw}");
        paths::last_part(&whole).to_owned()
    } else {
        paths::last_part(raw).to_owned()
    };
    let before = raw.rfind(&*name).map_or("", |at| &raw[..at]);
    let is_slash = |c: char| c == '/' || (both || has_both_slashes(raw)) && c == '\\';
    let folder = if paths::is_root(before) {
        before
    } else {
        before.trim_end_matches(is_slash)
    };
    (
        seen::line(&name, TITLE),
        seen::line_cut_in_the_middle(folder, TITLE),
    )
}

/// What the app can open beside questions and artifacts, which it asks the computer for by their id alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CanOpen {
    /// The Fonsos that the app knows.
    pub fonsos: BTreeSet<String>,
    /// The commands that the computer still lists for the Fonso of the chat.
    pub shells: BTreeSet<String>,
    /// The pieces of work whose card the app could show now.
    pub works: Works,
    /// Whether the computer of the chat gives files to this phone now.
    pub files: FileReader,
}

/// The pieces of work that the app can show, by their ids. It also remembers which others a page has named, because only a page that is
/// made says which work it leads to.
#[derive(Clone, Debug, Default)]
pub struct Works {
    known: Arc<BTreeSet<String>>,
    missed: Arc<Mutex<BTreeSet<String>>>,
}

impl Works {
    /// These are known.
    pub fn new(known: Arc<BTreeSet<String>>) -> Self {
        Self::default().with(known)
    }

    /// These are known from now on. What was missed until now is still remembered.
    #[must_use]
    pub fn with(&self, known: Arc<BTreeSet<String>>) -> Self {
        Self {
            known,
            missed: self.missed.clone(),
        }
    }

    /// Whether a page has named a work since the last call that isn't known. That page has no button for it.
    pub fn has_missed_one(&self) -> bool {
        let mut missed = self.missed.lock().unwrap_or_else(PoisonError::into_inner);
        !std::mem::take(&mut *missed).is_empty()
    }

    fn has(&self, id: &str) -> bool {
        let is_known = self.known.contains(id);
        if !is_known {
            let mut missed = self.missed.lock().unwrap_or_else(PoisonError::into_inner);
            missed.insert(id.to_owned());
        }
        is_known
    }
}

/// What was missed says nothing about what can be opened.
impl PartialEq for Works {
    fn eq(&self, other: &Self) -> bool {
        self.known == other.known
    }
}

impl Eq for Works {}

impl CanOpen {
    /// What this id leads to, if the app can open it.
    pub(crate) fn of(&self, id: &str) -> Option<Opens> {
        // An id goes back to the computer as it is, so it has to look like one.
        let is_id = |id: &str| {
            let is_sign = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-');
            (1..=128).contains(&id.len()) && id.bytes().all(is_sign)
        };
        let whole = || Some(id.to_owned()).filter(|id| is_id(id));
        if let Some(fonso) = id.strip_prefix("peer:") {
            let is_one = fonso.starts_with("agent_") && is_id(fonso);
            (is_one && self.fonsos.contains(fonso)).then(|| Opens::Fonso(fonso.to_owned()))
        } else if let Some(shell) = id.strip_prefix("shell:") {
            (is_id(shell) && self.shells.contains(shell)).then(|| Opens::Shell(shell.to_owned()))
        } else if id.starts_with("ask_") {
            whole().map(Opens::Question)
        } else if id.starts_with("art_") {
            whole().map(Opens::Artifact)
        } else if id.starts_with("wi_") {
            whole().filter(|id| self.works.has(id)).map(Opens::Work)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_the_app_can_open_is_opened() {
        let can = CanOpen {
            fonsos: ["agent_1".to_owned()].into(),
            shells: ["bash-1".to_owned()].into(),
            works: Works::new(Arc::new(["wi_1".to_owned()].into())),
            files: FileReader::default(),
        };
        assert_eq!(can.of("ask_1"), Some(Opens::Question("ask_1".into())));
        assert_eq!(can.of("art_1"), Some(Opens::Artifact("art_1".into())));
        assert_eq!(can.of("wi_1"), Some(Opens::Work("wi_1".into())));
        assert_eq!(can.of("peer:agent_1"), Some(Opens::Fonso("agent_1".into())));
        assert_eq!(can.of("shell:bash-1"), Some(Opens::Shell("bash-1".into())));
        let nothing = [
            "",
            "https://example.com",
            "peer:agent_2",
            "peer:1",
            "shell:bash-2",
            "wi_2",
            "ask_1/../2",
            "art_\u{202E}",
            "file:/etc/passwd",
        ];
        for id in nothing {
            assert_eq!(can.of(id), None, "{id}");
        }
        assert!(can.works.has_missed_one());
        assert!(!can.works.has_missed_one());
        assert_eq!(can.of("wi_1/../2"), None);
        // An id that isn't one is no work that somebody could ask for.
        assert!(!can.works.has_missed_one());
    }

    const HERE: &str = "0123456789abcdef0123456789abcdef";
    const ELSEWHERE: &str = "fedcba9876543210fedcba9876543210";

    fn reader() -> FileReader {
        FileReader {
            computer: Some(HERE.into()),
            answers: true,
            offers: true,
        }
    }

    /// Every case of which path is read, by the root of the call, what its page names, and the path that goes to the computer.
    #[test]
    fn a_file_opens_by_its_path() {
        let unix = "/sample/marsh-survey";
        let windows = r"C:\sample\marsh survey";
        let cases: &[(&str, &str, Option<&str>)] = &[
            // Relative ones belong to the root.
            (unix, "file:src/a.rs", Some("/sample/marsh-survey/src/a.rs")),
            (unix, "file:a.rs", Some("/sample/marsh-survey/a.rs")),
            ("/", "file:etc/hosts", Some("/etc/hosts")),
            (
                unix,
                "file:src/../a.rs",
                Some("/sample/marsh-survey/src/../a.rs"),
            ),
            (unix, "file:./a.rs", Some("/sample/marsh-survey/./a.rs")),
            (
                windows,
                r"file:src\a.rs",
                Some(r"C:\sample\marsh survey\src\a.rs"),
            ),
            (
                windows,
                "file:src/a.rs",
                Some(r"C:\sample\marsh survey\src/a.rs"),
            ),
            ("D:/work", "file:src/a.rs", Some("D:/work/src/a.rs")),
            // Letter for letter, whatever is in it.
            (
                unix,
                "file:a b # %:20.txt:12",
                Some("/sample/marsh-survey/a b # %:20.txt:12"),
            ),
            (
                unix,
                "file:מפות/قناة.txt",
                Some("/sample/marsh-survey/מפות/قناة.txt"),
            ),
            (
                unix,
                r"file:a\..\..\b",
                Some(r"/sample/marsh-survey/a\..\..\b"),
            ),
            // They have to stay in it.
            (unix, "file:../a.rs", None),
            (unix, "file:src/../../a.rs", None),
            (unix, "file:src/../../marsh-survey/a.rs", None),
            (windows, r"file:src\..\..\a.rs", None),
            (windows, r"file:src/..\../a.rs", None),
            (windows, r"file:\Windows\a.ini", None),
            (windows, "file:D:a.txt", None),
            // And they have to name something.
            (unix, "file:", None),
            (unix, "file:.", None),
            (unix, "file:src/..", None),
            ("", "file:src/a.rs", None),
            ("marsh-survey", "file:src/a.rs", None),
            // Absolute ones of all three systems, wherever the call was.
            (unix, "file:/Users/zoe/a.txt", Some("/Users/zoe/a.txt")),
            (unix, "file:/home/zoe/../a.txt", Some("/home/zoe/../a.txt")),
            (
                windows,
                r"file:C:\Users\zoe\a.txt",
                Some(r"C:\Users\zoe\a.txt"),
            ),
            (
                windows,
                "file:c:/Users/zoe/a.txt",
                Some("c:/Users/zoe/a.txt"),
            ),
            (
                windows,
                r"file:\\server\share\a.txt",
                Some(r"\\server\share\a.txt"),
            ),
            (unix, "file:/", None),
            (windows, r"file:C:\", None),
            // Everything else is no file.
            (unix, "", None),
            (unix, "src/a.rs", None),
            (unix, "/sample/marsh-survey/src/a.rs", None),
            (unix, "https://example.com/a.rs", None),
            (unix, "file:https://example.com/a.rs", None),
            (unix, "issue://12", None),
            (unix, "file:pr://12", None),
        ];
        for (root, open, path) in cases {
            let origin = CallOrigin {
                root: Some(root),
                computer: Some(HERE),
            };
            let file = file_to_open(open, origin, &reader());
            assert_eq!(
                file.as_ref().map(|file| &*file.path),
                *path,
                "{open} below {root}"
            );
        }
        let without_a_root = CallOrigin {
            root: None,
            computer: Some(HERE),
        };
        let opens = |open| file_to_open(open, without_a_root, &reader()).map(|file| file.path);
        assert_eq!(opens("file:src/a.rs"), None);
        assert_eq!(opens("file:/etc/hosts"), Some("/etc/hosts".into()));
    }

    /// Every case of which computer reads it, for a path that is right.
    #[test]
    fn a_file_opens_only_on_the_computer_of_the_chat_and_while_it_can_be_read() {
        let cases = [
            (Some(HERE), reader(), true),
            (Some(ELSEWHERE), reader(), false),
            (None, reader(), false),
            (Some(""), reader(), false),
            // The phone doesn't know the id of its computer.
            (
                Some(HERE),
                FileReader {
                    computer: None,
                    ..reader()
                },
                false,
            ),
            (
                None,
                FileReader {
                    computer: None,
                    ..reader()
                },
                false,
            ),
            (
                Some(HERE),
                FileReader {
                    answers: false,
                    ..reader()
                },
                false,
            ),
            (
                Some(HERE),
                FileReader {
                    offers: false,
                    ..reader()
                },
                false,
            ),
        ];
        for (computer, reader, opens) in cases {
            for open in ["file:src/a.rs", "file:/etc/hosts"] {
                let origin = CallOrigin {
                    root: Some("/sample"),
                    computer,
                };
                let file = file_to_open(open, origin, &reader);
                assert_eq!(file.is_some(), opens, "{computer:?} {reader:?} {open}");
            }
        }
    }

    #[test]
    fn a_path_is_shown_as_a_name_and_a_folder() {
        let cases = [
            ("src/a.rs", "/sample", "a.rs", "src"),
            (
                "crates/harbor/src/gauge.rs",
                "/sample",
                "gauge.rs",
                "crates/harbor/src",
            ),
            ("a.rs", "/sample", "a.rs", ""),
            (r"a\b.rs", "/sample", r"a\b.rs", ""),
            (r"src\b.rs", r"C:\sample", "b.rs", "src"),
            ("/a.rs", "/sample", "a.rs", "/"),
            ("/sample/shared/a.rs", "/sample", "a.rs", "/sample/shared"),
            (r"C:\a.rs", r"C:\sample", "a.rs", r"C:\"),
            (r"C:\work\a.rs", r"C:\sample", "a.rs", r"C:\work"),
            ("מפות/תעלות/נמל.rs", "/sample", "נמל.rs", "מפות/תעלות"),
            ("a\u{202E}b/c.rs", "/sample", "c.rs", "a⟨U+202E⟩b"),
        ];
        for (raw, root, name, folder) in cases {
            let made = name_and_folder(raw, Some(root));
            assert_eq!(made, (name.to_owned(), folder.to_owned()), "{raw}");
        }
    }

    #[test]
    fn no_record_has_a_path_or_a_line() {
        let origin = CallOrigin {
            root: Some("/secret"),
            computer: Some(HERE),
        };
        let file = file_to_open("file:plan.txt", origin, &reader()).unwrap();
        let spot = Some(Spot {
            line: 3,
            found: Some("words".into()),
        });
        let said = format!("{:?}", Opens::File { file, spot });
        assert_eq!(
            said,
            "File { file: CallFile(..), spot: Some(Spot(3, found)) }"
        );
    }
}
