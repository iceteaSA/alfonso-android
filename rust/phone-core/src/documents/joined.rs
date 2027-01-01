//! The rules for documents with everything that they need, but without the work loop. The table stands at the head of
//! [`documents`](super).

use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;

use phone_changes::{Answer as Said, Order as Sequence};
use phone_chat::phone_display::Spot;
use phone_chat::{Copied, RowCopy};
use phone_colors::Language;
use phone_documents::{
    Answer, AskId, Chat, Confirmed, Documents, Event, Facts, FileName, Found, HandOver, Kind, Note,
    Opening, Order, Own, Page, PageFiles, Picture, PictureKey, Rank, Row, RowId, Source, State,
    Stored, Target, Trouble, ViewId, WebState, Within, WriteId,
};
use phone_views::{ComputerKey, Millis, Now};
use phone_wire::PAGE_BUNDLE;

use super::asked::{Caller, Calls};
use super::folder::{self, FOLDER};
use super::player::{Stands, Video, Videos};
use super::reading::{self, COPY_LIVES, IsOver, WriteText};
use super::{
    Begins, Bench, CopyIs, DocumentNews, DocumentText, DocumentWork, Offers, OnDocument,
    PictureShows, Place, RowShows, RowsFrom, RowsNews, Shown, ShownVersion, TextColors, TextNumber,
    TextRows, TextStands, is_a_name,
};
use crate::calls::Call;
use crate::chatting::SeenComputer;
use crate::clock::Clock;
use crate::coloring::{self, Reading};
use crate::driver::{
    ChangeEnd, ChangeNumber, LookNumber, NotRun, Order as ForDriver, UnknownCause,
};
use crate::kotlin::CommandId;
use crate::pages::PageNumber;
use crate::storage_page::{Part, Round};
use crate::work::Message;

/// The first number of a fetch. The two halves of the loop number their looks upwards from 1 and downwards from the highest
/// number there is, so none of the three ever meets another. A page that has to be sealed is a change, and those of others count from
/// 1, too.
const FIRST_FETCH: u64 = 1 << 62;

/// The word that a service has for an operation that it doesn't know. The rules read it as such.
const NOT_OFFERED: &str = "unknown_method";
/// The code of a computer whose answer is longer than this phone takes.
const ANSWER_TOO_LARGE: &str = "fed_body_too_large";

/// While a video comes, the free room is measured again after this time.
const MEASURED_FOR: Millis = 10_000;

/// A question of the rules that has no answer yet.
struct Asked {
    ask: AskId,
    computer: ComputerKey,
    /// It went out as a change, and those can't be given up.
    is_a_change: bool,
    /// Its answer says how large something is that was opened. Whether a large video fits onto the phone is decided with it.
    needs_the_room: bool,
}

/// The page that is open.
struct OpenPage {
    number: PageNumber,
    /// `None` until the rules know the folder.
    page: Option<Page>,
    /// `None` for what "Show all" has opened. The rules know nothing of that.
    source: Option<Source>,
    whole: Option<Whole>,
    /// For a file that the page of a call has named.
    in_call: Option<InCall>,
    copied: Option<Copied>,
    text: Option<OpenText>,
    copy: CopyIs,
    /// The video, with its file as it was told last.
    video: Option<(Video, Option<Stored>)>,
    has_news: bool,
    /// The screen has nothing of it.
    is_new: bool,
    is_over: IsOver,
}

/// What the page of a call knows of a file that it names.
pub(crate) struct InCall {
    /// The folder, for the head of the page.
    pub folder: String,
    /// Where the tap leads. `None` for the file as a whole.
    pub spot: Option<Spot>,
}

/// What "Show all" opens.
pub(crate) struct Whole {
    pub copy: Arc<RowCopy>,
    /// What the page is called.
    pub name: Option<Arc<str>>,
    pub computer: ComputerKey,
    /// The name for another app.
    pub file: &'static str,
    pub kind: Kind,
}

struct OpenText {
    number: TextNumber,
    file: Stored,
    is_markdown: bool,
    line: Option<u64>,
    /// `None` until it was read.
    laid: Option<Shown>,
    rows: Vec<TextRows>,
    /// The words for another app, when the text lies in memory.
    plain: Option<Arc<str>>,
    colors: Colors,
    is_over: IsOver,
}

/// The colors of a text, as far as somebody has asked for its rows.
#[derive(Default)]
struct Colors {
    /// Of a text that is shown line by line. `None` when nobody knows its language, or when it can't be read any more.
    language: Option<Language>,
    /// How far such a text was read.
    reading: Option<Box<Reading>>,
    /// Rows that have gone to the screen without colors, the newest at the end: that's where the person is.
    wanted: Vec<Range<u64>>,
    news: Vec<TextColors>,
}

/// The photos of messages that are still on their way.
#[derive(Default)]
struct OwnPhotos {
    /// By their checksums.
    there: BTreeMap<Arc<str>, PathBuf>,
    /// What each one is, or `None` for one that can't be read or wasn't read yet.
    facts: BTreeMap<Arc<str>, Option<Facts>>,
    told: Vec<Own>,
}

/// See the head of this module.
pub(crate) struct Documenting {
    lasting_offset: Millis,
    clock: Arc<dyn Clock>,
    inbox: Sender<Message>,
    documents: PathBuf,
    folder: Bench<folder::Job>,
    reader: Bench<reading::Job>,
    videos: Arc<Videos>,
    /// `None` until the folder was looked at.
    rules: Option<Documents>,
    /// Knows nothing, and says so to whoever asks before that.
    blank: Documents,
    /// The folder is being looked at, or was.
    has_begun: bool,
    /// The phone has left its account meanwhile, and nothing that is found there counts.
    is_emptied: bool,
    /// What has happened before the rules were there.
    early: Vec<Event>,
    asked: BTreeMap<LookNumber, Asked>,
    numbers: BTreeMap<AskId, LookNumber>,
    last_fetch: u64,
    /// The paired computers, as the rules were told last.
    computers: Vec<SeenComputer>,
    /// The questions that links near the screen name and that wait.
    questions: Vec<Arc<str>>,
    /// The rows near the screen of each open chat.
    near: BTreeMap<Chat, Vec<Row>>,
    /// Those of them that look different since they were last given out.
    news: BTreeMap<Chat, BTreeSet<RowId>>,
    own: OwnPhotos,
    open: Option<OpenPage>,
    last_text: TextNumber,
    /// So often the room is being measured, and when it was measured last.
    measuring: usize,
    measured_at: Millis,
    /// Answers that wait for it.
    held: Vec<(AskId, Option<Answer>)>,
    /// The bytes of each write that the folder's thread hasn't confirmed yet. They're in memory until then.
    writing: BTreeMap<WriteId, u64>,
    work: DocumentWork,
    /// The files that are looked at as a whole.
    looking: BTreeMap<WriteId, (FileName, IsOver)>,
    /// The texts of other pages that were written into files, or couldn't be.
    written: Vec<(PageNumber, IsOver, CopyIs)>,
    /// The same for the record of the app, each with the command that waits for it.
    shared_records: Vec<(CommandId, Option<PathBuf>)>,
    /// The rounds in which the folder has to be counted as soon as the rules are there: they may have files to delete before.
    counts: Vec<Round>,
    counted: Vec<(Round, Part)>,
    /// When the oldest copy for another app has to go.
    copies_go_at: Option<Millis>,
    /// Whoever waits for a file of a page of the web.
    calls: Calls,
    list: Vec<ForDriver>,
}

/// What a new one gets.
pub(crate) struct Parts {
    pub clock: Arc<dyn Clock>,
    pub inbox: Sender<Message>,
    pub folder: Bench<folder::Job>,
    pub reader: Bench<reading::Job>,
    pub videos: Arc<Videos>,
}

fn set(is_over: &IsOver) {
    is_over.store(true, Ordering::Relaxed);
}

/// Nothing that was begun for a page outlives the core.
impl Drop for Documenting {
    fn drop(&mut self) {
        for (_, is_over) in self.looking.values() {
            set(is_over);
        }
        if let Some(open) = self.open.take() {
            open.ends();
        }
        self.videos.is(None);
    }
}

impl OpenPage {
    fn ends(&self) {
        set(&self.is_over);
        if let Some(text) = &self.text {
            set(&text.is_over);
        }
        if let Some((video, _)) = &self.video {
            video.is_over();
        }
    }
}

/// The language of the file that is shown, if somebody knows it by its name.
fn language_of(source: Option<&Source>, whole: Option<&Whole>, page: &Page) -> Option<Language> {
    if let Some(whole) = whole {
        return Language::of_word(whole.copy.language.as_deref()?);
    }
    match (source, &page.name) {
        (Some(Source::File { path, .. }), _) => Language::of_file(path),
        (_, name) => Language::of_file(name.as_deref()?),
    }
}

impl Documenting {
    pub fn new(parts: Parts, cache_folder: &Path) -> Self {
        let Parts {
            clock,
            inbox,
            folder,
            reader,
            videos,
        } = parts;
        let now = clock.now().now();
        Self {
            clock,
            inbox,
            documents: cache_folder.join(FOLDER),
            lasting_offset: 0,
            folder,
            reader,
            videos,
            rules: None,
            blank: Documents::start(Found::default(), now).0,
            has_begun: false,
            is_emptied: false,
            early: Vec::new(),
            asked: BTreeMap::new(),
            numbers: BTreeMap::new(),
            last_fetch: FIRST_FETCH,
            computers: Vec::new(),
            questions: Vec::new(),
            near: BTreeMap::new(),
            news: BTreeMap::new(),
            own: OwnPhotos::default(),
            open: None,
            last_text: 0,
            measuring: 0,
            measured_at: Millis::MIN,
            held: Vec::new(),
            writing: BTreeMap::new(),
            work: DocumentWork::default(),
            looking: BTreeMap::new(),
            written: Vec::new(),
            shared_records: Vec::new(),
            counts: Vec::new(),
            counted: Vec::new(),
            copies_go_at: None,
            calls: Calls::default(),
            list: Vec::new(),
        }
    }

    // The start and the end

    /// Looks at the folder, once. The store has to be open.
    pub fn begins(&mut self) {
        if !std::mem::replace(&mut self.has_begun, true) {
            let now = self.clock.now();
            self.lasting_offset = now.lasting_offset();
            self.in_the_folder(folder::Job::Look);
            self.reads(reading::Job::ClearCopies(now.lasting));
        }
    }

    fn has_found(
        &mut self,
        files: Vec<phone_documents::FoundFile>,
        notes: Vec<(String, Note)>,
        run_fully: Confirmed,
    ) {
        if self.rules.is_some() || !self.has_begun {
            return;
        }
        let time = self.clock.now();
        let now = time.now();
        let paired = self.computers.iter().map(|its| its.key.clone()).collect();
        let mut found = Found {
            files,
            notes,
            paired,
            run_fully,
        };
        if self.is_emptied {
            found.files.clear();
            found.notes.clear();
        }
        let (rules, orders) = Documents::start(
            found,
            Now {
                real: time.lasting,
                ..now
            },
        );
        self.rules = Some(rules);
        self.do_all(orders);
        for event in std::mem::take(&mut self.early) {
            self.tell(event, now);
        }
        for round in std::mem::take(&mut self.counts) {
            self.in_the_folder(folder::Job::Count(round));
        }
        // Whoever has asked about them before was told that nobody knows anything.
        for (chat, rows) in &self.near {
            let ids = rows.iter().map(|row| Arc::clone(&row.id));
            self.news.entry(chat.clone()).or_default().extend(ids);
        }
    }

    /// The phone has left its account. Nothing of any document may stay.
    pub fn signs_out(&mut self, now: Now) {
        self.is_left();
        self.near.clear();
        self.news.clear();
        self.own = OwnPhotos::default();
        self.questions.clear();
        self.computers.clear();
        self.early.clear();
        self.held.clear();
        if self.rules.is_some() {
            self.tell(Event::SignedOut, now);
        } else {
            // Nobody knows yet what lies there, and nobody has to.
            self.is_emptied = true;
            self.in_the_folder(folder::Job::Do(Box::new(Order::DeleteEverything)));
            let none = Order::RunFully(Confirmed::default());
            self.in_the_folder(folder::Job::Do(Box::new(none)));
        }
        self.reads(reading::Job::ClearAllCopies);
    }

    // The rules

    fn rules(&self) -> &Documents {
        self.rules.as_ref().unwrap_or(&self.blank)
    }

    fn tell(&mut self, event: Event, now: Now) {
        let lasting = self.age_time(now);
        match &mut self.rules {
            Some(rules) => {
                let orders = rules.handle(
                    event,
                    Now {
                        real: lasting,
                        ..now
                    },
                );
                let waits = rules.held();
                self.do_all(orders);
                let is_written: u64 = self.writing.values().sum();
                self.work.most_held = self.work.most_held.max(waits + is_written);
            }
            None => {
                self.early.push(event);
                self.begins();
            }
        }
    }

    fn do_all(&mut self, orders: Vec<Order>) {
        for order in orders {
            self.does(order);
        }
    }

    fn does(&mut self, order: Order) {
        match order {
            Order::Ask {
                ask,
                computer,
                call,
                time,
                rank,
            } => {
                self.last_fetch += 1;
                let look = LookNumber(self.last_fetch);
                let needs_the_room = rank == Rank::Opened && call.operation == "artifact.stat";
                // It looks like a question, and asked twice it gives the same. But the computer stores the sealed page and lists the
                // operation as a change, and what is listed as one is never sent as anything else.
                let is_a_change = call.operation == PAGE_BUNDLE;
                self.numbers.insert(ask, look);
                self.asked.insert(
                    look,
                    Asked {
                        ask,
                        computer: computer.clone(),
                        is_a_change,
                        needs_the_room,
                    },
                );
                let call = Call {
                    service: call.service,
                    operation: call.operation,
                    params: call.params,
                };
                self.list.push(if is_a_change {
                    ForDriver::Change {
                        report_handoff: false,
                        session: None,
                        change: ChangeNumber(look.0),
                        computer,
                        sequence: Sequence::PAGES,
                        call,
                        piece: None,
                        time,
                    }
                } else {
                    ForDriver::Fetch {
                        look,
                        computer,
                        call,
                        time,
                        rank,
                    }
                });
            }
            Order::Forget(ask) => {
                if let Some(look) = self.numbers.remove(&ask)
                    && let Some(asked) = self.asked.remove(&look)
                {
                    self.gives_up(look, &asked);
                }
            }
            Order::Look(number, file) => {
                let is_over = IsOver::default();
                let path = self.documents.join(&*file);
                self.looking.insert(number, (file, is_over.clone()));
                self.reads(reading::Job::Look(number, path, is_over));
            }
            Order::Rows(chat, rows) => self.news.entry(chat).or_default().extend(rows),
            Order::Page(view, page) => self.page_is(view, page),
            Order::File { view, file, stored } => self.calls.end(view.0, file, stored.as_ref()),
            order => {
                if let Order::Write(write) = &order {
                    let bytes = write.bytes.len() as u64;
                    self.writing.insert(write.number, bytes);
                    self.work.writes.0 += 1;
                    self.work.writes.1 += bytes;
                }
                if matches!(order, Order::Note(..)) {
                    self.work.notes += 1;
                    let _ = self.inbox.send(Message::AgeWrite);
                }
                if let Order::Delete(names) = &order {
                    // Nobody needs to know any more what they are.
                    let gone = self.looking.values();
                    let gone = gone.filter(|(file, _)| names.contains(file));
                    gone.for_each(|(_, is_over)| set(is_over));
                }
                self.in_the_folder(folder::Job::Do(Box::new(order)));
            }
        }
    }

    // The threads

    fn in_the_folder(&mut self, job: folder::Job) {
        if let Err(job) = self.folder.give(job) {
            let _ = self.inbox.send(Message::InTheFolder(job.is_not_done()));
        }
    }

    fn reads(&mut self, job: reading::Job) {
        if let Err(job) = self.reader.give(job) {
            let _ = self.inbox.send(Message::ReadADocument(job.is_not_done()));
        }
    }

    /// The thread of the folder has done something.
    pub fn was_done(&mut self, done: folder::Done, now: Now) {
        self.folder.is_done();
        match done {
            folder::Done::Found(files, notes, run_fully) => {
                self.has_found(files, notes, run_fully);
            }
            folder::Done::Stored(number, is_there) => {
                self.writing.remove(&number);
                self.tell(Event::Stored(number, is_there), now);
                if self.plays() && now.steady.saturating_sub(self.measured_at) >= MEASURED_FOR {
                    self.measures(now);
                }
            }
            folder::Done::Free(bytes) => {
                self.measuring = self.measuring.saturating_sub(1);
                if let Some(bytes) = bytes {
                    self.tell(Event::Free(bytes), now);
                }
                if self.measuring == 0 {
                    for (ask, answer) in std::mem::take(&mut self.held) {
                        self.tell(Event::Answered(ask, answer), now);
                    }
                }
            }
            folder::Done::Read(number, contents) => {
                self.tell(Event::Read(number, contents), now);
            }
            folder::Done::Checked { name, is_gone } => {
                if is_gone {
                    self.tell(Event::FileGone(name), now);
                }
                for (page, file, caller) in self.calls.has_looked() {
                    self.page_needs(page, file, caller, now);
                }
            }
            folder::Done::Counted(round, bytes) => {
                self.counted.push((round, Part::Documents(bytes)));
            }
            folder::Done::Nothing => {}
        }
    }

    /// The second thread has done something.
    pub fn was_read(&mut self, done: reading::Done, now: Now) {
        self.reader.is_done();
        match done {
            reading::Done::Looked(number, seen) => {
                self.looking.remove(&number);
                self.tell(Event::Looked(number, seen), now);
            }
            reading::Done::Opened(text, Some(opened)) => {
                if let Some(open) = &mut self.open
                    && let Some(its) = open.text.as_mut().filter(|its| its.number == text)
                {
                    its.laid = Some(Arc::new(opened.laid));
                    opened.rows.iter().for_each(|rows| its.colors.want(rows));
                    its.rows = opened.rows;
                    its.plain = opened.plain;
                    open.has_news = true;
                }
            }
            reading::Done::Rows(text, Some(rows)) => {
                if let Some(open) = &mut self.open
                    && let Some(its) = open.text.as_mut().filter(|its| its.number == text)
                {
                    its.colors.want(&rows);
                    its.rows.push(rows);
                    open.has_news = true;
                }
            }
            reading::Done::Opened(text, None) | reading::Done::Rows(text, None) => {
                self.text_cannot_be_read(text, now);
            }
            reading::Done::Copied(page, path) => {
                let path = self.a_copy_was_made(path, now);
                if let Some(open) = self.open.as_mut().filter(|open| open.number == page) {
                    open.copy = path;
                    open.has_news = true;
                }
            }
            reading::Done::Written(page, which, path) => {
                let path = self.a_copy_was_made(path, now);
                match self.open.as_mut().filter(|open| open.number == page) {
                    Some(open) => {
                        open.copy = path;
                        open.has_news = true;
                    }
                    None => self.written.push((page, which, path)),
                }
            }
            reading::Done::RecordWritten(command, path) => {
                self.a_copy_was_made(path.clone(), now);
                self.shared_records.push((command, path));
            }
            reading::Done::Facts(sha256, facts) => {
                if let Some(its) = self.own.facts.get_mut(&sha256) {
                    *its = facts;
                    self.tells_of_own(now);
                }
            }
            reading::Done::Cleared(oldest) => self.the_oldest_copy_is(oldest, now),
            reading::Done::Counted(round, counted) => {
                if let Some((_, oldest)) = counted {
                    self.the_oldest_copy_is(oldest, now);
                }
                let bytes = counted.map(|(bytes, _)| bytes);
                self.counted.push((round, Part::Copies(bytes)));
            }
        }
    }

    /// The oldest copy that is left was made at this time of day.
    fn the_oldest_copy_is(&mut self, made: Option<Millis>, now: Now) {
        let lasting = self.age_time(now);
        let goes_in = |made: Millis| made.saturating_add(COPY_LIVES) - lasting;
        let goes_in = made.map(|made| goes_in(made).clamp(0, COPY_LIVES));
        self.copies_go_at = goes_in.map(|span| now.steady.saturating_add(span));
    }

    /// Says in [`take_counted`](Self::take_counted) how much room the documents and the copies take, and with `clears` deletes before what
    /// nobody looks at.
    pub fn counts(&mut self, round: Round, clears: bool, now: Now) {
        self.begins();
        if clears {
            self.tell(Event::Clear, now);
        }
        match self.rules {
            Some(_) => self.in_the_folder(folder::Job::Count(round)),
            None => self.counts.push(round),
        }
        self.reads(reading::Job::Count(round, clears, self.age_time(now)));
    }

    pub fn take_counted(&mut self) -> Vec<(Round, Part)> {
        std::mem::take(&mut self.counted)
    }

    fn a_copy_was_made(&mut self, path: Option<PathBuf>, now: Now) -> CopyIs {
        if path.is_some() {
            let goes_at = now.steady.saturating_add(COPY_LIVES);
            self.copies_go_at.get_or_insert(goes_at);
        }
        path.map_or(CopyIs::NotMade, CopyIs::There)
    }

    /// Writes a text of another page into a file for another app. What comes of it is in [`take_written`](Self::take_written).
    pub fn writes_a_text(&mut self, text: WriteText, now: Now) {
        self.reads(reading::Job::Write(text, self.age_time(now)));
    }

    /// Makes a file of the record. It's in [`take_shared_records`](Self::take_shared_records) when it's there.
    pub fn shares_the_record(&mut self, file: reading::RecordFile, now: Now) {
        self.reads(reading::Job::WriteTheRecord(file, self.age_time(now)));
    }

    pub fn take_shared_records(&mut self) -> Vec<(CommandId, Option<PathBuf>)> {
        std::mem::take(&mut self.shared_records)
    }

    pub fn take_written(&mut self) -> Vec<(PageNumber, IsOver, CopyIs)> {
        std::mem::take(&mut self.written)
    }

    fn measures(&mut self, now: Now) {
        self.measuring += 1;
        self.measured_at = now.steady;
        self.in_the_folder(folder::Job::Free);
    }

    /// Somebody couldn't read this file of the folder. The folder's own thread looks first whether that's so.
    pub fn cannot_be_read(&mut self, name: FileName) {
        // Before the rules are there, no page and no row names a file.
        if self.rules.is_some() && is_a_name(&name) {
            self.calls.looks_for_one();
            self.in_the_folder(folder::Job::Check(name));
        }
    }

    // The computers

    /// Whether this fetch was ordered here.
    pub fn has_asked(&self, look: LookNumber) -> bool {
        // One that was given up may cross the order on its way, and nobody else knows its number.
        (FIRST_FETCH..=self.last_fetch).contains(&look.0)
    }

    /// The answer to a fetch, or that there is none.
    pub fn looked(&mut self, look: LookNumber, answer: Option<Said>, now: Now) {
        let Some(Asked {
            ask,
            needs_the_room,
            ..
        }) = self.asked.remove(&look)
        else {
            return;
        };
        self.numbers.remove(&ask);
        let answer = answer.map(|answer| match answer {
            Said::Body(body) => Answer::Body(body),
            Said::Refused { code, .. } => Answer::Refused(code),
        });
        if needs_the_room && self.measuring > 0 {
            self.held.push((ask, answer));
        } else {
            self.tell(Event::Answered(ask, answer), now);
        }
    }

    /// The same for a change. The rules hear only what a computer has said. Where nobody knows whether it ran, asking again is
    /// harmless: the computer finds the same files and gives the same sealed page.
    pub fn change_ended(&mut self, change: ChangeNumber, end: ChangeEnd, now: Now) {
        let answer = match end {
            ChangeEnd::Ran(answer) => Some(answer),
            // It has answered, by its list of operations, and would say the same each time.
            ChangeEnd::DidNotRun(NotRun::NotOffered) => Some(Said::Refused {
                code: NOT_OFFERED.to_owned(),
                message: None,
                detail: None,
            }),
            // It would be as long each time.
            ChangeEnd::Unknown(UnknownCause::AnswerLeftOut) => Some(Said::Refused {
                code: ANSWER_TOO_LARGE.to_owned(),
                message: None,
                detail: None,
            }),
            ChangeEnd::DidNotRun(_) | ChangeEnd::Unknown(_) => None,
        };
        self.looked(LookNumber(change.0), answer, now);
    }

    /// The paired computers and their sessions, as they are now.
    pub fn sees(&mut self, computers: Vec<SeenComputer>, now: Now) {
        let before = std::mem::replace(&mut self.computers, computers);
        for gone in &before {
            // Paired anew it has another number.
            if !self.computers.iter().any(|its| its.id == gone.id) {
                self.tell(Event::Unpaired(gone.key.clone()), now);
            }
        }
        for its in self.computers.clone() {
            let known = before.iter().find(|known| known.id == its.id);
            if known.and_then(|known| known.session) != its.session {
                self.gives_up_the_calls_to(&its.key);
                let event = match its.session {
                    Some(_) => Event::Answers(its.key),
                    None => Event::Silent(its.key),
                };
                self.tell(event, now);
            }
        }
    }

    /// The session with this computer is over, or there's another one. The rules count everything that was asked in the old one as
    /// ended and don't say so, because nobody can answer it any more. Without this, a call that the driver still has open
    /// couldn't be given up when its page closes.
    fn gives_up_the_calls_to(&mut self, computer: &ComputerKey) {
        let its = self
            .asked
            .extract_if(.., |_, asked| asked.computer == *computer);
        for (look, asked) in its.collect::<Vec<_>>() {
            self.numbers.remove(&asked.ask);
            self.gives_up(look, &asked);
        }
    }

    /// Nobody needs this answer any more. A change goes on all the same, because the next one behind it can only go when it has ended.
    /// Its number means nothing here from now on, so its answer is dropped when it comes.
    fn gives_up(&mut self, look: LookNumber, asked: &Asked) {
        if !asked.is_a_change {
            self.list.push(ForDriver::ForgetLook(look));
        }
    }

    /// Whether these are the computers and sessions that the rules know.
    pub fn knows(&self, computers: &[SeenComputer]) -> bool {
        let same = |(one, other): (&SeenComputer, &SeenComputer)| {
            one.id == other.id && one.session == other.session
        };
        self.computers.len() == computers.len() && self.computers.iter().zip(computers).all(same)
    }

    /// The bell's list may be another one. `waits` says whether a question is in it.
    pub fn compares_the_questions(&mut self, waits: impl Fn(&str) -> bool, now: Now) {
        let links = self.near.values().flatten();
        let links = links.flat_map(|row| row.links.iter());
        let named: BTreeSet<&Arc<str>> = links
            .filter_map(|link| match &link.target {
                Target::Question(id) => Some(id),
                _ => None,
            })
            .collect();
        let waiting = named.into_iter().filter(|id| waits(id));
        let waiting: Vec<_> = waiting.cloned().collect();
        if waiting != self.questions {
            self.questions.clone_from(&waiting);
            self.tell(Event::Questions(waiting), now);
        }
    }

    // The photos of the person

    /// The photos of messages that are on their way, by their checksums. It's always the whole list.
    pub fn own_photos_are(&mut self, there: BTreeMap<Arc<str>, PathBuf>, now: Now) {
        if there == self.own.there {
            return;
        }
        let is_new = |sha256: &Arc<str>, path: &PathBuf| self.own.there.get(sha256) != Some(path);
        let new = there.iter().filter(|(sha256, path)| is_new(sha256, path));
        let new: Vec<_> = new
            .map(|(one, other)| (one.clone(), other.clone()))
            .collect();
        self.own
            .facts
            .retain(|sha256, _| there.contains_key(sha256));
        self.own.there = there;
        for (sha256, path) in new {
            if !self.own.facts.contains_key(&sha256) {
                self.own.facts.insert(sha256.clone(), None);
                self.reads(reading::Job::Facts(sha256, path));
            }
        }
        self.tells_of_own(now);
    }

    fn tells_of_own(&mut self, now: Now) {
        let own = self.own.there.iter().filter_map(|(sha256, path)| {
            Some(Own {
                sha256: sha256.clone(),
                path: path.to_str()?.into(),
                facts: (*self.own.facts.get(sha256)?)?,
            })
        });
        let own: Vec<_> = own.collect();
        if own != self.own.told {
            self.own.told.clone_from(&own);
            self.tell(Event::Own(own), now);
        }
    }

    // The rows of a chat

    /// These rows of a chat are on the screen or up to a screen away, the nearest first. It's always the whole list, and the
    /// same one once more costs nothing. Gives back how the links and pictures of each stand. When something of that changes,
    /// it's in [`take_rows`](Self::take_rows).
    ///
    /// `waits` says whether a question is in the bell's list.
    pub fn near(
        &mut self,
        chat: Chat,
        rows: Vec<Row>,
        waits: impl Fn(&str) -> bool,
        now: Now,
    ) -> Vec<RowShows> {
        if self.near.get(&chat) != Some(&rows) {
            self.near.insert(chat.clone(), rows.clone());
            self.compares_the_questions(waits, now);
            self.tell(Event::Rows(chat.clone(), rows), now);
        }
        // All of it is in the answer.
        self.news.remove(&chat);
        let rows = self.near.get(&chat).into_iter().flatten();
        rows.map(|row| self.row(&chat, row)).collect()
    }

    /// The chat is closed. A page that lies over it for a moment is no reason to say so, because everything would be asked for
    /// again when the person comes back.
    pub fn chat_is_left(&mut self, chat: &Chat, now: Now) {
        if self.near.remove(chat).is_some() {
            self.news.remove(chat);
            self.tell(Event::Left(chat.clone()), now);
        }
    }

    /// The rows near the screen that look different since they were last given out.
    pub fn take_rows(&mut self) -> Vec<RowsNews> {
        let news = std::mem::take(&mut self.news).into_iter();
        let news = news.filter_map(|(chat, ids)| {
            let rows = self.near.get(&chat)?.iter();
            let rows = rows.filter(|row| ids.contains(&row.id));
            Some(RowsNews {
                rows: rows.map(|row| self.row(&chat, row)).collect(),
                chat,
            })
        });
        news.filter(|news| !news.rows.is_empty()).collect()
    }

    /// The same for one chat.
    pub fn take_rows_of(&mut self, chat: &Chat) -> Vec<RowShows> {
        let Some(ids) = self.news.remove(chat) else {
            return Vec::new();
        };
        let rows = self.near.get(chat).into_iter().flatten();
        let rows = rows.filter(|row| ids.contains(&row.id));
        rows.map(|row| self.row(chat, row)).collect()
    }

    fn row(&self, chat: &Chat, row: &Row) -> RowShows {
        let rules = self.rules();
        let pictures = row.pictures.iter().map(|picture| PictureShows {
            small: rules.small(chat, &row.id, picture),
            opens: opening_of(chat, picture),
        });
        RowShows {
            id: Arc::clone(&row.id),
            links: rules.shown(chat, &row.links),
            pictures: pictures.collect(),
        }
    }

    // The page

    /// The person opens a document. The page that was open is closed.
    pub fn opens(
        &mut self,
        number: PageNumber,
        opening: Opening,
        words: Option<Arc<str>>,
        in_call: Option<InCall>,
        now: Now,
    ) {
        self.closes(now);
        self.open = Some(OpenPage {
            number,
            page: None,
            source: Some(opening.source.clone()),
            whole: None,
            in_call,
            copied: None,
            text: None,
            copy: CopyIs::None,
            video: None,
            has_news: false,
            is_new: true,
            is_over: IsOver::default(),
        });
        if matches!(
            opening.source,
            Source::Artifact { .. } | Source::Attachment { .. }
        ) {
            // It can be a video, and whether there is room for it has to be known before its size comes.
            self.measures(now);
        }
        let view = ViewId(number);
        let event = match words {
            Some(words) => Event::OpenLink(view, opening, words),
            None => Event::Open(view, opening),
        };
        self.tell(event, now);
    }

    /// The same for "Show all". The rules hear nothing of it, because there's nothing to load and nothing to keep.
    pub fn opens_whole(&mut self, number: PageNumber, whole: Whole, now: Now) {
        self.closes(now);
        let page = Page {
            name: whole.name.clone(),
            computer: whole.computer.clone(),
            size: None,
            loaded: 0,
            small: None,
            state: State::Ready {
                file: Stored::Memory,
                kind: whole.kind,
                line: None,
                growing: false,
            },
            newer: false,
            source_is_gone: false,
            web: None,
        };
        self.open = Some(OpenPage {
            number,
            page: Some(page),
            source: None,
            whole: Some(whole),
            in_call: None,
            copied: None,
            text: None,
            copy: CopyIs::None,
            video: None,
            has_news: true,
            is_new: true,
            is_over: IsOver::default(),
        });
        self.text_follows();
    }

    pub fn closes(&mut self, now: Now) {
        let is_known = self.source().is_some();
        if let Some(number) = self.is_left()
            && is_known
        {
            self.tell(Event::Close(ViewId(number)), now);
        }
    }

    fn is_left(&mut self) -> Option<PageNumber> {
        let open = self.open.take()?;
        open.ends();
        self.videos.is(None);
        // The rules end each of them, too, but only when they are there.
        self.calls.end_all_of(open.number);
        Some(open.number)
    }

    pub fn source(&self) -> Option<&Source> {
        self.open.as_ref()?.source.as_ref()
    }

    /// Where a file of a page lies.
    fn path_of(&self, file: &Stored) -> PathBuf {
        match file {
            Stored::Folder(name) => self.documents.join(&**name),
            Stored::Own(path) => PathBuf::from(&**path),
            // Whoever reads it goes to the memory, see `place_of`.
            Stored::Memory => PathBuf::new(),
        }
    }

    /// Where the lines of a text are read.
    fn place_of(&self, text: &OpenText) -> Place {
        match &text.plain {
            Some(plain) => Place::Memory(Arc::clone(plain)),
            None => Place::File(self.path_of(&text.file)),
        }
    }

    /// The person has done something on the page. An input for another opening than the present one does nothing.
    pub fn on_page(&mut self, page: PageNumber, input: OnDocument, now: Now) {
        let Some(open) = self.open.as_mut().filter(|open| open.number == page) else {
            return;
        };
        let view = ViewId(page);
        if open.whole.is_some() {
            match input {
                OnDocument::Copy => return self.shares_the_whole(),
                OnDocument::CopyText => return open.copies_the_text(),
                OnDocument::Rows { .. }
                | OnDocument::MoreAbove { .. }
                | OnDocument::MoreBelow { .. } => {}
                // The others are about a document of a computer.
                _ => return,
            }
        }
        match input {
            OnDocument::Rows { text, from } => self.gives_rows(text, from),
            OnDocument::MoreAbove { number } => {
                open.shows_more(number, phone_documents::Lines::show_above)
            }
            OnDocument::MoreBelow { number } => {
                open.shows_more(number, phone_documents::Lines::show_below)
            }
            OnDocument::LoadAll => self.tell(Event::Load(view), now),
            OnDocument::TryAgain => self.tell(Event::Again(view), now),
            OnDocument::ShowNewer => self.tell(Event::ShowNewer(view), now),
            OnDocument::ShowWeb => self.tell(Event::Page(view), now),
            OnDocument::RunFully => self.tell(Event::RunFully(view), now),
            OnDocument::Copy => self.copies(view, now),
            OnDocument::CopyText => {}
        }
    }

    /// "Share" for what "Show all" has opened: its text goes into a file for the other app.
    fn shares_the_whole(&mut self) {
        let Some(open) = &mut self.open else { return };
        let Some(whole) = &open.whole else { return };
        let plain = open.text.as_ref().and_then(|text| text.plain.as_ref());
        let Some(plain) = plain.filter(|_| open.copy != CopyIs::Coming) else {
            return;
        };
        let text = WriteText {
            page: open.number,
            name: whole.file,
            text: String::from(&**plain),
            is_over: open.is_over.clone(),
        };
        open.copy = CopyIs::Coming;
        open.has_news = true;
        let now = self.clock.now().lasting;
        self.reads(reading::Job::Write(text, now));
    }

    fn copies(&mut self, view: ViewId, now: Now) {
        let lasting = self.age_time(now);
        let Some(HandOver { file, name, .. }) = self.rules().hand_over(view) else {
            return;
        };
        let from = self.path_of(&file);
        let Some(open) = self
            .open
            .as_mut()
            .filter(|open| open.copy != CopyIs::Coming)
        else {
            return;
        };
        open.copy = CopyIs::Coming;
        open.has_news = true;
        let copy = reading::Copy {
            page: open.number,
            from,
            name,
            now: lasting,
            is_over: open.is_over.clone(),
        };
        self.reads(reading::Job::Copy(copy));
    }

    fn gives_rows(&mut self, number: TextNumber, from: RowsFrom) {
        let text = self.open.as_ref().and_then(|open| open.text.as_ref());
        let Some(text) = text.filter(|text| text.number == number) else {
            return;
        };
        if let Some(laid) = text.laid.clone() {
            let place = self.place_of(text);
            self.reads(reading::Job::Rows {
                text: number,
                place,
                laid,
                from,
            });
        }
    }

    fn text_cannot_be_read(&mut self, number: TextNumber, now: Now) {
        let text = self.open.as_ref().and_then(|open| open.text.as_ref());
        // Of an older text it's no news that it's gone.
        let file = text.filter(|text| text.number == number);
        match file.map(|text| text.file.clone()) {
            // The rules load it once more, and give up when that doesn't help.
            Some(Stored::Folder(name)) => self.tell(Event::FileGone(name), now),
            Some(Stored::Memory) => {
                if let Some(open) = &mut self.open
                    && let Some(page) = &mut open.page
                {
                    page.state = State::failed(Trouble::Gone);
                    open.has_news = true;
                }
            }
            Some(Stored::Own(_)) | None => {}
        }
    }

    /// Whoever draws the page of the web waits for this file.
    pub fn page_needs(&mut self, page: PageNumber, file: u64, caller: Caller, now: Now) {
        // Nobody else can answer it, and a caller that is dropped has its end.
        if self.open.as_ref().is_some_and(|open| open.number == page)
            && self.rules.is_some()
            && self.calls.takes(page, file, caller)
        {
            self.tell(Event::NeedsFile(ViewId(page), file), now);
        }
    }

    /// The needs of the player.
    pub fn video_needs(&mut self, page: PageNumber, at: u64, length: u64, now: Now) {
        if self.open.as_ref().is_some_and(|open| open.number == page) {
            self.tell(Event::Needs(ViewId(page), at, length), now);
        }
    }

    fn plays(&self) -> bool {
        let page = self.open.as_ref().and_then(|open| open.page.as_ref());
        page.is_some_and(|page| matches!(page.state, State::Playing { .. }))
    }

    /// The rules say what the page shows now.
    fn page_is(&mut self, view: ViewId, page: Page) {
        if let Some(open) = &mut self.open
            && open.number == view.0
        {
            let is_shown = (open.page.as_ref()).is_some_and(|shown| looks_the_same(shown, &page));
            open.page = Some(page);
            open.has_news |= !is_shown;
            self.text_follows();
            self.video_follows();
        }
    }

    /// Reads the text of the document that is shown now, if it's another one than before.
    fn text_follows(&mut self) {
        let Some(open) = &mut self.open else { return };
        let wanted = open.page.as_ref().and_then(|page| match &page.state {
            State::Ready {
                file,
                kind: kind @ (Kind::Text | Kind::Change | Kind::Markdown),
                line,
                ..
            } => Some((file.clone(), *kind == Kind::Markdown, *line)),
            _ => None,
        });
        let known = open.text.as_ref();
        let known = known.map(|its| (its.file.clone(), its.is_markdown, its.line));
        if known == wanted {
            return;
        }
        if let Some(text) = open.text.take() {
            set(&text.is_over);
        }
        let (Some((file, is_markdown, line)), Some(page)) = (wanted, &open.page) else {
            return;
        };
        // In a change most lines aren't lines of a program, and its own signs have their colors from the screen.
        let is_change = matches!(
            &page.state,
            State::Ready {
                kind: Kind::Change,
                ..
            }
        );
        let at = match &open.in_call {
            Some(call) => Begins {
                line: call.spot.as_ref().map(|spot| spot.line),
                is_of_a_call: true,
                found: (call.spot.as_ref()).and_then(|spot| Some(spot.found.as_deref()?.into())),
            },
            None => Begins {
                line,
                ..Begins::default()
            },
        };
        let language = language_of(open.source.as_ref(), open.whole.as_ref(), page);
        let language = language.filter(|_| !is_change);
        self.last_text += 1;
        let text = OpenText {
            number: self.last_text,
            file: file.clone(),
            is_markdown,
            line,
            laid: None,
            rows: Vec::new(),
            plain: None,
            colors: Colors {
                language,
                ..Colors::default()
            },
            is_over: IsOver::default(),
        };
        let is_over = text.is_over.clone();
        open.text = Some(text);
        if let Some(whole) = &open.whole {
            let copy = Arc::clone(&whole.copy);
            return self.reads(reading::Job::OpenCopy(self.last_text, copy));
        }
        let path = self.path_of(&file);
        self.reads(reading::Job::Open {
            text: self.last_text,
            path,
            is_markdown,
            at,
            is_over,
        });
    }

    /// Tells the player what is there now.
    fn video_follows(&mut self) {
        let Some(open) = &mut self.open else { return };
        let Some(page) = &open.page else { return };
        let (file, there) = match &page.state {
            State::Playing { file, there, .. } => (file, Some(there.clone())),
            State::Ready {
                file,
                kind: Kind::Video,
                ..
            } => (file, None),
            State::Loading | State::Large { .. } => {
                if let Some((video, file)) = &mut open.video {
                    *file = None;
                    video.stands(None);
                }
                return;
            }
            // It doesn't go on. After a "Try again" it's another video.
            _ => {
                if let Some((video, _)) = open.video.take() {
                    video.is_over();
                    self.videos.is(None);
                }
                return;
            }
        };
        let is_whole = there.is_none();
        let size = page.size.unwrap_or_default();
        let before = open.video.as_ref().and_then(|(_, file)| file.as_ref());
        // Between two different files the page has always been loading.
        let is_the_same = before.is_some_and(|before| before == file || is_whole);
        let stands = Stands {
            size,
            there: there.unwrap_or_else(|| iter::once(0..size).collect()),
            path: match file {
                Stored::Folder(name) => self.documents.join(&**name),
                Stored::Own(path) => PathBuf::from(&**path),
                Stored::Memory => return,
            },
            name: match file {
                Stored::Folder(name) => Some(name.clone()),
                Stored::Own(_) | Stored::Memory => None,
            },
            is_the_same,
        };
        let (video, known) = open.video.get_or_insert_with(|| {
            let video = Video::new(open.number, self.clock.clone(), self.inbox.clone());
            self.videos.is(Some((open.number, video.clone())));
            (video, None)
        });
        *known = Some(file.clone());
        video.stands(Some(stands));
    }

    /// The version of the document whose text the screen shows. `None` while there's none, or when it's one on which nobody can
    /// write: it was still growing when it was loaded.
    pub fn shown_version(&self) -> Option<ShownVersion> {
        let open = self.open.as_ref()?;
        let State::Ready { growing: false, .. } = open.page.as_ref()?.state else {
            return None;
        };
        let text = open.text.as_ref()?;
        match (&text.file, &text.laid) {
            (Stored::Folder(file), Some(laid)) => Some(ShownVersion {
                file: file.clone(),
                is_markdown: laid.is_markdown(),
            }),
            _ => None,
        }
    }

    /// The open document can be handed out as shown, not merely downloaded or identified.
    pub fn ready_for_a_read(&self) -> Option<PageNumber> {
        let open = self.open.as_ref()?;
        let State::Ready {
            kind,
            growing: false,
            ..
        } = open.page.as_ref()?.state
        else {
            return None;
        };
        match kind {
            Kind::Markdown | Kind::Text | Kind::Change => self.shown_version()?,
            Kind::Picture { .. } | Kind::Pdf | Kind::Video => return Some(open.number),
            Kind::Other(_) | Kind::AppPackage => return None,
        };
        Some(open.number)
    }

    pub fn shows_again(&mut self) {
        if let Some(open) = &mut self.open {
            open.has_news = true;
        }
    }

    pub fn has_news(&self) -> bool {
        (self.open.as_ref()).is_some_and(|open| open.has_news && open.page.is_some())
    }

    pub fn take_news(&mut self) -> Option<DocumentNews> {
        let view = ViewId(self.open.as_ref()?.number);
        let offers = self.rules().hand_over(view).map(|its| Offers {
            name: its.name,
            mime: its.mime,
            may_be_opened: its.may_be_opened,
        });
        let open = self.open.as_mut()?;
        let page = open.page.clone()?;
        let offers = offers.or(open.whole.as_ref().map(|whole| Offers {
            name: whole.file.to_owned(),
            mime: "text/plain",
            may_be_opened: false,
        }));
        open.has_news = false;
        let text = open.text.as_mut().map(|text| DocumentText {
            number: text.number,
            is: (text.laid.as_ref()).map_or(TextStands::Coming, |laid| laid.stands()),
            rows: std::mem::take(&mut text.rows),
            colors: std::mem::take(&mut text.colors.news),
        });
        Some(DocumentNews {
            number: open.number,
            is_whole: std::mem::take(&mut open.is_new),
            page,
            folder: open.in_call.as_ref().map(|call| call.folder.clone()),
            offers,
            copy: open.copy.clone(),
            text,
            copied: open.copied.take(),
        })
    }

    /// The screen has lost the page, with all rows of its text.
    pub fn starts_over(&mut self) {
        if let Some(open) = &mut self.open {
            open.has_news = true;
            open.is_new = true;
            if let Some(text) = open.text.take() {
                set(&text.is_over);
            }
            self.text_follows();
        }
    }

    // The colors

    /// The next rows whose colors somebody has to work out: those that the screen has got last.
    pub fn next_to_color(&mut self) -> Option<coloring::Job> {
        let open = self.open.as_ref()?;
        let place = self.place_of(open.text.as_ref()?);
        let text = self.open.as_mut()?.text.as_mut()?;
        let laid = text.laid.as_ref()?;
        let rows = text.colors.wanted.pop()?;
        let is_over = text.is_over.clone();
        if !matches!(**laid, super::text::Laid::Lines(_)) {
            return Some(coloring::Job::Blocks {
                text: text.number,
                laid: Arc::clone(laid),
                blocks: rows,
                is_over,
            });
        }
        let Some(language) = text.colors.language else {
            text.colors.wanted.clear();
            return None;
        };
        let reading = text.colors.reading.take();
        Some(coloring::Job::Lines {
            text: text.number,
            reading: reading.unwrap_or_else(|| Box::new(Reading::new(place, language))),
            lines: rows,
            is_over,
        })
    }

    pub fn has_colored(&mut self, done: coloring::Done) {
        let (coloring::Done::Lines { text, .. } | coloring::Done::Blocks(text, _)) = &done else {
            return;
        };
        let Some(open) = &mut self.open else { return };
        let Some(its) = open.text.as_mut().filter(|its| its.number == *text) else {
            return;
        };
        let colors = match done {
            coloring::Done::Blocks(_, colors) => colors,
            coloring::Done::Lines {
                reading,
                lines,
                colors,
                ..
            } => {
                if reading.is_none() {
                    its.colors.language = None;
                }
                its.colors.reading = reading;
                match colors {
                    Some(colors) => colors,
                    None => {
                        // Other rows may have come meanwhile, and those are where the person is now.
                        its.colors.wanted.insert(0, lines);
                        return;
                    }
                }
            }
            coloring::Done::Piece(..) => return,
        };
        open.has_news |= !colors.is_empty();
        its.colors.news.extend(colors);
    }

    // What follows

    /// What the driver has to do since the last call.
    pub fn take(&mut self) -> Vec<ForDriver> {
        std::mem::take(&mut self.list)
    }

    /// Lets the threads go that have nothing left to do. To be said at the end of each turn.
    pub fn rest(&mut self) {
        self.folder.rest();
        self.reader.rest();
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let rules = self.rules.as_ref().and_then(Documents::wake_at);
        rules.into_iter().chain(self.copies_go_at).min()
    }

    pub fn tick(&mut self, now: Now) {
        let has_come = |at: &mut Millis| *at <= now.steady;
        if self.copies_go_at.take_if(has_come).is_some() {
            self.reads(reading::Job::ClearCopies(self.age_time(now)));
        }
        let mut wakes = self.rules.as_ref().and_then(Documents::wake_at);
        if wakes.take_if(has_come).is_some() {
            self.tell(Event::Tick, now);
        }
    }

    // What tests look at

    fn age_time(&self, now: Now) -> Millis {
        now.steady.saturating_add(self.lasting_offset)
    }

    pub fn work(&self) -> DocumentWork {
        DocumentWork {
            open_calls: self.asked.len(),
            waiting: self.calls.count(),
            ..self.work
        }
    }
}

impl Colors {
    /// These rows go to the screen.
    fn want(&mut self, rows: &TextRows) {
        let (first, count) = match rows {
            TextRows::Lines(window) => {
                let first = window.lines.first().map_or(1, |line| line.number);
                (first, window.lines.len())
            }
            TextRows::Blocks { first, blocks } => {
                let has_code = blocks.iter().any(|block| !block.codes().is_empty());
                (*first, if has_code { blocks.len() } else { 0 })
            }
            TextRows::Table { .. } => return,
        };
        if count > 0 {
            self.wanted.push(first..first + count as u64);
        }
    }
}

impl OpenPage {
    fn copies_the_text(&mut self) {
        /// The clipboard of Android takes no more, and neither do other pages with a text.
        const COPIED: usize = 256 * 1024;
        let plain = self.text.as_ref().and_then(|text| text.plain.as_ref());
        if let Some(plain) = plain {
            self.copied = Some(match plain.len() {
                bytes if bytes > COPIED => Copied::TooLarge(bytes as u64),
                _ => Copied::Text {
                    text: String::from(&**plain),
                    missing: 0,
                },
            });
            self.has_news = true;
        }
    }

    fn shows_more(&mut self, number: TextNumber, more: fn(&mut phone_documents::Lines)) {
        let text = self.text.as_mut().filter(|text| text.number == number);
        if let Some(laid) = text.and_then(|text| text.laid.as_mut())
            && let super::text::Laid::Lines(lines) = Arc::make_mut(laid)
        {
            more(lines);
            self.has_news = true;
        }
    }
}

/// Whether nothing has changed but which files of a page of the web are on the phone. The screen has no use for that: whoever asks for
/// one that is there has it at once. And the whole list would cross to the screen with each file that arrives.
fn looks_the_same(shown: &Page, page: &Page) -> bool {
    let without_files = |page: &Page| {
        let mut page = page.clone();
        let web = page.web.as_mut().map(|web| &mut web.state);
        if let Some(WebState::There(web)) = web {
            // No two lists have the same number for the page's own file, so that one stands for the whole list.
            web.files = PageFiles::new([]);
        }
        page
    };
    without_files(shown) == without_files(page)
}

/// What a tap on a picture of a chat opens.
fn opening_of(chat: &Chat, picture: &Picture) -> Opening {
    let source = match &picture.key {
        PictureKey::Checksum(sha256) => Source::Media {
            chat: chat.clone(),
            sha256: Arc::clone(sha256),
        },
        PictureKey::Sent { artifact, .. } => Source::Artifact {
            computer: chat.computer.clone(),
            id: Arc::clone(artifact),
        },
    };
    Opening {
        source,
        name: None,
        mime: None,
        line: None,
        within: Within::Chat(chat.clone()),
        artifact_is_page: None,
    }
}

/// The computer that a document is asked for at first.
pub(crate) fn computer_of(source: &Source) -> &ComputerKey {
    match source {
        Source::File { computer, .. }
        | Source::Artifact { computer, .. }
        | Source::Attachment { computer, .. } => computer,
        Source::Media { chat, .. } => &chat.computer,
    }
}
