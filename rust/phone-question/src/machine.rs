//! The state machine: takes an event, applies it, and then looks at what is due.

use std::{collections::BTreeMap, sync::Arc};

use phone_hiring::Names;
use phone_merge::{ComputerKey, FonsoId, Millis, QuestionId};
use phone_notes::VerdictEnd;
use phone_views::{Now, Reach};

use crate::{
    events::{
        Action, Around, DecimalMark, Event, Field, HalfWritten, Listed, Offers, Opening, ReadEnd,
        ReadingId, TapEnd,
    },
    form::{self, Asked, Kind, Stands},
    half::{Half, Picked, Sent, print},
    limits::{SAVE_AFTER, SAVE_AT_LATEST, SECOND_TAP, UNTIL_IT_IS_DONE, UNWATCHED},
    look::{Found, How, Look},
    notes::Notes,
    page::{Armed, AskedBy, Notice, Page, Problem, QuestionText, What, Why},
    photos::AboutPhotos,
    record::{Asks, Fate, Record, read_answer, read_record},
    taps::Tap,
    turn::Turn,
};

/// The page of one question. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Question {
    pub(crate) id: QuestionId,
    pub(crate) mark: DecimalMark,
    pub(crate) around: Around,
    sender: Option<ComputerKey>,
    pub(crate) listed: InList,
    /// The computer that gets what is sent: the one that lists the question, or else the one where it was read.
    pub(crate) place: Option<ComputerKey>,
    pub(crate) record: Option<Record>,
    /// Review facts can change without changing the page number used to guard answers.
    review_facts_changed: bool,
    /// A newer version that has come while an answer was on its way. The page shows what was sent until its end is known.
    pub(crate) waiting: Option<Record>,
    /// How often a row has come or the record has changed, so that a reading can tell whether it's older than what is here.
    pub(crate) changes: u64,

    pub(crate) half: Half,
    saving: Saving,
    /// What each field holds on the screen as far as this crate knows, with its number.
    pub(crate) screen: BTreeMap<Field, (u32, Arc<str>)>,
    /// The number that each field got with spoken words.
    pub(crate) said: BTreeMap<Field, u32>,
    /// What the computer has said about single answers of a form.
    pub(crate) refused: BTreeMap<String, Problem>,

    pub(crate) tap: Option<Tap>,
    pub(crate) armed: Option<ArmedTap>,
    /// The notes on the document that it's about.
    pub(crate) notes: Notes,
    pub(crate) photos: AboutPhotos,
    /// The names behind the ids of a proposal.
    pub(crate) names: Arc<Names>,
    /// The number of the first page that showed the proposal as it is now.
    pub(crate) proposal_since: u64,
    /// How often the question was read again since a yes to its proposal.
    readings_after_a_yes: usize,
    /// What a computer has refused in a way that says that it doesn't offer it.
    pub(crate) denied: BTreeMap<ComputerKey, Offers>,

    pub(crate) look: Look,
    /// The search has come to an end for now, because this computer doesn't answer.
    pub(crate) away: Option<Option<ComputerKey>>,
    pub(crate) gone: bool,
    /// Nothing is sent before the computer has said how it stands with the question.
    pub(crate) checking: bool,

    /// The page has shown the question open since it was opened.
    was_open: bool,
    /// The revision and the round to which this phone's answer is the recorded one.
    pub(crate) ours: Option<(u64, Option<i64>)>,
    pub(crate) notice: Option<Notice>,
    /// The revision on the page, and the number of the first page that showed it.
    shown: (Option<u64>, u64),
    /// The number of the first page that showed the own words as they are now.
    own_words_since: u64,
    /// The number of the first page that showed the question back with the words and photos that it has now. What the person
    /// types there is on the page already.
    back_since: u64,
    page: Page,
    is_closed: bool,
    /// The app is in the back, and nobody is asked for anything.
    is_in_back: bool,
    pub(crate) turn: Turn,
}

/// Whether a list has the question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InList {
    /// The lists haven't been read yet.
    Unknown,
    Yes {
        moving: bool,
    },
    No,
}

/// The first of two taps.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArmedTap {
    pub what: Armed,
    at: Millis,
    /// The first page that asks for the second tap with the current warning.
    since: Option<u64>,
}

#[derive(Debug, Default)]
struct Saving {
    /// What the caller holds.
    kept: Option<HalfWritten>,
    /// The first and the last change that aren't kept yet.
    dirty: Option<(Millis, Millis)>,
    now: bool,
}

/// What to do after an event.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    /// To be done in this order.
    pub actions: Vec<Action>,
    /// The page is another one, and the screen has to draw it. A text that the person types is no change by itself.
    pub has_changed: bool,
}

impl Question {
    /// Opens the page of a question.
    pub fn open(opening: Opening, now: Now) -> (Self, Output) {
        let half = opening.kept.as_ref().map(Half::read).unwrap_or_default();
        let notice = half
            .pending_again
            .map(|pending| Notice::Settling(pending.action.what()));
        let mut question = Self {
            page: Page::empty(opening.question.clone()),
            id: opening.question,
            mark: opening.decimal_mark,
            around: opening.around,
            sender: opening.sender,
            listed: InList::Unknown,
            place: None,
            record: None,
            review_facts_changed: false,
            waiting: None,
            changes: 0,
            half,
            saving: Saving {
                kept: opening.kept,
                ..Saving::default()
            },
            screen: BTreeMap::new(),
            said: BTreeMap::new(),
            refused: BTreeMap::new(),
            tap: None,
            armed: None,
            notes: Notes::default(),
            photos: AboutPhotos::default(),
            names: Arc::default(),
            proposal_since: 0,
            readings_after_a_yes: 0,
            denied: BTreeMap::new(),
            look: Look::default(),
            away: None,
            gone: false,
            checking: false,
            was_open: false,
            ours: None,
            notice,
            shown: (None, 0),
            own_words_since: 0,
            back_since: 0,
            is_closed: false,
            is_in_back: opening.in_back,
            turn: Turn::new(now),
        };
        if let Some(listed) = opening.listed {
            question.is_listed(listed);
        }
        question.looks_at_the_opening();
        let output = question.finish();
        (question, output)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Output {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.is_tick = event == Event::Tick;
        self.take_event(event);
        self.finish()
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there is nothing to wait
    /// for. Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// What the page shows now.
    pub fn page(&self) -> &Page {
        &self.page
    }

    /// The Markdown and its preview, from the same record as the shown page.
    pub fn words_of(&self, at: QuestionText) -> Option<(&str, &phone_words::Written)> {
        self.record.as_ref()?.words_of(at)
    }

    /// Whom the record names as asking. `None` until the question has been read.
    pub fn asked_by(&self) -> Option<&AskedBy> {
        self.record.as_ref().map(|record| &record.asked_by)
    }

    /// The Fonso that answers in the person's place, if the record names one.
    pub fn recipient(&self) -> Option<&FonsoId> {
        self.record.as_ref()?.recipient.as_ref()?.fonso.as_ref()
    }

    /// Whether the page is closed and nothing of it is on its way, so that this can be dropped. Until then the caller goes
    /// on with it, and sends [`Event::Open`] if the person opens the same question again.
    pub fn is_over(&self) -> bool {
        self.is_closed && self.tap.as_ref().is_none_or(|tap| tap.in_doubt)
    }

    fn take_event(&mut self, event: Event) {
        if event.is_of_the_person() {
            self.look.has_news(&self.turn);
        }
        if self.is_for_another() && event.is_for_whoever_answers() {
            return;
        }
        match event {
            Event::Listed(listed) => self.is_listed(listed),
            Event::NotListed => self.is_not_listed(),
            Event::Around(around) => self.is_around(around),
            Event::Read(number, end) => self.has_read(number, end),
            Event::Ended(number, end) => {
                if self.tap.as_ref().is_some_and(|tap| tap.number == number) {
                    self.ended(end);
                }
            }
            Event::Notes(now) => self.notes_are_now(now),
            Event::NotesAre(tap, notes) => self.notes_have_come(tap, notes),
            Event::WithoutNotes => self.leaves_the_notes(),
            Event::Waiting(waiting) => self.notes.waiting = waiting,

            Event::Progress(number, progress) => self.has_progress(number, progress),
            Event::PhotosAre(number, how_far) => self.photos_are_at(number, how_far),
            Event::PhotoStopped { tap, photo, why } => self.a_photo_has_stopped(tap, photo, why),
            Event::Spoken { into, said } => self.is_said(&into, &said),
            Event::AddPhoto { of, photo } => self.adds_a_photo(of, photo),
            Event::RemovePhoto { of, photo } => self.takes_out_a_photo(of, &photo),

            Event::Typed {
                field,
                number,
                text,
            } => self.typed(field, number, text),
            Event::Chose {
                question: None,
                option,
            } => self.chose(&option),
            Event::Chose {
                question: Some(id),
                option,
            } => self.picks(&id, |asked, picked| {
                if matches!(asked.kind, Kind::One(_)) && has(asked, &option) {
                    picked.ids = [option].into();
                    picked.own = false;
                }
            }),
            Event::Ticked {
                question,
                option,
                on,
            } => self.picks(&question, |asked, picked| {
                if !matches!(asked.kind, Kind::Several(_)) || !has(asked, &option) {
                    return;
                }
                if on {
                    picked.ids.insert(option);
                } else {
                    picked.ids.remove(&option);
                }
            }),
            Event::OwnWords {
                question: Some(id),
                on,
            } => self.picks(&id, |asked, picked| {
                picked.own = on;
                if on && matches!(asked.kind, Kind::One(_)) {
                    picked.ids.clear();
                }
            }),
            Event::OwnWords { question: None, on } => {
                if on && !self.answer_is_on_its_way() && self.half.chosen.take().is_some() {
                    self.armed = None;
                    self.has_changed();
                }
            }
            Event::Stepped { question, up } => self.stepped(&question, up),

            Event::Names(names) => self.names = names,
            Event::Approve { page } => self.says(true, page),
            Event::Decline { page } => self.says(false, page),
            Event::Send { page } => {
                if self.proposal().is_none()
                    && self.page_can(|can| can.send)
                    && self.second_tap(Armed::Answer, page)
                {
                    self.sends_the_answer();
                }
            }
            Event::SendWords { page } => {
                if self.page_can(|can| can.send_words) {
                    let is_of_now = page >= self.shown.1;
                    if is_of_now && self.half.chosen.take().is_some() {
                        self.armed = None;
                        self.has_changed();
                    }
                    if self.second_tap(Armed::Answer, page) {
                        self.sends_the_answer();
                    }
                }
            }
            Event::Dismiss { page } => {
                if self.page_can(|can| can.dismiss) && self.second_tap(Armed::Dismiss, page) {
                    self.dismisses();
                }
            }
            Event::AskBack { page } => {
                if page >= self.back_since {
                    self.asks_back();
                }
            }
            Event::Keep => self.keeps(true),
            Event::Again {
                page,
                action,
                confirm,
            } => self.start_again(page, action, confirm),
            Event::CancelAgain { page } => self.cancel_again(page),
            Event::TakeBack => self.keeps(false),
            Event::Recall => self.recalls(),
            Event::DeleteWords { page } => {
                // Words that have come to the others meanwhile were never seen there.
                if page >= self.own_words_since && !self.page.own_words.is_empty() {
                    self.deletes_words();
                }
            }
            Event::TryNow => {
                self.look.hurry();
                if !self.look.is_wanted() && (self.record.is_none() || self.gone) {
                    self.looks_everywhere();
                }
            }

            Event::Back => {
                self.is_in_back = true;
                self.saving.now = true;
            }
            Event::Front => {
                if std::mem::replace(&mut self.is_in_back, false) {
                    self.looks_after_the_return();
                }
            }
            Event::Open => {
                if std::mem::replace(&mut self.is_closed, false) {
                    self.notice = None;
                    self.was_open = self.is_open() && !self.is_for_another();
                    self.looks_at_the_opening();
                }
            }
            Event::Close => {
                self.is_closed = true;
                self.notice = None;
                self.armed = None;
                self.look.end();
                self.saving.now = true;
            }
            Event::Tick => {}
        }
    }

    // What the computers say.

    fn is_listed(&mut self, listed: Listed) {
        let has_moved = self.place.as_ref() != Some(&listed.computer);
        let checking_closed =
            self.checking && self.record.as_ref().is_some_and(|record| !record.is_open());
        self.listed = InList::Yes {
            moving: listed.moving,
        };
        // It has come back to a computer that didn't have it a moment ago.
        self.look.forgets(&listed.computer);
        self.place = Some(listed.computer);
        self.changes += 1;
        self.checking = false;
        self.look.has_news(&self.turn);
        if let Some(record) = read_record(&listed.record, self.mark) {
            self.takes(record, false);
        }
        if self.record.as_ref().is_some_and(|record| !record.is_open())
            && (checking_closed || self.half.pending_again.is_some())
        {
            // A delayed open row may be from before the question closed. Only a newer record or a fresh read can settle it.
            self.checking = checking_closed;
            if has_moved {
                self.looks_for_certainty(None);
            }
            return;
        }
        if self.is_in_doubt() {
            if has_moved {
                // Its Fonso is at another computer now, and only that one can say what became of the answer.
                self.looks_for_certainty(None);
            }
        } else if self.look.is_until_certain() && self.record.is_some() {
            self.look.end();
        }
    }

    fn is_not_listed(&mut self) {
        if std::mem::replace(&mut self.listed, InList::No) != InList::No && self.is_open() {
            // It says only that the question isn't open any more, or that the list was cut off.
            self.checking = true;
            self.look.has_news(&self.turn);
            self.looks_for_certainty(None);
        }
    }

    fn is_around(&mut self, around: Around) {
        let before = std::mem::replace(&mut self.around, around);
        let find = |key: &ComputerKey| before.computers.iter().find(|one| one.key == *key);
        let mut has_new = false;
        // Its name or its face says nothing about the question.
        let mut is_news = before.runs != self.around.runs;
        for computer in &self.around.computers {
            let old = find(&computer.key);
            has_new |= old.is_none();
            if computer.reach == Reach::Answering
                && old.is_none_or(|old| old.reach != Reach::Answering)
            {
                self.look.is_back(&computer.key);
                is_news = true;
            }
        }
        if is_news || has_new {
            self.look.has_news(&self.turn);
        }
        if has_new && self.gone {
            self.looks_everywhere();
        }
    }

    fn has_read(&mut self, number: ReadingId, end: ReadEnd) {
        let Some(reading) = self.look.takes(number) else {
            return;
        };
        let read = match &end {
            ReadEnd::Answered(body) => read_answer(body, self.mark),
            ReadEnd::Failed => Err(()),
        };
        match read {
            Ok(Some(record)) if self.is_mine(&record) => {
                if !matches!(self.listed, InList::Yes { .. }) {
                    self.place = Some(reading.computer);
                }
                self.look.end();
                self.checking = false;
                let stale = reading.changes != self.changes;
                self.takes(record.clone(), stale);
                if self.half.pending_again.is_some()
                    && self.tap.as_ref().is_none_or(|tap| tap.in_doubt)
                {
                    if stale {
                        self.looks_for_certainty(Some(self.turn.after(UNWATCHED)));
                    } else {
                        self.decides_again(&record);
                    }
                } else if self.is_in_doubt() {
                    self.decides(&record);
                }
            }
            // The list has got it from there since the computer was asked.
            Ok(None)
                if reading.changes != self.changes
                    && matches!(self.listed, InList::Yes { .. })
                    && self.place.as_ref() == Some(&reading.computer) =>
            {
                self.look.said_nothing(reading.computer, &self.turn);
            }
            Ok(None) => self.look.said_no(reading.computer),
            Ok(Some(_)) | Err(()) => self.look.said_nothing(reading.computer, &self.turn),
        }
    }

    fn is_mine(&self, record: &Record) -> bool {
        (record.id.as_deref()).is_none_or(|id| id == self.id.as_str())
    }

    /// Takes a record over, wherever it comes from. `is_stale` says that something newer may have come since it was asked
    /// for.
    pub(crate) fn takes(&mut self, record: Record, is_stale: bool) {
        if !self.is_mine(&record) {
            return;
        }
        if let Some(held) = &self.record {
            let is_same = held.revision == record.revision && held.is_open() == record.is_open();
            if record.is_older_than(held) || (is_stale && is_same) {
                return;
            }
        }
        if let Some(last) = self.half.sent.last() {
            let fate = record.fate(last);
            let is_on_its_way = self.answer_is_on_its_way();
            if is_on_its_way && !self.is_in_doubt() && fate == Fate::Lost && record.is_open() {
                // The computer will say in a moment what became of the answer. Until then the page shows what was sent.
                let is_newer =
                    (self.waiting.as_ref()).is_none_or(|waiting| !record.is_older_than(waiting));
                if is_newer {
                    self.waiting = Some(record);
                }
                return;
            }
            self.learns(fate, &record);
        }
        self.accepts(record);
    }

    /// Finds out from a record what became of the answers from here. `fate` is that of the last one.
    fn learns(&mut self, fate: Fate, record: &Record) {
        let is_on_its_way = self.answer_is_on_its_way();
        let is_it = |sent: &&Sent| record.fate(sent) == Fate::Recorded;
        let recorded = self.half.sent.iter().rev().find(is_it).cloned();
        if fate != Fate::Open && is_on_its_way {
            if let Some(tap) = self.tap.as_ref().filter(|tap| tap.progress.brings_photos) {
                // Four photos can take minutes, and nobody needs them any more.
                self.turn.act(Action::Recall(tap.number));
            }
            self.tap = None;
            self.settled_down();
        }
        let was_recorded = recorded.is_some();
        let before = self.half.sent.len();
        self.half
            .sent
            .retain(|sent| record.fate(sent) == Fate::Open);
        if self.half.sent.len() != before {
            self.saving.now = true;
        }
        if let Some(sent) = recorded {
            self.ours = Some((sent.revision, sent.round));
            self.half.was_recorded(&sent);
            if !is_on_its_way {
                // A page that was opened on a closed question only shows how it has ended.
                if self.was_open || record.is_open() {
                    self.notice = Some(Notice::AnswerSent);
                }
                return;
            }
        }
        if is_on_its_way {
            if fate != Fate::Open {
                // An earlier answer from here that has arrived after all can have had them with it.
                let is_taken = was_recorded || fate == Fate::Recorded;
                self.notes_ended(if is_taken {
                    VerdictEnd::Taken
                } else {
                    VerdictEnd::Over
                });
            }
            match fate {
                Fate::Open => {}
                Fate::Recorded => self.notice = Some(Notice::AnswerSent),
                // It can be an earlier one from here that has arrived after all.
                Fate::Another => self.notice = Some(Notice::AlreadyAnswered),
                Fate::Lost => self.notice = Some(Notice::NotDone(What::Answer, Why::Ended)),
            }
        }
    }

    fn accepts(&mut self, record: Record) {
        let was_written_for = match &self.record {
            Some(held) => held.revision,
            None if self.half.is_empty() => record.revision,
            None => self.half.revision,
        };
        if record.is_open() {
            let reopening = record.previous.as_ref().map(crate::Previous::opening);
            let was_closed = self.record.as_ref().is_some_and(|held| !held.is_open());
            let is_new_opening =
                reopening.is_some() && (reopening != self.half.reopening || was_closed);
            if is_new_opening && self.half.revision < record.revision {
                self.half.chosen = None;
                self.half.words.clear();
                self.half.reply.clear();
                self.half.touched.clear();
                self.half.answer_photos.clear();
                self.half.follows_the_spoken();
                self.saves_now();
            }
            self.half.reopening = reopening;
            // Nothing could be done with it before, so nothing has to be looked at again.
            let was_for_another =
                (self.record.as_ref()).is_some_and(|held| held.recipient.is_some());
            if was_written_for < record.revision && !was_for_another {
                self.notice = Some(Notice::Updated);
                self.armed = None;
                self.refused.clear();
                self.has_changed();
                if self.is_in_doubt() && self.is_on_its_way(What::Dismiss) {
                    // It named the older version, so it can't close this one any more.
                    self.tap = None;
                }
            }
            self.half.revision = self.half.revision.max(record.revision);
            self.was_open = record.recipient.is_none();
        } else {
            self.armed = None;
            self.notes_have_not_failed();
            // A newer version can have come while the answer was on its way. Then the question is open again in a moment.
            let opens_again = (self.waiting.as_ref())
                .is_some_and(|next| next.is_open() && !next.is_older_than(&record));
            if !opens_again {
                self.photos_go();
            }
        }
        self.review_facts_changed |= (self
            .record
            .as_ref()
            .and_then(|held| held.review_facts.as_ref()))
            != record.review_facts.as_ref();
        self.record = Some(record);
        self.changes += 1;
        self.gone = false;
        self.away = None;
        self.sees_what_arrived();
        self.sees_again();
    }

    /// Something that was in doubt or on its way has an end, so the line about it goes.
    pub(crate) fn settled_down(&mut self) {
        if let Some(Notice::Settling(_)) = self.notice {
            self.notice = None;
        }
    }

    // What the person does.

    fn typed(&mut self, field: Field, number: u32, text: String) {
        if self.said.get(&field).is_some_and(|said| number < *said) {
            // The screen doesn't have the spoken words yet, and they would be gone.
            return;
        }
        let old = self.screen.get(&field).cloned();
        let is_known = old.as_ref().is_some_and(|(newest, _)| *newest == number);
        if field == Field::AgainNote && !is_known {
            return;
        }
        let number = old.as_ref().map_or(1, |(newest, _)| *newest);
        if self.is_locked(&field) {
            // It was typed before the screen had closed the field. The screen shows again what was sent.
            let (_, sent) = old.unwrap_or_default();
            self.screen.insert(field, (number + 1, sent));
            return;
        }
        let is_same = old.as_ref().is_some_and(|(_, shown)| **shown == *text);
        // If the field was written anew at the same moment, what was typed counts, and the screen has to be told.
        let number = if is_known { number } else { number + 1 };
        self.screen
            .insert(field.clone(), (number, text.as_str().into()));
        if is_same {
            // Some fields report what was written into them. That isn't the person's.
            return;
        }
        // An option still takes the second tap, but not from a page that described a different answer.
        let keeps_option = field == Field::Words
            && self.half.chosen.is_some()
            && self.armed.is_some_and(|armed| armed.what == Armed::Answer);
        if !keeps_option {
            self.armed = None;
        }
        self.has_changed();
        let round = self.record.as_ref().and_then(Record::round);
        let round = round.unwrap_or_default();
        match field {
            Field::Words => {
                if self.half.words.trim().is_empty() != text.trim().is_empty()
                    && let Some(armed) = &mut self.armed
                {
                    armed.since = None;
                }
                self.half.words = text;
                if !keeps_option {
                    self.half.chosen = None;
                }
            }
            Field::Reply => self.half.reply = text,
            Field::Back => self.half.back = text,
            Field::Note => self.half.note = text,
            Field::AgainNote => self.half.again_note = text,
            Field::Question(id) => {
                self.refused.remove(&id);
                self.half.touch(round, &id).text = Some(text);
            }
            Field::Own(id) => {
                let is_wanted = !text.is_empty();
                self.half.touch(round, &id).own = text;
                if is_wanted {
                    self.picks(&id, |asked, picked| {
                        picked.own = true;
                        if matches!(asked.kind, Kind::One(_)) {
                            picked.ids.clear();
                        }
                    });
                }
                self.refused.remove(&id);
            }
        }
        self.half.tidy();
    }

    /// The person has chosen an option of a plain question. That is the first of the two taps.
    fn chose(&mut self, label: &str) {
        let Some(Asks::Plain(options)) = self.record.as_ref().map(|record| &record.asks) else {
            return;
        };
        if !self.is_open()
            || self.answer_is_on_its_way()
            || !options.iter().any(|option| *option.label == *label)
        {
            return;
        }
        let chosen = Some(print(label));
        let is_armed = self.armed.is_some_and(|armed| armed.what == Armed::Answer);
        if self.half.chosen == chosen && is_armed {
            return;
        }
        if self.half.chosen != chosen {
            self.half.chosen = chosen;
            self.has_changed();
        }
        self.armed = None;
        if self.can().send.is_ok() {
            self.arms(Armed::Answer);
        }
    }

    /// Changes what is chosen for one question of a form.
    pub(crate) fn picks(&mut self, id: &str, change: impl FnOnce(&Asked, &mut Picked)) {
        if self.answer_is_on_its_way() || !self.is_open() {
            return;
        }
        let Some((round, asked)) = self.asked(id) else {
            return;
        };
        let Stands::Options { chosen, own } = self.half.stands(round, &asked, self.mark) else {
            return;
        };
        let before = Picked {
            ids: chosen.into_iter().collect(),
            own: own.is_some(),
        };
        let mut picked = before.clone();
        change(&asked, &mut picked);
        if picked == before {
            return;
        }
        self.half.touch(round, id).options = Some(picked);
        self.refused.remove(id);
        self.armed = None;
        self.has_changed();
    }

    fn stepped(&mut self, id: &str, up: bool) {
        if self.answer_is_on_its_way() || !self.is_open() {
            return;
        }
        let Some((round, asked)) = self.asked(id) else {
            return;
        };
        let Stands::Text(text) = self.half.stands(round, &asked, self.mark) else {
            return;
        };
        if let Some(next) = asked.stepped(&text, up) {
            self.half.touch(round, id).text = Some(form::written(next, self.mark));
            self.refused.remove(id);
            self.armed = None;
            self.has_changed();
        }
    }

    fn asked(&self, id: &str) -> Option<(i64, Asked)> {
        let form = self.record.as_ref()?.form()?;
        Some((form.round, form.find(id)?.clone()))
    }

    fn deletes_words(&mut self) {
        let record = self.record.take();
        let titles = |_: i64, _: &str| None;
        let fields = self.fields(record.as_ref(), &titles);
        self.half.delete_without_field(fields);
        if !self.is_open_with(record.as_ref()) {
            // What was sent has the same words in it.
            self.half.sent.clear();
            self.half.asked_back.retain(|asked| !asked.is_given_up);
        }
        self.record = record;
        self.saving.now = true;
    }

    pub(crate) fn page_can<T>(&self, what: impl Fn(crate::page::Can) -> Result<(), T>) -> bool {
        !self.is_closed && what(self.can()).is_ok()
    }

    /// Whether this is the tap that sends. The first one only makes the page ask for the second.
    fn second_tap(&mut self, what: Armed, page: u64) -> bool {
        if page < self.shown.1 {
            // It was meant for another version of the question.
            self.armed = None;
            self.notice = Some(Notice::Updated);
            return false;
        }
        let Some(armed) = self.armed.filter(|armed| armed.what == what) else {
            self.arms(what);
            return false;
        };
        let was_asked_for = armed.since.is_some_and(|since| page >= since);
        was_asked_for && self.turn.now.steady >= armed.at.saturating_add(SECOND_TAP)
    }

    fn arms(&mut self, what: Armed) {
        self.armed = Some(ArmedTap {
            what,
            at: self.turn.now.steady,
            since: None,
        });
    }

    // How things stand.

    /// The question waits for the person, as far as this phone knows.
    pub(crate) fn is_open(&self) -> bool {
        self.is_open_with(self.record.as_ref())
    }

    fn is_open_with(&self, record: Option<&Record>) -> bool {
        !self.gone && record.is_some_and(Record::is_open)
    }

    /// Another Fonso answers it, and the person can only read it.
    pub(crate) fn is_for_another(&self) -> bool {
        (self.record.as_ref()).is_some_and(|record| record.recipient.is_some())
    }

    /// The page has shown the question open since it was opened.
    pub(crate) fn has_been_open(&self) -> bool {
        self.was_open
    }

    pub(crate) fn sender(&self) -> Option<&ComputerKey> {
        self.sender.as_ref()
    }

    pub(crate) fn answer_is_on_its_way(&self) -> bool {
        self.is_on_its_way(What::Answer)
    }

    pub(crate) fn is_on_its_way(&self, what: What) -> bool {
        self.tap.as_ref().is_some_and(|tap| tap.what == what)
    }

    pub(crate) fn is_in_doubt(&self) -> bool {
        self.tap.as_ref().is_some_and(|tap| tap.in_doubt)
    }

    pub(crate) fn is_locked(&self, field: &Field) -> bool {
        if self.is_for_another() {
            return true;
        }
        self.is_on_its_way(match field {
            Field::Words | Field::Reply | Field::Question(_) | Field::Own(_) => What::Answer,
            Field::Back => What::AskBack,
            Field::Note => What::Keep,
            Field::AgainNote => return !self.can_edit_again(),
        })
    }

    /// The person has changed something that has to be kept.
    pub(crate) fn has_changed(&mut self) {
        let now = self.turn.now.steady;
        let first = self.saving.dirty.map_or(now, |(first, _)| first);
        self.saving.dirty = Some((first, now));
    }

    pub(crate) fn saves_now(&mut self) {
        self.saving.now = true;
    }

    // Looking for the question.

    fn looks_at_the_opening(&mut self) {
        if self.is_in_doubt() || self.checking || self.half.pending_again.is_some() {
            self.looks_for_certainty(None);
        } else if self.record.is_some() {
            self.look.begin(How::Once, self.place.clone(), None);
        } else {
            self.looks_everywhere();
        }
    }

    /// The app was in the back, and nobody was asked meanwhile.
    fn looks_after_the_return(&mut self) {
        // After a doubt the answer may still be on its way through the computer. A reading too early would find the question open
        // and say so.
        self.look.returns(
            self.is_in_doubt() || self.half.pending_again.is_some(),
            &self.turn,
        );
        let nobody_tells = !matches!(self.listed, InList::Yes { .. });
        if !self.look.is_wanted() && self.is_open() && nobody_tells {
            self.looks_for_certainty(None);
        }
    }

    fn looks_everywhere(&mut self) {
        let first = self.place.clone().or_else(|| self.sender.clone());
        self.look.begin(How::Everywhere, first, None);
    }

    /// Asks the computer of the question until it answers.
    pub(crate) fn looks_for_certainty(&mut self, not_before: Option<Millis>) {
        if !self.is_closed {
            self.look
                .begin(How::UntilCertain, self.place.clone(), not_before);
        }
    }

    /// Does everything that is due.
    fn finish(&mut self) -> Output {
        self.turn.wake = None;
        let until = (self.tap.as_ref()).and_then(|tap| (!tap.in_doubt).then_some(tap.until));
        if until.is_some_and(|until| self.turn.is_overdue(until)) {
            self.ended(TapEnd::Unknown { record: None });
        }
        self.notes_are_overdue();
        self.searches();
        self.follows_the_fields();

        let mut page = self.shows();
        if let Some(armed) = self.armed {
            let still_can = match armed.what {
                Armed::Answer => page.can.send,
                Armed::Dismiss => page.can.dismiss,
            };
            if still_can.is_err() {
                self.armed = None;
                page.armed = None;
            }
        }
        page.number = self.page.number;
        self.page.has_typed(&page);
        let revision = self.record.as_ref().and_then(|record| record.revision);
        // A confirm button belongs to the revision it was drawn for, even when the new revision says the same words.
        let changes_confirm = page.closed_actions.is_some() && self.shown.0 != revision;
        let has_changed = page != self.page || changes_confirm;
        if has_changed {
            page.number += 1;
        }
        if page.own_words != self.page.own_words {
            self.own_words_since = page.number;
        }
        if !page.asks_back_the_same(&self.page) {
            self.back_since = page.number;
        }
        let is_the_same = match (&page.proposal, &self.page.proposal) {
            (Some(now), Some(before)) => now.proposes_the_same(before),
            (now, before) => now.is_none() && before.is_none(),
        };
        if !is_the_same || page.computer != self.page.computer {
            self.proposal_since = page.number;
        }
        self.page = page;
        if self.shown.0 != revision {
            self.shown = (revision, self.page.number);
        }
        if let Some(armed) = &mut self.armed {
            armed.since.get_or_insert(self.page.number);
        }

        self.saves();
        Output {
            actions: std::mem::take(&mut self.turn.actions),
            has_changed: has_changed || std::mem::take(&mut self.review_facts_changed),
        }
    }

    fn searches(&mut self) {
        if self.is_closed || self.is_in_back {
            return;
        }
        if !self.look.is_wanted() && self.is_open() && !matches!(self.listed, InList::Yes { .. }) {
            // Nobody would tell of a change.
            let after = self.turn.after(UNWATCHED);
            self.looks_for_certainty(Some(after));
        }
        if !self.look.is_wanted() && self.waits_for_what_comes_of_a_yes() {
            // The row has left the list, so nobody tells of it.
            let last = UNTIL_IT_IS_DONE.len() - 1;
            let pause = UNTIL_IT_IS_DONE[self.readings_after_a_yes.min(last)];
            self.readings_after_a_yes += 1;
            let after = self.turn.after(pause);
            self.looks_for_certainty(Some(after));
        }
        match self.look.step(&self.around, self.changes, &mut self.turn) {
            Found::NotYet => {}
            Found::Silent(computer) => {
                if self.record.is_none() {
                    self.away = Some(computer);
                }
            }
            Found::Nowhere => {
                let is_moving = self.listed == InList::Yes { moving: true };
                let is_on_its_way = self.tap.as_ref().is_some_and(|tap| !tap.in_doubt);
                if is_moving || is_on_its_way {
                    // Between two computers it can be at neither, and the end of a tap says more than this.
                    self.look.begin_again(self.place.clone(), &mut self.turn);
                    return;
                }
                self.look.end();
                self.away = None;
                let was_rechecking = self.checking || self.half.pending_again.is_some();
                self.checking = false;
                if was_rechecking || self.record.as_ref().is_none_or(Record::is_open) {
                    self.gone = true;
                    self.is_gone();
                }
            }
        }
    }

    /// Keeps what is half written, or deletes it when nothing is left.
    fn saves(&mut self) {
        let due = (self.saving.dirty)
            .map(|(first, last)| (last + SAVE_AFTER).min(first + SAVE_AT_LATEST));
        if !self.saving.now && !due.is_some_and(|due| self.turn.has_come(due)) {
            return;
        }
        self.half.follows_the_spoken();
        let action = if self.half.is_empty() {
            (self.saving.kept.take()).map(|_| Action::Forget)
        } else {
            let content = self.half.write();
            if self.saving.kept.as_ref() == Some(&content) {
                None
            } else {
                let paired = self.around.computers.first().map(|computer| &computer.key);
                let place = self.place.as_ref().or(self.sender.as_ref()).or(paired);
                let Some(computer) = place.cloned() else {
                    return;
                };
                self.saving.kept = Some(content.clone());
                Some(Action::Keep {
                    computer,
                    content,
                    photos: self.half.photos(),
                    recordings: self.half.recordings(),
                    at: self.turn.now.real,
                })
            }
        };
        self.saving.dirty = None;
        self.saving.now = false;
        // It comes first: as soon as an answer is on its way, the app may be gone.
        self.turn.actions.splice(0..0, action);
    }
}

fn has(asked: &Asked, option: &str) -> bool {
    asked.options().iter().any(|one| one.id == option)
}
