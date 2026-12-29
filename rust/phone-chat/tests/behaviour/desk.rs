//! An open chat whose computer is the test itself: it sees every request and says every answer. For recorded answers.

use alfonso_chat::chat_levels::Level;
use phone_chat::{
    Address, Aim, Chats, Event, Facts, Failure, Kept, Now, Number, OfAWork, Order, PageId, Says,
    Shown, Step, StepAct, Unknown, Zone,
};
use serde_json::{Value, json};

use crate::drawn::Shelf;
use crate::over::Over;
use crate::phone::{PAGE, STUDIO};
use phone_chat::fakes::Chat;

pub struct Desk {
    /// What the computer has.
    pub chat: Chat,
    watch: Number,
    pub chats: Chats,
    pub now: Now,
    pub over: Over,
    /// Calls and watches that nobody has answered yet: their number, operation and parameters.
    pub asked: Vec<(Number, &'static str, Value)>,
    /// What was given up or closed.
    pub given_up: Vec<Number>,
    pub shelf: Shelf,
    /// What the page says beside its rows.
    pub facts: Facts,
    /// What the phone has on its disk of the chat.
    pub copy: Option<Vec<u8>>,
    /// What the outbox has to hear of its messages.
    pub shown: Vec<Shown>,
    /// How often something was to be read from the disk or written to it.
    pub copies: usize,
    /// How often the outbox was told something about the chat itself.
    pub said_of_the_chat: usize,
    /// What nobody has told the page yet, with the page that has asked.
    pub unknown: Vec<(PageId, Unknown)>,
}

/// The page of a transcript, and the work that it's of.
pub const WORK: &str = "work:1 ses one";
pub const BIRCH: &str = "agent_birch";

pub fn work() -> OfAWork {
    OfAWork {
        title: "Compare the coastal gauges".into(),
        fonso: BIRCH.into(),
    }
}

pub fn at(harness: &str, session: &str) -> Address {
    Address {
        computer: Some(STUDIO),
        harness: harness.into(),
        session: session.into(),
    }
}

/// The person opens the transcript of a work, which is there.
pub fn opens_the_work(harness: &str, session: &str) -> Event {
    Event::OpenWork {
        page: WORK.into(),
        work: work(),
        at: at(harness, session),
        level: Level::Everything,
        aim: Aim::Usual,
    }
}

pub fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}

impl Desk {
    /// Opens a chat that has the messages of this page, all of them.
    pub fn open(harness: &str, session: &str, page: &Value) -> Self {
        let mut desk = Self::before_the_opening(harness, session);
        desk.chat.messages = page["result"]["messages"].as_array().unwrap().clone();
        desk.chat.busy = page["result"]["activity"] == "busy";
        let (number, params) = desk.take("session.chat_watch");
        desk.watch = number;
        let first = desk.chat.opening(number.0, &params);
        desk.notice(number, &json!({ "result": first }));
        desk.wait(100);
        desk
    }

    /// A chat was opened, and its watch has said nothing yet.
    pub fn before_the_opening(harness: &str, session: &str) -> Self {
        Self::with_a_copy(harness, session, None)
    }

    /// The same on a phone that has kept something of the chat.
    pub fn with_a_copy(harness: &str, session: &str, copy: Option<Vec<u8>>) -> Self {
        let mut desk = Self::with_nothing_open(harness, session, copy);
        desk.give(Event::Open {
            page: PAGE.into(),
            at: Some(at(harness, session)),
            level: Level::Everything,
            aim: Aim::Usual,
        });
        desk
    }

    /// The same chat as the transcript of a work.
    pub fn of_a_work(harness: &str, session: &str) -> Self {
        let mut desk = Self::with_nothing_open(harness, session, None);
        desk.give(opens_the_work(harness, session));
        desk
    }

    fn with_nothing_open(harness: &str, session: &str, copy: Option<Vec<u8>>) -> Self {
        let mut desk = Self {
            chat: Chat::new(harness, session),
            watch: Number(0),
            chats: Chats::new(Zone::Utc, sentences::Language::English),
            now: Now {
                display: 1_000,
                steady: 5_000,
                real: 1_800_000_000_000,
            },
            over: Over::default(),
            asked: Vec::new(),
            given_up: Vec::new(),
            shelf: Shelf::default(),
            facts: Facts::default(),
            copy,
            shown: Vec::new(),
            copies: 0,
            said_of_the_chat: 0,
            unknown: Vec::new(),
        };
        desk.give(Event::Session {
            computer: STUDIO,
            session: Some(1),
        });
        desk.give(Event::Answers {
            computer: STUDIO,
            answers: true,
        });
        desk
    }

    /// Something happens in the chat, and its watch tells of it.
    pub fn write(&mut self, what: impl FnOnce(&mut Chat)) {
        what(&mut self.chat);
        for (_, notice) in self.chat.tells() {
            self.notice(self.watch, &notice);
        }
        self.wait(1_000);
    }

    pub fn give(&mut self, event: Event) {
        let out = self.chats.handle(event, self.now);
        self.shown.extend(out.shown);
        self.said_of_the_chat += out.gives_back.len() + out.steers.len();
        self.unknown.extend(out.unknown);
        for order in out.orders {
            match order {
                Order::Load { number, recipe } => {
                    self.copies += 1;
                    let ready = (self.copy.as_ref()).and_then(|copy| recipe.read(copy));
                    self.give(Event::Loaded {
                        number,
                        ready: ready.map(Box::new),
                    });
                }
                Order::Ask {
                    number, request, ..
                } if request.operation == "agent.session_for_harness" => {
                    let runner = json!({"result": {"runner": "thalamus-harness"}});
                    self.answer(number, Ok(&runner));
                }
                Order::Ask {
                    number, request, ..
                } => self.asked.push((number, request.operation, request.params)),
                Order::Watch {
                    number,
                    operation,
                    params,
                    ..
                } => self.asked.push((number, operation, params)),
                Order::Forget(number) | Order::Close(number) => {
                    self.asked.retain(|(asked, ..)| *asked != number);
                    self.given_up.push(number);
                }
                Order::Keep(Kept { bytes, .. }) => {
                    self.copies += 1;
                    self.copy = bytes;
                }
                Order::Cards(job) => {
                    if let Some(read) = self.shelf.does(job) {
                        self.give(Event::CardsRead(Box::new(read)));
                    }
                }
            }
        }
        self.over.fetch(&mut self.chats, self.now);
        while let Some(batch) = self.chats.batch() {
            self.facts = batch.facts;
        }
    }

    /// The oldest open request for this operation.
    pub fn take(&mut self, operation: &str) -> (Number, Value) {
        let at = self
            .asked
            .iter()
            .position(|(_, asked, _)| *asked == operation);
        let at = at.unwrap_or_else(|| panic!("no {operation} in {:?}", self.asked));
        let (number, _, params) = self.asked.remove(at);
        (number, params)
    }

    pub fn answer(&mut self, number: Number, answer: Result<&Value, Failure>) {
        self.give(Event::Answer {
            number,
            result: answer.map(bytes),
        });
    }

    pub fn notice(&mut self, number: Number, notice: &Value) {
        self.give(Event::Notice {
            number,
            body: bytes(notice),
        });
    }

    pub fn wait(&mut self, ms: i64) {
        let end = self.now.display + ms;
        while let Some(at) = self.chats.wake_at().filter(|at| *at <= end) {
            let passed = (at - self.now.display).max(0);
            self.now.display += passed;
            self.now.steady += passed;
            self.now.real += passed;
            self.give(Event::Tick);
        }
        self.now.real += end - self.now.display;
        self.now.steady += end - self.now.display;
        self.now.display = end;
    }

    /// The names of all calls that the page has, from the top.
    pub fn calls(&self) -> Vec<String> {
        let rows = self.chats.rows();
        let names = rows.iter().filter_map(|row| match &row.says {
            Says::Call(call) => call.call.clone(),
            _ => None,
        });
        names.collect()
    }

    pub fn tap(&mut self, nth: usize) {
        let call = self.calls()[nth].clone();
        self.give(Event::Step(StepAct::Open { call }));
    }

    pub fn step(&self) -> &Step {
        self.over.step.as_ref().expect("an open step")
    }
}

/// What a newest page says of messages that were read whole.
pub fn page_of(exact: &Value) -> Value {
    let mut messages = exact["result"]["messages"].clone();
    for message in messages.as_array_mut().unwrap() {
        for part in message["parts"].as_array_mut().unwrap() {
            let part = part.as_object_mut().unwrap();
            part.remove("content");
            part.remove("media");
            if part["arguments"].is_object() {
                part["arguments"] = part["arguments"].to_string().into();
            }
        }
    }
    json!({"result": {"messages": messages, "version": "v", "reachedStart": true, "activity": "idle"}})
}

/// A page with one reply that holds these calls. Each is a tool, its id, its arguments, and whether it has ended.
pub fn page_with(calls: &[(&str, &str, Value, bool)]) -> Value {
    let parts = calls.iter().enumerate().map(|(nth, (tool, id, arguments, ended))| {
        let mut part = json!({
            "type": "tool", "tool": tool, "callId": id, "arguments": arguments.to_string(), "argumentsTruncated": false,
            "partIndex": nth, "partKey": nth.to_string(),
        });
        if *ended {
            part["outputBytes"] = 5.into();
            part["finishedAtMs"] = 1_800_000_000_000_i64.into();
        }
        part
    });
    let parts: Vec<Value> = parts.collect();
    let is_over = calls.iter().all(|(.., ended)| *ended);
    let (activity, state) = if is_over {
        ("idle", "completed")
    } else {
        ("busy", "active")
    };
    json!({"result": {
        "messages": [{"messageId": "m1", "ordinal": 7, "role": "assistant", "createdAtMs": 1_800_000_000_000_i64, "parts": parts}],
        "version": "v", "reachedStart": true, "activity": activity, "lastRun": {"runId": "r", "state": state},
    }})
}

/// The same message, read whole, with what each call has given back.
pub fn whole(page: &Value, contents: &[&str]) -> Value {
    let mut messages = page["result"]["messages"].clone();
    let parts = messages[0]["parts"].as_array_mut().unwrap();
    for (part, content) in parts.iter_mut().zip(contents) {
        part["content"] = (*content).into();
        part["isError"] = false.into();
        let arguments: Value = serde_json::from_str(part["arguments"].as_str().unwrap()).unwrap();
        part["arguments"] = arguments;
    }
    json!({"result": {"fullContent": true, "historyVersion": 1, "messages": messages, "reachedStart": true}})
}
