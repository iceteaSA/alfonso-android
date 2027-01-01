//! The part of the work loop: carries between the documents and everybody else.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use phone_chat::phone_display::Opens as FileOrThing;
use phone_chat::{AllOf, FileKey, FileOpens, RowCopy};
use phone_documents::{Chat, Kind, Opening, Row, Source, Within};
use phone_notes::Document;
use phone_question::{Attachment, Opens, QuestionText};
use phone_views::{ChatOf, ComputerKey, QuestionId, ReadDocument};
use phone_words::Target;

use super::in_rooms::InTheRoom;
use super::joined::{InCall, Whole, computer_of};
use super::{
    Bench, Documenting, LinkIn, OnDocument, OpenDocument, RowShows, RowsNews, ShownVersion,
};
use crate::chatting::Whose;
use crate::clock::Time;
use crate::coloring;
use crate::driver::LookNumber;
use crate::kotlin::{Batch, Content, Refused, View};
use crate::notes::ShownText;
use crate::pages::PageNumber;
use crate::work::Work;

/// What the work loop keeps for the documents.
pub(crate) struct Papers {
    pub documenting: Documenting,
    /// The thread for the colors of code, in chats and in documents.
    pub colors: Bench<coloring::Job>,
    revision: u64,
    /// The notes were told this version last, on this page of theirs.
    said: Option<(PageNumber, ShownVersion)>,
    question: Option<QuestionId>,
    attachment: Option<(PageNumber, ReadDocument)>,
    shown_attachment: Option<PageNumber>,
    /// How often the messages had changed when their photos were last looked at.
    photos_of: Option<u64>,
    /// The links in the posts of the room that is shown.
    pub in_the_room: InTheRoom,
    /// What [`Work::rows_are_near`] has answered, for the tests.
    pub shown_rows: Vec<RowsNews>,
}

impl Papers {
    pub fn new(documenting: Documenting, colors: Bench<coloring::Job>) -> Self {
        Self {
            documenting,
            colors,
            revision: 0,
            said: None,
            question: None,
            attachment: None,
            shown_attachment: None,
            photos_of: None,
            in_the_room: InTheRoom::default(),
            shown_rows: Vec::new(),
        }
    }
}

/// The session in which this Fonso runs now, for a document that it has named outside of a chat.
fn within_the_chat_of(chat: ChatOf) -> Within {
    match chat {
        ChatOf::At {
            computer,
            harness,
            session,
        } => Within::Chat(Chat {
            computer,
            harness: harness.into(),
            session: session.into(),
        }),
        ChatOf::Moving | ChatOf::OutOfReach | ChatOf::Archived | ChatOf::Unknown => {
            Within::Elsewhere
        }
    }
}

impl Work {
    // The rows of a chat

    /// The one way in for whoever shows a chat: these rows are on the screen or up to a screen away, the nearest first, always
    /// the whole list. Gives back how the links and pictures of each stand now. What changes of that later is in
    /// [`Documenting::take_rows`].
    pub(crate) fn rows_are_near(&mut self, chat: Chat, rows: Vec<Row>, now: Time) -> Vec<RowShows> {
        let meeting = self.meeting.as_ref();
        let waits = |id: &str| meeting.is_some_and(|meeting| meeting.lists_question(id));
        (self.papers.documenting).near(chat, rows, waits, now.now())
    }

    // The page

    /// Opens the page of a document. What else is open closes, except the notes on this document.
    pub(crate) fn opens_a_document(
        &mut self,
        open: OpenDocument,
        now: Time,
    ) -> Result<(), Refused> {
        let noted = match open {
            OpenDocument::Noted(ref document) => Some(document.clone()),
            OpenDocument::Whole { page, row, what } => {
                let whole = self.whole_of(page, &row, &what).ok_or(Refused::Gone)?;
                return self.opens_whole(whole, now);
            }
            OpenDocument::QuestionWhole {
                page,
                version,
                text,
                block,
                within,
            } => {
                let whole = self
                    .whole_of_question(page, version, text, block, &within)
                    .ok_or(Refused::Gone)?;
                return self.opens_whole(whole, now);
            }
            OpenDocument::RoomWhole {
                room,
                seq,
                block,
                within,
            } => {
                let meeting = self.meeting.as_ref().ok_or(Refused::Gone)?;
                let (post, names) = meeting.post_for_copy(&room, seq).ok_or(Refused::Gone)?;
                let computer = meeting
                    .computer_of_room(&room)
                    .cloned()
                    .ok_or(Refused::Gone)?;
                let copy =
                    RowCopy::from_room(post.words.as_str(), &post.written, block, &within, names)
                        .ok_or(Refused::Gone)?;
                return self.opens_whole(whole_block(computer, copy), now);
            }
            OpenDocument::SentWhole {
                command,
                block,
                within,
            } => {
                let doing = self.doing.as_ref().ok_or(Refused::Gone)?;
                let (room, source) = doing.sent_post(&command).ok_or(Refused::Gone)?;
                let meeting = self.meeting.as_ref().ok_or(Refused::Gone)?;
                let (written, names) = meeting
                    .sent_for_copy(&room.room.as_str().into(), &command)
                    .ok_or(Refused::Gone)?;
                let copy = RowCopy::from_room(source, written, block, &within, names)
                    .ok_or(Refused::Gone)?;
                return self.opens_whole(whole_block(room.computer.as_str().into(), copy), now);
            }
            OpenDocument::ThreadWhole {
                page,
                message,
                block,
                within,
            } => {
                let words = self
                    .features
                    .words_of_message(page, &message)
                    .ok_or(Refused::Gone)?;
                let copy = RowCopy::from_written(words.source, words.shown, block, &within)
                    .ok_or(Refused::Gone)?;
                return self.opens_whole(whole_block(words.computer.clone(), copy), now);
            }
            _ => None,
        };
        let words = match &open {
            OpenDocument::OnBoard {
                target: Target::Artifact { words, .. },
                ..
            } => words.clone(),
            _ => None,
        };
        let in_call = match &open {
            OpenDocument::InCall { opens, .. } => match &**opens {
                FileOrThing::File { file, spot } => Some(InCall {
                    folder: file.folder.clone(),
                    spot: spot.clone(),
                }),
                _ => return Err(Refused::Malformed),
            },
            _ => None,
        };
        let opening = self.opening_of(open)?;
        let question = match &opening.within {
            Within::Question(question) => Some(QuestionId::from(question.as_ref())),
            _ => None,
        };
        let attachment = question.as_ref().and_then(|question| {
            self.question_attachment(question, &opening.source, noted.as_ref())
        });
        let are_its_notes = (self.doing.as_ref())
            .and_then(|doing| doing.noted_document())
            .is_some_and(|its| Some(&its) == noted.as_ref() || self.is_it(&its, &opening.source));
        let Some(doing) = &mut self.doing else {
            return Ok(());
        };
        if !are_its_notes {
            doing.closes(now.now());
        }
        let number = doing.number_for_a_page();
        self.looks_at(View::Document, now);
        self.papers.said = None;
        self.papers.question = question;
        self.papers.attachment = attachment.map(|attachment| (number, attachment));
        self.papers.shown_attachment = None;
        self.papers
            .documenting
            .opens(number, opening, words, in_call, now.now());
        Ok(())
    }

    /// The copy is independent of the page and of the computer it came from.
    fn opens_whole(&mut self, whole: Whole, now: Time) -> Result<(), Refused> {
        let Some(doing) = &mut self.doing else {
            return Err(Refused::Gone);
        };
        doing.closes(now.now());
        let number = doing.number_for_a_page();
        self.looks_at(View::Document, now);
        self.papers.said = None;
        self.papers.question = None;
        self.papers.attachment = None;
        self.papers.shown_attachment = None;
        (self.papers.documenting).opens_whole(number, whole, now.now());
        Ok(())
    }

    /// What a row of the open chat has now. `None` when the page or the row has gone, or when nothing of it is left out.
    fn whole_of(&self, page: PageNumber, row: &str, what: &AllOf) -> Option<Whole> {
        let chatting = self.chats.chatting.as_ref()?;
        let (whose, copy) = chatting.whole(page, row, what)?;
        let computer = chatting.chat_with_files(page)?.computer;
        match what {
            AllOf::Reply => {
                let name = match whose {
                    Whose::Fonso(fonso) => self.meeting.as_ref()?.fonso_is_called(fonso),
                    // Nobody has a name there, so the page is called what the transcript is called.
                    Whose::Work(work) => Some(work.title.clone()),
                };
                Some(Whole {
                    name: name.map(Into::into),
                    computer,
                    copy: Arc::new(copy),
                    file: "reply.txt",
                    kind: Kind::Markdown,
                })
            }
            AllOf::Block { .. } => Some(whole_block(computer, copy)),
        }
    }

    fn whole_of_question(
        &self,
        page: PageNumber,
        version: u64,
        text: QuestionText,
        block: u32,
        within: &[u32],
    ) -> Option<Whole> {
        let doing = self.doing.as_ref()?;
        let (id, question) = doing.question_at(page)?;
        if question.page().number != version {
            return None;
        }
        let (source, shown) = question.words_of(text)?;
        let copy = RowCopy::from_written(source, shown, block, within)?;
        Some(whole_block(doing.computer_with(id)?, copy))
    }

    /// The person looks at something that has nothing to do with the open document.
    pub(crate) fn closes_the_document(&mut self, now: Time) {
        self.papers.question = None;
        self.papers.attachment = None;
        self.papers.shown_attachment = None;
        self.papers.documenting.closes(now.now());
    }

    fn question_attachment(
        &self,
        question: &QuestionId,
        source: &Source,
        noted: Option<&Document>,
    ) -> Option<ReadDocument> {
        let Source::Artifact { id, .. } = source else {
            return None;
        };
        let from_page = self
            .doing
            .as_ref()
            .and_then(|doing| doing.asking_fonso(question));
        let from_list = self
            .meeting
            .as_ref()
            .and_then(|meeting| meeting.asking_fonso(question));
        let fonso = from_page.or(from_list).cloned().or_else(|| {
            let doing = self.doing.as_ref()?;
            let noted = noted?;
            (doing.noted_document().as_ref() == Some(noted)).then_some(())?;
            Some(doing.open_review()?.fonso)
        })?;
        Some(ReadDocument {
            fonso,
            question: question.clone(),
            artifact: id.to_string(),
        })
    }

    pub(crate) fn open_question_document(&self) -> Option<&ReadDocument> {
        let (number, attachment) = self.papers.attachment.as_ref()?;
        (self.review_view_is_in_front(&View::Document)
            && self.papers.shown_attachment == Some(*number)
            && self.papers.documenting.ready_for_a_read() == Some(*number))
        .then_some(attachment)
    }

    pub(crate) fn notes_are_on_the_document(&self) -> bool {
        let noted = self.doing.as_ref().and_then(|doing| doing.noted_document());
        noted
            .as_ref()
            .zip(self.papers.documenting.source())
            .is_some_and(|(noted, source)| {
                if let (Document::Attachment { question, .. }, Some(open)) =
                    (noted, &self.papers.question)
                    && question != open
                {
                    return false;
                }
                self.is_it(noted, source)
            })
    }

    /// Where the document lies.
    fn opening_of(&self, open: OpenDocument) -> Result<Opening, Refused> {
        let Some(meeting) = &self.meeting else {
            return Err(Refused::Gone);
        };
        let paired = meeting.paired();
        let is_paired = |key: &ComputerKey| paired.iter().any(|(_, its)| its == key);
        let first = paired.first().map(|(_, key)| key.clone());
        let first = first.ok_or(Refused::NotPaired)?;
        // An artifact has the same id at every computer, and the rules look for it at the others. Everything else is only
        // where it is.
        let artifact = |computer: Option<ComputerKey>, id: String| Source::Artifact {
            computer: computer.unwrap_or(first),
            id: id.into(),
        };
        let bare = |source, within| Opening {
            source,
            name: None,
            mime: None,
            line: None,
            within,
            artifact_is_page: None,
        };
        let mut opening = match open {
            OpenDocument::Named(opening) => *opening,
            OpenDocument::Linked { from, link } => {
                let phone_documents::Opens::Document {
                    source, line, name, ..
                } = *link
                else {
                    return Err(Refused::Malformed);
                };
                let within = match from {
                    LinkIn::Chat(chat) => Within::Chat(chat),
                    LinkIn::Board(fonso) => within_the_chat_of(meeting.chat_of(&fonso).chat),
                    LinkIn::Elsewhere => Within::Elsewhere,
                };
                Opening {
                    line,
                    name,
                    ..bare(source, within)
                }
            }
            OpenDocument::OnBoard { fonso, target } => {
                let seen = meeting.chat_of(&fonso);
                let (source, line) = match target {
                    Target::File { path, line } => {
                        let computer = seen.on.ok_or(Refused::Gone)?;
                        (Source::File { computer, path }, line)
                    }
                    Target::Artifact { id, .. } => (artifact(seen.on, id.to_string()), None),
                    Target::Web { .. } | Target::Question(_) | Target::Nothing => {
                        return Err(Refused::Malformed);
                    }
                };
                Opening {
                    line,
                    ..bare(source, within_the_chat_of(seen.chat))
                }
            }
            OpenDocument::Attached {
                question,
                attachment,
            } => {
                let computer = self.computer_with(&question);
                let Attachment {
                    title, mime, opens, ..
                } = *attachment;
                let source = match opens {
                    Some(Opens::Artifact(id)) => artifact(computer, id),
                    Some(Opens::Inline(index)) => Source::Attachment {
                        computer: computer.ok_or(Refused::Gone)?,
                        question: question.as_str().into(),
                        index,
                    },
                    // An address on the web is for the browser.
                    Some(Opens::Web(_)) | None => return Err(Refused::Malformed),
                };
                Opening {
                    name: title,
                    mime,
                    ..bare(source, Within::Question(question.as_str().into()))
                }
            }
            OpenDocument::InChat { page, file } => {
                let chatting = self.chats.chatting.as_ref();
                let chat = chatting.and_then(|chatting| chatting.chat_with_files(page));
                // On a page that is gone nothing is tapped, and while the Fonso is moving nobody can say who has the file.
                let chat = chat.ok_or(Refused::Gone)?;
                let FileOpens { by, name, mime } = *file;
                let source = match by {
                    FileKey::Checksum(sha256) => Source::Media {
                        chat: chat.clone(),
                        sha256: sha256.into(),
                    },
                    FileKey::Artifact { id, .. } => artifact(Some(chat.computer.clone()), id),
                };
                Opening {
                    name: name.map(Into::into),
                    mime: mime.map(Into::into),
                    ..bare(source, Within::Chat(chat))
                }
            }
            OpenDocument::InCall { page, opens } => {
                let FileOrThing::File { file, spot } = *opens else {
                    return Err(Refused::Malformed);
                };
                let chatting = self.chats.chatting.as_ref();
                let chat = chatting.and_then(|chatting| chatting.chat_with_file(page, &file));
                let source = Source::File {
                    computer: chat.ok_or(Refused::Gone)?.computer,
                    path: file.path.into(),
                };
                Opening {
                    // With a line, Markdown and pages of the web are shown as the text that they are, too. The call speaks of lines.
                    line: Some(spot.map_or(1, |spot| spot.line)),
                    ..bare(source, Within::Elsewhere)
                }
            }
            // It has a way of its own, because it lies nowhere.
            OpenDocument::Whole { .. }
            | OpenDocument::QuestionWhole { .. }
            | OpenDocument::RoomWhole { .. }
            | OpenDocument::SentWhole { .. }
            | OpenDocument::ThreadWhole { .. } => {
                return Err(Refused::Malformed);
            }
            OpenDocument::Noted(Document::File { fonso, path }) => {
                let chat = meeting.chat_of(&fonso).chat;
                match &chat {
                    ChatOf::At { computer, .. } => {
                        let source = Source::File {
                            computer: computer.clone(),
                            path: path.into(),
                        };
                        // The notes name the Fonso whose file it is, so it can be shown as in its chat.
                        bare(source, within_the_chat_of(chat))
                    }
                    // The same path on another computer is another file.
                    _ => return Err(Refused::Gone),
                }
            }
            OpenDocument::Noted(Document::Attachment {
                question,
                artifact: id,
            }) => {
                let within = Within::Question(question.as_str().into());
                bare(artifact(self.computer_with(&question), id), within)
            }
        };
        if let Source::Artifact { computer, id } = &opening.source
            && opening.artifact_is_page.is_none()
        {
            opening.artifact_is_page = self.features.listed_artifact_is_page(computer, id);
        }
        match is_paired(computer_of(&opening.source)) {
            true => Ok(opening),
            false => Err(Refused::NotPaired),
        }
    }

    /// The computer that has this question: by the lists, or by the page on which it's open.
    fn computer_with(&self, question: &QuestionId) -> Option<ComputerKey> {
        let meeting = self.meeting.as_ref();
        let listed = meeting.and_then(|meeting| meeting.computer_with(question));
        let doing = self.doing.as_ref();
        listed.or_else(|| doing.and_then(|doing| doing.computer_with(question)))
    }

    /// Whether these notes are on the document that lies there. A path is the same file only on the same computer, so the
    /// Fonso of the notes has to be there now.
    fn is_it(&self, noted: &Document, source: &Source) -> bool {
        match (noted, source) {
            (
                Document::File { fonso, path },
                Source::File {
                    computer,
                    path: its,
                },
            ) => {
                let chat = self.meeting.as_ref().map(|its| its.chat_of(fonso).chat);
                let is_there =
                    matches!(chat, Some(ChatOf::At { computer: at, .. }) if at == *computer);
                is_there && **its == **path
            }
            (Document::Attachment { artifact, .. }, Source::Artifact { id, .. }) => {
                **id == **artifact
            }
            _ => false,
        }
    }

    pub(crate) fn on_document(&mut self, page: PageNumber, input: OnDocument, now: Time) {
        self.papers.documenting.on_page(page, input, now.now());
    }

    // What the others know

    /// Carries what the documents and everybody else have to say to each other, until nobody has anything more.
    pub(crate) fn look_at_documents(&mut self, now: Time) {
        self.documents_see_the_lists(now);
        self.documents_see_the_photos(now);
        loop {
            let orders = self.papers.documenting.take();
            if orders.is_empty() {
                break;
            }
            for order in orders {
                let look = match &order {
                    crate::driver::Order::Fetch { look, .. } => Some(*look),
                    crate::driver::Order::Change { change, .. } => Some(LookNumber(change.0)),
                    _ => None,
                };
                let is_taken = (self.meeting.as_mut()).is_some_and(|its| its.hand_on(order));
                if let (false, Some(look)) = (is_taken, look) {
                    self.papers.documenting.looked(look, None, now.now());
                }
            }
        }
        self.says_what_is_shown(now);
    }

    fn documents_see_the_lists(&mut self, now: Time) {
        let Some(meeting) = &mut self.meeting else {
            return;
        };
        if !meeting.documents_may_differ() {
            return;
        }
        let documenting = &mut self.papers.documenting;
        let computers = meeting.computers_for_chats();
        if !documenting.knows(&computers) {
            documenting.sees(computers, now.now());
        }
        documenting.compares_the_questions(|id| meeting.lists_question(id), now.now());
    }

    /// A photo that is on its way to a chat is shown from the phone's own copy.
    fn documents_see_the_photos(&mut self, now: Time) {
        let Some(doing) = &self.doing else { return };
        let changes = Some(doing.changes_of_messages());
        if self.papers.photos_of == changes {
            return;
        }
        self.papers.photos_of = changes;
        let photos = doing.photos_of_messages().into_iter();
        let photos: BTreeMap<Arc<str>, PathBuf> =
            photos.map(|(sha256, path)| (sha256.into(), path)).collect();
        self.papers.documenting.own_photos_are(photos, now.now());
    }

    /// **The only place that tells the notes which version is on the screen.** It says so for the first one, for each newer one
    /// that takes its place, and when the notes are opened after their document.
    fn says_what_is_shown(&mut self, now: Time) {
        let documenting = &self.papers.documenting;
        let (Some(version), Some(source)) = (documenting.shown_version(), documenting.source())
        else {
            return;
        };
        let doing = self.doing.as_ref();
        let page = doing.and_then(|doing| doing.notes_number().zip(doing.noted_document()));
        let Some((number, _)) = page.filter(|(_, noted)| self.is_it(noted, source)) else {
            return;
        };
        let said = Some((number, version.clone()));
        if self.papers.said == said {
            return;
        }
        self.papers.said = said;
        let ShownVersion { file, is_markdown } = version;
        self.doing(|doing| {
            doing.shows_the_document(ShownText {
                // A finished document is called by its checksum.
                version: file.clone(),
                file,
                is_markdown,
            });
        });
        self.carry(now);
    }

    /// The next batch of the open document, if the app has fetched the last one.
    pub(crate) fn hand_out_the_document(&mut self) -> bool {
        let in_front = self.review_view_is_in_front(&View::Document);
        let papers = &mut self.papers;
        let ready = papers.attachment.as_ref().and_then(|(number, _)| {
            (in_front
                && papers.shown_attachment != Some(*number)
                && papers.documenting.ready_for_a_read() == Some(*number))
            .then_some(*number)
        });
        if ready.is_some() && self.shared.has_room(&View::Document) {
            // A finished batch handed out in the background doesn't count as having shown the document.
            papers.documenting.shows_again();
        }
        let mut showed_attachment = false;
        if papers.documenting.has_news()
            && self.shared.has_room(&View::Document)
            && let Some(news) = papers.documenting.take_news()
        {
            if ready == Some(news.number) {
                papers.shown_attachment = ready;
                showed_attachment = true;
            }
            papers.revision += 1;
            self.shared.tell(Batch {
                view: View::Document,
                revision: papers.revision,
                content: Content::Document(Box::new(news)),
            });
        }
        papers.documenting.rest();
        showed_attachment
    }
}

fn whole_block(computer: ComputerKey, copy: RowCopy) -> Whole {
    let file = if copy.is_a_table {
        "table.txt"
    } else {
        "code.txt"
    };
    Whole {
        name: copy.language.as_deref().map(Into::into),
        computer,
        copy: Arc::new(copy),
        file,
        kind: Kind::Text,
    }
}
