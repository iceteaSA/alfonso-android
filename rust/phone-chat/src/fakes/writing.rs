//! What the Fonso and the person write into a chat of the test computer.

use serde_json::{Value, json};

use super::computer::{Call, Chat, Live};

/// The moment of the first message: 14 November 2026, in the evening.
pub const BEGAN: i64 = 1_794_692_000_000;

impl Chat {
    fn name(&mut self) -> String {
        let name = format!("{}{}", self.names, self.next);
        self.next += 1;
        name
    }

    pub(super) fn store(&mut self, id: &str, role: &str, parts: Vec<Value>) {
        self.last_ordinal += 1;
        let ordinal = self.last_ordinal;
        self.messages.push(json!({
            "messageId": id,
            "ordinal": ordinal,
            "role": role,
            "createdAtMs": BEGAN + ordinal as i64 * 60_000,
            "parts": parts,
        }));
        if role == "assistant" {
            // The Fonso has no tool to speak with: its words are its replies.
            self.messages.last_mut().unwrap()["replyMethod"] = "text".into();
        }
    }

    /// The person writes. The Fonso begins to work.
    pub fn person(&mut self, text: &str) -> String {
        let id = self.name();
        self.store(&id, "user", vec![text_part(0, text)]);
        self.goes_on();
        id
    }

    /// The Fonso begins to work, unless it does. A notice can wake it, too, which the chat may not show.
    pub fn goes_on(&mut self) {
        if !self.busy {
            self.busy = true;
            self.run += 1;
        }
    }

    /// Another Fonso writes to this one.
    pub fn arrives(&mut self, from: &str, text: &str) {
        let id = self.name();
        self.store(&id, "user", vec![text_part(0, text)]);
        self.messages.last_mut().unwrap()["speaksFor"] = json!({"agentId": from});
    }

    /// The Fonso asks the person something. Gives the key of the call. The ask's id is this with `ask_` before it.
    pub fn asks(&mut self, question: &str) -> String {
        let id = self.name();
        let key = format!("ask-{id}");
        let part = json!({
            "type": "tool", "tool": "ask", "callId": key, "callKey": key, "partIndex": 0, "partKey": "0",
            "input": {"question": question}, "inputTruncatedFields": [], "argumentsTruncated": false,
            "arguments": json!({"question": question}).to_string(), "startedAtMs": BEGAN, "finishedAtMs": BEGAN + 5,
            "outputBytes": 2,
        });
        self.store(&id, "assistant", vec![part]);
        let ask = format!("ask_{key}");
        let record = json!({"action": "create", "askId": ask, "outcome": "success"});
        self.records.insert(key.clone(), record);
        let record = json!({
            "requestID": ask, "question": question, "answerKind": "single", "purpose": "general",
            "options": [{"label": "Staging"}, {"label": "Production"}],
        });
        self.questions.insert(ask, record);
        key
    }

    /// The same, but the question goes to the Fonso that this one reports to.
    pub fn asks_another(&mut self, question: &str, fonso: &str) -> String {
        let key = self.asks(question);
        let recipient = json!({"kind": "agent", "agentId": fonso, "name": "Ada"});
        self.questions.get_mut(&format!("ask_{key}")).unwrap()["recipient"] = recipient;
        self.records.get_mut(&key).unwrap()["recipientAgent"] = fonso.into();
        key
    }

    /// Whether the question of this call waits for the person, and not for another Fonso.
    pub fn waits_for_the_person(&self, key: &str) -> bool {
        let question = self.questions.get(&format!("ask_{key}"));
        question.is_some_and(|its| is_open(its) && its.get("recipient").is_none())
    }

    /// The question of this call ends. Its record has these members from now on. Does nothing when it has ended already or was deleted, and
    /// says so.
    pub fn question_ends(&mut self, key: &str, how: &Value) -> bool {
        let question = self.questions.get_mut(&format!("ask_{key}"));
        let Some(question) = question.filter(|its| is_open(its)) else {
            return false;
        };
        let members = how.as_object().expect("the members of a record").clone();
        question.as_object_mut().unwrap().extend(members);
        if self.records[key].get("recipientAgent").is_some() {
            let completion = json!({"outcome": "completed", "atMs": BEGAN + 9});
            self.completions.insert(key.into(), completion);
        }
        true
    }

    /// The Fonso that has the question of this call passes it on to the person.
    pub fn question_is_passed_on(&mut self, key: &str) {
        let question = self.questions.get_mut(&format!("ask_{key}"));
        if let Some(question) = question.filter(|its| is_open(its)) {
            question.as_object_mut().unwrap().remove("recipient");
        }
    }

    /// The Fonso writes some more words of a reply, or begins one.
    pub fn words(&mut self, chunk: &str) -> String {
        if self
            .live
            .as_ref()
            .is_some_and(|live| !live.calls.is_empty())
        {
            // After its calls the Fonso goes on in another message.
            self.store_step();
        }
        if self.live.is_none() {
            let id = self.name();
            let id = if self.renames {
                format!("live-{id}")
            } else {
                id
            };
            self.live = Some(Live {
                id,
                text: String::new(),
                calls: Vec::new(),
            });
        }
        let live = self.live.as_mut().unwrap();
        live.text.push_str(chunk);
        live.id.clone()
    }

    /// The Fonso calls a tool. It belongs to the reply that is being written.
    pub fn call(&mut self, path: &str) -> String {
        self.call_tool(path, false)
    }

    pub fn call_tool(&mut self, path: &str, is_command: bool) -> String {
        if self.live.is_none() {
            self.words("");
        }
        let number = self.next * 1_000 + self.live.as_ref().unwrap().calls.len() as u64;
        let call = Call {
            id: format!("call_{number}"),
            key: format!("{}:call_{number}", self.key.1),
            path: path.into(),
            is_command,
            ended: false,
        };
        let live = self.live.as_mut().unwrap();
        live.calls.push(call.clone());
        call.key
    }

    /// The step of the reply is over: what was streamed is stored under its name, and the next words are a new message.
    pub fn store_step(&mut self) -> Option<String> {
        let live = self.live.take()?;
        let id = live.id.strip_prefix("live-").unwrap_or(&live.id).to_owned();
        if id != live.id {
            self.aliases.push((live.id.clone(), id.clone()));
        }
        let mut parts = Vec::new();
        if !live.text.is_empty() {
            parts.push(text_part(0, &live.text));
        }
        // Each keeps the place that it had while the reply was written.
        for (call, at) in live.calls.iter().zip(1..) {
            parts.push(call_part(at, call));
        }
        self.store(&id, "assistant", parts);
        Some(id)
    }

    /// A call of the reply that is being written ends before the reply is stored.
    pub fn end_live_call(&mut self) -> bool {
        let Some(live) = &mut self.live else {
            return false;
        };
        let Some(call) = live.calls.iter_mut().find(|call| !call.ended) else {
            return false;
        };
        call.ended = true;
        let id = call.id.clone();
        self.exits(&id);
        true
    }

    /// A stored call that hasn't ended gets its result.
    pub fn end_call(&mut self) -> bool {
        let parts = self.messages.iter_mut().rev().take(20);
        let mut parts = parts.flat_map(|message| message["parts"].as_array_mut().unwrap());
        let is_open =
            |part: &&mut Value| part["type"] == "tool" && part.get("finishedAtMs").is_none();
        let Some(part) = parts.find(is_open) else {
            return false;
        };
        part["finishedAtMs"] = json!(BEGAN + 2_000);
        part["outputBytes"] = json!(12);
        let call = part["callId"].as_str().unwrap().to_owned();
        self.exits(&call);
        true
    }

    /// A finished message with these parts.
    pub fn message(&mut self, role: &str, parts: Value) -> String {
        let id = self.name();
        let parts = parts.as_array().expect("a list of parts").clone();
        self.store(&id, role, parts);
        id
    }

    /// The turn is over.
    pub fn rest(&mut self) {
        self.store_step();
        while self.end_call() {}
        self.busy = false;
    }

    /// Somebody stops a reply, and it ends there. One that has ended already isn't touched, and neither is the next one.
    pub fn stops(&mut self, params: &Value) -> Value {
        let runs = self.busy && params["runId"] == format!("r{}", self.run);
        if runs {
            self.rest();
        }
        json!({"runId": params["runId"], "state": if runs { "stopped" } else { "not_active" }})
    }

    /// The host writes the last messages anew: the words of one change, and what came after it goes. The same one counts on.
    pub fn rewrite(&mut self, back: usize, text: &str) {
        let at = self.messages.len().saturating_sub(back + 1);
        self.messages.truncate(at + 1);
        if let Some(message) = self.messages.last_mut() {
            message["parts"] = json!([text_part(0, text)]);
        }
    }

    /// The last messages are undone. The runner begins a new history with that: the names stay, and the numbers and the places
    /// begin anew.
    pub fn undo(&mut self, back: usize) {
        self.live = None;
        self.busy = false;
        self.messages
            .truncate(self.messages.len().saturating_sub(back));
        for (message, ordinal) in self.messages.iter_mut().zip(1_u64..) {
            message["ordinal"] = ordinal.into();
        }
        self.last_ordinal = self.messages.len() as u64;
        self.incarnation += 1;
    }

    /// Many finished messages at once, by turns of the person and the Fonso.
    pub fn fill(&mut self, count: usize, mut word: impl FnMut() -> String) {
        for nth in 0..count {
            if nth % 2 == 0 {
                let id = self.name();
                let text = word();
                self.store(&id, "user", vec![text_part(0, &text)]);
            } else {
                let id = self.name();
                let text = word();
                self.store(&id, "assistant", vec![text_part(0, &text)]);
            }
        }
    }
}

/// Whether a question has no end yet.
fn is_open(question: &Value) -> bool {
    let ends = ["answeredAt", "canceledAt", "autoProceededAt"];
    ends.iter().all(|end| question.get(end).is_none())
}

pub(super) fn text_part(at: usize, text: &str) -> Value {
    json!({"type": "text", "text": text, "partIndex": at, "partKey": at.to_string()})
}

/// The tool of a call and what it was asked.
fn asked(call: &Call) -> (&'static str, Value) {
    if call.is_command {
        ("bash", json!({"command": call.path}))
    } else {
        ("read", json!({"path": call.path}))
    }
}

pub(super) fn call_part(at: usize, call: &Call) -> Value {
    let (tool, input) = asked(call);
    let mut part = json!({
        "type": "tool", "tool": tool, "callId": call.id, "callKey": call.key, "partIndex": at,
        "partKey": at.to_string(), "input": input, "inputTruncatedFields": [],
        "arguments": input.to_string(), "argumentsTruncated": false,
        "startedAtMs": BEGAN + 1_000,
    });
    if call.ended {
        part["finishedAtMs"] = json!(BEGAN + 2_000);
        part["outputBytes"] = json!(12);
    }
    part
}
