//! Commands with "/": the service that has them, what the client library writes down about each run, and a person who runs them.
//!
//! The service keeps its answer under the id of a run, so that a repeated run gets the same one again, and it counts what it has really done. **What the pages
//! say about a run is held against that after every step.** Each command is offered with an id of its own, so the page's word about a
//! command is always about one press.

use std::collections::{BTreeMap, BTreeSet};

use cortexkit_fed_client::{ClientStore as _, PeerEpoch, UnrecordedSettlement};
use fed_core::frame::{CallFrameKind, EffectRef};
use phone_chat::Number;
use phone_core::phone_approval::Checked;
use phone_core::phone_changes::Answer as Said;
use phone_core::phone_commands::{Card, How, HowPressed, Notice, PreviewState, WhyNothing};
use phone_core::{
    Answer, Call, ChangeEnd, ChangeNumber, ChatReport, CommandId, CommandsFacts, Kind,
    LibraryStore, Millis, OnCommands, PageInput, PageNumber, Report, SessionId, UnknownCause,
};
use phone_store::public_key;
use serde_json::{Value, json};

use crate::asked::refused;
use crate::support::{MINUTE, SECOND};
use crate::truth::{At, key_of};
use crate::world::{Happening, World};

/// The service with the commands of a computer.
#[derive(Default)]
struct Service {
    /// The Fonsos work, and that changes what a preview says.
    work: u64,
    /// How often it has been started. A preview of an earlier process is worth nothing.
    process: u32,
    /// What was answered to each run, by its id.
    answers: BTreeMap<String, Value>,
    /// The runs that wait for an approval: until when, and the word that they end with.
    waiting: BTreeMap<String, (Millis, &'static str)>,
    /// What each run has done, by its id.
    ran: Vec<String>,
}

/// One send of a run, as the client library knows it.
struct Sent {
    at: At,
    effect: EffectRef,
    request: String,
    /// The process of the app that has sent it.
    process: u32,
    has_arrived: bool,
    /// What the service has said to this send.
    answer: Option<Said>,
    is_settled: bool,
}

/// A press on "Run".
pub struct Press {
    command: String,
    card: Card,
    held: bool,
    /// The parameters of its run, once it has left, and the process of the app that has sent it.
    pub run: Option<(Value, u32)>,
}

/// The most that a page has said about a command. It has to stay true.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Claim {
    HasRun,
    HasNotRun,
    NobodyKnows,
}

#[derive(Default)]
pub struct Slash {
    /// The computers have commands.
    pub is_open: bool,
    /// Nobody ever answers this operation.
    pub silent: Option<&'static str>,
    /// What each run ends with, if it isn't left to chance.
    pub ends_with: Option<&'static str>,
    /// So long after the beginning of a session the library asks what became of old sends, if it isn't left to chance.
    pub asks_after: Option<Millis>,
    /// The library never finds out what became of a send whose answer was lost.
    pub finds_out_nothing: bool,
    services: BTreeMap<At, Service>,
    sent: Vec<Sent>,
    /// The sends that a driver of the present process still waits for.
    out: BTreeMap<ChangeNumber, usize>,
    pub presses: BTreeMap<CommandId, Press>,
    offered: u32,
    /// The processes of the app so far.
    process: u32,
    /// The commands whose check the person has passed, and when the phone was locked last.
    checked: BTreeSet<String>,
    pub claims: BTreeMap<String, Claim>,
    /// The storage was full for this core at some time. Then a run can stay in it whose end was seen, and the next core finds the end once more.
    pub was_full: bool,
    /// Everything that was asked for, by its operation.
    pub asked: Vec<(&'static str, Value)>,
    /// Magic Context's section about the summary.
    pub section: Value,
    watches: BTreeMap<u64, (SessionId, Value)>,
    pub seen: BTreeSet<&'static str>,
}

/// The command with this number. Every fourth one is of the same kind.
fn entry(number: u32) -> Value {
    let effects = match number % 4 {
        0 | 1 => json!(["reversible"]),
        2 => json!(["context_change"]),
        _ => json!(["destroys"]),
    };
    json!({"module": "garden", "command": {
        "id": format!("c{number}"), "title": format!("Command {number}"), "summary": "Does something.",
        "subject": "session", "args": [{"key": "beds", "kind": "number", "label": "Beds", "default": 3}],
        "effects": effects, "run": {}}})
}

fn is_approved_there(command: &str) -> bool {
    let number: Option<u32> = command.strip_prefix('c').and_then(|its| its.parse().ok());
    number.is_some_and(|number| number % 4 == 3)
}

const RUNS: [&str; 3] = ["applied", "scheduled", "started"];

impl Service {
    fn version(&self, params: &Value) -> String {
        let id = params["id"].as_str().expect("an id");
        format!("{}/{id}/{}/{}", self.process, params["args"], self.work)
    }

    /// What it says to a run. `None` while the person at the computer has to approve it.
    fn run(
        &mut self,
        params: &Value,
        word: &'static str,
        now: Millis,
        until: Millis,
    ) -> Option<Said> {
        let request = params["request_id"].as_str().expect("an id").to_owned();
        self.decides(now);
        if let Some(answer) = self.answers.get(&request) {
            return Some(answered(answer));
        }
        if self.waiting.contains_key(&request) {
            return Some(refused("unavailable"));
        }
        if params["preview_version"] != self.version(params) {
            return Some(self.ends(request, "preview_stale"));
        }
        if is_approved_there(params["id"].as_str().expect("an id")) {
            self.waiting.insert(request, (until, word));
            return None;
        }
        Some(self.ends(request, word))
    }

    fn ends(&mut self, request: String, word: &str) -> Said {
        if RUNS.contains(&word) {
            self.ran.push(request.clone());
        }
        let answer = json!({ "outcome": word });
        self.answers.insert(request, answer.clone());
        answered(&answer)
    }

    /// The person at the computer has decided about whatever is old enough.
    fn decides(&mut self, now: Millis) {
        let due: Vec<_> = (self.waiting.extract_if(.., |_, (until, _)| *until <= now)).collect();
        for (request, (_, word)) in due {
            self.ends(request, word);
        }
    }

    fn restarts(&mut self) {
        self.process += 1;
        for (request, _) in std::mem::take(&mut self.waiting) {
            self.ends(request, "approval_unavailable");
        }
    }
}

fn answered(body: &Value) -> Said {
    Said::Body(json!({ "result": body }).to_string().into_bytes())
}

fn params_of(call: &Call) -> Value {
    serde_json::from_str(&call.params).expect("it's JSON")
}

impl Slash {
    fn service(&mut self, at: At) -> &mut Service {
        self.services.entry(at).or_default()
    }

    /// How often the runs of this command have done something.
    pub fn count(&self, command: &str) -> usize {
        let presses = self
            .presses
            .iter()
            .filter(|(_, press)| press.command == command);
        let ids: Vec<String> = presses.map(|(id, _)| format!("{id:016x}")).collect();
        let ran = self.services.values().flat_map(|service| &service.ran);
        ran.filter(|request| ids.contains(request)).count()
    }

    fn was_pressed(&self, command: &str) -> bool {
        self.presses.values().any(|press| press.command == command)
    }

    /// Every run, as the computers and the library know it, for a test that has failed.
    pub fn tells(&self) -> String {
        let sent = self.sent.iter().map(|sent| {
            let Sent {
                request,
                process,
                has_arrived,
                answer,
                is_settled,
                ..
            } = sent;
            format!("{request} of {process}: {has_arrived} {is_settled} {answer:?}\n")
        });
        let services = self.services.values();
        let ran: Vec<_> = services.map(|its| (&its.ran, &its.waiting)).collect();
        format!("{}{ran:?} {:?}", sent.collect::<String>(), self.claims)
    }

    /// The Fonsos of this computer have worked.
    pub fn works(&mut self, at: At) {
        self.service(at).work += 1;
    }

    pub fn restarts(&mut self, at: At) {
        self.service(at).restarts();
    }

    pub fn saw(&mut self, what: &'static str) {
        self.seen.insert(what);
    }
}

impl World {
    // The service

    /// The answer to a question about a chat or its commands. The outer `None` is a question for somebody else, and the inner one stands
    /// for a service that says nothing.
    pub fn serves_commands(&mut self, at: At, call: &Call) -> Option<Option<Said>> {
        let is_its = |its: &&&str| **its == call.operation;
        let all = [
            "session.details",
            "commands.list",
            "commands.preview",
            "session_data.read",
        ];
        let operation = *all.iter().find(is_its)?;
        let params = params_of(call);
        self.slash.asked.push((operation, params.clone()));
        if self.slash.silent == Some(operation) {
            return Some(None);
        }
        Some(Some(match operation {
            "session.details" => self.tells_the_details(at, call, &params),
            "commands.list" => {
                let first = self.slash.offered;
                self.slash.offered += 8;
                let mut commands: Vec<Value> = (first..first + 8).map(entry).collect();
                if self.slash.section != Value::Null {
                    commands.push(json!({"module": "magic-context", "command": {
                        "id": "wrapup", "title": "Summarize the history", "summary": "Makes it shorter.",
                        "subject": "session", "args": [], "effects": ["reversible"], "run": {}}}));
                }
                answered(&json!({ "commands": commands }))
            }
            "commands.preview" => {
                let service = self.slash.service(at);
                let (version, work) = (service.version(&params), service.work);
                answered(&json!({"version": version, "available": true, "facts": [
                    {"label": "Beds", "value": params["args"].get("beds").unwrap_or(&json!(3))},
                    {"label": "Work", "value": work}]}))
            }
            _ => answered(
                &json!({"section": "summarizer", "row": {"summarizer": self.slash.section}}),
            ),
        }))
    }

    /// What the files have to know and what the commands are about stand in one answer.
    fn tells_the_details(&mut self, at: At, call: &Call, params: &Value) -> Said {
        let views = &self.writer.views.chats;
        let is_of_the_writer =
            (views.iter()).any(|chat| params["session"] == *chat.address.session);
        let mut said = match is_of_the_writer {
            true => match self.runs_in_a_chat(at, call, &[]) {
                Said::Body(body) => serde_json::from_slice(&body).expect("it's JSON"),
                refused => return refused,
            },
            false if self.slash.is_open => json!({"result": {}}),
            false => return refused("session_on_other_machine"),
        };
        if self.slash.is_open && params["commandSubject"] == true {
            said["result"]["subject"] = json!({"runner": "a runner that the app doesn't know",
                "harness": params["harness"], "session": params["session"]});
        }
        Said::Body(said.to_string().into_bytes())
    }

    // The client library

    /// A run leaves the phone. The library writes it down first.
    pub fn a_run_leaves(&mut self, number: ChangeNumber, at: At, call: &Call) {
        if call.operation != "commands.run" {
            return;
        }
        let params = params_of(call);
        let request = params["request_id"].as_str().expect("an id").to_owned();
        let id = CommandId::from_str_radix(&request, 16).expect("the number of the press");
        let process = self.slash.process;
        let press = self.slash.presses.get_mut(&id);
        let press = press.expect("nothing runs without a press");
        match &press.run {
            Some((before, its)) => {
                assert_eq!(*before, params, "the same request, or it's another run");
                assert_eq!(*its, process, "a new start has sent a run once more");
                self.slash.seen.insert("a run that was repeated");
            }
            None => {
                // What runs is what the preview on the screen has shown.
                assert_eq!(press.command, params["id"].as_str().expect("an id"));
                let shown = press.card.preview.shown.as_ref().expect("a preview");
                let version = params["preview_version"].as_str().expect("a version");
                let work = shown.facts[1].text.as_deref();
                assert_eq!(
                    version.rsplit('/').next(),
                    work,
                    "it has said something else"
                );
                let HowPressed {
                    is_held,
                    is_checked,
                } = press.card.run.expect("there was a button").press;
                assert!(press.held || !is_held, "nobody has held it");
                let command = press.command.clone();
                press.run = Some((params, process));
                assert!(
                    !is_checked || self.slash.checked.contains(&command),
                    "nobody was checked, or the phone was locked since"
                );
            }
        }
        let Some(library) = self
            .net
            .library()
            .filter(|_| self.living_session(at).is_some())
        else {
            return;
        };
        let effect = EffectRef {
            incarnation: library.local_identity().expect("it's open").incarnation,
            seq: library.next_sequence().expect("it can be written"),
        };
        let key = public_key(&key_of(at).as_str().into()).expect("a key");
        let peer = PeerEpoch {
            fingerprint: key.fingerprint(),
            incarnation: "its incarnation".into(),
            ledger_epoch: "epoch".into(),
        };
        let written = library.record_intent(&peer, &effect, call.service, call.operation);
        written.expect("it can be written");
        self.slash.out.insert(number, self.slash.sent.len());
        self.slash.sent.push(Sent {
            at,
            effect,
            request,
            process,
            has_arrived: false,
            answer: None,
            is_settled: false,
        });
    }

    /// The service hears a run. `None` while it waits for an approval, and then [`Self::is_approved`] has the answer.
    pub fn a_run_arrives(&mut self, number: ChangeNumber, at: At, call: &Call) -> Option<Said> {
        let params = params_of(call);
        let now = self.now();
        let words = [
            "applied",
            "applied",
            "scheduled",
            "started",
            "not_ready",
            "of_the_future",
        ];
        let after_an_approval = ["applied", "approval_declined", "approval_expired"];
        let is_approved = is_approved_there(params["id"].as_str().expect("an id"));
        let word = match self.slash.ends_with {
            Some(word) => word,
            None if is_approved => self.random.one_of(&after_an_approval),
            None => self.random.one_of(&words),
        };
        let until = now + self.random.between(0, 5 * MINUTE);
        let is_busy = self.slash.ends_with.is_none() && self.random.once_in(12);
        let answer = match is_busy {
            // It keeps nothing under the id then.
            true => Some(refused("unavailable")),
            false => self.slash.service(at).run(&params, word, now, until),
        };
        if let Some(place) = self.slash.out.get(&number) {
            let sent = &mut self.slash.sent[*place];
            sent.has_arrived = true;
            sent.answer.clone_from(&answer);
        }
        if answer.is_none() {
            self.slash.saw("an approval");
            self.put(until, Happening::Approved(number));
        }
        self.check_that_each_press_ran_once();
        answer
    }

    /// The person at the computer has decided about the run that this change waits for.
    pub fn is_approved(&mut self, number: ChangeNumber) -> Option<Said> {
        let place = *self.slash.out.get(&number)?;
        let now = self.now();
        let Sent { at, request, .. } = &self.slash.sent[place];
        let service = self.slash.services.get_mut(at)?;
        service.decides(now);
        let answer = answered(service.answers.get(request)?);
        self.slash.sent[place].answer = Some(answer.clone());
        Some(answer)
    }

    /// The library tells the end of a change, and has written it down before.
    pub fn a_run_has_ended(&mut self, number: ChangeNumber, end: &ChangeEnd) {
        let Some(place) = self.slash.out.remove(&number) else {
            return;
        };
        let Some(library) = self.net.library() else {
            return;
        };
        let sent = &mut self.slash.sent[place];
        match end {
            ChangeEnd::Ran(answer) => sent.settles(&library, Some(answer)),
            ChangeEnd::DidNotRun(_) => sent.settles(&library, None),
            ChangeEnd::Unknown(UnknownCause::NobodyKnows) => sent.is_lost(&library),
            // It goes on asking.
            ChangeEnd::Unknown(_) => self.finds_out_later(place),
        }
    }

    fn finds_out_later(&mut self, place: usize) {
        let at = self.slash.sent[place].at;
        let after = self.random.between(100, 20 * SECOND);
        self.put(self.now() + after, Happening::LibraryAsks(at));
    }

    /// A new session has begun, and the library asks what became of everything that it doesn't know.
    pub fn library_begins_a_session(&mut self, at: At) {
        if self
            .slash
            .sent
            .iter()
            .any(|sent| sent.at == at && !sent.is_settled)
        {
            let after = self.random.between(50, 3 * SECOND);
            let after = self.slash.asks_after.unwrap_or(after);
            self.put(self.now() + after, Happening::LibraryAsks(at));
        }
    }

    pub fn library_asks(&mut self, at: At) {
        let (Some(library), true) = (self.net.library(), self.living_session(at).is_some()) else {
            return;
        };
        let now = self.now();
        let is_out: BTreeSet<usize> = self.slash.out.values().copied().collect();
        self.slash.service(at).decides(now);
        let mut is_left = false;
        for (place, sent) in self.slash.sent.iter_mut().enumerate() {
            if sent.at != at || sent.is_settled || is_out.contains(&place) {
                continue;
            }
            let kept = (self.slash.services[&at].answers.get(&sent.request)).map(answered);
            // A test that says how each run ends doesn't leave to chance whether anybody hears of it.
            let is_bad_luck = self.slash.ends_with.is_none() && self.random.once_in(12);
            if self.slash.finds_out_nothing || is_bad_luck {
                sent.is_lost(&library);
            } else if !sent.has_arrived {
                sent.settles(&library, None);
            } else if let Some(answer) = sent.answer.clone().or(kept) {
                sent.settles(&library, Some(&answer));
            } else {
                // The computer says that it's still running.
                is_left = true;
            }
        }
        if is_left {
            self.put(now + 5 * SECOND, Happening::LibraryAsks(at));
        }
    }

    /// The process of the app is gone.
    pub fn runs_without_an_app(&mut self) {
        self.slash.out.clear();
        self.slash.process += 1;
        self.slash.watches.clear();
        self.slash.checked.clear();
        self.screens.commands = None;
        self.screens.run_checks.clear();
    }

    // Magic Context's watch

    pub fn watches_the_context(&mut self, session: SessionId, number: Number, call: &Call) {
        self.slash
            .watches
            .insert(number.0, (session, params_of(call)));
        self.send(session, Report::Chat(ChatReport::WatchStands(number)));
    }

    /// The summary of a chat has got further.
    pub fn summary_is(&mut self, section: Value) {
        self.slash.section = section;
        let watches: Vec<_> = (self.slash.watches.iter())
            .map(|(number, (session, params))| {
                (Number(*number), *session, params["sessions"].clone())
            })
            .collect();
        for (number, session, sessions) in watches {
            let notice = json!({"kind": "changes", "cursor": "c", "sessions": sessions});
            let notice = ChatReport::Notice(number, notice.to_string().into_bytes());
            self.send(session, Report::Chat(notice));
        }
    }

    // The person

    /// The page of commands, if it belongs to the chat that is on the screen.
    pub fn commands_page(&self) -> Option<(PageNumber, &CommandsFacts)> {
        let chat = self.screens.chat.as_ref()?.number;
        let (number, page) = self.screens.commands.as_ref()?;
        (*number == chat).then_some((chat, page))
    }

    pub fn with_commands(&mut self, input: OnCommands) -> Option<CommandId> {
        let number = self.screens.chat.as_ref()?.number;
        Some(self.command(Kind::OnPage(number, PageInput::Commands(input))))
    }

    pub fn types_a_slash(&mut self) {
        self.with_commands(OnCommands::Field {
            text: "/".into(),
            has_more: false,
        });
    }

    /// Presses "Run" on the card that is on the screen.
    pub fn presses_run(&mut self, held: bool) -> Option<CommandId> {
        let card = self.commands_page()?.1.page.card.clone()?;
        let seen = card.preview.shown.as_ref()?.id;
        let command = card.key.id.clone();
        let id = self.with_commands(OnCommands::Press { seen, held })?;
        let press = Press {
            command,
            card,
            held,
            run: None,
        };
        self.slash.presses.insert(id, press);
        Some(id)
    }

    /// Opens the card of a command that costs nothing, and waits for its preview.
    pub fn picks_a_command(&mut self, is_wanted: impl Fn(&str) -> bool) -> String {
        self.types_a_slash();
        self.run(SECOND);
        let list = &self.commands_page().expect("a list").1.page.list;
        let is_new = |id: &str| !self.slash.was_pressed(id);
        let row = list
            .iter()
            .find(|row| is_wanted(&row.key.id) && is_new(&row.key.id));
        let key = row.expect("it's in the list").key.clone();
        self.with_commands(OnCommands::Pick(key.clone()));
        self.run(SECOND);
        key.id
    }

    /// Android has an answer to the check that is open.
    pub fn answers_the_check_to_run(&mut self, checked: Checked) {
        if self.screens.run_checks.is_empty() {
            return;
        }
        let (number, title) = self.screens.run_checks.remove(0);
        if checked == Checked::Verified {
            self.slash.saw("a check");
            let id = title.strip_prefix("Command ").expect("its title");
            self.slash.checked.insert(format!("c{id}"));
        }
        self.command(Kind::Answer(number, Answer::Checked(checked)));
    }

    /// The person does the next thing that somebody with this page would do, or something else.
    pub fn does_something_with_commands(&mut self) {
        let checked = match self.random.below(5) {
            0 => Checked::Cancelled,
            _ => Checked::Verified,
        };
        if !self.screens.run_checks.is_empty() {
            return self.answers_the_check_to_run(checked);
        }
        let Some((_, page)) = self.commands_page() else {
            return self.types_a_slash();
        };
        let page = page.page.clone();
        if page.end.is_some() && self.random.once_in(3) {
            self.with_commands(OnCommands::Dismiss);
            return;
        }
        let Some(card) = page.card else {
            let mut list = page.list;
            list.retain(|row| !self.slash.was_pressed(&row.key.id));
            if list.is_empty() {
                // The list is asked for once more when somebody begins to type.
                self.with_commands(OnCommands::Field {
                    text: String::new(),
                    has_more: false,
                });
                return self.types_a_slash();
            }
            let row = self.random.one_of(&list);
            self.with_commands(OnCommands::Pick(row.key));
            return;
        };
        let was_pressed = matches!(card.notice, Some(Notice::NothingRan(_)));
        if was_pressed || self.random.once_in(12) {
            self.with_commands(OnCommands::Drop);
        } else if self.random.once_in(8) {
            let beds = self.random.below(20).to_string();
            self.with_commands(OnCommands::Set {
                key: "beds".into(),
                given: phone_core::phone_commands::Given::Text(beds),
            });
        } else if card.run.is_some_and(|run| run.is_on) {
            let held = !self.random.once_in(8);
            self.presses_run(held);
        }
    }

    /// The phone is locked. What was allowed before that and hasn't left yet doesn't leave.
    pub fn locks_for_commands(&mut self) {
        self.slash.checked.clear();
    }

    // What has to be true

    fn check_that_each_press_ran_once(&self) {
        for service in self.slash.services.values() {
            let ran: BTreeSet<&String> = service.ran.iter().collect();
            assert_eq!(ran.len(), service.ran.len(), "one press has run twice");
        }
    }

    /// **What the page says of a run is true, and stays true.**
    pub fn check_the_commands(&mut self) {
        self.check_that_each_press_ran_once();
        let now = self.now();
        for service in self.slash.services.values_mut() {
            service.decides(now);
        }
        let mut said: Vec<(String, Claim, &'static str)> = Vec::new();
        if let Some((_, CommandsFacts { page, .. })) = self.commands_page() {
            if let Some(card) = &page.card {
                if let Some(Notice::NothingRan(why)) = &card.notice {
                    said.push((card.key.id.clone(), Claim::HasNotRun, word_of(why)));
                }
                if card.preview.state == PreviewState::IsThere {
                    assert!(card.preview.shown.is_some());
                }
            }
            if let Some(end) = &page.end {
                let (claim, word) = match &end.how {
                    How::Applied | How::Scheduled | How::Started | How::StopIncomplete => {
                        (Claim::HasRun, "it has run")
                    }
                    How::ReplyNotEnded => (Claim::NobodyKnows, "the reply hasn't ended"),
                    How::NothingRan(why) => (Claim::HasNotRun, word_of(why)),
                    How::OtherWord(_) => (Claim::NobodyKnows, "another word"),
                    How::Open => (Claim::NobodyKnows, "nobody knows"),
                };
                said.push((end.key.id.clone(), claim, word));
            }
            if page.open_run.is_some() {
                self.slash.seen.insert("a run that is looked for");
            }
        }
        for (command, claim, word) in said {
            let presses = self.slash.presses.values();
            let mut of_before = presses.filter(|press| press.command == command);
            let is_of_before = of_before.any(|press| {
                (press.run.as_ref()).is_some_and(|(_, process)| *process < self.slash.process)
            });
            self.slash.seen.insert(word);
            if is_of_before {
                self.slash.seen.insert(match claim {
                    Claim::HasRun => "after a start: it has run",
                    Claim::HasNotRun => "after a start: nothing has run",
                    Claim::NobodyKnows => "after a start: nobody knows",
                });
            }
            // After a start, more can be known than before, or less. Only the two that say something for sure can't both be true.
            let known = self.slash.claims.entry(command.clone()).or_insert(claim);
            if *known == Claim::NobodyKnows {
                *known = claim;
            }
            assert!(
                *known == claim || claim == Claim::NobodyKnows,
                "the page has said {known:?} and {claim:?} of {command}"
            );
        }
        for (command, claim) in &self.slash.claims {
            let ran = self.slash.count(command);
            match claim {
                Claim::HasRun => assert_eq!(ran, 1, "{command} has never run"),
                Claim::HasNotRun => assert_eq!(ran, 0, "{command} has run"),
                Claim::NobodyKnows => {}
            }
        }
    }

    /// The commands whose runs the last core has sent, for a test.
    pub fn sends_of(&self, process: u32) -> usize {
        let of_it = |sent: &&Sent| sent.process == process;
        self.slash.sent.iter().filter(of_it).count()
    }
}

fn word_of(why: &WhyNothing) -> &'static str {
    match why {
        WhyNothing::Stale => "it was stale",
        WhyNothing::NotReady => "it wasn't ready",
        WhyNothing::NotReached => "nothing was reached",
        WhyNothing::NotStored => "nothing was stored",
        WhyNothing::Said(_) => "somebody has said no",
        _ => "it was refused",
    }
}

impl Sent {
    fn settles(&mut self, library: &LibraryStore, answer: Option<&Said>) {
        self.is_settled = true;
        let written = match answer {
            None => library.settle_without_outcome(&self.effect, UnrecordedSettlement::NotSent),
            Some(Said::Body(body)) => {
                library.settle_recorded(&self.effect, CallFrameKind::Response, body, true)
            }
            Some(Said::Refused { code, .. }) => {
                let body = json!({"code": code, "message": "no"}).to_string();
                let kind = CallFrameKind::Error;
                library.settle_recorded(&self.effect, kind, body.as_bytes(), false)
            }
        };
        written.expect("it can be written");
    }

    fn is_lost(&mut self, library: &LibraryStore) {
        self.is_settled = true;
        let written = library.settle_without_outcome(&self.effect, UnrecordedSettlement::Ambiguous);
        written.expect("it can be written");
    }
}
