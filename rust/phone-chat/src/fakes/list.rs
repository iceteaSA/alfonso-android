//! A chat told as the one list of entries, as Chat Views serves it.
//!
//! What the Fonso and the person have written is the truth, and [`Chat::entries`] says how it looks as entries. [`Log`] compares
//! that with what it told before: so it knows which entries are new, which only grew and which are gone, and counts them.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use super::computer::Chat;
use super::writing::BEGAN;

/// An answer has no more than this, but always one entry.
const MOST_BYTES: usize = 256 * 1024;

/// Whoever has missed more changes than this gets the newest entries instead.
const MOST_CHANGES: usize = 60;

/// An entry without its version.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub place: String,
    pub kind: &'static str,
    /// Empty for one of which nothing more is expected.
    pub state: &'static str,
    pub simple: bool,
    /// The message, with its number once it's stored, and the part's key.
    pub message: Option<(String, Option<u64>)>,
    pub part: Option<String>,
    pub turn: Option<String>,
    pub at: Option<i64>,
    pub content: Map<String, Value>,
}

impl Entry {
    fn new(id: impl Into<String>, kind: &'static str, place: String) -> Self {
        Self {
            id: id.into(),
            place,
            kind,
            state: "",
            simple: false,
            message: None,
            part: None,
            turn: None,
            at: None,
            content: Map::new(),
        }
    }

    pub fn text(&self) -> &str {
        self.content
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or_default()
    }

    fn wire(&self, rev: u64) -> Value {
        let mut entry = json!({
            "id": self.id, "rev": rev, "kind": self.kind, "place": self.place, "content": self.content,
        });
        if !self.state.is_empty() {
            entry["state"] = self.state.into();
        }
        if self.simple {
            entry["simple"] = true.into();
        }
        if let Some((message, ordinal)) = &self.message {
            entry["message"] = message.as_str().into();
            if let Some(ordinal) = ordinal {
                entry["ordinal"] = (*ordinal).into();
            }
        }
        let more = [("part", &self.part), ("turn", &self.turn)];
        for (name, value) in more {
            if let Some(value) = value {
                entry[name] = value.as_str().into();
            }
        }
        if let Some(at) = self.at {
            entry["atMs"] = at.into();
        }
        entry
    }

    /// The words that `new` has more than this one, if nothing else differs.
    fn more_words<'a>(&self, new: &'a Self) -> Option<&'a str> {
        let more = new.text().strip_prefix(self.text())?;
        let mut grown = self.clone();
        grown.content.insert("text".into(), new.text().into());
        (!more.is_empty() && !self.text().is_empty() && grown == *new).then_some(more)
    }
}

/// What a computer has told of a chat, and to whom.
#[derive(Clone, Default)]
pub struct Log {
    /// Who counts. Another name when the numbers begin anew.
    pub name: String,
    pub n: u64,
    entries: BTreeMap<String, (u64, Entry)>,
    /// What is gone, with the number at which it went.
    gone: BTreeMap<String, u64>,
    /// Since which number it knows what has changed. A service that starts anew has forgotten the rest.
    remembers: u64,
    /// Those that were ever in the Simple view.
    simple: BTreeSet<String>,
    /// The open watches: whether they see only the Simple view, and up to which number they were told.
    watches: BTreeMap<u64, (bool, u64)>,
}

#[derive(Default)]
struct News {
    changed: BTreeSet<String>,
    /// The version that words were added to, and the words.
    grown: BTreeMap<String, (u64, String)>,
}

impl Log {
    fn answer(&self, simple: bool) -> Value {
        let view = if simple { "simple" } else { "full" };
        json!({"log": self.name, "asOf": self.n, "atMs": BEGAN, "view": view})
    }

    /// Takes how the chat is now, and says what has changed.
    fn take(&mut self, entries: Vec<Entry>) -> News {
        let mut news = News::default();
        let mut old = std::mem::take(&mut self.entries);
        for entry in entries {
            let id = entry.id.clone();
            if entry.simple {
                self.simple.insert(id.clone());
            }
            let rev = match old.remove(&id) {
                Some((rev, before)) if before == entry => rev,
                before => {
                    self.n += 1;
                    let more = before
                        .as_ref()
                        .and_then(|(rev, before)| Some((*rev, before.more_words(&entry)?)));
                    match more {
                        Some((rev, words)) => {
                            news.grown.insert(id.clone(), (rev, words.to_owned()));
                        }
                        None => {
                            news.changed.insert(id.clone());
                        }
                    }
                    self.gone.remove(&id);
                    self.n
                }
            };
            self.entries.insert(id, (rev, entry));
        }
        for id in old.into_keys() {
            self.n += 1;
            self.gone.insert(id.clone(), self.n);
            news.changed.insert(id);
        }
        news
    }

    /// How an entry looks to somebody who asks for it by its name.
    fn named(&self, id: &str) -> Option<Value> {
        if let Some((rev, entry)) = self.entries.get(id) {
            return Some(entry.wire(*rev));
        }
        let rev = self.gone.get(id)?;
        Some(json!({"id": id, "rev": rev, "kind": "other", "state": "withdrawn"}))
    }

    /// The notices about these news.
    fn notices(&mut self, news: &News) -> Vec<(u64, Value)> {
        let mut notices = Vec::new();
        let mut watches = std::mem::take(&mut self.watches);
        for (number, (simple, told)) in &mut watches {
            if *told == self.n {
                continue;
            }
            let is_seen = |id: &&String| !*simple || self.simple.contains(*id);
            let mut notice = self.answer(*simple);
            notice["after"] = (*told).into();
            let changed = news.changed.iter().filter(is_seen);
            notice["entries"] = changed.filter_map(|id| self.named(id)).collect();
            let grown = news.grown.iter().filter(|(id, _)| is_seen(id));
            let grown = grown.map(|(id, (onto, text))| {
                json!({"id": id, "rev": self.entries[id].0, "onto": onto, "text": text})
            });
            notice["growth"] = grown.collect();
            *told = self.n;
            notices.push((*number, notice));
        }
        self.watches = watches;
        notices
    }

    /// The entries of a view in their order, without the chat's own state.
    fn sorted(&self, simple: bool) -> Vec<(u64, &Entry)> {
        self.sorted_with(simple, |_| false)
    }

    /// The same, with those entries that somebody has asked for by name, also where the Simple view doesn't show them.
    fn sorted_with(&self, simple: bool, is_named: impl Fn(&Entry) -> bool) -> Vec<(u64, &Entry)> {
        let seen = self.entries.values();
        let seen = seen.filter(|(_, entry)| {
            entry.kind != "chat" && (!simple || entry.simple || is_named(entry))
        });
        let mut all: Vec<(u64, &Entry)> = seen.map(|(rev, entry)| (*rev, entry)).collect();
        all.sort_by(|a, b| (&a.1.place, &a.1.id).cmp(&(&b.1.place, &b.1.id)));
        all
    }

    /// These of all entries, with the stretch that they are.
    fn page(&self, simple: bool, first: usize, last: usize, all: &[(u64, &Entry)]) -> Value {
        let mut answer = self.answer(simple);
        let mut stretch = json!({});
        if first > 0 {
            stretch["from"] = all[first].1.place.as_str().into();
        }
        if let Some((_, next)) = all.get(last) {
            stretch["before"] = next.place.as_str().into();
        }
        answer["stretches"] = json!([stretch]);
        let entries = all[first..last].iter().map(|(rev, entry)| entry.wire(*rev));
        let mut entries: Vec<Value> = entries.collect();
        if last == all.len() {
            entries.extend(self.named("chat"));
        }
        answer["entries"] = entries.into();
        answer
    }

    /// So many from the end of these fit into an answer.
    fn fits<'a>(entries: impl Iterator<Item = &'a (u64, &'a Entry)>, count: usize) -> usize {
        let mut bytes = 0;
        let fits = entries.take(count).take_while(|(rev, entry)| {
            let is_first = bytes == 0;
            bytes += entry.wire(*rev).to_string().len();
            is_first || bytes <= MOST_BYTES
        });
        fits.count()
    }

    fn newest(&self, simple: bool, count: usize) -> Value {
        let all = self.sorted(simple);
        let fits = Self::fits(all.iter().rev(), count);
        self.page(simple, all.len() - fits, all.len(), &all)
    }

    /// Opens a watch, and gives its first answer.
    pub(super) fn opens(&mut self, number: u64, params: &Value) -> Value {
        let simple = params["view"] == "simple";
        self.watches.insert(number, (simple, self.n));
        let after = params["after"]
            .as_u64()
            .filter(|_| params["log"] == *self.name);
        if let Some(after) = after.filter(|after| (self.remembers..=self.n).contains(after)) {
            let new = (self.entries.iter().map(|(id, (rev, _))| (id, rev)))
                .chain(&self.gone)
                .filter(|(id, rev)| **rev > after || *id == "chat")
                .filter(|(id, _)| !simple || self.simple.contains(*id));
            let new: Vec<Value> = new.filter_map(|(id, _)| self.named(id)).collect();
            if new.len() <= MOST_CHANGES {
                let mut answer = self.answer(simple);
                answer["after"] = after.into();
                answer["entries"] = new.into();
                return answer;
            }
        }
        self.newest(simple, count(params))
    }

    /// The one answer that comes before a refusal, for whoever has a copy of the chat: only the messages that wait or weren't delivered.
    pub(super) fn what_became_of_messages(&self, params: &Value) -> Option<Value> {
        let after = params["after"].as_u64()?;
        if params["log"] != *self.name || after > self.n {
            return None;
        }
        let mut answer = self.answer(params["view"] == "simple");
        let waits = self.entries.values();
        let waits = waits.filter(|(rev, entry)| {
            *rev > after && matches!(entry.state, "waiting" | "refused" | "unknown")
        });
        answer["after"] = after.into();
        answer["entries"] = waits.map(|(rev, entry)| entry.wire(*rev)).collect();
        Some(answer)
    }

    pub(super) fn closes(&mut self, number: u64) {
        self.watches.remove(&number);
    }

    pub(super) fn closes_all(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.watches).into_keys().collect()
    }

    /// The signs that the watches still stand.
    pub(super) fn signs(&self) -> Vec<(u64, Value)> {
        let signs = self.watches.iter().map(|(number, (simple, told))| {
            let mut sign = self.answer(*simple);
            sign["asOf"] = (*told).into();
            sign["after"] = (*told).into();
            (*number, sign)
        });
        signs.collect()
    }

    pub(super) fn reads(&self, params: &Value) -> Value {
        let simple = params["view"] == "simple";
        if let Some(ids) = params["ids"].as_array() {
            let mut answer = self.answer(simple);
            let ids = ids.iter().filter_map(Value::as_str);
            let (known, never): (Vec<_>, Vec<_>) =
                ids.partition(|id| self.entries.contains_key(*id) || self.gone.contains_key(*id));
            answer["entries"] = known.iter().filter_map(|id| self.named(id)).collect();
            answer["neverSeen"] = never.into();
            return answer;
        }
        let all = self.sorted(simple);
        let count = count(params);
        if let Some(before) = params["before"].as_str() {
            let last = all.partition_point(|(_, entry)| entry.place.as_str() < before);
            let fits = Self::fits(all[..last].iter().rev(), count);
            let mut answer = self.page(simple, last - fits, last, &all);
            answer["stretches"][0]["before"] = before.into();
            return answer;
        }
        if let Some(from) = params["after"].as_str() {
            let first = all.partition_point(|(_, entry)| entry.place.as_str() < from);
            let fits = Self::fits(all[first..].iter(), count);
            let mut answer = if fits == 0 {
                // Nothing stands there any more, up to the end of the chat.
                self.page(simple, all.len(), all.len(), &[])
            } else {
                self.page(simple, first, first + fits, &all)
            };
            answer["stretches"][0]["from"] = from.into();
            return answer;
        }
        let (around, call) = (params["around"].as_str(), params["aroundCall"].as_str());
        if let Some(around) = around.or(call) {
            let is_named = |entry: &Entry| match call {
                Some(key) => entry.content.get("callKey").is_some_and(|its| its == key),
                None => entry.id == around,
            };
            let is_it = |entry: &Entry| {
                let message = entry.message.as_ref();
                is_named(entry) || call.is_none() && message.is_some_and(|(name, _)| name == around)
            };
            let all = self.sorted_with(simple, is_named);
            let Some(at) = all.iter().position(|(_, entry)| is_it(entry)) else {
                let mut answer = self.answer(simple);
                answer["neverSeen"] = json!([around]);
                return answer;
            };
            let half = count.div_ceil(2);
            let last = (at + half).min(all.len());
            return self.page(simple, at.saturating_sub(half), last, &all);
        }
        self.newest(simple, count)
    }

    /// The service starts anew. It counts on far above, and tells a watch nothing of what was withdrawn before. Who asks for such an
    /// entry by its name still hears of it.
    pub(super) fn starts_anew(&mut self) {
        self.n += 1_000;
        for (rev, _) in self.entries.values_mut() {
            self.n += 1;
            *rev = self.n;
        }
        self.remembers = self.n;
    }
}

fn count(params: &Value) -> usize {
    let count = params["count"].as_u64().unwrap_or(30);
    count.clamp(1, 200) as usize
}

impl Chat {
    /// Nothing of this message is left, as after ninety days.
    pub fn forgets(&mut self, id: &str) {
        self.settles(id);
        self.sends.seen.remove(id);
        self.sends.taken_back.remove(id);
        self.log.entries.remove(id);
        self.log.gone.remove(id);
    }

    /// How the chat looks as entries now.
    pub fn entries(&self) -> Vec<Entry> {
        let mut entries = Vec::new();
        let mut turn = 0;
        for message in &self.messages {
            let text = |name: &str| message[name].as_str().unwrap_or_default().to_owned();
            // A test can leave it out, as the service does for a message that isn't stored yet.
            let stored = message["ordinal"].as_u64();
            let (id, ordinal) = (text("messageId"), stored.unwrap_or(self.last_ordinal + 1));
            let parts = message["parts"].as_array().unwrap();
            let at = message["createdAtMs"].as_i64();
            let first = entries.len();
            if message["role"] == "user" {
                turn += 1;
                entries.push(given(message, &id, ordinal));
            } else {
                // The name that it was first told by.
                let streamed = self.aliases.iter().find(|(_, stored)| *stored == id);
                let name = streamed.map_or(id.as_str(), |(streamed, _)| streamed);
                let step = json!({"replyMethod": text("replyMethod")});
                let step = if step["replyMethod"] == "" {
                    json!({})
                } else {
                    step
                };
                let parts = parts.iter();
                entries.extend(parts.map(|part| self.block(name, ordinal, part, &step)));
            }
            for entry in &mut entries[first..] {
                entry.message = Some((id.clone(), stored));
                entry.turn = Some(format!("run_{turn}"));
                entry.at = at;
            }
        }
        if let Some(live) = &self.live {
            let first = entries.len();
            let ordinal = self.last_ordinal + 1;
            let step = json!({"replyMethod": "text"});
            if !live.text.is_empty() {
                let part = super::writing::text_part(0, &live.text);
                let mut entry = self.block(&live.id, ordinal, &part, &step);
                // A call ends the passage before it.
                if live.calls.is_empty() {
                    entry.state = "writing";
                }
                entries.push(entry);
            }
            // The words may still come: they have the first place.
            for (call, at) in live.calls.iter().zip(1..) {
                let part = super::writing::call_part(at, call);
                entries.push(self.block(&live.id, ordinal, &part, &step));
            }
            for entry in &mut entries[first..] {
                entry.turn = Some(format!("run_{turn}"));
                entry.message = Some((live.id.clone(), None));
                entry.at = Some(BEGAN + ordinal as i64 * 60_000);
            }
        }
        for (its, nth) in self.sends.waiting.iter().zip(1..) {
            let mut entry = Entry::new(&its.id, "person", format!("~{:06}{nth:04}", its.order));
            entry.simple = true;
            entry.at = Some(BEGAN);
            entry.state = match its.state {
                "queued" => "waiting",
                "unsent" => "refused",
                other => other,
            };
            let shown = self
                .sends
                .shows_at_most
                .filter(|most| *most < its.text.len());
            let text = &its.text[..shown.unwrap_or(its.text.len())];
            let mut content = json!({"text": text, "parts": its.parts, "acceptedAtMs": BEGAN});
            if shown.is_some() {
                content["length"] = its.text.len().into();
            }
            if its.state == "unsent" {
                content["state"] = "unsent".into();
                content["reason"] = "runner_unavailable".into();
                content["endedAtMs"] = (BEGAN + 1_000).into();
            }
            entry.content = object(content);
            entry.content.extend(its.more.clone());
            entries.push(entry);
        }
        entries.push(self.state(&entries));
        entries
    }

    /// One part of a reply.
    fn block(&self, name: &str, ordinal: u64, part: &Value, step: &Value) -> Entry {
        let nth = part["partIndex"].as_u64().unwrap_or_default();
        let place = format!("{ordinal:010}.{nth:05}");
        let call = part["callId"].as_str();
        let id = call.map_or_else(
            || format!("{name}#k{nth}"),
            |call| format!("{name}#c{call}"),
        );
        let (kind, simple) = match part["type"].as_str().unwrap() {
            "text" => ("passage", true),
            "reasoning" => ("thinking", false),
            "message" => ("say", true),
            "tool" => ("call", part["tool"] == "ask"),
            "file" => ("file", true),
            other => panic!("no such part: {other}"),
        };
        let mut entry = Entry::new(id, kind, place);
        entry.simple = simple;
        entry.part = part["partKey"].as_str().map(str::to_owned);
        entry.content = object(part.clone());
        for gone in ["type", "partKey", "partIndex"] {
            entry.content.remove(gone);
        }
        entry.content.insert("step".into(), step.clone());
        match kind {
            // The Fonso has no tool to speak with: its words are its replies.
            "passage" => _ = entry.content.insert("final".into(), true.into()),
            "call" => {
                if part.get("finishedAtMs").is_none() {
                    entry.state = "running";
                } else if part["isError"] == true {
                    entry.state = "failed";
                }
                if simple {
                    entry.content.insert("ask".into(), true.into());
                }
                let key = part["callKey"].as_str().unwrap_or_default();
                if self.has_cards {
                    self.names_its_card(&mut entry.content);
                }
                if let Some(completion) = self.completions.get(key) {
                    entry
                        .content
                        .insert("completion".into(), completion.clone());
                }
                if let Some(record) = self.records.get(key) {
                    entry.content.insert("record".into(), record.clone());
                }
            }
            _ => {}
        }
        entry
    }

    /// The chat's own state.
    fn state(&self, entries: &[Entry]) -> Entry {
        let mut chat = Entry::new("chat", "chat", "~~".into());
        chat.simple = true;
        let state = if self.busy { "active" } else { "completed" };
        let activity = if self.busy { "busy" } else { "idle" };
        let mut content = json!({
            "acceptsAttachments": true,
            "acceptedModalities": ["image"],
            "activity": {"atMs": 730, "state": activity},
            "sender": {"interrupt": true, "modes": ["steer", "idle_start"]},
        });
        if self.gives_back {
            content["sender"]["takeBack"] = true.into();
        }
        if self.run > 0 || !self.messages.is_empty() {
            content["lastRun"] = json!({"runId": format!("r{}", self.run), "state": state});
        }
        let runs = entries.iter().rev().find(|entry| entry.state == "running");
        if let Some(runs) = runs.filter(|_| self.busy) {
            content["running"] = runs.content.clone().into();
            content["running"]["id"] = runs.id.as_str().into();
        }
        for (name, value) in &self.says {
            content[name] = value.clone();
        }
        chat.content = object(content);
        chat
    }

    /// The first answer to a watch, for a test that is the computer itself.
    pub fn opening(&mut self, number: u64, params: &Value) -> Value {
        self.tells();
        self.log.opens(number, params)
    }

    /// Takes what has changed in the chat, and gives the notices for its watches.
    pub fn tells(&mut self) -> Vec<(u64, Value)> {
        let name = format!("{}-{}", self.key.1, self.incarnation);
        if self.log.name != name {
            // Somebody else counts. Whoever watches hears it by opening the watch again, which ends here.
            let watches = std::mem::take(&mut self.log.watches);
            self.log = Log {
                name,
                watches,
                ..Log::default()
            };
        }
        let entries = self.entries();
        let news = self.log.take(entries);
        // The names of all messages that ever came are kept for ninety days, whoever counts. One without an entry was taken back.
        for id in &self.sends.seen {
            if !self.log.entries.contains_key(id) && !self.log.gone.contains_key(id) {
                self.log.gone.insert(id.clone(), self.log.n);
            }
        }
        self.log.notices(&news)
    }
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(object) => object,
        _ => unreachable!("it's an object"),
    }
}

/// What the person or somebody else has written to the Fonso.
fn given(message: &Value, id: &str, ordinal: u64) -> Entry {
    let parts = message["parts"].as_array().unwrap();
    let texts = parts.iter().filter_map(|part| part["text"].as_str());
    let text = texts.collect::<Vec<_>>().join("\n");
    let is_others = message.get("speaksFor").is_some() || message.get("sentBy").is_some();
    let kind = if is_others { "arrival" } else { "person" };
    let sent = message["clientMessageId"].as_str().unwrap_or(id);
    let mut entry = Entry::new(sent, kind, format!("{ordinal:010}.00000"));
    entry.simple = !is_others;
    let mut content = json!({"text": text, "parts": parts});
    for mark in ["speaksFor", "sentBy", "noticeRecord"] {
        if let Some(mark_of) = message.get(mark) {
            content[mark] = mark_of.clone();
        }
    }
    entry.content = object(content);
    entry
}
