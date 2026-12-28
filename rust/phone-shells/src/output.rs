//! What a command prints while it runs, put together from the pieces that Agent Foundational Toolkit sends.
//!
//! A piece can end anywhere, also in the middle of a line, and names the places of its bytes in what the command has
//! written. By these places nothing comes twice after a break, and what is missing is known. The places count what the
//! command wrote, and the text can be shorter, because colors are taken out and secrets are masked.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::body::{Body, What, Whats, as_lines};
use crate::shell::{End, Shell};

/// So much is held at most. The oldest lines go first.
const HELD: usize = 256 * 1024;

/// So much is left after the oldest lines have gone, so that not every further piece moves all of it.
const LEFT: usize = HELD - 32 * 1024;

/// What Agent Foundational Toolkit sends instead of a piece that may hold a secret.
const WITHHELD: &str = "[output withheld: masking context unavailable]";

/// The output of a command, as far as it's here.
#[derive(Debug)]
pub struct Printed {
    /// What was printed as lines, or the screen of a program that draws on a whole one.
    pub body: Body,
    /// So many bytes were printed before the first line that is here.
    pub earlier: u64,
    /// The body is a finished screen.
    pub is_screen: bool,
    /// How the command has ended, once its output is over.
    pub end: Option<End>,
    /// Something has come, so the next watch goes on from here.
    has_begun: bool,
    /// Up to where each of the two streams is here.
    out: u64,
    err: u64,
    /// The last piece has ended with a carriage return. Whether that is half of a line's end shows with the next one.
    half_end: bool,
    /// The line that is being written.
    line: u64,
    /// The text has changed since its lines were counted.
    is_stale: bool,
}

impl Default for Printed {
    fn default() -> Self {
        Self {
            body: Body::new(String::new()),
            earlier: 0,
            is_screen: false,
            end: None,
            has_begun: false,
            out: 0,
            err: 0,
            half_end: false,
            line: 1,
            is_stale: false,
        }
    }
}

impl Printed {
    /// What a new watch asks for. The first one gets the last 64 KB.
    pub fn params(&self, task: &str) -> Value {
        let mut params = serde_json::json!({ "task_id": task, "ansi": "strip" });
        if self.has_begun {
            params["from_offset"] = serde_json::json!({ "stdout": self.out, "stderr": self.err });
        }
        params
    }

    /// Whether there's anything to show, if only that the command has ended without a word.
    pub fn has_something(&self) -> bool {
        !self.body.text.is_empty() || self.is_screen || self.end.is_some()
    }

    /// Takes in one entry, and says whether the page changes by it.
    pub fn take(&mut self, entry: &Value) -> bool {
        let number = |value: &Value, key: &str| value.get(key).and_then(Value::as_u64);
        match entry.get("type").and_then(Value::as_str) {
            Some("start") => {
                let before = entry.get("truncated_before");
                let before = |key: &str| before.and_then(|b| number(b, key)).unwrap_or(0);
                let (out, err) = (before("stdout"), before("stderr"));
                // After a break it says again up to where nothing is sent, which is where this side has asked for more.
                let lost = out.saturating_sub(self.out) + err.saturating_sub(self.err);
                self.lose(lost);
                self.out = self.out.max(out);
                self.err = self.err.max(err);
                self.has_begun = true;
                // The first piece follows at once, and until then there's nothing to show.
                return false;
            }
            Some("chunk") => {
                let place = number(entry, "offset").zip(number(entry, "end_offset"));
                let text = entry.get("text").and_then(Value::as_str);
                let stream = match entry.get("stream").and_then(Value::as_str) {
                    Some("stdout") => &mut self.out,
                    Some("stderr") => &mut self.err,
                    _ => return false,
                };
                let (Some((from, to)), Some(text)) = (place, text) else {
                    return false;
                };
                let held = *stream;
                if to <= held {
                    return false;
                }
                *stream = to;
                self.has_begun = true;
                if from < held {
                    // It can't be cut, because its text isn't as long as its bytes. That never happens when a watch goes on
                    // from the place that it was asked for.
                    self.lose(to - held);
                    return true;
                }
                self.lose(from - held);
                if text == WITHHELD {
                    self.mark(What::Withheld);
                } else {
                    self.write(text);
                }
                self.let_go();
            }
            Some("screen") => {
                let lines = entry.get("lines").and_then(Value::as_array);
                let lines = lines.into_iter().flatten().filter_map(Value::as_str);
                let lines: Vec<&str> = lines.collect();
                let screen = as_lines(&lines.join("\n")).into_owned();
                if self.is_screen && self.body.text == screen {
                    return false;
                }
                self.has_begun = true;
                self.is_screen = true;
                self.earlier = 0;
                self.body = Body::new(screen);
                self.is_stale = false;
            }
            Some("end") => {
                let Some(row) = entry.get("row").and_then(Shell::of) else {
                    return false;
                };
                // The last bytes are held back until the end, so whatever is missing now won't come any more.
                let lost = row.out.saturating_sub(self.out) + row.err.saturating_sub(self.err);
                self.lose(lost);
                self.out = self.out.max(row.out);
                self.err = self.err.max(row.err);
                if std::mem::take(&mut self.half_end) {
                    self.push("\n");
                }
                self.end = Some(row.end);
            }
            _ => return false,
        }
        true
    }

    /// Counts the lines anew, before the page is drawn.
    pub fn settle(&mut self) {
        if std::mem::take(&mut self.is_stale) {
            self.body.look_again();
        }
    }

    /// So many bytes were printed here that nobody has sent.
    fn lose(&mut self, bytes: u64) {
        if bytes == 0 || self.is_screen {
            return;
        }
        if self.body.text.is_empty() {
            self.earlier += bytes;
        } else {
            self.mark(What::Lost(bytes));
        }
    }

    /// Puts a line of its own that says something.
    fn mark(&mut self, what: What) {
        if self.is_screen {
            return;
        }
        self.half_end = false;
        if !self.body.text.is_empty() && !self.body.text.ends_with('\n') {
            self.push("\n");
        }
        if let Whats::Some(whats) = &mut self.body.whats {
            whats.insert(self.line, what);
        }
        self.push("\n");
    }

    fn write(&mut self, text: &str) {
        if self.is_screen {
            // A program that draws on a whole screen prints what moves the cursor. The screen that comes with it is what it
            // looks like.
            return;
        }
        let mut text = text;
        if std::mem::take(&mut self.half_end) {
            text = text.strip_prefix('\n').unwrap_or(text);
            self.push("\n");
        }
        if let Some(rest) = text.strip_suffix('\r') {
            self.half_end = true;
            text = rest;
        }
        self.push(&as_lines(text));
    }

    fn push(&mut self, text: &str) {
        self.line += line_ends(text.as_bytes());
        self.body.text.push_str(text);
        self.is_stale = true;
    }

    /// Lets go of the oldest lines when there are too many.
    fn let_go(&mut self) {
        let text = &mut self.body.text;
        if text.len() <= HELD {
            return;
        }
        let least = text.len() - LEFT;
        let end = line_end(&text.as_bytes()[least - 1..]);
        let goes = match end.map(|end| least + end) {
            Some(end) if end < text.len() => end,
            // One line that is longer than all that may stay keeps its end.
            _ => {
                let before = text.floor_char_boundary(least);
                if before == least {
                    least
                } else {
                    before + text[before..].chars().next().map_or(0, char::len_utf8)
                }
            }
        };
        self.body.first += line_ends(&text.as_bytes()[..goes]);
        self.earlier += goes as u64;
        text.drain(..goes);
        if let Whats::Some(whats) = &mut self.body.whats {
            let gone = std::mem::take(whats);
            let mut gone: BTreeMap<u64, What> = gone;
            *whats = gone.split_off(&self.body.first);
            self.earlier += gone.values().map(lost).sum::<u64>();
        }
        // Lines may be asked for before the page is drawn again, and all of them have other places now. A text that has only become
        // longer can wait for its count until then.
        self.body.look_again();
        self.is_stale = false;
    }

    /// By how much a line's number differs in the stored output, so that a person who reads stays where they are when the
    /// stored form takes over: line `n` here is line `n + shift` there.
    pub fn shift(&self, stored: &Body) -> i64 {
        let here = |number: u64| i64::try_from(number).unwrap_or(i64::MAX);
        if self.earlier == 0 {
            return 0;
        }
        // The first whole lines that are here are looked for there. The very first one can be cut.
        let from = line_end(self.body.text.as_bytes()).map_or(0, |end| end + 1);
        let some = &self.body.text[from..];
        let some = &some[..some.floor_char_boundary(400)];
        let some = some.rfind('\n').map_or(some, |end| &some[..=end]);
        if !some.trim().is_empty()
            && let Some(at) = stored.text.find(some)
            && !stored.text[at..]
                .char_indices()
                .nth(1)
                .is_some_and(|(next, _)| stored.text[at + next..].contains(some))
        {
            let before = line_ends(&stored.text.as_bytes()[..at]);
            let mine = self.body.first + u64::from(from > 0);
            return here(before + 1) - here(mine);
        }
        // Otherwise both end at the same place.
        let mine = self.body.first + self.body.count();
        here(stored.first + stored.count()) - here(mine)
    }
}

/// How many bytes a line stands for that says so.
fn lost(what: &What) -> u64 {
    match what {
        What::Lost(bytes) => *bytes,
        _ => 0,
    }
}

/// Where the first line of a text ends.
fn line_end(text: &[u8]) -> Option<usize> {
    text.iter().position(|byte| *byte == b'\n')
}

/// How many lines end in a text.
fn line_ends(text: &[u8]) -> u64 {
    text.iter().filter(|byte| **byte == b'\n').count() as u64
}
