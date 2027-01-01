//! The person writes to Fonsos, with photos and files, and changes their mind about it. The computers take what they get by
//! the rules of the real service, which `chat_files` has for tests.
//!
//! **Every line that is ever written to a Fonso is written to it only once, and so is every file.** So in the end each of them can be found:
//! in a chat, on the phone, or among what the person has thrown away.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::time::{Duration, UNIX_EPOCH};

use chat_files_fakes::{Chat, ChatViews, InChat, OPERATIONS, Takes, digest};
use phone_core::chat_files::File;
use phone_core::chat_outbox::{Address, ComputerId, FileId, MessageId, Outcome, State};
use phone_core::phone_changes::Answer;
use phone_core::{
    Answer as Said, Call, CommandId, End, Field, InField, Kind, Millis, OnMessage, Refused,
    SmallerPhoto, ToFonso, Unarrived,
};
use serde_json::Value;

use crate::support::{Random, SECOND};
use crate::truth::{At, key_of};
use crate::world::World;

/// What stands before the path of a file that went into the project.
const BEFORE_A_PATH: &str = "Uploaded file: ";

/// A message as the person has sent it.
struct Letter {
    /// The place of its Fonso.
    to: usize,
    text: String,
    files: Vec<FileId>,
    sent_with: CommandId,
}

/// How a file has come to a Fonso.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Form {
    /// In the message, as the person has chosen it.
    Whole,
    /// In the message, as a smaller photo.
    Smaller,
    /// It lies in the project, and the message names it.
    Path,
}

pub struct Writer {
    /// Whom the person writes to. The chat of each has the same place in `views`.
    pub fonsos: Vec<String>,
    pub views: ChatViews,
    /// The order in which the core gives wakes and messages to the driver.
    pub handoffs: Vec<&'static str>,
    /// Id and age in the requests, including attempts that don't arrive.
    pub enqueue_handoffs: Vec<(String, Option<Millis>)>,
    last: u64,
    letters: Vec<Letter>,
    /// The letter of each id that a message has had.
    ids: BTreeMap<String, usize>,
    /// The commands that end a message, by its id.
    ends: BTreeMap<CommandId, (String, OnMessage)>,
    /// What each file may be when it arrives: as it was chosen, or as a smaller one that was made of it.
    contents: BTreeMap<FileId, Vec<Vec<u8>>>,
    /// The commands with which each file was attached and taken out.
    attached: BTreeMap<FileId, CommandId>,
    removed: BTreeMap<FileId, CommandId>,
    /// Commands that more than one core has got.
    pub given_again: BTreeSet<CommandId>,
    /// What has come up, and how often.
    pub seen: BTreeMap<String, u32>,
}

impl Default for Writer {
    fn default() -> Self {
        Self {
            fonsos: Vec::new(),
            views: ChatViews::new(Vec::new()),
            handoffs: Vec::new(),
            enqueue_handoffs: Vec::new(),
            last: 0,
            letters: Vec::new(),
            ids: BTreeMap::new(),
            ends: BTreeMap::new(),
            contents: BTreeMap::new(),
            attached: BTreeMap::new(),
            removed: BTreeMap::new(),
            given_again: BTreeSet::new(),
            seen: BTreeMap::new(),
        }
    }
}

impl Writer {
    /// The letter that has this id. When its files go into the project after all, the outbox makes a new id out of the old
    /// one, and only the end of it is another.
    fn letter_of(&self, id: &str) -> usize {
        let begin = id.split("-p").next().unwrap_or(id);
        let letter = self.ids.get(id).or_else(|| self.ids.get(begin));
        *letter.unwrap_or_else(|| panic!("nobody has written {id}"))
    }
}

/// Whether the chats answer this. Their service has other operations, too, such as a stop or a command.
pub fn is_of_a_chat(call: &Call) -> bool {
    OPERATIONS.contains(&call.operation)
}

/// The bytes of a file. No two numbers give the same ones.
fn content(number: u64, size: u64) -> Vec<u8> {
    let mut random = Random::new(number);
    let word = |_| (random.below(1 << 32) as u32).to_le_bytes();
    let mut bytes: Vec<u8> = (0..size.div_ceil(4)).flat_map(word).collect();
    bytes.truncate(size as usize);
    bytes
}

fn any_takes(random: &mut Random) -> Takes {
    Takes {
        files: !random.once_in(3),
        files_alone: random.once_in(2),
        is_known: random.once_in(2),
        photo: random.once_in(3).then_some(40 * 1024),
    }
}

/// What the chat in this place takes. Of any four chats in a row one takes everything, one no files and one only small photos,
/// so a world with four chats has each of these, and not only when the random numbers happen to say so.
fn takes_in(place: usize, random: &mut Random) -> Takes {
    match place % 4 {
        0 => takes_all(),
        1 => Takes {
            files: false,
            ..any_takes(random)
        },
        2 => Takes {
            files: true,
            photo: Some(40 * 1024),
            ..any_takes(random)
        },
        _ => any_takes(random),
    }
}

/// A chat that takes everything.
fn takes_all() -> Takes {
    Takes {
        files: true,
        files_alone: true,
        is_known: true,
        photo: None,
    }
}

fn id_text(id: CommandId) -> String {
    format!("{id:016x}")
}

fn lines_of(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|line| !line.is_empty())
}

/// A line as it's looked for. The same one can go to several Fonsos, but only once to each.
fn said_to(to: usize, line: &str) -> String {
    format!("{to}: {line}")
}

impl World {
    /// The person writes to this Fonso from now on.
    pub fn writes_with(&mut self, fonso: &str) {
        let folder = self.truth.number();
        self.truth.stays.insert(fonso.to_owned());
        self.writer.fonsos.push(fonso.to_owned());
        self.writer.views.chats.push(Chat {
            address: self.address_of(fonso),
            is_moving: false,
            takes: takes_all(),
            folder,
            may_write: true,
        });
    }

    /// From now on the chats take different things: some every file, some no files at all, and some photos only up to a size.
    pub fn chats_take_different_things(&mut self) {
        for (place, chat) in self.writer.views.chats.iter_mut().enumerate() {
            chat.takes = takes_in(place, &mut self.random);
        }
    }

    fn address_of(&self, fonso: &str) -> Address {
        let its = &self.truth.fonsos[fonso];
        Address {
            computer: ComputerId::new(key_of(its.at)),
            harness: its.harness.to_owned(),
            session: format!("ses-{fonso}"),
        }
    }

    /// A chat is where its Fonso is. In another place it takes other things and has another project.
    pub fn chats_follow_their_fonsos(&mut self) {
        for (place, fonso) in self.writer.fonsos.clone().iter().enumerate() {
            let address = self.address_of(fonso);
            let is_moving = self.truth.fonsos[fonso].is_moving;
            let folder = self.truth.number();
            let chat = &mut self.writer.views.chats[place];
            chat.is_moving = is_moving;
            if chat.address != address {
                chat.address = address;
                chat.takes = any_takes(&mut self.random);
                chat.folder = folder;
                self.saw("a chat somewhere else");
            }
        }
    }

    /// The person sends the same thing to several. This is the message to one of them, under the id that it will have. When it's
    /// said again under the same id, nothing of the first one was kept.
    pub fn expects(
        &mut self,
        id: String,
        (to, text): (usize, String),
        files: Vec<(FileId, FileId)>,
        sent_with: CommandId,
    ) {
        for (staged, file) in &files {
            // After a second tap on "Send" a smaller one may have been made of it already.
            let contents = self.writer.contents[staged].clone();
            let its = self.writer.contents.entry(file.clone());
            its.or_insert(contents);
        }
        let letter = Letter {
            to,
            text,
            files: files.into_iter().map(|(_, file)| file).collect(),
            sent_with,
        };
        if let Some(known) = self.writer.ids.get(&id) {
            self.writer.letters[*known] = letter;
        } else {
            self.writer.ids.insert(id, self.writer.letters.len());
            self.writer.letters.push(letter);
        }
    }

    /// Whether the chat has got the message with this id.
    pub fn has_arrived(&self, id: &str) -> bool {
        let letter = self.writer.letter_of(id);
        let mut arrived = self.writer.views.arrived.iter();
        arrived.any(|it| self.writer.letter_of(&it.id) == letter)
    }

    /// Kotlin has copied a file into the folder. No core knows of it yet.
    pub fn copies(&mut self, size: u64, is_photo: bool) -> File {
        let bytes = content(self.writer.last + 1, size);
        self.copies_these(bytes, is_photo)
    }

    /// The same with these bytes.
    pub fn copies_these(&mut self, bytes: Vec<u8>, is_photo: bool) -> File {
        self.writer.last += 1;
        let number = self.writer.last;
        let size = bytes.len() as u64;
        let (ending, mime) = if is_photo {
            ("jpg", "image/jpeg")
        } else {
            ("txt", "text/plain")
        };
        let file = File {
            id: FileId::new(format!("f{number}")),
            stored_as: format!("f{number}.{ending}"),
            name: format!("file {number}.{ending}"),
            mime: mime.to_owned(),
            size,
            sha256: digest(&bytes),
            long_side: is_photo.then_some(2_560),
        };
        self.puts_into_the_folder(&file.stored_as, &bytes);
        self.writer.contents.insert(file.id.clone(), vec![bytes]);
        file
    }

    /// The same photo once more, as another file.
    pub fn copies_again(&mut self, file: &FileId) -> File {
        self.writer.last += 1;
        let number = self.writer.last;
        let bytes = self.writer.contents[file][0].clone();
        let copy = File {
            id: FileId::new(format!("f{number}")),
            stored_as: format!("f{number}.jpg"),
            name: format!("file {number}.jpg"),
            mime: "image/jpeg".to_owned(),
            size: bytes.len() as u64,
            sha256: digest(&bytes),
            long_side: Some(2_560),
        };
        self.puts_into_the_folder(&copy.stored_as, &bytes);
        self.writer.contents.insert(copy.id.clone(), vec![bytes]);
        copy
    }

    pub fn saw(&mut self, what: &str) {
        *self.writer.seen.entry(what.to_owned()).or_default() += 1;
    }

    // What the person does

    fn computer_of(&self, to: usize) -> phone_core::ComputerKey {
        let at = self.truth.fonsos[&self.writer.fonsos[to]].at;
        key_of(at.min(self.computers.len() - 1)).as_str().into()
    }

    fn field_of(&self, to: usize) -> Field {
        Field::Fonso(self.writer.fonsos[to].as_str().into())
    }

    fn about(&mut self, to: usize, kind: Kind) -> CommandId {
        let mut command = self.screens.new_command(kind);
        command.computer = Some(self.computer_of(to));
        let id = command.id;
        self.give(command);
        id
    }

    /// Kotlin writes a file into the app's folder.
    fn puts_into_the_folder(&mut self, name: &str, bytes: &[u8]) {
        let path = self.outgoing.path().join(name);
        fs::write(&path, bytes).expect("there is room in the test");
        // By the clock of this world. The time of the machine would make it look weeks old.
        let written = UNIX_EPOCH + Duration::from_millis(self.real().unsigned_abs());
        let file = fs::File::options().write(true).open(&path);
        let file = file.expect("it was just written");
        file.set_modified(written).expect("a test may do that");
    }

    /// The person chooses a photo or another file of this size.
    pub fn attaches(&mut self, to: usize, size: u64, is_photo: bool) -> FileId {
        let file = self.copies(size, is_photo);
        self.attaches_this(to, file)
    }

    /// The same for a file that Kotlin has copied already.
    pub fn attaches_this(&mut self, to: usize, file: File) -> FileId {
        let id = file.id.clone();
        let field = self.field_of(to);
        let field = field.into();
        let command = self.about(to, Kind::AddFile { field, file });
        self.writer.attached.insert(id.clone(), command);
        id
    }

    pub fn takes_out(&mut self, to: usize, file: FileId) {
        let field = self.field_of(to);
        let kind = Kind::RemoveFile {
            field: field.into(),
            file: file.clone(),
        };
        let command = self.about(to, kind);
        self.writer.removed.insert(file, command);
    }

    /// What stands in the field, if the core says it within this time.
    pub fn opens_the_field(&mut self, to: usize, within: i64) -> Option<InField> {
        let read = self.about(to, Kind::ReadDraft(self.field_of(to)));
        self.run(within);
        match self.screens.ends.get(&read) {
            Some(End::Draft(field)) => Some((**field).clone()),
            _ => None,
        }
    }

    /// The person taps "send".
    pub fn sends(&mut self, to: usize, text: String, files: Vec<FileId>) -> MessageId {
        let kind = Kind::Send(ToFonso {
            edition: 0,
            fonso: self.writer.fonsos[to].as_str().into(),
            text: text.clone(),
            files: files.clone(),
        });
        let sent_with = self.command(kind);
        let id = id_text(sent_with);
        let letter = Letter {
            to,
            text,
            files,
            sent_with,
        };
        self.writer
            .ids
            .insert(id.clone(), self.writer.letters.len());
        self.writer.letters.push(letter);
        MessageId::new(id)
    }

    /// The person writes something and sends it with what stands in the field.
    pub fn writes_a_letter(&mut self, to: usize) {
        for _ in 0..self.random.below(4) {
            let size = match self.random.below(8) {
                0 => 0,
                1..4 => self.random.below(5_000),
                4..7 => self.random.below(200 * 1024),
                _ => self.random.below(600 * 1024),
            };
            let is_photo = !self.random.once_in(3);
            self.attaches(to, size as u64, is_photo);
        }
        let within = self.random.between(0, 2 * SECOND);
        let Some(field) = self.opens_the_field(to, within) else {
            return;
        };
        let mut files: Vec<FileId> = field.files.iter().map(|file| file.id.clone()).collect();
        if field.trouble.is_some() {
            files.truncate(4);
        }
        if let Some(file) = files.last().cloned().filter(|_| self.random.once_in(8)) {
            files.pop();
            self.takes_out(to, file);
        }
        let mut text = field.text;
        if text.is_empty() && !files.is_empty() && self.random.once_in(3) {
            self.saw("files without words");
        } else {
            let words = self.new_words("Letter");
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            text.push_str(&words);
        }
        self.sends(to, text, files);
    }

    /// All messages to these Fonsos that stand on the phone.
    pub fn unarrived(&mut self) -> Vec<Unarrived> {
        let fonsos = self.writer.fonsos.clone();
        let messages = fonsos.iter().flat_map(|fonso| {
            let fonso = fonso.as_str().into();
            self.core().messages_of(&fonso)
        });
        messages.collect()
    }

    pub fn does_with(&mut self, message: &MessageId, what: OnMessage) -> CommandId {
        let id = self.command(Kind::OnMessage(message.clone(), what));
        match what {
            OnMessage::SendAgain => {
                // It can go on under the id of this command.
                let letter = self.writer.letter_of(message.as_str());
                self.writer.ids.insert(id_text(id), letter);
            }
            OnMessage::Edit | OnMessage::Delete => {
                let end = (message.as_str().to_owned(), what);
                self.writer.ends.insert(id, end);
            }
            OnMessage::TryNow => {}
        }
        id
    }

    /// The person does something with one of the messages that haven't arrived.
    pub fn does_something_with_a_letter(&mut self) {
        let messages = self.unarrived();
        if messages.is_empty() {
            return;
        }
        let message = &messages[self.random.below(messages.len())].message;
        let what = self.random.one_of(&[
            OnMessage::TryNow,
            OnMessage::SendAgain,
            OnMessage::SendAgain,
            OnMessage::Edit,
            OnMessage::Delete,
        ]);
        self.does_with(&message.id, what);
    }

    /// Makes a smaller photo and tells of it.
    pub fn makes_smaller(&mut self) {
        if self.screens.smaller.is_empty() {
            return;
        }
        let (
            number,
            SmallerPhoto {
                file, max_bytes, ..
            },
        ) = self.screens.smaller.remove(0);
        if self.random.once_in(5) {
            self.command(Kind::Answer(number, Said::Smaller(None)));
            return;
        }
        self.writer.last += 1;
        let name = self.writer.last;
        let size = max_bytes.unwrap_or(file.size / 2).min(file.size);
        let bytes = content(name, size);
        let made = File {
            stored_as: format!("f{name}-smaller.jpg"),
            size,
            sha256: digest(&bytes),
            long_side: Some(1_280),
            ..file
        };
        self.puts_into_the_folder(&made.stored_as, &bytes);
        let versions = self.writer.contents.get_mut(&made.id);
        versions.expect("the person has chosen it").push(bytes);
        self.saw("a smaller photo");
        if self.random.once_in(4) {
            let twice = Said::Smaller(Some(made.clone()));
            self.command(Kind::Answer(number, twice));
        }
        self.command(Kind::Answer(number, Said::Smaller(Some(made))));
    }

    // What the computers do

    /// The phone reads this chat, if its computer can be reached.
    pub fn reads_the_chat(&mut self, to: usize) {
        let at = self.truth.fonsos[&self.writer.fonsos[to]].at;
        let is_there = at < self.computers.len() && self.living_session(at).is_some();
        if !is_there || self.writer.views.chats[to].is_moving || self.is_stopped() {
            return;
        }
        let shows = self.writer.views.shows(to);
        self.core().chat_shows(shows);
    }

    pub fn runs_in_a_chat(&mut self, at: At, call: &Call, bytes: &[u8]) -> Answer {
        self.chats_follow_their_fonsos();
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let (computer, real) = (key_of(at), self.real());
        let before = self.writer.views.arrived.len();
        let views = &mut self.writer.views;
        let answer = views.answer(&computer, call.operation, &params, bytes, real);
        if self.writer.views.arrived.len() > before {
            self.check_what_has_arrived();
        }
        match answer {
            Outcome::Answered(body) => Answer::Body(body.into_bytes()),
            Outcome::Refused { code, detail } => {
                self.saw(&code);
                Answer::Refused {
                    code,
                    detail: detail.map(String::into_bytes),
                    message: None,
                }
            }
            other => panic!("a computer never says {other:?}"),
        }
    }

    // What is looked at

    /// Whether the person has heard that the message with one of these ids is over, by this or any other way.
    fn is_ended(&self, letter: usize, by: OnMessage) -> bool {
        self.writer.ends.iter().any(|(command, (id, what))| {
            *what == by
                && self.writer.letter_of(id) == letter
                && match self.screens.ends.get(command) {
                    Some(End::Done) => true,
                    // An earlier core may have done it.
                    Some(End::Refused(Refused::Gone)) => self.writer.given_again.contains(command),
                    _ => false,
                }
        })
    }

    fn is_deleted(&self, letter: usize) -> bool {
        self.is_ended(letter, OnMessage::Delete)
    }

    /// **The heart of it:** the message that has just come is one that the person wants to go, it has come only once, and with
    /// exactly its files, byte for byte and in their order.
    fn check_what_has_arrived(&mut self) {
        let arrived = self.writer.views.arrived.last().expect("one has come");
        let number = self.writer.letter_of(&arrived.id);
        let letter = &self.writer.letters[number];
        assert_eq!(arrived.chat, letter.to, "in the wrong chat");
        assert!(!self.is_deleted(number), "{} was deleted", arrived.id);
        let is_edited = self.is_ended(number, OnMessage::Edit);
        assert!(!is_edited, "{} is in the field again", arrived.id);
        let end = self.screens.ends.get(&letter.sent_with);
        assert!(
            !matches!(end, Some(End::Refused(_))),
            "{} was never sent: {end:?}",
            arrived.id
        );

        let (mut paths, mut words) = (Vec::new(), Vec::new());
        for line in arrived.text.lines() {
            match line.strip_prefix(BEFORE_A_PATH) {
                Some(path) => paths.push(&self.writer.views.computers.projects[path]),
                None => words.push(line),
            }
        }
        assert_eq!(words.join("\n").trim_end(), letter.text);
        let how = match (arrived.parts.len(), paths.len()) {
            (0, 0) => "arrived without files",
            (_, 0) => "arrived with files",
            (0, _) => "arrived with paths",
            _ => "arrived with both",
        };
        let mut parts = arrived.parts.iter().peekable();
        let mut paths = paths.into_iter().peekable();
        for file in &letter.files {
            let is_it = |bytes: &&Vec<u8>| self.writer.contents[file].contains(*bytes);
            let is_there = parts.next_if(is_it).is_some() || paths.next_if(is_it).is_some();
            assert!(is_there, "{file} isn't what the person has chosen");
        }
        let is_more = parts.next().is_some() || paths.next().is_some();
        assert!(!is_more, "a file that nobody has chosen");
        self.saw(how);
        self.check_that_nothing_has_arrived_twice();
    }

    /// In which form each file has arrived.
    pub fn forms_of_files(&self) -> BTreeMap<FileId, Form> {
        let mut forms = BTreeMap::new();
        for arrived in &self.writer.views.arrived {
            let letter = &self.writer.letters[self.writer.letter_of(&arrived.id)];
            for file in &letter.files {
                let (first, smaller) = self.writer.contents[file].split_first().expect("its bytes");
                let form = if arrived.parts.contains(first) {
                    Form::Whole
                } else if smaller.iter().any(|bytes| arrived.parts.contains(bytes)) {
                    Form::Smaller
                } else {
                    Form::Path
                };
                forms.insert(file.clone(), form);
            }
        }
        forms
    }

    /// Everything that a Fonso has got or will get: the lines of all messages, and their files.
    fn all_that_has_arrived(&self) -> Vec<String> {
        let arrived = self.writer.views.arrived.iter();
        let arrived = arrived.filter(|it| !matches!(it.state, InChat::Unsent(_)));
        let all = arrived
            .flat_map(|it| self.things_in(&self.writer.letters[self.writer.letter_of(&it.id)]));
        all.collect()
    }

    fn things_in(&self, letter: &Letter) -> Vec<String> {
        let files = letter.files.iter().map(|file| file.to_string());
        lines_of(&letter.text)
            .map(|line| said_to(letter.to, line))
            .chain(files)
            .collect()
    }

    fn check_that_nothing_has_arrived_twice(&self) {
        let mut seen = BTreeSet::new();
        for thing in self.all_that_has_arrived() {
            assert!(seen.insert(thing.clone()), "{thing} is there twice");
        }
    }

    /// The names of all files in the folder for them.
    pub fn outgoing_files(&self) -> BTreeSet<String> {
        let files = fs::read_dir(self.outgoing.path()).expect("the folder is there");
        let name = |file: std::io::Result<fs::DirEntry>| file.expect("it's there").file_name();
        let names = files.map(|file| name(file).into_string().expect("a text"));
        names.collect()
    }

    /// The world has been well for a while. Everything is somewhere, and the person can do something about each message that
    /// isn't in its chat.
    pub fn check_the_letters(&mut self) {
        let open = &self.screens.open;
        assert!(open.is_empty(), "commands without a reply: {open:?}");
        self.check_that_nothing_has_arrived_twice();
        let mut there: BTreeSet<String> = self.all_that_has_arrived().into_iter().collect();
        let mut named = BTreeSet::new();
        for to in 0..self.writer.fonsos.len() {
            let field = self.opens_the_field(to, SECOND).expect("the storage works");
            there.extend(lines_of(&field.text).map(|line| said_to(to, line)));
            for file in field.files {
                assert!(there.insert(file.id.to_string()), "{} is twice", file.id);
                named.insert(file.stored_as);
            }
        }
        for Unarrived { message, files, .. } in self.unarrived() {
            let offers = message.offers;
            let can_do = offers.send_again || offers.edit || offers.delete;
            let State::Stopped { why, .. } = &message.state else {
                let number = self.writer.letter_of(message.id.as_str());
                let arrived = self.writer.views.arrived.iter();
                let its = arrived.filter(|it| self.writer.letter_of(&it.id) == number);
                let its: Vec<_> = its.map(|it| (&it.id, it.at, &it.state)).collect();
                panic!("{message:?} still waits, and the computers have {its:?}");
            };
            assert!(can_do, "nobody can do anything about {why:?}");
            let kind = format!("{why:?}");
            let kind = kind.split(['(', ' ', '{']).next().unwrap_or_default();
            self.saw(&format!("stopped: {kind}"));
            let letter = &self.writer.letters[self.writer.letter_of(message.id.as_str())];
            assert_eq!(*message.text, *letter.text);
            let ids: Vec<&FileId> = files.iter().map(|file| &file.id).collect();
            assert_eq!(ids, letter.files.iter().collect::<Vec<_>>());
            for thing in self.things_in(letter) {
                assert!(there.insert(thing.clone()), "{thing} is there twice");
            }
            named.extend(files.into_iter().map(|file| file.stored_as));
        }
        // **The folder has exactly the files that a line names.**
        assert_eq!(self.outgoing_files(), named);

        for (number, letter) in self.writer.letters.iter().enumerate() {
            if self.is_deleted(number) {
                there.extend(self.things_in(letter));
            }
        }
        // One that has come back into the field with its words can be taken out there.
        there.extend(self.writer.removed.keys().map(ToString::to_string));
        for letter in &self.writer.letters {
            if self.screens.ends.get(&letter.sent_with) == Some(&End::Done) {
                for thing in self.things_in(letter) {
                    assert!(there.contains(&thing), "{thing} is lost");
                }
            }
        }
        for (file, command) in &self.writer.attached {
            let is_attached = self.screens.ends.get(command) == Some(&End::Done);
            let is_there = there.contains(file.as_str());
            assert!(is_there || !is_attached, "{file} is lost");
        }
    }
}
