//! The way in for what is typed and tapped on an open page, and the way out for the pages themselves.

use std::sync::Arc;

use phone_question::Event;
use phone_store::{KeptHire, SignedRecords, VaultAnswer};
use phone_views::{ApprovalKey, ComputerKey, NeedsKey, Now};

use super::{Do, Doing};
use crate::app::AppFacts;
use crate::kotlin::{Batch, CommandId, Content, End, Refused, View};
use crate::pages::{
    MayHaveRun, OnApproval, OnQuestion, OpenPage, PageInput, PageNumber, RoomsFacts, Waits,
};

/// What the page `App` gets from here.
#[derive(Default)]
pub(crate) struct AboutTheApp {
    pub untold: Vec<MayHaveRun>,
    /// The mark of an approval whose card is just being read. Its page has the first word about it.
    pub waits_for_a_card: Option<u32>,
    pub waits: Option<Waits>,
    pub settled: Vec<NeedsKey>,
    pub done: Vec<(ComputerKey, phone_changes::Owed)>,
    pub has_news: bool,
}

impl AboutTheApp {
    /// Writes it into the facts of the page.
    pub fn write(&self, facts: &mut AppFacts) {
        let is_held_back = |it: &&MayHaveRun| {
            it.kind == phone_changes::Kind::Approve
                && self.waits_for_a_card == Some(super::approvals::mark_in(it.id))
        };
        let untold = self.untold.iter().filter(|it| !is_held_back(it));
        facts.untold = untold.cloned().collect();
        facts.waits.clone_from(&self.waits);
        facts.settled.clone_from(&self.settled);
        facts.done.clone_from(&self.done);
    }
}

impl Doing {
    /// The keys are open. A page whose half-written words are sealed can be opened now.
    ///
    /// `yeses` are those that the last core had on their way to a vault, `records` what it had on its way from the page of the
    /// permissions, and `hires` every hire whose key is still needed.
    pub fn unlocked(
        &mut self,
        yeses: Vec<VaultAnswer>,
        records: Vec<SignedRecords>,
        hires: Vec<KeptHire>,
        now: Now,
    ) {
        self.yeses_were_found(yeses, now);
        self.records_were_found(records, now);
        self.hires_were_found(hires, now);
        self.questions_are_unlocked();
    }

    /// Opens a page, and closes the one that was open. `Err` if there's nothing to open.
    pub fn opens(&mut self, page: OpenPage, now: Now) -> Result<(), Refused> {
        self.closes(now);
        let number: PageNumber = self.ids.next();
        match page {
            OpenPage::Question { question, sender } => {
                self.opens_question(question, sender, number, now);
                Ok(())
            }
            OpenPage::Approval(key) => self.opens_approval(key, number, now),
            OpenPage::Notes(notes) => self.opens_notes(notes, number, now),
            // They're opened in `devices`, `chatting`, `documents` and the other half of the loop, and only close what was open
            // here.
            OpenPage::Card(_)
            | OpenPage::SetupRequest(_)
            | OpenPage::Chat(_)
            | OpenPage::Transcript(_)
            | OpenPage::Document(_)
            | OpenPage::Step(_)
            | OpenPage::Search(_)
            | OpenPage::Permissions(_) => Ok(()),
        }
    }

    /// The number of a page that is opened in the other half of the loop. They all come from one place, so none comes twice.
    pub fn number_for_a_page(&mut self) -> PageNumber {
        self.ids.next()
    }

    /// The person has left the page of a question or an approval. What is under way goes on.
    pub fn closes(&mut self, now: Now) {
        self.closes_question(now);
        self.closes_approval(now);
        self.closes_notes(now);
    }

    /// The person has done something on a page. An input for another opening than the present one does nothing: it was made
    /// on what the screen still showed.
    pub fn on_page(&mut self, page: PageNumber, input: PageInput, now: Now) {
        match input {
            PageInput::Question(input) if self.questions.number() == Some(page) => {
                self.on_question(event_of(input), now);
            }
            PageInput::Approval(input) if self.approvals.number() == Some(page) => match input {
                OnApproval::Tap(tap) => self.tell_approval(phone_approval::Event::Tap(tap), now),
                OnApproval::FieldChanged { version, bytes } => {
                    self.tell_approval(phone_approval::Event::FieldChanged { version, bytes }, now);
                }
                OnApproval::Send(tap, value) => {
                    self.submit_approval(tap, value, now);
                }
                OnApproval::Pick {
                    version,
                    section,
                    thing,
                    on,
                } => {
                    let pick = phone_approval::Event::Pick {
                        version,
                        section,
                        thing,
                        on,
                    };
                    self.tell_approval(pick, now);
                }
                OnApproval::Allow(allow) => {
                    self.tell_approval(phone_approval::Event::Allow(allow), now);
                }
                OnApproval::Switch { version, thing, on } => {
                    let switch = phone_approval::Event::Switch { version, thing, on };
                    self.tell_approval(switch, now);
                }
                OnApproval::Length { version, length } => {
                    let chosen = phone_approval::Event::Length { version, length };
                    self.tell_approval(chosen, now);
                }
                OnApproval::Worktrees { version, on } => {
                    self.tell_approval(phone_approval::Event::Worktrees { version, on }, now);
                }
                OnApproval::TextWasRead(text) => {
                    self.tell_approval(phone_approval::Event::TextWasRead(text), now);
                }
                OnApproval::RowsWereRead(rows) => {
                    self.tell_approval(phone_approval::Event::RowsWereRead(rows), now);
                }
                OnApproval::LookAgain => self.looks_at_the_card_again(now),
                OnApproval::ChooseFolder { version, option } => {
                    self.tell_approval(
                        phone_approval::Event::ChooseFolder { version, option },
                        now,
                    );
                }
            },
            PageInput::Notes(input) if self.notes_number() == Some(page) => {
                self.on_notes(input, now);
            }
            PageInput::Approval(OnApproval::Send(_, value)) => drop(value.take()),
            // A card of the account belongs to no computer, see `devices`, a chat is in `chatting`, its commands in `commanding`, and a document in
            // `documents`.
            // The permissions are in the other half of the loop.
            PageInput::Question(_)
            | PageInput::Approval(_)
            | PageInput::Notes(_)
            | PageInput::Card(_)
            | PageInput::Chat(_)
            | PageInput::Commands(_)
            | PageInput::Document(_)
            | PageInput::Step(_)
            | PageInput::Search(_)
            | PageInput::Permissions(_) => {}
        }
    }

    /// The change of settings whose page is open.
    pub fn open_settings(&self) -> Option<&ApprovalKey> {
        self.approvals.open_settings()
    }

    pub fn has_news(&self, view: &View) -> bool {
        match view {
            View::Question => self.questions.has_news && self.questions.page().is_some(),
            View::Approval => self.approvals.has_news && self.approvals.page().is_some(),
            View::Rooms => self.posts.has_news,
            View::Notes => self.has_news_of_notes(),
            View::Version => self.has_news_of_a_version(),
            // The other half has them.
            _ => false,
        }
    }

    /// The page as it is now, whole.
    pub fn take_page(&mut self, view: View, revision: u64) -> Option<Batch> {
        let content = match view {
            View::Question => {
                self.questions.has_news = false;
                let number = self.questions.number()?;
                let (_, question) = self.questions.open_machine()?;
                let (page, shown) = question.page_with_review_news(
                    self.questions.review_seen.as_deref(),
                    self.language,
                    self.shown_question_review(),
                );
                if self.questions.review_page_in_front {
                    self.questions.shown_review = shown.map(|review| (number, review));
                }
                Content::Question(number, Box::new(page))
            }
            View::Approval => {
                self.approvals.has_news = false;
                let number = self.approvals.number()?;
                let reading = self.approvals.reading()?;
                let words =
                    Box::new(self.with_approval_words(|app| approval_words::page(&reading, app)));
                let (page, face) = (
                    Box::new(reading.page().clone()),
                    self.approvals.face.clone(),
                );
                let vault_hold = self.vault_hold_words(&page);
                Content::Approval {
                    number,
                    opened: self.approvals.opened()?.clone(),
                    page,
                    words,
                    vault_hold,
                    face,
                    text: self.approvals.take_text(),
                    computer_refuses_phone: self.approvals.computer_refuses_phone(),
                }
            }
            View::Notes => Content::Notes(Box::new(self.takes_notes()?)),
            View::Version => Content::Version(Box::new(self.takes_version()?)),
            _ => return None,
        };
        Some(Batch {
            view,
            revision,
            content,
        })
    }

    /// The posts, for the page with the rooms.
    pub fn take_posts(
        &mut self,
        words: &phone_feature::causes::outbox::Words,
        room_title: impl Fn(&phone_views::RoomId) -> Option<std::sync::Arc<str>>,
    ) -> RoomsFacts {
        self.posts.has_news = false;
        RoomsFacts {
            posts: self
                .posts
                .in_rooms()
                .iter()
                .filter_map(|post| phone_views::RoomPost::of(post, words, &room_title))
                .collect(),
            unreadable: self.posts.unreadable.clone(),
        }
    }

    /// The screen has lost this page.
    pub fn start_over(&mut self, view: &View) {
        match view {
            View::Question => self.questions.has_news = true,
            View::Approval => self.approvals.starts_over(),
            View::Rooms => self.posts.has_news = true,
            View::Notes => self.notes_start_over(),
            View::Version => self.version_starts_over(),
            _ => {}
        }
    }

    /// What the page `App` has to say, if it's news.
    pub fn take_app_news(&mut self) -> Option<&AboutTheApp> {
        std::mem::take(&mut self.app.has_news).then_some(&self.app)
    }

    pub(super) fn reply(&mut self, id: CommandId, end: End) {
        self.act(Do::Reply(id, end));
    }

    /// There's a new session with a computer.
    pub(super) fn computer_is_back(&mut self, key: &ComputerKey, now: Now) {
        if self.approvals.wanted().as_ref() == Some(key) {
            self.looks_at_the_card_again(now);
        }
    }
}

fn event_of(input: OnQuestion) -> Event {
    match input {
        OnQuestion::Typed {
            field,
            number,
            text,
        } => Event::Typed {
            field,
            number,
            text,
        },
        OnQuestion::Chose { question, option } => Event::Chose { question, option },
        OnQuestion::Ticked {
            question,
            option,
            on,
        } => Event::Ticked {
            question,
            option,
            on,
        },
        OnQuestion::OwnWords { question, on } => Event::OwnWords { question, on },
        OnQuestion::Stepped { question, up } => Event::Stepped { question, up },
        OnQuestion::Send { page } => Event::Send { page },
        OnQuestion::SendWords { page } => Event::SendWords { page },
        OnQuestion::Approve { page } => Event::Approve { page },
        OnQuestion::Decline { page } => Event::Decline { page },
        OnQuestion::AskBack { page } => Event::AskBack { page },
        OnQuestion::Keep => Event::Keep,
        OnQuestion::TakeBack => Event::TakeBack,
        OnQuestion::Again {
            page,
            action,
            confirm,
        } => Event::Again {
            page,
            action,
            confirm,
        },
        OnQuestion::CancelAgain { page } => Event::CancelAgain { page },
        OnQuestion::Dismiss { page } => Event::Dismiss { page },
        OnQuestion::Recall => Event::Recall,
        OnQuestion::DeleteWords { page } => Event::DeleteWords { page },
        OnQuestion::WithoutNotes => Event::WithoutNotes,
        OnQuestion::TryNow => Event::TryNow,
    }
}

/// The words of a post are shared with the outbox and not copied.
pub(super) type Text = Arc<str>;
