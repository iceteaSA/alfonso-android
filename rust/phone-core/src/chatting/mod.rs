//! The page of an open chat, joined to the rest of the loop.
//!
//! [`phone_chat`] decides everything about a chat, and here it hears what it needs and gets done what it wants:
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the person opens a chat | chat `Open` | where it is say the lists of the computers. While they don't, the address of the kept copy shows it, and nobody is asked | [`opens`](Chatting::opens) |
//! | the person opens the transcript of a work | chat `OpenWork` | it says itself where it is. **Everything else in this table that is about a Fonso doesn't happen for it** | [`opens_a_work`](Chatting::opens_a_work) |
//! | the person does something on the page | chat | only with the number of this opening | [`on_page`](Chatting::on_page) |
//! | the lists, sessions, whether a computer answers, names | chat `Moved`, `Session`, `Answers`, `Names`, `Unpaired` | only what is new | [`sees`](Chatting::sees) |
//! | the outbox was read | chat `Settled` | the ids of all messages that are deleted, arrived or sent again | [`knows_settled`](Chatting::knows_settled) |
//! | the outbox has other messages | chat `Own` | all of the Fonso's, and before the page is opened | [`has_messages`](Chatting::has_messages) |
//! | driver: answers, notices, ends | chat | | [`hears`](Chatting::hears) |
//! | storage: a kept chat | chat `Loaded` | read on the storage's thread | [`loaded`](Chatting::loaded) |
//! | chat `Ask`, `Watch`, `Forget`, `Close` | driver | as [`ChatOrder`]s | [`does`](Chatting::does) |
//! | chat `Load`, `Keep` | storage | | [`does`](Chatting::does) |
//! | storage: the cards of the tools, at the start and when some were read | chat `CardsFound`, `CardsRead` | in the tables of `cache.db` | [`finds_cards`](Chatting::finds_cards), [`cards_were_read`](Chatting::cards_were_read) |
//! | chat `Cards` | storage | the same tables | [`does`](Chatting::does) |
//! | chat: the Fonsos in its rows | whoever has the pictures made | and the screen gets how they look | [`portraits`](Chatting::portraits), [`take_faces`](Chatting::take_faces) |
//! | chat `signs` | keeper | words at most once a second, because one is as good as twenty | [`does`](Chatting::does) |
//! | chat `shown`, `gives_back` | outbox | only about messages that it has, and whether the chat gives back what waits | [`does`](Chatting::does) |
//! | chat `unknown`: the works of the Fonso | driver, through the lists | they come back as chat `Works`, and once more whenever they are others | [`sees`](Chatting::sees) |
//! | chat `unknown` | names from the lists, and whether a question waits for the person | looked up again whenever the lists change | [`sees`](Chatting::sees), [`compares_the_questions`](Chatting::compares_the_questions) |
//!
//! **A page that only covers the chat isn't leaving it:** a picture, a file or one step, opened from a row, or the search. What
//! covers what stands in `covering`, and what lies over the chat has its own table in `behind`. [`leaves`](Chatting::leaves) is for
//! another place of the app, [`back`](Chatting::back) for the app's end or another app.
//!
//! Everything here runs on the clock by which the display draws its frames, [`Time::awake`]. `carrying` has the part of the
//! work loop, `storing` the jobs for the storage, `orders` what goes to the driver. **How a chat is read is known only to
//! `reading`:** which calls are made for it, and what their answers mean. Nobody else has to change when a chat is read in
//! another way.

mod behind;
mod cards;
mod carrying;
mod covering;
mod faces;
mod near;
mod orders;
mod reading;
pub(crate) mod storing;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use chat_outbox::{ChatShows, MessageId};
use phone_chat::phone_display::Stored;
use phone_chat::{
    Address, Aim, AllOf, Chats, Event, FallbackRound, Level, Life, NextModel, Now, Number, OfAWork,
    Output, OwnMessage, PageId, Ready, RetrySelection, RowCopy, ToColor, Unknown, Waiting, Zone,
};
use phone_feature::Technical;
use phone_link::ComputerId;
use phone_store::{KeptCards, KeptChat};
use phone_views::{ChatOf, ComputerKey, FonsoId, Millis};
use phone_wire::Repository;

use crate::clock::Time;
use crate::documents::WriteText;
use crate::driver::{Order, SessionId};
use crate::pages::{OnChat, OpenChat, OpenTranscript, PageNumber};
use crate::storing::Job;
pub use behind::{OnSearch, OnStep, SearchGapWords, SearchNews, StepNews, TextLines};
pub(crate) use carrying::Chatroom;
pub use near::{ChatLinks, RowPictures};
pub use orders::{ChatOrder, ChatRefusal, ChatReport};
pub(crate) use reading::{ChatChange, end_of_change};
pub(crate) use storing::{ChatJob, ChatStored};

/// The keeper hears once in this time that a computer has said something to a chat.
const SAYS_IT_ONCE_IN: Millis = 1_000;

/// So many pages are followed: the one that is shown, and the one before it, which stays for a moment. The transcript of a work is only
/// followed while it's shown.
const FOLLOWED: usize = 2;

/// Under this name the storage keeps how much all transcripts together show. The ids of Fonsos begin with `agent_`.
const OF_ALL_WORKS: &str = "work";

// Keep the chat's wording together in English until the shared rules can translate its rows and steps.

/// What a chat has to know of a paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SeenComputer {
    pub id: ComputerId,
    pub key: ComputerKey,
    /// What the phone calls it, if a list has it yet.
    pub name: Option<Arc<str>>,
    pub session: Option<SessionId>,
    pub answers: bool,
    pub refuses_phone: bool,
    pub retry_offered: bool,
    /// Whether it gives files to this phone, and by which id the calls name it.
    pub files: phone_chat::phone_display::FileReader,
}

/// Whose chat a page is.
///
/// Whoever does something for the Fonso whose chat is open has to say what they do while the transcript of a work is open. Mostly it's
/// nothing: a person who reads a transcript has seen nothing of the Fonso's own chat, and can write to nobody.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Whose {
    Fonso(FonsoId),
    Work(OpenTranscript),
}

impl Whose {
    /// The Fonso whose own chat it is. The one that has given a work away doesn't count.
    pub fn fonso(&self) -> Option<&FonsoId> {
        match self {
            Self::Fonso(fonso) => Some(fonso),
            Self::Work(_) => None,
        }
    }

    fn page(&self) -> PageId {
        match self {
            Self::Fonso(fonso) => fonso.as_str().into(),
            Self::Work(work) => {
                let OpenTranscript {
                    computer,
                    harness,
                    session,
                    ..
                } = work;
                format!("work:{computer} {harness} {session}").into()
            }
        }
    }

    /// By what the storage knows how much it shows.
    fn level(&self) -> &str {
        match self {
            Self::Fonso(fonso) => fonso.as_str(),
            Self::Work(_) => OF_ALL_WORKS,
        }
    }
}

/// Where the transcript of a work is. That never changes: when the work goes on in another session, that's another transcript.
fn place_of(work: &OpenTranscript) -> ChatOf {
    ChatOf::At {
        computer: work.computer.clone(),
        harness: work.harness.clone(),
        session: work.session.clone(),
    }
}

/// The page that is shown, for whoever stands beside the chat.
pub(crate) struct OpenIs<'a> {
    pub number: PageNumber,
    /// Where its chat is. `None` while nobody can say it.
    pub at: Option<(&'a ComputerKey, &'a Address)>,
    chats: &'a Chats,
    page: &'a str,
}

impl OpenIs<'_> {
    /// The page is there as its computer has it, and nothing of it is on its way.
    pub fn is_complete(&self) -> bool {
        self.chats.is_complete(self.page)
    }
}

/// A message of another device that couldn't be sent, from the open chat.
pub(crate) struct RefusedElsewhere {
    pub id: MessageId,
    pub fonso: FonsoId,
    pub refusal: chat_outbox::Unsent,
    /// The chat that lists it. `None` while nobody knows its computer.
    pub chat: Option<chat_outbox::Address>,
    /// Only edits carry the message text across this boundary.
    pub edit: Option<String>,
    pub written: Option<Millis>,
}

/// Something that somebody else has to do.
pub(crate) enum ToDo {
    Order(Order),
    /// For the driver's record of changes.
    Change(ChatChange),
    Job(Job),
    /// For the keeper of the connections.
    Sign(Life),
    /// For the outbox.
    Shows(ChatShows),
    /// The same: whether messages that wait in this chat can be taken back.
    GivesBack(chat_outbox::Address, bool),
    /// Whether a message to this Fonso can join the turn that is running.
    Takes(FonsoId, bool),
    /// The model that this Fonso answers with next, in words that are only compared.
    AnswersWith(FonsoId, String),
    /// A text for another app.
    Write(WriteText),
    /// The page of a call names a work of this Fonso that nobody knows.
    ReadWorks(FonsoId),
}

/// A page that is followed.
#[derive(Clone)]
struct Page {
    id: PageId,
    whose: Whose,
    /// Where its chat is, as the chat was told last.
    at: Option<Address>,
    /// The repository that the Fonso works in, as the chat was told last.
    repository: Option<Arc<Repository>>,
    /// The pieces of the Fonso's work that can be shown, as the chat was told last.
    works: Arc<BTreeSet<String>>,
}

/// What the lists say of a Fonso whose chat is followed.
pub(crate) struct Followed {
    pub fonso: FonsoId,
    pub chat: ChatOf,
    pub repository: Option<Arc<Repository>>,
    pub works: Arc<BTreeSet<String>>,
}

/// Names that mean something else now.
#[derive(Default)]
pub(crate) struct Renamed {
    /// Fonsos, by their ids, and what they are called.
    pub names: Vec<(String, Option<String>)>,
    /// What somebody has called with an `@`, and the Fonso that it is.
    pub called: Vec<(String, Option<String>)>,
    /// All Fonsos that there are, by their ids.
    pub all: BTreeSet<String>,
}

pub(crate) struct Chatting {
    chats: Chats,
    /// Names last seen by the cause view, not the words rendered from them.
    refusal_names: Option<RefusalNames>,
    /// The page that is shown, with the number of this opening.
    open: Option<(PageId, PageNumber)>,
    /// The step and the search, over the chat or under it.
    behind: behind::Behind,
    /// The pictures of its rows.
    near: near::Near,
    /// The creatures of the Fonsos that it names.
    faces: faces::Faces,
    pages: Vec<Page>,
    computers: Vec<SeenComputer>,
    any_retry_offered: bool,
    /// The chats in the storage, by their pages.
    kept: BTreeMap<String, KeptChat>,
    /// Only explicit picks; chats without one follow the profile. See [`Whose::level`].
    levels: BTreeMap<String, Level>,
    default_level: Level,
    /// The questions that rows name, by their ids.
    asks: BTreeSet<String>,
    /// The Fonsos whose names the rows have asked for, each with the name that the chats know.
    named: BTreeMap<String, Option<String>>,
    /// The names that somebody has called with an `@`, each with the Fonso that the chats know for it.
    called: BTreeMap<String, Option<String>>,
    /// All Fonsos, as the chats were told last.
    fonsos: BTreeSet<String>,
    /// Somebody has asked for something that the lists may have.
    wants_a_look: bool,
    /// The model that the outbox was told of last: whose it is, its provider's id and its own.
    model: Option<(FonsoId, String, String)>,
    /// When the keeper last heard that a computer has said something.
    signed: BTreeMap<ComputerId, Millis>,
    list: Vec<ToDo>,
}

#[derive(PartialEq, Eq)]
struct RefusalNames {
    computer: Arc<phone_feature::ComputerName>,
    fonsos: Arc<[phone_feature::Fonso]>,
    projects: Arc<phone_feature::KeyLabels>,
    saved: Arc<phone_feature::SavedLabels>,
    language: phone_feature::causes::Language,
    version: Arc<str>,
}

fn now_of(time: Time) -> Now {
    Now {
        display: time.awake,
        steady: time.steady,
        real: time.real,
    }
}

fn profile_level(technical: Option<Technical>) -> Level {
    match technical {
        None | Some(Technical::Everyday) => Level::Conversation,
        Some(Technical::ComputerSavvy) => Level::Activity,
        Some(Technical::Hacker) => Level::Everything,
    }
}

fn stored_level(level: Level) -> &'static str {
    match level {
        Level::Conversation => "conversation",
        Level::Activity => "activity",
        Level::Work => "work",
        Level::Everything => "everything",
    }
}

impl Chatting {
    /// No chat is open yet. `kept` are those in the storage.
    pub fn new(
        zone: Zone,
        language: sentences::Language,
        kept: Vec<KeptChat>,
        levels: Vec<(String, String)>,
        technical: Option<Technical>,
    ) -> Self {
        Self {
            chats: Chats::new(zone, language),
            refusal_names: None,
            open: None,
            behind: behind::Behind::default(),
            near: near::Near::default(),
            faces: faces::Faces::default(),
            pages: Vec::new(),
            computers: Vec::new(),
            any_retry_offered: false,
            kept: kept
                .into_iter()
                .map(|its| (its.page.clone(), its))
                .collect(),
            levels: levels
                .into_iter()
                .filter_map(|(fonso, name)| {
                    let level = Level::ALL
                        .into_iter()
                        .find(|&level| stored_level(level) == name)?;
                    Some((fonso, level))
                })
                .collect(),
            default_level: profile_level(technical),
            asks: BTreeSet::new(),
            named: BTreeMap::new(),
            called: BTreeMap::new(),
            fonsos: BTreeSet::new(),
            wants_a_look: true,
            model: None,
            signed: BTreeMap::new(),
            list: Vec::new(),
        }
    }

    // The person

    /// The person opens the chat of a Fonso, which is there now as far as anybody knows. `messages` are those that the
    /// outbox has.
    pub fn opens(
        &mut self,
        page: OpenChat,
        number: PageNumber,
        chat: &ChatOf,
        messages: Vec<OwnMessage>,
        now: Time,
    ) {
        let OpenChat { fonso, aim } = page;
        let whose = Whose::Fonso(fonso);
        let level = self.level_of(&whose);
        let Page {
            id,
            at,
            repository,
            works,
            ..
        } = self.begins(whose, number, chat);
        self.wants_the_name_of(id.to_string());
        self.tells_own(id.clone(), messages, now);
        let open = Event::Open {
            page: id.clone(),
            at,
            level,
            aim,
        };
        self.tell(open, now);
        if let Some(known) = repository {
            self.tells_the_repository(id.clone(), Some(&known), now);
        }
        if !works.is_empty() {
            self.tell(Event::Works { page: id, works }, now);
        }
    }

    /// The person opens the transcript of a work.
    pub fn opens_a_work(&mut self, work: OpenTranscript, number: PageNumber, now: Time) {
        let (chat, fonso) = (place_of(&work), work.fonso.to_string());
        let of = OfAWork {
            title: work.title.clone(),
            fonso: fonso.clone(),
        };
        let whose = Whose::Work(work);
        let level = self.level_of(&whose);
        let Page { id, at, .. } = self.begins(whose, number, &chat);
        self.wants_the_name_of(fonso);
        let Some(at) = at else { return };
        let open = Event::OpenWork {
            page: id,
            work: of,
            at,
            level,
            aim: Aim::Usual,
        };
        self.tell(open, now);
    }

    fn level_of(&self, whose: &Whose) -> Level {
        let picked = self.levels.get(whose.level()).copied();
        picked.unwrap_or(self.default_level)
    }

    /// Notes the page that is shown from now on, and what the chat was told of it when it was shown before.
    fn begins(&mut self, whose: Whose, number: PageNumber, chat: &ChatOf) -> Page {
        let id = whose.page();
        let known = self.pages.iter().position(|its| its.id == id);
        let known = known.map(|place| self.pages.remove(place));
        self.forgets_transcripts();
        let (before, repository, works) =
            known.map_or_else(Default::default, |its| (its.at, its.repository, its.works));
        let page = Page {
            at: self.address(&id, chat, before),
            id,
            whose,
            repository,
            works,
        };
        self.pages.push(page.clone());
        let too_many = self.pages.len().saturating_sub(FOLLOWED);
        self.pages.drain(..too_many);
        self.open = Some((page.id.clone(), number));
        // The chat closes them with the last opening.
        self.behind = behind::Behind::default();
        self.near.forget();
        self.faces = faces::Faces::default();
        page
    }

    /// The chat does the same as soon as something else is shown.
    fn forgets_transcripts(&mut self) {
        let is_of_a_fonso = |page: &Page| page.whose.fonso().is_some();
        self.pages.retain(is_of_a_fonso);
    }

    /// The person looks at something else.
    pub fn leaves(&mut self, now: Time) {
        if self.open.take().is_some() {
            self.forgets_transcripts();
            self.behind = behind::Behind::default();
            self.near.forget();
            self.faces = faces::Faces::default();
            self.tell(Event::Left, now);
        }
    }

    /// An input for another opening than the present one was made on what the screen still showed, and does nothing.
    pub fn on_page(&mut self, number: PageNumber, input: OnChat, now: Time) {
        let Some((page, _)) = self.open.clone().filter(|(_, its)| *its == number) else {
            return;
        };
        let event = match input {
            OnChat::Sees(window) => Event::Sees { page, window },
            OnChat::Folds { line, open } => Event::Folds {
                page,
                key: line,
                open,
            },
            OnChat::Shows(level) => {
                let Some(of) = self.whose_is_open().map(|whose| whose.level().to_owned()) else {
                    return;
                };
                self.levels.insert(of.clone(), level);
                self.list
                    .push(ToDo::Job(Job::KeepChatLevel(of, stored_level(level))));
                Event::Shows { page, level }
            }
            OnChat::LookFor { goal, sent } => Event::LookFor { page, goal, sent },
            OnChat::ToEnd => {
                // They have gone on from the hit, so nobody goes back to the others.
                if self.is_at_a_hit() {
                    self.closes_search(now);
                }
                Event::ToEnd(page)
            }
            OnChat::TakesBack(key) => {
                // The rows of a transcript don't offer it.
                if self.whose_is_open().and_then(Whose::fonso).is_none() {
                    return;
                }
                Event::TakesBack { page, key }
            }
            OnChat::Near { on_screen, beside } => {
                self.chats.near(&on_screen, &beside);
                return self.near.are(on_screen, beside);
            }
        };
        self.tell(event, now);
    }

    pub fn knows_technical(&mut self, technical: Option<Technical>, now: Time) {
        let level = profile_level(technical);
        if self.default_level == level {
            return;
        }
        self.default_level = level;
        if let Some((page, _)) = &self.open
            && let Some(whose) = self.whose_is_open()
            && !self.levels.contains_key(whose.level())
        {
            self.tell(
                Event::Shows {
                    page: page.clone(),
                    level,
                },
                now,
            );
        }
    }

    pub fn front(&mut self, now: Time) {
        self.tell(Event::Front, now);
    }

    /// The app leaves the front, and Android may end it. What isn't kept yet is given out.
    pub fn back(&mut self, now: Time) {
        self.tell(Event::Back, now);
    }

    // What the others know

    /// Whose chat is open, also under a page that only covers it.
    pub fn whose_is_open(&self) -> Option<&Whose> {
        let (id, _) = self.open.as_ref()?;
        let page = self.pages.iter().find(|page| page.id == *id)?;
        Some(&page.whose)
    }

    pub fn is_listed_refusal(&self, message: &MessageId) -> bool {
        self.chats.is_listed_refusal(message)
    }

    /// See [`Chats::refused_elsewhere`]. In the transcript of a work there's none.
    pub fn refused_elsewhere(&self, message: &MessageId, retry: bool) -> Option<RefusedElsewhere> {
        let its = if retry {
            self.chats.retry_elsewhere(message)?
        } else {
            self.chats.refused_elsewhere(message)?
        };
        Some(RefusedElsewhere {
            id: message.clone(),
            fonso: self.whose_is_open()?.fonso()?.clone(),
            refusal: its.refusal,
            chat: its.at.and_then(|at| self.in_the_outbox(at)),
            edit: its.edit,
            written: its.written,
        })
    }

    /// The Fonsos whose chats are followed.
    pub fn followed(&self) -> Vec<FonsoId> {
        let fonsos = self.pages.iter().filter_map(|page| page.whose.fonso());
        fonsos.cloned().collect()
    }

    /// The chat of a Fonso that is open. Nobody stands beside the transcript of a work: it has no message field, and so no commands.
    pub fn open_is(&self) -> Option<OpenIs<'_>> {
        let (page, number) = self.open.as_ref()?;
        let its = self.pages.iter().find(|its| its.id == *page)?;
        its.whose.fonso()?;
        let at = its.at.as_ref().and_then(|at| {
            let computer = at.computer?;
            let computer = self.computers.iter().find(|its| its.id == computer)?;
            Some((&computer.key, at))
        });
        Some(OpenIs {
            number: *number,
            at,
            chats: &self.chats,
            page,
        })
    }

    /// How the computers stand, as the chats were told last.
    pub fn computers(&self) -> &[SeenComputer] {
        &self.computers
    }

    /// The Fonsos that rows name, each with the name that the chats know.
    pub fn named(&self) -> &BTreeMap<String, Option<String>> {
        &self.named
    }

    /// The names that rows call with an `@`, each with the Fonso that the chats know.
    pub fn called(&self) -> &BTreeMap<String, Option<String>> {
        &self.called
    }

    fn wants_the_name_of(&mut self, fonso: String) {
        self.wants_a_look = true;
        self.named.entry(fonso).or_default();
    }

    /// Whether the lists have to be looked into although they are as they were.
    pub fn wants_a_look(&self) -> bool {
        self.wants_a_look
    }

    /// How the computers stand, where the followed chats are, and what the named Fonsos are called.
    pub fn sees(
        &mut self,
        computers: Vec<SeenComputer>,
        chats: &[Followed],
        Renamed { names, called, all }: Renamed,
        now: Time,
    ) {
        self.wants_a_look = false;
        let before = std::mem::replace(&mut self.computers, computers);
        for gone in &before {
            if !self.computers.iter().any(|its| its.id == gone.id) {
                self.signed.remove(&gone.id);
                self.kept
                    .retain(|_, chat| chat.computer.as_ref() != Some(&gone.key));
                self.tell(Event::Unpaired(gone.id), now);
            }
        }
        for its in self.computers.clone() {
            let known = before.iter().find(|known| known.id == its.id);
            // Opening the session can immediately produce a refusal that names this computer.
            if known.and_then(|known| known.name.as_ref()) != its.name.as_ref() {
                self.tell(
                    Event::ComputerName {
                        computer: its.id,
                        name: its.name,
                    },
                    now,
                );
            }
            let session = its.session.map(|session| session.0);
            if known.and_then(|known| known.session) != its.session {
                let computer = its.id;
                self.tell(Event::Session { computer, session }, now);
            }
            if known.is_some_and(|known| known.answers) != its.answers {
                let (computer, answers) = (its.id, its.answers);
                self.tell(Event::Answers { computer, answers }, now);
            }
            if known.is_some_and(|known| known.refuses_phone) != its.refuses_phone {
                let (computer, refuses) = (its.id, its.refuses_phone);
                self.tell(Event::RefusesPhone { computer, refuses }, now);
            }
            if known.map(|known| &known.files) != Some(&its.files) {
                let (computer, reader) = (its.id, its.files);
                self.tell(Event::Files { computer, reader }, now);
            }
        }
        if !names.is_empty() {
            self.named.extend(names.iter().cloned());
            self.tell(Event::Names(names), now);
        }
        if !called.is_empty() {
            self.called.extend(called.iter().cloned());
            self.tell(Event::Called(called), now);
        }
        if self.fonsos != all {
            self.fonsos.clone_from(&all);
            self.tell(Event::Fonsos(all), now);
        }
        for Followed {
            fonso,
            chat,
            repository,
            works,
        } in chats
        {
            let is_it = |page: &Page| page.whose.fonso() == Some(fonso);
            let Some(place) = self.pages.iter().position(is_it) else {
                continue;
            };
            let page = self.pages[place].id.clone();
            self.looks_where_it_is(place, chat, now);
            if self.pages[place].repository != *repository {
                self.pages[place].repository.clone_from(repository);
                self.tells_the_repository(page.clone(), repository.as_deref(), now);
            }
            if self.pages[place].works != *works {
                self.pages[place].works = works.clone();
                let works = works.clone();
                self.tell(Event::Works { page, works }, now);
            }
        }
        // The lists say nothing of a transcript. It only counts whether its computer is paired.
        let transcripts = self.pages.iter().enumerate();
        let transcripts = transcripts.filter_map(|(place, page)| match &page.whose {
            Whose::Work(work) => Some((place, place_of(work))),
            Whose::Fonso(_) => None,
        });
        for (place, chat) in transcripts.collect::<Vec<_>>() {
            self.looks_where_it_is(place, &chat, now);
        }
        self.any_retry_offered = self.computers.iter().any(|its| its.retry_offered);
        for place in 0..self.computers.len() {
            let its = &self.computers[place];
            let (computer, offered) = (its.id, its.retry_offered);
            if let Some(session) = its.session
                && !before.iter().any(|known| {
                    known.id == computer
                        && known.session == Some(session)
                        && known.retry_offered == offered
                })
            {
                self.tell(
                    Event::RetryAvailable {
                        computer,
                        session: session.0,
                        offered,
                    },
                    now,
                );
            }
        }
    }

    pub fn retry_offers(
        &self,
    ) -> impl Iterator<Item = (&ComputerKey, &Address, RetrySelection<'_>)> {
        self.any_retry_offered
            .then(|| self.chats.retry_offers())
            .into_iter()
            .flatten()
            .filter_map(|(at, selection)| {
                let id = at.computer?;
                let its = self
                    .computers
                    .iter()
                    .find(|its| its.id == id && its.retry_offered)?;
                Some((&its.key, at, selection))
            })
    }

    /// Tells the chat where the page at this place of the list is, if that's somewhere else now.
    fn looks_where_it_is(&mut self, place: usize, chat: &ChatOf, now: Time) {
        let (page, before) = (self.pages[place].id.clone(), self.pages[place].at.clone());
        let at = self.address(&page, chat, before.clone());
        if at != before {
            self.pages[place].at.clone_from(&at);
            self.near.chat_has_moved();
            self.tell(Event::Moved { page, at }, now);
        }
    }

    fn tells_the_repository(&mut self, page: PageId, its: Option<&Repository>, now: Time) {
        let repository = its.map(|its| phone_chat::Repository {
            host: its.host.clone(),
            owner: its.owner.clone(),
            name: its.name.clone(),
        });
        self.tell(Event::WorksOn { page, repository }, now);
    }

    /// Which of the questions that rows name wait for the person, by `waits`. `lists` are the computers whose questions are all known. How
    /// any other question of these ended, the chat reads itself.
    pub fn compares_the_questions(
        &mut self,
        waits: impl Fn(&str) -> bool,
        lists: BTreeSet<ComputerId>,
        now: Time,
    ) {
        let questions = self.asks.iter().map(|ask| (ask.clone(), waits(ask)));
        let questions: Vec<_> = questions.collect();
        if !questions.is_empty() {
            // The chats leave out what isn't new.
            self.tell(Event::Waiting(Waiting { questions, lists }), now);
        }
    }

    /// Where a chat is for its page. While nobody can say it, that's the last address without a computer: what is there stays
    /// on the page, and nobody is asked for more.
    fn address(&self, page: &str, chat: &ChatOf, before: Option<Address>) -> Option<Address> {
        if let ChatOf::At {
            computer,
            harness,
            session,
        } = chat
        {
            let its = self.computers.iter().find(|its| its.key == *computer);
            return Some(Address {
                computer: its.map(|its| its.id),
                harness: harness.clone(),
                session: session.clone(),
            });
        }
        let kept = self.kept.get(page).map(|kept| Address {
            computer: None,
            harness: kept.harness.clone(),
            session: kept.session.clone(),
        });
        let before = before.map(|before| Address {
            computer: None,
            ..before
        });
        before.or(kept)
    }

    /// Nothing is sent under these ids any more, as confirmed by the outbox.
    pub fn knows_settled(&mut self, ids: Vec<MessageId>, now: Time) {
        self.tell(Event::Settled(ids), now);
    }

    pub fn retry_pairs(
        &mut self,
        pending: Vec<(chat_outbox::Address, MessageId, MessageId)>,
        now: Time,
    ) {
        let pending = pending
            .into_iter()
            .filter_map(|(chat, id, new)| {
                let computer = self
                    .computers
                    .iter()
                    .find(|it| it.key.as_str() == chat.computer.as_str())?
                    .id;
                Some((
                    Address {
                        computer: Some(computer),
                        harness: chat.harness,
                        session: chat.session,
                    },
                    id,
                    new,
                ))
            })
            .collect();
        self.tell(Event::RetryPairs(pending), now);
    }

    pub fn read_retry(
        &mut self,
        chat: chat_outbox::Address,
        previous: MessageId,
        replacement: MessageId,
        now: Time,
    ) {
        let Some(its) = self
            .computers
            .iter()
            .find(|its| its.key.as_str() == chat.computer.as_str())
        else {
            return;
        };
        let at = Address {
            computer: Some(its.id),
            harness: chat.harness,
            session: chat.session,
        };
        self.tell(
            Event::ReadRetry {
                at,
                previous,
                replacement,
            },
            now,
        );
    }

    /// The outbox has other messages for this Fonso than before.
    pub fn has_messages(&mut self, fonso: &FonsoId, messages: Vec<OwnMessage>, now: Time) {
        self.tells_own(fonso.as_str().into(), messages, now);
    }

    pub fn reports_sleep(&mut self, fonso: &FonsoId, still_asleep: bool, now: Time) {
        self.tell(
            Event::StillAsleep {
                page: fonso.as_str().into(),
                still_asleep,
            },
            now,
        );
    }

    /// Hands these messages to the page of their chat, each with the chat that it went to.
    fn tells_own(&mut self, page: PageId, mut messages: Vec<OwnMessage>, now: Time) {
        for own in &mut messages {
            own.went_to = own.message.went_to.as_ref().map(|to| {
                let mut computers = self.computers.iter();
                let its = computers.find(|its| its.key.as_str() == to.computer.as_str());
                Address {
                    computer: its.map(|its| its.id),
                    harness: to.harness.clone(),
                    session: to.session.clone(),
                }
            });
        }
        self.tell(Event::Own { page, messages }, now);
    }

    // What comes back

    pub fn hears(&mut self, report: ChatReport, now: Time) {
        self.tell(reading::event(report), now);
    }

    /// The storage has read a kept chat, or there is none.
    pub fn loaded(&mut self, number: Number, ready: Option<Box<Ready>>, now: Time) {
        self.tell(Event::Loaded { number, ready }, now);
    }

    /// The storage has these cards. Said once, before the first chat is opened.
    pub fn finds_cards(&mut self, kept: KeptCards, now: Time) {
        self.tell(Event::CardsFound(cards::found(kept)), now);
    }

    pub fn cards_were_read(&mut self, stored: Box<Stored>, now: Time) {
        self.tell(Event::CardsRead(stored), now);
    }

    // What follows

    fn tell(&mut self, event: Event, now: Time) {
        let output = self.chats.handle(event, now_of(now));
        self.does(output, now);
    }

    fn does(&mut self, output: Output, now: Time) {
        let Output {
            orders,
            signs,
            unknown,
            shown,
            steers,
            gives_back,
            log: _,
        } = output;
        for order in orders {
            self.order(order);
        }
        for sign in signs {
            if let Life::Heard(computer) = sign {
                let last = self.signed.get(&computer);
                if last.is_some_and(|last| now.awake - last < SAYS_IT_ONCE_IN) {
                    continue;
                }
                self.signed.insert(computer, now.awake);
            } else if let Life::Waits(computer) = sign {
                // The next word ends that wait, however soon it comes.
                self.signed.remove(&computer);
            }
            self.list.push(ToDo::Sign(sign));
        }
        for (page, unknown) in unknown {
            // The home page's lists have names and open questions, and are looked into again whenever they change.
            match unknown {
                Unknown::Name(fonso) => self.wants_the_name_of(fonso),
                Unknown::Called(name) => {
                    self.called.entry(name).or_default();
                    self.wants_a_look = true;
                }
                Unknown::Ask(ask) => {
                    self.asks.insert(ask);
                    self.wants_a_look = true;
                }
                Unknown::Works => {
                    let its = self.pages.iter().find(|its| its.id == page);
                    let fonso = its.and_then(|its| its.whose.fonso()).cloned();
                    self.list.extend(fonso.map(ToDo::ReadWorks));
                }
            }
        }
        for (at, is_offered) in gives_back {
            let chat = self.in_the_outbox(at);
            self.list
                .extend(chat.map(|chat| ToDo::GivesBack(chat, is_offered)));
        }
        for shown in shown {
            let messages = shown.messages;
            let chat = self.in_the_outbox(shown.at);
            self.list
                .extend(chat.map(|chat| ToDo::Shows(ChatShows { chat, messages })));
        }
        for (page, steers) in steers {
            self.list.push(ToDo::Takes((&*page).into(), steers));
        }
        self.tells_the_model();
    }

    /// It's looked at after every word, so nothing is copied as long as it's the same.
    fn tells_the_model(&mut self) {
        let fonso = self.whose_is_open().and_then(Whose::fonso);
        let (Some(fonso), Some(model)) = (fonso, self.chats.answers_with()) else {
            return;
        };
        let is_known = self.model.as_ref().is_some_and(|(of, provider, its)| {
            of == fonso && *provider == model.provider && *its == model.model
        });
        if !is_known {
            let fonso = fonso.clone();
            let words = format!("{}/{}", model.provider, model.model);
            self.model = Some((fonso.clone(), model.provider.clone(), model.model.clone()));
            self.list.push(ToDo::AnswersWith(fonso, words));
        }
    }

    fn order(&mut self, order: phone_chat::Order) {
        use phone_chat::Order::{Ask, Cards, Close, Forget, Keep, Load, Watch};
        let to_do = match order {
            Cards(job) => ToDo::Job(Job::Chat(ChatJob::Cards(job))),
            Load { number, recipe } => ToDo::Job(Job::Chat(ChatJob::Load { number, recipe })),
            Ask { .. } | Forget(_) | Watch { .. } | Close(_) => {
                let computers = &self.computers;
                let key = |id| {
                    let its = computers.iter().find(|its| its.id == id)?;
                    Some(its.key.clone())
                };
                if let Some(change) = reading::change(&order, key) {
                    self.list.push(ToDo::Change(change));
                    return;
                }
                match reading::order(order, key) {
                    Some(order) => ToDo::Order(Order::Chat(order)),
                    None => return,
                }
            }
            Keep(kept) => {
                let chat = KeptChat {
                    page: kept.page.to_string(),
                    harness: kept.at.harness,
                    session: kept.at.session,
                    computer: kept.at.computer.and_then(|id| self.key(id)),
                };
                let page = chat.page.clone();
                match kept.bytes {
                    Some(bytes) => {
                        self.kept.insert(page, chat.clone());
                        ToDo::Job(Job::Chat(ChatJob::Keep(chat, bytes)))
                    }
                    None => {
                        self.kept.remove(&page);
                        ToDo::Job(Job::Chat(ChatJob::Forget(chat)))
                    }
                }
            }
        };
        self.list.push(to_do);
    }

    /// The address of a chat as the outbox has it.
    fn in_the_outbox(&self, at: Address) -> Option<chat_outbox::Address> {
        let computer = self.key(at.computer?)?;
        Some(chat_outbox::Address {
            computer: chat_outbox::ComputerId::new(computer.as_str()),
            harness: at.harness,
            session: at.session,
        })
    }

    fn key(&self, computer: ComputerId) -> Option<ComputerKey> {
        let its = self.computers.iter().find(|its| its.id == computer)?;
        Some(its.key.clone())
    }

    /// What has to be done since the last call.
    pub fn take(&mut self) -> Vec<ToDo> {
        std::mem::take(&mut self.list)
    }

    /// The moment at which [`tick`](Self::tick) is due, on [`Time::awake`].
    pub fn wake_at(&self) -> Option<Millis> {
        self.chats.wake_at()
    }

    pub fn tick(&mut self, now: Time) {
        if self.chats.wake_at().is_some_and(|at| at <= now.awake) {
            self.tell(Event::Tick, now);
        }
    }

    pub fn time_changed(&mut self, now: Time) {
        self.chats.time_changed(now_of(now));
    }

    pub fn use_language(&mut self, language: sentences::Language, now: Time) {
        self.wants_a_look = true;
        self.tell(Event::Language(language), now);
    }

    pub fn use_outbox_words(&mut self, words: phone_feature::causes::outbox::Words, now: Time) {
        self.chats.use_outbox_words(words, now_of(now));
        self.tick(now);
    }

    /// The line of a chat that is paused at the limit of a saved key or account names it. A name that has come or changed goes to the screen
    /// with what else is new.
    pub fn names_the_sign_in(&mut self, facts: &phone_feature::Facts, now: Time) {
        let name = self.sign_in_of_the_pause(facts).and_then(|(computer, id)| {
            let names = facts.saved.get(&computer)?;
            names.get(id.as_str()).cloned()
        });
        self.chats.sign_in_is_called(name, now_of(now));
        self.tick(now);
    }

    /// The saved key or account at whose spending limit the open chat is paused, and the computer that has it.
    pub fn sign_in_of_the_pause(
        &self,
        facts: &phone_feature::Facts,
    ) -> Option<(ComputerKey, String)> {
        let (computer, id) = self.chats.paused_at_sign_in()?;
        Some((facts.computer(computer)?.key.clone(), id))
    }

    // The page

    pub fn has_news(&self) -> bool {
        self.open.is_some() && self.chats.has_news().is_some()
    }

    pub fn approval_glances(&mut self, meeting: Option<&crate::meeting::Meeting>) {
        let glances = self
            .chats
            .approval_computer()
            .zip(meeting)
            .map(|(computer, meeting)| meeting.approval_glances(computer))
            .unwrap_or_default();
        self.chats.approval_glances(glances);
    }

    pub fn check_refusal_names(&mut self, facts: &phone_feature::Facts) {
        let names = self
            .chats
            .refusal_at()
            .and_then(|at| facts.computer(at))
            .map(|its| RefusalNames {
                computer: its.name.clone(),
                fonsos: facts.fonsos.clone(),
                projects: facts.projects.clone(),
                saved: facts.saved.clone(),
                language: self.chats.language(),
                version: facts.app_version.clone(),
            });
        if self.refusal_names != names {
            self.refusal_names = names;
            self.chats.refusal_names_changed();
        }
    }

    /// What a refusal says now, independently of when the chat is read again.
    pub fn words_for_refusal(
        &self,
        facts: &phone_feature::Facts,
    ) -> Option<phone_feature::causes::Trouble> {
        let key = &facts.computer(self.chats.refusal_at()?)?.key;
        let names = phone_feature::causes::KnownNames::new(facts, key);
        let mut view = names.view("occipital");
        view.language = self.chats.language();
        view.fonso = self
            .whose_is_open()
            .and_then(Whose::fonso)
            .map(FonsoId::as_str);
        self.chats.words_for_refusal(&view)
    }

    /// What is new on the page, and the number of its opening.
    pub fn batch(&mut self) -> Option<(PageNumber, phone_chat::Batch)> {
        let (_, number) = self.open.as_ref()?;
        let batch = self.chats.batch()?;
        self.near.takes_a_batch(&batch);
        (self.faces).rows_name(&batch.facts.fonsos, batch.is_new);
        Some((*number, batch))
    }

    /// The Fonso whose chat is open, and the model of its next message with the one that answers for it. `None` until the chat has
    /// said it.
    pub fn next_model(&self) -> Option<(&FonsoId, &NextModel, Option<&FallbackRound>)> {
        let (id, _) = self.open.as_ref()?;
        let page = self.pages.iter().find(|its| its.id == *id)?;
        let (model, stands_in) = self.chats.next_model()?;
        Some((page.whose.fonso()?, model, stands_in))
    }

    pub fn model_change(
        &self,
    ) -> Option<(
        &FonsoId,
        model_change::Turn,
        Option<&model_change::ModelChange>,
    )> {
        let (id, _) = self.open.as_ref()?;
        let page = self.pages.iter().find(|its| its.id == *id)?;
        let (turn, pending) = self.chats.model_change()?;
        Some((page.whose.fonso()?, turn, pending))
    }

    /// "Show all" on this page: whose chat it is, and what the row has now.
    pub fn whole(&self, page: PageNumber, row: &str, what: &AllOf) -> Option<(&Whose, RowCopy)> {
        let (id, _) = self.open.as_ref().filter(|(_, its)| *its == page)?;
        let whose = &self.pages.iter().find(|its| its.id == *id)?.whose;
        Some((whose, self.chats.whole(row, what)?))
    }

    /// The next piece of code for which somebody has to work out the colors.
    pub fn take_code(&mut self) -> Option<ToColor> {
        self.chats.take_code()
    }

    pub fn is_colored(&mut self, number: Number, inks: Vec<phone_words::Styled>) {
        self.chats.colored(number, inks);
    }

    /// The screen has lost the page.
    pub fn start_over(&mut self, now: Time) {
        if let Some((page, _)) = self.open.clone() {
            self.tell(Event::Lost(page), now);
        }
    }

    /// For the tests: what the rows have cost so far.
    pub fn work(&self) -> phone_chat::Work {
        self.chats.work()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_changes_inherited_levels_but_not_explicit_picks() {
        let now = Time::unanchored(0, 0, 0);
        let mut chats = Chatting::new(
            Zone::Local,
            sentences::Language::English,
            Vec::new(),
            Vec::new(),
            None,
        );
        let open = |chats: &mut Chatting, fonso: &str, number| {
            chats.opens(
                OpenChat {
                    fonso: fonso.into(),
                    aim: Aim::Usual,
                },
                number,
                &ChatOf::Unknown,
                Vec::new(),
                now,
            );
        };
        let level = |chats: &mut Chatting| chats.batch().unwrap().1.facts.level;
        open(&mut chats, "ada", 1);
        assert_eq!(level(&mut chats), Level::Conversation);
        chats.knows_technical(Some(Technical::ComputerSavvy), now);
        assert_eq!(level(&mut chats), Level::Activity);
        chats.on_page(1, OnChat::Shows(Level::Activity), now);
        chats.knows_technical(Some(Technical::Hacker), now);
        assert!(chats.batch().is_none());
        open(&mut chats, "mila", 2);
        assert_eq!(level(&mut chats), Level::Everything);
        open(&mut chats, "ada", 3);
        assert_eq!(level(&mut chats), Level::Activity);
    }
}
