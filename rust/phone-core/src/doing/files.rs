//! The files of messages, and what the photos of answers have in common with them: how they get from the app's folder to the
//! computer, before their message or answer goes. What is only about the photos of answers stands in
//! [`photos`](super::photos).
//!
//! `chat_files` decides what is asked next. Here it gets everything that it has to know, and this table says from whom:
//!
//! | From | To | Rule |
//! |---|---|---|
//! | the outbox's first write of a message | `chat_files`, as `Has` | when the write is handed over, and not at the tap: the same command can come twice, and by then the files may be those of another message |
//! | the outbox's word about the files of a message | `chat_files` | as it is |
//! | `chat_files`: what has become of them | the outbox | as it is |
//! | `chat_files`' `Write` | the storage | through the same queue as the outbox's writes, in the order given |
//! | `chat_files`' `Call` | `phone_changes`, as a ticket | all of them for one computer in [`Order::UPLOADS`], so that they hold up nothing but each other |
//! | the driver: a piece leaves | `chat_files` | how large the next one is depends on this moment |
//! | `chat_files`' `MakeSmaller` | Android | as a question. It can be answered late, twice or never |
//! | `session.details` | `chat_files`, as `Takes` | asked for once in each session, when files have to come to a chat whose limits aren't known, or when somebody else has asked for it, see [`details`](super::details) |
//! | how far the files are | whoever shows the message | only while the page says that it waits for them, and twice a second at most |
//!
//! No file is ever read here. The driver gets a path and a place in it, and reads the piece when it really leaves.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use chat_files::{Action, Call, Change, Event, File, Kept, Limits, OwnerId, Record, WriteId};
use chat_outbox::{
    Address, FileId, FileTrouble, FilesSay, MessageId, NotRun as Their, Outcome, State, WaitsFor,
};
use phone_changes::{Answer, Order, Ticket};
use phone_store::{Error, FileOwner, KeptFile, SentFile};
use phone_views::{ComputerKey, FonsoId, Millis, Now};
use upload_pieces::read_attachment_limits;

use super::ends::outcome_for_the_outbox;
use super::photos::owner_of_kept;
use super::{Do, Doing};
use crate::calls;
use crate::driver::{Carries, ChangeEnd, FilePiece, NotRun};
use crate::kotlin::{Ask, SmallerPhoto};
use crate::pages::InField;
use crate::storing::Job;
use crate::voicing::VoiceNews;

/// The library gives a call up after this time.
const CALL: Millis = 30_000;

/// The page hears no sooner than this again how far the files are.
const BETWEEN_NEWS: Millis = 500;

pub(super) struct Files {
    machine: chat_files::Files,
    /// The app's folder for them.
    folder: PathBuf,
    /// Every file that this core knows of, whoever it belongs to. The storage decides whose each one is.
    known: BTreeMap<FileId, File>,
    /// What waits for its turn, or is out.
    calls: BTreeMap<Ticket, Call>,
    /// The smaller photos in each write that isn't confirmed.
    replacing: BTreeMap<WriteId, Vec<File>>,
    /// Whose files have to come to which chat just now.
    bringing: BTreeMap<OwnerId, Address>,
    /// What each chat takes, as far as its computer has said it in this session.
    limits: BTreeMap<Address, Limits>,
    /// The chats whose limits were asked for in this session.
    asked: BTreeSet<Address>,
    /// The photos that Android is asked to make smaller, and whose each one is.
    shrinking: BTreeMap<FileId, OwnerId>,
    /// Whose files have got further since the page has heard of it.
    further: BTreeSet<FonsoId>,
    told_at: Option<Millis>,
}

impl Files {
    pub fn start(kept: Vec<KeptFile>, folder: PathBuf, now: Now) -> Self {
        let mut known = BTreeMap::new();
        let mut on_their_way = Vec::new();
        for KeptFile {
            owner,
            file,
            upload,
        } in kept
        {
            let file = file_of(file);
            known.insert(file.id.clone(), file.clone());
            let owner = match owner {
                FileOwner::Message(id) => OwnerId::new(id),
                // An answer doesn't go on by itself after a start. What is there of its photos is still good for the next tap.
                FileOwner::Question(question, field) => owner_of_kept(&question, field),
                // What belongs to a draft has no way to go yet.
                FileOwner::Draft(_) | FileOwner::Staged(_) => continue,
            };
            on_their_way.push(Kept {
                owner,
                file,
                record: upload.map(Record::new),
            });
        }
        Self {
            machine: chat_files::Files::start(on_their_way, now.steady),
            folder,
            known,
            calls: BTreeMap::new(),
            replacing: BTreeMap::new(),
            bringing: BTreeMap::new(),
            limits: BTreeMap::new(),
            asked: BTreeSet::new(),
            shrinking: BTreeMap::new(),
            further: BTreeSet::new(),
            told_at: None,
        }
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let news = self.told_at.filter(|_| !self.further.is_empty());
        let news = news.map(|at| at.saturating_add(BETWEEN_NEWS));
        self.machine.wake_at().into_iter().chain(news).min()
    }

    /// These of them, in this order. One that nobody knows is left out.
    pub fn named(&self, files: &[FileId]) -> Vec<File> {
        let files = files.iter().filter_map(|id| self.known.get(id));
        files.cloned().collect()
    }

    /// Where this file lies on the phone.
    pub fn path_of(&self, file: &File) -> PathBuf {
        self.folder.join(&file.stored_as)
    }

    /// How far the files of an owner are, while somebody waits for them.
    pub fn how_far(&self, owner: &OwnerId) -> Option<chat_files::Progress> {
        self.machine.progress(owner)
    }

    pub fn know(&mut self, file: File) {
        self.known.insert(file.id.clone(), file);
    }
}

/// A file in the words of `chat_files` and of the app.
pub(crate) fn file_of(kept: SentFile) -> File {
    File {
        id: FileId::new(kept.id),
        stored_as: kept.stored_as,
        name: kept.name,
        mime: kept.mime,
        size: kept.size,
        sha256: kept.sha256,
        long_side: kept.long_side,
    }
}

/// The same in the words of the storage.
pub(crate) fn line_of(file: &File) -> SentFile {
    SentFile {
        id: file.id.as_str().into(),
        stored_as: file.stored_as.clone(),
        name: file.name.clone(),
        mime: file.mime.clone(),
        size: file.size,
        sha256: file.sha256.clone(),
        long_side: file.long_side,
    }
}

/// Whether this can be the name of a file in the app's folder and nothing else. A path would lead out of it, and what
/// isn't needed any more is deleted by this name.
pub(crate) fn is_a_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', '\0'])
}

/// The name of a file as the person and the Fonso see it. One without a name gets ours.
pub(crate) fn clean_name(file: &mut File) {
    file.name = match visible_name(&file.name) {
        name if !name.is_empty() => name,
        _ if file.mime.starts_with("image/") => "photo".into(),
        _ => "file".into(),
    };
}

/// A name without signs that nobody sees. Some of them turn the direction of writing, so that `photo[sign]gpj.exe` looks like
/// a photo. Those that join letters or the parts of an emoji stay.
pub(crate) fn visible_name(name: &str) -> String {
    let is_hidden = |letter: char| {
        letter.is_control()
            || matches!(
                letter,
                '\u{061c}'
                    | '\u{200b}'
                    | '\u{200e}'
                    | '\u{200f}'
                    | '\u{2028}'..='\u{202e}'
                    | '\u{2060}'..='\u{206f}'
                    | '\u{feff}'
            )
    };
    let name: String = name.chars().filter(|it| !is_hidden(*it)).collect();
    name.trim().into()
}

impl Doing {
    // What the person has attached

    /// The person has attached this file to a draft. The storage decides whether it's there, and until then a message that
    /// names it can't be stored either.
    pub fn file_was_attached(&mut self, file: File) {
        self.files.know(file);
    }

    /// Whether these files can go with a message to this Fonso, by the last word about its chat.
    pub(super) fn may_go(&self, fonso: &FonsoId, files: &[FileId]) -> Result<(), FileTrouble> {
        let known = self.files.named(files);
        if known.len() != files.len() {
            return Err(FileTrouble::NotOnThisDevice);
        }
        self.limits_of(fonso).check(&known)
    }

    fn limits_of(&self, fonso: &FonsoId) -> Limits {
        let chat = self.address_of(fonso);
        let limits = chat.and_then(|chat| self.files.limits.get(&chat));
        limits.copied().unwrap_or_default()
    }

    /// What stands in a field, as the page needs it when it opens the field.
    pub fn in_field(
        &self,
        field: &phone_store::Field,
        draft: Option<phone_store::Draft>,
        files: Vec<SentFile>,
    ) -> InField {
        let at = draft.as_ref().map(|its| its.at);
        let phone_store::Draft {
            text,
            edition,
            cursor,
            answers,
            urgent,
            ..
        } = draft.unwrap_or_default();
        let files: Vec<File> = files.into_iter().map(file_of).collect();
        let takes = match field {
            phone_store::Field::Fonso(fonso) => Some(self.limits_of(fonso)),
            phone_store::Field::Room(_) => None,
        };
        InField {
            text,
            at,
            edition,
            cursor,
            answers,
            urgent,
            trouble: takes.and_then(|takes| takes.check(&files).err()),
            takes,
            files,
        }
    }

    // The storage

    /// A message is stored together with these files. The outbox has asked for it just now.
    pub(super) fn message_has(&mut self, message: &MessageId, files: &[FileId], now: Now) {
        let has = Event::Has {
            owner: message.clone().into(),
            files: self.files.named(files),
        };
        self.tell_files(has, now);
    }

    /// The storage has written what `chat_files` wanted, or couldn't.
    pub fn files_were_stored(&mut self, number: WriteId, stored: &Result<(), Error>, now: Now) {
        let replaced = self.files.replacing.remove(&number).unwrap_or_default();
        let event = match stored {
            Ok(()) => {
                for file in replaced {
                    self.files.know(file);
                }
                Event::Stored(number)
            }
            Err(_) => Event::NotStored(number),
        };
        self.tell_files(event, now);
    }

    /// The files of a message belong to a draft again, and these are all that the draft has now, by the word of the storage.
    pub(super) fn files_are_in_a_field(&mut self, files: Vec<SentFile>) {
        for file in files {
            self.files.know(file_of(file));
        }
    }

    // `chat_files`

    pub(super) fn tell_files(&mut self, event: Event, now: Now) {
        match &event {
            Event::Bring { owner, wanted } => {
                let to = wanted.to.clone();
                self.files.bringing.insert(owner.clone(), to);
            }
            Event::Rest(owner) => {
                self.files.bringing.remove(owner);
            }
            Event::Renamed { old, new } => {
                let to = self.files.bringing.remove(old);
                let to = to.map(|to| (new.clone(), to));
                self.files.bringing.extend(to);
                for owner in self.files.shrinking.values_mut() {
                    if owner == old {
                        *owner = new.clone();
                    }
                }
            }
            Event::Free { owner, .. } => {
                self.files.bringing.remove(owner);
                let is_its = |_: &FileId, its: &mut OwnerId| its == owner;
                let freed: Vec<_> = self.files.shrinking.extract_if(.., is_its).collect();
                for (file, _) in freed {
                    self.act(Do::NotSmaller(file));
                }
            }
            _ => {}
        }
        for action in self.files.machine.handle(event, now.steady) {
            match action {
                Action::Write(write) => {
                    let new = write.changes.iter().filter_map(|change| match change {
                        Change::Replaced { file, .. } => Some(file.clone()),
                        Change::Upload { .. } => None,
                    });
                    let new: Vec<File> = new.collect();
                    if !new.is_empty() {
                        self.files.replacing.insert(write.number, new);
                    }
                    self.act(Do::Job(Job::Files(write)));
                }
                Action::Call(call) => self.wants_to_call(call, now),
                Action::MakeSmaller {
                    file,
                    max_bytes,
                    max_side,
                } => self.wants_it_smaller(file, max_bytes, max_side),
                Action::Say { owner, to, says } => {
                    self.files.bringing.remove(&owner);
                    self.files_say(&owner, to, says, now);
                }
                Action::PhotosSay { owner, says, .. } => self.photos_say(&owner, says, now),
                Action::Progress(owner) => {
                    if !self.photos_got_further(&owner, now) {
                        self.has_got_further(&owner, now);
                    }
                }
            }
        }
        self.asks_for_the_limits();
    }

    fn files_say(&mut self, owner: &OwnerId, to: Address, says: FilesSay, now: Now) {
        let id = MessageId::new(owner.as_str());
        self.tell_outbox(chat_outbox::Event::Files { id, to, says }, now);
    }

    pub(super) fn files_tick(&mut self, now: Now) {
        self.tell_how_far(now);
        if self
            .files
            .machine
            .wake_at()
            .is_some_and(|at| at <= now.steady)
        {
            self.tell_files(Event::Tick, now);
        }
    }

    // The way to the computer

    fn wants_to_call(&mut self, call: Call, now: Now) {
        let Some(computer) = self.number_of(&call.computer.as_str().into()) else {
            let gone = Outcome::DidNotRun(Their::NoConnection);
            return self.tell_files(Event::Ended(call.number, gone), now);
        };
        let ticket = self.posts.next_ticket();
        self.files.calls.insert(ticket, call);
        self.takes_its_turn(ticket, computer, now);
    }

    /// It's the turn of this ticket. Says whether it's one of a file.
    pub(super) fn file_goes(&mut self, ticket: Ticket) -> bool {
        let Some(call) = self.files.calls.get(&ticket) else {
            return false;
        };
        let computer = ComputerKey::from(call.computer.as_str());
        let piece = call.piece.as_ref().map(|piece| FilePiece {
            path: self.files.folder.join(&piece.stored_as),
            offset: piece.offset,
            length: piece.length,
            form: piece.form,
        });
        let call = calls::Call {
            service: call.service,
            operation: call.operation,
            params: call.params.clone(),
        };
        self.sends_a_ticket(ticket, computer, Order::UPLOADS, call, piece, CALL);
        true
    }

    /// The same for one that didn't get its turn.
    pub(super) fn file_did_not_go(&mut self, ticket: Ticket, now: Now) -> bool {
        let Some(call) = self.files.calls.remove(&ticket) else {
            return false;
        };
        let gone = Outcome::DidNotRun(Their::NoConnection);
        self.tell_files(Event::Ended(call.number, gone), now);
        true
    }

    /// The same for one that has ended. What it was for hears how, or gets it back when it isn't one of a file.
    pub(super) fn file_ended(
        &mut self,
        ticket: Ticket,
        end: ChangeEnd,
        now: Now,
    ) -> Option<ChangeEnd> {
        let Some(call) = self.files.calls.remove(&ticket) else {
            return Some(end);
        };
        let event = match end {
            ChangeEnd::DidNotRun(NotRun::NotReadable) => Event::NotReadable(call.number),
            end => Event::Ended(call.number, outcome_for_the_outbox(end)),
        };
        self.tell_files(event, now);
        None
    }

    /// The bytes of a piece leave just now.
    pub(super) fn piece_leaves(&mut self, ticket: Ticket, now: Now) {
        if let Some(call) = self.files.calls.get(&ticket) {
            self.tell_files(Event::Leaves(call.number), now);
        }
    }

    /// A session with this computer carries no more bytes than this in one call.
    pub(super) fn carries(&mut self, computer: &ComputerKey, carries: Carries, now: Now) {
        if let Carries::Recordings(max_bytes) = carries {
            return self.act(Do::TellVoice(VoiceNews::Carries(
                computer.clone(),
                max_bytes,
            )));
        }
        let computer = chat_outbox::ComputerId::new(computer.as_str());
        let event = match carries {
            Carries::Recordings(_) => return,
            Carries::FilesForChats(max_bytes) => Event::Carries {
                computer,
                max_bytes,
            },
            Carries::PhotosForQuestions(max_bytes) => Event::CarriesPhotos {
                computer,
                max_bytes,
            },
        };
        self.tell_files(event, now);
    }

    // A smaller photo

    fn wants_it_smaller(&mut self, file: File, max_bytes: Option<u64>, max_side: Option<u64>) {
        let bringing = self.files.bringing.keys();
        let owner = bringing.into_iter().find(|owner| {
            let id = MessageId::new(owner.as_str());
            let message = self.posts.message(&id);
            message.is_some_and(|message| message.files.contains(&file.id))
        });
        // Whoever it is that nobody knows never lets it go, and then only the answer ends the question.
        let owner = owner.cloned().unwrap_or_else(|| OwnerId::new(""));
        // For another chat it may have to be smaller still, so what was asked before isn't of use any more.
        if self
            .files
            .shrinking
            .insert(file.id.clone(), owner)
            .is_some()
        {
            self.act(Do::NotSmaller(file.id.clone()));
        }
        let id = file.id.clone();
        let ask = Ask::MakeSmaller(Box::new(SmallerPhoto {
            file,
            max_bytes,
            max_side,
        }));
        self.act(Do::MakeSmaller(id, ask));
    }

    /// Android has made a photo smaller, or can't. A photo that isn't what was asked for counts as none.
    pub fn is_smaller(&mut self, file: FileId, made: Option<File>, now: Now) {
        self.files.shrinking.remove(&file);
        let old = self.files.known.get(&file);
        let is_good = |made: &File| {
            is_a_name(&made.stored_as)
                && old.is_none_or(|old| old.stored_as != made.stored_as)
                && made.id == file
        };
        let made = made.filter(is_good).map(|mut made| {
            clean_name(&mut made);
            made
        });
        self.tell_files(Event::Smaller { file, made }, now);
    }

    // What a chat takes

    /// A new session has begun, and the Fonso may have got another model since the last one.
    pub(super) fn limits_are_old(&mut self, computer: &ComputerKey) {
        let is_there = |chat: &Address| chat.computer.as_str() == computer.as_str();
        self.files.limits.retain(|chat, _| !is_there(chat));
        self.files.asked.retain(|chat| !is_there(chat));
        self.details_are_old(computer);
        self.asks_for_the_limits();
    }

    /// Files that have to come to a chat need to know what it takes. Each chat is asked once in a session.
    fn asks_for_the_limits(&mut self) {
        let chats: BTreeSet<&Address> = self.files.bringing.values().collect();
        let is_unknown = |chat: &&Address| {
            !self.files.limits.contains_key(*chat)
                && !self.files.asked.contains(*chat)
                && self.has_session(&chat.computer.as_str().into())
        };
        let chats: Vec<Address> = chats.into_iter().filter(is_unknown).cloned().collect();
        for chat in chats {
            self.files.asked.insert(chat.clone());
            self.files_want_the_details(chat);
        }
    }

    /// What the computer has said about a chat, or that it has said nothing.
    pub(super) fn limits_were_read(&mut self, chat: Address, answer: Option<&Answer>, now: Now) {
        let Some(Answer::Body(body)) = answer else {
            return;
        };
        if let Ok(said) = read_attachment_limits(body) {
            // A computer that says nothing about them has the usual ones.
            self.chat_takes_files(chat, said.unwrap_or_default().into(), now);
        }
    }

    /// What a chat takes in one message, by the last answer of its computer. Whoever reads `session.details` says it.
    pub fn chat_takes_files(&mut self, chat: Address, limits: Limits, now: Now) {
        self.files.limits.insert(chat.clone(), limits);
        self.tell_files(Event::Takes { chat, limits }, now);
    }

    // How far they are

    /// The page shows how far the files of a message are only while it says that the message waits for them. Each piece
    /// would be news otherwise.
    fn has_got_further(&mut self, owner: &OwnerId, now: Now) {
        let id = MessageId::new(owner.as_str());
        let waits_for_them = self
            .posts
            .message(&id)
            .is_some_and(|its| waits_for_files(&its.state));
        if let Some(fonso) = self.fonso_of(&id).filter(|_| waits_for_them) {
            self.files.further.insert(fonso);
            self.tell_how_far(now);
        }
    }

    fn tell_how_far(&mut self, now: Now) {
        let next = self.files.told_at.map(|at| at.saturating_add(BETWEEN_NEWS));
        if self.files.further.is_empty() || next.is_some_and(|at| at > now.steady) {
            return;
        }
        self.files.told_at = Some(now.steady);
        for fonso in std::mem::take(&mut self.files.further) {
            self.has_news_of_messages(fonso);
        }
    }

    /// How far the files of this message are, as long as it waits for them.
    pub(super) fn progress_of(
        &self,
        message: &chat_outbox::Message,
    ) -> Option<chat_files::Progress> {
        let owner = OwnerId::from(message.id.clone());
        let progress = self.files.machine.progress(&owner);
        progress.filter(|_| waits_for_files(&message.state))
    }
}

fn waits_for_files(state: &State) -> bool {
    matches!(
        state,
        State::Waiting {
            what: WaitsFor::Files,
            ..
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str, mime: &str) -> String {
        let mut file = File {
            id: FileId::new("f"),
            stored_as: "f.jpg".into(),
            name: name.into(),
            mime: mime.into(),
            size: 1,
            sha256: "c3".repeat(32),
            long_side: None,
        };
        clean_name(&mut file);
        file.name
    }

    #[test]
    fn a_shown_name_hides_nothing_and_is_never_empty() {
        assert_eq!(named("photo\u{202e}gpj.exe", "x/y"), "photogpj.exe");
        assert_eq!(named(" Plan\n\u{200f}.pdf ", "x/y"), "Plan.pdf");
        let family = "Ünal 写真 \u{1f469}\u{200d}\u{1f680}.jpg";
        assert_eq!(named(family, "image/jpeg"), family);
        assert_eq!(named("\u{2066} \u{2069}", "image/png"), "photo");
        assert_eq!(named("", "text/plain"), "file");
    }

    #[test]
    fn a_name_in_the_folder_leads_nowhere_else() {
        assert!(is_a_name("0b7c.jpg"));
        for name in ["", ".", "..", "../sent.db", "/etc", "a\\b", ".hidden"] {
            assert!(!is_a_name(name), "{name}");
        }
    }
}
