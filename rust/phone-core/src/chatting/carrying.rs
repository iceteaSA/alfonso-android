//! The part of the work loop: carries between the open chat and everybody else.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use chat_outbox::State;
use phone_chat::{FallbackRound, File, FileKey, FileOpens, NextModel, OwnMessage, Zone};
use phone_store::{KeptCards, KeptChat};
use phone_views::{FonsoId, Input, QuestionId, Unsent};

use super::{ChatJob, ChatReport, ChatStored, Chatting, Followed, Renamed, ToDo};
use crate::clock::Time;
use crate::kotlin::{Batch, Content, Note, View};
use crate::pages::{OnChat, OpenChat, OpenTranscript, PageNumber, Unarrived};
use crate::storing::Job;
use crate::work::Work;

/// With this the page of a document reads a file. A computer that doesn't offer it has no files for this phone.
const FILE_READ: &str = "operator.file_read";

/// What the work loop keeps for the chats.
#[derive(Default)]
pub(crate) struct Chatroom {
    /// It's there as soon as the store is open.
    pub chatting: Option<Chatting>,
    /// How the messages stand that haven't left, for the home page.
    unsent: HashMap<FonsoId, Unsent>,
    /// The model of the next message in the open chat, as the features were told last.
    next_model: Option<(FonsoId, Arc<phone_feature::NextModel>)>,
    model_change: Option<(FonsoId, Arc<phone_feature::ModelChangeState>)>,
    /// The questions that were being answered from here when the chats were last told what waits for the person.
    answering: BTreeSet<QuestionId>,
    offers_revision: u64,
    /// Of the last batch of a chat, a step or a search.
    pub(crate) revision: u64,
    /// The Fonsos whose messages were shown anew. For the tests.
    pub news: BTreeSet<FonsoId>,
}

impl Chatroom {
    /// Looks at what the open chat says about its next message, and says whether that's something else than the last time.
    ///
    /// It's asked with each word that a Fonso writes, so it copies nothing as long as nothing is new.
    pub fn looks_at_the_next_model(&mut self) -> bool {
        let new = self.chatting.as_ref().and_then(Chatting::next_model);
        let known = self.next_model.as_ref();
        let is_same = match (new, known) {
            (None, None) => true,
            (Some((fonso, model, stands_in)), Some((of, known))) => {
                fonso == of && is_it(known, model, stands_in)
            }
            _ => false,
        };
        if !is_same {
            self.next_model = new.map(|(fonso, model, stands_in)| {
                (fonso.clone(), Arc::new(for_features(model, stands_in)))
            });
        }
        !is_same
    }

    pub fn next_model(&self) -> Option<&(FonsoId, Arc<phone_feature::NextModel>)> {
        self.next_model.as_ref()
    }

    pub fn looks_at_model_change(&mut self) -> bool {
        let new = self.chatting.as_ref().and_then(Chatting::model_change);
        let is_same = match (&new, &self.model_change) {
            (None, None) => true,
            (Some((fonso, turn, pending)), Some((of, known))) => {
                fonso == &of && *turn == known.turn && *pending == known.pending.as_ref()
            }
            _ => false,
        };
        if !is_same {
            self.model_change = new.map(|(fonso, turn, pending)| {
                (
                    fonso.clone(),
                    Arc::new(phone_feature::ModelChangeState {
                        turn,
                        pending: pending.cloned(),
                    }),
                )
            });
        }
        !is_same
    }

    pub fn model_change(&self) -> Option<&(FonsoId, Arc<phone_feature::ModelChangeState>)> {
        self.model_change.as_ref()
    }
}

fn is_it(
    known: &phone_feature::NextModel,
    model: &NextModel,
    stands_in: Option<&FallbackRound>,
) -> bool {
    let both = known.stands_in.as_ref();
    *known.provider == *model.provider
        && *known.model == *model.model
        && known.variant.as_deref() == model.variant.as_deref()
        && known.default_variant.as_deref() == model.default_variant.as_deref()
        && known.service_tier.as_deref() == model.service_tier.as_deref()
        && both.map(|its| (&*its.requested, &*its.answered))
            == stands_in.map(|its| (&*its.requested, &*its.answered))
}

fn for_features(model: &NextModel, stands_in: Option<&FallbackRound>) -> phone_feature::NextModel {
    let word = |word: &Option<String>| word.as_deref().map(Arc::from);
    phone_feature::NextModel {
        provider: (*model.provider).into(),
        model: (*model.model).into(),
        variant: word(&model.variant),
        default_variant: word(&model.default_variant),
        service_tier: word(&model.service_tier),
        stands_in: stands_in.map(|its| phone_feature::StandIn {
            requested: (*its.requested).into(),
            answered: (*its.answered).into(),
        }),
    }
}

/// A message as the chat shows it.
fn own(unarrived: Unarrived) -> OwnMessage {
    let Unarrived {
        message,
        files,
        progress,
        // The rows of a chat have no place for it yet.
        is_spoken: _,
        is_new,
    } = unarrived;
    // The files go one after the other, and only how far all of them are is known.
    let all: u64 = files.iter().map(|file| file.size).sum();
    let mut left = progress.map(|progress| all.saturating_mul(progress.percent.into()) / 100);
    let files = files.into_iter().map(|file| {
        let sent = left.map(|left| left.min(file.size));
        left = left.zip(sent).map(|(left, sent)| left - sent);
        // Until it has arrived, a photo is opened from the phone's own copy, which the documents know by its checksum.
        let opens = file.mime.starts_with("image/").then(|| {
            Box::new(FileOpens {
                by: FileKey::Checksum(file.sha256),
                name: Some(file.name.clone()),
                mime: Some(file.mime.clone()),
            })
        });
        File {
            name: file.name,
            mime: Some(file.mime),
            bytes: Some(file.size),
            // Kotlin has the photo itself, and so its size.
            size: None,
            sha256: None,
            own: Some(file.id),
            sent,
            opens,
        }
    });
    OwnMessage {
        files: files.collect(),
        // [`Chatting`] knows the computers by the numbers that the chats have for them, and says it.
        went_to: None,
        is_new,
        message,
    }
}

/// What the home page says about these messages. One that the computer has isn't worth a word there.
fn unsent(messages: &[OwnMessage]) -> Option<Unsent> {
    let of = |own: &OwnMessage| match own.message.state {
        State::Stopped { .. } => Some(Unsent::Stopped),
        State::OnItsWay | State::Waiting { .. } => Some(Unsent::Waits),
        State::Taken { .. } => None,
    };
    let all: Vec<Unsent> = messages.iter().filter_map(of).collect();
    let stopped = all.iter().find(|its| **its == Unsent::Stopped);
    stopped.or(all.first()).copied()
}

impl Work {
    /// Whose chat is open, including under a sheet. A work transcript is not the owner's chat.
    pub(crate) fn chat_fonso(&self) -> Option<&FonsoId> {
        self.chats.chatting.as_ref()?.whose_is_open()?.fonso()
    }

    /// A covered chat stays up to date, but its failures and stopped messages haven't been seen.
    pub(crate) fn seen_chat(&self) -> Option<&FonsoId> {
        if self.view == View::Chat && self.counts_as_front() {
            self.chat_fonso()
        } else {
            None
        }
    }

    pub(crate) fn board_beside_chat(&self, view: &View) -> Option<&FonsoId> {
        if self.layout.is_desk() {
            super::covering::board_beside_chat(view, self.layout, self.chat_fonso())
        } else {
            None
        }
    }

    /// Only a chat in front of the person clears its failure; an open board or step doesn't.
    pub(crate) fn look_at_the_failure_in_chat(&mut self, now: Time) {
        let Some(fonso) = self.seen_chat() else {
            return;
        };
        let Some(at) = self
            .meeting
            .as_ref()
            .and_then(|meeting| meeting.unseen_failure(fonso))
        else {
            return;
        };
        let fonso = fonso.clone();
        self.input(Input::SeenFailures(vec![(fonso.clone(), at)]), now);
        self.job(Job::KeepSeenFailure(fonso, at));
    }

    /// Opens the page of a chat. It looks at it already.
    pub(crate) fn opens_a_chat(&mut self, page: OpenChat, number: PageNumber, now: Time) {
        // The chat has to know of the computers before it's opened, or it would begin as if there were none.
        self.look_at_chats(now);
        let messages = self.messages_for(&page.fonso);
        let Some((meeting, chatting)) = self.meeting.as_ref().zip(self.chats.chatting.as_mut())
        else {
            return;
        };
        let chat = meeting.chat_of(&page.fonso).chat;
        let fonso = page.fonso.clone();
        let still_asleep = self
            .doing
            .as_ref()
            .is_some_and(|doing| doing.still_asleep(&fonso));
        chatting.opens(page, number, &chat, messages, now);
        chatting.reports_sleep(&fonso, still_asleep, now);
    }

    /// Opens the transcript of a work. The lists say nothing of it, and nobody has written messages to it.
    pub(crate) fn opens_a_transcript(
        &mut self,
        work: OpenTranscript,
        number: PageNumber,
        now: Time,
    ) {
        self.look_at_chats(now);
        self.chatting(|chatting| chatting.opens_a_work(work, number, now));
    }

    /// The storage has these chats, and these cards for the calls in them.
    pub(crate) fn keeps_chats(
        &mut self,
        kept: Vec<KeptChat>,
        cards: KeptCards,
        levels: Vec<(String, String)>,
        now: Time,
    ) {
        let is_paired = |chat: &KeptChat| {
            let mut computers = self.membership.computers.iter();
            chat.computer
                .as_ref()
                .is_none_or(|key| computers.any(|its| its.key == *key))
        };
        let (kept, strangers): (Vec<_>, Vec<_>) = kept.into_iter().partition(is_paired);
        for chat in strangers {
            // It was unpaired, and the app ended before its chats were deleted.
            self.job(Job::Chat(ChatJob::Forget(chat)));
        }
        let technical = self.features.facts().told.technical;
        let mut chatting = Chatting::new(Zone::Local, self.app_language, kept, levels, technical);
        chatting.finds_cards(cards, now);
        self.chats.chatting = Some(chatting);
    }

    fn messages_for(&self, fonso: &FonsoId) -> Vec<OwnMessage> {
        let messages = self.doing.as_ref().map(|doing| doing.messages_of(fonso));
        let messages = messages.unwrap_or_default().into_iter();
        messages.map(own).collect()
    }

    pub(crate) fn chatting(&mut self, tell: impl FnOnce(&mut Chatting)) {
        if let Some(chatting) = &mut self.chats.chatting {
            tell(chatting);
        }
    }

    pub(crate) fn on_chat(&mut self, page: PageNumber, input: OnChat, now: Time) {
        self.chatting(|chatting| chatting.on_page(page, input, now));
    }

    pub(crate) fn hears_of_a_chat(&mut self, report: ChatReport, now: Time) {
        self.chatting(|chatting| chatting.hears(report, now));
    }

    pub(crate) fn a_chat_was_stored(&mut self, stored: ChatStored, now: Time) {
        // Only the record hears of a trouble here. The person has lost nothing.
        match stored {
            ChatStored::Loaded {
                number,
                ready,
                page,
                error,
            } => {
                if let Some(page) = page {
                    self.job(Job::Chat(ChatJob::WasUsed(page)));
                }
                if let Some(error) = error {
                    self.note(Note::Store(error));
                }
                self.chatting(|chatting| chatting.loaded(number, ready, now));
            }
            ChatStored::CardsRead(stored, error) => {
                if let Some(error) = error {
                    self.note(Note::Store(error));
                }
                self.chatting(|chatting| chatting.cards_were_read(stored, now));
            }
            ChatStored::Failed(error) => self.note(Note::Store(error)),
        }
    }

    /// Carries what the open chat and everybody else have to say to each other, until nobody has anything more.
    ///
    /// A word that a Fonso writes comes through here, too. It finds nothing to do but to look at a few marks.
    pub(crate) fn look_at_chats(&mut self, now: Time) {
        loop {
            self.chats_see_the_lists(now);
            if let Some(chatting) = &mut self.chats.chatting
                && let Some(doing) = &mut self.doing
            {
                if let Some(settled) = doing.take_settled_messages() {
                    chatting.knows_settled(settled, now);
                }
                for (chat, previous, replacement) in doing.take_retry_reads() {
                    chatting.read_retry(chat, previous, replacement, now);
                }
            }
            let news = self
                .doing
                .as_mut()
                .map(|doing| doing.take_news_of_messages());
            let news = news.unwrap_or_default();
            for fonso in &news {
                self.has_other_messages(fonso, now);
            }
            // Publish the replacement before forgetting which two ids share one row. Otherwise the
            // list briefly goes back to the original id after the computer has shown the replacement.
            if let Some(chatting) = &mut self.chats.chatting
                && let Some(doing) = &mut self.doing
                && let Some(pairs) = doing.take_retry_pairs()
            {
                chatting.retry_pairs(pairs, now);
            }
            let retry_offers_changed = self.sync_chat_retry_offers(now);
            let list = self.chats.chatting.as_mut();
            let list = list.map(|chatting| chatting.take()).unwrap_or_default();
            if list.is_empty() && news.is_empty() && !retry_offers_changed {
                break;
            }
            self.chats.news.extend(news);
            for to_do in list {
                self.does_for_a_chat(to_do, now);
            }
            self.carry(now);
        }
    }

    fn sync_chat_retry_offers(&mut self, now: Time) -> bool {
        let chatting = self.chats.chatting.as_ref();
        self.doing.as_mut().is_some_and(|doing| {
            doing.sync_retry_offers(
                || chatting.into_iter().flat_map(Chatting::retry_offers),
                now.now(),
            )
        })
    }

    fn chats_see_the_lists(&mut self, now: Time) {
        let Some((meeting, chatting)) = self.meeting.as_mut().zip(self.chats.chatting.as_mut())
        else {
            return;
        };
        let answering = self.doing.as_ref().map(|doing| doing.answering());
        let answering = answering.unwrap_or_default();
        let is_answering_others = answering != self.chats.answering;
        let offers_revision = self.features.offers_revision();
        if !meeting.chats_may_differ()
            && !chatting.wants_a_look()
            && !is_answering_others
            && self.chats.offers_revision == offers_revision
        {
            return;
        }
        let chats: Vec<Followed> = (chatting.followed().into_iter())
            .map(|fonso| Followed {
                chat: meeting.chat_of(&fonso).chat,
                repository: meeting.repository_of(&fonso),
                works: meeting.works_of(&fonso),
                fonso,
            })
            .collect();
        let names = Renamed {
            names: meeting.names_of(chatting.named()),
            called: meeting.who_is_called(chatting.called()),
            all: meeting.all_fonsos(),
        };
        let mut computers = meeting.computers_for_chats();
        for its in &mut computers {
            if let Some(session) = its.session {
                let offers = self.features.offered_in(Some(session.0)).offers;
                let occipital = phone_wire::services::OCCIPITAL;
                its.retry_offered = [chat_outbox::RETRY_UNSENT, chat_outbox::ENQUEUE]
                    .into_iter()
                    .all(|op| offers.of(occipital, op) == phone_feature::Offer::Yes);
                let prefrontal = phone_wire::services::PREFRONTAL;
                its.files.offers = offers.of(prefrontal, FILE_READ) == phone_feature::Offer::Yes;
                its.files.answers = its.answers;
            }
        }
        chatting.sees(computers, &chats, names, now);
        let admission = chatting
            .whose_is_open()
            .and_then(super::Whose::fonso)
            .and_then(|id| meeting.admission(id, self.features.facts(), chatting.chats.language()));
        chatting.chats.admission(admission);
        self.chats.offers_revision = offers_revision;
        // The computer takes a question out of its list while its reply to our answer is still travelling. As long as nobody knows here that
        // the answer has arrived, the question counts as waiting, or its row would read how it ended before the page knows it.
        let waits = |id: &str| answering.contains(&id.into()) || meeting.lists_question(id);
        chatting.compares_the_questions(waits, meeting.computers_with_questions(), now);
        self.chats.answering = answering;
    }

    fn has_other_messages(&mut self, fonso: &FonsoId, now: Time) {
        let messages = self.messages_for(fonso);
        let before = self.chats.unsent.get(fonso).copied();
        let unsent = unsent(&messages);
        if before != unsent {
            match unsent {
                Some(unsent) => self.chats.unsent.insert(fonso.clone(), unsent),
                None => self.chats.unsent.remove(fonso),
            };
            self.input(Input::Unsent(self.chats.unsent.clone()), now);
        }
        let still_asleep = self
            .doing
            .as_ref()
            .is_some_and(|doing| doing.still_asleep(fonso));
        self.chatting(|chatting| {
            chatting.has_messages(fonso, messages, now);
            chatting.reports_sleep(fonso, still_asleep, now);
        });
    }

    fn does_for_a_chat(&mut self, to_do: ToDo, now: Time) {
        match to_do {
            ToDo::Order(order) => self.order(order),
            ToDo::Change(change) => self.doing(|doing| doing.chat_changes(change)),
            ToDo::Job(job) => self.job(job),
            ToDo::Sign(sign) => {
                if let Some(meeting) = &mut self.meeting {
                    meeting.hears_from_a_chat(sign, now.now());
                }
            }
            ToDo::Shows(shows) => self.doing(|doing| doing.chat_shows(shows, now.now())),
            ToDo::GivesBack(chat, is_offered) => {
                self.doing(|doing| doing.chat_gives_back(chat, is_offered, now.now()));
            }
            ToDo::Takes(fonso, steer) => self.doing(|doing| doing.chat_takes(&fonso, steer)),
            ToDo::AnswersWith(fonso, model) => {
                self.doing(|doing| doing.chat_answers_with(&fonso, model, now.now()));
            }
            ToDo::Write(text) => self.writes_a_text(text, now),
            ToDo::ReadWorks(fonso) => {
                if let Some(meeting) = &mut self.meeting {
                    meeting.reads_the_works_of(&fonso, now.now());
                }
            }
        }
    }

    /// The next batches of the open chat and of what lies over it, of each if the app has fetched the last one.
    pub(crate) fn hand_out_the_chat(&mut self) {
        self.hand_out_what_is_over_the_chat();
        let Some(chatting) = &mut self.chats.chatting else {
            return;
        };
        let has_room = self.shared.has_room(&View::Chat);
        if has_room {
            chatting.check_refusal_names(self.features.facts());
            chatting.approval_glances(self.meeting.as_ref());
        }
        if has_room
            && chatting.has_news()
            && let Some((number, mut batch)) = chatting.batch()
        {
            batch.facts.trouble = chatting.words_for_refusal(self.features.facts());
            self.chats.revision += 1;
            self.shared.tell(Batch {
                view: View::Chat,
                revision: self.chats.revision,
                content: Content::Chat(number, Box::new(batch)),
            });
        }
        self.hand_out_the_faces();
        // The batches of this turn can have brought rows with pictures.
        if self.pictures_follow(self.ran) {
            self.look_at_documents(self.ran);
            self.pictures_follow(self.ran);
        }
        self.hand_out_the_pictures();
    }

    /// How the Fonsos look that are named in the rows. After a whole page the list comes once more.
    fn hand_out_the_faces(&mut self) {
        let Some((chatting, meeting)) = self.chats.chatting.as_mut().zip(self.meeting.as_ref())
        else {
            return;
        };
        if let Some(number) = chatting.open.as_ref().map(|(_, number)| *number)
            && chatting.has_news_of_faces(meeting)
            && self.shared.has_room(&View::Chat)
        {
            self.chats.revision += 1;
            self.shared.tell(Batch {
                view: View::Chat,
                revision: self.chats.revision,
                content: Content::ChatFaces(number, chatting.take_faces(meeting)),
            });
        }
    }

    /// How the pictures of rows look now. When a batch of the chat has just gone out, they come right after it.
    fn hand_out_the_pictures(&mut self) {
        let Some(chatting) = &mut self.chats.chatting else {
            return;
        };
        let has_news_of_the_step = chatting.near.has_news_of_the_step();
        if let Some(number) = chatting.open.as_ref().map(|(_, number)| *number)
            && chatting.near.has_news_of_rows()
            && self.shared.has_room(&View::Chat)
        {
            self.chats.revision += 1;
            self.shared.tell(Batch {
                view: View::Chat,
                revision: self.chats.revision,
                content: Content::ChatPictures(number, chatting.near.take_news_of_rows()),
            });
        }
        if has_news_of_the_step {
            self.hand_out_what_is_over_the_chat();
        }
        self.hand_out_the_links();
    }

    /// What the links of rows open now. They come after the rows that they stand in.
    fn hand_out_the_links(&mut self) {
        let Some(chatting) = &mut self.chats.chatting else {
            return;
        };
        if let Some(number) = chatting.open.as_ref().map(|(_, number)| *number)
            && chatting.near.has_news_of_links()
            && self.shared.has_room(&View::Chat)
            && let Some(links) = chatting.near.take_news_of_links()
        {
            self.chats.revision += 1;
            self.shared.tell(Batch {
                view: View::Chat,
                revision: self.chats.revision,
                content: Content::ChatLinks(number, links),
            });
        }
    }
}
