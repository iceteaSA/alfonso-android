//! From what the shared crate says that a tool's page shows to the flat list that a screen draws.
//!
//! The parts are those that a maker's page has, so the same rules hold: a tap leads only to pages of the app, signs that nobody can see
//! are written as codes, and long texts are cut. A text is cut before it's copied: the crate's parts are ranges of the call's one text,
//! which can hold megabytes.

use std::collections::BTreeMap;
use std::ops::Range;

use occipital_call_view as call_view;
use occipital_call_view::{CompletionMark, DiffLine, Fold, Format, Party, View};

use crate::card::{
    ChangedLine, ChangedPlace, Changes, Copies, Fact, FileChange, How, LineKind, Lines, MatchGroup,
    Matches, NumberedLine, PageCard, Part, Shows, Source, SourceKind, State, StateKind, StateRow,
    Tone, Width,
};
use crate::limits::{
    CELL, DETAIL, LABEL, LAID_OUT, LINE, TITLE, TOOL_LINES, TOOL_PARTS, TOOL_TEXT,
};
use crate::opens::{CanOpen, Opens};
use crate::parts::split;
use crate::seen;

/// A sentence, a fact and the text of a box have so many signs at most, as on a maker's page. A longer text gets a part of its own.
const SENTENCE: usize = 10 * DETAIL;

/// The page, and what the call calls the Fonsos on it. `None` if there's nothing on it. `own` is the Fonso whose call it is, and
/// `is_a_room` says that the call is about a room, so whoever has no id among those that a message is for is one.
pub(crate) fn card(
    view: View,
    can_open: &CanOpen,
    own: &str,
    is_a_room: bool,
) -> Option<(PageCard, BTreeMap<String, String>)> {
    let mut maker = Maker {
        can_open,
        own,
        is_a_room,
        lines: TOOL_LINES,
        text: TOOL_TEXT,
        parts: Vec::new(),
        names: BTreeMap::new(),
    };
    let mut action = view.action;
    let all = view.parts.len();
    let mut parts = view.parts.into_iter().zip(0..).peekable();
    let mut left_out = 0;
    // Whether the last part was a caption without a word beside it, so that it would stand above nothing if its part is empty.
    let mut is_only_a_caption = false;
    while let Some((part, nth)) = parts.next() {
        if !is_at_the_top(&part) {
            maker.action(action.take());
        }
        if maker.parts.len() >= TOOL_PARTS {
            left_out = all - nth;
            break;
        }
        let is_caption =
            matches!(&part, call_view::Part::Caption { facts, .. } if facts.is_empty());
        let before = maker.parts.len();
        maker.part(part, parts.peek().map(|(next, _)| next));
        if maker.parts.len() == before && is_only_a_caption {
            maker.parts.pop();
        }
        is_only_a_caption = is_caption;
    }
    maker.action(action);
    if left_out > 0 {
        maker.left_out(left_out);
    }
    let parts = maker.parts;
    (!parts.is_empty()).then_some((PageCard { parts }, maker.names))
}

/// Whether a part only says what the call is about or how it stands. A page begins with these, and its button follows them.
fn is_at_the_top(part: &call_view::Part) -> bool {
    use call_view::Part;
    matches!(
        part,
        Part::Facts(_)
            | Part::Table { .. }
            | Part::State { .. }
            | Part::Outcome(_)
            | Part::Parties { .. }
    )
}

/// A part as all of them are here: over the whole width, and in none of the others.
pub(crate) fn part_of(shows: Shows) -> Part {
    Part {
        inside: None,
        width: Width::Whole,
        shows,
    }
}

fn small(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// How long a text is, without counting more than is needed to say that it's too long.
fn is_longer(text: &str, most: usize) -> bool {
    text.chars().nth(most).is_some()
}

/// The crate writes some captions in capitals and some not. All of them read alike here. A name that isn't all capitals stays.
fn caption_words(label: &str) -> String {
    let label = seen::line(label.trim(), TITLE);
    if label.chars().any(char::is_lowercase) {
        return label;
    }
    let mut letters = label.chars();
    let first = letters.next();
    first
        .into_iter()
        .chain(letters.flat_map(char::to_lowercase))
        .collect()
}

fn bytes(ranges: &[Range<usize>]) -> Vec<(usize, usize)> {
    ranges
        .iter()
        .map(|range| (range.start, range.end))
        .collect()
}

pub(crate) fn kind_of(tone: call_view::Tone, runs: bool) -> StateKind {
    match tone {
        _ if runs => StateKind::Runs,
        call_view::Tone::Success => StateKind::Accepted,
        call_view::Tone::Danger => StateKind::Failed,
        call_view::Tone::Muted | call_view::Tone::Warning => StateKind::Info,
    }
}

/// A page while its list is made.
struct Maker<'a> {
    can_open: &'a CanOpen,
    own: &'a str,
    is_a_room: bool,
    /// So many lines and bytes of text may still come on the page.
    lines: usize,
    text: usize,
    parts: Vec<Part>,
    names: BTreeMap<String, String>,
}

impl Maker<'_> {
    fn put(&mut self, shows: Shows) {
        self.parts.push(part_of(shows));
    }

    /// Says that so many more things aren't here.
    fn left_out(&mut self, many: usize) {
        self.put(Shows::Rows {
            rows: Vec::new(),
            left_out: small(many),
        });
    }

    fn part(&mut self, part: call_view::Part, next: Option<&call_view::Part>) {
        use call_view::Part;
        match part {
            Part::Caption {
                label,
                facts,
                copies,
            } => {
                let copies = copies.and_then(|text| self.copies(&text, next));
                self.put(Shows::Caption {
                    label: caption_words(&label),
                    facts: facts.iter().map(|fact| seen::line(fact, TITLE)).collect(),
                    copies,
                });
            }
            Part::Output { text, fold, format } => self.output(&text, fold, format),
            Part::Words { text, fold } => {
                self.source(&text, SourceKind::Markdown, fold.is_some());
            }
            Part::Facts(facts) => {
                let words: Vec<String> = facts.iter().map(call_view::Fact::words).collect();
                self.hint(&words.join(" · "));
            }
            Part::Hint { text, .. } => self.hint(&text),
            Part::Table { rows, refusal } => {
                if let Some(refusal) = refusal {
                    self.refusal(&refusal);
                }
                self.table(&rows);
            }
            Part::Outcome(outcome) => {
                let kind = kind_of(outcome.tone, outcome.running);
                self.state(kind, false, &outcome.label);
            }
            Part::State {
                kind,
                words,
                beside,
            } => {
                let is_package = |mark| mark == CompletionMark::Package;
                let (kind, delivery) = match kind {
                    call_view::StateKind::Running => (StateKind::Runs, false),
                    call_view::StateKind::Ended(mark) => (StateKind::Ended, is_package(mark)),
                    call_view::StateKind::Accepted(mark) => (StateKind::Accepted, is_package(mark)),
                    call_view::StateKind::Failed => (StateKind::Failed, false),
                    call_view::StateKind::Info => (StateKind::Info, false),
                };
                self.state(kind, delivery, &words);
                self.hint(beside.as_deref().unwrap_or_default());
            }
            Part::Lines {
                path,
                first,
                lines,
                more,
                // For a page that says how many lines there are, or which ones. Here each line has its number beside it.
                some_of_file: _,
            } => {
                let numbered = (lines.iter().enumerate())
                    .map(|(nth, text)| (first.checked_add(nth as u64), &**text));
                self.lines(&path, false, numbered);
                self.hint(more.as_deref().unwrap_or_default());
            }
            Part::LinesAt {
                path,
                label,
                rows,
                more,
            } => {
                if !label.trim().is_empty() {
                    self.put(Shows::Caption {
                        label: caption_words(&label),
                        facts: Vec::new(),
                        copies: None,
                    });
                }
                let numbered = rows.iter().map(|(number, text)| (Some(*number), &**text));
                self.lines(&path, true, numbered);
                self.hint(more.as_deref().unwrap_or_default());
            }
            Part::Matches(files) => {
                let groups = files.iter().map(|file| Found {
                    title: seen::line_cut_in_the_middle(&file.path, TITLE),
                    detail: String::new(),
                    fonso: None,
                    lines: (file.lines.iter())
                        .map(|line| (Some(line.number), &*line.text, &*line.spans))
                        .collect(),
                });
                self.matches(groups);
            }
            Part::SourceMatches(sources) => {
                let groups = sources.iter().map(|source| Found {
                    title: seen::line(&source.name, TITLE),
                    detail: seen::line(source.detail.as_deref().unwrap_or_default(), DETAIL),
                    fonso: source.agent.as_deref(),
                    lines: (source.lines.iter())
                        .map(|line| (None, &*line.text, &*line.spans))
                        .collect(),
                });
                self.matches(groups);
            }
            Part::Changes(changes) => self.changes(&changes),
            Part::Picture(file) => match file.sha256 {
                Some(sha256) => self.put(Shows::Picture { name: sha256 }),
                // Nothing can load it, so its words are all that there is.
                None => {
                    let detail = file.detail.unwrap_or_default();
                    let words = [file.name, detail];
                    let words = words.iter().filter(|words| !words.is_empty());
                    let words: Vec<&str> = words.map(String::as_str).collect();
                    self.hint(&words.join(" · "));
                }
            },
            Part::Parties { from, to, note } => self.parties(&from, &to, note.as_deref()),
            Part::Rows(rows) => self.rows(&rows),
        }
    }

    /* --------------------------------------------------------------- texts */

    /// One line of the page, cut to so many signs and to the room that is left. `None` if there's no room for another one.
    fn line(&mut self, line: &str, most: usize) -> Option<String> {
        if self.lines == 0 || self.text == 0 {
            return None;
        }
        // Only what has room is looked at, however long the line is.
        let room = line.floor_char_boundary(self.text);
        let mut shown = seen::lines(&line[..room], most);
        if room < line.len() && !shown.ends_with('…') {
            shown.push('…');
        }
        self.lines -= 1;
        // The break behind it counts, too.
        self.text = self.text.saturating_sub(shown.len() + 1);
        Some(shown)
    }

    /// The same for a line in which something is marked.
    fn marked(&mut self, line: &str, marks: &[Range<usize>]) -> Option<(String, Vec<(u32, u32)>)> {
        if self.lines == 0 || self.text == 0 {
            return None;
        }
        self.lines -= 1;
        let (text, marks) = seen::marked(line, &bytes(marks));
        self.text = self.text.saturating_sub(text.len() + 1);
        Some((text, marks))
    }

    /// A text as it is, with as many of its lines as there's room for.
    fn source(&mut self, text: &str, kind: SourceKind, folds: bool) {
        if text.trim().is_empty() {
            return;
        }
        // A paragraph of written words is one long line, and a page shows all of it.
        let is_prose = matches!(kind, SourceKind::Markdown | SourceKind::Plain);
        let most = if is_prose { usize::MAX } else { LINE };
        let mut shown = String::new();
        let mut held = 0;
        for line in split(text) {
            let Some(line) = self.line(line, most) else {
                break;
            };
            if held > 0 {
                shown.push('\n');
            }
            shown.push_str(&line);
            held += 1;
        }
        self.put(Shows::Source(Source {
            text: shown,
            written: None,
            kind,
            folds,
            left_out: small(split(text).count() - held),
        }));
    }

    fn output(&mut self, text: &str, fold: Fold, format: Format) {
        let laid_out = matches!(format, Format::Json)
            .then(|| laid_out(text))
            .flatten();
        let language = match format {
            Format::Json => laid_out.is_some().then(|| "json".to_owned()),
            // The ending of the file's name stands for the language: the colors know `js` as well as `javascript`.
            Format::Source(file) => file.rsplit_once('.').map(|(_, ending)| ending.to_owned()),
            Format::Literal => None,
        };
        let text = laid_out.as_deref().unwrap_or(text);
        let folds = match fold {
            Fold::Whole => false,
            // Two lines more than what stays in sight aren't worth folding.
            Fold::Preview { head, tail } => split(text).nth(head + tail + 2).is_some(),
        };
        self.source(text, SourceKind::Code { language }, folds);
    }

    /// What the Copy of a caption takes. Nearly always it's the text of the card below it, which isn't sent twice.
    fn copies(&self, text: &str, next: Option<&call_view::Part>) -> Option<Copies> {
        use call_view::Part;
        if text.trim().is_empty() {
            return None;
        }
        if let Some(Part::Output { text: below, .. } | Part::Words { text: below, .. }) = next
            && *below == *text
        {
            return Some(Copies::Below);
        }
        let room = text.floor_char_boundary(self.text);
        (room > 0).then(|| Copies::Text(text[..room].to_owned()))
    }

    fn hint(&mut self, text: &str) {
        let text = text.trim();
        if is_longer(text, SENTENCE) {
            self.source(text, SourceKind::Plain, true);
        } else if !text.is_empty() {
            self.put(Shows::Hint(seen::lines(text, SENTENCE)));
        }
    }

    /// How something stands. A call that has failed can say it with a whole page of text. Then this says how it begins, and all of it
    /// stands below.
    fn state(&mut self, kind: StateKind, delivery: bool, words: &str) {
        let words = words.trim();
        if words.is_empty() {
            return;
        }
        self.put(Shows::State(State {
            kind,
            text: seen::lines(words, DETAIL),
            delivery,
        }));
        if is_longer(words, DETAIL) {
            self.source(words, SourceKind::Code { language: None }, true);
        }
    }

    /// Why the call did nothing. It's cut as a state is.
    fn refusal(&mut self, refusal: &call_view::Refusal) {
        let title = refusal.title.trim();
        let detail = refusal.detail.as_deref().unwrap_or_default().trim();
        let is_a_title = !title.contains('\n') && !is_longer(title, TITLE);
        let joined;
        let (title, text) = if is_a_title {
            (title, detail)
        } else if detail.is_empty() {
            ("", title)
        } else {
            joined = format!("{title}\n{detail}");
            ("", joined.as_str())
        };
        let is_long = is_longer(text, SENTENCE);
        self.put(Shows::Callout {
            tone: Tone::Bad,
            title: seen::line(title, TITLE),
            text: seen::lines(text, if is_long { DETAIL } else { SENTENCE }),
        });
        if is_long {
            self.source(text, SourceKind::Code { language: None }, true);
        }
    }

    /* --------------------------------------------------------------- lists */

    fn table(&mut self, rows: &[call_view::TableRow]) {
        let (long, short): (Vec<_>, Vec<_>) =
            (rows.iter()).partition(|row| is_longer(row.text.trim(), SENTENCE));
        let mut facts = Vec::new();
        for row in &short {
            let Some(text) = self.line(row.text.trim(), SENTENCE) else {
                break;
            };
            facts.push(Fact {
                label: seen::line(&row.name, LABEL),
                text,
                detail: seen::line(row.code.as_deref().unwrap_or_default(), CELL),
            });
        }
        let gone = short.len() - facts.len();
        if !facts.is_empty() {
            self.put(Shows::Facts { facts });
        }
        if gone > 0 {
            self.left_out(gone);
        }
        for row in long {
            self.put(Shows::Caption {
                label: seen::line(&row.name, TITLE),
                facts: Vec::new(),
                copies: Some(Copies::Below),
            });
            self.source(&row.text, SourceKind::Code { language: None }, true);
        }
    }

    fn lines<'t>(
        &mut self,
        path: &str,
        sparse: bool,
        all: impl ExactSizeIterator<Item = (Option<u64>, &'t str)>,
    ) {
        let count = all.len();
        if count == 0 {
            return;
        }
        let mut lines = Vec::new();
        for (number, text) in all {
            let Some((text, marks)) = self.marked(text, &[]) else {
                break;
            };
            lines.push(NumberedLine {
                number,
                text,
                marks,
                spot: None,
            });
        }
        self.put(Shows::Lines(Lines {
            path: seen::line_cut_in_the_middle(path, TITLE),
            left_out: small(count - lines.len()),
            lines,
            sparse,
            total: None,
        }));
    }

    fn matches<'t>(&mut self, all: impl Iterator<Item = Found<'t>>) {
        let mut groups = Vec::new();
        let mut left_out = 0;
        for found in all {
            let mut lines = Vec::new();
            for (number, text, marks) in &found.lines {
                let Some((text, marks)) = self.marked(text, marks) else {
                    break;
                };
                lines.push(NumberedLine {
                    number: *number,
                    text,
                    marks,
                    spot: None,
                });
            }
            left_out += found.lines.len() - lines.len();
            if lines.is_empty() && !found.lines.is_empty() {
                continue;
            }
            let title = found.title;
            groups.push(MatchGroup {
                opens: found.fonso.and_then(|id| self.fonso(id, &title)),
                title,
                detail: found.detail,
                file: None,
                lines,
            });
        }
        if !groups.is_empty() || left_out > 0 {
            self.put(Shows::Matches(Matches {
                groups,
                shown: None,
                total: None,
                left_out: small(left_out),
            }));
        }
    }

    fn changes(&mut self, all: &[call_view::Change]) {
        let mut files = Vec::new();
        let mut left_out = 0;
        for change in all {
            let mut file = FileChange {
                path: seen::line_cut_in_the_middle(&change.path, TITLE),
                was: String::new(),
                how: How::Changed,
                added: 0,
                removed: 0,
                places: Vec::new(),
            };
            for hunk in &change.hunks {
                let mut lines = Vec::new();
                let mut plain = hunk.plain.iter().peekable();
                for (nth, line) in hunk.hunk.lines.iter().enumerate() {
                    while let Some(one) = plain.next_if(|one| one.before <= nth) {
                        self.plain_line(one, &mut lines, &mut left_out);
                    }
                    self.changed_line(hunk, nth, line, &mut file, &mut lines, &mut left_out);
                }
                for one in plain {
                    self.plain_line(one, &mut lines, &mut left_out);
                }
                if !lines.is_empty() {
                    file.places.push(ChangedPlace {
                        title: seen::line(&hunk.title, TITLE),
                        lines,
                    });
                }
            }
            if !file.path.is_empty() || !file.places.is_empty() {
                files.push(file);
            }
        }
        if !files.is_empty() {
            self.put(Shows::Changes(Changes {
                files,
                left_out: small(left_out),
            }));
        }
    }

    fn plain_line(
        &mut self,
        line: &call_view::PartPlainLine,
        lines: &mut Vec<ChangedLine>,
        left_out: &mut usize,
    ) {
        match self.marked(&line.text, &line.marks) {
            Some((text, marks)) => lines.push(ChangedLine {
                kind: LineKind::Plain,
                old: None,
                new: None,
                text,
                marks,
            }),
            None => *left_out += 1,
        }
    }

    /// A line that a change has touched, or that stands beside one. It counts for its file, also when it has no room any more.
    fn changed_line(
        &mut self,
        hunk: &call_view::PartHunk,
        nth: usize,
        line: &DiffLine,
        file: &mut FileChange,
        lines: &mut Vec<ChangedLine>,
        left_out: &mut usize,
    ) {
        let (kind, old, new, text, words) = match line {
            DiffLine::Same { old, new, text } => {
                (LineKind::Same, Some(*old), Some(*new), text, &[][..])
            }
            DiffLine::Removed { old, text, words } => {
                file.removed += 1;
                (LineKind::Gone, Some(*old), None, text, &words[..])
            }
            DiffLine::Added { new, text, words } => {
                file.added += 1;
                (LineKind::New, None, Some(*new), text, &words[..])
            }
        };
        // Marks that were given take the place of those that were worked out.
        let marks = hunk.marks.get(&nth).map_or(words, Vec::as_slice);
        let Some((text, marks)) = self.marked(text, marks) else {
            *left_out += 1;
            return;
        };
        lines.push(ChangedLine {
            kind,
            old: old.filter(|_| hunk.numbered),
            new: new.filter(|_| hunk.numbered),
            text,
            marks,
        });
    }

    fn rows(&mut self, all: &[call_view::Row]) {
        let mut rows = Vec::new();
        for row in all {
            let detail = row.detail.as_deref().unwrap_or_default().trim();
            // It can be a message or a post of several lines.
            let Some(detail) = self.line(detail, SENTENCE) else {
                break;
            };
            let label = seen::line(&row.label, TITLE);
            let state = row.state.as_ref().map(|(tone, words)| State {
                kind: kind_of(*tone, false),
                text: seen::line(words, DETAIL),
                delivery: false,
            });
            rows.push(StateRow {
                opens: (row.agent.as_deref()).and_then(|id| self.fonso(id, &label)),
                label,
                detail,
                state,
                is_file: false,
            });
        }
        if !all.is_empty() {
            self.put(Shows::Rows {
                left_out: small(all.len() - rows.len()),
                rows,
            });
        }
    }

    /* -------------------------------------------------------------- Fonsos */

    /// The page of a Fonso that a row is about. With it comes its creature. Nothing leads from a Fonso to itself.
    fn fonso(&mut self, id: &str, name: &str) -> Option<Opens> {
        self.is_called(id, name);
        let opens = self.can_open.of(&format!("peer:{id}"));
        opens.filter(|_| id != self.own)
    }

    /// Keeps what the call calls a Fonso, unless that's its id.
    fn is_called(&mut self, id: &str, name: &str) {
        if !name.trim().is_empty() && name != id {
            let name = seen::line(name, LABEL);
            self.names.entry(id.to_owned()).or_insert(name);
        }
    }

    /// Whoever has an id stands there by it, and the screen draws its creature. For everybody else there's only the name.
    fn who(&mut self, party: &Party) -> String {
        match &party.agent {
            Some(id) => {
                self.is_called(id, &party.name);
                seen::line(id, LABEL)
            }
            None => seen::line(&party.name, LABEL),
        }
    }

    fn parties(&mut self, from: &Party, to: &[Party], note: Option<&str>) {
        let is_a_room = |party: &&Party| self.is_a_room && party.agent.is_none();
        let (rooms, to): (Vec<&Party>, Vec<&Party>) = to.iter().partition(is_a_room);
        let shows = Shows::Parties {
            from: self.who(from),
            to: to.into_iter().map(|party| self.who(party)).collect(),
            room: rooms
                .first()
                .map_or_else(String::new, |room| seen::line(&room.name, TITLE)),
            note: seen::line(note.unwrap_or_default(), DETAIL),
        };
        self.put(shows);
    }

    /// The page's one button, if the app has the page that it leads to.
    fn action(&mut self, action: Option<call_view::Action>) {
        let Some(action) = action else { return };
        let (call_view::Opens::Work(id) | call_view::Opens::Ask(id) | call_view::Opens::Link(id)) =
            &action.opens;
        if let Some(opens) = self.can_open.of(id) {
            let label = seen::line(&action.label, TITLE);
            self.put(Shows::Opens { opens, label });
        }
    }
}

/// A line with its number and what is marked in it.
type FoundLine<'a> = (Option<u64>, &'a str, &'a [Range<usize>]);

/// What was found in one place.
struct Found<'a> {
    title: String,
    detail: String,
    fonso: Option<&'a str>,
    lines: Vec<FoundLine<'a>>,
}

/// A JSON text as a person reads it, each member on a line of its own. `None` if it isn't one.
fn laid_out(text: &str) -> Option<String> {
    if text.len() > LAID_OUT {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    serde_json::to_string_pretty(&value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_caption_in_capitals_reads_like_the_others() {
        for (label, words) in [
            ("OUTPUT", "Output"),
            ("OUTPUT, WHEN IT ENDED", "Output, when it ended"),
            ("Why it matters", "Why it matters"),
            ("station_read", "station_read"),
            ("", ""),
        ] {
            assert_eq!(caption_words(label), words);
        }
    }

    /// The shared crate can say that lines of a file were changed, but doesn't do it for any tool yet. So no sample call has this part.
    #[test]
    #[allow(clippy::single_range_in_vec_init)]
    fn a_change_keeps_its_numbers_its_marks_and_the_lines_between() {
        let hunk = |numbered| call_view::PartHunk {
            hunk: call_view::Hunk {
                old_start: 4,
                new_start: 4,
                section: None,
                lines: vec![
                    DiffLine::Same {
                        old: 4,
                        new: 4,
                        text: "north".into(),
                    },
                    DiffLine::Removed {
                        old: 5,
                        text: "old quay".into(),
                        words: vec![0..3],
                    },
                    DiffLine::Added {
                        new: 5,
                        text: "new quay".into(),
                        words: vec![0..3],
                    },
                ],
            },
            numbered,
            title: "fn quay".into(),
            plain: vec![call_view::PartPlainLine {
                before: 1,
                text: "a note".into(),
                marks: Vec::new(),
            }],
            marks: [(2, vec![4..8])].into(),
        };
        let view = View {
            parts: vec![call_view::Part::Changes(vec![call_view::Change {
                path: "src/quay.rs".into(),
                hunks: vec![hunk(true), hunk(false)],
            }])],
            ..View::default()
        };
        let (page, _) = card(view, &CanOpen::default(), "", false).unwrap();
        let [
            Part {
                shows: Shows::Changes(changes),
                ..
            },
        ] = &page.parts[..]
        else {
            panic!("{page:?}");
        };
        let [file] = &changes.files[..] else {
            panic!("{changes:?}");
        };
        assert_eq!((file.added, file.removed, file.places.len()), (2, 2, 2));
        let lines: Vec<_> = (file.places.iter().flat_map(|place| &place.lines))
            .map(|line| (line.kind, line.old, line.new, &*line.text, &*line.marks))
            .collect();
        let whole = [
            (LineKind::Same, Some(4), Some(4), "north", &[][..]),
            (LineKind::Plain, None, None, "a note", &[][..]),
            (LineKind::Gone, Some(5), None, "old quay", &[(0, 3)][..]),
            (LineKind::New, None, Some(5), "new quay", &[(4, 8)][..]),
        ];
        assert_eq!(lines[..4], whole);
        assert!(
            lines[4..]
                .iter()
                .all(|(_, old, new, ..)| (old, new) == (&None, &None))
        );
    }
}
