//! The notes on documents: whatever a person has written on one, from the first letter until the kept review shows it.
//!
//! `phone_notes` decides everything about them. It has one machine for each document, which is called a *paper* here. This
//! module carries between a paper and the rest of the core:
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the start | a paper | each one with something on its way begins at once, without a page | [`start_notes`](Doing::start_notes) |
//! | an input on the page | its paper | a selection becomes bytes of the source first | [`page`] |
//! | a paper's `Write` | the storage | in the order given | [`paper_does`](Doing::paper_does) |
//! | a paper's `Call` that changes something | `phone_changes`, as a ticket | each document has an order of its own, so its sets go one after the other and hold up nothing else | [`queues`](Doing::queues) |
//! | any other `Call` | driver, as a look | | [`paper_does`](Doing::paper_does) |
//! | a paper's `AskPlace` | the lists | the answer is one that was asked for after the question | [`notes_were_seen`](Doing::notes_were_seen) |
//! | the lists, the sessions | every paper | where its Fonso runs, and whether that computer is there | [`tells_where`](Doing::tells_where) |
//! | a review without a document | the kept reviews, then the computers | | [`finding`] |
//! | a question with a review | its paper | what goes along with the answer, and whether it was taken | [`with_questions`] |
//! | an earlier version | driver, then the thread that reads documents | | [`version`] |
//!
//! A paper goes when nobody looks at it, everything is stored and nothing is on its way.

mod finding;
mod page;
mod version;
mod with_questions;

use std::collections::BTreeMap;

use phone_changes::{Answer, Order, Ticket};
use phone_notes::{
    Action, Call as NotesCall, CallEnd, CallId, Change, Count, Document, Event, Notes as Machine,
    Opening, Output, PlaceId, Record, Refusal, RunsOn, Standing, Write, WriteId,
};
use phone_question::NotesWaiting;
use phone_store::{Error, KeptNotes};
use phone_views::{ComputerKey, FonsoId, Millis, Now, QuestionId};

use super::{Do, Doing};
use crate::calls::Call;
use crate::driver::{ChangeEnd, NotRun};
use crate::storing::{Job, KeptOf, NotesFound};
use finding::Finding;
use page::OpenPage;
use with_questions::{OfQuestion, Unsure, Verdict};

/// So long the client library tries to bring a set to its computer. Then it says how far it got, and `phone_notes` decides
/// whether the set goes once more.
const SET: Millis = 30_000;
/// A reading of a review gets so long. A large one takes a while over a slow network.
const READING: Millis = 20_000;
/// So long the computers may take to say where a Fonso runs.
const PLACES: Millis = 10_000;
/// What couldn't be read from the storage is tried again after this time,
const READ_AGAIN: Millis = 1_000;
/// at most so often. After that nothing can be written on the document, but nothing is written over what is there either.
const TRIES: u32 = 3;

#[derive(Default)]
pub(super) struct Notes {
    papers: BTreeMap<Document, Paper>,
    /// The documents of which the storage has something unsent, or will have in a moment.
    unsent: BTreeMap<Document, Unsent>,
    questions: BTreeMap<QuestionId, OfQuestion>,
    /// What the page of each question has heard of the notes that wait on its documents.
    told_of_waiting: BTreeMap<QuestionId, NotesWaiting>,
    verdicts: Vec<Verdict>,
    finding: Vec<Finding>,
    page: Option<OpenPage>,
    /// What waits for its turn, or is out.
    requests: BTreeMap<Ticket, (Document, NotesCall)>,
    asks: Vec<AskedPlace>,
}

/// What the storage has of a document that isn't sent.
struct Unsent {
    /// So much isn't sent. As long as the document has a [`Paper`], its machine is asked in the place of this number, because it also
    /// knows what isn't stored yet.
    count: Count,
    /// Some of it is on its way, and not only written.
    is_on_its_way: bool,
    /// The computer with which it goes.
    computer: ComputerKey,
    fonso: Option<FonsoId>,
}

struct Paper {
    /// `None` until the storage has said what it keeps of the document.
    machine: Option<Machine>,
    /// What has happened before that.
    early: Vec<Event>,
    /// How often the storage couldn't say it, and when it's asked again.
    tries: u32,
    again_at: Option<Millis>,
    fonso: Option<FonsoId>,
    /// The computer that runs the Fonso, or the last one that is known to have run it.
    computer: Option<ComputerKey>,
    is_moving: bool,
    /// The computer under which the storage has the words. They go with it.
    kept_for: Option<ComputerKey>,
    /// One of these two isn't paired any more, and nobody has said yet whether the Fonso is on another one.
    is_homeless: bool,
    told: Option<(ComputerKey, Standing)>,
    /// Somebody looks at it: its page, or the page of a question.
    is_open: bool,
    /// Notes that went with an answer of which nobody knows whether it was recorded.
    unsure: Option<Unsure>,
}

/// A paper waits to hear which computer runs its Fonso.
struct AskedPlace {
    document: Document,
    number: PlaceId,
    since: Millis,
    until: Millis,
}

impl Notes {
    pub fn wake_at(&self) -> Option<Millis> {
        let papers = self.papers.values().flat_map(|paper| {
            let machine = paper.machine.as_ref().and_then(Machine::wake_at);
            let unsure = paper.unsure.as_ref().and_then(Unsure::wake_at);
            [machine, paper.again_at, unsure].into_iter().flatten()
        });
        let finding = self.finding.iter().filter_map(Finding::wake_at);
        (papers.chain(self.asks.iter().map(|ask| ask.until)))
            .chain(finding)
            .min()
    }

    /// The document of a review is looked for, and nobody knows whose it is.
    pub fn looks_for_a_document(&self) -> bool {
        !self.finding.is_empty()
    }

    /// Whose places have to be known.
    pub fn wanted(&self) -> Vec<(Document, Option<FonsoId>)> {
        let papers = self.papers.iter();
        papers
            .map(|(document, paper)| (document.clone(), paper.whose()))
            .collect()
    }

    /// Whether the phone has anything at all that isn't sent.
    fn has_unsent(&self) -> bool {
        let is_written =
            |paper: &Paper| (paper.machine.as_ref()).is_some_and(|machine| machine.has_unsent());
        !self.unsent.is_empty() || self.papers.values().any(is_written)
    }

    /// The computers to which something could go at any moment.
    pub fn computers_to_send(&self) -> impl Iterator<Item = &ComputerKey> {
        let has_sets = |paper: &&Paper| {
            let machine = paper.machine.as_ref();
            machine.is_some_and(|its| {
                // What went with an answer is none of them: nothing repeats it.
                let is_unsure = its.unsure().is_some();
                !its.page().bar.on_their_way.is_empty() && !is_unsure
            })
        };
        let papers = self.papers.values().filter(has_sets);
        let papers = papers.filter_map(|paper| paper.computer.as_ref());
        // Until the storage has said what it keeps of a document, what was known at the start counts.
        let is_unread = |document: &Document| {
            let paper = self.papers.get(document);
            paper.is_some_and(|paper| paper.machine.is_none())
        };
        let unread = self.unsent.iter();
        let unread = unread.filter(move |(document, its)| its.is_on_its_way && is_unread(document));
        papers.chain(unread.map(|(_, its)| &its.computer))
    }
}

impl Paper {
    fn new(fonso: Option<FonsoId>) -> Self {
        Self {
            machine: None,
            early: Vec::new(),
            tries: 0,
            again_at: None,
            fonso,
            computer: None,
            is_moving: false,
            kept_for: None,
            is_homeless: false,
            told: None,
            is_open: false,
            unsure: None,
        }
    }

    /// The Fonso that gets the notes. The review knows it best.
    fn whose(&self) -> Option<FonsoId> {
        let machine = self.machine.as_ref();
        let said = machine.and_then(Machine::fonso);
        said.or_else(|| self.fonso.clone())
    }
}

impl Doing {
    // The beginning and the end of a paper

    /// What was on its way at the end of the last core goes on, although nobody opens its document.
    pub(super) fn start_notes(&mut self, kept: Vec<KeptNotes>) {
        for notes in kept {
            let Some(document) = Document::from_key(&notes.document) else {
                // Another version of the app has written it, and that one will find it again.
                continue;
            };
            let unsent = Record::new(notes.record).unsent();
            let is_on_its_way = unsent.is_some_and(|unsent| !unsent.on_their_way.is_empty());
            let waits = Unsent {
                count: unsent.map(|unsent| unsent.all()).unwrap_or_default(),
                is_on_its_way,
                computer: notes.computer,
                fonso: notes.fonso.clone(),
            };
            self.notes.unsent.insert(document.clone(), waits);
            if is_on_its_way {
                self.begins_paper(&document, notes.fonso);
            }
        }
    }

    fn begins_paper(&mut self, document: &Document, fonso: Option<FonsoId>) {
        if self.notes.papers.contains_key(document) {
            return;
        }
        let fonso = match document {
            Document::File { fonso, .. } => Some(fonso.clone()),
            Document::Attachment { .. } => fonso,
        };
        let paper = Paper::new(fonso);
        self.notes.papers.insert(document.clone(), paper);
        self.act(Do::Job(Job::ReadNotes(document.clone())));
    }

    /// The storage has said what it keeps of a document.
    pub fn notes_were_read(
        &mut self,
        document: &Document,
        found: Result<NotesFound, Error>,
        now: Now,
    ) {
        let Some(paper) = self.notes.papers.get_mut(document) else {
            return;
        };
        if paper.machine.is_some() {
            return;
        }
        let found = match found {
            Ok(found) => {
                if found.written.is_none() {
                    self.notes.unsent.remove(document);
                }
                found
            }
            Err(_) if paper.tries + 1 < TRIES => {
                paper.tries += 1;
                paper.again_at = Some(now.steady.saturating_add(READ_AGAIN));
                return;
            }
            // Nobody knows what is there. A record that nobody can read stands for it: the page says so, and nothing is
            // written over the real one.
            Err(_) => NotesFound {
                written: Some(KeptNotes {
                    document: document.key(),
                    computer: "".into(),
                    fonso: None,
                    record: Vec::new(),
                }),
                reviews: Vec::new(),
            },
        };
        let mut written = None;
        if let Some(kept) = found.written {
            paper.fonso = paper.fonso.take().or(kept.fonso);
            let is_paired = self.computers.iter().any(|(_, key)| *key == kept.computer);
            if is_paired {
                paper.kept_for = Some(kept.computer.clone());
                paper.computer.get_or_insert(kept.computer);
            }
            written = Some(Record::new(kept.record));
        }
        let opening = Opening {
            document: document.clone(),
            written,
            reviews: found.reviews.into_iter().map(Record::new).collect(),
        };
        let (machine, output) = Machine::begin(opening, now.steady);
        paper.machine = Some(machine);
        let early = std::mem::take(&mut paper.early);
        self.paper_says(document, output, now);
        self.tells_where(document, false, now);
        for event in early {
            self.tell_paper(document, event, now);
        }
    }

    /// Lets go of a paper that nobody needs any more.
    fn paper_goes(&mut self, document: &Document) {
        let Some(paper) = self.notes.papers.get(document) else {
            return;
        };
        let is_over = (paper.machine.as_ref()).is_some_and(Machine::is_over);
        let is_asked = |ask: &AskedPlace| ask.document == *document;
        // After an unpairing it stays until the lists of the other computers say whether one of them has the Fonso now. Its words go
        // or stay with that.
        if is_over && !paper.is_open && !paper.is_homeless && !self.notes.asks.iter().any(is_asked)
        {
            self.notes.papers.remove(document);
        }
    }

    // What a paper hears and says

    pub(super) fn tell_paper(&mut self, document: &Document, event: Event, now: Now) {
        let Some(paper) = self.notes.papers.get_mut(document) else {
            return;
        };
        match &mut paper.machine {
            Some(machine) => {
                let output = machine.handle(event, now.steady);
                self.paper_says(document, output, now);
            }
            None => paper.early.push(event),
        }
    }

    fn paper_says(&mut self, document: &Document, output: Output, now: Now) {
        if !output.changed.is_empty()
            && let Some(page) = &mut self.notes.page
            && page.document.as_ref() == Some(document)
        {
            page.has_news = true;
        }
        for action in output.actions {
            self.paper_does(document, action, now);
        }
        self.tells_questions(document, now);
        self.tells_of_waiting_notes_on(document, now);
        self.looks_what_became_of_an_answer(document, now);
        self.paper_goes(document);
    }

    fn paper_does(&mut self, document: &Document, action: Action, now: Now) {
        match action {
            Action::Write(write) => self.keeps_notes(document, write, now),
            Action::Call(call) if call.request.is_change() => self.queues(document, call, now),
            Action::Call(call) => {
                let computer = call.computer.clone();
                let number = call.number;
                let call = call_of(&call);
                self.look_for_notes(document.clone(), number, computer, call, READING);
            }
            Action::AskPlace { number, .. } => {
                self.notes.asks.retain(|ask| ask.document != *document);
                self.notes.asks.push(AskedPlace {
                    document: document.clone(),
                    number,
                    since: now.steady,
                    until: now.steady.saturating_add(PLACES),
                });
                self.act(Do::PlacesAreOld);
            }
            Action::NotBegun { id, why } => self.was_not_begun(document, id, why),
            Action::HandOver {
                number,
                review_round,
            } => self.notes_are_ready(&number, review_round, now),
            Action::VerdictStays(number) => self.notes_stay(document, &number, now),
        }
    }

    // The storage

    fn keeps_notes(&mut self, document: &Document, write: Write, now: Now) {
        let Some(paper) = self.notes.papers.get_mut(document) else {
            return;
        };
        // Without any word where the Fonso is, the words belong to the first computer. When that one is unpaired, the lists
        // say once more where the Fonso is, before anything is deleted.
        let first = self.computers.first().map(|(_, key)| key);
        let Some(computer) = paper.computer.as_ref().or(first).cloned() else {
            return self.tell_paper(document, Event::NotStored(write.number), now);
        };
        let fonso = paper.whose();
        let what = match write.change {
            Change::Written(record) => {
                paper.kept_for = record.is_some().then(|| computer.clone());
                if record.is_some() {
                    let count = paper.machine.as_ref().map(Machine::unsent);
                    let sets = paper
                        .machine
                        .as_ref()
                        .map(|its| its.page().bar.on_their_way);
                    let waits = Unsent {
                        count: count.unwrap_or_default(),
                        is_on_its_way: sets.is_some_and(|sets| !sets.is_empty()),
                        computer: computer.clone(),
                        fonso: fonso.clone(),
                    };
                    self.notes.unsent.insert(document.clone(), waits);
                } else {
                    self.notes.unsent.remove(document);
                }
                KeptOf::Written(record.map(|record| KeptNotes {
                    document: document.key(),
                    computer,
                    fonso,
                    record: record.bytes().to_vec(),
                }))
            }
            Change::Review { review, record } => KeptOf::Review {
                review: review.as_str().to_owned(),
                computer,
                record: record.map(|record| record.bytes().to_vec()),
            },
        };
        self.act(Do::Job(Job::KeepNotes(
            document.clone(),
            write.number,
            what,
        )));
    }

    /// The storage has kept something of a document, or couldn't.
    pub fn notes_were_kept(
        &mut self,
        document: &Document,
        number: WriteId,
        kept: Result<(), Error>,
        now: Now,
    ) {
        let is_kept = kept.is_ok();
        let event = match kept {
            Ok(()) => Event::Stored(number),
            Err(_) => Event::NotStored(number),
        };
        if !is_kept {
            self.notes_were_not_saved(document);
        }
        self.tell_paper(document, event, now);
        self.notes_were_saved(document);
    }

    // What is said

    /// The fields of all drafts on this document, each with its edition and whether words are to come for it. `None` when nothing of its
    /// page is there, and nothing in it while the storage hasn't said what it keeps.
    pub(super) fn fields_of_a_paper(
        &self,
        document: &Document,
    ) -> Option<Option<Vec<(phone_notes::Field, u32, bool)>>> {
        let paper = self.notes.papers.get(document)?;
        Some(paper.machine.as_ref().map(Machine::takes_words))
    }

    /// The recordings whose words the drafts on this document have, if all of it is on the storage.
    pub(super) fn recordings_in_a_paper(
        &self,
        document: &Document,
    ) -> Option<Vec<phone_voice::RecordingId>> {
        let machine = self.notes.papers.get(document)?.machine.as_ref()?;
        machine.is_kept().then(|| machine.recordings())
    }

    /// Every field of every draft that is in memory, and whether words are to come for it.
    pub(super) fn drafts_of_notes(&self) -> Vec<(Document, phone_notes::Field, bool)> {
        let papers = self.notes.papers.iter().filter_map(|(document, paper)| {
            let fields = paper.machine.as_ref()?.takes_words().into_iter();
            Some(fields.map(|(field, _, waits)| (document.clone(), field, waits)))
        });
        papers.flatten().collect()
    }

    /// The document whose notes are open, and the Fonso that gets them.
    pub(super) fn open_paper(&self) -> Option<(Document, Option<FonsoId>)> {
        let document = self.notes.page.as_ref()?.document.clone()?;
        let whose = self.notes.papers.get(&document).and_then(Paper::whose);
        Some((document, whose))
    }

    // The way to the computer

    /// The call is on the storage by now.
    fn queues(&mut self, document: &Document, call: NotesCall, now: Now) {
        let Some(computer) = self.number_of(&call.computer) else {
            let end = Event::Ended(call.number, CallEnd::DidNotRun);
            return self.tell_paper(document, end, now);
        };
        let ticket = self.posts.next_ticket();
        self.notes.requests.insert(ticket, (document.clone(), call));
        self.takes_its_turn(ticket, computer, now);
    }

    /// There's a session, so the set goes to the library. Gives whether the ticket is one of notes.
    pub(super) fn notes_go(&mut self, ticket: Ticket) -> bool {
        let Some((document, call)) = self.notes.requests.get(&ticket) else {
            return false;
        };
        let order = Order::document(&document.key());
        let (computer, call) = (call.computer.clone(), call_of(call));
        self.sends_a_ticket(ticket, computer, order, call, None, SET);
        true
    }

    /// Gives whether the ticket is one of notes.
    pub(super) fn notes_did_not_go(&mut self, ticket: Ticket, now: Now) -> bool {
        self.set_ended(ticket, CallEnd::DidNotRun, now)
    }

    /// The paper decides about its set. Gives the end back if the ticket isn't one of notes.
    pub(super) fn notes_ended(
        &mut self,
        ticket: Ticket,
        end: ChangeEnd,
        now: Now,
    ) -> Option<ChangeEnd> {
        if !self.notes.requests.contains_key(&ticket) {
            return Some(end);
        }
        self.set_ended(ticket, call_end(end), now);
        None
    }

    fn set_ended(&mut self, ticket: Ticket, end: CallEnd, now: Now) -> bool {
        let Some((document, call)) = self.notes.requests.remove(&ticket) else {
            return false;
        };
        self.tell_paper(&document, Event::Ended(call.number, end), now);
        true
    }

    /// The answer to a reading.
    pub(super) fn notes_were_looked_at(
        &mut self,
        document: &Document,
        call: CallId,
        answer: Option<Answer>,
        now: Now,
    ) {
        self.tell_paper(document, Event::Ended(call, end_of(answer)), now);
    }

    // The computers

    /// The lists say where the Fonsos are.
    pub(super) fn notes_were_seen(&mut self, now: Now) {
        for seen in self.seen.notes.clone() {
            let Some(paper) = self.notes.papers.get_mut(&seen.document) else {
                continue;
            };
            paper.fonso = paper.fonso.take().or(seen.fonso);
            paper.is_moving = seen.moving;
            if seen.computer.is_some() {
                paper.computer = seen.computer;
            } else if paper.is_homeless {
                // It was unpaired, and its Fonso is on no other computer of this phone. The words have gone with it.
                self.paper_is_lost(&seen.document, now);
                continue;
            }
            let had_no_home = std::mem::take(&mut paper.is_homeless);
            if had_no_home
                && let Some(computer) = &paper.computer
                && let Some(unsent) = self.notes.unsent.get_mut(&seen.document)
            {
                unsent.computer = computer.clone();
            }
            self.tells_where(&seen.document, false, now);
            if had_no_home {
                self.paper_goes(&seen.document);
            }
        }
        let asked = self.seen.places_asked;
        let is_said = |ask: &AskedPlace| asked.is_some_and(|asked| asked >= ask.since);
        self.answers_where(is_said, now);
        self.finding_knows_the_places(now);
    }

    /// Answers the papers that have asked where their Fonso is, and for which this is true.
    fn answers_where(&mut self, is_due: impl Fn(&AskedPlace) -> bool, now: Now) {
        let due: Vec<AskedPlace> = self.notes.asks.extract_if(.., |ask| is_due(ask)).collect();
        for ask in due {
            // One that nobody has said again in time isn't known.
            let is_known = self
                .seen
                .places_asked
                .is_some_and(|asked| asked >= ask.since);
            let mut seen = self.seen.notes.iter();
            let its = seen.find(|its| its.document == ask.document);
            let place = its.and_then(|its| {
                let (computer, moves) = (its.computer.clone()?, its.moves);
                Some(RunsOn { computer, moves })
            });
            let place = place.filter(|_| is_known);
            self.tell_paper(&ask.document, Event::Place(ask.number, place), now);
        }
    }

    /// Tells a paper which computer runs its Fonso and how that one stands, if it's news. For a new session it's always news.
    fn tells_where(&mut self, document: &Document, is_new_session: bool, now: Now) {
        let Some(paper) = self.notes.papers.get(document) else {
            return;
        };
        let Some(computer) = paper.computer.clone() else {
            return;
        };
        let standing = match (paper.is_moving, self.has_session(&computer)) {
            (true, _) => Standing::Moving,
            (false, true) => Standing::Here,
            (false, false) => Standing::Away,
        };
        let now_so = Some((computer.clone(), standing));
        let Some(paper) = self.notes.papers.get_mut(document) else {
            return;
        };
        if paper.machine.is_none() || (paper.told == now_so && !is_new_session) {
            return;
        }
        paper.told = now_so;
        self.tell_paper(document, Event::Computer { computer, standing }, now);
    }

    /// A session has begun or ended.
    pub(super) fn notes_hear_of(&mut self, computer: &ComputerKey, is_there: bool, now: Now) {
        let documents: Vec<Document> = (self.notes.papers.iter())
            .filter(|(_, paper)| paper.computer.as_ref() == Some(computer))
            .map(|(document, _)| document.clone())
            .collect();
        for document in &documents {
            self.tells_where(document, is_there, now);
            self.looks_what_became_of_an_answer(document, now);
        }
    }

    /// Everybody may use this session, and not only what waits.
    pub(super) fn notes_look_around(&mut self, computer: &ComputerKey, now: Now) {
        for document in self.notes.papers.keys().cloned().collect::<Vec<_>>() {
            self.looks_what_became_of_an_answer(&document, now);
        }
        self.finds_again(computer, now);
    }

    /// This computer isn't paired any more. Whether the notes stay is known when the lists have said where the Fonsos are.
    pub(super) fn notes_lose(&mut self, computer: &ComputerKey) {
        let nobody_is_left = self.computers.is_empty();
        for paper in self.notes.papers.values_mut() {
            let has_run = paper.computer.as_ref() == Some(computer);
            if has_run {
                paper.computer = None;
                paper.told = None;
            }
            paper.is_homeless |=
                has_run || paper.kept_for.as_ref() == Some(computer) || nobody_is_left;
        }
        // What nobody has opened may be gone with it, too, and the page of its question would go on counting it.
        let its = self.notes.unsent.iter();
        let its = its.filter(|(document, unsent)| {
            matches!(document, Document::Attachment { .. }) && unsent.computer == *computer
        });
        let its = its.map(|(document, unsent)| (document.clone(), unsent.fonso.clone()));
        for (document, fonso) in its.collect::<Vec<_>>() {
            if !self.notes.papers.contains_key(&document) {
                self.begins_paper(&document, fonso);
                if let Some(paper) = self.notes.papers.get_mut(&document) {
                    paper.is_homeless = true;
                }
            }
        }
    }

    fn paper_is_lost(&mut self, document: &Document, now: Now) {
        self.notes.papers.remove(document);
        self.notes.unsent.remove(document);
        self.page_is_lost(document);
        self.questions_lose(document, now);
        self.tells_of_waiting_notes_on(document, now);
    }

    // The app and the time

    pub(super) fn notes_tick(&mut self, now: Now) {
        let has_come = |at: Option<Millis>| at.is_some_and(|at| at <= now.steady);
        let documents: Vec<Document> = self.notes.papers.keys().cloned().collect();
        for document in &documents {
            let Some(paper) = self.notes.papers.get_mut(document) else {
                continue;
            };
            if has_come(paper.again_at) {
                paper.again_at = None;
                self.act(Do::Job(Job::ReadNotes(document.clone())));
                continue;
            }
            let wakes = paper.machine.as_ref().and_then(Machine::wake_at);
            if has_come(wakes) {
                self.tell_paper(document, Event::Tick, now);
            }
            self.looks_what_became_of_an_answer(document, now);
        }
        self.answers_where(|ask| ask.until <= now.steady, now);
        self.finding_knows_the_places(now);
    }

    /// The app has left the front, and Android may end it at any time.
    pub(super) fn notes_back(&mut self, now: Now) {
        let page = self.notes.page.as_ref();
        if let Some(document) = page.and_then(|page| page.document.clone()) {
            self.tell_paper(&document, Event::Shown(false), now);
        }
    }

    /// Somebody is about to ask the storage what isn't sent. What was typed in the last moments has to be in the answer.
    pub fn notes_are_written_now(&mut self, now: Now) {
        for document in self.notes.papers.keys().cloned().collect::<Vec<_>>() {
            self.tell_paper(&document, Event::SheetClosed, now);
        }
    }

    pub(super) fn notes_front(&mut self, now: Now) {
        let page = self.notes.page.as_ref();
        if let Some(document) = page.and_then(|page| page.document.clone()) {
            self.tell_paper(&document, Event::Shown(true), now);
        }
    }
}

/// The names of the operations. The core's own calls have names that live as long as the program.
fn call_of(call: &NotesCall) -> Call {
    let operation = match call.request.operation() {
        "review.create" => "review.create",
        "review.round" => "review.round",
        "review.list" => "review.list",
        "review.watch" => "review.watch",
        _ => "review.get",
    };
    debug_assert_eq!(operation, call.request.operation());
    Call {
        service: call.request.service(),
        operation,
        params: call.request.params().to_owned(),
    }
}

fn end_of(answer: Option<Answer>) -> CallEnd {
    match answer {
        Some(Answer::Body(body)) => CallEnd::Answered(body),
        Some(Answer::Refused { code, detail, .. }) => CallEnd::Refused(Refusal {
            code,
            detail: detail.and_then(|detail| String::from_utf8(detail).ok()),
        }),
        None => CallEnd::Unknown,
    }
}

fn call_end(end: ChangeEnd) -> CallEnd {
    let refused = |code: &str| {
        CallEnd::Refused(Refusal {
            code: code.to_owned(),
            detail: None,
        })
    };
    match end {
        ChangeEnd::Ran(answer) => end_of(Some(answer)),
        // Neither passes by waiting.
        ChangeEnd::DidNotRun(NotRun::NotOffered) => refused("unknown_method"),
        ChangeEnd::DidNotRun(NotRun::TooLarge) => CallEnd::Refused(Refusal::too_long_for_the_way()),
        // A set has no piece of a file that couldn't be read.
        ChangeEnd::DidNotRun(
            NotRun::NoConnection
            | NotRun::Updating
            | NotRun::Restoring
            | NotRun::NotReady
            | NotRun::NotReadable
            | NotRun::NotDispatched,
        ) => CallEnd::DidNotRun,
        ChangeEnd::Unknown(_) => CallEnd::Unknown,
    }
}
