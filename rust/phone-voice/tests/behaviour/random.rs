//! Everything at once: a person who speaks, cancels, tries again, types, sends and leaves, a phone whose storage fails and whose app
//! ends at any moment, and computers that are away, lose requests and answers, forget uploads, let decisions expire and refuse for
//! money or privacy.
//!
//! The world knows what was really said and what really became of it. After every single step the rules of [`World::check`] are looked
//! at. In the end everything is well, and then every recording that is still there becomes text, unless a setting forbids it.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};

use chat_outbox::{ComputerId, FonsoId, Millis, NotRun, Now, Outcome, Standing};
use phone_voice::{
    Action, Call, CallId, Change, Event, Field, Found, Gone, Record, RecordingId, Spoken, Strip,
    Voice, Why, Write,
};
use serde_json::{Value, json};

const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;
const HOUR: Millis = 60 * MINUTE;
const DAY: Millis = 24 * HOUR;
const REAL: Millis = 1_800_000_000_000;
const COMPUTERS: [&str; 3] = ["studio", "laptop", "office"];
const FIELDS: [&str; 3] = ["fonso:mila", "room:7", "question:9"];

/// Random numbers that are the same in every run (SplitMix64).
struct Random(u64);

impl Random {
    fn number(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.number() % end as u64) as usize
    }

    fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }
}

/// How often the interesting things have happened in all worlds together. A world in which they don't would prove nothing.
#[derive(Default)]
struct Seen {
    texts: AtomicU64,
    ends_of_the_app: AtomicU64,
    remade: AtomicU64,
    cancels: AtomicU64,
    local_jobs: AtomicU64,
    other_computer_jobs: AtomicU64,
    automatic_second_tries: AtomicU64,
    uploads_with_local_permission: AtomicU64,
    asked_twice: AtomicU64,
    second_jobs: AtomicU64,
    moved: AtomicU64,
    too_old: AtomicU64,
    failed_writes: AtomicU64,
}

fn count(it: &AtomicU64) {
    it.fetch_add(1, Ordering::Relaxed);
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Draft {
    text: String,
    spoken: Spoken,
}

impl Draft {
    fn holds(&self) -> Vec<RecordingId> {
        self.spoken.recordings(&self.text)
    }
}

/// Something that the storage hasn't done yet. It does them one after the other.
enum Job {
    Voice(Write),
    Draft {
        field: Field,
        draft: Draft,
        places: Option<RecordingId>,
    },
    Send {
        field: Field,
        text: String,
        recordings: Vec<RecordingId>,
    },
}

/// What stays when the app ends.
#[derive(Default)]
struct Disk {
    rows: BTreeMap<RecordingId, Record>,
    lists: BTreeMap<(ComputerId, FonsoId), Record>,
    drafts: BTreeMap<Field, Draft>,
    sent: Vec<(String, Vec<RecordingId>)>,
    files: BTreeMap<RecordingId, u64>,
}

struct App {
    voice: Voice,
    drafts: BTreeMap<Field, Draft>,
    queue: VecDeque<Job>,
    /// The calls without an answer, and when each has left.
    flights: Vec<(Call, Millis)>,
    /// Files that are being read.
    measures: Vec<RecordingId>,
    /// The microphone is on for this one.
    records: Option<RecordingId>,
    /// Whether speech may leave, by the lists that this app has.
    may_leave: BTreeMap<ComputerId, bool>,
    /// What the phone has heard about its latest choice on each computer, by the duration asked for.
    choices: BTreeMap<(ComputerId, u64), (CallId, bool)>,
}

/// What was really said, and what really became of it.
#[derive(Debug)]
struct Said {
    field: Field,
    began: Millis,
    /// Somebody has spoken so long.
    length: Millis,
    /// The first line about it has reached the storage.
    is_written: bool,
    /// The microphone is off.
    has_ended: bool,
    /// Speech wasn't allowed to leave when it ended, as far as the app knew.
    had_to_stay: bool,
    is_thrown_away: bool,
    is_gone: bool,
    /// The person has sent its words or taken them out.
    is_finished: bool,
    taps: u32,
    attempts: BTreeMap<u32, Vec<Attempt>>,
}

#[derive(Debug, PartialEq, Eq)]
struct Attempt {
    computer: ComputerId,
    client: String,
    is_local: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Runs,
    HasText,
    Silent,
    Failed,
    Language,
    NotInstalled,
    Catalog,
    Cancelled,
}

struct RemoteJob {
    client: String,
    id: String,
    sha256: String,
    state: State,
    ready: Millis,
    end: State,
}

struct Upload {
    id: String,
    sha256: String,
    bytes: u64,
    received: u64,
    is_committed: bool,
    until: Millis,
}

/// A computer, with the rules of the real services.
#[derive(Default)]
struct Remote {
    is_here: bool,
    version: u64,
    may_leave: bool,
    has_local: bool,
    has_online: bool,
    local_first: bool,
    has_money: bool,
    uploads: Vec<Upload>,
    /// By its id: until when it's good, and whether its engine runs here.
    decisions: BTreeMap<String, (Millis, bool)>,
    jobs: Vec<RemoteJob>,
    /// Calls that have left the phone and arrive only now.
    late: Vec<Call>,
}

struct World<'a> {
    random: Random,
    seen: &'a Seen,
    now: Millis,
    app: Option<App>,
    disk: Disk,
    said: BTreeMap<RecordingId, Said>,
    remotes: BTreeMap<ComputerId, Remote>,
    home: ComputerId,
    /// Exact submit replays keep the consent and destination of the original request.
    submits: BTreeMap<(ComputerId, String, String), u32>,
    measured_lengths: BTreeMap<u64, RecordingId>,
    numbers: u64,
    /// In the end nothing goes wrong any more.
    is_well: bool,
}

fn mila() -> FonsoId {
    FonsoId::new("mila")
}

/// The digest of a recording says which one it is.
fn sha256(id: &RecordingId) -> String {
    format!("{:0>64}", id.as_str())
}

/// All of them are equally long, so an edit never makes the word of one recording out of that of another.
fn word(id: &RecordingId) -> String {
    format!("word{:0>5}.", id.as_str())
}

/// What is in a line of the storage. Only the world of this test looks into it.
fn kept(row: &Record) -> Value {
    serde_json::from_slice(&row.bytes()[1..]).expect("JSON behind the first byte")
}

fn step_of(row: &Record) -> Value {
    kept(row)["step"].clone()
}

fn refused(code: &str, detail: Value) -> Outcome {
    Outcome::Refused {
        code: code.to_owned(),
        detail: Some(detail.to_string()),
    }
}

fn gone(code: &str) -> Outcome {
    refused(code, json!({ "class": "permanent" }))
}

impl<'a> World<'a> {
    fn new(seed: u64, seen: &'a Seen) -> Self {
        let mut random = Random(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93));
        let mut remotes = BTreeMap::new();
        for name in COMPUTERS {
            let remote = Remote {
                is_here: true,
                version: 1,
                may_leave: !random.once_in(4),
                has_local: random.once_in(2),
                has_online: !random.once_in(4),
                local_first: random.once_in(2),
                has_money: true,
                ..Remote::default()
            };
            remotes.insert(ComputerId::new(name), remote);
        }
        let mut world = Self {
            random,
            seen,
            now: 0,
            app: None,
            disk: Disk::default(),
            said: BTreeMap::new(),
            remotes,
            home: ComputerId::new(COMPUTERS[0]),
            submits: BTreeMap::new(),
            measured_lengths: BTreeMap::new(),
            numbers: 0,
            is_well: false,
        };
        world.starts();
        world
    }

    fn time(&self) -> Now {
        Now {
            steady: self.now,
            real: REAL + self.now,
        }
    }

    fn number(&mut self) -> u64 {
        self.numbers += 1;
        self.numbers
    }

    fn goes_wrong(&mut self, times: usize) -> bool {
        !self.is_well && self.random.once_in(times)
    }

    // The app

    fn starts(&mut self) {
        let drafts = self.disk.drafts.clone();
        let sent = self.disk.sent.iter();
        let lists = self.disk.lists.iter();
        let found = Found {
            recordings: self.disk.rows.clone().into_iter().collect(),
            lists: lists
                .clone()
                .map(|((computer, fonso), list)| (computer.clone(), fonso.clone(), list.clone()))
                .collect(),
            files: self.disk.files.clone().into_iter().collect(),
            in_fields: drafts.values().flat_map(Draft::holds).collect(),
            sent: sent.flat_map(|(_, ids)| ids.clone()).collect(),
        };
        let may_leave = lists.map(|((computer, _), list)| {
            let text = String::from_utf8_lossy(list.bytes()).into_owned();
            (computer.clone(), text.contains("\"remote_allowed\""))
        });
        let may_leave: BTreeMap<_, _> = may_leave.collect();
        for (id, said) in &mut self.said {
            // The end of the app has ended it, if nothing else that has reached the storage.
            said.has_ended = true;
            let row = self.disk.rows.get(id);
            if let Some(row) = row.filter(|row| step_of(row) == "recording") {
                let home = ComputerId::new(kept(row)["home"].as_str().unwrap());
                said.had_to_stay = may_leave.get(&home) == Some(&false);
            }
            if !said.is_written {
                assert!(!self.disk.rows.contains_key(id));
            }
        }
        self.app = Some(App {
            voice: Voice::start(found, self.time()),
            drafts,
            queue: VecDeque::new(),
            flights: Vec::new(),
            measures: Vec::new(),
            records: None,
            may_leave,
            choices: BTreeMap::new(),
        });
        self.does(Event::Tick);
        let remotes = self.remotes.iter();
        let here: Vec<_> = remotes.map(|(id, its)| (id.clone(), its.is_here)).collect();
        for (computer, is_here) in here {
            let standing = if is_here {
                Standing::Here
            } else {
                Standing::Away
            };
            self.does(Event::Computer(computer, standing));
        }
        self.tells_the_home();
    }

    fn tells_the_home(&mut self) {
        let (fonso, computer) = (mila(), self.home.clone());
        self.does(Event::Lives { fonso, computer });
        let (fonso, computer) = (mila(), self.home.clone());
        self.does(Event::Opened { fonso, computer });
    }

    fn ends(&mut self) {
        let Some(app) = self.app.take() else {
            return;
        };
        count(&self.seen.ends_of_the_app);
        // What hasn't reached the storage yet hasn't happened, also not for the person: the strip or the words stand there again.
        for (id, said) in self.said.iter_mut().filter(|(_, said)| !said.is_gone) {
            let row = self.disk.rows.get(id).map(step_of);
            if row.is_some_and(|step| step["dropped"].is_null()) {
                said.is_thrown_away = false;
            }
            let mut drafts = self.disk.drafts.values();
            if drafts.any(|draft| draft.holds().contains(id)) {
                said.is_finished = false;
            }
        }
        for (call, _) in app.flights {
            if self.random.once_in(2) {
                let remote = self.remotes.get_mut(&call.computer).unwrap();
                remote.late.push(call);
            }
        }
    }

    fn does(&mut self, event: Event) {
        let time = self.time();
        let Some(app) = &mut self.app else {
            return;
        };
        for action in app.voice.handle(event, time) {
            self.takes(action);
        }
    }

    fn takes(&mut self, action: Action) {
        let app = self.app.as_mut().expect("the app runs");
        match action {
            Action::Record(id) => {
                assert_eq!(app.records, None, "there is one microphone");
                app.records = Some(id.clone());
                self.disk.files.insert(id, 44);
            }
            Action::Stop(id) => {
                if app.records.as_ref() == Some(&id) {
                    app.records = None;
                }
                let may_leave = app.may_leave.get(&self.home);
                let said = self.said.get_mut(&id).expect("somebody has said it");
                said.has_ended = true;
                said.had_to_stay = may_leave == Some(&false);
            }
            Action::NotBegun { id, .. } => {
                self.said.remove(&id);
            }
            Action::Measure(id) => app.measures.push(id),
            Action::Delete { id, why } => self.deletes(&id, why),
            Action::Write(write) => app.queue.push_back(Job::Voice(write)),
            Action::Call(call) => {
                if call.operation == "route.select" {
                    let asked: Value = serde_json::from_str(&call.params).unwrap();
                    let length = asked["requirements"]["duration_ms"].as_u64().unwrap();
                    assert!(self.measured_lengths.contains_key(&length));
                    app.choices
                        .insert((call.computer.clone(), length), (call.number, false));
                }
                self.may_go(&call);
                self.check_submit(&call);
                let left = self.now;
                self.app.as_mut().unwrap().flights.push((call, left));
            }
            Action::Query { .. } => {}
            Action::Insert { id, field, text } => {
                assert_eq!(text, word(&id), "the words of another recording");
                let sha256 = sha256(&id);
                let mut jobs = self.remotes.values().flat_map(|its| &its.jobs);
                let has_text =
                    |job: &RemoteJob| job.sha256 == sha256 && matches!(job.state, State::HasText);
                assert!(jobs.any(has_text), "words without a job");
                count(&self.seen.texts);
                let draft = app.drafts.entry(field.clone()).or_default();
                let cursor = self.random.below(draft.text.len() + 2);
                if let Some(place) = draft.spoken.insert(&id, &text, &draft.text, cursor) {
                    draft.text.insert_str(place.at, &place.text);
                }
                let (draft, places) = (draft.clone(), Some(id));
                app.queue.push_back(Job::Draft {
                    field,
                    draft,
                    places,
                });
            }
            Action::Strip(_) => {}
        }
    }

    /// Speech that has to stay leaves the phone only after this run of the app has heard a local choice for it.
    fn may_go(&self, call: &Call) {
        let id = match call.operation {
            "media.upload_append" => RecordingId::new(&call.piece.as_ref().unwrap().stored_as),
            "media.upload_begin" => {
                let params: Value = serde_json::from_str(&call.params).unwrap();
                RecordingId::new(params["sha256"].as_str().unwrap().trim_start_matches('0'))
            }
            _ => return,
        };
        let app = self.app.as_ref().unwrap();
        let row = kept(&self.disk.rows[&id]);
        let home = ComputerId::new(row["home"].as_str().unwrap());
        let may_leave = app
            .may_leave
            .get(&home)
            .expect("nothing is uploaded before the home list is there");
        if !may_leave
            || self.said[&id].had_to_stay
            || row["policy"] == "local_only"
            || row["retries"]["second_under"] == "local_only"
        {
            let duration = (self.disk.files[&id] - 44) / 32;
            assert!(
                app.choices
                    .get(&(call.computer.clone(), duration))
                    .is_some_and(|(_, local)| *local),
                "it has to stay: {call:?}, {id} had to stay: {}, duration {duration}, to {:?}, list of {home:?} allows it: {may_leave}, kept policy: {}, heard {:?}",
                self.said[&id].had_to_stay,
                call.computer,
                row["policy"],
                app.choices,
            );
            count(&self.seen.uploads_with_local_permission);
        }
    }

    fn check_submit(&mut self, call: &Call) {
        if call.operation != "media.submit" {
            return;
        }
        let params: Value = serde_json::from_str(&call.params).unwrap();
        let id = params["input"]["audio"]["sha256"]
            .as_str()
            .unwrap()
            .trim_start_matches('0');
        let id = RecordingId::new(id);
        let client = params["client_job_id"].as_str().unwrap();
        let decision = params["decision_id"].as_str().unwrap();
        let key = (
            call.computer.clone(),
            client.to_owned(),
            decision.to_owned(),
        );
        if let std::collections::btree_map::Entry::Vacant(entry) = self.submits.entry(key) {
            entry.insert(self.said[&id].taps);
            let remote = &self.remotes[&call.computer];
            let (_, local) = remote.decisions[decision];
            let row = kept(&self.disk.rows[&id]);
            // A written submit can have left before the app ended. A replay belongs to the home that authorized it.
            let home = ComputerId::new(row["job"]["asked"]["home"].as_str().unwrap());
            assert!(
                local || call.computer == home,
                "an online engine on another computer: {call:?}"
            );
            if call.computer != home {
                count(&self.seen.other_computer_jobs);
            }
        }
    }

    fn deletes(&mut self, id: &RecordingId, why: Gone) {
        self.disk.files.remove(id);
        let Some(said) = self.said.get_mut(id) else {
            return;
        };
        let age = self.now - said.began;
        match why {
            Gone::Sent | Gone::Deleted => assert!(said.is_finished, "{id}: {why:?}"),
            // After an end of the app, nobody knows any more why a line without a file was left.
            Gone::Discarded => assert!(said.is_thrown_away || said.is_gone, "{id}: {said:?}"),
            Gone::TooShort => assert!(said.length < 500, "{}", said.length),
            Gone::TooOld => {
                assert!(age >= DAY);
                count(&self.seen.too_old);
            }
            Gone::Unknown => assert!(
                !said.is_written
                    || said.is_gone
                    || said.is_thrown_away
                    || said.is_finished
                    || said.length < 500
                    || age >= DAY
            ),
            Gone::NothingRecorded | Gone::FieldGone => panic!("{why:?}"),
        }
        said.is_gone = true;
    }

    /// The storage does its next job.
    fn stores(&mut self) {
        let fails = self.goes_wrong(15);
        let Some(app) = &mut self.app else {
            return;
        };
        let Some(job) = app.queue.pop_front() else {
            return;
        };
        match job {
            Job::Voice(write) if fails => {
                count(&self.seen.failed_writes);
                self.does(Event::NotStored(write.number));
            }
            Job::Voice(write) => {
                for change in write.changes {
                    match change {
                        Change::Keep { id, record } => {
                            self.said.get_mut(&id).unwrap().is_written = true;
                            self.disk.rows.insert(id, record);
                        }
                        Change::Forget(id) => {
                            self.disk.rows.remove(&id);
                        }
                        Change::KeepList {
                            computer,
                            fonso,
                            record,
                        } => {
                            self.disk.lists.insert((computer, fonso), record);
                        }
                        Change::ForgetList { computer, fonso } => {
                            self.disk.lists.remove(&(computer, fonso));
                        }
                    }
                }
                self.does(Event::Stored(write.number));
            }
            Job::Draft {
                field,
                draft,
                places,
            } => match places {
                Some(id) if fails => {
                    let old = self.disk.drafts.get(&field).cloned();
                    app.drafts.insert(field, old.unwrap_or_default());
                    self.does(Event::NotPlaced(id));
                }
                places => {
                    self.disk.drafts.insert(field, draft);
                    if let Some(id) = places {
                        self.does(Event::Placed(id));
                    }
                }
            },
            Job::Send {
                field,
                text,
                recordings,
            } => {
                self.disk.drafts.remove(&field);
                self.disk.sent.push((text, recordings));
            }
        }
    }

    // The way to the computers

    fn carries(&mut self) {
        let Some(app) = &mut self.app else {
            return;
        };
        if app.flights.is_empty() {
            return;
        }
        let place = self.random.below(app.flights.len());
        let (call, _) = app.flights.remove(place);
        let number = call.number;
        let is_here = self.remotes[&call.computer].is_here;
        let outcome = if !is_here || self.goes_wrong(20) {
            Outcome::DidNotRun(NotRun::NoConnection)
        } else if self.goes_wrong(20) {
            // It never arrives.
            Outcome::Unknown
        } else if self.goes_wrong(20) {
            let remote = self.remotes.get_mut(&call.computer).unwrap();
            remote.late.push(call);
            Outcome::Unknown
        } else {
            let (computer, operation) = (call.computer.clone(), call.operation);
            let duration = (operation == "route.select").then(|| {
                let asked: Value = serde_json::from_str(&call.params).unwrap();
                asked["requirements"]["duration_ms"].as_u64().unwrap()
            });
            let outcome = self.arrives(call);
            if self.goes_wrong(15) {
                Outcome::Unknown
            } else {
                if let (Outcome::Answered(body), "context.for_agent") = (&outcome, operation) {
                    let body: Value = serde_json::from_str(body).unwrap();
                    if let Some(media) = body["privacy"]["transcribe"]["media"].as_str() {
                        let app = self.app.as_mut().unwrap();
                        app.may_leave
                            .insert(computer.clone(), media == "remote_allowed");
                    }
                }
                if let (Outcome::Answered(body), Some(duration)) = (&outcome, duration) {
                    let body: Value = serde_json::from_str(body).unwrap();
                    let choices = &mut self.app.as_mut().unwrap().choices;
                    if let Some((latest, local)) = choices.get_mut(&(computer, duration))
                        && *latest == number
                    {
                        *local = body["engine"]["local"].as_bool() == Some(true);
                    }
                }
                outcome
            }
        };
        self.does(Event::Ended(number, outcome));
    }

    /// A call reaches its computer. Whatever left before it arrives before it.
    fn arrives(&mut self, call: Call) -> Outcome {
        let remote = self.remotes.get_mut(&call.computer).unwrap();
        for late in std::mem::take(&mut remote.late) {
            self.answers(&late);
        }
        self.answers(&call)
    }

    fn answers(&mut self, call: &Call) -> Outcome {
        let params: Value = serde_json::from_str(&call.params).unwrap();
        let text = |name: &str| params[name].as_str().unwrap_or_default().to_owned();
        let number = self.number();
        let now = self.now;
        // Mostly long enough, and sometimes over before the job is asked for.
        let good_until = now
            + if self.is_well {
                DAY
            } else {
                self.random.between(1, 10 * MINUTE)
            };
        let upload_until = now
            + if self.is_well {
                DAY
            } else {
                self.random.between(SECOND, 2 * HOUR)
            };
        let ready = now + self.random.between(0, 10 * SECOND);
        let ready = ready + if self.goes_wrong(8) { 10 * MINUTE } else { 0 };
        let end = match self.random.below(16) {
            _ if self.is_well => State::HasText,
            0 | 1 => State::Failed,
            2 => State::Silent,
            3 => State::Language,
            4 => State::NotInstalled,
            5 => State::Catalog,
            6 => State::Cancelled,
            _ => State::HasText,
        };
        let is_wrong = self.goes_wrong(25);
        let remote = self.remotes.get_mut(&call.computer).unwrap();
        remote.uploads.retain(|its| its.until > now);
        for job in &mut remote.jobs {
            if job.state == State::Runs && job.ready <= now {
                job.state = job.end;
            }
        }
        let answer = match call.operation {
            "context.for_agent" => {
                let version = remote.version.to_string();
                if params["if_version"] == *version {
                    json!({ "unchanged": true, "version": version })
                } else {
                    let media = if remote.may_leave {
                        "remote_allowed"
                    } else {
                        "local_only"
                    };
                    json!({
                        "version": version,
                        "terms": [{ "text": "Ada", "weight": 0.5 }],
                        "privacy": { "transcribe": {
                            "media": media, "bias_remote": remote.may_leave,
                            "order": if remote.local_first { "local_first" } else { "online_first" },
                        } },
                    })
                }
            }
            "route.select" => {
                assert!(params.get("caller_local").is_none());
                let excluded = |name| {
                    params["exclude"]
                        .as_array()
                        .is_some_and(|list| list.iter().any(|entry| entry == name))
                };
                let local = remote.has_local && !excluded("local/asr");
                let online = params["privacy"] == "remote_allowed"
                    && remote.has_online
                    && !excluded("vendor/asr");
                if !local && !online {
                    return refused("no_route", json!({ "reason": "no_available_model" }));
                }
                if is_wrong {
                    return refused("store_error", json!({}));
                }
                let is_local = local && (!online || remote.local_first);
                let id = format!("d{number}");
                remote.decisions.insert(id.clone(), (good_until, is_local));
                json!({ "decision_id": id, "engine": {
                    "model": "asr", "local": is_local, "provider": if is_local { "local" } else { "vendor" },
                } })
            }
            "media.upload_begin" => {
                let id = format!("u{number}");
                remote.uploads.push(Upload {
                    id: id.clone(),
                    sha256: text("sha256"),
                    bytes: params["bytes"].as_u64().unwrap(),
                    received: 0,
                    is_committed: false,
                    until: upload_until,
                });
                json!({ "upload_id": id })
            }
            "media.upload_append" | "media.upload_status" | "media.upload_commit" => {
                let named = text("upload_id");
                let its = remote.uploads.iter_mut().find(|its| its.id == named);
                let Some(its) = its else {
                    return gone("upload_gone");
                };
                match call.operation {
                    "media.upload_append" => {
                        let piece = call.piece.as_ref().expect("a piece");
                        assert_eq!(params["offset"], piece.offset);
                        assert!(
                            piece.offset + piece.length <= its.bytes && piece.length <= 2 << 20
                        );
                        assert_eq!(sha256(&RecordingId::new(&*piece.stored_as)), its.sha256);
                        if piece.offset > its.received || its.is_committed {
                            return gone("wrong_place");
                        }
                        its.received = its.received.max(piece.offset + piece.length);
                        json!({ "received": its.received })
                    }
                    "media.upload_status" => {
                        let state = if its.is_committed {
                            "committed"
                        } else {
                            "open"
                        };
                        json!({ "received": its.received, "state": state })
                    }
                    _ => {
                        if its.received < its.bytes {
                            return gone("incomplete");
                        }
                        its.is_committed = true;
                        json!({ "state": "committed", "mime": "audio/wav", "bytes": its.bytes, "sha256": its.sha256 })
                    }
                }
            }
            "media.submit" => {
                return self.takes_a_job(call, &params, (number, ready, end), is_wrong);
            }
            "media.status" | "media.result" | "media.cancel" => {
                let named = text("job_id");
                let its = remote.jobs.iter_mut().find(|its| its.id == named);
                let its = its.expect("a job that this computer has given");
                match call.operation {
                    "media.cancel" => {
                        count(&self.seen.cancels);
                        if its.state == State::Runs {
                            its.state = State::Cancelled;
                        }
                        json!({})
                    }
                    "media.status" => match its.state {
                        State::Runs => json!({ "status": "running" }),
                        State::HasText | State::Silent => json!({ "status": "done" }),
                        State::Failed => {
                            json!({ "status": "failed", "failure": { "code": "engine_failed", "class": "permanent" } })
                        }
                        State::Language => {
                            json!({"status":"failed", "failure": {"code":"language_not_supported", "class":"permanent", "detail":{"language":"tr"}}})
                        }
                        State::NotInstalled => {
                            json!({"status":"failed", "failure": {"code":"engine_unavailable", "class":"permanent", "detail":{"reason":"model_not_installed"}}})
                        }
                        State::Catalog => {
                            json!({"status":"failed", "failure": {"code":"engine_unavailable", "class":"transient", "detail":{"reason":"catalog_unchecked"}}})
                        }
                        State::Cancelled => json!({ "status": "cancelled" }),
                    },
                    _ if its.state == State::Runs => {
                        return refused("job_not_done", json!({ "class": "transient" }));
                    }
                    _ => {
                        let id = its.sha256.trim_start_matches('0');
                        let is_silent = its.state == State::Silent;
                        let words = if is_silent {
                            String::new()
                        } else {
                            word(&RecordingId::new(id))
                        };
                        json!({ "text": words, "no_speech": is_silent })
                    }
                }
            }
            other => panic!("nobody knows {other}"),
        };
        Outcome::Answered(answer.to_string())
    }

    fn takes_a_job(
        &mut self,
        call: &Call,
        params: &Value,
        (number, ready, end): (u64, Millis, State),
        refuses_engine: bool,
    ) -> Outcome {
        let client = params["client_job_id"].as_str().unwrap().to_owned();
        let audio = &params["input"]["audio"];
        let digest = audio["sha256"].as_str().unwrap().to_owned();
        let remote = &self.remotes[&call.computer];
        if let Some(job) = remote.jobs.iter().find(|job| job.client == client) {
            count(&self.seen.asked_twice);
            assert_eq!(job.sha256, digest, "one id for two recordings");
            return Outcome::Answered(json!({ "job_id": job.id }).to_string());
        }
        if !remote.has_money {
            return refused("spend_limit_reached", json!({ "class": "transient" }));
        }
        let decision = params["decision_id"].as_str().unwrap();
        let is_good = |(until, _): &&(Millis, bool)| *until > self.now;
        let Some(&(_, is_local)) = remote.decisions.get(decision).filter(is_good) else {
            count(&self.seen.remade);
            let detail = json!({ "class": "permanent", "routing_code": "unknown_decision" });
            return refused("routing_refused", detail);
        };
        if !remote.may_leave && !is_local {
            return gone("privacy_local_only");
        }
        let is_there = |its: &Upload| {
            audio["object_id"] == *its.id && its.is_committed && its.sha256 == digest
        };
        if !remote.uploads.iter().any(is_there) {
            return gone("unknown_object");
        }
        let id = RecordingId::new(digest.trim_start_matches('0'));
        let tap = self.submits[&(call.computer.clone(), client.clone(), decision.to_owned())];
        let attempts = self
            .said
            .get_mut(&id)
            .unwrap()
            .attempts
            .entry(tap)
            .or_default();
        let attempt = Attempt {
            computer: call.computer.clone(),
            client: client.clone(),
            is_local,
        };
        if !attempts.contains(&attempt) {
            assert!(
                attempts.len() < 2,
                "third attempt without a tap for {id}: {attempts:?}, {attempt:?}"
            );
            assert!(
                attempts.iter().all(|its| its.is_local),
                "an attempt after an online engine without a tap for {id}"
            );
            if !attempts.is_empty() {
                count(&self.seen.automatic_second_tries);
            }
            attempts.push(attempt);
        }
        if refuses_engine {
            return gone("engine_failed");
        }
        let earlier = self.remotes.values().flat_map(|its| &its.jobs);
        for job in earlier.filter(|job| job.sha256 == digest) {
            count(&self.seen.second_jobs);
            // One that has just come to its end counts as running until somebody has looked.
            assert!(
                matches!(
                    job.state,
                    State::Failed
                        | State::Language
                        | State::NotInstalled
                        | State::Catalog
                        | State::Silent
                        | State::Cancelled
                ),
                "{digest} is paid for twice: {:?}",
                job.state
            );
        }
        if is_local {
            count(&self.seen.local_jobs);
        }
        let id = format!("j{number}");
        self.remotes
            .get_mut(&call.computer)
            .unwrap()
            .jobs
            .push(RemoteJob {
                client,
                id: id.clone(),
                sha256: digest,
                state: State::Runs,
                ready,
                end,
            });
        Outcome::Answered(json!({ "job_id": id }).to_string())
    }

    // What happens

    /// Lets time pass, with each tick that the app asks for.
    fn waits(&mut self, length: Millis) {
        let end = self.now + length;
        while let Some(app) = &self.app {
            // The client library gives a call half a minute. What was answered later, nobody hears.
            let given_up = app.flights.iter().map(|(_, left)| left + 30 * SECOND).min();
            let next = app.voice.wake_at().into_iter().chain(given_up).min();
            let Some(next) = next.filter(|at| *at <= end) else {
                break;
            };
            self.passes(next.max(self.now));
            if given_up.is_some_and(|at| at <= self.now) {
                self.gives_up();
            } else {
                self.does(Event::Tick);
            }
        }
        self.passes(end);
    }

    /// The calls that have waited for too long end without an answer, whether they have arrived or not.
    fn gives_up(&mut self) {
        let now = self.now;
        let app = self.app.as_mut().unwrap();
        let is_over = |(_, left): &mut (Call, Millis)| *left + 30 * SECOND <= now;
        let calls: Vec<_> = app.flights.extract_if(.., is_over).collect();
        for (call, _) in calls {
            let number = call.number;
            if self.random.once_in(2) {
                let remote = self.remotes.get_mut(&call.computer).unwrap();
                remote.late.push(call);
            }
            self.does(Event::Ended(number, Outcome::Unknown));
        }
    }

    fn passes(&mut self, to: Millis) {
        let id = self.app.as_ref().and_then(|app| app.records.clone());
        if let Some(id) = id {
            self.said.get_mut(&id).unwrap().length += to - self.now;
            *self.disk.files.get_mut(&id).unwrap() += (to - self.now) as u64 * 32;
        }
        self.now = to;
    }

    fn field(&mut self) -> Field {
        Field::new(FIELDS[self.random.below(FIELDS.len())])
    }

    fn strip(&self, field: &Field) -> Option<Strip> {
        self.app.as_ref()?.voice.strip(field)
    }

    fn person(&mut self) {
        let Some(app) = &self.app else {
            return;
        };
        if let Some(id) = app.records.clone() {
            let event = match self.random.below(5) {
                0 => Event::CutOff(id),
                1 => Event::Discard(id),
                _ => Event::LetGo(id),
            };
            return self.taps(event);
        }
        let field = self.field();
        match self.strip(&field) {
            None if self.random.once_in(2) => {
                let id = RecordingId::new(self.number().to_string());
                let said = Said {
                    field: field.clone(),
                    began: self.now,
                    length: 0,
                    is_written: false,
                    has_ended: false,
                    had_to_stay: false,
                    is_thrown_away: false,
                    is_gone: false,
                    is_finished: false,
                    taps: 0,
                    attempts: BTreeMap::new(),
                };
                self.said.insert(id.clone(), said);
                let (fonso, computer) = (mila(), self.home.clone());
                self.does(Event::Begin {
                    id,
                    field,
                    fonso,
                    computer,
                    hints: None,
                });
            }
            None => self.writes(field),
            Some(Strip::Working(id)) if self.random.once_in(12) => self.taps(Event::Discard(id)),
            Some(Strip::Stopped { id, .. } | Strip::Failed { id, .. }) => {
                let event = if self.random.once_in(8) {
                    Event::Discard(id)
                } else {
                    Event::Use(id)
                };
                self.taps(event);
            }
            Some(_) => {}
        }
    }

    fn taps(&mut self, event: Event) {
        if let Event::Use(id) = &event {
            self.said.get_mut(id).unwrap().taps += 1;
        }
        if let Event::Discard(id) = &event {
            // The words can be on their way into the field already. Then the tap comes too late.
            let app = self.app.as_ref().unwrap();
            let mut drafts = app.drafts.values();
            if !drafts.any(|draft| draft.holds().contains(id)) {
                self.said.get_mut(id).unwrap().is_thrown_away = true;
            }
        }
        self.does(event);
    }

    /// The person types, deletes or sends.
    fn writes(&mut self, field: Field) {
        let what = self.random.below(6);
        let app = self.app.as_mut().unwrap();
        let draft = app.drafts.entry(field.clone()).or_default();
        let before = draft.holds();
        let length = draft.text.len();
        if what == 0 && length > 0 {
            let draft = app.drafts.remove(&field).unwrap();
            for id in &before {
                self.said.get_mut(id).unwrap().is_finished = true;
            }
            app.queue.push_back(Job::Send {
                field: field.clone(),
                text: draft.text,
                recordings: before,
            });
            return self.does(Event::Sent(field));
        }
        let at = self.random.below(length + 1);
        let removed = if what < 3 {
            self.random.below(length - at + 1)
        } else {
            0
        };
        let added = if what < 2 { "" } else { "ab " };
        draft.text.replace_range(at..at + removed, added);
        draft.spoken.edited(at, removed, added.len());
        let recordings = draft.holds();
        for id in before.iter().filter(|id| !recordings.contains(id)) {
            self.said.get_mut(id).unwrap().is_finished = true;
        }
        let (its, draft) = (field.clone(), draft.clone());
        app.queue.push_back(Job::Draft {
            field: its,
            draft,
            places: None,
        });
        self.does(Event::Holds { field, recordings });
    }

    fn computers(&mut self) {
        let computer = ComputerId::new(COMPUTERS[self.random.below(COMPUTERS.len())]);
        let what = self.random.below(6);
        let remote = self.remotes.get_mut(&computer).unwrap();
        match what {
            0 | 1 => {
                remote.is_here = !remote.is_here;
                let standing = if remote.is_here {
                    Standing::Here
                } else {
                    Standing::Away
                };
                self.does(Event::Computer(computer, standing));
            }
            2 => remote.has_money = !remote.has_money,
            3 => {
                remote.may_leave = !remote.may_leave;
                remote.version += 1;
            }
            4 => {
                self.home = computer;
                count(&self.seen.moved);
                self.tells_the_home();
            }
            _ => self.tells_the_home(),
        }
    }

    fn step(&mut self) {
        if self.app.is_none() {
            let length = match self.random.below(20) {
                0 => self.random.between(HOUR, 25 * HOUR),
                1..=5 => self.random.between(MINUTE, HOUR),
                _ => self.random.between(1, MINUTE),
            };
            self.now += length;
            return self.starts();
        }
        match self.random.below(100) {
            0..=29 => self.stores(),
            30..=54 => self.carries(),
            55..=59 => self.measures(),
            60..=74 => self.person(),
            75..=93 => {
                let length = match self.random.below(200) {
                    0 => self.random.between(HOUR, 20 * HOUR),
                    1..=8 => self.random.between(MINUTE, 12 * MINUTE),
                    9..=60 => self.random.between(SECOND, 10 * SECOND),
                    _ => self.random.between(1, 900),
                };
                self.waits(length);
            }
            94..=97 => self.computers(),
            _ => self.ends(),
        }
    }

    fn measures(&mut self) {
        let Some(id) = self.app.as_mut().and_then(|app| app.measures.pop()) else {
            return;
        };
        let event = match self.disk.files.get_mut(&id) {
            Some(bytes) => {
                // Give each fake file a distinct duration so an answer about one can't authorize another's upload.
                let mut length = (*bytes - 44) / 32;
                while self
                    .measured_lengths
                    .get(&length)
                    .is_some_and(|its| *its != id)
                {
                    length += 1;
                }
                self.measured_lengths.insert(length, id.clone());
                *bytes = 44 + 32 * length;
                Event::Measured {
                    bytes: *bytes,
                    sha256: sha256(&id),
                    id,
                }
            }
            None => Event::NotReadable(id),
        };
        self.does(event);
    }

    // The rules

    fn check(&self) {
        // Each word stands somewhere at most once, whatever has ended when.
        let drafts = match &self.app {
            Some(app) => &app.drafts,
            None => &self.disk.drafts,
        };
        let on_the_way = self.app.iter().flat_map(|app| &app.queue);
        let on_the_way = on_the_way.filter_map(|job| match job {
            Job::Send { text, .. } => Some(text),
            _ => None,
        });
        let texts = drafts.values().map(|draft| &draft.text);
        let sent = self.disk.sent.iter().map(|(text, _)| text);
        let all: Vec<_> = texts.chain(sent).chain(on_the_way).collect();
        for id in self.said.keys() {
            let word = word(id);
            let times: usize = all.iter().map(|text| text.matches(&word).count()).sum();
            assert!(times <= 1, "{word} stands there {times} times");
        }
        // One recording has at most one job that runs, wherever.
        let mut running = BTreeSet::new();
        for job in self.remotes.values().flat_map(|its| &its.jobs) {
            if job.state == State::Runs && job.ready > self.now {
                assert!(
                    running.insert(&job.sha256),
                    "two jobs run for {}",
                    job.sha256
                );
            }
        }
        let Some(app) = &self.app else {
            return;
        };
        if !app.queue.is_empty() {
            return;
        }
        let strips = FIELDS.map(|field| app.voice.strip(&Field::new(field)));
        for (id, said) in &self.said {
            let has_file = self.disk.files.contains_key(id);
            if has_file {
                // A write that has failed is tried again a little later, and until then the line isn't there. The file is gone
                // all the same.
                let age = self.now - said.began;
                assert!(age < DAY, "{id} is {age} old");
                assert!(
                    !said.is_thrown_away && !said.is_finished && !said.is_gone,
                    "{id} {said:?}"
                );
            }
            let counts = said.has_ended && said.is_written && said.length >= 500;
            if counts && !said.is_gone && !said.is_thrown_away && !said.is_finished {
                let of = |strip: &Strip| match strip {
                    Strip::Recording { id, .. }
                    | Strip::Working(id)
                    | Strip::Stopped { id, .. }
                    | Strip::Failed { id, .. } => id.clone(),
                };
                let mut stands = strips.iter().flatten().map(of);
                // An older one in the same field can come first.
                let is_offered = stands.any(|its| {
                    let other = &self.said[&its];
                    its == *id || other.field == said.field && other.began < said.began
                });
                let is_text = drafts.values().any(|draft| draft.holds().contains(id));
                assert!(is_offered || is_text, "{id} is lost: {said:?}");
                assert!(has_file, "{id} has no file: {said:?}");
            }
        }
    }

    /// Nothing goes wrong any more, and the person taps on everything that is offered.
    fn becomes_well(&mut self) {
        self.is_well = true;
        if self.app.is_none() {
            self.starts();
        }
        if let Some(id) = self.app.as_ref().and_then(|app| app.records.clone()) {
            self.taps(Event::LetGo(id));
        }
        for computer in COMPUTERS.map(ComputerId::new) {
            let remote = self.remotes.get_mut(&computer).unwrap();
            remote.is_here = true;
            remote.has_money = true;
            remote.has_online = true;
            for job in remote
                .jobs
                .iter_mut()
                .filter(|job| job.state == State::Runs)
            {
                (job.ready, job.end) = (self.now, State::HasText);
            }
            self.does(Event::Computer(computer, Standing::Here));
        }
        for _ in 0..60 {
            for _ in 0..40 {
                self.stores();
                self.carries();
                self.measures();
                self.waits(250);
                self.check();
            }
            for field in FIELDS.map(Field::new) {
                if let Some(Strip::Stopped { id, .. } | Strip::Failed { id, .. }) =
                    self.strip(&field)
                {
                    self.taps(Event::Use(id));
                }
            }
        }
        for _ in 0..200 {
            self.stores();
            self.carries();
            self.measures();
            self.waits(250);
        }
        for field in FIELDS.map(Field::new) {
            match self.strip(&field) {
                None => {}
                Some(Strip::Failed { failure, .. }) if failure.why == Why::StaysOnDevices => {}
                other => panic!("{field}: {other:?}"),
            }
        }
        let app = self.app.as_ref().unwrap();
        assert!(app.queue.is_empty() && app.flights.is_empty());
        // Nothing is left of what nobody needs.
        for id in self.disk.rows.keys() {
            assert!(self.disk.files.contains_key(id), "{id} has only a line");
        }
        for id in self.disk.files.keys() {
            assert!(self.disk.rows.contains_key(id), "{id} has only a file");
        }
    }
}

fn number(name: &str) -> Option<u64> {
    let number = std::env::var(name).ok()?;
    Some(number.parse().expect("a number"))
}

/// `PHONE_VOICE_CASES` asks for another number of worlds, for a longer search than fits into every test run, and `PHONE_VOICE_CASE`
/// for a single one.
#[test]
fn nothing_is_lost_paid_for_twice_or_kept_too_long() {
    struct Repeat(u64);
    impl Drop for Repeat {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("repeat this world: PHONE_VOICE_CASE={}", self.0);
            }
        }
    }
    let seen = Seen::default();
    let run = |seed| {
        let _repeat = Repeat(seed);
        let mut world = World::new(seed, &seen);
        for _ in 0..600 {
            world.step();
            world.check();
        }
        world.becomes_well();
    };
    if let Some(seed) = number("PHONE_VOICE_CASE") {
        return run(seed);
    }
    let count = number("PHONE_VOICE_CASES").unwrap_or(600);
    std::thread::scope(|scope| {
        for thread in 0..4 {
            scope.spawn(move || (thread..count).step_by(4).for_each(run));
        }
    });
    let all = [
        ("texts", &seen.texts),
        ("ends of the app", &seen.ends_of_the_app),
        ("decisions made anew", &seen.remade),
        ("cancels", &seen.cancels),
        ("jobs on the computer itself", &seen.local_jobs),
        ("jobs on a second computer", &seen.other_computer_jobs),
        ("automatic second tries", &seen.automatic_second_tries),
        (
            "uploads authorized by a local choice",
            &seen.uploads_with_local_permission,
        ),
        ("jobs asked for twice", &seen.asked_twice),
        ("jobs after one without a text", &seen.second_jobs),
        ("moves", &seen.moved),
        ("recordings of a day", &seen.too_old),
        ("failed writes", &seen.failed_writes),
    ];
    for (what, times) in all {
        let times = times.load(Ordering::Relaxed);
        eprintln!("{what}: {times}");
        assert!(times > 0, "no {what} in {count} worlds");
    }
}
