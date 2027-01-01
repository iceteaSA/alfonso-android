//! A phone with these pages, and the words with which the tests speak of computers.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_computers::{
    At, Came, Computer, Computers, Event, Link, Offered, Order, Page, QuestionId, What,
};
use phone_views::{ComputerKey, ComputerName, Millis, Reach};
use sentences::{Sentence, text};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

pub fn key(name: &str) -> ComputerKey {
    name.into()
}

/// It answers, and it offers both questions.
pub fn on(name: &str) -> Computer {
    on_with(name, 1, Offered::Yes)
}

pub fn on_with(name: &str, session: u64, offered: Offered) -> Computer {
    Computer {
        key: key(name),
        pairing: 1,
        name: Arc::new(ComputerName {
            name: name.into(),
            mark: None,
        }),
        reach: Reach::Answering,
        link: Some(Link {
            session,
            read: offered,
            notes: offered,
        }),
    }
}

pub fn off(name: &str) -> Computer {
    Computer {
        reach: Reach::silent(Some(1_798_737_600_000)),
        link: None,
        ..on(name)
    }
}

pub fn part(id: &str, version: &str) -> Value {
    json!({
        "module_id": id, "name": format!("The {id}"), "version": version, "state": "running",
        "enabled": true, "live": true, "health": "ok", "health_line": "Running normally",
        "resources": {}, "cpu_last_hour": {},
    })
}

pub fn row(id: &str, from: &str, to: &str) -> Value {
    json!({"id": id, "name": format!("The {id}"), "from": from, "to": to})
}

/// What a computer answers.
pub fn answer(parts: &[Value], updates: &[Value]) -> Vec<u8> {
    let computer = json!({
        "schema": "ck.computer/v1", "read_at_ms": 1, "cortexkit": {"version": "0.25.80"},
        "parts": parts,
        "updates": {"report": {
            "schema": "ck.upgrade.check/v1", "index": {"state": "ok"}, "updates": updates,
        }},
        "update_from_here": {"possible": true},
    });
    json!({ "computer": computer }).to_string().into_bytes()
}

/// What a computer answers when it's asked for the notes of this part.
pub fn notes(part: &str, to: &str, versions: &[(&str, &str)]) -> Vec<u8> {
    let entries = versions.iter().map(|(version, notes)| {
        json!({"version": version, "published_at": "2026-12-20T10:00:00Z", "notes": notes})
    });
    let changelog = json!({"entries": entries.collect::<Vec<_>>()});
    json!({"notes": {"part": part, "from": "0.0.1", "to": to, "changelog": changelog}})
        .to_string()
        .into_bytes()
}

pub fn said(sentence: Option<&Sentence>) -> Option<String> {
    sentence.map(text)
}

pub struct Phone {
    pub rules: Computers,
    pub now: Millis,
    /// The questions that are under way, the oldest first.
    pub out: Vec<(QuestionId, ComputerKey, What)>,
    /// What lies in the storage.
    pub kept: BTreeMap<ComputerKey, Vec<u8>>,
    pub writes: usize,
    pub notes: Vec<String>,
}

impl Phone {
    /// The app is in front, and none of the pages is open.
    pub fn new(computers: Vec<Computer>) -> Self {
        Self::after(computers, BTreeMap::new())
    }

    /// The same after an earlier start that has left this.
    pub fn after(computers: Vec<Computer>, kept: BTreeMap<ComputerKey, Vec<u8>>) -> Self {
        let mut phone = Self {
            rules: Computers::default(),
            now: 1_000_000,
            out: Vec::new(),
            kept,
            writes: 0,
            notes: Vec::new(),
        };
        phone.hears(Event::InFront(true));
        phone.hears(Event::Computers(computers));
        phone
    }

    pub fn hears(&mut self, event: Event<'_>) {
        let orders = self.rules.handle(event, self.now);
        for order in orders {
            match order {
                Order::Ask { id, computer, what } => self.out.push((id, computer, what)),
                Order::Forget(id) => self.out.retain(|(one, ..)| *one != id),
                Order::Find(computer) => {
                    let value = self.kept.get(&computer).cloned();
                    self.hears(Event::Found(computer, value.as_deref()));
                }
                Order::Keep { computer, answer } => {
                    self.writes += 1;
                    self.kept.insert(computer, answer);
                }
                Order::Note(text) => self.notes.push(text),
            }
        }
    }

    pub fn opens(&mut self, at: At) {
        self.hears(Event::Opened);
        self.hears(Event::Comes(at));
    }

    /// The time goes on, and the rules are woken whenever they want it.
    pub fn waits(&mut self, span: Millis) {
        let until = self.now + span;
        while let Some(at) = self.rules.wake_at().filter(|at| *at <= until) {
            assert!(at > self.now, "it names a moment that has passed");
            self.now = at;
            self.hears(Event::Tick);
        }
        self.now = until;
    }

    /// Whom it asks for itself just now.
    pub fn asks(&self) -> Vec<&str> {
        let out = self.out.iter();
        out.filter(|(_, _, what)| *what == What::Itself)
            .map(|(_, computer, _)| computer.as_str())
            .collect()
    }

    /// Whom it asks what is new, and for which part.
    pub fn asks_what_is_new(&self) -> Vec<(&str, &str)> {
        let out = self
            .out
            .iter()
            .filter_map(|(_, computer, what)| match what {
                What::Notes(part) => Some((computer.as_str(), part.as_str())),
                What::Itself => None,
            });
        out.collect()
    }

    /// The oldest question to this computer ends.
    pub fn ends(&mut self, computer: &str, came: Came<'_>) {
        let at = (self.out.iter()).position(|(_, one, _)| one.as_str() == computer);
        let (id, ..) = self.out.remove(at.expect("it's asked"));
        self.hears(Event::Ended(id, came));
    }

    pub fn answers(&mut self, computer: &str, body: &[u8]) {
        self.ends(computer, Came::Answer(body));
    }

    pub fn page(&self) -> Page {
        self.rules.page()
    }

    /// What stands at the ends of the rows in the list, by the computer.
    pub fn list(&self) -> Vec<String> {
        let list = self.page().list.into_iter().map(|row| {
            let mark = if row.end.needs_attention { "! " } else { "" };
            format!("{}: {mark}{}", row.computer, text(&row.end.words))
        });
        list.collect()
    }
}
