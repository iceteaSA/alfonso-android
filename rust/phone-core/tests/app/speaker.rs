//! Somebody who types, speaks, takes back and sends in the fields of two chats, with Android's recorder, and the services that turn
//! speech into text.
//!
//! Each word is said or typed once in the whole run, so it's easy to see where it is.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::PathBuf;

use phone_core::phone_voice::{RecordingId, Strip};
use phone_core::{
    Call, CommandId, End, Error, Field, Kind, Millis, OnMessage, OnVoice, RecorderOrder, Refused,
    Said as Answer, ToFonso, WritingField,
};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::support::{DAY, SECOND};
use crate::truth::At;
use crate::world::World;

/// The recorder writes so many bytes in a millisecond, behind a header of 44.
const BYTES: i64 = 32;
const HEADER: usize = 44;
/// The core tries a write again after a second or two, and then it's there.
const NEXT_TRY: Millis = 5 * SECOND;

/// What a computer has of the person's speech.
#[derive(Default)]
pub struct Studio {
    uploads: BTreeMap<String, Upload>,
    /// Under the id that the phone has given them.
    pub jobs: BTreeMap<String, Job>,
    /// It has no engine of its own, and speech may not leave it.
    pub is_strict: bool,
    pub has_local_model: bool,
    pub prefers_local: bool,
    pub word_lists: u32,
    pub terms: Option<Value>,
    pub choices: u32,
    /// Every job fails.
    pub fails: bool,
    /// So long a job takes.
    pub takes: Millis,
    last: u32,
}

struct Upload {
    sha256: String,
    size: usize,
    bytes: Vec<u8>,
    is_committed: bool,
}

pub struct Job {
    id: String,
    pub sha256: String,
    words: String,
    ready: Millis,
    pub end: Ends,
    pub bias: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    Text,
    Failed,
    Cancelled,
}

fn refused(code: &str, detail: &Value) -> Answer {
    Answer::Refused {
        code: code.into(),
        detail: Some(detail.to_string().into_bytes()),
        message: None,
    }
}

impl Studio {
    /// The answer of `colliculus` or `striatum` to a call.
    pub fn serves(&mut self, call: &Call, bytes: &[u8], now: Millis) -> Answer {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        if call.operation == "media.prepare" {
            assert_eq!(params, json!({ "kind": "transcribe" }));
            return body(&json!({}));
        }
        let text = |name: &str| params[name].as_str().unwrap_or_default().to_owned();
        self.last += 1;
        let number = self.last;
        let answer = match call.operation {
            "context.for_agent" => {
                self.word_lists += 1;
                let media = if self.is_strict {
                    "local_only"
                } else {
                    "remote_allowed"
                };
                let mut answer = json!({
                    "version": format!("{}", self.is_strict),
                    "terms": [{ "text": "Mila", "weight": 1 }],
                    "privacy": { "transcribe": { "media": media, "bias_remote": true } },
                });
                if let Some(terms) = &self.terms {
                    answer["terms"] = terms.clone();
                }
                if self.prefers_local {
                    answer["privacy"]["transcribe"]["order"] = json!("local_first");
                }
                answer
            }
            "route.select" => {
                self.choices += 1;
                if params["privacy"] == "local_only" && !self.has_local_model {
                    return refused("no_route", &json!({ "reason": "no_available_model" }));
                }
                json!({ "decision_id": format!("d{number}"), "engine": { "model": "m", "local": self.has_local_model } })
            }
            "media.upload_begin" => {
                let id = format!("u{number}");
                let upload = Upload {
                    sha256: text("sha256"),
                    size: params["bytes"].as_u64().expect("a size") as usize,
                    bytes: Vec::new(),
                    is_committed: false,
                };
                self.uploads.insert(id.clone(), upload);
                json!({ "upload_id": id })
            }
            "media.upload_append" | "media.upload_status" | "media.upload_commit" => {
                let Some(its) = self.uploads.get_mut(&text("upload_id")) else {
                    return refused("upload_gone", &json!({ "class": "permanent" }));
                };
                match call.operation {
                    "media.upload_append" => {
                        let from = params["offset"].as_u64().expect("a place") as usize;
                        assert!(!bytes.is_empty(), "a piece has bytes");
                        if from > its.bytes.len() || its.is_committed {
                            return refused("wrong_place", &json!({ "class": "permanent" }));
                        }
                        its.bytes.truncate(from);
                        its.bytes.extend(bytes);
                        json!({ "received": its.bytes.len() })
                    }
                    "media.upload_status" => {
                        let state = if its.is_committed {
                            "committed"
                        } else {
                            "open"
                        };
                        json!({ "received": its.bytes.len(), "state": state })
                    }
                    _ => {
                        assert_eq!(its.bytes.len(), its.size, "nobody commits a part");
                        assert_eq!(sum(&its.bytes), its.sha256, "the bytes are the right ones");
                        let sound = its.size - HEADER;
                        let header = &its.bytes[..HEADER];
                        assert_eq!(&header[..4], b"RIFF");
                        assert_eq!(header[40..], (sound as u32).to_le_bytes());
                        its.is_committed = true;
                        json!({ "state": "committed", "mime": "audio/wav", "bytes": its.size, "sha256": its.sha256 })
                    }
                }
            }
            "media.submit" => return self.takes_a_job(&params, now),
            _ => {
                let named = text("job_id");
                let its = self.jobs.values_mut().find(|its| its.id == named);
                let its = its.expect("a job that this computer has given");
                let is_done = its.ready <= now;
                match call.operation {
                    "media.cancel" => {
                        if !is_done {
                            its.end = Ends::Cancelled;
                        }
                        json!({})
                    }
                    "media.status" => match its.end {
                        Ends::Cancelled => json!({ "status": "cancelled" }),
                        _ if !is_done => json!({ "status": "running" }),
                        Ends::Text => json!({ "status": "done" }),
                        Ends::Failed => json!({
                            "status": "failed",
                            "failure": { "code": "engine_failed", "class": "permanent" },
                        }),
                    },
                    "media.result" => json!({ "text": its.words }),
                    other => panic!("nobody knows {other}"),
                }
            }
        };
        body(&answer)
    }

    fn takes_a_job(&mut self, params: &Value, now: Millis) -> Answer {
        let client = params["client_job_id"].as_str().expect("an id").to_owned();
        if let Some(known) = self.jobs.get(&client) {
            return body(&json!({ "job_id": known.id }));
        }
        let audio = &params["input"]["audio"];
        let upload = audio["object_id"].as_str().expect("an upload");
        let upload = &self.uploads[upload];
        assert!(upload.is_committed);
        let sha256 = upload.sha256.clone();
        let others = self.jobs.values().filter(|its| its.sha256 == sha256);
        for other in others {
            // It costs money each time, and the words of this one could have been had.
            assert_ne!(other.end, Ends::Text, "a recording is paid for twice");
        }
        let said = &upload.bytes[HEADER..];
        let end = said.iter().position(|byte| *byte == 0);
        let words = String::from_utf8_lossy(&said[..end.unwrap_or(said.len())]);
        let id = format!("j{}", self.last);
        let job = Job {
            id: id.clone(),
            sha256,
            words: words.into_owned(),
            ready: now + self.takes,
            end: if self.fails { Ends::Failed } else { Ends::Text },
            bias: params["input"]["bias"].clone(),
        };
        self.jobs.insert(client, job);
        body(&json!({ "job_id": id }))
    }
}

fn body(answer: &Value) -> Answer {
    Answer::Body(json!({ "result": answer }).to_string().into_bytes())
}

fn sum(bytes: &[u8]) -> String {
    let sum = Sha256::digest(bytes);
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A field as the screen has it.
#[derive(Default)]
struct Screen {
    text: String,
    edition: u32,
    cursor: Option<u32>,
    /// The words are being read anew.
    reads: Option<CommandId>,
    /// The words that the screen has saved last, until the core says that it has them.
    saves: Option<CommandId>,
    is_unsaved: bool,
    sends: Option<CommandId>,
    edits: Option<CommandId>,
}

/// A recording as the person remembers it.
struct Recording {
    word: String,
    /// When the microphone went on, and until then when the person held the button.
    began: Millis,
    /// The microphone was on. Without that nothing was said.
    was_on: bool,
    /// The recorder runs, and writes into this file.
    file: Option<PathBuf>,
    /// The person has thrown it away, or it was too short.
    is_thrown_away: bool,
    begins: Option<CommandId>,
}

#[derive(Default)]
pub struct Speaker {
    pub studios: BTreeMap<At, Studio>,
    screens: BTreeMap<String, Screen>,
    /// Whose chat the person looks at.
    open: Option<String>,
    recordings: BTreeMap<RecordingId, Recording>,
    typed: BTreeSet<String>,
    /// The words that the person has deleted from a field.
    deleted: BTreeSet<String>,
    /// What each call has said to a chat. A message that goes twice is the same each time.
    pub arrived: BTreeSet<String>,
    last: u32,
    /// The recorder doesn't hear that it has to stop, and never says that it's off.
    pub recorder_is_deaf: bool,
    /// The storage has refused everything since this moment.
    full_since: Option<Millis>,
    /// It takes everything again, but what it had refused hasn't been tried once more before the end of this time.
    was_full: Option<(Range<Millis>, Millis)>,
    /// What has happened, for a run that fails.
    pub story: Vec<String>,
    /// How often each thing has happened.
    pub seen: BTreeMap<&'static str, u32>,
}

/// The words of this test in a text.
pub fn words(text: &str) -> Vec<String> {
    let is_ours = |word: &&str| {
        let number = word
            .strip_prefix("typed")
            .or_else(|| word.strip_prefix("spoken"));
        number.is_some_and(|number| {
            !number.is_empty() && number.bytes().all(|it| it.is_ascii_digit())
        })
    };
    let parts = text.split(|letter: char| !letter.is_ascii_alphanumeric());
    parts.filter(is_ours).map(str::to_owned).collect()
}

fn field_of(fonso: &str) -> Field {
    Field::Fonso(fonso.into())
}

impl World {
    pub fn saw_speech(&mut self, what: &'static str) {
        *self.speaker.seen.entry(what).or_default() += 1;
    }

    /// Remembers what has happened, for a run that fails.
    pub fn tells(&mut self, what: String) {
        let at = self.now();
        self.speaker.story.push(format!("{at} {what}"));
    }

    /// Something for the core about a voice message.
    fn tells_the_core(&mut self, input: OnVoice) -> CommandId {
        let what = format!("{input:?}");
        let command = self.command(Kind::Voice(input));
        self.tells(format!("{command} {what}"));
        command
    }

    fn next_word(&mut self, kind: &str) -> String {
        self.speaker.last += 1;
        format!("{kind}{}", self.speaker.last)
    }

    /// The person opens this chat, and the screen reads what stands in its field.
    pub fn looks_into(&mut self, fonso: &str) {
        self.speaker.screens.entry(fonso.to_owned()).or_default();
        self.speaker.open = Some(fonso.to_owned());
        self.opens_the_chat(fonso);
        self.reads_the_words(fonso);
    }

    fn reads_the_words(&mut self, fonso: &str) {
        let read = self.command(Kind::ReadDraft(field_of(fonso)));
        let screen = self.speaker.screens.get_mut(fonso).expect("it's there");
        screen.reads = Some(read);
    }

    /// What the core says about the field that is open.
    fn facts(&self, fonso: &str) -> Option<phone_core::FieldFacts> {
        self.facts_of(&WritingField::Message(field_of(fonso)))
    }

    pub fn strip(&self, fonso: &str) -> Option<Strip> {
        self.facts(fonso)?.strip
    }

    /// The words in the field of this chat, as the screen has them.
    pub fn in_the_field(&self, fonso: &str) -> &str {
        &self.speaker.screens[fonso].text
    }

    /// What the screens do by themselves with what the core has said.
    pub fn screens_follow(&mut self) {
        if !self.has_a_core() {
            return;
        }
        self.recorder_works();
        for fonso in self.speaker.screens.keys().cloned().collect::<Vec<_>>() {
            let facts = self.facts(&fonso);
            let ends = &self.screens.ends;
            let screen = self.speaker.screens.get_mut(&fonso).expect("it's there");
            let mut story = Vec::new();
            let mut ended = |command: &mut Option<CommandId>| {
                let id = command.take_if(|id| ends.contains_key(id));
                let end = id.map(|id| (id, ends[&id].clone()));
                story.extend(end.iter().map(|(id, end)| format!("  {id} ends: {end:?}")));
                end.map(|(_, end)| end)
            };
            let mut reads_again = false;
            match ended(&mut screen.saves) {
                None => {}
                Some(End::Done) => screen.is_unsaved = false,
                Some(End::Refused(Refused::StorageFull | Refused::Storage)) => {
                    screen.is_unsaved = true;
                }
                // Nobody types while the core changes a field, so this never happens.
                Some(other) => panic!("the words weren't kept: {other:?}"),
            }
            match ended(&mut screen.sends) {
                None => {}
                Some(End::Done) => {
                    screen.text.clear();
                    screen.is_unsaved = false;
                }
                Some(End::Refused(_)) => screen.is_unsaved = true,
                Some(other) => panic!("the message has no end: {other:?}"),
            }
            if ended(&mut screen.edits) == Some(End::Done) {
                reads_again = true;
            }
            match ended(&mut screen.reads) {
                None => {}
                // The app keeps the words of the open field in a place of its own, too. So words that the storage has refused are still
                // on the screen when the app begins anew, unless the core has changed the field since.
                Some(End::Draft(there)) if screen.is_unsaved && there.edition <= screen.edition => {
                }
                Some(End::Draft(there)) => {
                    assert!(
                        !screen.is_unsaved,
                        "the core has changed a field whose words it doesn't have"
                    );
                    screen.text = there.text;
                    screen.edition = there.edition;
                    screen.cursor = there.cursor;
                }
                Some(_) => reads_again = true,
            }
            self.speaker.story.extend(story);
            let screen = self.speaker.screens.get_mut(&fonso).expect("it's there");
            let is_newer = facts.is_some_and(|facts| facts.edition > screen.edition);
            if (is_newer || reads_again) && screen.reads.is_none() {
                self.reads_the_words(&fonso);
            }
        }
    }

    /// The person can write into the field of the chat that they look at.
    fn free_field(&self) -> Option<String> {
        let fonso = self.speaker.open.clone().filter(|_| self.has_a_core())?;
        let facts = self.facts(&fonso)?;
        let screen = &self.speaker.screens[&fonso];
        let is_busy = screen.reads.or(screen.sends).or(screen.edits).is_some();
        let begins = |its: &Recording| its.begins.is_some() || its.file.is_some();
        let begins = self.speaker.recordings.values().any(begins);
        let is_free = facts.strip.is_none() && facts.edition <= screen.edition;
        (is_free && !is_busy && !begins).then_some(fonso)
    }

    fn saves_the_words(&mut self, fonso: &str) {
        let at = self.talks.homes[fonso].0;
        let screen = &self.speaker.screens[fonso];
        let kind = Kind::Draft {
            field: field_of(fonso),
            text: screen.text.clone(),
            edition: 0,
            cursor: screen.cursor,
            answers: None,
            urgent: false,
        };
        let words = screen.text.clone();
        let command = self.command_at(at, kind);
        self.tells(format!("{command} saves for {fonso}: {words}"));
        let screen = self.speaker.screens.get_mut(fonso).expect("it's there");
        screen.saves = Some(command);
        screen.is_unsaved = true;
    }

    /// The person types a word somewhere, or takes one out.
    pub fn types_a_word(&mut self) {
        let Some(fonso) = self.free_field() else {
            return;
        };
        let word = self.next_word("typed");
        let place = self.random.below(3);
        let deletes = self.random.once_in(5);
        let screen = self.speaker.screens.get_mut(&fonso).expect("it's there");
        let mut all: Vec<String> = screen.text.split_whitespace().map(str::to_owned).collect();
        if deletes && !all.is_empty() {
            let gone = all.remove(place.min(all.len() - 1));
            self.speaker.deleted.extend(words(&gone));
        } else {
            self.speaker.typed.insert(word.clone());
            all.insert(place.min(all.len()), word);
        }
        screen.text = all.join(" ");
        // Between two words. In the middle of one, the spoken word would tear it apart, and rightly so.
        let ends = screen.text.match_indices(' ').map(|(at, _)| at);
        let ends: Vec<usize> = ends.chain([0, screen.text.len()]).collect();
        let cursor = ends[self.random.below(ends.len())];
        screen.cursor = (place > 0).then_some(cursor as u32);
        self.saves_the_words(&fonso);
    }

    pub fn sends_the_words(&mut self) {
        let Some(fonso) = self.free_field() else {
            return;
        };
        let text = self.speaker.screens[&fonso].text.clone();
        if text.is_empty() {
            return;
        }
        let words = text.clone();
        let command = self.command(Kind::Send(ToFonso {
            fonso: fonso.as_str().into(),
            text,
            edition: 0,
            files: Vec::new(),
        }));
        let screen = self.speaker.screens.get_mut(&fonso).expect("it's there");
        screen.sends = Some(command);
        self.tells(format!("{command} sends to {fonso}: {words}"));
        self.saw_speech("sent");
    }

    /// The person wants a message back that hasn't left.
    pub fn takes_a_message_back(&mut self) {
        let Some(fonso) = self.free_field() else {
            return;
        };
        let own = self.core().messages_of(&fonso.as_str().into());
        let is_here =
            |its: &&phone_core::Unarrived| its.message.offers.edit && its.message.went_to.is_none();
        if let Some(own) = own.iter().find(is_here) {
            let id = own.message.id.clone();
            let command = self.command(Kind::OnMessage(id, OnMessage::Edit));
            let screen = self.speaker.screens.get_mut(&fonso).expect("it's there");
            screen.edits = Some(command);
            let words = own.message.text.clone();
            self.tells(format!("{command} takes back from {fonso}: {words}"));
            self.saw_speech("taken back");
        }
    }

    // The button and the recorder

    /// The person says one word into this field, for two seconds, wherever it is.
    pub fn says_into(&mut self, field: WritingField, cursor: Option<u32>) -> RecordingId {
        let id = self.holds_the_button_of(field, cursor);
        for _ in 0..2 {
            self.run(SECOND);
            self.screens_follow();
        }
        self.tells_the_core(OnVoice::LetGo(id.clone()));
        id
    }

    /// What the core says about this field, if it's on the screen.
    pub fn facts_of(&self, field: &WritingField) -> Option<phone_core::FieldFacts> {
        let mut fields = self.screens.fields.fields.iter();
        fields.find(|its| its.field == *field).cloned()
    }

    /// The person holds the button.
    pub fn holds_the_button(&mut self) -> Option<RecordingId> {
        let fonso = self.free_field()?;
        let screen = &self.speaker.screens[&fonso];
        if screen.saves.is_some() || screen.is_unsaved || !self.facts(&fonso)?.has_button {
            return None;
        }
        Some(self.holds_the_button_of(WritingField::Message(field_of(&fonso)), None))
    }

    fn holds_the_button_of(&mut self, field: WritingField, cursor: Option<u32>) -> RecordingId {
        let word = self.next_word("spoken");
        let id = RecordingId::new(format!("rec-{word}"));
        let begins = self.tells_the_core(OnVoice::Begin {
            recording: id.clone(),
            field,
            cursor,
        });
        let recording = Recording {
            word,
            began: self.now(),
            was_on: false,
            file: None,
            is_thrown_away: false,
            begins: Some(begins),
        };
        self.speaker.recordings.insert(id.clone(), recording);
        id
    }

    /// The recorder does what it was told, and writes what was said until now. Says whether it had anything to do.
    pub fn recorder_works(&mut self) -> bool {
        let did = !self.screens.recorder.is_empty();
        let now = self.now();
        let ends = &self.screens.ends;
        for its in self.speaker.recordings.values_mut() {
            let Some(end) = its.begins.and_then(|id| ends.get(&id)) else {
                continue;
            };
            its.begins = None;
            // The app has ended before anybody has heard the finger, or the store takes nothing.
            its.is_thrown_away |= *end != End::Done;
        }
        for order in std::mem::take(&mut self.screens.recorder) {
            self.tells(format!("  {order:?}"));
            match order {
                RecorderOrder::Record { recording, file } => {
                    let its = self.speaker.recordings.get_mut(&recording);
                    let its = its.expect("the person has begun it");
                    let mut start = vec![0; HEADER];
                    start.extend(its.word.bytes());
                    std::fs::write(&file, start).expect("there is a folder");
                    its.file = Some(file);
                    (its.began, its.was_on) = (now, true);
                }
                RecorderOrder::Stop(_) if self.speaker.recorder_is_deaf => {}
                RecorderOrder::Stop(id) => self.recorder_goes_off(&id),
            }
        }
        for id in self.runs_now() {
            self.writes_the_sound(&id);
        }
        did
    }

    /// The recordings that the recorder writes just now.
    fn runs_now(&self) -> Vec<RecordingId> {
        let running = self.speaker.recordings.iter();
        let running = running.filter(|(_, its)| its.file.is_some());
        running.map(|(id, _)| id.clone()).collect()
    }

    pub fn recorder_goes_off(&mut self, id: &RecordingId) {
        self.writes_the_sound(id);
        self.closes_the_file(id);
        if self.has_a_core() {
            self.tells_the_core(OnVoice::IsOff(id.clone()));
        }
    }

    pub fn closes_the_file(&mut self, id: &RecordingId) -> Option<PathBuf> {
        let its = self.speaker.recordings.get_mut(id);
        its.expect("the person has begun it").file.take()
    }

    /// How long the file is follows from the time.
    fn writes_the_sound(&mut self, id: &RecordingId) {
        let its = &self.speaker.recordings[id];
        let length = HEADER as i64 + (self.now() - its.began) * BYTES;
        let Some(path) = &its.file else {
            return;
        };
        // The core may have thrown it away meanwhile. Only the end is written: nobody touches the header again.
        if let Ok(file) = std::fs::OpenOptions::new().write(true).open(path) {
            let there = file.metadata().expect("it's a file").len();
            file.set_len(there.max(length as u64))
                .expect("there's room");
        }
    }

    /// The person does what they can do just now about what they have said.
    pub fn does_something_about_speech(&mut self) {
        let running = self.speaker.recordings.iter();
        let running = running.filter(|(_, its)| its.begins.is_some() || its.file.is_some());
        let running = running.map(|(id, its)| (id.clone(), its.began)).next();
        if let Some((id, began)) = running {
            let lasts = self.now() - began;
            let input = match self.random.below(6) {
                0 => {
                    self.throws_away(&id);
                    self.saw_speech("thrown away while recording");
                    OnVoice::Discard(id)
                }
                1 => OnVoice::CutOff(id),
                _ => OnVoice::LetGo(id),
            };
            if lasts < SECOND {
                let (OnVoice::Discard(id) | OnVoice::CutOff(id) | OnVoice::LetGo(id)) = &input
                else {
                    unreachable!("it's one of the three");
                };
                self.throws_away(&id.clone());
                self.saw_speech("too short");
            }
            self.tells_the_core(input);
            return;
        }
        let Some(fonso) = self.speaker.open.clone() else {
            return;
        };
        match self.strip(&fonso) {
            None => {
                self.holds_the_button();
            }
            Some(Strip::Recording { .. }) => {}
            Some(Strip::Working(id)) if self.random.once_in(4) => {
                self.throws_away(&id);
                self.saw_speech("cancelled");
                self.tells_the_core(OnVoice::Discard(id));
            }
            Some(Strip::Working(_)) => {}
            Some(Strip::Stopped { id, .. } | Strip::Failed { id, .. }) => {
                let input = if self.random.once_in(5) {
                    self.throws_away(&id);
                    self.saw_speech("discarded");
                    OnVoice::Discard(id)
                } else {
                    self.saw_speech("used after all");
                    OnVoice::Use(id)
                };
                self.tells_the_core(input);
            }
        }
    }

    /// Something else needs the microphone now.
    pub fn throws_away_what_is_too_short(&mut self) {
        let now = self.now();
        for its in self.speaker.recordings.values_mut() {
            let runs = its.begins.is_some() || its.file.is_some();
            its.is_thrown_away |= runs && now - its.began < SECOND;
        }
    }

    fn throws_away(&mut self, id: &RecordingId) {
        let its = self.speaker.recordings.get_mut(id);
        its.expect("the person has begun it").is_thrown_away = true;
        self.tells(format!("throws {id} away"));
    }

    /// The app ends just now, and with it the recorder. What it has written stays, and there may be half a sample too much.
    pub fn the_app_ends(&mut self) {
        self.tells("the app ends".into());
        self.end_core();
        let now = self.now();
        let full_since = self.speaker.full_since.take().unwrap_or(Millis::MAX);
        let was_full = self.speaker.was_full.take();
        let was_full = was_full.filter(|(_, tried_again)| now < *tried_again);
        for its in self.speaker.recordings.values_mut() {
            // Less was said than what counts as a recording.
            let runs = its.begins.is_some() || its.file.is_some();
            its.is_thrown_away |= runs && now - its.began < SECOND;
            // Not one line about it could be written before the app has ended, so nobody knows for which field its file was.
            its.is_thrown_away |= its.began >= full_since;
            its.is_thrown_away |=
                (was_full.as_ref()).is_some_and(|(then, _)| then.contains(&its.began));
        }
        for id in self.runs_now() {
            self.saw_speech("the app has ended while it was recorded");
            self.writes_the_sound(&id);
            if let Some(path) = self.closes_the_file(&id)
                && self.random.once_in(2)
                && let Ok(mut file) = std::fs::read(&path)
            {
                file.push(0);
                std::fs::write(&path, file).expect("the folder is there");
            }
        }
    }

    // What has to be true

    /// Where each word is now: in a field, by the word of the storage, or in a message that the phone has or that has arrived.
    fn places_of_words(&mut self) -> Vec<String> {
        let mut found = Vec::new();
        for fonso in self.speaker.screens.keys().cloned().collect::<Vec<_>>() {
            let read = self.command(Kind::ReadDraft(field_of(&fonso)));
            self.run(SECOND);
            let Some(End::Draft(there)) = self.screens.ends.get(&read) else {
                panic!("the storage is well");
            };
            found.extend(words(&there.text));
            let own = self.core().messages_of(&fonso.as_str().into());
            // One that has arrived may still stand here, too.
            let own = own.iter().map(|own| words(&own.message.text));
            let own: Vec<_> = own.collect();
            let arrived = self.speaker.arrived.iter().map(|its| words(its));
            let arrived: Vec<_> = arrived.collect();
            let is_new = |its: &&Vec<String>| !arrived.contains(its);
            found.extend(own.iter().filter(is_new).flatten().cloned());
        }
        found.extend(self.speaker.arrived.iter().flat_map(|its| words(its)));
        found
    }

    /// Everything is well again. Then the person uses whatever is offered, and nothing of what they have typed or said is missing or there
    /// twice.
    pub fn nothing_is_lost(&mut self) {
        self.storage_is_full(false);
        for studio in self.speaker.studios.values_mut() {
            (studio.is_strict, studio.fails, studio.takes) = (false, false, SECOND);
        }
        self.is_well();
        if let Some(id) = self.is_recording() {
            // Long enough to count as something that was said.
            self.run(SECOND);
            self.tells_the_core(OnVoice::LetGo(id));
        }
        for fonso in self.speaker.screens.keys().cloned().collect::<Vec<_>>() {
            self.looks_into(&fonso);
            for _ in 0..80 {
                self.run(5 * SECOND);
                self.screens_follow();
                let strip = self.strip(&fonso);
                self.tells(format!("  at the end, {fonso}: {strip:?}"));
                match self.strip(&fonso) {
                    Some(Strip::Stopped { id, .. } | Strip::Failed { id, .. }) => {
                        self.tells_the_core(OnVoice::Use(id));
                    }
                    Some(_) => {}
                    None => {
                        let screen = &self.speaker.screens[&fonso];
                        let is_quiet = screen.reads.or(screen.sends).or(screen.edits).is_none();
                        if screen.is_unsaved && screen.saves.is_none() && is_quiet {
                            self.saves_the_words(&fonso);
                        } else if is_quiet && !screen.is_unsaved {
                            break;
                        }
                    }
                }
            }
            assert_eq!(self.strip(&fonso), None, "it never becomes text");
        }
        self.run(30 * SECOND);
        let found = self.places_of_words();
        let story = self.speaker.story.join("\n");
        let mut once = BTreeSet::new();
        for word in &found {
            assert!(
                once.insert(word.clone()),
                "{word} is there twice: {found:?}\n{story}"
            );
        }
        let speaker = &self.speaker;
        for word in &speaker.typed {
            let is_deleted = speaker.deleted.contains(word);
            assert_eq!(
                once.contains(word),
                !is_deleted,
                "{word}, {found:?}\n{story}"
            );
        }
        let too_old = self.now() - DAY;
        for its in speaker.recordings.values() {
            let is_there = once.contains(&its.word);
            assert!(!is_there || !speaker.deleted.contains(&its.word));
            // A tap on "Cancel" that comes after the words has come too late.
            let may_be_gone = !its.was_on
                || its.is_thrown_away
                || speaker.deleted.contains(&its.word)
                || its.began < too_old;
            assert!(
                is_there || may_be_gone,
                "{} is lost: {found:?}\n{story}",
                its.word
            );
        }
    }

    pub fn is_recording(&self) -> Option<RecordingId> {
        let mut running = self.speaker.recordings.iter();
        let is_running = |(_, its): &(&RecordingId, &Recording)| its.file.is_some();
        running.find(is_running).map(|(id, _)| id.clone())
    }

    /// The files in the folder for recordings.
    pub fn recordings_on_the_disk(&self) -> Vec<String> {
        let files = std::fs::read_dir(self.recordings.path()).expect("it's there");
        let names = files.map(|file| file.expect("it can be read").file_name());
        names
            .map(|name| name.into_string().expect("it's text"))
            .collect()
    }

    /// How often a job was begun for a recording, whatever became of it.
    pub fn jobs(&self) -> usize {
        let studios = self.speaker.studios.values();
        studios.map(|studio| studio.jobs.len()).sum()
    }

    /// The storage refuses everything for a while, or takes everything again.
    pub fn storage_is_full(&mut self, is_full: bool) {
        let now = self.now();
        self.speaker.full_since = match (is_full, self.speaker.full_since) {
            (true, since) => since.or(Some(now)),
            (false, None) => None,
            (false, Some(since)) => {
                self.speaker.was_full = Some((since..now, now + NEXT_TRY));
                None
            }
        };
        self.tells(format!("the storage is full: {is_full}"));
        self.core().storage_fails(is_full.then_some(Error::Full));
    }
}

impl World {
    /// The computers can turn speech into text.
    pub fn speaks_with(&mut self, computers: usize) {
        for at in 0..computers {
            let studio = Studio {
                takes: SECOND,
                ..Studio::default()
            };
            self.speaker.studios.insert(at, studio);
        }
    }
}
