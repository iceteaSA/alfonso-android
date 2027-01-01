//! What the work loop does with each message: the start, the signals, what goes between the two halves of the loop, and what
//! each turn leaves behind. The commands stand in `commands`, and signing in, pairing and signing out in `joining`.

use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use chat_outbox::FileTrouble;
use phone_feature::{Offers, Portrait, PortraitSize, Whose};
use phone_join::Proof;
use phone_pictures::Sizes;
use phone_question::DecimalMark;
use phone_record::{Line, Recorder};
use phone_store::{Error, KeptCards, KeyState, PutAside};
use phone_views::{ComputerKey, DockCommand, FonsoId, Input, Millis, StoreAction, ViewId};

use crate::alerts::Alerting;
use crate::app::{AppPage, Closed, Lacks, Stage, stage_of};
use crate::back_job::Jobs;
use crate::calling::Calling;
use crate::calling::carrying::Told as CallsTold;
use crate::chatting::{Chatroom, Chatting};
use crate::clock::Time;
use crate::coloring;
use crate::commanding::Commanding;
use crate::core::Outside;
use crate::devices::NewDevices;
use crate::documents::asked::Caller;
use crate::documents::{Bench, Papers, RowsNews, folder, reading};
use crate::doing::{Beginning, Do, Doing, Wants};
use crate::driver::{ChangeEnd, ChangeNumber, LookNumber, NotRun, Order, Report, Reports};
use crate::features::Features;
use crate::fields::Fields;
use crate::joining::{AskedFor, Ending, Entrance, LeavingNow, SignedOut};
use crate::kotlin::{
    Answer, Ask, Batch, Command, Computers, Config, Content, End, Kind, Layout, Membership, Note,
    PhoneNetwork, Question, QuestionNumber, Refused, Signal, View,
};
use crate::meeting::{Meeting, ToDo};
use crate::pages::{OpenPage, PageNumber};
use crate::permissions::PermissionsForm;
use crate::pictures::drawing::Library;
use crate::pictures::easel::{self, Easel};
use crate::presence::Presence;
use crate::reader::{self, Desk};
use crate::record_page::{self, RecordPage};
use crate::shared::Shared;
use crate::sharing::Sharing;
use crate::storage_page::{Part, StoragePage};
use crate::storing::{Found, GenomeJob, Job, Start, Stored, Unlocked, Wish};
use crate::voicing::Voicing;
use crate::voicing::measuring::{Measure, Measured};
use crate::voicing::storing::FoundVoice;
use crate::{adding::Adding, removing::Removing};

/// The store and the keys are tried this often before the person hears of it.
const TRIES: u32 = 3;
/// The time between two tries.
const BETWEEN_TRIES: Millis = 1_000;
/// While Android checks the person, the app counts as in front, but no longer than this after it has left the front.
const CHECK_IN_THE_BACK: Millis = 120_000;
/// The same while a pairing runs: the person types the words on the computer and may look at something else on the phone meanwhile.
/// After this time the pairing is given up with a reason, because the connections are closed in the back.
const PAIRING_IN_THE_BACK: Millis = 180_000;

/// What reaches the work loop.
pub(crate) enum Message {
    /// With the moment at which the app has given it. Android can stop the app before the loop reads it.
    Command(Command, Time),
    /// With the foreground visit in which it was queued, if the app was in front.
    ContentReport(Command, Option<u64>),
    Signal(Signal),
    /// An answer to a question that would be one for Android. In a demo, the core answers it itself.
    Answered(QuestionNumber, Answer),
    Report(Report),
    Stored(Stored),
    /// From the drawing thread.
    Drawn(easel::Done),
    /// From the thread that lays out documents for the notes.
    HasRead(reader::Done),
    /// From the thread of the folder of documents.
    InTheFolder(folder::Done),
    /// From the thread that reads documents.
    ReadADocument(reading::Done),
    /// From the thread for the colors of code.
    Colored(coloring::Done),
    /// From the thread that measures recordings.
    Measured(Measured),
    /// From the thread of the record.
    OfTheRecord(record_page::Done),
    /// From the player of a video: it waits for so many bytes from this place on.
    VideoNeeds(PageNumber, u64, u64),
    /// Whoever draws a page of the web waits for this file of it.
    PageNeeds(PageNumber, u64, Caller),
    /// Somebody couldn't read this file of the folder of documents.
    DocumentGone(phone_documents::FileName),
    /// This version of a document is on the screen. Only a test says it, because the page of the document does it from inside.
    ShowsAText(crate::notes::ShownText),
    /// These rows of a chat are near the screen, or the chat is closed. Only a test says it: the page of a chat does it from inside.
    Near(phone_documents::Chat, Option<Vec<phone_documents::Row>>),
    /// Only for the record, from any thread.
    Note(Note),
    /// What a computer shows of a chat. Only a test says it, until there's a page that reads one.
    ChatShows(chat_outbox::ChatShows),
    /// The app has fetched a batch, and the loop has more for that page.
    Fetched,
    /// The app has lost this page.
    Again(View),
    /// Somebody wants to know whether the loop still runs, or it must end.
    Wake,
    /// Marks the messages that were already queued at the end of a full turn.
    FeatureDispatchCutoff,
    AgeWrite,
    /// Nobody is left who could tell anything about the computers.
    DriverGone,
    /// The thread of the storage has panicked.
    StoreGone(String),
}

/// Where the app is.
#[derive(Clone, Copy)]
pub(crate) enum Place {
    Front,
    Back { since: Millis },
}

/// How far the start is.
pub(crate) enum Step {
    /// The store is being opened.
    Store,
    /// Android has to unwrap this key.
    Unwrap(Vec<u8>),
    /// The store has no key yet. One has to be made, and Android has to wrap it.
    NewKey,
    /// Everything is open.
    Over,
    /// The phone has left its account. A new, empty store has to take the place of the old one.
    StartOver,
}

#[derive(PartialEq, Eq)]
enum FeatureDispatch {
    Open,
    Waiting,
    Reached,
}

pub(crate) struct Work {
    pub(crate) shared: Arc<Shared>,
    outside: Outside,
    inbox: Sender<Message>,
    jobs: Sender<Job>,
    easel: Easel,
    desk: Desk,
    sizes: Sizes,
    seed: u64,
    /// Whether the person looks at a demo.
    computers: Computers,
    decimal_mark: DecimalMark,
    /// What the phone is called: what the person has typed, or else what Android says.
    pub(crate) phone_name: String,
    pub(crate) app_language: phone_feature::causes::Language,
    /// How often Android has said that the clock or the time zone of the phone is another one.
    pub(crate) time_changes: u32,
    /// What the app says of its version.
    pub(crate) app_version: String,
    files_folder: PathBuf,
    pub(crate) membership: Membership,
    pub(crate) file_name: String,
    place: Place,
    /// The app has left the front because Android checks the person, or while a pairing runs. The computers hear of it only when
    /// that is over, or at this moment.
    back_waits: Option<Millis>,
    /// The phone's screen lock is closed.
    pub(crate) is_locked: bool,
    /// What the computers have heard of where the person is.
    pub(crate) presence: Presence,
    /// The one that the phone is in, as it was told last.
    network: Option<PhoneNetwork>,
    /// Android calls the network metered, or hasn't said anything about it.
    is_metered: bool,
    pub(crate) view: View,
    pub(crate) layout: Layout,
    pub(crate) phone_speech: crate::kotlin::PhoneSpeech,
    /// Who has come into the middle of the dock since the last turn, and whether others went by before. Only the newest counts, and its
    /// page is made once, when nothing more waits to be read or when something else depends on it.
    pub(crate) in_the_middle: Option<(FonsoId, bool)>,
    /// The question, approval or card that was open when the last core ended.
    open: Option<OpenPage>,
    pub(crate) page: AppPage,
    lacks_offers_revision: u64,
    /// What each paired computer offers, as it has said it last for sure.
    pub(crate) settled_offers: BTreeMap<ComputerKey, Offers>,
    pub(crate) step: Step,
    /// How often the step has failed in a row.
    pub(crate) failures: u32,
    retry_at: Option<Millis>,
    /// The questions to Android that are open. A passkey's sheet can stay for a minute, and a session can't wait for it with its
    /// proof.
    asked: BTreeMap<QuestionNumber, AskedFor>,
    last_question: QuestionNumber,
    /// The pages and everything that keeps them up to date. `None` until the store is open.
    pub(crate) meeting: Option<Meeting>,
    /// What the person does. It's there as long as `meeting` is.
    pub(crate) doing: Option<Doing>,
    /// The open chat. Its part of this loop is in `chatting`.
    pub(crate) chats: Chatroom,
    pub(crate) outbox_words: phone_feature::causes::outbox::Words,
    room_posts_words_changed: bool,
    last_room_posts: crate::RoomsFacts,
    /// The commands with "/" in that chat. It's there as long as `doing` is.
    pub(crate) commanding: Option<Commanding>,
    /// The open document, and the links and pictures of rows. Their part of this loop is in `documents`.
    pub(crate) papers: Papers,
    /// Signing in and pairing.
    pub(crate) entrance: Entrance,
    /// New devices and removals of the account.
    pub(crate) devices: NewDevices,
    /// Removing a lost computer from the account.
    pub(crate) removing: Removing,
    pub(crate) adding: Adding,
    /// The driver reads the registration from storage, so a service answer alone does not finish setup for removal.
    pub(crate) registrations_to_keep: usize,
    /// What the alerts need while no core runs.
    pub(crate) alerting: Alerting,
    /// The page that asks before something is thrown away.
    pub(crate) leaving: Option<LeavingNow>,
    /// The last action offered for this core, whether for a removal or for local sign-out.
    pub(crate) leaving_number: u64,
    /// The last loss read started in this core, independent of the action it serves.
    pub(crate) leaving_read: u64,
    /// A removal might have succeeded even when a later attempt certainly did not.
    pub(crate) uncertain_leave: bool,
    /// The phone has left its account, and this core ends.
    pub(crate) ending: Option<Ending>,
    /// The sheet over another app, and the Fonsos in Android's own.
    pub(crate) sharing: Sharing,
    /// The fields on the screen.
    pub(crate) fields: Fields,
    /// What the person says. It's there as long as `doing` is.
    pub(crate) voicing: Option<Voicing>,
    pub(crate) voice_folder: PathBuf,
    pub(crate) measuring: Bench<Measure>,
    /// The page with the record of what the app has done.
    pub(crate) record_page: RecordPage,
    /// The page with what is kept on the phone.
    pub(crate) storage_page: StoragePage,
    /// The calls with Fonsos. It's there as long as `doing` is.
    pub(crate) calling: Option<Calling>,
    pub(crate) calls_told: CallsTold,
    pub(crate) has_microphone: bool,
    /// The pages that nobody here knows. Their part of this loop is in `features`.
    pub(crate) features: Features,
    pub(crate) approval_keys: crate::approval_keys::ApprovalKeys,
    feature_changes: VecDeque<(ChangeNumber, Order)>,
    feature_dispatch: FeatureDispatch,
    /// The revision of the last batch of a page that `doing` has made.
    revision: u64,
    /// Commands that need the store.
    pub(crate) waiting: Vec<(Command, Time)>,
    /// The app has left the front since the last turn.
    shorten: bool,
    /// What each computer has said about the phone's proof, last.
    pub(crate) proofs: BTreeMap<ComputerKey, Proof>,
    /// What `doing` was told of last.
    wants: Wants,
    /// The jobs of Android's for what waits.
    pub(crate) back_jobs: Jobs,
    /// The time of the last message or tick.
    pub(crate) ran: Time,
}

impl Work {
    pub fn new(
        config: Config,
        outside: Outside,
        shared: Arc<Shared>,
        inbox: Sender<Message>,
        jobs: Sender<Job>,
        (easel, desk, papers, measuring, recording): (
            Easel,
            Desk,
            Papers,
            Bench<Measure>,
            Bench<record_page::Job>,
        ),
        now: Time,
    ) -> Self {
        let mut work = Self {
            shared,
            inbox,
            jobs,
            easel,
            desk,
            sizes: config.sizes,
            seed: config.seed,
            computers: config.computers,
            decimal_mark: config.decimal_mark,
            phone_name: config.phone.name(),
            app_language: Default::default(),
            time_changes: 0,
            app_version: config.app_version,
            files_folder: config.files_folder,
            // The store says it.
            membership: Membership::default(),
            file_name: String::new(),
            place: if config.front {
                Place::Front
            } else {
                Place::Back { since: now.steady }
            },
            back_waits: None,
            is_locked: false,
            presence: Presence::default(),
            network: config.network,
            is_metered: true,
            view: config.view,
            layout: Layout::One,
            phone_speech: crate::kotlin::PhoneSpeech::default(),
            in_the_middle: None,
            open: config.open,
            page: AppPage::new(),
            lacks_offers_revision: 0,
            settled_offers: BTreeMap::new(),
            step: Step::Store,
            failures: 0,
            retry_at: None,
            asked: BTreeMap::new(),
            last_question: 0,
            meeting: None,
            doing: None,
            chats: Chatroom::default(),
            outbox_words: Default::default(),
            room_posts_words_changed: false,
            last_room_posts: Default::default(),
            commanding: None,
            papers,
            entrance: Entrance::default(),
            devices: NewDevices::new(config.seed, now),
            removing: Removing::new(
                // Nothing invented is in anybody's account.
                outside.removes_computers && config.computers == Computers::Real,
                config.seed,
                now,
            ),
            adding: Adding::new(config.seed, config.starts, now),
            registrations_to_keep: 0,
            alerting: Alerting::new(config.on_screen, now),
            leaving: None,
            leaving_number: 0,
            leaving_read: 0,
            uncertain_leave: false,
            ending: None,
            sharing: Sharing::default(),
            fields: Fields::default(),
            voicing: None,
            voice_folder: config.voice_folder,
            measuring,
            record_page: RecordPage::new(recording),
            storage_page: StoragePage::default(),
            calling: None,
            calls_told: CallsTold::default(),
            has_microphone: config.has_microphone,
            features: Features::new(outside.features.clone()),
            approval_keys: Default::default(),
            feature_changes: VecDeque::new(),
            feature_dispatch: FeatureDispatch::Open,
            revision: 0,
            waiting: Vec::new(),
            shorten: false,
            proofs: BTreeMap::new(),
            wants: Wants::default(),
            back_jobs: Jobs::default(),
            ran: now,
            outside,
        };
        work.recorder().is_in_front(config.front);
        work.records(Line::new("the app begins"));
        if work.view == View::Record {
            work.record_sees_the_view(&View::Record);
        }
        if work.view == View::Storage {
            work.storage_sees_the_view(&View::Storage, now);
        }
        work.hangs_up_what_runs();
        work.job(Job::Open);
        work
    }

    /// Takes one message.
    pub fn take(&mut self, message: Message, now: Time) {
        if let Message::Command(command, _) = &message
            && let Kind::Layout(layout) = command.kind
            && layout == self.layout
        {
            return;
        }
        self.runs(now);
        if let Message::Command(command, _) = &message
            && let Kind::Dock(DockCommand::Passes(_)) = command.kind
        {
            // Nobody else has to hear of it before the page is made.
            let Message::Command(command, given) = message else {
                return;
            };
            return self.command(command, given, now);
        }
        if let Message::Signal(_) = message {
            self.shows_the_middle(now);
        }
        match message {
            Message::Command(command, given) => self.command(command, given, now),
            Message::ContentReport(command, epoch) => self.report_content(command, epoch),
            Message::Signal(signal) => self.signal(signal, now),
            Message::Answered(number, answer) => _ = self.hears_an_answer(number, answer, now, now),
            // What a driver has said just before it was dropped is about an account that is over.
            Message::Report(_) if self.ending.is_some() => {}
            Message::Report(report) => self.hears(report, now),
            Message::Stored(stored) => self.stored(stored, now),
            Message::Drawn(done) => {
                self.easel.is_done();
                if matches!(
                    done.event,
                    Some(phone_pictures::Event::Drawn(
                        _,
                        phone_pictures::Drawn::Written { .. }
                    ))
                ) {
                    self.job(Job::NoteAge);
                }
                if let Some((round, bytes)) = done.counted {
                    self.has_counted(round, Part::Pictures(bytes));
                }
                if let Some(note) = done.note {
                    self.note(note);
                }
                if let (Some(event), Some(meeting)) = (done.event, &mut self.meeting) {
                    meeting.picture_event(event);
                }
            }
            Message::HasRead(done) => {
                self.desk.is_done();
                self.doing(|doing| doing.has_read(done, now.now()));
            }
            Message::InTheFolder(done) => {
                self.papers.documenting.was_done(done, now.now());
                self.documents_have_counted();
            }
            Message::ReadADocument(done) => {
                if matches!(
                    done,
                    reading::Done::Copied(_, Some(_))
                        | reading::Done::Written(_, _, Some(_))
                        | reading::Done::RecordWritten(_, Some(_))
                ) {
                    self.job(Job::NoteAge);
                }
                self.papers.documenting.was_read(done, now.now());
                self.documents_have_counted();
                for (page, which, is) in self.papers.documenting.take_written() {
                    self.chatting(|chatting| chatting.text_was_written(page, &which, is));
                }
                for (id, path) in self.papers.documenting.take_shared_records() {
                    let end = match path {
                        Some(path) => End::Shared(path),
                        None => End::Refused(Refused::Storage),
                    };
                    self.reply(id, end);
                }
            }
            Message::Colored(done) => self.has_colored(done),
            Message::Measured(measured) => self.was_measured(measured, now),
            Message::OfTheRecord(done) => self.record_was_read(done),
            Message::VideoNeeds(page, at, length) => {
                (self.papers.documenting).video_needs(page, at, length, now.now());
            }
            Message::PageNeeds(page, file, caller) => {
                (self.papers.documenting).page_needs(page, file, caller, now.now());
            }
            Message::DocumentGone(file) => self.papers.documenting.cannot_be_read(file),
            Message::ShowsAText(shown) => self.doing(|doing| doing.shows_the_document(shown)),
            Message::Near(chat, Some(rows)) => {
                let shows = self.rows_are_near(chat.clone(), rows, now);
                self.papers.shown_rows.push(RowsNews { chat, rows: shows });
            }
            Message::Near(chat, None) => self.papers.documenting.chat_is_left(&chat, now.now()),
            Message::Note(note) => self.note(note),
            Message::ChatShows(shows) => {
                self.doing(|doing| doing.chat_shows(shows, now.now()));
            }
            Message::Again(view) => self.again(view),
            Message::Fetched | Message::Wake => {}
            Message::FeatureDispatchCutoff => {
                self.feature_dispatch = FeatureDispatch::Reached;
                return;
            }
            Message::AgeWrite => self.job(Job::NoteAge),
            Message::DriverGone => self.driver_is_gone(),
            Message::StoreGone(why) => panic!("the thread of the storage has died: {why}"),
        }
        self.brings_in_line(false, now);
    }

    /// Everybody hears what they need of what has just happened. `is_quiet` says that nothing more waits to be heard.
    fn brings_in_line(&mut self, is_quiet: bool, now: Time) {
        self.hears_of_the_proof(now);
        self.look_at_joining(now);
        self.look_at_leaving();
        self.look_at_the_paired();
        self.carry(now);
        // Only now it's known whether the app still counts as being in front.
        let has_joined = self.entrance.has_joined();
        let had_a_key_name = self.devices.has_a_key_name();
        let has_news = self.look_at_devices(has_joined, now);
        if has_news || self.devices.has_a_key_name() != had_a_key_name {
            self.carry(now);
        }
        self.look_at_removal(now);
        self.look_at_adding(now);
        if self.notices_ring(now) && self.look_at_devices(has_joined, now) {
            self.carry(now);
        }
        self.look_at_chats(now);
        self.look_at_commands(now);
        self.pictures_follow(now);
        self.links_of_the_room_follow(now);
        self.look_at_documents(now);
        self.look_at_calls(now);
        self.look_at_lacks();
        self.look_at_voice(now);
        self.look_at_what_leaving_waits_for();
        self.look_at_alerts(has_joined, now);
        self.features.begins_a_moment();
        self.look_at_features(now);
        self.shows_voice_fields();
        let outbox_words = self
            .features
            .outbox_words(self.app_language, !self.has_network());
        if self.outbox_words != outbox_words {
            self.room_posts_words_changed = true;
            self.outbox_words = outbox_words;
            if let Some(meeting) = &mut self.meeting {
                meeting.show(Input::OutboxWords(self.outbox_words.clone()), now.now());
            }
        }
        if let Some(chatting) = &mut self.chats.chatting {
            chatting.use_outbox_words(self.outbox_words.clone(), now);
            chatting.names_the_sign_in(self.features.facts(), now);
        }
        if let Some(doing) = &mut self.doing
            && doing.asks_for_spending_names(self.features.facts())
        {
            self.carry(now);
        }
        let facts = self.features.facts();
        let chatting = self.chats.chatting.as_ref();
        if let Some((computer, id)) = chatting.and_then(|its| its.sign_in_of_the_pause(facts))
            && let Some(doing) = &mut self.doing
            && doing.asks_for_a_sign_in(&computer, &id, facts)
        {
            self.carry(now);
        }
        if let Some(meeting) = &mut self.meeting {
            meeting.look_at_shells_offer(&self.features);
            meeting.look_at_work_causes(&self.features, now.now());
        }
        self.look_at_the_job(now);
        self.look_at_presence(is_quiet, now);
        // A ticket can be granted before a session loss or a change to the live chat reaches the outbox.
        while self.doing.as_ref().is_some_and(Doing::has_granted_retries) {
            self.look_at_chats(now);
            self.doing(|doing| doing.dispatch_granted_retries(now.now()));
            self.carry(now);
        }
    }

    /// The page of the computers.
    fn look_at_the_paired(&mut self) {
        let Some(meeting) = &mut self.meeting else {
            self.page.change().computers = Vec::new();
            return;
        };
        let page = self.page.change();
        if let Some(rows) = meeting.paired_rows() {
            page.computers = rows;
            let is_paired = |key: &ComputerKey| page.computers.iter().any(|row| row.key == *key);
            self.proofs.retain(|key, _| is_paired(key));
        }
        for row in &mut page.computers {
            if let Some(proof) = self.proofs.get(&row.key) {
                row.proof = *proof;
            }
        }
    }

    /// Refresh the missing entries only when the paired sessions or their offers may have changed.
    ///
    /// What a computer has said for sure holds until it says something else for sure. A phone gets a new session each time somebody comes
    /// back to the app, and otherwise the entries that this computer doesn't have would stand there for a moment every time.
    fn look_at_lacks(&mut self) {
        let Some(meeting) = &mut self.meeting else {
            self.page.change().lacks.clear();
            self.settled_offers.clear();
            return;
        };
        let revision = self.features.offers_revision();
        let sessions_changed = meeting.paired_sessions_changed();
        if !sessions_changed && revision == self.lacks_offers_revision {
            return;
        }
        if sessions_changed
            && let Some(oldest) = meeting
                .paired_sessions()
                .filter_map(|(_, session)| session)
                .min()
        {
            self.features.forget_offers_before(oldest.0);
        }
        self.lacks_offers_revision = revision;
        let mut before = std::mem::take(&mut self.settled_offers);
        for (computer, session) in meeting.paired_sessions() {
            let now = session.map(|session| self.features.offered_in(Some(session.0)).offers);
            let settled = now.filter(Offers::is_settled);
            if let Some(offers) = settled.or_else(|| before.remove(computer)) {
                self.settled_offers.insert(computer.clone(), offers);
            }
        }
        let lacks = self.settled_offers.iter().filter_map(|(computer, offers)| {
            let parts = offers.missing_parts();
            let computer = computer.clone();
            (!parts.is_empty()).then_some(Lacks { computer, parts })
        });
        self.page.change().lacks = lacks.collect();
        let can_dismiss = (self.settled_offers.iter())
            .filter(|(_, offers)| {
                offers.of(
                    phone_wire::services::CINGULATE,
                    crate::permissions::WENT_BACK_SEEN,
                ) == phone_feature::Offer::Yes
            })
            .map(|(computer, _)| computer.clone())
            .collect();
        meeting.offers_went_back_seen(can_dismiss);
    }

    /// Gives a word of the driver to the part that it's for.
    fn hears(&mut self, report: Report, now: Time) {
        let report = match report {
            Report::LookNotSent(look) => {
                if self
                    .calling
                    .as_ref()
                    .is_some_and(|its| its.has_asked(look.0))
                {
                    self.tells_the_calls(now, |calling| calling.look_was_not_sent(look));
                    return;
                }
                // Other readers treat a look that didn't leave like any look with no answer.
                Report::Looked(look, None, None)
            }
            other => other,
        };
        if let Report::ChangeEnded(change, end) = &report {
            self.features
                .presence_change_ended(*change, matches!(end, ChangeEnd::Ran(_)));
        }
        match report {
            Report::Membership(membership) => self.join(membership, now),
            Report::ChangeEnded(change, end) if self.approval_keys.is_registering(change) => {
                self.approval_keys.registered(change, end);
            }
            Report::ChangeEnded(change, end)
                if self.papers.documenting.has_asked(LookNumber(change.0)) =>
            {
                (self.papers.documenting).change_ended(change, end, now.now());
            }
            Report::ChangeEnded(change, end)
                if (self.calling.as_ref()).is_some_and(|its| its.has_asked(change.0)) =>
            {
                self.tells_the_calls(now, |calling| calling.change_ended(change, end));
            }
            Report::ChangeEnded(change, end) => {
                self.doing(|doing| doing.change_ended(change, end, now.now()));
            }
            Report::ChangeLeaves(change) => {
                self.doing(|doing| doing.change_leaves(change, now.now()));
            }
            Report::ChangeHandedOver(change, session) => {
                self.features.change_handed_over(change, session.0);
            }
            Report::Looked(look, answer, _) if self.approval_keys.is_reading(look) => {
                self.approval_keys.answered(look, answer);
            }
            Report::Looked(look, answer, _) if self.vault_has_asked(look) => {
                self.vault_has_answered(look, answer, now);
            }
            Report::Looked(look, answer, _) if self.papers.documenting.has_asked(look) => {
                self.papers.documenting.looked(look, answer, now.now());
            }
            Report::Looked(look, answer, _)
                if (self.commanding.as_ref()).is_some_and(|its| its.has_asked(look)) =>
            {
                self.commanding(|commanding| commanding.looked(look, answer, now));
            }
            Report::Looked(look, answer, _)
                if (self.calling.as_ref()).is_some_and(|its| its.has_asked(look.0)) =>
            {
                self.tells_the_calls(now, |calling| calling.looked(look, answer));
            }
            Report::Looked(look, answer, session) => {
                let meeting = self.meeting.as_mut();
                let its_own = meeting.filter(|meeting| meeting.has_ordered(look));
                if let Some(meeting) = its_own {
                    meeting.looked(look, answer, now.now());
                } else if let Some(doing) = &mut self.doing {
                    doing.looked(look, answer, self.meeting.as_mut().zip(session), now.now());
                }
            }
            Report::Standing(account) => self.joining_begins(account, now),
            Report::Joining(event) => self.hears_of_joining(event, now),
            Report::PairingWith(pairing, computer) => self.pairs_with(pairing, computer),
            Report::AccountComputers(computers) => self.entrance.has_in_its_account(computers),
            Report::OwnName(name) => {
                if self.membership.signed_in && !self.is_leaving() {
                    self.knows_own_name(name);
                }
            }
            Report::ProofWanted {
                proof,
                key,
                challenge,
            } => self.signature_is_wanted(proof, key, challenge),
            Report::NewProofKeyWanted {
                proof,
                key,
                challenge,
            } => self.key_is_wanted(proof, key, challenge),
            Report::Devices(event) => {
                if matches!(event, phone_devices::Event::Connected) {
                    self.removal_hears_of_a_connection(now);
                }
                self.notices_hear_of_devices(&event, now);
                self.tell_devices(event, now);
            }
            Report::Deleting(event) => self.tell_asking(event, now),
            Report::ContentReported(id, status) => self.reply(id, End::ContentReported(status)),
            Report::Chat(report)
                if (self.commanding.as_ref()).is_some_and(|its| its.is_its_watch(&report)) =>
            {
                self.commanding(|commanding| commanding.watch_says(report, now));
            }
            Report::Chat(report)
                if (self.calling.as_ref()).is_some_and(|its| its.is_its_watch(&report)) =>
            {
                self.tells_the_calls(now, |calling| calling.watch_says(report));
            }
            Report::Chat(report) => self.hears_of_a_chat(report, now),
            Report::Feature(report) => self.features.hears(report, now.steady),
            Report::Offers(session, announced) => {
                let before = self.features.announced_in(session.0);
                if before.map_or_else(
                    || announced.offers != Offers::default(),
                    |before| before.offers != announced.offers,
                ) && let Some(meeting) = &mut self.meeting
                {
                    meeting.offers_changed();
                    // The first catalog comes with a new session, which already gets its own proof read.
                    if before
                        .is_some_and(|before| !before.offers.same_operations(&announced.offers))
                    {
                        meeting.reads_own_proof_again(session, now.now());
                    }
                }
                self.features.are_offered(session.0, announced);
                self.asks_late_for_secrets(session);
            }
            Report::ServiceWords(session, words) => {
                let wakes = self.features.service_words(session.0, &words);
                if let (Some(meeting), Some(doing)) = (&self.meeting, &mut self.doing)
                    && let Some((computer, _)) = meeting
                        .paired_sessions()
                        .find(|(_, known)| *known == Some(session))
                {
                    doing.knows_server_wake(computer, wakes, now.now());
                }
            }
            Report::Secrets(session, answer) => self.secrets_were_answered(session, answer, now),
            Report::Web(number, end) => self.features.has_fetched(number, end),
            // Only a call with Google's voices has something to send.
            Report::Posted(post, answer) => {
                self.tells_the_calls(now, |calling| calling.posted(post, answer));
            }
            Report::SignatureWanted { call, message } => {
                self.approval_is_wanted(call, message, now);
            }
            Report::ProofKeysAreOver => self.job(Job::KeysToDelete),
            Report::Departed(number) => self.has_departed(number),
            Report::DepartureRoundEnded => self.read_departure_readiness(),
            Report::Routed(end) => self.was_routed(end),
            Report::Left(review, end) => self.left(review, end, now),
            Report::LeavingToSign(review, message) => self.leaving_is_to_be_signed(review, message),
            Report::LeavePrepared(review, prepared) => self.leave_prepared(review, prepared),
            Report::Removing(report) => self.hears_of_removal(report, now),
            Report::Adding(report) => self.hears_of_adding(report, now),
            Report::AccountEnded(end) => self.account_has_ended(end, now),
            Report::AccountTrouble(trouble) => self.page.change().account_trouble = trouble,
            report => {
                let is_session = matches!(report, Report::SessionUp(..));
                if matches!(
                    report,
                    Report::SessionUp(..) | Report::SessionDown(..) | Report::PairingIdentity(..)
                ) {
                    self.adding_pairs_changed();
                }
                if let Some(meeting) = &mut self.meeting {
                    meeting.report(report, now.now());
                }
                if is_session {
                    self.tries_the_address_again();
                }
            }
        }
    }

    /// Carries what the two halves have to say to each other, and what the second one wants done, until neither has
    /// anything more.
    pub(crate) fn carry(&mut self, now: Time) {
        let captures_pairings = self.membership.signed_in && !self.is_leaving();
        while let (Some(meeting), Some(doing)) = (&mut self.meeting, &mut self.doing) {
            for fact in meeting.take_facts() {
                if let crate::doing::Fact::SessionUp(number) = &fact
                    && let Some(session) = meeting.session_of(*number)
                {
                    doing.knows_server_wake_on(
                        *number,
                        self.features.wakes_sleeping(session.0),
                        now.now(),
                    );
                }
                doing.hear(fact, now.now());
            }
            let wants = doing.wants();
            if meeting.may_differ() || wants != self.wants {
                let seen = meeting.see(&wants, &self.features);
                self.wants = wants;
                doing.sees(seen, now.now());
            }
            doing.names_go_on(now.now());
            doing.look_what_is_left(now.now());
            meeting.sessions_are_apart(doing.only_for_what_waits(), doing.held_back());
            let is_in_front = matches!(self.place, Place::Front);
            doing.look_at_signing(self.devices.has_a_key_name(), is_in_front, now.now());
            if captures_pairings {
                doing.look_for_pairing_pages(meeting, |session| {
                    self.features.offered_in(Some(session.0)).offers
                });
            }
            let list = doing.take();
            if list.is_empty() {
                break;
            }
            for what in list {
                self.carry_out(what, now);
            }
        }
        if self.back_waits.is_some() && !self.is_checking() && !self.entrance.is_pairing() {
            self.goes_back(now);
            // Both halves have something to save then, and Android may end the app before the next message comes.
            self.carry(now);
        }
    }

    fn carry_out(&mut self, what: Do, now: Time) {
        if let Do::KeysHeard(computer, heard) = what {
            return self.keys_were_heard(computer, heard, now);
        }
        if let Do::HereHeard(computer, heard) = what {
            return self.was_heard_where_the_person_is(computer, heard, now);
        }
        if let Do::TellVoice(news) = what {
            return self.voice_hears(news, now);
        }
        if let Do::TellTheChat(report) = what {
            return self.chatting(|chatting| chatting.hears(report, now));
        }
        if let Do::FeatureTapped(number, end) = what {
            return self.features.tapped(number, end);
        }
        if let Do::FeatureRegistered(number, end) = what {
            return self.features.registered(number, &end);
        }
        if let Do::RoomWasRead(read) = what {
            return self.room_was_read(read);
        }
        let what = match what {
            Do::RunEnded(id, end) => {
                return self.commanding(|commanding| commanding.has_ended(id, end, now));
            }
            Do::RunIsInDoubt(id, is) => {
                return self.commanding(|commanding| commanding.is_in_doubt(id, is, now));
            }
            Do::DetailsCame(chat, answer) => {
                return self.commanding(|commanding| commanding.details_came(&chat, answer, now));
            }
            Do::HasItsOwnPage(kind, card) => return self.opens_the_cards_own_page(kind, &card),
            what => what,
        };
        let is_leaving = self.is_leaving();
        let (Some(meeting), Some(doing)) = (&mut self.meeting, &mut self.doing) else {
            return;
        };
        match what {
            Do::KeysHeard(..)
            | Do::HereHeard(..)
            | Do::RoomWasRead(_)
            | Do::TellTheChat(_)
            | Do::TellVoice(_)
            | Do::RunEnded(..)
            | Do::RunIsInDoubt(..)
            | Do::DetailsCame(..)
            | Do::HasItsOwnPage(..)
            | Do::FeatureTapped(..)
            | Do::FeatureRegistered(..) => {}
            Do::Order(order) => {
                if let Order::Change { change, .. } = &order {
                    if doing.feature_call_of(*change).is_some() {
                        self.feature_changes.push_back((*change, order));
                        return;
                    }
                    if is_leaving {
                        // The person agreed to sign out without sending the pending changes.
                        let end = ChangeEnd::DidNotRun(NotRun::NoConnection);
                        return doing.change_ended(*change, end, now.now());
                    }
                }
                if let Order::Look { look, .. } = &order {
                    doing.scope_key_look(*look, meeting);
                }
                let look = match &order {
                    Order::Look { look, .. }
                    | Order::LookInSession { look, .. }
                    | Order::Fetch { look, .. } => Some(*look),
                    _ => None,
                };
                // Nobody asks a computer before there is a driver, except for a card whose page was opened that early.
                if !meeting.hand_on(order)
                    && let Some(look) = look
                {
                    doing.looked(look, None, None, now.now());
                }
            }
            Do::Job(job) => self.job(job),
            Do::Reply(id, end) => self.reply(id, end),
            Do::Ask(ask) => {
                self.ask_for(AskedFor::Check, ask);
            }
            Do::MakeSmaller(file, ask) => self.ask_for(AskedFor::Smaller(file), ask),
            Do::NotSmaller(file) => {
                self.take_back_all(|asked| *asked == AskedFor::Smaller(file.clone()));
            }
            Do::TakeBack => self.take_back_all(|asked| *asked == AskedFor::Check),
            Do::Sign {
                number,
                what,
                words,
                message,
            } => self.has_a_yes_signed(number, what, words, message, now),
            Do::EndSign(number) => {
                self.take_back_all(|asked| *asked == AskedFor::YesSignature(number));
            }
            Do::AskForTheApprovalKey => self.asks_for_the_approval_key(now),
            Do::SignByTap(number, message) => self.signs_by_tap(number, message, now),
            Do::EndSignByTap(number) => {
                self.take_back_all(|asked| *asked == AskedFor::SignatureByTap(number));
            }
            Do::SignTheStatement(statement) => self.signs_the_statement(statement),
            Do::DeleteTheSecondKey => self.deletes_the_second_key(),
            Do::Show(input) => meeting.input(input, now.now()),
            Do::ReadFleetAfterWake(number) => {
                meeting.reads_again(number, phone_views::Part::Fleet, now.now())
            }
            Do::Read(job) => self.desk.give(job),
            Do::Keep(computers, find) => meeting.keep(&computers, &find, now.now()),
            Do::PlaceIsOld(fonso) => meeting.place_is_old(&fonso, now.now()),
            Do::PlacesAreOld => meeting.places_are_old(now.now()),
            Do::Revoked(call, computer, end) => {
                meeting.revoke_ended(call, &end, &computer, now.now());
            }
            Do::WentBackSeen(seen, answered) => {
                meeting.permissions_went_back_seen(&seen, answered, now.now());
            }
            Do::Prepared(id, computer, answer) => {
                meeting.permissions_were_prepared(id, &computer, answer.as_ref(), now.now());
            }
            Do::PermissionsSigner(signer) => meeting.permissions_have_a_signer(signer),
            Do::PermissionsSigned(id, end) => meeting.permissions_were_signed(id, &end),
            Do::Published(computer, about, state) => {
                meeting.permissions_were_published(&computer, &about, &state, now.now());
            }
            Do::PermissionsMayDiffer(computer) => {
                meeting.permissions_may_differ(&computer, now.now())
            }
        }
    }

    /// When [`tick`](Self::tick) is due.
    pub fn wake_at(&self) -> Option<Millis> {
        let meeting = self.meeting.as_ref().and_then(Meeting::wake_at);
        let doing = self.doing.as_ref().and_then(Doing::wake_at);
        let joining = self.entrance.wake_at();
        let devices = self.devices.wake_at();
        let ending = self.ending.as_ref().and_then(|its| its.driver_until);
        // The chat counts on the clock that stands still while the phone sleeps. After a sleep the loop wakes too early for it
        // and works it out once more.
        let chatting = self.chats.chatting.as_ref().and_then(|chatting| {
            let left = chatting.wake_at()?.saturating_sub(self.ran.awake);
            Some(self.ran.steady.saturating_add(left.max(0)))
        });
        let times = [
            meeting,
            doing,
            joining,
            devices,
            self.alerting.wake_at(),
            ending,
            self.retry_at,
            self.back_waits,
            chatting,
            self.papers.documenting.wake_at(),
            self.voicing.as_ref().and_then(Voicing::wake_at),
            self.calling.as_ref().and_then(Calling::wake_at),
            self.commanding.as_ref().and_then(Commanding::wake_at),
            self.features.wake_at(),
            self.back_jobs.wake_at(),
            self.departure_wake_at(self.ran),
            self.presence.wake_at(),
            self.removal_wake_at(),
            self.adding_wake_at(),
        ];
        times.into_iter().flatten().min()
    }

    fn runs(&mut self, now: Time) {
        // The clocks are read separately and rounded to milliseconds. Only a gap beyond that can be time asleep.
        let steady = now.steady.saturating_sub(self.ran.steady);
        let awake = now.awake.saturating_sub(self.ran.awake);
        let slept = steady.saturating_sub(awake) > 2;
        self.ran = now;
        if let Some(meeting) = &mut self.meeting {
            if slept {
                meeting.phone_slept(now.now());
            }
            meeting.runs(now.now());
        }
    }

    pub fn tick(&mut self, now: Time) {
        self.runs(now);
        self.shows_the_middle(now);
        self.driver_must_be_gone(now);
        if self.retry_at.is_some_and(|at| at <= now.steady) {
            self.try_step();
        }
        if self.back_waits.is_some_and(|at| at <= now.steady) {
            self.tell_joining(phone_join::Event::TookTooLong, now);
            self.goes_back(now);
        }
        if self.entrance.wake_at().is_some_and(|at| at <= now.steady) {
            self.tell_joining(phone_join::Event::Tick, now);
        }
        if self.devices.wake_at().is_some_and(|at| at <= now.steady) {
            self.tell_devices(phone_devices::Event::Tick, now);
        }
        self.asking_tick(now);
        if let Some(meeting) = &mut self.meeting {
            meeting.tick(now.now());
        }
        if let Some(doing) = &mut self.doing {
            doing.tick(now.now());
        }
        self.chatting(|chatting| chatting.tick(now));
        self.commanding(|commanding| commanding.tick(now));
        self.papers.documenting.tick(now.now());
        self.waits_no_longer_for_secrets(now);
        self.voice_tick(now);
        self.call_tick(now);
        self.look_at_old_alerts(now);
        self.features.tick(now.steady);
        self.removal_tick(now);
        self.adding_tick(now);
        self.brings_in_line(true, now);
    }

    fn finish_feature_changes(&mut self, capped: bool, now: Time) {
        if capped && self.feature_dispatch != FeatureDispatch::Reached {
            if self.feature_dispatch == FeatureDispatch::Open && !self.feature_changes.is_empty() {
                // Hear the reports already queued, without waiting for a busy driver to stop sending more.
                self.tells_itself(Message::FeatureDispatchCutoff);
                self.feature_dispatch = FeatureDispatch::Waiting;
            }
            return;
        }
        self.feature_dispatch = FeatureDispatch::Open;
        self.hand_over_feature_changes(now);
    }

    /// Only calls of a feature's own wait here, in the order they were offered by `Doing`.
    pub(crate) fn hand_over_feature_changes(&mut self, now: Time) {
        use phone_feature::Dispatch;
        while let Some((change, mut order)) = self.feature_changes.pop_front() {
            let number = self
                .doing
                .as_ref()
                .and_then(|doing| doing.feature_call_of(change));
            if !self.is_leaving()
                && self.has_driver()
                && let Some(number) = number
                && let Order::Change {
                    session,
                    computer,
                    report_handoff,
                    ..
                } = &mut order
            {
                match self.features.begin_dispatch(number, now.now()) {
                    Dispatch::Refuse => {
                        self.reject_feature_change(change, now);
                        continue;
                    }
                    Dispatch::Paired => {}
                    Dispatch::Only(id) => *session = Some(crate::driver::SessionId(id)),
                }
                *report_handoff = self
                    .features
                    .reports_presence_handoff(number, change, computer);
                self.order(order);
            } else {
                self.reject_feature_change(change, now);
            }
        }
    }

    pub(crate) fn withdraw_feature_tap(&mut self, number: u64, now: Time) {
        self.features.withdraw_presence(number);
        let change = self
            .doing
            .as_ref()
            .and_then(|doing| doing.change_of_feature_tap(number));
        let Some(change) = change else {
            self.doing(|doing| doing.withdraw_waiting_feature_tap(number, now.now()));
            return;
        };
        if let Some(at) = self
            .feature_changes
            .iter()
            .position(|(its, _)| *its == change)
        {
            self.feature_changes.remove(at);
            self.reject_feature_change(change, now);
        } else {
            self.order(Order::WithdrawChange(change));
        }
    }

    fn reject_feature_change(&mut self, change: ChangeNumber, now: Time) {
        self.doing(|doing| doing.reject_feature_call(change, now.now()));
        self.carry(now);
        self.look_at_features(now);
    }

    /// Hands out what this turn has brought: what has to be written, in one go, and the news of each page.
    pub fn finish(&mut self, capped: bool) {
        if self.shows_the_middle(self.ran) {
            self.brings_in_line(false, self.ran);
        }
        self.look_at_the_failure_in_chat(self.ran);
        // The faces first, so that a row comes to the app together with its face if that is there already.
        let writes = self.draws_the_faces();
        self.counts_the_pictures();
        self.does_what_voicing_wants(self.ran);
        self.finish_feature_changes(capped, self.ran);
        self.measuring.rest();
        if let Some(meeting) = &mut self.meeting {
            let read = meeting.take_rooms_read();
            let (mut actions, whereabouts) = meeting.take_store_actions();
            self.rooms_were_read(
                read.into_iter()
                    .map(|(room, through)| phone_alerts::RoomRead { room, through }),
            );
            // The command that changes it has written it already.
            actions.retain(|action| !matches!(action, StoreAction::BellOrder(_)));
            if !actions.is_empty() {
                self.job(Job::Write(actions, whereabouts));
            }
        }
        for write in writes {
            self.job(Job::Genome(write));
        }
        if std::mem::take(&mut self.shorten) {
            self.job(Job::Shorten);
        }
        if let Some(about) = self.doing.as_mut().and_then(Doing::take_app_news) {
            about.write(self.page.change());
        }
        self.page.look_at_the_demo(self.computers);
        self.tell_departure_work(self.ran);
        if self.page.has_news()
            && self.shared.has_room(&View::App)
            && let Some(batch) = self.page.take()
        {
            self.shared.tell(batch);
        }
        self.tells_of_jobs();
        if self.devices.has_news() && self.shared.has_room(&View::Account) {
            let batch = self.devices.take();
            self.shared.tell(batch);
        }
        self.tells_of_the_record();
        self.tells_of_the_storage();
        self.tells_of_fields();
        // The drawing thread's results above may have given the call page its large picture since `look_at_calls` ran.
        self.shows_the_calls();
        self.tells_of_calls();
        self.hand_out_the_chat();
        // Whom the rows and a step name is known when they have been made, and the next turn can be far away.
        for write in self.draws_the_faces() {
            self.job(Job::Genome(write));
        }
        self.hand_out_the_commands();
        let mut showed_review_news = self.hand_out_the_document();
        self.works_on_colors();
        self.tells_of_sharing();
        self.hand_out_the_features();
        self.counts_what_is_stored();
        let pages = self.pages();
        let ran = self.ran;
        let Some(meeting) = &mut self.meeting else {
            return;
        };
        for job in meeting.take_permission_jobs() {
            // As in `job`: if its thread is gone, the message about that is on its way.
            let _ = self.jobs.send(job);
        }
        if meeting.permissions_have_news()
            && self.shared.has_room(&View::Permissions)
            && let Some(batch) = meeting.take_permissions(ran.now(), self.features.facts())
        {
            self.shared.tell(batch);
        }
        for view in pages {
            if meeting.has_news(&view)
                && self.shared.has_room(&View::of(view.clone()))
                && let Some(batch) = meeting.take(view)
            {
                if let phone_views::Content::Room(news) = &batch.content {
                    let is_whole = matches!(news.rows, phone_views::ListChange::Fresh(_));
                    self.papers.in_the_room.takes_a_batch(is_whole);
                }
                self.shared.tell(batch.into());
            }
        }
        self.hand_out_the_links_of_the_room();
        let question_in_front = self.review_view_is_in_front(&View::Question);
        let notes_in_front = self.notes_are_in_front();
        let Some(meeting) = &mut self.meeting else {
            return;
        };
        let Some(doing) = &mut self.doing else {
            return;
        };
        doing.question_is_in_front(question_in_front);
        // The list of a busy room changes with each of its posts, and nobody has to draw that while they look elsewhere.
        let is_seen = self.view == View::Rooms && meeting.has_news(&ViewId::Rooms);
        let posts_are_news = doing.has_news(&View::Rooms);
        if (is_seen || posts_are_news || self.room_posts_words_changed)
            && self.shared.has_room(&View::Rooms)
        {
            self.room_posts_words_changed = false;
            let shown = doing.take_posts(&self.outbox_words, |room| meeting.room_title(room));
            if is_seen || posts_are_news || self.last_room_posts != shown {
                self.last_room_posts = shown.clone();
                let mut batch = Batch::from(meeting.take_rooms());
                if let Content::Rooms { posts, .. } = &mut batch.content {
                    *posts = shown;
                }
                self.shared.tell(batch);
            }
        }
        for view in [View::Question, View::Approval, View::Notes, View::Version] {
            let in_front = match view {
                View::Question => question_in_front,
                View::Notes => notes_in_front,
                _ => false,
            };
            if doing.has_news(&view)
                && self.shared.has_room(&view)
                && let Some(batch) = doing.take_page(view, self.revision + 1)
            {
                showed_review_news |= in_front;
                self.revision += 1;
                self.shared.tell(batch);
            }
        }
        if showed_review_news {
            self.look_at_features(ran);
        }
    }

    pub(crate) fn review_view_is_in_front(&self, view: &View) -> bool {
        self.view == *view
            && self.counts_as_front()
            && self.features.on_top().is_none()
            && self.doing.is_some()
            && self.ending.is_none()
    }

    pub(crate) fn notes_are_in_front(&self) -> bool {
        self.review_view_is_in_front(&View::Notes)
            || (self.review_view_is_in_front(&View::Document) && self.notes_are_on_the_document())
    }

    /// For a job that has found no thread: its end comes with the next turn, as always.
    pub(crate) fn tells_itself(&self, message: Message) {
        let _ = self.inbox.send(message);
    }

    /// The pages that are kept up to date.
    fn pages(&self) -> Vec<ViewId> {
        let shown = self.view.clone().id();
        let is_of_one = |view: &ViewId| {
            matches!(
                view,
                ViewId::Filter | ViewId::Fonso(_) | ViewId::Details(_) | ViewId::Room(_)
            )
        };
        let shown = shown.filter(is_of_one);
        let beside = self.meeting.as_ref().and_then(Meeting::board_beside_chat);
        [ViewId::Home, ViewId::NeedsYou]
            .into_iter()
            .chain(shown)
            .chain(beside.cloned().map(ViewId::Fonso))
            .collect()
    }

    /// For tests.
    pub fn has_drawing_thread(&self) -> bool {
        self.easel.is_there()
    }

    /// Follows the faces, and has read and drawn what is needed for it. Gives what has to be written.
    fn draws_the_faces(&mut self) -> Vec<GenomeJob> {
        let ToDo {
            reads,
            writes,
            drawing,
            faces,
            gone,
        } = self.follow_the_faces();
        if !faces.is_empty() || !gone.is_empty() {
            self.job(Job::NoteFaces(faces, gone));
        }
        for read in reads {
            self.job(Job::Genome(read));
        }
        for job in drawing {
            self.easel.give(job);
        }
        self.easel.rest();
        writes
    }

    /// The pictures that are shown beside those of the lists: on the pages of the features, in the open chat, behind an `@` in the open
    /// room, and of the Fonso that an open proposal would retire.
    fn portraits(&self) -> Vec<Portrait> {
        let mut all = self.features.portraits().to_vec();
        let chatting = self.chats.chatting.as_ref();
        for portrait in chatting.map_or(&[][..], Chatting::portraits) {
            if !all.contains(portrait) {
                all.push(portrait.clone());
            }
        }
        let retired = self
            .wants
            .names
            .as_ref()
            .and_then(|its| its.retired.clone());
        all.extend(retired.map(|fonso| Portrait {
            of: Whose::Fonso(fonso),
            size: PortraitSize::Head,
        }));
        for fonso in (self.meeting.iter()).flat_map(Meeting::named_in_the_room) {
            let portrait = Portrait {
                of: Whose::Fonso(fonso.clone()),
                size: PortraitSize::Row,
            };
            if !all.contains(&portrait) {
                all.push(portrait);
            }
        }
        all
    }

    /// The large creature on the open page of a call, or `None` when no call page is open.
    fn call_want(&self) -> Option<phone_pictures::Want> {
        let fonso = self.calling.as_ref()?.shown_fonso()?;
        self.meeting.as_ref()?.call_want(&fonso)
    }

    /// Shows the faces that are there and asks for those that are needed, until nothing follows from it any more.
    fn follow_the_faces(&mut self) -> ToDo {
        let pages = self.pages();
        let mut to_do = ToDo::default();
        loop {
            // A page of a feature can show others after it has heard how the first ones look.
            let portraits = self.portraits();
            let call = self.call_want();
            let Some(meeting) = &mut self.meeting else {
                break;
            };
            // Without a loss nobody asks: a page without room makes the loop run once more when its batch was fetched.
            let has_room = |page: &ViewId| self.shared.has_room(&View::of(page.clone()));
            let hears_of_losses = meeting.is_gone() && pages.iter().all(has_room);
            let asker = self.wants.asker.as_ref();
            if !hears_of_losses && meeting.faces_are_right(asker, &portraits, call.as_ref()) {
                break;
            }
            to_do.add(meeting.follow_the_faces(asker, &portraits, call.as_ref(), hears_of_losses));
            // The head of an open question shows a face, too, and so do the pages of the features.
            self.carry(self.ran);
            self.look_at_features(self.ran);
        }
        to_do
    }

    pub(crate) fn give_the_easel(&mut self, job: easel::Job) {
        self.easel.give(job);
    }

    fn documents_have_counted(&mut self) {
        for (round, part) in self.papers.documenting.take_counted() {
            self.has_counted(round, part);
        }
    }

    pub(crate) fn job(&self, job: Job) {
        // The thread of the storage lives as long as this. If it has panicked, the message about that is on its way.
        let _ = self.jobs.send(job);
    }

    // The start

    /// Does what the start is waiting for, once more or for the first time.
    pub(crate) fn try_step(&mut self) {
        self.retry_at = None;
        match &self.step {
            Step::Store => self.job(Job::Open),
            Step::Unwrap(wrapped) => self.ask(Ask::UnwrapKeys(wrapped.clone())),
            Step::NewKey => self.job(Job::NewKey),
            Step::Over => {}
            Step::StartOver => {
                if let Some(ending) = &self.ending {
                    self.job(Job::StartOver(ending.why, ending.open.clone()));
                }
            }
        }
    }

    fn go_to(&mut self, step: Step) {
        self.step = step;
        self.failures = 0;
        self.try_step();
    }

    pub(crate) fn failed(&mut self, why: Closed, now: Time) {
        self.failures += 1;
        if why.passes() && self.failures < TRIES {
            self.retry_at = Some(now.steady.saturating_add(BETWEEN_TRIES));
            return;
        }
        self.page.change().stage = Stage::CantOpen {
            why,
            leaves: self.ending.as_ref().map(|ending| ending.why),
        };
        self.refuse_waiting(why);
    }

    fn ask(&mut self, ask: Ask) {
        self.ask_for(AskedFor::Keys, ask);
    }

    // The questions to Android

    pub(crate) fn ask_for(&mut self, what: AskedFor, ask: Ask) {
        self.last_question += 1;
        let number = self.last_question;
        let is_removal = |asked: &AskedFor| matches!(asked, AskedFor::RemovalSignature(_));
        if what.is_the_persons_word() && self.has_asked_for(is_removal) {
            // Two prompts would lie over each other, and nobody could say what they agree to. It's as if this one had been closed.
            self.asked.insert(number, what);
            self.tells_itself(Message::Answered(number, Answer::Cancelled));
            return;
        }
        self.asked.insert(number, what);
        if self.is_a_demo() {
            let answer = self.outside.demo_keys.answers(ask, self.ran);
            // It comes as a message of its own, as Android's would. Whoever has asked isn't ready for it in this moment.
            let _ = self.inbox.send(Message::Answered(number, answer));
        } else {
            self.shared.ask(Question { number, ask });
        }
    }

    pub(crate) fn is_a_demo(&self) -> bool {
        self.computers == Computers::Demo
    }

    pub(crate) fn has_asked_for(&self, is_it: impl Fn(&AskedFor) -> bool) -> bool {
        self.asked.values().any(is_it)
    }

    /// What this question was for. It's closed with that.
    pub(crate) fn was_asked(&mut self, number: QuestionNumber) -> Option<AskedFor> {
        self.asked.remove(&number)
    }

    /// The answers to these questions aren't needed any more.
    pub(crate) fn take_back_all(&mut self, isnt_needed: impl Fn(&AskedFor) -> bool) {
        for (number, _) in self.asked.extract_if(.., |_, asked| isnt_needed(asked)) {
            self.shared.take_back(number);
        }
    }

    /// Closes what is on the screen for this question. **The answer still counts,** as one for `closing`, because something may have happened
    /// before it's closed. `true` when the screens have never heard of the question: then no answer comes.
    pub(crate) fn take_back_and_wait(&mut self, what: &AskedFor, closing: AskedFor) -> bool {
        let its = self.asked.iter().find(|(_, asked)| *asked == what);
        let Some(number) = its.map(|(number, _)| *number) else {
            return false;
        };
        let was_unheard = self.shared.take_back(number);
        if was_unheard {
            self.asked.remove(&number);
        } else {
            self.asked.insert(number, closing);
        }
        was_unheard
    }

    pub(crate) fn order(&mut self, order: Order) {
        if let Some(meeting) = &mut self.meeting {
            meeting.hand_on(order);
        }
    }

    pub(crate) fn has_driver(&self) -> bool {
        self.meeting.as_ref().is_some_and(Meeting::is_linked)
    }

    pub(crate) fn can_report_content(&self) -> bool {
        matches!(self.place, Place::Front) && self.network.is_some()
    }

    pub(crate) fn is_in_front(&self) -> bool {
        matches!(self.place, Place::Front)
    }

    /// The app is in front, or it has left it only for a page of Android's and the computers haven't heard of it.
    pub(crate) fn counts_as_front(&self) -> bool {
        self.is_in_front() || self.back_waits.is_some()
    }

    /// The app has left the front, and the computers haven't heard of it, because Android checks the person or a pairing runs.
    pub(crate) fn is_away_for_a_moment(&self) -> bool {
        self.back_waits.is_some()
    }

    pub(crate) fn is_checking(&self) -> bool {
        let is_prompt = |asked: &AskedFor| {
            matches!(
                asked,
                AskedFor::LeavingSignature(_)
                    | AskedFor::Adding(_)
                    | AskedFor::FeatureSignature(_)
                    | AskedFor::FeatureTapSignature(..)
                    | AskedFor::FeatureCheck(_)
                    | AskedFor::FeaturePage(_)
            )
        };
        self.doing.as_ref().is_some_and(Doing::is_checking)
            || (self.commanding.as_ref()).is_some_and(Commanding::is_checking)
            || self.devices.is_asking()
            || self.has_asked_for(is_prompt)
    }

    /// The phone is in some network.
    pub(crate) fn has_network(&self) -> bool {
        self.network.is_some()
    }

    /// The phone has left its account.
    pub(crate) fn forget_the_devices(&mut self, now: Time) {
        self.devices.forget_account(self.seed, now);
        self.alerting = Alerting::default();
    }

    fn stored(&mut self, stored: Stored, now: Time) {
        if stored.is_about_what_the_person_wrote() {
            self.removal_hears_of_a_write();
        }
        match stored {
            Stored::Opened(Ok(start)) => self.opened(*start, now),
            Stored::Opened(Err(error)) => {
                self.note(Note::Store(error.clone()));
                self.page.change().storage_full = error == Error::Full;
                self.failed(Closed::of(&error), now);
            }
            Stored::Unlocked(Ok(unlocked)) | Stored::KeyKept(Ok(unlocked)) => {
                self.link(*unlocked, now);
            }
            Stored::Unreadable(seals, replaced) => {
                self.note(Note::AccountUnreadable(seals));
                self.was_replaced(replaced, now);
            }
            Stored::NewKey(Ok(key)) => self.ask(Ask::WrapKey(key)),
            Stored::Unlocked(Err(error))
            | Stored::KeyKept(Err(error))
            | Stored::NewKey(Err(error)) => {
                self.look_at(&error);
                self.failed(Closed::Keys, now);
            }
            Stored::Replaced(replaced) => self.was_replaced(replaced, now),
            Stored::PermissionsRead(kept) => {
                if let Some(meeting) = &mut self.meeting {
                    meeting.permissions_were_read(kept, now.now());
                }
            }
            Stored::PermissionsNotKept(error) | Stored::PairingBindingNotKept(error) => {
                self.note(Note::Store(error));
            }
            Stored::PairingBindingKept => self.adding_pairs_changed(),
            Stored::Genome(event, error) => {
                // Only the record hears of a full storage here. The person has lost nothing.
                if let Some(error) = error {
                    self.note(Note::Store(error));
                }
                if let (Some(event), Some(meeting)) = (event, &mut self.meeting) {
                    meeting.picture_event(event);
                }
            }
            Stored::Written(Ok(())) => self.page.change().storage_full = false,
            Stored::Written(Err(error)) => self.look_at(&error),
            Stored::ForCommand(id, wish, done) => {
                match (&done, wish) {
                    (Ok(()), Wish::BellOrder(order)) => {
                        // Not before it's written. If it can't be, the page and the reply say the same.
                        self.input(Input::BellOrder(order), now);
                    }
                    (Ok(()), Wish::AlertsOf(computer, on)) => {
                        self.input(Input::Alerts { computer, on }, now);
                    }
                    (Ok(()), Wish::ForgetLost) => {
                        self.page.change().lost = None;
                        self.page.change().signed_out = None;
                    }
                    (
                        Ok(()),
                        Wish::Draft(..)
                        | Wish::AddFile(..)
                        | Wish::RemoveFile(..)
                        | Wish::Stage(..)
                        | Wish::Unstage(_),
                    ) => {}
                    (Err(error), _) => self.look_at(error),
                }
                match done {
                    Ok(()) => {
                        self.page.change().storage_full = false;
                        self.reply(id, End::Done);
                    }
                    Err(Error::Full) => self.reply(id, End::Refused(Refused::StorageFull)),
                    Err(_) => self.reply(id, End::Refused(Refused::Storage)),
                }
            }
            Stored::Started(id, started) => {
                self.has_written(&started);
                self.doing(|doing| doing.line_started(id, started, now.now()));
            }
            Stored::LookedUp(id, known) => {
                if let Err(error) = &known {
                    self.look_at(error);
                }
                self.doing(|doing| doing.looked_up(id, known, now.now()));
            }
            Stored::RunLookedAt(id, found) => {
                if let Err(error) = &found {
                    self.look_at(error);
                }
                // What can't be read now is read again a moment later.
                let end = found.unwrap_or(None);
                self.commanding(|commanding| commanding.was_looked_at(id, end, now));
            }
            Stored::Outbox(number, stored) => {
                self.has_written(&stored);
                if let Ok(stored) = &stored {
                    self.fields.are(stored.edition.clone());
                    self.were_sent(stored.sent_from.clone(), now);
                }
                self.doing(|doing| doing.outbox_was_stored(number, stored, now.now()));
            }
            Stored::Files(number, stored) => {
                self.has_written(&stored);
                self.doing(|doing| doing.files_were_stored(number, &stored, now.now()));
            }
            Stored::DraftRead(id, field, read) => self.draft_was_read(id, field, read, now),
            Stored::ShareRead(id, share, files) => {
                if let Err(error) = &files {
                    self.look_at(error);
                }
                self.doing(|doing| doing.share_was_read(id, share, files, now.now()));
            }
            Stored::NoSuchFile(id) => {
                let gone = Refused::Files(FileTrouble::NotOnThisDevice);
                self.reply(id, End::Refused(gone));
            }
            Stored::PhotoIsThere(does) => self.doing(|doing| doing.on_photo(does, now.now())),
            Stored::AnswerRead(question, half) => {
                if let Err(error) = &half {
                    self.look_at(error);
                }
                self.doing(|doing| doing.answer_was_read(&question, half, now.now()));
            }
            Stored::AnswerKept(question, kept) => {
                self.has_written(&kept);
                self.doing(|doing| doing.answer_was_kept(&question, kept, now.now()));
            }
            Stored::NotesRead(document, found) => {
                if let Err(error) = &found {
                    self.look_at(error);
                }
                self.doing(|doing| doing.notes_were_read(&document, found, now.now()));
            }
            Stored::NotesKept(document, number, kept) => {
                self.has_written(&kept);
                self.doing(|doing| doing.notes_were_kept(&document, number, kept, now.now()));
            }
            Stored::ReviewRead(review, kept) => {
                self.doing(|doing| doing.review_was_read(&review, kept, now.now()));
            }
            Stored::Chat(stored) => self.a_chat_was_stored(stored, now),
            Stored::Voice(stored) => self.voice_was_stored(stored, now),
            Stored::DraftKept(id, field, draft, kept) => {
                self.draft_was_kept(id, field, &draft, kept, now);
            }
            Stored::Feature(stored) => self.feature_was_stored(stored),
            Stored::Call(stored) => self.call_was_stored(stored, now),
            Stored::Counted(counted) => self.storage_was_counted(counted),
            Stored::NotTidied(error) => {
                self.look_at(&error);
                self.doing(|doing| doing.not_tidied(now.now()));
            }
            Stored::SignInKept(kept) => {
                self.has_written(&kept);
                self.sign_in_was_kept(now);
            }
            Stored::AccountAddress(address) => {
                // The phone may have left the account meanwhile.
                self.page.change().account_address = address.filter(|_| self.membership.signed_in);
            }
            Stored::OwnDevice(device) => {
                self.entrance.is_known_as(device.as_deref());
                self.doing(|doing| doing.is_called(device, now.now()));
            }
            Stored::PairingBindingChecked(from, pairing, binding) => {
                let binding = match binding {
                    Ok(binding) => Some(binding),
                    Err(error) => {
                        self.note(Note::Store(error));
                        None
                    }
                };
                if let Some(meeting) = &mut self.meeting {
                    meeting.page_binding_checked(from, pairing, binding);
                }
            }
            Stored::MayHaveATapKey(noted) => {
                self.has_written(&noted);
                self.makes_the_second_key(noted.is_ok());
            }
            Stored::TapKeyKept(kept) => {
                self.has_written(&kept);
                self.doing(|doing| doing.second_key_was_kept(kept.is_ok(), now.now()));
            }
            Stored::DepositKey(key) => self.doing(|doing| doing.deposit_key_is(key)),
            Stored::DepositSecret(number, key) => self.features.has_the_deposit_key(number, key),
            Stored::YesKept(command, kept) => {
                self.has_written(&kept);
                self.doing(|doing| doing.yes_was_kept(command, kept, now.now()));
            }
            Stored::HireKept(command, kept) => {
                self.has_written(&kept);
                self.doing(|doing| doing.hire_was_kept(command, kept, now.now()));
            }
            Stored::YesForgotten(card, gone) => {
                self.has_written(&gone);
                self.doing(|doing| doing.yes_was_forgotten(card, gone, now.now()));
            }
            Stored::RecordsKept(computer, key, kept) => {
                self.has_written(&kept);
                self.doing(|doing| doing.records_were_kept(&computer, key, kept, now.now()));
            }
            Stored::Member(Ok(own)) => self.devices.found(own),
            Stored::AskingKept(kept) => {
                self.has_written(&kept);
                self.asking_was_kept(now);
            }
            Stored::Member(Err(error)) => self.look_at(&error),
            Stored::PhoneKeysLookedAt(looked) => self.phone_keys_were_looked_at(looked, now),
            Stored::PhoneKeysPut(put) => self.phone_keys_were_put(put, now),
            Stored::SecretsPut(from, put) => self.secrets_were_put(&from, put, now),
            Stored::SenderKeysPut(from, takes_secret_ids, put) => {
                self.sender_keys_were_put(&from, takes_secret_ids, put, now);
            }
            Stored::ToAcknowledge(from, found) => {
                self.looked_what_to_acknowledge(&from, found, now);
            }
            Stored::OldAlerts(found) => self.old_alerts_were_found(found, now),
            Stored::AlertsOver(over) => self.alerts_are_over(over),
            Stored::StoppedTold(told) => self.stopped_were_told(told),
            Stored::KeysToDelete(names) => self.keys_are_over(names),
            Stored::RestRead(read, rest) => self.rest_was_read(read, rest, now),
            Stored::LossesRead(read, losses) => self.losses_were_read(read, losses, now),
            Stored::ChecklistsRead(reply) => self.checklists_were_read(reply, now),
            Stored::Adding(ticket, report) => self.adding_stored(ticket, report, now),
            Stored::ChecklistsSaved(ticket, saved) => {
                self.checklists_were_saved(ticket, saved, now);
            }
            Stored::RegistrationKept(result) => self.registration_was_kept(result),
            Stored::Unpaired(unpaired) => self.was_unpaired(unpaired, now),
            Stored::UnpairedAfterRemoval(pairing, unpaired) => {
                self.was_unpaired_after_removal(&pairing, unpaired, now);
            }
            Stored::DepartureReadiness(until) => self.departure_readiness_was_read(until),
            Stored::StartedOver(over) => self.has_started_over(over, now),
        }
    }

    /// A new, empty `sent.db` has taken the place of one with secrets that nobody can open.
    fn was_replaced(&mut self, replaced: Result<PutAside, Error>, now: Time) {
        match replaced {
            Ok(aside) => {
                self.page.change().lost = Some(aside.reason);
                self.note(Note::PutAside(aside));
                self.has_nothing_old();
                // Its own keys were in the old file, too.
                self.entrance.is_known_as(None);
                self.join(Membership::default(), now);
                self.papers.documenting.signs_out(now.now());
                // Everything that was sent before stood in the old file, too.
                self.keeps_chats(Vec::new(), KeptCards::default(), Vec::new(), now);
                self.features.begin_anew();
                if let Some(meeting) = &mut self.meeting {
                    meeting.input(Input::ReviewSeen(None), now.now());
                }
                if self.doing.is_some() {
                    self.begins_to_do(Found::default(), now);
                }
                self.go_to(Step::NewKey);
            }
            Err(error) => {
                // The store is closed now, and the old file is where it was.
                self.note(Note::Store(error));
                self.go_to(Step::Store);
            }
        }
    }

    pub(crate) fn doing(&mut self, tell: impl FnOnce(&mut Doing)) {
        if let Some(doing) = &mut self.doing {
            tell(doing);
        }
    }

    /// A write shows whether the storage takes anything.
    pub(crate) fn has_written<T>(&mut self, written: &Result<T, Error>) {
        match written {
            Ok(_) => self.page.change().storage_full = false,
            Err(error) => self.look_at(error),
        }
    }

    /// The second half of the loop begins with what was left at the end of the last core.
    fn begins_to_do(&mut self, mut found: Found, now: Time) {
        if self.meeting.is_none() {
            return;
        }
        self.fields.are(found.editions.iter().cloned());
        let voice = FoundVoice {
            files: std::mem::take(&mut found.voice.files),
            kept: found.voice.kept.clone(),
        };
        self.begins_to_listen(voice, &found.notes, now);
        let Some(meeting) = &mut self.meeting else {
            return;
        };
        let paired = meeting.paired();
        let ends = std::mem::take(&mut found.call_ends);
        let agreed = std::mem::take(&mut found.may_call);
        self.begins_to_call(ends, agreed, &paired, now);
        let Some(meeting) = &mut self.meeting else {
            return;
        };
        let runs = found.runs.clone();
        let beginning = Beginning {
            lasting_offset: now.lasting_offset(),
            found,
            paired: meeting.paired(),
            decimal_mark: self.decimal_mark,
            files_folder: self.files_folder.clone(),
            seed: self.seed,
            record: self.outside.record.clone(),
            in_back: matches!(self.place, Place::Back { .. }),
        };
        let mut doing = Doing::start(beginning, now.now());
        doing.changes_phone_speech(self.phone_speech);
        doing.changes_app_language(self.app_language);
        doing.has_news_of_all_messages();
        self.doing = Some(doing);
        self.commanding = Some(Commanding::start(runs, self.decimal_mark, now));
        self.wants = Wants::default();
    }

    /// What a failed write means beyond itself.
    pub(crate) fn look_at(&mut self, error: &Error) {
        if *error == Error::OldEdition {
            // The storage is fine, and the screen reads the field anew.
            return;
        }
        self.note(Note::Store(error.clone()));
        match error {
            Error::Full => self.page.change().storage_full = true,
            // Only opening it anew finds out what is still good, and puts the file aside if it has to.
            Error::Damaged => panic!("sent.db is damaged"),
            _ => {}
        }
    }

    /// Kotlin deletes what it still has of an account before. Not for a demo: that has never had one, and the notifications on the
    /// screen are none of its own.
    fn has_nothing_old(&self) {
        if !self.is_a_demo() {
            self.shared.delete_the_old(Vec::new());
        }
    }

    fn opened(&mut self, start: Start, now: Time) {
        self.file_name = start.file_name;
        self.note(Note::Cache(start.cache_start));
        self.page.change().storage_full = false;
        if let Some(aside) = start.put_aside {
            self.page.change().lost = Some(aside.reason);
            self.note(Note::PutAside(aside));
        }
        let signed_out = start.signed_out.as_deref();
        self.page.change().signed_out = signed_out.and_then(SignedOut::read);
        if !start.membership.signed_in {
            // The app may have ended before Kotlin had deleted what it has of the last account.
            self.has_nothing_old();
        }
        if self.meeting.is_some() {
            self.join(start.membership, now);
        } else {
            self.membership = start.membership;
            self.deletion_sees_the_view(now);
            let pictures = phone_pictures::Found {
                files: start.pictures,
                genomes: start.genomes,
                kinds: Library::kinds(),
                sizes: self.sizes,
                in_front: matches!(self.place, Place::Front),
            };
            let mut meeting = Meeting::new(
                start.saved,
                start.restored,
                pictures,
                &self.membership,
                self.view.clone(),
                self.outside.record.clone(),
                now,
            );
            if self.layout.is_desk() {
                meeting.changes_layout(true, None, now.now());
            }
            if self.network.is_none() {
                meeting.network(false, now.now());
            }
            meeting.metered(self.is_metered, now.now());
            meeting.input(Input::Language(self.app_language), now.now());
            meeting.show(Input::OutboxWords(self.outbox_words.clone()), now.now());
            meeting.permissions_use_language(self.app_language);
            let seen = start
                .seen_failures
                .into_iter()
                .map(|(fonso, at)| (fonso.into(), at))
                .collect();
            meeting.input(Input::SeenFailures(seen), now.now());
            self.meeting = Some(meeting);
            self.keeps_chats(start.chats, start.cards, start.chat_levels, now);
            // In this order: what was sent before the end, then the page that was open, and only then the commands that
            // are given again.
            self.begins_to_do(start.sent, now);
            self.carry(now);
            self.features.begin(start.features);
            self.storage_can_be_counted(now);
            if self.open.is_none() && self.view == View::Permissions {
                self.open = Some(OpenPage::Permissions(PermissionsForm::Holders));
            }
            if let Some(page) = self.open.take() {
                let is_shown = match page {
                    OpenPage::Question { .. } => self.view == View::Question,
                    OpenPage::Approval(_) => self.view == View::Approval,
                    OpenPage::Notes(_) => self.view == View::Notes,
                    OpenPage::Document(_) => self.view == View::Document,
                    OpenPage::Card(_) | OpenPage::SetupRequest(_) => self.view == View::Account,
                    OpenPage::Chat(_) | OpenPage::Transcript(_) => self.view == View::Chat,
                    // The chat that they lie over ended with the last core.
                    OpenPage::Step(_) | OpenPage::Search(_) => false,
                    OpenPage::Permissions(_) => self.view == View::Permissions,
                };
                if is_shown {
                    // One of a computer that isn't paired any more has no page.
                    let _ = self.opens(page, now);
                }
            }
        }
        // The pages are there, and whoever looks at them needn't wait for the keys.
        self.page.change().stage = stage_of(&self.membership);
        for (command, given) in std::mem::take(&mut self.waiting) {
            self.command(command, given, now);
        }
        match start.key {
            KeyState::Wrapped(key) => self.go_to(Step::Unwrap(key)),
            KeyState::None => self.go_to(Step::NewKey),
            // One that was opened a moment ago is never open for secrets.
            KeyState::Open => {}
        }
    }

    /// Everything is open: from here on there is a driver, and the computers are connected.
    fn link(&mut self, mut unlocked: Unlocked, now: Time) {
        self.step = Step::Over;
        self.failures = 0;
        self.features.unseal(std::mem::take(&mut unlocked.sealed));
        self.page.change().stage = stage_of(&self.membership);
        let Some(meeting) = &mut self.meeting else {
            return;
        };
        if !meeting.is_linked() {
            self.entrance.found(unlocked.sign_in);
            self.devices.found(unlocked.own);
            if self.membership.signed_in {
                self.page.change().own_name = unlocked
                    .phone_name
                    .clone()
                    .or_else(|| unlocked.preferred_phone_name.clone());
            }
            if let Some(name) = unlocked.preferred_phone_name.or(unlocked.phone_name) {
                self.phone_name = name;
            }
            let reports = Reports::new(self.inbox.clone());
            // Nobody else in the loop holds the store, or it could never be replaced.
            let mut driver = (self.outside.driver)(reports, unlocked.library);
            driver.take(Order::Named(self.phone_name.clone()));
            driver.take(Order::AppVersion(self.app_version.clone()));
            if let Some(network) = &self.network {
                // Before the first link begins, and before anything else that could want to go to the internet.
                driver.take(told(network));
            }
            let front = matches!(self.place, Place::Front);
            meeting.link(
                driver,
                self.file_name.clone(),
                self.seed,
                self.network.is_some(),
                front,
                now.now(),
            );
            if self.alerting.may_come() {
                meeting.alerts(true, now.now());
            }
        }
        self.entrance.is_known_as(unlocked.own_device.as_deref());
        self.page.change().account_address = unlocked.account_address;
        self.doing(|doing| {
            doing.is_called(unlocked.own_device, now.now());
            doing.second_key_was_found(unlocked.tap_key);
            doing.unlocked(unlocked.yeses, unlocked.records, unlocked.hires, now.now());
        });
        self.keys_are_over(unlocked.keys_to_delete);
        self.read_departure_readiness();
        // The first page is on the screen since long ago, so nobody waits for the storage now.
        self.job(Job::ClearUp);
        self.papers.documenting.begins();
    }

    /// The account or the paired computers are others now.
    pub(crate) fn join(&mut self, membership: Membership, now: Time) {
        let before = std::mem::replace(&mut self.membership, membership);
        if !self.membership.signed_in {
            if before.signed_in {
                self.shared.revoke_content_reports();
            }
            self.page.change().account_address = None;
            self.page.change().own_name = None;
            self.back_jobs.forget_departure_readiness();
        } else if !before.signed_in {
            self.job(Job::AccountAddress);
            self.read_departure_readiness();
        } else if self.back_jobs.departs_enabled()
            && self.membership.pairings.last() > before.pairings.last()
        {
            // A new pairing may have retired the departure for its computer.
            self.read_departure_readiness();
        }
        if let Some(meeting) = &mut self.meeting {
            meeting.pair(&self.membership, now.now());
            self.presence.are_paired(&meeting.paired());
        }
        self.joining_hears_of_the_membership(now);
        self.deletion_sees_the_view(now);
        if !matches!(self.page.change().stage, Stage::CantOpen { .. }) {
            self.page.change().stage = stage_of(&self.membership);
        }
    }

    // The app

    fn signal(&mut self, signal: Signal, now: Time) {
        match signal {
            Signal::Front(on_screen) => {
                self.recorder().is_in_front(true);
                self.records(Line::new("the app is in front"));
                self.alerting.has_returned(on_screen, now);
                self.shared.set_front(true, now.awake);
                self.devices.tries_again();
                self.doing(Doing::looks_at_the_approval_key);
                self.tell_joining(phone_join::Event::Front, now);
                if self.back_waits.take().is_some() {
                    // The computers have never heard that it was away.
                    self.place = Place::Front;
                    self.adding_front(now);
                    self.phone_leaving_returns(now);
                    return;
                }
                if let Place::Back { since } = std::mem::replace(&mut self.place, Place::Front) {
                    self.adding_front(now);
                    if let Some(meeting) = &mut self.meeting {
                        meeting.front(now.steady.saturating_sub(since), now.now());
                        self.doing(|doing| doing.front(now.now()));
                        self.chatting(|chatting| chatting.front(now));
                    }
                    self.phone_leaving_returns(now);
                }
            }
            Signal::Back => {
                self.abandon_call_selection(now);
                self.records(Line::new("the app has left the front"));
                self.recorder().is_in_front(false);
                // Android may end the app from now on.
                self.on_the_record(record_page::Job::Flush);
                self.shared.set_front(false, now.awake);
                self.tell_joining(phone_join::Event::Back, now);
                if let Place::Front = self.place {
                    self.place = Place::Back { since: now.steady };
                    self.adding_back(now);
                    self.phone_leaving_goes_back();
                    if self.entrance.is_pairing() {
                        let until = now.steady.saturating_add(PAIRING_IN_THE_BACK);
                        self.back_waits = Some(until);
                        // Android may end the app all the same.
                        self.input(Input::Leaving, now);
                    } else if self.is_checking() {
                        // Android's page for the check has taken the app out of the front. The answer needs a session.
                        let until = now.steady.saturating_add(CHECK_IN_THE_BACK);
                        self.back_waits = Some(until);
                    } else {
                        self.goes_back(now);
                    }
                }
            }
            Signal::WorkEnds => self.job_is_cut_off(),
            Signal::Locked => {
                self.abandon_call_selection(now);
                self.adding_was_locked(now);
                self.runs_nothing_when_locked();
                self.doing(|doing| doing.was_locked(now.now()));
                self.features.were_locked();
                self.is_locked = true;
            }
            Signal::Unlocked => self.is_locked = false,
            Signal::Network(network) => self.is_in(network, now),
            Signal::Metered(is_metered) => {
                self.is_metered = is_metered;
                if let Some(meeting) = &mut self.meeting {
                    meeting.metered(is_metered, now.now());
                }
            }
            Signal::TimeChanged => {
                self.time_changes = self.time_changes.wrapping_add(1);
                self.chatting(|chatting| chatting.time_changed(now));
                self.input(Input::Tick, now);
                if let Some(meeting) = &mut self.meeting {
                    meeting.permissions_look_at_the_clock();
                }
            }
            Signal::AppLanguage { code } => {
                let language = phone_feature::causes::app_language(&code);
                if self.app_language != language {
                    self.app_language = language;
                    self.chatting(|chatting| chatting.use_language(language, now));
                    self.joining_uses_language();
                    self.asking_uses_language();
                    self.doing(|doing| doing.changes_app_language(language));
                    if let Some(meeting) = &mut self.meeting {
                        meeting.input(Input::Language(language), now.now());
                        meeting.permissions_use_language(language);
                    }
                }
            }
            Signal::LocalNetwork(may) => self.may_use_the_home_network(may),
            Signal::Alerts(said) => self.alerts_are(said, now),
            Signal::AccountAlert => self.tell_devices(phone_devices::Event::AlertCame, now),
            Signal::AdditionAlert => self.notices_hear(phone_add::Heard::AlertCame, now),
            Signal::ReviewAlert(review) => {
                self.doing(|doing| doing.review_alert(&review, now.now()));
            }
            // The pages are small, and nothing else is kept in memory yet.
            Signal::LowMemory => {}
            Signal::Sizes(sizes) => {
                self.sizes = sizes;
                if let Some(meeting) = &mut self.meeting {
                    meeting.sizes(sizes);
                }
            }
            Signal::DocumentGone(file) => self.papers.documenting.cannot_be_read(file),
            Signal::Call(report) => self.call_reports(report, now),
            Signal::PictureGone(file) => {
                let meeting = self.meeting.as_ref();
                if let Some(check) = meeting.and_then(|meeting| meeting.cant_be_read(file)) {
                    self.easel.give(check);
                }
            }
        }
    }

    /// The phone is in this network now.
    fn is_in(&mut self, network: Option<PhoneNetwork>, now: Time) {
        let before = std::mem::replace(&mut self.network, network);
        if before.is_some() && self.network.is_none() {
            self.shared.revoke_content_reports();
        }
        let goes_on = |one: &Option<PhoneNetwork>, other: &Option<_>| match (one, other) {
            (Some(one), Some(other)) => one.goes_on_in(other),
            (None, None) => true,
            _ => false,
        };
        let is_kept = goes_on(&before, &self.network);
        if is_kept && goes_on(&self.network, &before) {
            return;
        }
        let is_only_the_proxy = match (&before, &self.network) {
            (Some(before), Some(now)) => {
                before.connections == now.connections && before.proxy != now.proxy
            }
            _ => false,
        };
        // Never which proxy: that tells where somebody works.
        self.records(Line::new(match (&self.network, is_kept) {
            (None, _) => "the phone has no network",
            (Some(_), true) => "the phone has other addresses in the same network",
            (Some(_), false) if is_only_the_proxy => "the proxy of the network has changed",
            (Some(_), false) => "the phone is in another network",
        }));
        self.tells_the_network();
        if self.network.is_some() {
            self.notices_online(now);
            self.adding_online(now);
        }
        // When only addresses were added, for example those of IPv6, which come up to two seconds after the first ones, what is
        // connected stays good, and the keeper has nothing to check.
        if let Some(meeting) = self.meeting.as_mut().filter(|_| !is_kept) {
            meeting.network(self.network.is_some(), now.now());
        }
    }

    /// The driver has to know in which networks the phone is, because an address in another one can lead to a stranger, and nothing may go past
    /// a proxy. While there's no network it keeps what it knows: nothing can be reached anyway.
    fn tells_the_network(&mut self) {
        if let Some(network) = self.network.as_ref().filter(|_| self.has_driver()) {
            self.order(told(network));
        }
    }

    /// The app has left the front, and nothing holds it there any more.
    fn goes_back(&mut self, now: Time) {
        self.back_waits = None;
        let Some(meeting) = &mut self.meeting else {
            return;
        };
        if let Some(chatting) = &mut self.chats.chatting {
            chatting.back(now);
        }
        let keep = self.doing.as_mut().map(|doing| doing.back(now.now()));
        meeting.back(&keep.unwrap_or_default(), now.now());
        self.shorten = true;
    }

    fn again(&mut self, view: View) {
        self.note(Note::Again(view.clone()));
        match (view.clone().id(), &mut self.meeting) {
            (Some(id), Some(meeting)) => {
                meeting.start_over(id);
                // The posts are elsewhere, and they alone make this page come also while it isn't shown.
                self.doing(|doing| doing.start_over(&view));
            }
            (None, _) if view == View::App => self.page.start_over(),
            (None, _) if view == View::Account => self.devices.start_over(),
            _ if view == View::Document => self.papers.documenting.starts_over(),
            _ if view == View::Chat => {
                let now = self.ran;
                self.chatting(|chatting| chatting.start_over(now));
            }
            _ if view == View::Commands => self.commanding(Commanding::starts_over),
            _ if view == View::Step => self.chatting(Chatting::step_starts_over),
            _ if view == View::Search => self.chatting(Chatting::search_starts_over),
            _ if let View::Feature(name) = &view => self.features.starts_over(name),
            (None, Some(meeting)) if view == View::Permissions => meeting.permissions_start_over(),
            _ if view == View::Record => self.record_page.start_over(),
            _ if view == View::Storage => self.storage_page.start_over(),
            _ if view == View::Fields => self.fields.start_over(),
            _ if view == View::Calls => self.calls_told.start_over(),
            (None, _) if matches!(view, View::Share { .. } | View::Shortcuts) => {
                self.sharing.start_over(&view);
            }
            _ => self.doing(|doing| doing.start_over(&view)),
        }
    }

    pub(crate) fn input(&mut self, input: Input, now: Time) {
        if let Some(meeting) = &mut self.meeting {
            meeting.input(input, now.now());
        }
    }

    pub(crate) fn recorder(&self) -> &Recorder {
        &self.outside.recorder
    }

    pub(crate) fn note(&self, note: Note) {
        (self.outside.record)(note);
    }
}

/// What the driver hears of a network.
fn told(network: &PhoneNetwork) -> Order {
    Order::Network {
        addresses: network.addresses.clone(),
        proxy: network.proxy.clone(),
    }
}
