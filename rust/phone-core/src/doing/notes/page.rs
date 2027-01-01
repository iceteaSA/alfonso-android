//! The page of a document's notes: what the person does on it, and what the screen gets of it.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use phone_documents::selected;
use phone_feature::OpenReview;
use phone_notes::{
    Author, CannotOpen, CannotQuote, Document, DraftId, Earlier, Event, FromReview, Kept, NotBegun,
    NoteKey, On, Page, ReviewId, Row, SetNumber, Spot, Takes, Text, Version,
};
use phone_views::Now;

use super::super::{Do, Doing};
use super::finding::For;
use super::version::Sheet;
use crate::kotlin::Refused;
use crate::notes::{
    NoteRow, NotesAbout, NotesNews, OnNotes, OpenNotes, OpenedNotes, Selected, ShownText, TextIs,
};
use crate::pages::PageNumber;
use crate::reader::{self, Laid};

/// The page that is open.
pub(super) struct OpenPage {
    pub number: PageNumber,
    /// `None` until its review has said it.
    pub document: Option<Document>,
    /// The version that the last notes were sent on.
    version: Option<Arc<str>>,
    cannot: Option<CannotOpen>,
    /// See [`NotesAbout::begins_at`]. `Err` as long as the first answers aren't there.
    begins_at: Result<Option<NoteKey>, ()>,
    /// The version that is on the screen, or will be when it was read.
    shown: Option<ShownText>,
    text_is: TextIs,
    pub text: Option<(Text, Laid)>,
    /// See [`NotesAbout::begun`].
    begun: Option<(DraftId, NoteKey)>,
    not_begun: Option<(DraftId, NotBegun)>,
    /// What the screen has. `None` when it has nothing.
    taken: Option<Taken>,
    pub has_news: bool,
    /// The review as of the most recent batch, not a reply that's still waiting to be handed out.
    sent_review: Option<OpenReview>,
    pub sheet: Option<Sheet>,
    /// The texts of earlier versions that were loaded, by their checksum.
    pub texts: BTreeMap<Arc<str>, Text>,
    pub sheet_has_news: bool,
}

/// What the screen has of the notes, to find out what is new.
struct Taken {
    order: Vec<NoteKey>,
    rows: HashMap<NoteKey, NoteRow>,
    versions: Vec<Version>,
}

impl Doing {
    // Opening and closing

    /// Without a computer there's nobody for whom anything could be written, and the storage keeps nothing for nobody.
    pub(in crate::doing) fn opens_notes(
        &mut self,
        open: OpenNotes,
        number: PageNumber,
        now: Now,
    ) -> Result<(), Refused> {
        if self.computers.is_empty() {
            return Err(Refused::NotPaired);
        }
        self.notes.page = Some(OpenPage {
            number,
            document: None,
            version: None,
            cannot: None,
            begins_at: Ok(None),
            shown: None,
            text_is: TextIs::None,
            text: None,
            begun: None,
            not_begun: None,
            taken: None,
            has_news: true,
            sent_review: None,
            sheet: None,
            texts: BTreeMap::new(),
            sheet_has_news: false,
        });
        match open {
            OpenNotes::On(document) => {
                self.begins_paper(&document, None);
                self.page_is_on(&document, None, now);
            }
            OpenNotes::Review { review, sender } => self.finds(&review, sender, For::Page),
        }
        Ok(())
    }

    pub(in crate::doing) fn closes_notes(&mut self, now: Now) {
        let Some(mut page) = self.notes.page.take() else {
            return;
        };
        page.forgets_the_sheet();
        self.nobody_finds(true, None);
        if let Some(document) = page.document {
            self.paper_is_left(&document, now);
        }
    }

    /// The page of a document or of a question that had it was closed.
    pub(super) fn paper_is_left(&mut self, document: &Document, now: Now) {
        let is_shown = self.is_on_the_page(document);
        let is_asked = self.has_a_question(document);
        if is_shown {
            return;
        }
        let event = if is_asked {
            Event::Shown(false)
        } else {
            if let Some(paper) = self.notes.papers.get_mut(document) {
                paper.is_open = false;
            }
            Event::Close
        };
        self.tell_paper(document, event, now);
    }

    pub(super) fn is_on_the_page(&self, document: &Document) -> bool {
        let page = self.notes.page.as_ref();
        page.is_some_and(|page| page.document.as_ref() == Some(document))
    }

    pub(super) fn page_is_on(&mut self, document: &Document, from: Option<FromReview>, now: Now) {
        let Some(page) = &mut self.notes.page else {
            return;
        };
        page.document = Some(document.clone());
        page.version = from.as_ref().and_then(|from| from.version().cloned());
        page.cannot = None;
        if from.is_some() {
            page.begins_at = Err(());
        }
        page.has_news = true;
        self.opens_paper(document, from, now);
    }

    pub(super) fn page_has_no_document(&mut self, why: CannotOpen) {
        if let Some(page) = &mut self.notes.page {
            page.cannot = Some(why);
            page.has_news = true;
        }
    }

    /// The computer of the Fonso was unpaired, and the notes have gone with it.
    pub(super) fn page_is_lost(&mut self, document: &Document) {
        if let Some(page) = &mut self.notes.page
            && page.document.as_ref() == Some(document)
        {
            page.document = None;
            page.cannot = Some(CannotOpen::Gone);
            page.taken = None;
            page.has_news = true;
        }
    }

    /// An alert has come for this review.
    pub fn review_alert(&mut self, review: &ReviewId, now: Now) {
        let is_it = |machine: &phone_notes::Notes| machine.review() == Some(review);
        let papers = self.notes.papers.iter();
        let its = papers.filter(|(_, paper)| paper.machine.as_ref().is_some_and(is_it));
        let its: Vec<Document> = its.map(|(document, _)| document.clone()).collect();
        for document in its {
            self.tell_paper(&document, Event::Alert, now);
        }
    }

    // What the person does

    pub(in crate::doing) fn on_notes(&mut self, input: OnNotes, now: Now) {
        let Some(page) = &mut self.notes.page else {
            return;
        };
        let Some(document) = page.document.clone() else {
            return;
        };
        let event = match input {
            OnNotes::Begin {
                id,
                kind,
                on,
                version,
            } => {
                page.begun = Some((id.clone(), NoteKey::of(&id)));
                page.not_begun = None;
                page.has_news = true;
                let text = page
                    .text
                    .as_ref()
                    .filter(|(text, _)| *text.version() == version);
                let Some((text, laid)) = text else {
                    return self.was_not_begun(&document, id, NotBegun::OtherVersion);
                };
                let on = match on {
                    Selected::Whole => On::Whole,
                    Selected::Between(one, other) => match selected(&**laid, one, other) {
                        Some(bytes) => On::Passage(text.with_whole_letters(bytes)),
                        None => {
                            let why = NotBegun::Passage(CannotQuote::NotAPassage);
                            return self.was_not_begun(&document, id, why);
                        }
                    },
                };
                Event::Begin {
                    id,
                    kind,
                    on,
                    version,
                }
            }
            OnNotes::Kind { note, kind } => Event::Kind { note, kind },
            OnNotes::Answer { id, note } => Event::Answer { id, note },
            OnNotes::Mark { note, mark } => Event::Mark { note, mark },
            OnNotes::Typed {
                field,
                edition,
                text,
            } => Event::Typed {
                field,
                edition,
                text,
            },
            OnNotes::Discard(draft) => Event::Discard(draft),
            OnNotes::SheetClosed => Event::SheetClosed,
            OnNotes::Saw(note) => Event::Saw(note),
            OnNotes::Send => Event::Send(self.new_set()),
            OnNotes::TakeBack(number) => Event::TakeBack(number),
            OnNotes::Delete(number) => Event::Delete(number),
            OnNotes::TryNow => Event::TryNow,
            OnNotes::OpenVersion {
                number,
                shows,
                line,
            } => return self.opens_version(&document, number, shows, line),
            OnNotes::CloseVersion => {
                page.forgets_the_sheet();
                page.sheet_has_news = true;
                return;
            }
            OnNotes::VersionRows { first } => return page.scrolls(first),
        };
        self.tell_paper(&document, event, now);
    }

    /// A number for a set. The computer remembers it for good, so it never comes twice.
    pub(super) fn new_set(&mut self) -> SetNumber {
        let (one, two) = (self.ids.next(), self.ids.next());
        format!("{one:016x}{two:016x}").into()
    }

    pub(super) fn was_not_begun(&mut self, document: &Document, id: DraftId, why: NotBegun) {
        if let Some(page) = &mut self.notes.page
            && page.document.as_ref() == Some(document)
        {
            page.begun = None;
            page.not_begun = Some((id, why));
            page.has_news = true;
        }
    }

    // The document on the screen

    /// This version is shown now, or a newer one has taken its place. **The page of the document says it here.**
    pub fn shows_the_document(&mut self, shown: ShownText) {
        let Some(page) = &mut self.notes.page else {
            return;
        };
        if page.shown.as_ref() == Some(&shown) && page.text_is != TextIs::CannotRead {
            return;
        }
        page.shown = Some(shown.clone());
        page.text_is = TextIs::Coming;
        page.has_news = true;
        let job = reader::Job::Open(page.number, shown);
        self.act(Do::Read(job));
    }

    /// The thread that reads documents has done something.
    pub fn has_read(&mut self, done: reader::Done, now: Now) {
        match done {
            reader::Done::Opened(number, shown, opened) => {
                self.was_opened(number, &shown, opened, now)
            }
            reader::Done::Version(done) => self.version_was_made(*done),
        }
    }

    fn was_opened(
        &mut self,
        number: PageNumber,
        shown: &ShownText,
        opened: Option<(Text, Laid)>,
        now: Now,
    ) {
        let Some(page) = &mut self.notes.page else {
            return;
        };
        if page.number != number || page.shown.as_ref() != Some(shown) {
            return;
        }
        page.has_news = true;
        let Some((text, laid)) = opened else {
            page.text_is = TextIs::CannotRead;
            return;
        };
        page.text_is = TextIs::Shown(text.version().clone());
        page.texts.insert(text.version().clone(), text.clone());
        page.text = Some((text.clone(), laid));
        // Every tint belongs to the text before.
        if let Some(taken) = &mut page.taken {
            taken.rows.clear();
        }
        let document = page.document.clone();
        self.compares_again();
        if let Some(document) = document {
            self.tell_paper(&document, Event::Text(text), now);
        }
    }

    // The way out

    pub(in crate::doing) fn has_news_of_notes(&self) -> bool {
        self.notes.page.as_ref().is_some_and(|page| page.has_news)
    }

    /// The screen has lost the page.
    pub(in crate::doing) fn notes_start_over(&mut self) {
        if let Some(page) = &mut self.notes.page {
            page.taken = None;
            page.has_news = true;
        }
    }

    pub fn notes_number(&self) -> Option<PageNumber> {
        self.notes.page.as_ref().map(|page| page.number)
    }

    /// The document of the open notes, once it's known.
    pub fn noted_document(&self) -> Option<Document> {
        self.notes.page.as_ref()?.document.clone()
    }

    /// The review whose notes are on the page, and up to which answer of its Fonso they are there. Not what a page of a question has of
    /// them, because no answer stands there.
    pub fn open_review(&self) -> Option<OpenReview> {
        let document = self.notes.page.as_ref()?.document.as_ref()?;
        let paper = self.notes.papers.get(document)?;
        let machine = paper.machine.as_ref()?;
        let page = machine.page();
        let review = machine.review().filter(|_| page.earlier != Earlier::Gone)?;
        // A note from another review is only here because the person has written something on it.
        let notes = page.rows.values().filter(|row| !row.is_gone);
        let answers = notes.flat_map(|row| &row.answers);
        let answers = answers.filter(|answer| matches!(answer.author, Author::Fonso(_)));
        Some(OpenReview {
            computer: paper.computer.clone()?,
            fonso: paper.whose()?,
            review: review.as_str().into(),
            answered_at: answers.filter_map(|answer| answer.at).max(),
        })
    }

    pub fn shown_review(&self) -> Option<OpenReview> {
        self.notes.page.as_ref()?.sent_review.clone()
    }

    /// What has changed on the page since the last call.
    pub(in crate::doing) fn takes_notes(&mut self) -> Option<NotesNews> {
        let sent_review = self.open_review();
        let page = self.notes.page.as_mut()?;
        page.sent_review = sent_review;
        page.has_news = false;
        let paper = (page.document.as_ref()).and_then(|document| self.notes.papers.get(document));
        let machine = paper.and_then(|paper| paper.machine.as_ref());
        let shown = machine.map_or_else(|| Cow::Owned(empty()), |its| Cow::Borrowed(its.page()));
        let opened = match (&page.document, &page.cannot) {
            (Some(document), _) => OpenedNotes::On {
                document: document.clone(),
                fonso: paper.and_then(super::Paper::whose),
                version: page.version.clone(),
            },
            (None, Some(why)) => OpenedNotes::Cannot(*why),
            (None, None) => OpenedNotes::Looking,
        };
        if page.begins_at.is_err() && shown.earlier != Earlier::Looking {
            let new = shown.notes().find(|row| row.is_new);
            page.begins_at = Ok(new.map(|row| row.key.clone()));
        }
        let is_whole = page.taken.is_none();
        let taken = page.taken.get_or_insert_with(|| Taken {
            order: Vec::new(),
            rows: HashMap::new(),
            versions: Vec::new(),
        });
        let mut rows = Vec::new();
        for row in shown.notes() {
            let is_known = (taken.rows.get(&row.key)).is_some_and(|its| Arc::ptr_eq(&its.row, row));
            if !is_known {
                let row = NoteRow {
                    tint: tint(row, page.text.as_ref()),
                    row: row.clone(),
                };
                taken.rows.insert(row.row.key.clone(), row.clone());
                rows.push(row);
            }
        }
        if taken.rows.len() > shown.order.len() {
            taken.rows.retain(|key, _| shown.rows.contains_key(key));
        }
        let order = (is_whole || taken.order != shown.order).then(|| shown.order.clone());
        let versions = is_whole || taken.versions != shown.versions;
        let versions = versions.then(|| shown.versions.clone());
        if let Some(order) = &order {
            taken.order.clone_from(order);
        }
        if let Some(versions) = &versions {
            taken.versions.clone_from(versions);
        }
        Some(NotesNews {
            number: page.number,
            is_whole,
            opened,
            about: NotesAbout {
                text: page.text_is.clone(),
                takes: shown.takes,
                earlier: shown.earlier,
                kept: shown.kept,
                last_copy: shown.last_copy.clone(),
                begins_at: page.begins_at.clone().unwrap_or(None),
                begun: page.begun.clone(),
                not_begun: page.not_begun.clone(),
            },
            bar: shown.bar.clone(),
            order,
            rows,
            versions,
        })
    }
}

/// Where the passage of a note is drawn.
fn tint(row: &Row, text: Option<&(Text, Laid)>) -> Arc<[phone_documents::Marked]> {
    match (&row.place, text) {
        (Spot::At(place), Some((_, laid))) => laid.marked(place.bytes.clone()).into(),
        _ => Arc::new([]),
    }
}

/// Before the storage has said what it keeps.
fn empty() -> Page {
    Page {
        order: Vec::new(),
        rows: HashMap::new(),
        bar: phone_notes::Bar::default(),
        takes: Takes::Notes,
        earlier: Earlier::Looking,
        kept: Kept::Yes,
        last_copy: None,
        versions: Vec::new(),
    }
}
