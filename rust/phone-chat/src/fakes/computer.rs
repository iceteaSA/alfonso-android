//! A computer that has chats and serves each as one list of entries, the way Chat Views does.
//!
//! It keeps the truth: what the Fonso and the person have written. `list` tells that as entries, and here it's asked for them,
//! watched, restarted and moved.

use std::collections::{BTreeMap, HashMap};

use serde_json::{Map, Value, json};

use super::cards::Makers;
use super::list::Log;
use super::sending::{Sends, Took};
use super::services::{Shell, Tools};
use crate::{Failure, refused};

/// A chat's name: its harness and its session.
pub type Key = (String, String);

#[derive(Default)]
pub struct Computer {
    pub chats: HashMap<Key, Chat>,
    /// Who runs each session. Those that aren't in here are unrecorded.
    pub runners: HashMap<Key, String>,
    /// Its CortexKit is from the time before chats were served as a list.
    pub is_old: bool,
    /// What it sends by itself, by the number of the watch.
    pub notices: Vec<(u64, Sent)>,
    /// How often each operation was called.
    pub calls: BTreeMap<String, usize>,
    pub tools: Tools,
    pub makers: Makers,
    /// The service that keeps the questions is busy, and refuses to read one.
    pub refuses_questions: bool,
}

pub enum Sent {
    Notice(Value),
    /// The watch ends. With `true` because the way to the service is lost, as when it restarts.
    End(bool),
    /// The watch isn't opened at all.
    Refused(Failure),
}

/// A reply that is being written.
#[derive(Clone)]
pub struct Live {
    pub id: String,
    pub text: String,
    pub calls: Vec<Call>,
}

#[derive(Clone)]
pub struct Call {
    pub id: String,
    pub key: String,
    /// The file that is read, or the command that is run.
    pub path: String,
    pub is_command: bool,
    pub ended: bool,
}

pub struct Chat {
    pub key: Key,
    pub messages: Vec<Value>,
    pub live: Option<Live>,
    /// The commands that its calls have started.
    pub shells: Vec<Shell>,
    pub busy: bool,
    /// The names of messages begin with it, so that two chats never share one unless they are meant to.
    pub names: &'static str,
    /// Live replies stream under another id than the one that they are stored under.
    pub renames: bool,
    /// What it has got from apps.
    pub sends: Sends,
    /// A message that waits can be taken back.
    pub gives_back: bool,
    /// The records of calls, by their keys.
    pub records: HashMap<String, Value>,
    /// What its Fonso has asked, by the ids of the questions, each as `ask.get` gives it.
    pub questions: BTreeMap<String, Value>,
    /// How the background work of calls ended, by their keys. A question to another Fonso is such work.
    pub completions: HashMap<String, Value>,
    /// What the makers of its tools have kept for the pages of calls, by the calls' keys.
    pub details: HashMap<String, Value>,
    /// Every second command that has ended has a detail, too.
    pub keeps_details: bool,
    /// Its tools say which version of their cards belongs to a call, and what a call has done is recorded for them.
    pub has_cards: bool,
    /// What a call has given back beside its text, by its id.
    pub returns: HashMap<String, Value>,
    /// More that the chat says of itself, and what it says otherwise.
    pub says: Map<String, Value>,
    /// No app may read it.
    pub is_closed: Option<Failure>,
    /// Its program is off, see [`Chat::turns_off`].
    pub(super) is_off: bool,
    /// The live name and the stored one of each reply that has two.
    pub(super) aliases: Vec<(String, String)>,
    pub(super) incarnation: u64,
    pub(super) next: u64,
    pub(super) run: u64,
    /// The number of the last message that was ever stored. None is given twice.
    pub(super) last_ordinal: u64,
    pub log: Log,
}

impl Chat {
    pub fn new(harness: &str, session: &str) -> Self {
        Self {
            key: (harness.into(), session.into()),
            messages: Vec::new(),
            live: None,
            shells: Vec::new(),
            busy: false,
            names: "m",
            renames: false,
            sends: Sends::default(),
            gives_back: false,
            records: HashMap::new(),
            questions: BTreeMap::new(),
            completions: HashMap::new(),
            details: HashMap::new(),
            keeps_details: false,
            has_cards: false,
            returns: HashMap::new(),
            says: Map::new(),
            is_closed: None,
            is_off: false,
            aliases: Vec::new(),
            incarnation: 1,
            next: 1,
            run: 0,
            last_ordinal: 0,
            log: Log::default(),
        }
    }

    /// The same history in another place, as after a move of the Fonso or a change of its harness: the names stay, and somebody
    /// else counts. What was being written has to be stored before.
    pub fn moved_to(&self, harness: &str, session: &str) -> Self {
        Self {
            messages: self.messages.clone(),
            shells: self.shells.clone(),
            names: self.names,
            renames: self.renames,
            next: self.next,
            records: self.records.clone(),
            questions: self.questions.clone(),
            completions: self.completions.clone(),
            details: self.details.clone(),
            keeps_details: self.keeps_details,
            has_cards: self.has_cards,
            returns: self.returns.clone(),
            aliases: self.aliases.clone(),
            incarnation: self.incarnation + 100,
            sends: self.sends.clone(),
            gives_back: self.gives_back,
            run: self.run,
            last_ordinal: self.last_ordinal,
            ..Self::new(harness, session)
        }
    }
}

impl Chat {
    /// The program that runs the chat is off, and an open watch says so.
    pub fn turns_off(&mut self, runner: &str) {
        self.is_off = true;
        self.says
            .insert("trouble".into(), "provider_unavailable".into());
        self.says.insert("troubleDetail".into(), away(runner));
    }

    /// It has been off for so long that Chat Views doesn't hold the chat any more. Who opens it is refused.
    pub fn is_let_go(&mut self, runner: &str) {
        let detail = Some(away(runner));
        self.is_closed = Some(refused("provider_unavailable", "Broca route lost", detail));
    }

    /// The program is back.
    pub fn turns_on(&mut self) {
        self.is_off = false;
        self.is_closed = None;
        self.says.clear();
    }
}

fn away(runner: &str) -> Value {
    json!({"cause": "runner_away", "runner": runner})
}

fn key_of(params: &Value) -> Key {
    // Without a harness it's the service's own runner that is meant.
    let harness = params.get("harness").map_or(Some("broca"), Value::as_str);
    let session = params["session"].as_str();
    (
        harness.expect("a name").into(),
        session.expect("a name").into(),
    )
}

impl Computer {
    pub fn with(chat: Chat) -> Self {
        let mut computer = Self::default();
        computer
            .runners
            .insert(chat.key.clone(), "thalamus-harness".into());
        computer.chats.insert(chat.key.clone(), chat);
        computer
    }

    /// The only chat of a computer that has one.
    pub fn chat(&mut self) -> &mut Chat {
        self.chats.values_mut().next().expect("a chat")
    }

    pub fn of(&mut self, params: &Value) -> Result<&mut Chat, Failure> {
        self.chats
            .get_mut(&key_of(params))
            .ok_or_else(|| refused("session_unknown", "the chat left this session", None))
    }

    /// The chat for whoever wants to read it.
    fn list_of(&mut self, params: &Value) -> Result<&mut Chat, Failure> {
        if self.is_old {
            return Err(refused(
                "unknown_method",
                "there is no such operation",
                None,
            ));
        }
        let chat = self.of(params)?;
        match &chat.is_closed {
            Some(why) => Err(why.clone()),
            None => Ok(chat),
        }
    }

    /// The body of the answer to a call, as it's sent.
    pub fn answers(&mut self, operation: &str, params: &Value) -> Result<Vec<u8>, Failure> {
        let answer = self.call(operation, params)?;
        // The answer to a message is one of the few that stand by themselves.
        let is_bare = operation == "session.enqueue_user_message";
        let body = if is_bare {
            answer
        } else {
            json!({"result": answer})
        };
        Ok(body.to_string().into_bytes())
    }

    pub fn call(&mut self, operation: &str, params: &Value) -> Result<Value, Failure> {
        *self.calls.entry(operation.into()).or_default() += 1;
        match operation {
            "session.chat_read" if params["text"].is_string() => {
                let words = self.of(params)?.words_from(params);
                words.ok_or_else(|| refused("message_unknown", "no such words", None))
            }
            "session.chat_read" => {
                self.tell(&key_of(params));
                Ok(self.list_of(params)?.log.reads(params))
            }
            "session.retry_unsent" => {
                let answer = self
                    .list_of(params)?
                    .retry(params)
                    .ok_or_else(|| refused("retry_stale", "not available", None))?;
                self.tell(&key_of(params));
                Ok(answer)
            }
            "session.chat_take_back" => {
                let answer = self.list_of(params)?.take_back(params);
                self.tell(&key_of(params));
                Ok(answer)
            }
            "session.stop" => {
                let answer = self.of(params)?.stops(params);
                self.tell(&key_of(params));
                Ok(answer)
            }
            "session.transcript_page" => {
                let ordinal = params["messageOrdinal"].as_u64();
                self.of(params)?
                    .exact(ordinal.expect("only one message is read"))
            }
            "session.enqueue_user_message" => {
                if let Some(detail) = self.of(params)?.sends.runner_refuses.clone() {
                    return Err(refused("runner_refused", "no", Some(detail)));
                }
                let took = self.of(params)?.takes(params);
                self.tell(&key_of(params));
                match took {
                    Took::It => Ok(json!({"ok": true, "duplicate": false})),
                    Took::Refused => Err(refused("task_paused", "no", None)),
                    Took::TakenBack => {
                        Ok(json!({"ok": false, "code": "taken_back", "terminal": true}))
                    }
                }
            }
            "agent.session_for_harness" => {
                let Some(runner) = self.runners.get(&key_of(params)) else {
                    return Err(refused("not_found", "nobody has registered it", None));
                };
                let mut answer = params.clone();
                answer["runner"] = runner.as_str().into();
                Ok(answer)
            }
            "ask.get" => {
                // Without it, the computer would say that there's no question that went to another Fonso.
                assert_eq!(params["with_recipient"], true);
                if self.refuses_questions {
                    return Err(refused("store_busy", "not now", None));
                }
                let id = params["requestID"].as_str().expect("one question");
                let mut chats = self.chats.values();
                let question = chats.find_map(|chat| chat.questions.get(id));
                Ok(question.cloned().unwrap_or_default())
            }
            "context.search" => self.search(params),
            "display.views" | "display.template" => self.draws(operation, params),
            "session.tool_detail" => self.detail(params),
            "session.view_read" => self.read_for_a_page(params),
            other => panic!("the phone calls {other}"),
        }
    }

    pub fn watch(&mut self, number: u64, operation: &str, params: &Value) {
        *self.calls.entry(operation.into()).or_default() += 1;
        if self.watch_tools(number, operation, params) {
            return;
        }
        assert_eq!(operation, "session.chat_watch");
        self.tell(&key_of(params));
        let first = self
            .list_of(params)
            .map(|chat| chat.log.opens(number, params));
        if first.is_err()
            && let Ok(chat) = self.of(params)
            && chat.is_off
            && let Some(last) = chat.log.what_became_of_messages(params)
        {
            let last = json!({ "result": last });
            self.notices.push((number, Sent::Notice(last)));
        }
        self.notices.push(match first {
            Ok(first) => (number, Sent::Notice(json!({"result": first}))),
            Err(why) => (number, Sent::Refused(why)),
        });
    }

    pub fn close(&mut self, number: u64) {
        self.tools.close(number);
        for chat in self.chats.values_mut() {
            chat.log.closes(number);
        }
    }

    /// Everything that hangs on the connection is gone.
    pub fn disconnected(&mut self) {
        self.notices.clear();
        self.tools.clear();
        for chat in self.chats.values_mut() {
            chat.log.closes_all();
        }
    }

    /// Twenty seconds are over: each watch says that it still stands.
    pub fn signs(&mut self) {
        let signs = self.chats.values().flat_map(|chat| chat.log.signs());
        let signs = signs.map(|(number, sign)| (number, Sent::Notice(sign)));
        self.notices.extend(signs.collect::<Vec<_>>());
    }

    /// Does something to a chat, and tells the watches of it. All of it is one moment, so it comes in one notice.
    pub fn change<T>(&mut self, key: &Key, what: impl FnOnce(&mut Chat) -> T) -> T {
        let out = what(self.chats.get_mut(key).expect("a chat"));
        self.tell(key);
        self.tell_tools();
        out
    }

    /// Tells the watches of a chat what is new in it.
    fn tell(&mut self, key: &Key) {
        if let Some(chat) = self.chats.get_mut(key) {
            let notices = chat.tells().into_iter();
            let notices = notices.map(|(number, notice)| (number, Sent::Notice(notice)));
            self.notices.extend(notices);
        }
    }

    /// The service restarts. Its watches end, it counts from a higher number, and tells a watch nothing of what was withdrawn before. With `loses`
    /// the harness has restarted, too: a reply that wasn't stored is lost, and the list has another name.
    pub fn restart(&mut self, loses: bool) {
        for chat in self.chats.values_mut() {
            let ends = chat.log.closes_all().into_iter();
            self.notices
                .extend(ends.map(|watch| (watch, Sent::End(true))));
            if loses {
                chat.live = None;
                // The version of the runner's history is in the name of the list, and a harness that starts begins a new one.
                chat.incarnation += 1;
            }
            chat.tells();
            chat.log.starts_anew();
        }
    }
}
