//! What the computer does with the messages that an app sends: it takes each once, holds it back until the run takes it, and
//! can refuse it or give it up.

use std::collections::{BTreeSet, VecDeque};

use serde_json::{Map, Value, json};

use super::computer::Chat;

/// A message that the computer has taken and that isn't in the chat.
#[derive(Clone)]
pub struct Queued {
    pub id: String,
    pub text: String,
    pub parts: Vec<Value>,
    /// `queued`, `unsent` or `unknown`.
    pub state: &'static str,
    /// The how manieth it was to come.
    pub order: usize,
    /// What its entry says beside that, or instead of it.
    pub more: Map<String, Value>,
}

/// What became of a message that an app has sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Took {
    /// It's in the list of waiting ones, or in the chat.
    It,
    /// It was refused, and nothing of it is remembered.
    Refused,
    /// Somebody has taken it back before it came.
    TakenBack,
}

/// What one chat has got from apps.
#[derive(Clone, Default)]
pub struct Sends {
    pub waiting: Vec<Queued>,
    /// Every id that was ever taken. A repeat changes nothing.
    pub seen: BTreeSet<String>,
    /// A retry receipt is tied to both ids. A repeat can read it even after the original has gone.
    pub replacements: BTreeSet<(String, String)>,
    /// The next one is refused.
    pub refuses_next: bool,
    /// The runner refuses each one with this `detail`.
    pub runner_refuses: Option<Value>,
    /// What somebody has taken back. Nothing comes under these ids any more.
    pub taken_back: BTreeSet<String>,
    /// The answers to the next wishes for a message that waits. Without one, it's given back.
    pub to_wishes: VecDeque<ToAWish>,
    /// So many bytes of a message stand in its entry. The others have to be read by `text`.
    pub shows_at_most: Option<usize>,
    /// So many bytes such a reading gives at once.
    pub piece: Option<usize>,
}

impl Chat {
    pub(super) fn retry(&mut self, params: &Value) -> Option<Value> {
        let previous = params["previousClientMessageId"].as_str()?;
        let next = params["clientMessageId"].as_str()?;
        assert_eq!(
            params.as_object()?.len(),
            4,
            "only the chat and the two ids"
        );
        let pair = (previous.to_owned(), next.to_owned());
        if self.sends.replacements.contains(&pair) {
            return Some(json!({"ok":true, "clientMessageId":next, "duplicate":true}));
        }
        if self.says.get("sender")?["retryUnsent"] != true || self.sends.seen.contains(next) {
            return None;
        }
        let original = self
            .sends
            .waiting
            .iter()
            .find(|msg| msg.id == previous && msg.state == "unsent")?;
        let whole = json!({"clientMessageId":next, "text":original.text, "parts":original.parts});
        if self.takes(&whole) != Took::It {
            return None;
        }
        self.settles(previous);
        self.sends.replacements.insert(pair);
        Some(json!({"ok":true,"clientMessageId":next,"held":true,"duplicate":false}))
    }

    /// Words of a message that waits or was refused, from the byte `from` on. Without such a message there is no answer.
    pub(super) fn words_from(&self, params: &Value) -> Option<Value> {
        let its = (self.sends.waiting.iter()).find(|its| params["text"] == *its.id)?;
        let from = params["from"].as_u64().unwrap_or_default() as usize;
        let rest = its.text.get(from..)?;
        let piece = &rest[..rest.len().min(self.sends.piece.unwrap_or(usize::MAX))];
        Some(json!({"id": its.id, "from": from, "text": piece, "length": its.text.len()}))
    }

    /// An app sends a message. A repeat changes nothing.
    pub fn takes(&mut self, params: &Value) -> Took {
        let text = |name: &str| params[name].as_str().expect("a text").to_owned();
        let id = text("clientMessageId");
        if self.sends.taken_back.contains(&id) {
            return Took::TakenBack;
        }
        if self.sends.seen.contains(&id) {
            return Took::It;
        }
        if std::mem::take(&mut self.sends.refuses_next) {
            return Took::Refused;
        }
        self.sends.seen.insert(id.clone());
        self.sends.waiting.push(Queued {
            order: self.sends.seen.len(),
            id,
            text: text("text"),
            parts: params["parts"].as_array().cloned().unwrap_or_default(),
            state: "queued",
            more: Map::new(),
        });
        Took::It
    }

    /// The run takes the first message that waits. While the Fonso works, that's between two of its steps.
    pub fn takes_the_next(&mut self) -> Option<String> {
        let place = (self.sends.waiting.iter()).position(|its| its.state == "queued")?;
        self.store_step();
        let message = self.sends.waiting.remove(place);
        let id = self.person(&message.text);
        let stored = self.messages.last_mut().expect("it was just stored");
        stored["clientMessageId"] = message.id.into();
        Some(id)
    }

    /// The first message that waits has ended without reaching the Fonso.
    pub fn gives_up(&mut self) -> bool {
        let mut waiting = self.sends.waiting.iter_mut();
        let Some(message) = waiting.find(|its| its.state == "queued") else {
            return false;
        };
        message.state = "unsent";
        true
    }

    /// The first message that waits ends like this. The members of its entry are those of a recorded one.
    pub fn gives_up_because(&mut self, more: Value) -> bool {
        let mut waiting = self.sends.waiting.iter_mut();
        let Some(message) = waiting.find(|its| its.state == "queued") else {
            return false;
        };
        let Value::Object(more) = more else {
            panic!("the members of an entry");
        };
        (message.state, message.more) = ("unsent", more);
        true
    }

    /// The person has taken this one back, on whichever device.
    pub fn settles(&mut self, id: &str) {
        self.sends.waiting.retain(|its| its.id != id);
        self.sends.taken_back.insert(id.to_owned());
    }

    /// Nobody can say of the first message that waits whether it arrived.
    pub fn loses_sight(&mut self) -> bool {
        let mut waiting = self.sends.waiting.iter_mut();
        let Some(message) = waiting.find(|its| its.state == "queued") else {
            return false;
        };
        message.state = "unknown";
        true
    }
}

/// What the computer answers when somebody wants a message back that waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToAWish {
    /// It lets go of it, but its answer is that it doesn't know. The list says it.
    GoneUnsaid,
    /// It stays, for this reason.
    Stays(&'static str),
}

impl Chat {
    /// Takes back what waits, what was refused, or what nobody knows about. What has arrived stays.
    pub(super) fn take_back(&mut self, params: &Value) -> Value {
        let ids = params["ids"].as_array().expect("the messages").iter();
        let (mut gone, mut stays) = (Vec::new(), Map::new());
        for id in ids.map(|id| id.as_str().expect("an id")) {
            let has_arrived = self
                .messages
                .iter()
                .any(|message| message["clientMessageId"] == id);
            let mut waiting = self.sends.waiting.iter();
            let waits = waiting.any(|its| its.id == id && its.state == "queued");
            let next = if waits && self.gives_back {
                self.sends.to_wishes.pop_front()
            } else if waits {
                Some(ToAWish::Stays("unsupported"))
            } else {
                has_arrived.then_some(ToAWish::Stays("delivered"))
            };
            match next {
                Some(ToAWish::Stays(why)) => {
                    stays.insert(id.into(), why.into());
                    continue;
                }
                Some(ToAWish::GoneUnsaid) => {
                    stays.insert(id.into(), "unknown".into());
                }
                None => gone.push(id.to_owned()),
            }
            self.settles(id);
        }
        json!({"gone": gone, "stays": stays})
    }
}
