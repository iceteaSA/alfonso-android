//! The two pages that lie over an open chat, or under it: one step of its work, and the search in it.
//!
//! [`phone_chat`] decides everything about them, and asks for it through the same orders as for the chat. Here is what is left:
//! which lines of a long text the screen gets, that a tap of a page that is gone does nothing, and the way of a whole text into a
//! file. Which page stays open under which one stands in [`covering`](super::covering).
//!
//! | From | To | In |
//! |---|---|---|
//! | the person opens a step or the search | chat `Step`, `Search` | [`opens_step`](Chatting::opens_step), [`opens_search`](Chatting::opens_search) |
//! | the person does something there | chat, or the lines from it | [`on_step`](Chatting::on_step), [`on_search`](Chatting::on_search) |
//! | they go to a hit | chat `LookFor`. The search rests under the chat | [`on_search`](Chatting::on_search) |
//! | another page is shown | chat `Covered`, `Left` | [`shows`](Chatting::shows) |
//! | "Share" | the thread that reads documents, which writes the file | [`text_was_written`](Chatting::text_was_written) |

mod search;
mod step;

use phone_chat::{Copied, Event, Goal, Hit, PageId, SearchAct, Step, StepAct, StepLines};
use phone_feature::{Facts, causes::Quoted};

use phone_views::{Face, FonsoId};
use sentences::{Language, Sentence};

use super::covering::{Stays, stays_under};
use super::{Chatting, ToDo};
use crate::clock::Time;
use crate::documents::{CopyIs, IsOver, PictureShows, RowsFrom, TextNumber, WriteText};
use crate::kotlin::{Batch, Content, Layout, Refused, View};
use crate::meeting::Meeting;
use crate::pages::{OpenStep, PageNumber};
use crate::work::Work;

use self::search::SearchPage;
use self::step::StepPage;

/// What the person does on the page of a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnStep {
    /// The arrow to the next call.
    Next,
    /// The arrow to the call before this one.
    Before,
    /// "Try again".
    Again,
    /// The screen needs these lines of a text. **Asking for a text that the page doesn't have any more does nothing:** the page has
    /// said by then what stands in its place.
    Lines {
        /// The text, by [`Text::number`](phone_chat::Text::number).
        text: TextNumber,
        /// Which ones.
        from: RowsFrom,
    },
    /// Whether the end of the output is on the screen. While it is, the newest lines of a running command come by themselves. A page
    /// begins with them, so it's only to be said when the person scrolls away from there and when they come back.
    Follows(bool),
    /// "Copy". The text comes in [`StepNews::copied`].
    Copy(TextNumber),
    /// "Share". The file comes in [`StepNews::file`].
    Share(TextNumber),
}

/// What the person does in the search.
#[derive(Clone, PartialEq, Eq)]
pub enum OnSearch {
    /// The field says something else now. To be said with each letter: when the question goes out is decided here.
    Types(String),
    /// "More results".
    More,
    /// "Try again".
    Again,
    /// A tap on the hit with this [`message`](phone_chat::Hit::message). The chat is shown at the message, on [`View::Chat`], and
    /// the search stays under it: [`Kind::Show`](crate::Kind::Show) with [`View::Search`] brings it back as it was.
    GoTo(String),
}

/// Without the words.
impl std::fmt::Debug for OnSearch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Types(_) => "Types(..)",
            Self::More => "More",
            Self::Again => "Again",
            Self::GoTo(_) => "GoTo(..)",
        })
    }
}

/// The content of [`View::Step`](crate::View::Step).
///
/// Everything in it is always there as a whole, except [`lines`](Self::lines), which has only those that are new, and
/// [`copied`](Self::copied), which comes once.
#[derive(Clone, Debug, PartialEq)]
pub struct StepNews {
    /// Each input on this page gives it back.
    pub number: PageNumber,
    /// The first batch of the page, and the first one after the screen has lost it. The screen has no line of any text then.
    pub is_whole: bool,
    /// The step. Its long texts are never in it, only how many lines each has. A text keeps its
    /// [`number`](phone_chat::Text::number) as long as its lines do. **With another number all lines of before are gone,** and the
    /// first ones that are needed stand in [`lines`](Self::lines) already.
    pub step: Step,
    /// How the pictures that the call has returned look now, in the order of [`Step::pictures`](phone_chat::Step::pictures). It's
    /// empty until they were asked for. [`PictureShows::opens`] is what a tap opens, as an
    /// [`OpenDocument::Named`](crate::OpenDocument::Named).
    pub pictures: Vec<PictureShows>,
    /// How the Fonsos look that the page of the tool's maker shows ([`Step::fonsos`](phone_chat::Step::fonsos)), all of them.
    pub faces: Vec<(FonsoId, Face)>,
    /// Lines that are new, or that go on now. Each takes the place of the one with the same number.
    pub lines: Vec<TextLines>,
    /// What the person copies, for the clipboard.
    pub copied: Option<Copied>,
    /// The file with a whole text, for another app, since one was last asked for. An output that is still being printed is in it as
    /// far as it was held then.
    pub file: CopyIs,
}

/// Some lines of one text of a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLines {
    /// The text.
    pub text: TextNumber,
    /// The lines.
    pub lines: StepLines,
}

/// The content of [`View::Search`](crate::View::Search).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchNews {
    /// Each input on this page gives it back.
    pub number: PageNumber,
    /// The hits take the place of all that the screen has. Otherwise they come below those.
    pub is_whole: bool,
    /// How the search stands.
    pub state: phone_chat::Finding,
    /// The hits, or those that are new.
    pub hits: Vec<std::sync::Arc<Hit>>,
    /// "More results" can stand there.
    pub has_more: bool,
    /// What to say when some older messages couldn't be searched.
    pub gap: Option<SearchGapWords>,
}

/// A quiet note about what the search couldn't reach, never a retry prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchGapWords {
    /// The shared catalog has a sentence for the service's reason.
    Explained(Sentence),
    /// Only the service has words for the reason.
    Quoted(Quoted),
    /// The service didn't give a readable reason.
    Unexplained,
}

/// What is open over the chat, and under it.
#[derive(Default)]
pub(super) struct Behind {
    pub step: Option<StepPage>,
    pub search: Option<SearchPage>,
    /// Something lies over the chat, and it knows.
    is_covered: bool,
}

impl Chatting {
    /// The chat that is open, if it's this opening.
    fn opening(&self, number: PageNumber) -> Option<PageId> {
        let open = self.open.as_ref().filter(|(_, its)| *its == number);
        open.map(|(page, _)| page.clone())
    }

    /// Opens the page of a call. Says whether there is one: the chat can be gone, or not have the call any more.
    pub fn opens_step(&mut self, step: OpenStep, number: PageNumber, now: Time) -> bool {
        if self.opening(step.chat).is_none() {
            return false;
        }
        self.closes_step(now);
        self.tell(Event::Step(StepAct::Open { call: step.call }), now);
        if self.chats.is_step_open() {
            self.behind.step = Some(StepPage::new(number));
        }
        self.behind.step.is_some()
    }

    /// Opens the search in the chat. Says whether there is one: a chat has to be there first.
    pub fn opens_search(&mut self, chat: PageNumber, number: PageNumber, now: Time) -> bool {
        let Some(page) = self.opening(chat) else {
            return false;
        };
        self.closes_search(now);
        self.tell(Event::Search(SearchAct::Open(page)), now);
        if self.chats.is_search_open() {
            self.behind.search = Some(SearchPage::new(number));
        }
        self.behind.search.is_some()
    }

    fn closes_step(&mut self, now: Time) -> bool {
        let was_open = self.behind.step.take().is_some();
        self.near.step_is(None);
        self.faces.step_names(Default::default());
        if was_open {
            self.tell(Event::Step(StepAct::Closed), now);
        }
        was_open
    }

    pub(super) fn closes_search(&mut self, now: Time) -> bool {
        let was_open = self.behind.search.take().is_some();
        if was_open {
            self.tell(Event::Search(SearchAct::Closed), now);
        }
        was_open
    }

    /// The person has gone from the search to a hit, and looks at the chat there.
    pub(super) fn is_at_a_hit(&self) -> bool {
        self.behind.search.as_ref().is_some_and(|its| its.at_a_hit)
    }

    /// The person looks at this page now. Gives the views of what is closed by it.
    pub fn shows(&mut self, view: &View, layout: Layout, now: Time) -> Vec<View> {
        if self.open.is_none() {
            return Vec::new();
        }
        let fonso = layout
            .is_desk()
            .then(|| self.whose_is_open()?.fonso())
            .flatten();
        let Stays { chat, search, step } = stays_under(view, layout, fonso, self.is_at_a_hit());
        if !chat {
            self.leaves(now);
            return vec![View::Chat, View::Step, View::Search];
        }
        let mut closed = Vec::new();
        if !step && self.closes_step(now) {
            closed.push(View::Step);
        }
        if !search && self.closes_search(now) {
            closed.push(View::Search);
        }
        if let Some(search) = &mut self.behind.search {
            let is_covered = *view != View::Search;
            search.at_a_hit &= is_covered;
            if std::mem::replace(&mut search.is_covered, is_covered) != is_covered {
                self.tell(Event::Search(SearchAct::Covered(is_covered)), now);
            }
        }
        let is_covered = *view != View::Chat;
        if std::mem::replace(&mut self.behind.is_covered, is_covered) != is_covered {
            self.tell(Event::Covered(is_covered), now);
        }
        closed
    }

    pub fn on_step(&mut self, number: PageNumber, input: OnStep, now: Time) {
        let Some(step) = self.behind.step.as_mut().filter(|its| its.number == number) else {
            return;
        };
        let act = match input {
            OnStep::Next => StepAct::Next,
            OnStep::Before => StepAct::Before,
            OnStep::Again => StepAct::Again,
            OnStep::Lines { text, from } => return step.asks(text, from),
            OnStep::Follows(follows) => return step.follows(follows),
            OnStep::Copy(text) => return step.copies(text, &self.chats),
            OnStep::Share(text) => {
                if let Some(write) = step.shares(text, &self.chats) {
                    self.list.push(ToDo::Write(write));
                }
                return;
            }
        };
        self.tell(Event::Step(act), now);
    }

    /// Says whether the chat has to be shown now, because the person goes to a hit.
    pub fn on_search(&mut self, number: PageNumber, input: OnSearch, now: Time) -> bool {
        let Some(search) = self
            .behind
            .search
            .as_mut()
            .filter(|its| its.number == number)
        else {
            return false;
        };
        let act = match input {
            OnSearch::Types(words) => SearchAct::Types(words),
            OnSearch::More => SearchAct::More,
            OnSearch::Again => SearchAct::Again,
            OnSearch::GoTo(message) => {
                search.at_a_hit = true;
                if let Some((page, _)) = self.open.clone() {
                    let sent = None;
                    self.tell(
                        Event::LookFor {
                            page,
                            goal: Goal::Message { message },
                            sent,
                        },
                        now,
                    );
                }
                return true;
            }
        };
        self.tell(Event::Search(act), now);
        false
    }

    /// The file for another app is there, or couldn't be written.
    pub fn text_was_written(&mut self, page: PageNumber, which: &IsOver, is: CopyIs) {
        let step = self.behind.step.as_mut();
        if let Some(step) = step.filter(|its| its.number == page) {
            step.was_written(which, is);
        }
    }

    // The pages

    pub fn step_has_news(&self, meeting: &Meeting) -> bool {
        let step = self.behind.step.as_ref();
        step.is_some_and(|step| {
            step.has_news(&self.chats)
                || self.near.has_news_of_the_step()
                || self.step_has_news_of_faces(meeting)
        })
    }

    pub fn take_step(&mut self, meeting: &Meeting) -> Option<StepNews> {
        let has_pictures = self.near.has_news_of_the_step() || self.step_has_news_of_faces(meeting);
        let step = self.behind.step.as_mut()?;
        let mut news = step.take(&mut self.chats, has_pictures)?;
        let pictures = news.step.pictures.as_slice();
        self.near.step_is(Some((&news.step.call, pictures)));
        news.pictures = self.near.take_step();
        self.faces.step_names(news.step.fonsos.clone());
        news.faces = self.take_faces_of_the_step(meeting);
        Some(news)
    }

    pub fn search_has_news(&self, language: Language) -> bool {
        let search = self.behind.search.as_ref();
        search.is_some_and(|search| search.has_news(&self.chats, language))
    }

    pub fn take_search(&mut self, facts: &Facts, language: Language) -> Option<SearchNews> {
        self.behind
            .search
            .as_mut()?
            .take(&mut self.chats, facts, language)
    }

    /// The screen has lost the page of the step.
    pub fn step_starts_over(&mut self) {
        if let Some(step) = &mut self.behind.step {
            step.starts_over();
        }
    }

    /// The screen has lost the search.
    pub fn search_starts_over(&mut self) {
        if let Some(search) = &mut self.behind.search {
            search.starts_over();
        }
    }

    /// Where the files of this page lie, if it's the open chat or something that lies over it.
    pub fn chat_with_files(&self, page: PageNumber) -> Option<phone_documents::Chat> {
        let is_step = (self.behind.step.as_ref()).is_some_and(|step| step.number == page);
        if !is_step && self.opening(page).is_none() {
            return None;
        }
        let at = self.chats.drawn_at()?;
        Some(phone_documents::Chat {
            computer: self.key(at.computer?)?,
            harness: at.harness.into(),
            session: at.session.into(),
        })
    }

    /// The same for a file that the page of a call names. `None` also when the chat is on another computer than the call was: the same path
    /// is another file there.
    pub fn chat_with_file(
        &self,
        page: PageNumber,
        file: &phone_chat::phone_display::CallFile,
    ) -> Option<phone_documents::Chat> {
        let chat = self.chat_with_files(page)?;
        let its = self.computers.iter().find(|its| its.key == chat.computer)?;
        (its.files.computer.as_deref() == Some(&*file.computer)).then_some(chat)
    }

    /// For the tests: how many bytes of texts are held for the open step.
    pub fn held_for_the_step(&self) -> usize {
        self.chats.step_work()
    }
}

impl Work {
    pub(crate) fn opens_a_step(&mut self, step: OpenStep, now: Time) -> Result<(), Refused> {
        let opens = |chatting: &mut Chatting, number| chatting.opens_step(step, number, now);
        self.opens_over_the_chat(View::Step, opens, now)
    }

    pub(crate) fn opens_the_search(&mut self, chat: PageNumber, now: Time) -> Result<(), Refused> {
        let opens = |chatting: &mut Chatting, number| chatting.opens_search(chat, number, now);
        self.opens_over_the_chat(View::Search, opens, now)
    }

    fn opens_over_the_chat(
        &mut self,
        view: View,
        opens: impl FnOnce(&mut Chatting, PageNumber) -> bool,
        now: Time,
    ) -> Result<(), Refused> {
        let both = self.doing.as_mut().zip(self.chats.chatting.as_mut());
        let Some((doing, chatting)) = both else {
            return Err(Refused::Gone);
        };
        if !opens(chatting, doing.number_for_a_page()) {
            return Err(Refused::Gone);
        }
        doing.closes(now.now());
        self.closes_the_document(now);
        // A batch that the app hasn't fetched yet is of the page that was open before.
        self.shared.forget(&view);
        self.looks_at(view, now);
        Ok(())
    }

    pub(crate) fn on_step(&mut self, page: PageNumber, input: OnStep, now: Time) {
        self.chatting(|chatting| chatting.on_step(page, input, now));
    }

    pub(crate) fn on_search(&mut self, page: PageNumber, input: OnSearch, now: Time) {
        let chatting = self.chats.chatting.as_mut();
        if chatting.is_some_and(|chatting| chatting.on_search(page, input, now)) {
            self.looks_at(View::Chat, now);
        }
    }

    /// Has a text written into a file, which another app gets.
    pub(super) fn writes_a_text(&mut self, text: WriteText, now: Time) {
        self.papers.documenting.writes_a_text(text, now.now());
    }

    /// The next batches of a step and of the search, if the app has fetched the last ones.
    pub(super) fn hand_out_what_is_over_the_chat(&mut self) {
        let Some((chatting, meeting)) = self.chats.chatting.as_mut().zip(self.meeting.as_ref())
        else {
            return;
        };
        let mut tell = |view, content| {
            self.chats.revision += 1;
            self.shared.tell(Batch {
                view,
                revision: self.chats.revision,
                content,
            });
        };
        if chatting.step_has_news(meeting)
            && self.shared.has_room(&View::Step)
            && let Some(news) = chatting.take_step(meeting)
        {
            tell(View::Step, Content::Step(Box::new(news)));
        }
        if chatting.search_has_news(self.app_language)
            && self.shared.has_room(&View::Search)
            && let Some(news) = chatting.take_search(self.features.facts(), self.app_language)
        {
            tell(View::Search, Content::Search(Box::new(news)));
        }
    }
}
