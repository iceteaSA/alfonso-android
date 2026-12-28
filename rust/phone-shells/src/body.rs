//! The long texts of a page, of which the screen only gets what it shows.
//!
//! A command can print four megabytes. All of it stays here, and the screen asks for up to 200 lines at a time.

use std::borrow::Cow;
use std::collections::BTreeMap;

use phone_documents::Lines;

/// A longer text isn't handed out for copying. Android ends an app that puts more than about a megabyte on the clipboard.
const COPIED: usize = 256 * 1024;

/// A text of one line that is no longer than this comes with the page, so that nobody has to ask for a file's name.
const WITH_THE_PAGE: usize = 2_000;

/// Which text of a page. The page of a shell has only an output, and all others are those of a step of a chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TextId {
    /// The command.
    Command,
    /// What the Fonso says that the command is for.
    About,
    /// One of the call's arguments, by its place in the list of them.
    Field(u8),
    /// All arguments, as they were written.
    Arguments,
    /// The change of a file.
    Change,
    /// What the call has given back.
    Output,
}

/// A text that the screen can ask for, line by line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    /// By which it's asked for.
    pub id: TextId,
    /// Names this very text on the page. When the page has another one in its place, that has another number, and no line of this
    /// one belongs to it. An output that only grows, or loses its oldest lines, keeps its number.
    pub number: u64,
    /// The number of its first line. It's one, except for the output of a running command whose oldest lines were let go.
    pub first: u64,
    /// How many lines there are.
    pub lines: u64,
    /// How many bytes.
    pub bytes: u64,
    /// The text itself, if it's one short line. Then nothing has to be asked for.
    pub whole: Option<String>,
}

/// Some lines of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepLines {
    /// At most 200 lines and at most 64 KB. There is one at least, unless none was left.
    pub lines: Vec<StepLine>,
    /// There are lines before these.
    pub more_before: bool,
    /// There are lines behind these.
    pub more_behind: bool,
}

/// One line of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepLine {
    /// Its number in the text. The same line has the same number as long as the text is there. In a change it isn't the
    /// number of a line in the file: that one is in [`What`].
    pub number: u64,
    /// The line. Of a long one it's the beginning.
    pub text: String,
    /// So many of its bytes are missing here. When it isn't zero, the screen says that the line is cut.
    pub missing: u64,
    /// What it is.
    pub what: What,
}

/// What a line is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum What {
    /// A line of the text.
    #[default]
    Plain,
    /// A change begins here. The line itself is empty.
    Head(Box<Head>),
    /// A line that both files have, with its number in the old one and in the new one. None where that isn't known.
    Same {
        /// In the old file.
        old: Option<u32>,
        /// In the new file.
        new: Option<u32>,
    },
    /// A line that went, with its number in the old file.
    Gone(Option<u32>),
    /// A line that is new, with its number in the new file.
    New(Option<u32>),
    /// The lines with these numbers went, and the call doesn't say what they were. The line itself is empty.
    GoneUnseen {
        /// The first of them.
        from: u32,
        /// The last of them.
        to: u32,
    },
    /// Agent Foundational Toolkit has held a piece back, because it couldn't tell whether there's a secret in it. The line itself is empty.
    Withheld,
    /// So many bytes are missing here. The line itself is empty.
    Lost(u64),
}

/// The beginning of a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    /// Which one it is, counted from one, and how many there are.
    pub nth: (u32, u32),
    /// The file.
    pub path: String,
    /// The file's new name, if it was moved.
    pub to: Option<String>,
    /// What was done to the file.
    pub how: How,
    /// The line of the file where it begins, if that is known.
    pub line: Option<u32>,
    /// What stands there, in the words of the call: a function's name.
    pub at: Option<String>,
    /// Whether its lines have numbers. If not, there is no column for them.
    pub is_numbered: bool,
    /// So many lines are new.
    pub added: u32,
    /// So many lines went.
    pub removed: u32,
}

/// What was done to a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Some of it was changed.
    Changed,
    /// It was written as a whole. The call doesn't say whether there was one before.
    Written,
    /// It's gone.
    Deleted,
}

/// What a person copies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Copied {
    /// The text.
    Text {
        /// All that is held of it.
        text: String,
        /// So many bytes were printed before it and aren't in it.
        missing: u64,
    },
    /// It's too large for the clipboard, and has so many bytes. It can be shared as a file.
    TooLarge(u64),
}

/// Which lines are something else than a line of the text, by their places in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whats {
    /// Only these.
    Some(BTreeMap<u64, What>),
    /// Each of them is something.
    Each(Vec<What>),
}

/// A text, and where its lines begin.
#[derive(Clone, Debug)]
pub struct Body {
    /// The text.
    pub text: String,
    /// By which the screen knows it, or zero until it has heard of it.
    pub name: u64,
    /// The number of its first line.
    pub first: u64,
    /// What its lines are.
    pub whats: Whats,
    lines: Lines,
}

impl Body {
    /// A text whose lines are nothing but lines.
    pub fn new(text: String) -> Self {
        Self::with(text, Whats::Some(BTreeMap::new()))
    }

    /// A text of which some lines are something else.
    pub fn with(text: String, whats: Whats) -> Self {
        Self {
            lines: open(&text),
            text,
            name: 0,
            first: 1,
            whats,
        }
    }

    /// The text has changed.
    pub fn look_again(&mut self) {
        self.lines = open(&self.text);
    }

    /// How many lines are here.
    pub fn count(&self) -> u64 {
        self.lines.count()
    }

    /// What the page says about it.
    pub fn facts(&self, id: TextId) -> Text {
        let is_short = self.count() <= 1 && self.text.len() <= WITH_THE_PAGE;
        let is_plain = matches!(&self.whats, Whats::Some(whats) if whats.is_empty());
        Text {
            id,
            number: self.name,
            first: self.first,
            lines: self.count(),
            bytes: self.text.len() as u64,
            whole: (is_short && is_plain).then(|| self.text.trim_end_matches('\n').to_owned()),
        }
    }

    /// The lines from this one on.
    pub fn from(&self, first: u64) -> StepLines {
        let Ok(window) = self
            .lines
            .from(&mut self.text.as_bytes(), self.place(first));
        self.shown(window)
    }

    /// The lines right before this one.
    pub fn before(&self, end: u64) -> StepLines {
        let Ok(window) = self
            .lines
            .before(&mut self.text.as_bytes(), self.place(end));
        self.shown(window)
    }

    /// Where a line stands in the text that is held.
    fn place(&self, number: u64) -> u64 {
        number.saturating_sub(self.first) + 1
    }

    fn shown(&self, window: phone_documents::Window) -> StepLines {
        let lines = window.lines.into_iter().map(|line| {
            let what = match &self.whats {
                Whats::Some(whats) => whats.get(&(line.number - 1 + self.first)),
                Whats::Each(whats) => usize::try_from(line.number - 1)
                    .ok()
                    .and_then(|at| whats.get(at)),
            };
            StepLine {
                number: line.number - 1 + self.first,
                text: line.text,
                missing: line.missing,
                what: what.cloned().unwrap_or_default(),
            }
        });
        StepLines {
            lines: lines.collect(),
            more_before: window.more_before,
            more_behind: window.more_behind,
        }
    }

    /// The text as somebody else reads it. A change gets its signs back.
    pub fn whole(&self) -> Cow<'_, str> {
        match &self.whats {
            Whats::Some(_) => Cow::Borrowed(self.text.as_str()),
            Whats::Each(whats) => Cow::Owned(signed(&self.text, whats)),
        }
    }

    /// The same for the clipboard.
    pub fn copied(&self, missing: u64) -> Copied {
        let text = self.whole();
        if text.len() > COPIED {
            Copied::TooLarge(text.len() as u64)
        } else {
            Copied::Text {
                text: text.into_owned(),
                missing,
            }
        }
    }
}

fn open(text: &str) -> Lines {
    let Ok(mut lines) = Lines::open(&mut text.as_bytes(), None);
    // A document shows some thousand lines and then asks whether there should be more. The page of a step has a list that
    // simply goes on, so the screen may ask for all of them.
    while lines.below() > 0 {
        lines.show_below();
    }
    lines
}

fn signed(text: &str, whats: &[What]) -> String {
    let mut out = String::with_capacity(text.len() + 2 * whats.len());
    for (line, what) in text.split('\n').zip(whats) {
        let sign = match what {
            What::Head(head) => {
                out.push_str(&head.path);
                out.push('\n');
                continue;
            }
            What::New(_) => "+ ",
            What::Gone(_) => "- ",
            What::Same { .. } => "  ",
            _ => continue,
        };
        out.push_str(sign);
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// A text of a terminal as lines: without what colors it or moves its cursor, and with one kind of line's end.
///
/// A lone carriage return ends a line, too. A program that draws its progress over and over in one line then shows as many
/// lines, and none of it vanishes.
pub fn as_lines(text: &str) -> Cow<'_, str> {
    let text = without_escapes(text);
    if !text.contains('\r') {
        return text;
    }
    Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
}

/// Agent Foundational Toolkit takes them out. This is for what it leaves, and for the output of other tools.
pub fn without_escapes(text: &str) -> Cow<'_, str> {
    const ESCAPE: char = '\u{1B}';
    if !text.contains(ESCAPE) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(ESCAPE) {
        out.push_str(before);
        rest = &after[length_of_escape(after)..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// How many bytes behind the sign of an escape belong to it.
fn length_of_escape(after: &str) -> usize {
    let bytes = after.as_bytes();
    match bytes.first() {
        // A color, or a movement of the cursor: parameters, and one letter at the end.
        Some(b'[') => {
            let inner = |b: &&u8| (0x20..=0x3F).contains(*b);
            let length = 1 + bytes[1..].iter().take_while(inner).count();
            let has_end = bytes.get(length).is_some_and(|b| (0x40..=0x7E).contains(b));
            length + usize::from(has_end)
        }
        // A window's title, or a link: up to a bell, or to an escape and a backslash.
        Some(b']') => {
            let end = bytes.iter().position(|b| matches!(b, 0x07 | 0x1B));
            match end {
                Some(end) if bytes[end] == 0x07 => end + 1,
                Some(end) if bytes.get(end + 1) == Some(&b'\\') => end + 2,
                Some(end) => end,
                None => 1,
            }
        }
        Some(0x40..=0x5F) => 1,
        _ => 0,
    }
}
