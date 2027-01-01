//! The text of an opened document, a piece at a time.
//!
//! Eight megabytes of text are never in memory together, and neither is a line of four. The file is read once from its
//! beginning to its end to find where lines begin. After that, each window reads only what it shows and at most a block in
//! front of it.

use std::ops::Range;

use phone_words::signs::belongs_to_the_last;
use sha2::{Digest, Sha256};

use crate::events::Seen;
use crate::folder::hex;
use crate::kind::{Facts, Looker};
use crate::limits::{BLOCK, LINE, MARK, MOVED, SECTION, WINDOW_BYTES, WINDOW_LINES};

/// A file on the phone, which the caller reads.
pub trait Bytes {
    /// What can go wrong.
    type Error;

    /// How many bytes it has.
    fn len(&self) -> u64;

    /// Fills `into` with the bytes from `at` on. All of them are there, because `at` and the length stay within
    /// [`len`](Self::len). If they aren't, that's an error.
    fn read(&mut self, at: u64, into: &mut [u8]) -> Result<(), Self::Error>;

    /// Whether it has none.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Bytes in memory, for tests and examples.
impl Bytes for &[u8] {
    type Error = std::convert::Infallible;

    fn len(&self) -> u64 {
        <[u8]>::len(self) as u64
    }

    fn read(&mut self, at: u64, into: &mut [u8]) -> Result<(), Self::Error> {
        let at = at as usize;
        into.copy_from_slice(&self[at..at + into.len()]);
        Ok(())
    }
}

impl Facts {
    /// What a file on the phone is, block by block. The machine does this itself for everything that it loads. It's for
    /// [`Own`](crate::Own), a copy that the phone has already.
    pub fn read<B: Bytes>(bytes: &mut B) -> Result<Self, B::Error> {
        let mut looker = Looker::default();
        blocks(bytes, |_, block| looker.take(block))?;
        Ok(looker.facts(bytes.len()))
    }
}

impl Seen {
    /// The checksum of all bytes.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// Reads a file on the phone block by block, for [`Order::Look`](crate::Order::Look).
    pub fn read<B: Bytes>(bytes: &mut B) -> Result<Self, B::Error> {
        let mut looker = Looker::default();
        let mut sum = Sha256::new();
        blocks(bytes, |_, block| {
            sum.update(block);
            looker.take(block);
        })?;
        Ok(Self {
            sha256: hex(&sum.finalize()),
            facts: looker.facts(bytes.len()),
        })
    }
}

/// Goes through the whole file in blocks.
fn blocks<B: Bytes>(bytes: &mut B, mut take: impl FnMut(u64, &[u8])) -> Result<(), B::Error> {
    let mut block = vec![0; BLOCK.min(usize::try_from(bytes.len()).unwrap_or(BLOCK))];
    let mut at = 0;
    while at < bytes.len() {
        let length = (bytes.len() - at).min(BLOCK as u64) as usize;
        bytes.read(at, &mut block[..length])?;
        take(at, &block[..length]);
        at += length as u64;
    }
    Ok(())
}

/// A line of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Its number in the whole text, counted from one.
    pub number: u64,
    /// The line without its end. Of a long one it's the beginning.
    pub text: String,
    /// So many of its bytes are missing here. When it isn't zero, the screen says that the line is cut.
    pub missing: u64,
    /// Where the whole line stands in the file, without its end, also when it's cut here.
    pub bytes: Range<u64>,
}

/// What a screen gets at a time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    /// The lines, at most 200 of them and at most 64 KB. There's always one at least, unless none was left.
    pub lines: Vec<Line>,
    /// There are lines before these that can be had without [`Lines::show_above`].
    pub more_before: bool,
    /// There are lines behind these that can be had without [`Lines::show_below`].
    pub more_behind: bool,
}

/// Where the lines of a text begin, and which of them a screen may ask for.
///
/// ```
/// use phone_documents::Lines;
///
/// let text: String = (1..=10_000).map(|n| format!("line {n}\n")).collect();
/// let mut bytes = text.as_bytes();
/// let mut lines = Lines::open(&mut bytes, Some(5_000))?;
/// assert_eq!((lines.section(), lines.count()), (4_000..8_000, 10_000));
/// assert_eq!((lines.above(), lines.below()), (3_999, 2_001));
///
/// let window = lines.from(&mut bytes, 5_000)?;
/// assert_eq!((window.lines[0].text.as_str(), window.lines.len()), ("line 5000", 200));
/// lines.show_below();
/// assert_eq!((lines.section(), lines.below()), (4_000..10_001, 0));
/// # Ok::<(), std::convert::Infallible>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    /// The number of a line and where it begins. The first is always there. Between two of them lie at most 1,024 lines
    /// and at most a block, or one line that is longer.
    marks: Vec<(u64, u64)>,
    count: u64,
    section: Range<u64>,
    line: Option<u64>,
    has_changed: bool,
}

impl Lines {
    /// Reads the text once. `line` is the one that the link points at. If the text doesn't have it, it begins at the top.
    pub fn open<B: Bytes>(bytes: &mut B, line: Option<u64>) -> Result<Self, B::Error> {
        let mut marks = vec![(1, 0)];
        let mut number = 1;
        let mut begins = 0;
        blocks(bytes, |at, block| {
            for end in memchr::memchr_iter(b'\n', block) {
                number += 1;
                begins = at + end as u64 + 1;
                let (marked, place) = marks[marks.len() - 1];
                if number - marked >= MARK || begins - place >= BLOCK as u64 {
                    marks.push((number, begins));
                }
            }
        })?;
        // The end of the last line doesn't begin another one.
        let count = if begins < bytes.len() {
            number
        } else {
            number - 1
        };
        let mut lines = Self {
            marks,
            count,
            section: 1..1,
            line: None,
            has_changed: false,
        };
        lines.begins_at(line.filter(|line| (1..=count).contains(line)));
        Ok(lines)
    }

    /// The same for a line that somebody has found in the text before, with what stood in it then, as far as all of that is known. Unlike
    /// a link it's always followed: to the same words when they stand at most 200 lines away now, or else to the number of the line, or to
    /// the last line of a text that is shorter. [`has_changed`](Self::has_changed) says when the words are nowhere there.
    ///
    /// ```
    /// use phone_documents::Lines;
    ///
    /// let mut text = "one\ntwo\nthree\n".as_bytes();
    /// let lines = Lines::open_found(&mut text, 1, Some("three"))?;
    /// assert_eq!((lines.line(), lines.has_changed()), (Some(3), false));
    /// let lines = Lines::open_found(&mut text, 9, Some("four"))?;
    /// assert_eq!((lines.line(), lines.has_changed()), (Some(3), true));
    /// # Ok::<(), std::convert::Infallible>(())
    /// ```
    pub fn open_found<B: Bytes>(
        bytes: &mut B,
        line: u64,
        found: Option<&str>,
    ) -> Result<Self, B::Error> {
        let mut lines = Self::open(bytes, None)?;
        let place = match found {
            Some(found) => lines.nearest(bytes, line, found)?,
            None => Some(line),
        };
        lines.has_changed = place.is_none();
        let place = place.unwrap_or(line).min(lines.count);
        lines.begins_at((place > 0).then_some(place));
        Ok(lines)
    }

    /// The number of the line nearest to this one that has these words. Of two that are equally far away it's the one above.
    fn nearest<B: Bytes>(
        &self,
        bytes: &mut B,
        line: u64,
        found: &str,
    ) -> Result<Option<u64>, B::Error> {
        let found = comparable(found);
        let from = line.saturating_sub(MOVED).max(1);
        let until = line.saturating_add(MOVED).min(self.count) + 1;
        let mut nearest: Option<u64> = None;
        self.read(bytes, from..until, |its| {
            let away = its.number.abs_diff(line);
            let is_nearer = nearest.is_none_or(|before| away < before.abs_diff(line));
            if is_nearer && is_the_same(&its, &found) {
                nearest = Some(its.number);
            }
            // Below the line, each next one is only further away.
            its.number < line || nearest.is_none_or(|before| away < before.abs_diff(line))
        })?;
        Ok(nearest)
    }

    fn begins_at(&mut self, line: Option<u64>) {
        let count = self.count;
        // Most of them behind it, because a link points at the beginning of what is meant.
        let last_start = count.saturating_sub(SECTION - 1).max(1);
        let start = line.map_or(1, |line| {
            line.saturating_sub(SECTION / 4).clamp(1, last_start)
        });
        self.section = start..(start + SECTION).min(count + 1);
        self.line = line;
    }

    /// How many lines the text has.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// The line that the link points at, if the text has it.
    pub fn line(&self) -> Option<u64> {
        self.line
    }

    /// What somebody had found is neither at its line nor near it any more, see [`open_found`](Self::open_found).
    pub fn has_changed(&self) -> bool {
        self.has_changed
    }

    /// The lines that a screen may ask for, by their numbers: at first 4,000.
    pub fn section(&self) -> Range<u64> {
        self.section.clone()
    }

    /// So many lines are above the section. If it isn't zero, the page says "more above".
    pub fn above(&self) -> u64 {
        self.section.start - 1
    }

    /// So many lines are below the section. If it isn't zero, the page says "more below".
    pub fn below(&self) -> u64 {
        self.count + 1 - self.section.end
    }

    /// The person wants to see more above. Up to 4,000 lines come to the section.
    pub fn show_above(&mut self) {
        self.section.start = self.section.start.saturating_sub(SECTION).max(1);
    }

    /// The person wants to see more below. Up to 4,000 lines come to the section.
    pub fn show_below(&mut self) {
        self.section.end = (self.section.end + SECTION).min(self.count + 1);
    }

    /// The lines from this one on.
    pub fn from<B: Bytes>(&self, bytes: &mut B, first: u64) -> Result<Window, B::Error> {
        let first = first.clamp(self.section.start, self.section.end);
        let end = (first + WINDOW_LINES as u64).min(self.section.end);
        let mut lines = Vec::new();
        let mut size = 0;
        self.read(bytes, first..end, |line| {
            size += line.text.len();
            let fits = size <= WINDOW_BYTES || lines.is_empty();
            if fits {
                lines.push(line);
            }
            fits
        })?;
        Ok(self.window(lines, first))
    }

    /// The number of the line in which this byte stands. The end of a line belongs to it.
    pub fn at<B: Bytes>(&self, bytes: &mut B, place: u64) -> Result<u64, B::Error> {
        let mark = self.marks.partition_point(|(_, begins)| *begins <= place) - 1;
        let (mut number, mut at) = self.marks[mark];
        let end = place.min(bytes.len());
        let mut block = Vec::new();
        while at < end {
            block.resize((end - at).min(BLOCK as u64) as usize, 0);
            bytes.read(at, &mut block)?;
            number += memchr::memchr_iter(b'\n', &block).count() as u64;
            at += block.len() as u64;
        }
        Ok(number.min(self.count.max(1)))
    }

    /// One line, whether or not the section has it. `None` if the text has no such line.
    pub(crate) fn line_of<B: Bytes>(
        &self,
        bytes: &mut B,
        number: u64,
    ) -> Result<Option<Line>, B::Error> {
        let mut found = None;
        if (1..=self.count).contains(&number) {
            self.read(bytes, number..number + 1, |line| {
                found = Some(line);
                false
            })?;
        }
        Ok(found)
    }

    /// The lines right before this one, for a person who scrolls up.
    pub fn before<B: Bytes>(&self, bytes: &mut B, end: u64) -> Result<Window, B::Error> {
        let end = end.clamp(self.section.start, self.section.end);
        let first = end
            .saturating_sub(WINDOW_LINES as u64)
            .max(self.section.start);
        let mut lines = std::collections::VecDeque::new();
        let mut size = 0;
        self.read(bytes, first..end, |line| {
            size += line.text.len();
            lines.push_back(line);
            // Those at the end count, because the person comes from there.
            while size > WINDOW_BYTES && lines.len() > 1 {
                size -= lines.pop_front().map_or(0, |line: Line| line.text.len());
            }
            true
        })?;
        let first = lines.front().map_or(end, |line| line.number);
        Ok(self.window(lines.into(), first))
    }

    fn window(&self, lines: Vec<Line>, first: u64) -> Window {
        let next = first + lines.len() as u64;
        Window {
            more_before: first > self.section.start,
            more_behind: next < self.section.end,
            lines,
        }
    }

    /// Gives these lines to `take`, as long as it wants more.
    fn read<B: Bytes>(
        &self,
        bytes: &mut B,
        wanted: Range<u64>,
        mut take: impl FnMut(Line) -> bool,
    ) -> Result<(), B::Error> {
        if wanted.is_empty() {
            return Ok(());
        }
        let mark = self
            .marks
            .partition_point(|(number, _)| *number <= wanted.start)
            - 1;
        let (mut number, mut at) = self.marks[mark];
        let mut next_mark = mark + 1;
        let mut block = Vec::new();
        let mut line = Growing::default();
        let mut begins = at;
        while at < bytes.len() {
            let length = (bytes.len() - at).min(BLOCK as u64) as usize;
            block.resize(length, 0);
            bytes.read(at, &mut block)?;
            let mut from = 0;
            let mut jump = None;
            while from < length {
                let end = memchr::memchr(b'\n', &block[from..]).map(|end| from + end);
                let is_wanted = number >= wanted.start;
                line.take(&block[from..end.unwrap_or(length)], is_wanted);
                let Some(end) = end else {
                    // The rest of a line that is longer than a block is counted and not read, once what is shown of it is
                    // there.
                    if is_wanted && line.held.len() < GROWN {
                        break;
                    }
                    let next = self
                        .marks
                        .get(next_mark)
                        .filter(|(next, _)| *next == number + 1);
                    let ends_at = next.map(|(_, begins)| begins - 1);
                    let ends_at = ends_at.or((number == self.count).then(|| bytes.len()));
                    if let Some(ends_at) =
                        ends_at.filter(|ends_at| *ends_at > at + length as u64 + 1)
                    {
                        // Its last byte is read all the same: it can belong to the end of the line.
                        line.whole += ends_at - 1 - (at + length as u64);
                        jump = Some(ends_at - 1);
                    }
                    break;
                };
                if is_wanted && !take(line.end(number, begins)) {
                    return Ok(());
                }
                line = Growing::default();
                begins = at + end as u64 + 1;
                number += 1;
                while self
                    .marks
                    .get(next_mark)
                    .is_some_and(|(marked, _)| *marked <= number)
                {
                    next_mark += 1;
                }
                if number >= wanted.end {
                    return Ok(());
                }
                from = end + 1;
            }
            at = jump.unwrap_or(at + length as u64);
        }
        // The last line of a text often has no end.
        if line.whole > 0 && number >= wanted.start {
            take(line.end(number, begins));
        }
        Ok(())
    }
}

/// Bytes that are no text stand as this sign in what was found and in a line of the file. How many of them make one sign isn't the same
/// everywhere, so several in a row count as one.
fn comparable(text: &str) -> String {
    let text = text.strip_suffix('\n').unwrap_or(text);
    let text = text.strip_suffix('\r').unwrap_or(text);
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let mut comparable = String::with_capacity(text.len());
    for sign in text.chars() {
        if sign != char::REPLACEMENT_CHARACTER || !comparable.ends_with(sign) {
            comparable.push(sign);
        }
    }
    comparable
}

/// Whether a line has these words, which are [`comparable`] already.
fn is_the_same(line: &Line, found: &str) -> bool {
    let text = comparable(&line.text);
    if line.missing == 0 {
        return text == found;
    }
    // Only the beginning of a very long line is here. The other words have to be as long as all of it.
    let begins = text.trim_end_matches(char::REPLACEMENT_CHARACTER);
    let has_strange_bytes = found.contains(char::REPLACEMENT_CHARACTER);
    let whole = line.bytes.end - line.bytes.start;
    found.starts_with(begins) && (has_strange_bytes || found.len() as u64 == whole)
}

/// So much of a line is held at most. It's a little more than is shown, to see whether the next sign belongs to the last
/// letter.
const GROWN: usize = LINE + 8;

/// A line while it's read. Only as much of it is held as can be shown.
#[derive(Default)]
struct Growing {
    held: Vec<u8>,
    whole: u64,
    last: u8,
}

impl Growing {
    fn take(&mut self, bytes: &[u8], is_wanted: bool) {
        let missing = GROWN.saturating_sub(self.held.len());
        if is_wanted {
            self.held
                .extend_from_slice(&bytes[..missing.min(bytes.len())]);
        }
        self.whole += bytes.len() as u64;
        self.last = bytes.last().copied().unwrap_or(self.last);
    }

    /// `begins` is where the line stands in the file.
    fn end(&self, number: u64, mut begins: u64) -> Line {
        let mut whole = self.whole;
        let mut held = &self.held[..];
        if self.last == b'\r' {
            whole -= 1;
            held = &held[..held.len().min(whole as usize)];
        }
        // The mark in front of a text that some programs of Windows write.
        if number == 1 && held.starts_with(b"\xEF\xBB\xBF") {
            whole -= 3;
            begins += 3;
            held = &held[3..];
        }
        let shown = if whole > LINE as u64 {
            &held[..letters(held)]
        } else {
            held
        };
        Line {
            number,
            text: String::from_utf8_lossy(shown).into_owned(),
            missing: whole - shown.len() as u64,
            bytes: begins..begins + whole,
        }
    }
}

/// Makes a part of a text larger where it begins or ends inside of a letter: an accent, a color of skin or the second half
/// of a joined emoji belongs to what stands before it. `part` has to begin and end between two signs.
pub fn whole_letters(text: &str, part: Range<usize>) -> Range<usize> {
    let goes_on = |at: usize| {
        text[at..].chars().next().is_some_and(belongs_to_the_last)
            || at < text.len() && text[..at].ends_with('\u{200D}')
    };
    let mut start = part.start;
    while start > 0 && goes_on(start) {
        start = text[..start]
            .char_indices()
            .next_back()
            .map_or(0, |(at, _)| at);
    }
    let mut end = part.end;
    while goes_on(end) {
        end += text[end..].chars().next().map_or(0, char::len_utf8);
    }
    start..end
}

/// Where a line that is too long is cut: at most at the limit, and never inside of a letter.
fn letters(held: &[u8]) -> usize {
    let is_inside = |at: usize| held.get(at).is_some_and(|b| b & 0xC0 == 0x80);
    let sign = |at: usize| {
        let bytes = &held[at..];
        let end = (1..=4).find(|end| !is_inside(at + end)).unwrap_or(1);
        let text = bytes
            .get(..end)
            .and_then(|bytes| std::str::from_utf8(bytes).ok());
        text.and_then(|text| text.chars().next())
    };
    let before = |at: usize| (0..at).rev().find(|at| !is_inside(*at)).unwrap_or(0);
    let mut end = LINE.min(held.len());
    if is_inside(end) {
        end = before(end);
    }
    let cut = end;
    // An accent or a color of skin stands behind its letter, and what joins two emoji stands between them.
    while end > 0
        && (sign(end).is_some_and(belongs_to_the_last) || sign(before(end)) == Some('\u{200D}'))
    {
        end = before(end);
    }
    // A row of a thousand accents isn't a letter.
    if end + 200 < cut { cut } else { end }
}
