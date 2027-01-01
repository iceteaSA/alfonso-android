//! The pages of questions. One is open at a time, but a page that was left lives on until everything of it has ended.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use phone_question::{
    Action, Around, Computer, DecimalMark, Event, HalfWritten, KeptPhotos, Listed, NotSent, Offers,
    Opening, Output, Page, Progress, Question, ReadEnd, ReadingId, TapEnd, TapId,
};
use phone_store::Error;
use phone_views::{ComputerKey, FonsoId, Millis, Now, QuestionId};
use phone_wire::ask_get;
use phone_wire::services::PREFRONTAL;

use super::ends::{end_for_a_question, record_in, tap_of, version_and_round};
use super::facts::WantedQuestion;
use super::photos::{WaitingPhoto, lines_of};
use super::taps::{Owner, PageTap};
use super::{Do, Doing, SeenQuestion};
use crate::calls::Call;
use crate::pages::PageNumber;
use crate::storing::{Half, Job};

/// A reading of a question gets so long. The page itself waits no longer.
const READING: Millis = 10_000;
/// What couldn't be written is tried again after this time, unless something newer comes before.
const WRITE_AGAIN: Millis = 5_000;
/// The same for what couldn't be read.
const READ_AGAIN: Millis = 1_000;
/// After so many tries to read what was half written, the page opens without it. It can't be read, and to keep the person
/// from answering wouldn't bring it back.
const TRIES: u32 = 3;

pub(super) struct Questions {
    decimal_mark: DecimalMark,
    /// The page that is open, and those that were left and have something under way.
    machines: Vec<Machine>,
    /// The page that is shown, or will be as soon as what is half written has been read.
    shown: Option<(PageNumber, QuestionId)>,
    opening: Option<OpeningPage>,
    /// Secrets can be read and written.
    is_unlocked: bool,
    /// The app is in the back.
    pub in_back: bool,
    pub has_news: bool,
    pub review_seen: Option<std::sync::Arc<phone_views::ReviewSeen>>,
    /// The reply kept visible for the rest of the same question opening.
    pub shown_review: Option<(PageNumber, phone_views::ReadReview)>,
    pub(super) review_page_in_front: bool,
}

/// A page for which something still has to be read from the storage.
struct OpeningPage {
    question: QuestionId,
    sender: Option<ComputerKey>,
    tries: u32,
    /// The last try has failed.
    again_at: Option<Millis>,
}

struct Machine {
    id: QuestionId,
    question: Question,
    /// What it wants done, in its order.
    actions: VecDeque<Action>,
    /// A write is on its way to the storage. Nothing behind it may happen before it's confirmed: an answer that leaves
    /// before its words are saved could be neither found nor repeated.
    is_writing: Option<Action>,
    /// The storage has refused this, and nothing newer has come. It's tried again at this moment.
    unwritten: Option<(Action, Millis)>,
    /// The tap that is under way.
    tap: Option<TapId>,
    /// The commands about its photos that have no reply yet.
    waiting_photos: Vec<WaitingPhoto>,
    /// That tap only brings its photos so far, and surely nothing else of it has gone out.
    only_brings: bool,
    /// No list has the question any more, but it's just being answered from here. See
    /// [`questions_were_seen`](Doing::questions_were_seen).
    news_waits: bool,
    /// What it was told last.
    row: Row,
    /// The computer that was asked for the question last. The next one is asked only when that one doesn't have it.
    asked: Option<ComputerKey>,
    around: Around,
    /// The round of its form in each version that has come.
    rounds: BTreeMap<u64, u64>,
}

/// What a page knows of the lists.
#[derive(Clone, Debug, PartialEq)]
enum Row {
    Unknown,
    Listed(Listed),
    Gone,
}

impl Machine {
    /// Nothing of it is under way, so it can go.
    fn is_over(&self) -> bool {
        self.question.is_over()
            && self.actions.is_empty()
            && self.is_writing.is_none()
            && self.unwritten.is_none()
    }

    /// Remembers the round of a version that has come.
    fn learns(&mut self, record: &str) {
        if let Some((revision, round)) = version_and_round(record) {
            self.rounds.insert(revision, round);
        }
    }
}

impl Questions {
    pub fn new(decimal_mark: DecimalMark, in_back: bool) -> Self {
        Self {
            decimal_mark,
            machines: Vec::new(),
            shown: None,
            opening: None,
            is_unlocked: false,
            in_back,
            has_news: false,
            review_seen: None,
            shown_review: None,
            review_page_in_front: false,
        }
    }

    fn find(&mut self, id: &QuestionId) -> Option<&mut Machine> {
        self.machines.iter_mut().find(|machine| machine.id == *id)
    }

    fn ids(&self) -> Vec<QuestionId> {
        let machines = self.machines.iter();
        machines.map(|machine| machine.id.clone()).collect()
    }

    pub fn has(&self, id: &QuestionId) -> bool {
        self.machines.iter().any(|machine| machine.id == *id)
    }

    pub fn machine_of(&mut self, id: &QuestionId) -> Option<&Question> {
        self.find(id).map(|machine| &machine.question)
    }

    /// Its page opens as soon as what is half written has been read.
    pub fn is_opening(&self, id: &QuestionId) -> bool {
        self.opening.as_ref().is_some_and(|its| its.question == *id)
    }

    pub fn photo_waits(&mut self, id: &QuestionId, waiting: WaitingPhoto) {
        if let Some(machine) = self.find(id) {
            machine.waiting_photos.push(waiting);
        }
    }

    pub fn take_waiting_photos(&mut self, id: &QuestionId) -> Vec<WaitingPhoto> {
        let machine = self.find(id);
        machine.map_or_else(Vec::new, |its| std::mem::take(&mut its.waiting_photos))
    }

    /// Everything of this page is on the storage.
    pub fn is_kept(&mut self, id: &QuestionId) -> bool {
        self.find(id).is_some_and(|machine| {
            let mut actions = machine.actions.iter();
            machine.is_writing.is_none()
                && machine.unwritten.is_none()
                && !actions.any(|it| matches!(it, Action::Keep { .. } | Action::Forget))
        })
    }

    /// The page that is shown, if it's there already.
    pub fn open_machine(&self) -> Option<(&QuestionId, &Question)> {
        let (_, id) = self.shown.as_ref()?;
        let machine = self.machines.iter().find(|machine| machine.id == *id)?;
        Some((id, &machine.question))
    }

    /// Those that wait no more, because everything of this page is on the storage.
    pub fn kept_photos(&mut self, id: &QuestionId) -> Vec<WaitingPhoto> {
        match self.is_kept(id) {
            true => self.take_waiting_photos(id),
            false => Vec::new(),
        }
    }

    /// The Fonso in the head of the open page.
    pub fn asker(&self) -> Option<FonsoId> {
        let (_, page) = self.page()?;
        Some(page.who.as_ref()?.fonso.as_ref()?.fonso.clone())
    }

    pub fn wanted(&self) -> Vec<WantedQuestion> {
        let open = self.machines.iter().map(|machine| {
            let asked_by = machine.question.asked_by();
            WantedQuestion {
                id: machine.id.clone(),
                asked_by: asked_by.and_then(|by| by.fonso.clone()),
                recipient: machine.question.recipient().cloned(),
            }
        });
        let opening = self.opening.iter().map(|its| WantedQuestion {
            id: its.question.clone(),
            asked_by: None,
            recipient: None,
        });
        open.chain(opening).collect()
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let machines = self.machines.iter().flat_map(|machine| {
            let again = machine.unwritten.as_ref().map(|(_, at)| *at);
            machine.question.wake_at().into_iter().chain(again)
        });
        let opening = self.opening.iter().filter_map(|its| its.again_at);
        machines.chain(opening).min()
    }

    /// The page that is shown.
    pub fn page(&self) -> Option<(PageNumber, &Page)> {
        let (number, id) = self.shown.as_ref()?;
        let machine = self.machines.iter().find(|machine| machine.id == *id)?;
        Some((*number, machine.question.page()))
    }

    pub fn number(&self) -> Option<PageNumber> {
        self.shown.as_ref().map(|(number, _)| *number)
    }
}

impl Doing {
    pub fn review_seen(&mut self, seen: std::sync::Arc<phone_views::ReviewSeen>) {
        self.questions.review_seen = Some(seen);
        self.questions.has_news = true;
    }

    pub fn question_is_in_front(&mut self, in_front: bool) {
        if in_front && !self.questions.review_page_in_front {
            self.questions.has_news |= self.questions.page().is_some();
        }
        self.questions.review_page_in_front = in_front;
    }

    pub fn shown_question_review(&self) -> Option<&phone_views::ReadReview> {
        let (page, review) = self.questions.shown_review.as_ref()?;
        (self.questions.number() == Some(*page)).then_some(review)
    }

    pub fn asking_fonso(&self, id: &QuestionId) -> Option<&FonsoId> {
        self.questions
            .machines
            .iter()
            .find(|it| it.id == *id)?
            .question
            .asking_fonso()
    }

    // Opening and closing

    pub(super) fn opens_question(
        &mut self,
        question: QuestionId,
        sender: Option<ComputerKey>,
        number: PageNumber,
        now: Now,
    ) {
        self.questions.shown = Some((number, question.clone()));
        self.questions.opening = None;
        if self.questions.find(&question).is_some() {
            // It was left a moment ago, and something of it is still under way.
            self.tell_question(&question, Event::Open, now);
            self.questions.has_news = true;
            return self.early_photos_go_on(now);
        }
        self.questions.opening = Some(OpeningPage {
            question,
            sender,
            tries: 0,
            again_at: None,
        });
        // Photos for a page that was to be opened before this one have come too late, and their commands get their reply.
        self.early_photos_go_on(now);
        self.reads_the_half();
    }

    pub(super) fn closes_question(&mut self, now: Now) {
        self.questions.opening = None;
        self.early_photos_go_on(now);
        self.names_are_not_needed();
        if let Some((_, question)) = self.questions.shown.take() {
            self.tell_question(&question, Event::Close, now);
            self.questions_go(now);
        }
    }

    /// The keys are open, so what is half written can be read.
    pub(super) fn questions_are_unlocked(&mut self) {
        self.questions.is_unlocked = true;
        self.reads_the_half();
    }

    fn reads_the_half(&mut self) {
        if !self.questions.is_unlocked {
            return;
        }
        if let Some(opening) = &mut self.questions.opening {
            opening.again_at = None;
            let question = opening.question.clone();
            self.act(Do::Job(Job::ReadAnswer(question)));
        }
    }

    /// The storage says what was half written of an answer.
    pub fn answer_was_read(
        &mut self,
        question: &QuestionId,
        half: Result<Option<HalfWritten>, Error>,
        now: Now,
    ) {
        let opening = self
            .questions
            .opening
            .take_if(|it| it.question == *question);
        let Some(mut opening) = opening else {
            return;
        };
        let kept = match half {
            Ok(kept) => kept,
            Err(_) if opening.tries + 1 < TRIES => {
                opening.tries += 1;
                opening.again_at = Some(now.steady.saturating_add(READ_AGAIN));
                self.questions.opening = Some(opening);
                return;
            }
            Err(_) => None,
        };
        let seen = self.seen.questions.iter().find(|it| it.id == *question);
        let seen = seen.cloned();
        let row = row_of(seen.as_ref(), &Row::Unknown);
        let around = self.around(seen.as_ref());
        let listed = match &row {
            Row::Listed(listed) => Some(listed.clone()),
            Row::Unknown | Row::Gone => None,
        };
        let first = Opening {
            question: question.clone(),
            listed: listed.clone(),
            sender: opening.sender,
            around: around.clone(),
            kept,
            decimal_mark: self.questions.decimal_mark,
            in_back: self.questions.in_back,
        };
        let (machine, output) = Question::open(first, now);
        let mut machine = Machine {
            id: question.clone(),
            question: machine,
            actions: VecDeque::new(),
            is_writing: None,
            unwritten: None,
            tap: None,
            waiting_photos: Vec::new(),
            only_brings: false,
            news_waits: false,
            row: Row::Unknown,
            asked: None,
            around,
            rounds: BTreeMap::new(),
        };
        if let Some(listed) = &listed {
            machine.learns(listed.record.get());
            machine.row = row;
        }
        self.questions.machines.push(machine);
        self.questions.has_news = true;
        self.question_says(question, output, now);
        // Now it also hears if no list has it.
        self.questions_were_seen(now);
        self.early_photos_go_on(now);
    }

    // What the machines hear and say

    /// An input of the person on the open page.
    pub(super) fn on_question(&mut self, event: Event, now: Now) {
        if let Some((_, question)) = self.questions.shown.clone() {
            if event == Event::TryNow {
                self.names_are_tried_again();
            }
            self.tell_question(&question, event, now);
        }
    }

    pub(super) fn tell_question(&mut self, id: &QuestionId, event: Event, now: Now) {
        if let Some(machine) = self.questions.find(id) {
            let output = machine.question.handle(event, now);
            self.question_says(id, output, now);
        }
    }

    fn question_says(&mut self, id: &QuestionId, output: Output, now: Now) {
        let is_shown = matches!(&self.questions.shown, Some((_, shown)) if shown == id);
        self.questions.has_news |= is_shown && output.has_changed;
        self.naming.may_differ |= is_shown;
        if let Some(machine) = self.questions.find(id) {
            machine.actions.extend(output.actions);
        }
        self.question_goes_on(id, now);
        self.looks_at_the_question(id, now);
    }

    /// The review of the document that the page of this question is about.
    pub(super) fn review_of(&self, id: &QuestionId) -> Option<phone_notes::ReviewId> {
        let mut machines = self.questions.machines.iter();
        let machine = machines.find(|machine| machine.id == *id)?;
        let document = machine.question.page().document.as_ref()?;
        Some(document.review.clone())
    }

    /// Does what the page wants, one after the other, as far as the storage has come.
    fn question_goes_on(&mut self, id: &QuestionId, now: Now) {
        loop {
            let Some(machine) = self.questions.find(id) else {
                return;
            };
            if machine.is_writing.is_some() {
                return;
            }
            let Some(action) = machine.actions.pop_front() else {
                return;
            };
            match action {
                Action::Keep { .. } | Action::Forget => self.writes_the_half(id, action),
                Action::Read { reading, computer } => {
                    let call = Call {
                        service: PREFRONTAL,
                        operation: "ask.get",
                        params: ask_get(id.as_str()).to_string(),
                    };
                    machine.asked = Some(computer.clone());
                    self.look_for_a_question(id.clone(), reading, computer, call, READING);
                }
                Action::Recall(tap) => self.takes_back(&Owner::Question(id.clone(), tap), now),
                Action::TakeNotes { tap, .. } => self.takes_the_notes(id, tap, now),
                Action::NotesEnded { tap, end } => {
                    self.answer_with_notes_ended(id, tap, end, now);
                }
                Action::Send {
                    tap,
                    computer,
                    command,
                } => {
                    let revision = match &command {
                        phone_question::Command::Answer { revision, .. } => *revision,
                        _ => 0,
                    };
                    let round = machine.rounds.get(&revision).copied().unwrap_or_default();
                    machine.tap = Some(tap);
                    let asked_by = machine.question.asked_by();
                    let fonso = (machine.around.fonso.as_ref())
                        .map(|asker| asker.fonso.clone())
                        .or_else(|| asked_by.and_then(|by| by.fonso.clone()));
                    let Some(computer) = self.number_of(&computer) else {
                        let gone = TapEnd::NotSent(NotSent::Unreachable);
                        self.question_hears_the_end(id, tap, gone, now);
                        continue;
                    };
                    let (what, at, settles) = tap_of(command, round);
                    let tap = PageTap {
                        id: self.ids.next(),
                        owner: Owner::Question(id.clone(), tap),
                        computer,
                        fonso,
                        tap: what,
                        at,
                        until: None,
                        settles,
                    };
                    self.page_taps(tap, now);
                }
            }
        }
    }

    // The storage

    fn writes_the_half(&mut self, id: &QuestionId, action: Action) {
        let half = match &action {
            Action::Keep {
                computer,
                content,
                photos,
                recordings,
                at,
            } => Some(Half {
                computer: computer.clone(),
                content: content.clone(),
                photos: lines_of(photos),
                recordings: recordings.clone(),
                at: *at,
            }),
            _ => None,
        };
        if let Some(machine) = self.questions.find(id) {
            machine.unwritten = None;
            machine.is_writing = Some(action);
        }
        self.act(Do::Job(Job::KeepAnswer(id.clone(), half)));
    }

    /// The storage has kept what is half written, or couldn't.
    pub fn answer_was_kept(&mut self, id: &QuestionId, kept: Result<(), Error>, now: Now) {
        let Some(machine) = self.questions.find(id) else {
            return;
        };
        let written = machine.is_writing.take();
        if kept.is_ok() {
            let photos = match written {
                Some(Action::Keep { photos, .. }) => photos,
                _ => KeptPhotos::default(),
            };
            self.photos_are_now(id, &photos, now);
        } else if let Err(error) = &kept {
            // What was to go out behind it doesn't. The person hears it from the page, and the words are still in it.
            // Neither do the notes that it waits for.
            let sends = machine.actions.iter().filter_map(|action| match action {
                Action::Send { tap, .. } | Action::TakeNotes { tap, .. } => Some(*tap),
                _ => None,
            });
            let sends: Vec<TapId> = sends.collect();
            (machine.actions)
                .retain(|action| !matches!(action, Action::Send { .. } | Action::TakeNotes { .. }));
            let is_newer = |action: &Action| matches!(action, Action::Keep { .. } | Action::Forget);
            let has_newer = machine.actions.iter().any(is_newer);
            if !has_newer {
                let at = now.steady.saturating_add(WRITE_AGAIN);
                machine.unwritten = written.map(|action| (action, at));
            }
            for tap in sends {
                let end = TapEnd::NotSent(NotSent::NotStored);
                self.question_hears_the_end(id, tap, end, now);
            }
            if !has_newer {
                self.photos_are_not_kept(id, error, now);
            }
            self.question_was_not_saved(id);
        }
        self.question_goes_on(id, now);
        self.photos_are_kept(id);
        self.question_was_saved(id);
        self.questions_go(now);
    }

    fn writes_again(&mut self, id: &QuestionId) {
        let unwritten = self.questions.find(id).and_then(|machine| {
            // Something newer may just be on its way.
            let is_free = machine.is_writing.is_none();
            machine.unwritten.take().filter(|_| is_free)
        });
        if let Some((action, _)) = unwritten {
            self.writes_the_half(id, action);
        }
    }

    // The computers

    pub(super) fn question_was_read(
        &mut self,
        id: &QuestionId,
        reading: ReadingId,
        end: ReadEnd,
        now: Now,
    ) {
        if let ReadEnd::Answered(body) = &end
            && let Some(record) = record_in(body)
            && let Some(machine) = self.questions.find(id)
        {
            machine.learns(record.get());
        }
        self.tell_question(id, Event::Read(reading, end), now);
    }

    #[allow(clippy::too_many_arguments, reason = "all of it belongs to one end")]
    pub(super) fn question_tap_ended(
        &mut self,
        id: &QuestionId,
        tap: TapId,
        end: phone_changes::End,
        answer: Option<&phone_changes::Answer>,
        is_updating: bool,
        now: Now,
    ) {
        let end = end_for_a_question(end, answer, is_updating);
        self.question_hears_the_end(id, tap, end, now);
        self.questions_go(now);
    }

    /// The page hears how far its tap is.
    pub(super) fn question_tap_progresses(
        &mut self,
        id: &QuestionId,
        tap: TapId,
        progress: Progress,
        now: Now,
    ) {
        self.tell_question(id, Event::Progress(tap, progress), now);
        // As long as the photos are on their way, nothing of the tap can have ended the question, so that's no reason to wait with
        // the news. Four photos can take minutes.
        let nothing_is_out = progress.brings_photos && progress.can_be_taken_back;
        let Some(machine) = self.questions.find(id) else {
            return;
        };
        machine.only_brings = nothing_is_out;
        if nothing_is_out && std::mem::take(&mut machine.news_waits) {
            self.question_is_gone(id, now);
        }
    }

    fn question_hears_the_end(&mut self, id: &QuestionId, tap: TapId, end: TapEnd, now: Now) {
        let Some(machine) = self.questions.find(id) else {
            return;
        };
        let record = match &end {
            TapEnd::Recorded(phone_question::Recorded::Question(record)) => Some(record),
            TapEnd::Refused { record, .. } | TapEnd::Unknown { record } => record.as_ref(),
            TapEnd::Recorded(_) | TapEnd::NotSent(_) | TapEnd::AgainBlocked(_) => None,
        };
        if let Some(record) = record.cloned() {
            machine.learns(record.get());
        }
        if machine.tap == Some(tap) {
            machine.tap = None;
            machine.only_brings = false;
        }
        let news_waited = std::mem::take(&mut machine.news_waits);
        self.tell_question(id, Event::Ended(tap, end), now);
        if news_waited {
            self.question_is_gone(id, now);
        }
    }

    /// Tells every page what is new of its row and of what stands around it.
    ///
    /// **That the question has ended waits while a tap about it is under way.** The computer records an answer and tells
    /// everybody, while its reply to this phone is still travelling. Taken at once, our own answer would look like somebody
    /// else's.
    pub(super) fn questions_were_seen(&mut self, now: Now) {
        for seen in self.seen.questions.clone() {
            let id = &seen.id;
            let around = self.around(Some(&seen));
            let Some(machine) = self.questions.find(id) else {
                continue;
            };
            let has_moved_on = machine.around != around;
            machine.around = around.clone();
            let row = row_of(Some(&seen), &machine.row);
            let is_new = row != machine.row;
            // The row first: a computer that is there again is asked for the question of the row that it has.
            match row {
                Row::Listed(listed) if is_new => {
                    machine.news_waits = false;
                    machine.row = Row::Listed(listed.clone());
                    machine.learns(listed.record.get());
                    self.tell_question(id, Event::Listed(listed), now);
                }
                Row::Gone if is_new && machine.tap.is_some() && !machine.only_brings => {
                    machine.news_waits = true;
                }
                Row::Gone if is_new => self.question_is_gone(id, now),
                Row::Listed(_) | Row::Gone | Row::Unknown => {}
            }
            if has_moved_on {
                self.tell_question(id, Event::Around(around), now);
            }
        }
    }

    /// The questions that the person has just answered or dismissed here, as long as nobody knows what has come of it.
    pub fn answering(&self) -> BTreeSet<QuestionId> {
        self.taps.settling().cloned().collect()
    }

    /// The computer that has this question, by its page. For one that is over, no list says it any more.
    pub fn computer_with(&self, question: &QuestionId) -> Option<ComputerKey> {
        let mut machines = self.questions.machines.iter();
        let machine = machines.find(|machine| machine.id == *question)?;
        match &machine.row {
            Row::Listed(listed) => Some(listed.computer.clone()),
            Row::Unknown | Row::Gone => machine.asked.clone(),
        }
    }

    /// A tap belongs to one opening, not to the next page even if it has similar words.
    pub(crate) fn question_at(&self, page: PageNumber) -> Option<(&QuestionId, &Question)> {
        (self.questions.number() == Some(page)).then_some(())?;
        self.questions.open_machine()
    }

    fn question_is_gone(&mut self, id: &QuestionId, now: Now) {
        if let Some(machine) = self.questions.find(id) {
            machine.row = Row::Gone;
            self.tell_question(id, Event::NotListed, now);
        }
    }

    fn around(&self, seen: Option<&SeenQuestion>) -> Around {
        let computers = self.seen.computers.iter().map(|computer| Computer {
            key: computer.key.clone(),
            name: computer.name.clone(),
            reach: if self
                .number_of(&computer.key)
                .is_some_and(|number| self.refusing_phone.contains(&number))
            {
                phone_views::Reach::NotPaired { last_answer: None }
            } else {
                computer.reach
            },
            offers: Offers {
                reopen: computer.reopen,
                park_closed: computer.park_closed,
                ..Offers::ALL
            },
        });
        Around {
            computers: computers.collect(),
            fonso: seen.and_then(|seen| seen.fonso.clone()),
            recipient: seen.and_then(|seen| seen.recipient.clone()),
            runs: seen.and_then(|seen| seen.runs.clone()),
        }
    }

    // The app and the time

    /// The app leaves the front, and Android may end it at any time.
    pub(super) fn questions_back(&mut self, now: Now) {
        self.questions.in_back = true;
        // Those that were left, too: the person can open them once more before the app is in front.
        for id in self.questions.ids() {
            self.tell_question(&id, Event::Back, now);
            self.writes_again(&id);
        }
    }

    pub(super) fn questions_front(&mut self, now: Now) {
        self.questions.in_back = false;
        self.names_are_tried_again();
        for id in self.questions.ids() {
            self.tell_question(&id, Event::Front, now);
        }
    }

    pub(super) fn questions_tick(&mut self, now: Now) {
        let has_come = |at: Option<Millis>| at.is_some_and(|at| at <= now.steady);
        let mut due = Vec::new();
        for machine in &self.questions.machines {
            let writes = has_come(machine.unwritten.as_ref().map(|(_, at)| *at));
            due.push((
                machine.id.clone(),
                writes,
                has_come(machine.question.wake_at()),
            ));
        }
        for (id, writes, ticks) in due {
            if writes {
                self.writes_again(&id);
            }
            if ticks {
                self.tell_question(&id, Event::Tick, now);
            }
        }
        let opening = self.questions.opening.as_ref();
        if has_come(opening.and_then(|opening| opening.again_at)) {
            self.reads_the_half();
        }
        self.questions_go(now);
    }

    /// Drops the pages that were left and of which nothing is under way any more.
    fn questions_go(&mut self, now: Now) {
        let over = self
            .questions
            .machines
            .extract_if(.., |machine| machine.is_over());
        for gone in over.collect::<Vec<_>>() {
            self.question_leaves_its_paper(&gone.id, now);
            self.notes.question_is_gone(&gone.id);
        }
    }

    /// Whether anything of a question's page still has to be written.
    #[cfg(test)]
    pub(super) fn machines(&self) -> usize {
        self.questions.machines.len()
    }
}

/// The row as it's told to the page that knows `last`.
fn row_of(seen: Option<&SeenQuestion>, last: &Row) -> Row {
    let Some(seen) = seen else {
        return Row::Unknown;
    };
    let Some(listed) = &seen.listed else {
        // A list that hasn't been read could still have it.
        return if seen.all_read {
            Row::Gone
        } else {
            last.clone()
        };
    };
    let record = listed.record.clone().or_else(|| match last {
        // While its Fonso moves, no list has the row, and the last one counts.
        Row::Listed(last) => Some(last.record.clone()),
        Row::Unknown | Row::Gone => None,
    });
    match record {
        Some(record) => Row::Listed(Listed {
            computer: listed.computer.clone(),
            record,
            moving: listed.moving,
        }),
        None => last.clone(),
    }
}
