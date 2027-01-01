//! A computer in the random world: its services, by the rules that their owners have given.

use std::collections::{BTreeMap, BTreeSet};

use phone_changes::{Answer, Answers, Call, Keep, Millis, Owed, PersonIs, Tap, When, Whom};
use serde_json::{Value, json};

use crate::vault_server::{Filed, Vault};
use crate::world::card_has_heard;

/// A question as the computer has it.
#[derive(Debug)]
pub struct Question {
    pub of: Of,
    revision: u64,
    /// How many photos came with the answer.
    photos: usize,
    state: State,
    kept: Option<Option<String>>,
    thread: Vec<Value>,
}

/// Who has asked a question.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Of {
    /// A Fonso that never leaves its computer.
    AtHome,
    /// The one that moves. It takes its questions along.
    Traveller,
    /// A worker of that one. What it has asked stays where it was asked.
    ItsWorker,
}

#[derive(Debug)]
enum State {
    Open,
    Answered(String),
    WentAhead(String),
    Closed {
        resolution: &'static str,
        words: String,
    },
}

/// What a computer has done.
#[derive(Debug, Default)]
pub struct Server {
    pub questions: BTreeMap<String, Question>,
    /// The number of this computer, for the ids that it gives out.
    pub number: u32,
    asked: u32,
    /// The Fonso that moves is here.
    pub has_traveller: bool,
    /// It's just being moved away, and nothing of it can be changed.
    pub is_frozen: bool,
    /// The photos that were brought here.
    pub uploads: BTreeSet<String>,
    /// Do not disturb by the Fonso's id, or by nothing for all of them.
    pub dnd: BTreeMap<String, Option<i64>>,
    /// The Fonsos that this computer keeps asleep until it has restarted.
    pub restarts: BTreeSet<String>,
    /// The plans of its first Fonso.
    pub plan: Plans,
    /// The last move of its first Fonso to another harness.
    pub switch: Option<Switch>,
    /// How many of those there were.
    switches: u32,
    /// What was answered to each `sendId`.
    receipts: BTreeMap<String, Value>,
    /// What was answered to each command that has run, by its `request_id`.
    pub runs: BTreeMap<String, Value>,
    pub notices: BTreeMap<i64, &'static str>,
    /// Up to this moment all notices were read. A computer with an odd number is too old for that.
    read_through: Option<i64>,
    muted: BTreeSet<i64>,
    pub mutes: BTreeSet<i64>,
    pub rooms: BTreeMap<String, u64>,
    /// The refused posts that the person has settled.
    settled: BTreeSet<String>,
    /// The keys for alerts that the phone has said it has.
    pub phone_has: Vec<String>,
    /// The key of the phone that it has named.
    pub seals_to: Option<String>,
    /// Where the person is, as it was told last.
    pub person: Option<PersonIs>,
    pub vault: Vault,
    /// The cards whose permission a vault gives. For all others the approvals take everything.
    pub cards: BTreeMap<String, Filed>,
    /// The time of day.
    pub now: Millis,
}

/// The plans of a Fonso.
#[derive(Debug, Default)]
pub struct Plans {
    /// The one that waits, by its number, and when it's taken over.
    pub waits: Option<(u64, &'static str)>,
    /// The last one that was taken over.
    applied: u64,
    last: u64,
}

impl Plans {
    /// The Fonso gets another plan.
    pub fn another(&mut self) {
        self.last += 1;
        self.waits = Some((self.last, "free_points"));
    }

    /// The Fonso takes over what waits.
    pub fn is_applied(&mut self) {
        if let Some((generation, _)) = self.waits.take() {
            self.applied = generation;
        }
    }

    pub fn number(&self) -> u64 {
        self.waits
            .map_or(self.applied, |(generation, _)| generation)
    }
}

/// A move to another harness.
#[derive(Debug)]
pub struct Switch {
    pub id: String,
    model: String,
    state: &'static str,
    cancellable: bool,
    is_cancelled: bool,
}

impl Switch {
    /// It gets further.
    pub fn goes_on(&mut self) {
        (self.state, self.cancellable) = match (self.state, self.cancellable) {
            ("running", true) if self.is_cancelled => ("aborted", false),
            ("running", true) => ("running", false),
            ("running", false) if self.is_cancelled => ("aborted", false),
            ("running", false) => ("done", false),
            (state, _) => (state, false),
        };
    }

    pub fn is_over(&self) -> bool {
        matches!(self.state, "done" | "aborted")
    }

    fn json(&self) -> Value {
        let mut json = json!({"switchId": self.id, "agentId": FONSOS[0], "state": self.state,
            "cancellable": self.cancellable, "steps": [], "step": "hold",
            "to": {"harness": "pi", "model": {"provider": "anthropic", "model": self.model}}});
        if self.is_cancelled {
            json["stopped"] = json!({"code": "cancelled"});
        }
        json
    }
}

const FONSOS: [&str; 2] = ["agent_1", "agent_2"];

/// The Fonso that moves from one computer to another.
pub const TRAVELLER: &str = "agent_3";

impl Question {
    fn json(&self, id: &str) -> Value {
        let mut json = json!({"requestID": id, "question": "Now?", "askedAt": 1,
            "revision": self.revision, "thread": self.thread});
        match &self.state {
            State::Open => {}
            State::Answered(words) => {
                json["answeredAt"] = 2.into();
                json["answer"] = words.as_str().into();
                json["answerAttachments"] = vec![json!({}); self.photos].into();
            }
            State::WentAhead(words) => {
                json["autoProceededAt"] = 2.into();
                json["answer"] = words.as_str().into();
            }
            State::Closed { resolution, words } => {
                json["canceledAt"] = 2.into();
                json["resolution"] = (*resolution).into();
                json["answer"] = words.as_str().into();
            }
        }
        if let Some(note) = &self.kept {
            json["kept_for_later"] = json!({"at_ms": 1});
            if let Some(note) = note {
                json["kept_for_later"]["note"] = note.as_str().into();
            }
        }
        json
    }

    fn is_open(&self) -> bool {
        matches!(self.state, State::Open)
    }
}

/// What other people and the Fonsos do with a question.
#[derive(Clone, Copy, Debug)]
pub enum Meddling {
    Answer,
    Silence,
    Change,
    Withdraw,
    Dismiss,
    /// It's deleted without a trace.
    Delete,
}

impl Server {
    /// The questions that are open, with their versions. There are always three, and a new one comes for each that is
    /// over.
    pub fn open(&mut self) -> Vec<(String, u64)> {
        self.ask();
        let open = self.questions.iter().filter(|(_, it)| it.is_open());
        open.map(|(id, it)| (id.clone(), it.revision)).collect()
    }

    fn ask(&mut self) {
        while self.questions.values().filter(|it| it.is_open()).count() < 3 {
            self.asked += 1;
            let id = format!("ask-{}-{}", self.number, self.asked);
            let of = match self.asked % 5 {
                0..3 if self.has_traveller => Of::Traveller,
                3 if self.has_traveller => Of::ItsWorker,
                _ => Of::AtHome,
            };
            let question = Question {
                of,
                photos: 0,
                revision: 1,
                state: State::Open,
                kept: None,
                thread: Vec::new(),
            };
            self.questions.insert(id, question);
        }
    }

    pub fn meddle(&mut self, id: &str, meddling: Meddling, words: &str) {
        let Some(question) = self.questions.get_mut(id).filter(|it| it.is_open()) else {
            return;
        };
        let words = words.to_owned();
        question.state = match meddling {
            Meddling::Delete => {
                self.questions.remove(id);
                return;
            }
            Meddling::Answer => State::Answered(words),
            Meddling::Silence => State::WentAhead(words),
            Meddling::Withdraw => State::Closed {
                resolution: "withdrawn",
                words,
            },
            Meddling::Dismiss => State::Closed {
                resolution: "dismissed",
                words,
            },
            Meddling::Change => {
                question.revision += 1;
                return;
            }
        };
    }

    /// Does what a call says, and answers it.
    pub fn serve(&mut self, call: &Call) -> Answer {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let text = |name: &str| params[name].as_str().unwrap_or_default().to_owned();
        let refuse = |code: &str| Answer::Refused {
            code: code.to_owned(),
            detail: None,
            message: None,
        };
        let id = match call.operation {
            "ask.keep_for_later" => text("id"),
            _ => text("requestID"),
        };
        let of = self.questions.get(&id).map(|question| question.of);
        let is_frozen = self.is_frozen && of == Some(Of::Traveller);
        if is_frozen && call.operation != "ask.get" {
            return refuse("agent_move_frozen");
        }
        if params["scope"]["agent_id"] == TRAVELLER {
            if !self.has_traveller {
                return refuse("agent_move_released");
            } else if self.is_frozen {
                return refuse("agent_move_frozen");
            }
        }
        let is_answered = |it: &Question| matches!(it.state, State::Answered(_));
        let is_new = !self.questions.get(&id).is_some_and(is_answered);
        let photos = params["attachments"].as_array().into_iter().flatten();
        let is_there = |photo: &Value| {
            let id = photo["attachment_id"].as_str().expect("an id");
            self.uploads.contains(id)
        };
        // The same answer again is known, whatever has become of its photos.
        if of.is_some() && is_new && !photos.clone().all(is_there) {
            return refuse("attachment_expired");
        }
        let body = match call.operation {
            "ask.persist_answer" => self.answer(&id, &params),
            "ask.resolve_user_ask_checked" => self.dismiss(&id, &params),
            "ask.keep_for_later" => {
                let Some(question) = self.questions.get_mut(&id) else {
                    return refuse("ask_not_found");
                };
                if !question.is_open() {
                    return refuse("ask_not_open");
                }
                question.kept = match params.get("note") {
                    Some(Value::Null) => None,
                    note => Some(note.and_then(Value::as_str).map(Into::into)),
                };
                json!({"id": id})
            }
            "ask.request_clarification" => {
                let Some(question) = self.questions.get_mut(&id) else {
                    return refuse("ask_not_found");
                };
                if !question.is_open() {
                    return refuse("ask_not_open");
                }
                question
                    .thread
                    .push(json!({"who": "user", "atMs": params["atMs"],
                    "text": params["requestText"]}));
                json!({"requestID": id, "thread": question.thread})
            }
            "ask.get" => match self.questions.get(&id) {
                Some(question) => question.json(&id),
                None => Value::Null,
            },
            "session.stop" => json!({"runId": params["runId"], "state": "stopped"}),
            "dnd.set" | "dnd.clear" => {
                let id = params["scope"]["agent_id"].as_str().unwrap_or_default();
                let sleeps = params["scope"]["kind"] == "agent_move";
                let whom = if sleeps { asleep(id) } else { id.to_owned() };
                if call.operation == "dnd.set" {
                    self.dnd.insert(whom, params["until_ms"].as_i64());
                } else {
                    self.dnd.remove(&whom);
                    if sleeps {
                        self.restarts.remove(id);
                    }
                }
                json!({"ok": true})
            }
            "fleet.status" => self.fleet(),
            "runner_head.flush" => {
                let number = params["pending_generation"].as_u64();
                let Some((generation, mode)) = &mut self.plan.waits else {
                    return refuse("pending_changed");
                };
                if Some(*generation) != number {
                    return refuse("pending_changed");
                }
                *mode = if params["when"] == "now" {
                    "now"
                } else {
                    "next_view"
                };
                if self.plan.last.is_multiple_of(2) {
                    // The computer gives the same plan another number.
                    self.plan.last += 1;
                    *generation = self.plan.last;
                }
                json!({"agent_id": params["agent_id"], "outcome": "accepted"})
            }
            "runner_head.pending_changes" => match self.plan.waits {
                Some((generation, mode)) => json!({"agent_id": params["agent_id"], "pending": true,
                    "generation": generation, "apply_mode": mode, "applied_generation": self.plan.applied}),
                None => json!({"agent_id": params["agent_id"], "pending": false,
                    "applied_generation": self.plan.applied}),
            },
            "agent.switch_status" => json!({"switch": self.switch.as_ref().map(Switch::json)}),
            "agent.switch_harness" => {
                if self.switch.as_ref().is_some_and(|switch| !switch.is_over()) {
                    return refuse("switch_in_progress");
                }
                let model = params["model"]["model"].as_str().expect("a model");
                self.switches += 1;
                let id = format!("switch-{}-{}", self.number, self.switches);
                self.switch = Some(Switch {
                    id: id.clone(),
                    model: model.to_owned(),
                    state: "running",
                    cancellable: true,
                    is_cancelled: false,
                });
                json!({"switchId": id})
            }
            "agent.switch_harness_cancel" => {
                let id = text("switchId");
                match self.switch.as_mut().filter(|switch| switch.id == id) {
                    Some(switch) if switch.cancellable => {
                        switch.is_cancelled = true;
                        switch.cancellable = false;
                        json!({"switch": switch.json()})
                    }
                    _ => return refuse("switch_not_cancellable"),
                }
            }
            "rooms.create" | "rooms.invite" | "rooms.remove" | "rooms.leave" | "rooms.adjourn"
            | "rooms.signal" => {
                let send = text("sendId");
                let receipt = json!({"roomId": "rm_1", "eventId": send, "state": "committed"});
                self.receipts.entry(send).or_insert(receipt).clone()
            }
            "commands.run" => {
                let number = self.runs.len();
                let answer =
                    json!({"outcome": "applied", "facts": [{"label": "Run", "value": number}]});
                (self.runs.entry(text("request_id")).or_insert(answer)).clone()
            }
            "permissions.revoke" => json!({"outcome": "revoked"}),
            "fleet.record_publish" => json!({"records": []}),
            "feature.tap" | "feature.checked" => json!(["done"]),
            "usage.use_saved_reset" => json!({"outcome": "reset", "person_id": params["person_id"],
                "request_id": params["request_id"]}),
            "secret.approve" | "access.approve" => {
                let is_access = call.operation == "access.approve";
                self.vault.approve(is_access, &params, self.now)
            }
            "consent.answer" => match self.cards.get_mut(&text("elicitationId")) {
                Some(card) => return card.answer(&call.params, self.now),
                None => json!({"ok": true}),
            },
            "notice.unmute" => {
                let mute = params["muteId"].as_i64().expect("a number");
                self.mutes.remove(&mute);
                json!({"muteId": mute})
            }
            "notice.read" if params.get("throughMs").is_some() => {
                if self.knows_only_numbers() {
                    return refuse("notice.not_found");
                }
                let through = params["throughMs"].as_i64().expect("a number");
                self.read_through = self.read_through.max(Some(through));
                json!({"throughMs": through, "readCount": 1})
            }
            "notice.read" | "notice.dismiss" | "notice.mute" => {
                let notice = params["noticeId"].as_i64().expect("a number");
                match call.operation {
                    "notice.read" => {
                        self.notices.entry(notice).or_insert("read");
                    }
                    "notice.dismiss" => {
                        self.notices.insert(notice, "dismissed");
                    }
                    _ => {
                        self.muted.insert(notice);
                    }
                }
                json!({"id": notice})
            }
            "rooms.dismiss_rejected" => {
                self.settled.insert(text("sendId"));
                json!({"dismissed": true})
            }
            "push.sender_key_ack" => {
                let ids = params["keyIds"].as_array().expect("a list").iter();
                self.phone_has = ids.map(|id| id.as_str().expect("an id").into()).collect();
                self.seals_to = params["sealKey"].as_str().map(String::from);
                json!({"sealWith": self.phone_has[0]})
            }
            "presence.report" => {
                let chat_of = params["focus"][0].as_str().map(String::from);
                let person = Some(PersonIs::InFront { chat_of });
                // Only after a new start of the app nothing waits for what still runs from before.
                let is_older = |(core, number)| {
                    word(&self.person).is_some_and(|(its, last)| its == core && last >= number)
                };
                assert!(
                    !word(&person).is_some_and(is_older),
                    "an older word is the last"
                );
                self.person = person;
                json!({"device_id": "phone:1", "expires_at_ms": self.now + 120_000})
            }
            "rooms.mark_read" => {
                let through = params["throughSeq"].as_u64().expect("a number");
                let read = self.rooms.entry(text("roomId")).or_default();
                *read = through.max(*read);
                json!({"readSeq": *read})
            }
            operation => panic!("no service has {operation}"),
        };
        Answer::Body(json!({ "result": body }).to_string().into_bytes())
    }

    fn answer(&mut self, id: &str, params: &Value) -> Value {
        let Some(question) = self.questions.get_mut(id) else {
            return json!({"ok": false, "code": "not_found"});
        };
        let photos = params["attachments"].as_array().map_or(0, Vec::len);
        let words = params["answer"].as_str().expect("words").trim();
        let code = match &question.state {
            State::Answered(theirs) if theirs == words && question.photos == photos => {
                return json!({"ok": true, "alreadyAnswered": true, "request": question.json(id)});
            }
            State::Answered(_) | State::WentAhead(_) => "conflict",
            State::Closed { .. } => "canceled",
            State::Open if params["expectedRevision"] != question.revision => "ask_revised",
            State::Open => {
                question.state = State::Answered(words.to_owned());
                question.photos = photos;
                return json!({"ok": true, "alreadyAnswered": false, "request": question.json(id)});
            }
        };
        json!({"ok": false, "code": code, "request": question.json(id)})
    }

    fn dismiss(&mut self, id: &str, params: &Value) -> Value {
        let Some(question) = self.questions.get_mut(id) else {
            return json!({"ok": false, "code": "not_found"});
        };
        let code = match &question.state {
            State::Answered(_) => "already_answered",
            State::WentAhead(_) | State::Closed { .. } => "already_resolved",
            State::Open if params["expectedRevision"] != question.revision => "ask_revised",
            State::Open => {
                question.state = State::Closed {
                    resolution: "dismissed",
                    words: params["resolution"].as_str().unwrap_or_default().to_owned(),
                };
                return json!({"ok": true, "request": question.json(id)});
            }
        };
        json!({"ok": false, "code": code, "request": question.json(id)})
    }

    fn fleet(&self) -> Value {
        let row = |id: &&str| {
            let mut layers = Vec::new();
            for (whom, layer) in [("", "user_fleet"), (*id, "user_agent")] {
                match self.dnd.get(whom) {
                    Some(Some(until)) => layers.push(json!({"layer": layer, "until_ms": until})),
                    Some(None) => layers.push(json!({"layer": layer})),
                    None => {}
                }
            }
            let mut claims = Vec::new();
            if let Some(until) = self.dnd.get(&asleep(id)) {
                claims.push(json!({"claim": "person", "until_ms": until}));
            }
            if self.restarts.contains(*id) {
                claims.push(json!({"claim": "restart", "until_ms": 1}));
            }
            if !claims.is_empty() {
                layers.push(json!({"layer": "move_hold", "held_by": claims}));
            }
            let mut row = json!({"agentId": id, "activity": "idle"});
            if !layers.is_empty() {
                row["dnd_layers"] = layers.into();
            }
            row
        };
        let traveller = self.has_traveller.then_some(&TRAVELLER);
        json!({"agents": FONSOS.iter().chain(traveller).map(row).collect::<Vec<_>>(), "token": "t", "unchanged": false})
    }

    /// Whether things are as this tap wants them. `ran` is how often it was done, for the kinds that leave no trace.
    pub fn is_as_wished(&self, tap: &Tap, send: &str, ran: usize) -> bool {
        match tap {
            Tap::Answer(tap) => {
                let Answers::One(words) = &tap.answer else {
                    panic!("no forms here");
                };
                let Some(question) = self.questions.get(&tap.question) else {
                    return false;
                };
                question.photos == tap.photos.len()
                    && matches!(&question.state,
                        State::Answered(theirs) | State::WentAhead(theirs) if theirs == words.as_str())
            }
            Tap::Clarify(tap) => self.lines(&tap.question, tap.text.as_str()) > 0,
            Tap::KeepForLater(tap) => match (
                &tap.keep,
                self.questions.get(&tap.question).map(|it| &it.kept),
            ) {
                (Keep::No, Some(None)) => true,
                (Keep::Yes(note), Some(Some(theirs))) => {
                    note.as_ref().map(|note| note.as_str()) == theirs.as_deref()
                }
                _ => false,
            },
            Tap::Dismiss(tap) => match self.questions.get(&tap.question).map(|it| &it.state) {
                Some(State::Closed {
                    resolution: "dismissed",
                    words,
                }) => tap.words.as_ref().is_none_or(|ours| ours.as_str() == words),
                _ => false,
            },
            Tap::SetDnd(tap) => self.dnd.get(&whom(&tap.whom)) == Some(&tap.until),
            Tap::ClearDnd(tap) => {
                let is_restarting =
                    matches!(&tap.whom, Whom::Asleep(id) if self.restarts.contains(id));
                !self.dnd.contains_key(&whom(&tap.whom)) && !is_restarting
            }
            Tap::ApplyPlan(tap) => match self.plan.waits {
                Some((generation, mode)) => {
                    let wished = match tap.when {
                        When::Now => "now",
                        When::NextReduction => "next_view",
                    };
                    generation >= tap.generation && mode == wished
                }
                None => self.plan.applied >= tap.generation,
            },
            Tap::StartMove(tap) => {
                (self.switch.as_ref()).is_some_and(|switch| switch.model == tap.model.model)
            }
            Tap::StopMove(tap) => (self.switch.as_ref())
                .is_some_and(|switch| switch.id == tap.switch && switch.is_cancelled),
            Tap::CreateRoom(_)
            | Tap::Invite(_)
            | Tap::Remove(_)
            | Tap::Leave(_)
            | Tap::EndRoom(_)
            | Tap::AgreeToPost(_) => self.receipts.contains_key(send),
            Tap::Stop(_)
            | Tap::RunCommand(_)
            | Tap::Approve(_)
            | Tap::Revoke(_)
            | Tap::PublishPermission(_)
            | Tap::OfAFeature(_)
            | Tap::UseSavedReset(_) => ran > 0,
            Tap::OpenAgain(_) | Tap::ParkClosed(_) => false,
            Tap::Unmute(tap) => !self.mutes.contains(&tap.mute),
        }
    }

    /// The Fonso moves to another computer, with everything that belongs to it.
    pub fn hands_over(&mut self, to: &mut Self) {
        self.is_frozen = false;
        self.has_traveller = false;
        to.has_traveller = true;
        let moves = |_: &String, question: &mut Question| question.of == Of::Traveller;
        to.questions.extend(self.questions.extract_if(.., moves));
        if let Some(until) = self.dnd.remove(TRAVELLER) {
            to.dnd.insert(TRAVELLER.into(), until);
        }
        if let Some(until) = self.dnd.remove(&asleep(TRAVELLER)) {
            to.dnd.insert(asleep(TRAVELLER), until);
        }
    }

    /// How often these words stand in the thread of a question.
    pub fn lines(&self, question: &str, words: &str) -> usize {
        let question = self.questions.get(question);
        let thread = question.into_iter().flat_map(|question| &question.thread);
        thread.filter(|line| line["text"] == words).count()
    }

    /// It knows only the numbers of notices, and no moment.
    pub fn knows_only_numbers(&self) -> bool {
        self.number % 2 == 1
    }

    pub fn has(&self, owed: &Owed) -> bool {
        match owed {
            Owed::NoticeRead { notice } => self.notices.contains_key(notice),
            Owed::NoticesRead(all) => {
                let is_read = |notice: &i64| self.notices.contains_key(notice);
                self.read_through.is_some_and(|read| read >= all.through)
                    || all.unread.iter().all(is_read)
            }
            Owed::NoticeDismissed { notice } => self.notices.get(notice) == Some(&"dismissed"),
            Owed::NoticeMuted { notice, .. } => self.muted.contains(notice),
            Owed::RoomRead { room, through } => {
                self.rooms.get(room).is_some_and(|read| read >= through)
            }
            Owed::PostSettled { post, .. } => self.settled.contains(post),
            Owed::CardAllowed { .. } => card_has_heard(&self.cards, owed, self.now),
            Owed::SenderKeys { ids, seal_key, .. } => {
                self.phone_has == *ids && self.seals_to == *seal_key
            }
            Owed::Here { person } => self.person.as_ref() == Some(person),
        }
    }
}

/// Which core has said this word, and its number there.
fn word(person: &Option<PersonIs>) -> Option<(u64, u64)> {
    let Some(PersonIs::InFront { chat_of }) = person else {
        return None;
    };
    let (core, number) = chat_of.as_ref()?.strip_prefix("agent-")?.split_once('-')?;
    Some((core.parse().ok()?, number.parse().ok()?))
}

/// The name under which a Fonso's sleep is kept here.
fn asleep(id: &str) -> String {
    format!("{id} sleeps")
}

fn whom(whom: &Whom) -> String {
    match whom {
        Whom::All => String::new(),
        Whom::Fonso(id) => id.clone(),
        Whom::Asleep(id) => asleep(id),
    }
}

/// One of the Fonsos of every computer.
pub fn fonso(number: usize) -> String {
    FONSOS[number % FONSOS.len()].to_owned()
}
