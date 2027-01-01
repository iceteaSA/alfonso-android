//! One phone with its storage, its files and its drafts, which all do at once what they are told. The computers answer only when a
//! test says so.

use std::collections::BTreeMap;

use chat_outbox::{ComputerId, FonsoId, Millis, NotRun, Now, Outcome, Standing};
use phone_voice::{
    Action, Call, Change, Event, Failure, Field, Found, Gone, HintContext, NotBegun, Record,
    RecordingId, Stopped, Strip, Voice, Why,
};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const HOUR: Millis = 60 * MINUTE;
/// The bench's time nought, as the time of day.
const REAL: Millis = 1_800_000_000_000;

pub struct Bench {
    pub voice: Voice,
    pub now: Millis,
    /// The calls without an answer, the oldest first.
    pub calls: Vec<Call>,
    /// Queries that did not need an answer.
    pub queries: Vec<Action>,
    pub recordings: BTreeMap<RecordingId, Record>,
    pub lists: BTreeMap<(ComputerId, FonsoId), Record>,
    pub files: BTreeMap<RecordingId, u64>,
    /// What stands in a field by now.
    pub words: Vec<(Field, RecordingId, String)>,
    pub deleted: Vec<(RecordingId, Gone)>,
    pub not_begun: Vec<NotBegun>,
    pub stopped: Vec<RecordingId>,
    /// Every call that has gone out, by its operation.
    pub said: Vec<&'static str>,
    /// Nobody hears any more that words stand in the field.
    pub loses_the_place: bool,
    pub forbidden_in_writes: Option<&'static str>,
    hold_recording_write: bool,
    recording_write: Option<phone_voice::WriteId>,
}

pub fn id(name: &str) -> RecordingId {
    RecordingId::new(name)
}

pub fn studio() -> ComputerId {
    ComputerId::new("studio")
}

pub fn laptop() -> ComputerId {
    ComputerId::new("laptop")
}

pub fn mila() -> FonsoId {
    FonsoId::new("mila")
}

pub fn chat() -> Field {
    Field::new("fonso:mila")
}

/// A word list as the computer says it.
pub fn words(version: &str, media: &str, may_leave: bool) -> Value {
    json!({
        "version": version,
        "terms": [{ "text": "Fusiform", "weight": 1.0 }],
        "privacy": { "transcribe": { "media": media, "bias_remote": may_leave } },
    })
}

pub fn engine(decision: &str, is_local: bool) -> Value {
    json!({
        "decision_id": decision,
        "engine": { "model": "m1", "local": is_local, "caller_local": false, "module": "colliculus" },
        "expires_at_ms": 5,
    })
}

impl Bench {
    pub fn new() -> Self {
        let now = Now {
            steady: 0,
            real: REAL,
        };
        Self {
            voice: Voice::start(Found::default(), now),
            now: 0,
            calls: Vec::new(),
            queries: Vec::new(),
            recordings: BTreeMap::new(),
            lists: BTreeMap::new(),
            files: BTreeMap::new(),
            words: Vec::new(),
            deleted: Vec::new(),
            not_begun: Vec::new(),
            stopped: Vec::new(),
            said: Vec::new(),
            loses_the_place: false,
            forbidden_in_writes: None,
            hold_recording_write: false,
            recording_write: None,
        }
    }

    /// With a computer that is there and whose list allows everything.
    pub fn ready() -> Self {
        let mut bench = Self::new();
        bench.does(Event::Computer(studio(), Standing::Here));
        bench.opens();
        bench.answers("context.for_agent", words("v1", "remote_allowed", true));
        bench
    }

    pub fn does(&mut self, event: Event) {
        let mut events = vec![event];
        while !events.is_empty() {
            let event = events.remove(0);
            for action in self.voice.handle(event, self.time()) {
                events.extend(self.takes(action));
            }
        }
    }

    fn time(&self) -> Now {
        Now {
            steady: self.now,
            real: REAL + self.now,
        }
    }

    fn takes(&mut self, action: Action) -> Option<Event> {
        match action {
            Action::Record(id) => {
                self.files.insert(id, 0);
            }
            Action::Stop(id) => self.stopped.push(id),
            Action::NotBegun { why, .. } => self.not_begun.push(why),
            Action::Measure(id) => {
                return Some(match self.files.get(&id) {
                    Some(bytes) => Event::Measured {
                        bytes: *bytes,
                        sha256: "ab".repeat(32),
                        id,
                    },
                    None => Event::NotReadable(id),
                });
            }
            Action::Delete { id, why } => {
                self.files.remove(&id);
                self.deleted.push((id, why));
            }
            Action::Write(write) => {
                let mut held = false;
                for change in write.changes {
                    match change {
                        Change::Keep { id, record } => {
                            held |= std::mem::take(&mut self.hold_recording_write);
                            self.check_write(&record);
                            self.recordings.insert(id, record);
                        }
                        Change::Forget(id) => {
                            self.recordings.remove(&id);
                        }
                        Change::KeepList {
                            computer,
                            fonso,
                            record,
                        } => {
                            self.check_write(&record);
                            self.lists.insert((computer, fonso), record);
                        }
                        Change::ForgetList { computer, fonso } => {
                            self.lists.remove(&(computer, fonso));
                        }
                    }
                }
                if held {
                    assert!(self.recording_write.replace(write.number).is_none());
                    return None;
                }
                return Some(Event::Stored(write.number));
            }
            Action::Call(call) => {
                self.said.push(call.operation);
                self.calls.push(call);
            }
            Action::Query { .. } => self.queries.push(action),
            Action::Insert { id, field, text } => {
                self.words.push((field, id.clone(), text));
                return (!self.loses_the_place).then_some(Event::Placed(id));
            }
            Action::Strip(_) => {}
        }
        None
    }

    fn check_write(&self, record: &Record) {
        if let Some(word) = self.forbidden_in_writes {
            assert!(
                !record
                    .bytes()
                    .windows(word.len())
                    .any(|part| part == word.as_bytes())
            );
        }
    }

    pub fn hold_next_recording_write(&mut self) {
        self.hold_recording_write = true;
    }

    pub fn finish_recording_write(&mut self) {
        let write = self
            .recording_write
            .take()
            .expect("a recording write is pending");
        self.does(Event::Stored(write));
    }

    /// The page with the chat is opened.
    pub fn opens(&mut self) {
        self.does(Event::Opened {
            fonso: mila(),
            computer: studio(),
        });
    }

    pub fn begins(&mut self, name: &str) {
        self.begins_in(name, chat());
    }

    pub fn begins_in(&mut self, name: &str, field: Field) {
        self.begins_with_hints(name, field, None);
    }

    pub fn begins_with_hints(&mut self, name: &str, field: Field, hints: Option<HintContext>) {
        self.does(Event::Begin {
            id: id(name),
            field,
            fonso: mila(),
            computer: studio(),
            hints,
        });
    }

    /// Somebody speaks so long.
    pub fn speaks(&mut self, name: &str, length: Millis) {
        self.waits(length);
        *self.files.get_mut(&id(name)).expect("it's recorded") += length as u64 * 32;
    }

    /// Records so long and lets go.
    pub fn says(&mut self, name: &str, length: Millis) {
        self.begins(name);
        self.files.insert(id(name), 44);
        self.speaks(name, length);
        self.does(Event::LetGo(id(name)));
    }

    /// Lets time pass, with each tick that is asked for.
    pub fn waits(&mut self, length: Millis) {
        let end = self.now + length;
        while let Some(at) = self.voice.wake_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            self.does(Event::Tick);
        }
        self.now = end;
    }

    pub fn is_out(&self, operation: &str) -> bool {
        self.calls.iter().any(|call| call.operation == operation)
    }

    /// Takes the oldest call of this operation.
    pub fn call(&mut self, operation: &str) -> Call {
        let place = self
            .calls
            .iter()
            .position(|call| call.operation == operation);
        let place = place.unwrap_or_else(|| panic!("no {operation}, only {:?}", self.calls));
        self.calls.remove(place)
    }

    pub fn ends(&mut self, operation: &str, outcome: Outcome) -> Value {
        let call = self.call(operation);
        self.does(Event::Ended(call.number, outcome));
        serde_json::from_str(&call.params).expect("JSON")
    }

    /// Answers the oldest call of this operation, and gives back what it has asked.
    pub fn answers(&mut self, operation: &str, answer: Value) -> Value {
        self.ends(operation, Outcome::Answered(answer.to_string()))
    }

    pub fn refuses(&mut self, operation: &str, code: &str, detail: Value) -> Value {
        let refused = Outcome::Refused {
            code: code.to_owned(),
            detail: Some(detail.to_string()),
        };
        self.ends(operation, refused)
    }

    pub fn loses(&mut self, operation: &str) -> Value {
        self.ends(operation, Outcome::Unknown)
    }

    pub fn has_no_connection(&mut self, operation: &str) -> Value {
        self.ends(operation, Outcome::DidNotRun(NotRun::NoConnection))
    }

    /// Takes every piece, and says that all is there.
    pub fn takes_the_file(&mut self, upload: &str) {
        self.answers("media.upload_begin", json!({ "upload_id": upload }));
        self.takes_the_pieces();
    }

    pub fn takes_the_pieces(&mut self) {
        self.appends_the_pieces();
        self.commits();
    }

    pub fn appends_the_pieces(&mut self) {
        while self.is_out("media.upload_append") {
            let call = self.call("media.upload_append");
            let piece = call.piece.expect("a piece");
            let received = json!({ "received": piece.offset + piece.length });
            let answer = Outcome::Answered(received.to_string());
            self.does(Event::Ended(call.number, answer));
        }
    }

    pub fn commits(&mut self) {
        let bytes = self.files.values().last().copied();
        self.answers(
            "media.upload_commit",
            json!({ "state": "committed", "mime": "audio/wav", "bytes": bytes, "sha256": "ab".repeat(32) }),
        );
    }

    /// Everything up to the call that asks for the job.
    pub fn comes_to_the_job(&mut self) {
        self.answers("route.select", engine("d1", false));
        self.takes_the_file("u1");
        assert!(self.is_out("media.submit"), "{:?}", self.calls);
    }

    /// Everything until the job runs.
    pub fn comes_to_run(&mut self) {
        self.comes_to_the_job();
        self.answers("media.submit", json!({ "job_id": "j1" }));
    }

    pub fn is_done(&mut self, text: &str) {
        self.waits(SECOND);
        self.answers("media.status", json!({ "status": "done" }));
        self.answers("media.result", json!({ "text": text, "no_speech": false }));
    }

    /// The app ends, and starts again after a while. No computer is there yet.
    pub fn ends_and_starts(&mut self, after: Millis) {
        self.now += after;
        self.calls.clear();
        let in_fields = self.words.iter().map(|(_, id, _)| id.clone());
        let lists = self.lists.iter();
        let found = Found {
            recordings: self.recordings.clone().into_iter().collect(),
            lists: lists
                .map(|((computer, fonso), list)| (computer.clone(), fonso.clone(), list.clone()))
                .collect(),
            files: self.files.clone().into_iter().collect(),
            in_fields: in_fields.collect(),
            sent: Vec::new(),
        };
        self.voice = Voice::start(found, self.time());
        self.waits(0);
    }

    pub fn strip(&self) -> Option<Strip> {
        self.voice.strip(&chat())
    }

    pub fn is_working(&self) -> bool {
        matches!(self.strip(), Some(Strip::Working(_)))
    }

    pub fn failure(&self) -> Failure {
        match self.strip() {
            Some(Strip::Failed { failure, .. }) => failure,
            other => panic!("it hasn't failed: {other:?}"),
        }
    }

    pub fn has_failed(&self, why: Why) {
        assert_eq!(self.failure().why, why);
    }

    pub fn has_stopped(&self) -> Stopped {
        match self.strip() {
            Some(Strip::Stopped { why, .. }) => why,
            other => panic!("it hasn't stopped: {other:?}"),
        }
    }

    pub fn how_often(&self, operation: &str) -> usize {
        let its = self.said.iter().filter(|its| **its == operation);
        its.count()
    }
}
