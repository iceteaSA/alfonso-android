//! Chats that can be read. `phone_chat` has a computer for tests that serves them, and here it's one of the computers of the
//! world, with a way to the phone that takes its time and breaks.
//!
//! Every word that is ever said is said only once, and it begins with a `w`. So whoever looks for one finds it once, or it's a
//! mistake.

use std::collections::{BTreeMap, BTreeSet};

use phone_chat::fakes::{Chat, Computer, Key, Sent};
use phone_chat::{Aim, Edge, Failure, Level, Number, Row, Says};
use phone_core::chat_outbox::MessageId;
use phone_core::phone_changes::Answer;
use phone_core::{
    Call, ChatOrder, ChatRefusal, ChatReport, CommandId, End, Field, Kind, Millis, OnChat,
    OnMessage, OpenChat, OpenPage, Refused, Report, SessionId, ToFonso,
};
use phone_feature::causes::Reasons;
use serde_json::Value;

use crate::truth::At;
use crate::world::{Happening, Request, World};

#[derive(Default)]
pub struct Talks {
    pub computers: BTreeMap<At, Computer>,
    /// An older or newer service that refuses a long chat request.
    pub request_limits: BTreeMap<At, (usize, bool)>,
    /// Where the chat of each Fonso is.
    pub homes: BTreeMap<String, (At, Key)>,
    /// The calls without an answer, and the open watches.
    calls: BTreeMap<u64, SessionId>,
    watches: BTreeMap<u64, (SessionId, &'static str)>,
    /// The parameters of each watch that was ever opened.
    watched: BTreeMap<u64, String>,
    /// The sessions of the works that somebody has given away. Nothing is ever sent there.
    pub works: Vec<Key>,
    /// Somebody will say that the watches stand.
    says_so: bool,
    /// The service with the chats says nothing.
    pub hangs: bool,
    /// What was asked for, by the operation, and when.
    pub asked: Vec<(Millis, &'static str)>,
    last_word: u64,
    /// The words of messages that the person has sent, with their commands.
    pub sent: BTreeMap<u64, (String, CommandId)>,
    /// Words that a history has lost, or that the person has thrown away.
    pub gone: BTreeSet<u64>,
    /// The commands that delete a message, until their reply: the Fonso, the message and its words.
    pub deleted: BTreeMap<CommandId, (String, MessageId, Vec<u64>)>,
    /// The commands that bring a message back into the field, until the field was read.
    edits: BTreeMap<CommandId, Edits>,
    /// The words that have come back into the field. The person takes them out of it at once.
    pub back: BTreeSet<u64>,
}

/// What the screen does by itself after a tap on "Edit".
struct Edits {
    fonso: String,
    message: MessageId,
    step: Step,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// The message has to go into the field.
    HandsBack,
    /// It's there, and the field is being read.
    Reads,
    /// The person has taken the words out of the field. Until that is stored, another reading would find them again.
    Empties,
}

impl Talks {
    pub fn session_is_over(&mut self, number: SessionId) {
        self.calls.retain(|_, session| *session != number);
        self.watches.retain(|_, (session, _)| *session != number);
    }

    /// The operations of the watches that are open.
    pub fn watched(&self) -> Vec<&'static str> {
        self.watches
            .values()
            .map(|(_, operation)| *operation)
            .collect()
    }

    /// Whether something of this session is watched.
    pub fn watches_session(&self, session: &str) -> bool {
        let mut open = self.watches.keys();
        open.any(|number| self.watched[number].contains(&format!("\"{session}\"")))
    }

    /// How many calls have no answer yet.
    pub fn waiting(&self) -> usize {
        self.calls.len()
    }

    pub fn app_is_gone(&mut self) {
        // With the app go all moments that were to come.
        self.says_so = false;
        self.calls.clear();
        self.watches.clear();
    }
}

/// The numbers of the words in a text.
pub fn words_in(text: &str) -> impl Iterator<Item = u64> {
    let words = text.split_whitespace();
    words.filter_map(|word| word.strip_prefix('w')?.parse().ok())
}

/// The text of a row, for the kinds that these chats have.
pub fn text_of(row: &Row) -> String {
    if let Some(words) = row.words() {
        return words.plain();
    }
    match &row.says {
        Says::Person(person) => person.text.clone(),
        Says::Own(own) => own.text.clone(),
        _ => String::new(),
    }
}

fn refusal(failure: Failure) -> ChatRefusal {
    match failure {
        Failure::Refused { code, detail, .. } if code == "fed_target_unavailable" => {
            // The library knows a reason of its own for each refusal like this.
            let reasons = br#"{"causes":[{"code":"part_not_answering","group":"other"}]}"#;
            ChatRefusal::NotThere {
                code,
                detail: detail.map(Box::new),
                reasons: Reasons::of(reasons).expect("reasons"),
            }
        }
        Failure::Refused {
            code,
            message,
            detail,
        } => ChatRefusal::Service {
            code,
            message,
            detail,
        },
        Failure::RouteDead => ChatRefusal::WayLost("gone".into()),
        Failure::Other(why) => ChatRefusal::WayLost(why),
    }
}

/// A quiet watch says so often that it still stands.
const SIGNS: Millis = 20_000;

impl World {
    pub fn trace(&self, what: &str) {
        if std::env::var_os("LOUD").is_some() {
            eprintln!(
                "{} {}",
                self.now(),
                what.chars().take(900).collect::<String>()
            );
        }
    }

    /// This Fonso has a chat that can be read. It's empty.
    pub fn talks(&mut self, fonso: &str) {
        self.truth.stays.insert(fonso.to_owned());
        let its = &self.truth.fonsos[fonso];
        let (at, key) = (its.at, (its.harness.to_owned(), format!("ses-{fonso}")));
        let chat = Chat::new(&key.0, &key.1);
        self.puts_a_chat(at, chat);
        self.talks.homes.insert(fonso.to_owned(), (at, key));
    }

    pub fn puts_a_chat(&mut self, at: At, chat: Chat) {
        let computer = self.talks.computers.entry(at).or_default();
        computer
            .runners
            .insert(chat.key.clone(), "thalamus-harness".into());
        computer.chats.insert(chat.key.clone(), chat);
    }

    pub fn new_word(&mut self) -> String {
        self.talks.last_word += 1;
        format!("w{} ", self.talks.last_word)
    }

    /// Something happens in the chat of a Fonso.
    pub fn in_the_chat<T>(&mut self, fonso: &str, what: impl FnOnce(&mut Chat) -> T) -> T {
        let (at, key) = self.talks.homes[fonso].clone();
        let computer = self.talks.computers.get_mut(&at).expect("it has the chat");
        let done = computer.change(&key, what);
        self.tells_of_chats(at);
        done
    }

    /// The service with the chats starts anew on this computer.
    pub fn chats_restart(&mut self, at: At, loses: bool) {
        if let Some(computer) = self.talks.computers.get_mut(&at) {
            computer.restart(loses);
            self.tells_of_chats(at);
        }
    }

    /// A chat goes where its Fonso goes, with everything in it.
    pub fn talks_follow_their_fonsos(&mut self) {
        for (fonso, (at, key)) in self.talks.homes.clone() {
            let its = &self.truth.fonsos[&fonso];
            let is_away = its.at >= self.computers.len();
            if its.is_moving || is_away || (its.at, its.harness) == (at, key.0.as_str()) {
                continue;
            }
            let goal = its.at;
            let new = (its.harness.to_owned(), key.1.clone());
            let computer = self.talks.computers.get_mut(&at).expect("it has the chat");
            let chat = computer.chats.remove(&key).expect("it's there");
            self.puts_a_chat(goal, chat.moved_to(&new.0, &new.1));
            self.talks.homes.insert(fonso, (goal, new));
        }
    }

    // Between the phone and the chats

    pub fn asks_for_a_chat(&mut self, order: ChatOrder) {
        self.trace(&format!("-> {order:?}"));
        let (session, call) = match &order {
            ChatOrder::Call {
                number,
                session,
                call,
                patience,
                ..
            } => {
                if self.known_session(*session).is_none() {
                    return;
                }
                let is_new = self.talks.calls.insert(number.0, *session).is_none();
                assert!(is_new, "a number came twice");
                let late = Happening::ChatIsLate(number.0);
                self.put(self.now() + patience, late);
                (*session, call)
            }
            ChatOrder::Watch {
                number,
                session,
                call,
                ..
            } => {
                if self.known_session(*session).is_none() {
                    return;
                }
                self.talks
                    .watches
                    .insert(number.0, (*session, call.operation));
                (self.talks.watched).insert(number.0, call.params.clone());
                if !std::mem::replace(&mut self.talks.says_so, true) {
                    self.put(self.now() + SIGNS, Happening::ChatsSaySo);
                }
                (*session, call)
            }
            ChatOrder::Forget(number) => {
                self.talks.calls.remove(&number.0);
                return;
            }
            ChatOrder::TakeBack(_) => unreachable!("only features take something back"),
            ChatOrder::Close(number) => {
                if self.talks.watches.remove(&number.0).is_some() {
                    for computer in self.talks.computers.values_mut() {
                        computer.close(number.0);
                    }
                }
                return;
            }
        };
        self.talks.asked.push((self.now(), call.operation));
        self.ask(session, Request::Chat(order));
    }

    /// The driver has given this call or watch up, so it says nothing about it any more.
    pub fn is_given_up(&mut self, report: &Report) -> bool {
        if let Report::Chat(
            ChatReport::Answered(number, Ok(body)) | ChatReport::Notice(number, body),
        ) = report
        {
            self.trace(&format!("<- {number:?} {}", String::from_utf8_lossy(body)));
        } else if !matches!(report, Report::Notice(..) | Report::Answered(..)) {
            self.trace(&format!("<- {report:?}"));
        }
        let Report::Chat(report) = report else {
            return false;
        };
        match report {
            ChatReport::Answered(number, _)
            | ChatReport::TooSlow(number)
            | ChatReport::DidNotRun(number) => self.talks.calls.remove(&number.0).is_none(),
            ChatReport::WatchStands(number) | ChatReport::Notice(number, _) => {
                !self.talks.watches.contains_key(&number.0)
            }
            ChatReport::WatchEnded(number, _) => self.talks.watches.remove(&number.0).is_none(),
        }
    }

    pub fn a_chat_waits_too_long(&mut self, number: u64) {
        if let Some(session) = self.talks.calls.get(&number).copied() {
            self.arrive(session, Report::Chat(ChatReport::TooSlow(Number(number))));
        }
    }

    pub fn chats_say_that_they_stand(&mut self) {
        self.talks.says_so = !self.talks.watches.is_empty();
        if !self.talks.says_so {
            return;
        }
        if !self.talks.hangs {
            for at in self.talks.computers.keys().copied().collect::<Vec<_>>() {
                let computer = self.talks.computers.get_mut(&at);
                computer.expect("it has chats").signs();
                self.tells_of_chats(at);
            }
        }
        self.put(self.now() + SIGNS, Happening::ChatsSaySo);
    }

    pub fn serves_a_chat(&mut self, session: SessionId, at: At, order: ChatOrder) {
        if self.talks.hangs {
            return;
        }
        if let ChatOrder::Watch { number, call, .. } = &order
            && call.operation == "context.watch"
        {
            return self.watches_the_context(session, *number, call);
        }
        if let ChatOrder::Watch { number, call, .. } = &order
            && call.operation == "realtime.watch"
        {
            return self.watches_a_call(session, number.0, call);
        }
        let computer = self.talks.computers.entry(at).or_default();
        let params = |call: &Call| serde_json::from_str::<Value>(&call.params).expect("it's JSON");
        match order {
            // Its questions are those of the lists, and not of the chats.
            ChatOrder::Call { number, call, .. } if call.operation == "ask.get" => {
                let answer = match self.truth.looked_at(at, &call) {
                    Answer::Body(body) => body,
                    other => panic!("a question is always found or not: {other:?}"),
                };
                self.send(
                    session,
                    Report::Chat(ChatReport::Answered(number, Ok(answer))),
                );
            }
            ChatOrder::Call { number, call, .. } => {
                let answer = computer.answers(call.operation, &params(&call));
                let answer = ChatReport::Answered(number, answer.map_err(refusal));
                self.send(session, Report::Chat(answer));
            }
            ChatOrder::Watch { number, call, .. } => {
                if self.talks.watches.contains_key(&number.0) {
                    computer.watch(number.0, call.operation, &params(&call));
                    self.send(session, Report::Chat(ChatReport::WatchStands(number)));
                }
            }
            ChatOrder::Forget(_) | ChatOrder::TakeBack(_) | ChatOrder::Close(_) => {
                unreachable!("they don't travel")
            }
        }
        self.tells_of_chats(at);
    }

    /// Sends what the chats of a computer have to say by themselves.
    pub fn tells_of_chats(&mut self, at: At) {
        let Some(computer) = self.talks.computers.get_mut(&at) else {
            return;
        };
        let notices = std::mem::take(&mut computer.notices);
        for (number, sent) in notices {
            let Some(session) = self.living_session(at) else {
                return;
            };
            let number = Number(number);
            let report = match sent {
                Sent::Notice(body) => ChatReport::Notice(number, body.to_string().into_bytes()),
                Sent::End(is_lost) => {
                    let lost = || ChatRefusal::WayLost("module_restarted".into());
                    ChatReport::WatchEnded(number, if is_lost { Err(lost()) } else { Ok(()) })
                }
                Sent::Refused(why) => ChatReport::WatchEnded(number, Err(refusal(why))),
            };
            self.send(session, Report::Chat(report));
        }
    }

    pub fn nobody_reads_at(&mut self, at: At) {
        if let Some(computer) = self.talks.computers.get_mut(&at) {
            computer.disconnected();
        }
    }

    /// A message of the phone arrives, if it's for one of these chats.
    pub fn is_said_in_a_chat(&mut self, at: At, call: &Call) -> Option<Answer> {
        let is_for_a_chat = [
            "session.enqueue_user_message",
            "session.chat_take_back",
            "session.retry_unsent",
        ];
        if !is_for_a_chat.contains(&call.operation) {
            return None;
        }
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let session = params["session"].as_str().expect("a session");
        let is_a_work = self.talks.works.iter().any(|key| key.1 == session);
        assert!(!is_a_work, "{} to a work", call.operation);
        let is_ours = |(_, (_, key)): (&String, &(At, Key))| key.1 == session;
        if !self.talks.homes.iter().any(is_ours) {
            return None;
        }
        if call.operation == "session.enqueue_user_message"
            && let Some(&(max, legacy)) = self.talks.request_limits.get(&at)
        {
            let bytes = serde_json::json!({"method": call.operation, "params": params})
                .to_string()
                .len();
            if bytes > max {
                let detail = serde_json::json!({"reason": "request_too_large", "bytes": bytes, "maxBytes": max});
                return Some(Answer::Refused {
                    code: "invalid_request".into(),
                    detail: (!legacy).then(|| detail.to_string().into_bytes()),
                    message: legacy.then(|| "request exceeds 64 KiB".into()),
                });
            }
        }
        let computer = self.talks.computers.entry(at).or_default();
        if call.operation == "session.enqueue_user_message" {
            // With everything in it, so that the same words twice are two messages. In JSON a line break ends with a letter, which would
            // hide the word behind it.
            self.speaker.arrived.insert(call.params.replace("\\n", " "));
        }
        let answer = match computer.answers(call.operation, &params) {
            Ok(body) => Answer::Body(body),
            Err(Failure::Refused { code, detail, .. }) => Answer::Refused {
                code,
                detail: detail.map(|detail| detail.to_string().into_bytes()),
                message: None,
            },
            Err(other) => panic!("a service never says {other:?}"),
        };
        self.tells_of_chats(at);
        Some(answer)
    }

    // The person

    pub fn opens_the_chat(&mut self, fonso: &str) {
        self.open_page(OpenPage::Chat(OpenChat {
            fonso: fonso.into(),
            aim: Aim::Usual,
        }));
        self.run(0);
        self.does_in_the_chat(OnChat::Shows(Level::Everything));
    }

    /// The person does something on the chat that the screen shows.
    pub fn does_in_the_chat(&mut self, input: OnChat) {
        if let Some(page) = &self.screens.chat {
            let number = page.number;
            self.command(Kind::OnPage(number, phone_core::PageInput::Chat(input)));
        }
    }

    /// The person writes one word and sends it.
    pub fn says(&mut self, fonso: &str) -> CommandId {
        let word = self.new_word();
        let id = self.command(Kind::Send(ToFonso {
            edition: 0,
            fonso: fonso.into(),
            text: word.trim().into(),
            files: Vec::new(),
        }));
        let number = self.talks.last_word;
        self.talks.sent.insert(number, (fonso.to_owned(), id));
        id
    }

    pub fn does_with_own(&mut self, message: &MessageId, what: OnMessage) -> CommandId {
        self.command(Kind::OnMessage(message.clone(), what))
    }

    /// The person deletes a message. The computer hears of it when that is done, and not before: a phone that is full refuses
    /// it, and then the message is still there.
    pub fn deletes_own(&mut self, fonso: &str, message: &phone_core::chat_outbox::Message) {
        let command = self.does_with_own(&message.id, OnMessage::Delete);
        let words = words_in(&message.text).collect();
        let deleted = (fonso.to_owned(), message.id.clone(), words);
        self.talks.deleted.insert(command, deleted);
    }

    /// The person wants to edit a message. The screen goes on by itself until its words are in the field.
    pub fn edits_own(&mut self, fonso: &str, message: &MessageId) {
        let command = self.does_with_own(message, OnMessage::Edit);
        let edits = Edits {
            fonso: fonso.to_owned(),
            message: message.clone(),
            step: Step::HandsBack,
        };
        self.talks.edits.insert(command, edits);
    }

    /// Whether the words of a message are about to come into this field. Then nobody sends anything from it, and no other message
    /// is edited: the page has only this one field.
    pub fn waits_for_the_field(&self, fonso: &str) -> bool {
        let mut edits = self.talks.edits.values();
        edits.any(|edits| edits.fonso == fonso)
    }

    pub fn goes_on_with_edits(&mut self) {
        if !self.has_a_core() {
            return;
        }
        let ends = &self.screens.ends;
        let (over, open) = std::mem::take(&mut self.talks.edits)
            .into_iter()
            .partition(|(command, _)| ends.contains_key(command));
        self.talks.edits = open;
        let over: BTreeMap<CommandId, Edits> = over;
        for (command, mut edits) in over {
            let end = self.screens.ends[&command].clone();
            let id = edits.fonso.as_str().into();
            let field = Field::Fonso(edits.fonso.as_str().into());
            self.trace(&format!(
                "EDIT {command} of {:?}, {:?}: {end:?}",
                edits.message, edits.step
            ));
            match end {
                End::Draft(field_now) if edits.step == Step::Reads => {
                    for word in words_in(&field_now.text) {
                        assert!(self.talks.back.insert(word), "w{word} is back twice");
                        self.talks.gone.insert(word);
                    }
                    let command = self.empties(&edits.fonso, field);
                    edits.step = Step::Empties;
                    self.talks.edits.insert(command, edits);
                }
                End::Done if edits.step == Step::Empties => {}
                End::Refused(_) | End::NotSent if edits.step == Step::Empties => {
                    let command = self.empties(&edits.fonso, field);
                    self.talks.edits.insert(command, edits);
                }
                // The app may have been killed before the reply, and the next core finds nothing to do.
                End::Done | End::Refused(Refused::Gone) => {
                    let own = self.core().messages_of(&id);
                    let is_there = own.iter().any(|own| own.message.id == edits.message);
                    let command = if is_there {
                        self.does_with_own(&edits.message, OnMessage::Edit)
                    } else {
                        edits.step = Step::Reads;
                        self.command(Kind::ReadDraft(field))
                    };
                    self.talks.edits.insert(command, edits);
                }
                End::Refused(_) | End::NotSent if edits.step == Step::Reads => {
                    let command = self.command(Kind::ReadDraft(field));
                    self.talks.edits.insert(command, edits);
                }
                End::Refused(_) | End::NotSent => {}
                other => panic!("no answer to an edit: {other:?}"),
            }
        }
    }

    fn empties(&mut self, fonso: &str, field: Field) -> CommandId {
        let computer = self.talks.homes[fonso].0;
        let text = String::new();
        self.command_at(
            computer,
            Kind::Draft {
                field,
                text,
                edition: 0,
                cursor: None,
                answers: None,
                urgent: false,
            },
        )
    }

    pub fn settles_what_was_deleted(&mut self) {
        let ends = &self.screens.ends;
        let (over, open) = std::mem::take(&mut self.talks.deleted)
            .into_iter()
            .partition(|(command, _)| ends.contains_key(command));
        self.talks.deleted = open;
        let over: BTreeMap<CommandId, (String, MessageId, Vec<u64>)> = over;
        for (command, (fonso, message, words)) in over {
            // The app may have been killed between the deletion and its reply. The command is given again to the next core,
            // which finds nothing to delete.
            let is_done = matches!(
                self.screens.ends[&command],
                End::Done | End::Refused(Refused::Gone)
            );
            if is_done {
                self.talks.gone.extend(words);
                self.in_the_chat(&fonso, |chat| chat.settles(message.as_str()));
            }
        }
    }

    // What is looked at

    /// The Fonso whose chat is open, if the page of a chat is.
    pub fn chat_on_the_screen(&self) -> Option<String> {
        match &self.person.open {
            Some(OpenPage::Chat(chat)) if self.view == phone_core::View::Chat => {
                Some(chat.fonso.to_string())
            }
            _ => None,
        }
    }

    /// The same, also while a step or the search lies over the chat.
    pub fn fonso_of_the_chat(&self) -> Option<String> {
        use phone_core::View::{Chat, Search, Step};
        match &self.person.open {
            Some(OpenPage::Chat(chat)) if matches!(self.view, Chat | Search | Step) => {
                Some(chat.fonso.to_string())
            }
            _ => None,
        }
    }

    /// The phone has lost what it had kept of the computers.
    pub fn forgets_all_chats(&mut self) {
        assert!(!self.has_a_core());
        for entry in std::fs::read_dir(self.folder.path()).expect("the folder") {
            let entry = entry.expect("a file");
            if entry.file_name().to_string_lossy().starts_with("cache") {
                std::fs::remove_file(entry.path()).expect("nobody has it open");
            }
        }
    }

    pub fn last_word(&self) -> u64 {
        self.talks.last_word
    }

    /// The service that runs the commands starts anew where this Fonso is.
    pub fn tools_restart(&mut self, fonso: &str) {
        let at = self.talks.homes[fonso].0;
        if let Some(computer) = self.talks.computers.get_mut(&at) {
            computer.restart_tools();
            self.tells_of_chats(at);
        }
    }

    /// The rows of the open chat, each as its text.
    pub fn lines(&self) -> Vec<String> {
        let rows = self.screens.chat.iter().flat_map(|page| &page.rows);
        rows.map(|row| text_of(row).trim().to_owned())
            .filter(|text| !text.is_empty())
            .collect()
    }

    /// The words on the page in their order.
    pub fn words_on_the_page(&self) -> Vec<u64> {
        let lines = self
            .lines()
            .into_iter()
            .map(|line| words_in(&line).collect::<Vec<_>>());
        lines.flatten().collect()
    }

    /// The chat of a Fonso, as its computer has it.
    pub fn chat_of(&self, fonso: &str) -> &Chat {
        let (at, key) = &self.talks.homes[fonso];
        &self.talks.computers[at].chats[key]
    }

    /// The words that the chat of a Fonso has, in their order, with those that are only being written.
    pub fn words_in_the_chat(&self, fonso: &str) -> Vec<u64> {
        let (at, key) = &self.talks.homes[fonso];
        let chat = &self.talks.computers[at].chats[key];
        let mut words = Vec::new();
        for message in &chat.messages {
            for part in message["parts"].as_array().expect("parts") {
                words.extend(words_in(part["text"].as_str().unwrap_or_default()));
            }
        }
        if let Some(live) = &chat.live {
            words.extend(words_in(&live.text));
        }
        words
    }

    /// The core has done everything that it had to do. Then the open page has each message of the person exactly once, and
    /// no word twice.
    pub fn check_the_chat(&mut self) {
        let Some(fonso) = self.fonso_of_the_chat() else {
            return;
        };
        if self.is_slow || self.storage_hangs || self.is_stopped() || !self.has_a_core() {
            return;
        }
        // In the back nobody looks, and the page is brought up to date with the first frame in front.
        if !self.front {
            return;
        }
        self.trace(&format!(
            "PAGE {fonso} {:?} {:?}",
            self.lines(),
            self.screens.chat.as_ref().map(|page| &page.facts)
        ));
        let own = self.core().messages_of(&fonso.as_str().into());
        self.trace(&format!(
            "OWN {:?}",
            own.iter()
                .map(|own| (own.message.text.clone(), own.message.state.clone()))
                .collect::<Vec<_>>()
        ));
        let words = self.words_on_the_page();
        let once: BTreeSet<u64> = words.iter().copied().collect();
        assert_eq!(once.len(), words.len(), "a word is there twice: {words:?}");
        let page = self.screens.chat.as_ref();
        // They stand at the chat's end, and a page that shows another part of the chat doesn't have them.
        if page.is_none_or(|page| page.facts.below == Edge::More) {
            return;
        }
        let id = fonso.as_str().into();
        for own in self.core().messages_of(&id) {
            // The history can have been written anew before the outbox has heard that the message was in it.
            let words = words_in(&own.message.text);
            for word in words.filter(|word| !self.talks.gone.contains(word)) {
                assert!(
                    once.contains(&word),
                    "w{word} isn't on the page: {:#?}",
                    self.lines()
                );
            }
        }
    }
}
