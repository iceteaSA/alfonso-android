//! Builds the page: every note with what hangs on it, and the bar.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::anchor::Passage;
use crate::events::{DraftId, NoteKey, ReviewId, Standing};
use crate::held::Own;
use crate::limits::SENDING;
use crate::machine::{Notes, Touched};
use crate::page::{
    AnswerRow, Bar, Before, Changed, Earlier, Kept, LastCopy, Mark, OwnMark, Page, Row, Spot,
    Stands, Takes, Way, WayOut,
};
use crate::review::{Author, Note, State};
use crate::versions;
use crate::written::{Set, WrittenAnswer, WrittenMark, WrittenNote};

/// One note, wherever it is known from.
pub(crate) struct Source<'a> {
    pub key: NoteKey,
    from: From<'a>,
}

enum From<'a> {
    /// The computer has it.
    Sent {
        review: &'a ReviewId,
        note: &'a Note,
        /// It's in the review that the page is about.
        is_here: bool,
    },
    /// This phone has written it.
    Written {
        note: &'a WrittenNote,
        stands: Stands,
        /// The version that `sent_as` is of.
        version: Option<&'a Arc<str>>,
    },
}

impl<'a> Source<'a> {
    /// The note as the computer has it.
    pub fn sent(&self) -> Option<(&'a ReviewId, &'a Note)> {
        match self.from {
            From::Sent { review, note, .. } => Some((review, note)),
            From::Written { .. } => None,
        }
    }

    /// It's in the review that the page is about.
    pub fn is_here(&self) -> bool {
        matches!(self.from, From::Sent { is_here: true, .. })
    }

    pub fn passage(&self) -> Option<Passage> {
        match self.from {
            From::Sent { note, .. } => note.passage(),
            From::Written { note, .. } => note.passage_to_send().cloned(),
        }
    }

    /// The version and the place where this phone has put it.
    pub fn own(&self, notes: &Notes) -> Option<Own> {
        match self.from {
            From::Sent { review, note, .. } => {
                let id = note.client_note_id.as_ref()?;
                notes.held.get(review)?.kept.own.get(id).cloned()
            }
            From::Written { note, version, .. } => {
                let start = note.passage_to_send()?.made()?.start;
                let version = match &note.sent_as {
                    Some(_) => version?,
                    None => &note.version,
                };
                Some(Own {
                    version: version.clone(),
                    start,
                })
            }
        }
    }
}

/// The page before anything is known.
pub(crate) fn empty() -> Page {
    Page {
        order: Vec::new(),
        rows: HashMap::new(),
        bar: Bar::default(),
        takes: Takes::Notes,
        earlier: Earlier::Looking,
        kept: Kept::Yes,
        last_copy: None,
        versions: Vec::new(),
    }
}

/// The row that this unsent answer is in.
pub(crate) fn row_of(page: &Page, answer: &DraftId) -> Option<NoteKey> {
    (page.rows.values())
        .find(|row| (row.answers.iter().rev()).any(|one| one.draft.as_ref() == Some(answer)))
        .map(|row| row.key.clone())
}

impl Notes {
    /// All notes: the review's in its order, then those of another review that the person has written something on, then
    /// what this phone has written, the oldest first. Each is named once.
    pub(crate) fn sources(&self) -> Vec<Source<'_>> {
        let mut sources = Vec::new();
        let mut keys = HashSet::new();
        let current = self.current().filter(|_| !self.look.is_gone());
        let held = current.and_then(|review| self.held.get(review));
        let its = held.map(|held| &held.review);
        for (review, note) in its
            .iter()
            .flat_map(|its| its.notes.iter().map(|note| (&its.id, note)))
        {
            let key = key_of(review, note, &keys);
            keys.insert(key.clone());
            sources.push(Source {
                key,
                from: From::Sent {
                    review,
                    note,
                    is_here: true,
                },
            });
        }
        let written = &self.written;
        let about = (written.answers.iter())
            .chain(written.all_sets().flat_map(|set| &set.answers))
            .map(|answer| (&answer.review, &answer.about))
            .chain(
                (written.marks.iter())
                    .chain(written.all_sets().flat_map(|set| &set.marks))
                    .map(|mark| (&mark.review, &mark.about)),
            );
        let mut named = HashSet::new();
        for (review, note) in about {
            let is_here = Some(review) == current
                && held.is_some_and(|held| held.review.note(&note.id).is_some());
            if is_here || !named.insert((review, &note.id)) {
                continue;
            }
            let key = key_of(review, note, &keys);
            keys.insert(key.clone());
            sources.push(Source {
                key,
                from: From::Sent {
                    review,
                    note,
                    is_here: false,
                },
            });
        }
        let of_sets = (written.all_sets()).flat_map(|set| {
            let stands = if written.taken.iter().any(|taken| std::ptr::eq(taken, set)) {
                Stands::Sent
            } else {
                Stands::OnItsWay
            };
            (set.notes.iter()).map(move |note| (note, stands, set.version.as_ref()))
        });
        let drafts = (written.notes.iter()).map(|note| (note, Stands::Draft, None));
        for (note, stands, version) in of_sets.chain(drafts) {
            let key = note.key();
            if keys.insert(key.clone()) {
                sources.push(Source {
                    key,
                    from: From::Written {
                        note,
                        stands,
                        version,
                    },
                });
            }
        }
        sources
    }

    /// Brings the page up to date and says what has changed.
    pub(crate) fn shows(&mut self) -> Vec<Changed> {
        let mut changed = Vec::new();
        match std::mem::take(&mut self.touched) {
            Touched::Nothing => {}
            Touched::Row(key) => {
                let row = (self.sources().iter())
                    .find(|source| source.key == key)
                    .map(|source| self.row(source));
                if let Some(row) = row
                    && self.page.rows.get(&key).is_none_or(|old| **old != row)
                {
                    self.page.rows.insert(key.clone(), Arc::new(row));
                    changed.push(Changed::Row(key));
                }
            }
            Touched::Everything => {
                self.finds_passages();
                let rows: Vec<Row> = (self.sources().iter())
                    .map(|source| self.row(source))
                    .collect();
                self.takes_rows(rows, &mut changed);
                let versions = self.versions();
                if self.page.versions != versions {
                    self.page.versions = versions;
                    changed.push(Changed::Versions);
                }
            }
        }
        let bar = self.bar();
        if self.page.bar != bar {
            self.page.bar = bar;
            changed.push(Changed::Bar);
        }
        let kept = self.kept();
        if self.page.kept != kept {
            self.page.kept = kept;
            changed.push(Changed::Kept);
        }
        let around = (self.takes(), self.earlier(), self.last_copy());
        let page = &mut self.page;
        if (&page.takes, &page.earlier, &page.last_copy) != (&around.0, &around.1, &around.2) {
            (page.takes, page.earlier, page.last_copy) = around;
            changed.push(Changed::Around);
        }
        changed
    }

    fn takes_rows(&mut self, rows: Vec<Row>, changed: &mut Vec<Changed>) {
        let mut order: Vec<(u8, usize, usize, NoteKey)> = Vec::with_capacity(rows.len());
        let mut old = std::mem::take(&mut self.page.rows);
        for (nth, row) in rows.into_iter().enumerate() {
            let key = row.key.clone();
            let (part, start) = match &row.place {
                Spot::At(place) => (0, place.bytes.start),
                Spot::NoText => (0, 0),
                Spot::Whole => (1, 0),
                Spot::NotInThisVersion => (2, 0),
            };
            order.push((part, start, nth, key.clone()));
            let row = match old.remove(&key) {
                Some(known) if *known == row => known,
                _ => {
                    changed.push(Changed::Row(key.clone()));
                    Arc::new(row)
                }
            };
            self.page.rows.insert(key, row);
        }
        changed.extend(old.into_keys().map(Changed::Row));
        order.sort();
        let order: Vec<NoteKey> = order.into_iter().map(|(.., key)| key).collect();
        if self.page.order != order {
            self.page.order = order;
            changed.push(Changed::Order);
        }
    }

    // ---- One row.

    fn row(&self, source: &Source<'_>) -> Row {
        let place = match (source.passage(), &self.text) {
            (None, _) => Spot::Whole,
            (Some(_), None) => Spot::NoText,
            (Some(_), Some(_)) => (self.places.get(&source.key))
                .and_then(|(_, place)| place.clone())
                .map_or(Spot::NotInThisVersion, Spot::At),
        };
        match source.from {
            From::Sent {
                review,
                note,
                is_here,
            } => self.sent_row(source, place, review, note, is_here),
            From::Written { note, stands, .. } => self.written_row(source, place, note, stands),
        }
    }

    fn written_row(
        &self,
        source: &Source<'_>,
        place: Spot,
        note: &WrittenNote,
        stands: Stands,
    ) -> Row {
        Row {
            key: source.key.clone(),
            kind: note.kind.clone(),
            author: Author::Person,
            stands,
            place,
            quote: note.passage.as_ref().map(|its| its.exact().clone()),
            text: note.text.clone(),
            wording: note.wording.clone(),
            edition: note.edition,
            at: None,
            answers: Vec::new(),
            mark: Mark {
                state: State::Open,
                reason: None,
                by: None,
                at: None,
            },
            own_mark: None,
            problem: note.problem.clone(),
            is_unfinished: stands == Stands::Draft && (!note.has_words() || note.waits_for_words()),
            is_new: false,
            is_gone: false,
            can_answer: false,
            can_mark: false,
            // The version that it was marked in was never sent, so nobody has kept it.
            before: None,
        }
    }

    fn sent_row(
        &self,
        source: &Source<'_>,
        place: Spot,
        review: &ReviewId,
        note: &Note,
        is_here: bool,
    ) -> Row {
        let held = self.held.get(review).filter(|_| is_here);
        let mut answers: Vec<AnswerRow> = (note.replies.iter())
            .map(|reply| AnswerRow {
                draft: None,
                author: reply.author.clone(),
                stands: Stands::Sent,
                text: reply.text.clone(),
                edition: 0,
                at: reply.created_at_ms,
                problem: None,
                is_new: held.is_some_and(|held| held.is_new_answer(note, &reply.id, &reply.author)),
            })
            .collect();
        let is_its_answer =
            |answer: &&WrittenAnswer| answer.review == *review && answer.note == note.id;
        let is_its_mark = |mark: &&WrittenMark| mark.review == *review && mark.note == note.id;
        let mut own_mark = None;
        let mut takes = |set: &Set, stands: Stands| {
            answers.extend(
                (set.answers.iter())
                    .filter(is_its_answer)
                    .map(|answer| own(answer, stands)),
            );
            if let Some(mark) = set.marks.iter().find(is_its_mark) {
                own_mark = Some(own_marked(mark, stands));
            }
        };
        // What the review shows already isn't shown twice.
        for set in self.written.taken.iter().filter(|set| !set.run.is_shown) {
            takes(set, Stands::Sent);
        }
        for set in &self.written.sets {
            takes(set, Stands::OnItsWay);
        }
        answers.extend(
            (self.written.answers.iter())
                .filter(is_its_answer)
                .map(|answer| own(answer, Stands::Draft)),
        );
        if let Some(mark) = self.written.marks.iter().find(is_its_mark) {
            own_mark = Some(own_marked(mark, Stands::Draft));
        }
        let is_new = held.is_some_and(|held| held.is_new(note) || held.is_new_mark(note))
            || answers.iter().any(|answer| answer.is_new);
        let can_answer = self.is_open && !self.is_unreadable && self.is_there(review, &note.id);
        let before = (held.filter(|_| place == Spot::NotInThisVersion))
            .and_then(|held| Some((&held.review, held.review.round_of(note)?)))
            .map(|(review, round)| Before {
                number: versions::number_of(review, note).unwrap_or(round.number),
                version: round.version.clone(),
                copy: round.copy(),
                lines: note.anchor.as_ref().and_then(|anchor| anchor.lines()),
            });
        Row {
            key: source.key.clone(),
            kind: note.kind.clone(),
            author: note.author.clone(),
            stands: Stands::Sent,
            place,
            quote: note.anchor.as_ref().map(|anchor| anchor.exact.clone()),
            text: note.text.clone().unwrap_or_default(),
            wording: note.replacement.clone(),
            edition: 0,
            at: note.created_at_ms,
            answers,
            mark: Mark {
                state: note.state.clone(),
                reason: note.reason.clone(),
                by: note.state_by.clone(),
                at: note.state_at_ms,
            },
            own_mark,
            problem: None,
            is_unfinished: false,
            is_new,
            is_gone: !is_here,
            can_answer,
            can_mark: can_answer && !self.is_mark_on_its_way(review, &note.id),
            before,
        }
    }

    // ---- What stands around the rows.

    fn bar(&mut self) -> Bar {
        let mut bar = Bar {
            notes: self.page.order.len(),
            ..Bar::default()
        };
        for row in self.page.rows.values() {
            bar.new_answers += row.answers.iter().filter(|answer| answer.is_new).count();
            bar.open += usize::from(is_open(row));
        }
        for note in &self.written.notes {
            let count = if self.is_ready(note) {
                &mut bar.to_send
            } else {
                &mut bar.unfinished
            };
            count.notes += 1;
        }
        for answer in &self.written.answers {
            let is_blank = !answer.is_ready();
            let count = if is_blank {
                &mut bar.unfinished
            } else {
                &mut bar.to_send
            };
            count.answers += 1;
        }
        bar.to_send.marks = self.written.marks.len();
        let verdict = self.written.verdict.as_ref().map(|verdict| &verdict.set);
        for set in self.written.sets.iter().chain(verdict) {
            bar.on_their_way.add(set.count());
        }
        bar.way = self.way();
        bar.not_sent = self.written.not_sent.clone();
        bar.is_sent = self.was_sent && bar.way.is_none() && bar.not_sent.is_none();
        bar
    }

    /// How the oldest set stands.
    fn way(&mut self) -> Option<Way> {
        let is_here = self.is_here();
        let Some(set) = self.written.sets.first() else {
            let verdict = self.written.verdict.as_ref()?;
            return Some(if verdict.is_unsure {
                Way::Unsure {
                    number: verdict.set.number.clone(),
                    question: verdict.question.clone(),
                }
            } else {
                Way::Sending
            });
        };
        let number = set.number.clone();
        let is_checking = self.look.is_checking_for_a_set();
        if set.request.is_none() && self.look.has_failed() && is_here && !is_checking {
            return Some(Way::NotChecked { number });
        }
        // Three seconds is the time in which an answer usually comes. After it, only a call that is out is "sending".
        let is_out = is_here && (set.run.out.is_some() || is_checking);
        let is_young =
            (set.run.since).is_some_and(|since| !self.turn.has_come(since.saturating_add(SENDING)));
        if is_out || is_young {
            return Some(Way::Sending);
        }
        let end = if set.may_have_arrived() {
            WayOut::Delete
        } else {
            WayOut::TakeBack
        };
        let holds = set.count();
        let is_moving = self.standing == Standing::Moving || set.run.is_frozen;
        Some(Way::Waits {
            number,
            end,
            holds,
            is_moving,
        })
    }

    fn kept(&self) -> Kept {
        if self.saver.is_kept() {
            Kept::Yes
        } else if self.saver.has_failed() {
            Kept::Failed
        } else {
            Kept::Soon
        }
    }

    fn takes(&self) -> Takes {
        if self.is_unreadable {
            Takes::Unreadable
        } else if self.takes_none {
            Takes::NotText
        } else {
            Takes::Notes
        }
    }

    fn earlier(&mut self) -> Earlier {
        if self.look.is_gone() {
            return Earlier::Gone;
        }
        if self.look.is_known() {
            return Earlier::Known;
        }
        let is_late = !self.is_here()
            && self.is_open
            && self.turn.has_come(self.opened.saturating_add(SENDING));
        if self.look.has_failed() || is_late {
            Earlier::Failed
        } else {
            Earlier::Looking
        }
    }

    fn last_copy(&self) -> Option<LastCopy> {
        let held = self.held.get(self.current()?)?;
        let round = held.review.rounds.iter().max_by_key(|round| round.number)?;
        Some(LastCopy {
            version: round.version.clone(),
            copy: round.copy(),
        })
    }
}

/// A note is known by the id that its writer has given it, so that the row of a draft stays the same when it's sent. If two
/// notes have the same one, or none, the computer's own id has to do.
fn key_of(review: &ReviewId, note: &Note, taken: &HashSet<NoteKey>) -> NoteKey {
    (note.client_note_id.as_ref())
        .map(|id| NoteKey::from(format!("c:{id}")))
        .filter(|key| !taken.contains(key))
        .unwrap_or_else(|| format!("n:{review}:{}", note.id).into())
}

fn own(answer: &WrittenAnswer, stands: Stands) -> AnswerRow {
    AnswerRow {
        draft: Some(answer.id.clone()),
        author: Author::Person,
        stands,
        text: answer.text.clone(),
        edition: answer.edition,
        at: None,
        problem: answer.problem.clone(),
        is_new: false,
    }
}

/// The computer has the note, and nobody has settled it. A mark that isn't sent yet settles nothing.
fn is_open(row: &Row) -> bool {
    let taken = row.own_mark.as_ref();
    let taken = taken.filter(|mark| mark.stands == Stands::Sent);
    let state = taken.map_or(&row.mark.state, |mark| &mark.state);
    row.stands == Stands::Sent && !row.is_gone && *state == State::Open
}

fn own_marked(mark: &WrittenMark, stands: Stands) -> OwnMark {
    OwnMark {
        state: mark.state.clone(),
        stands,
        problem: mark.problem.clone(),
    }
}
