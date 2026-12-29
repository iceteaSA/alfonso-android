//! A phone, its computer and a person, by chance. The runs go through the real rules for changes, so what is looked at here is the whole
//! way: from what the person has typed to what the service has done.
//!
//! After every step the promises of the crate are held against what the service really did, see [`World::check`].

use std::collections::{BTreeMap, BTreeSet};

use phone_changes::{
    Action, Answer, ChangeId, Changes, Command, CommandId, ComputerId, End, Found, FoundLine,
    Given as Before, Kind, Outcome, RunCommand, Tap, Why, WhyNot,
};
use phone_commands::{
    Ask, AskId, Came, Chat, Checked, CommandKey, Commands, Doing, Ended, Event, Given, How, Kept,
    Millis, Notice, Now, Order, Page, PressId, PreviewId, PreviewState, RunEnd, WhyNothing,
};
use serde_json::{Value, json};

use crate::support::{MINUTE, REAL, Random, SECOND, STUDIO, chat, entry, key_of, params, subject};

const COMPUTER: ComputerId = ComputerId(1);

/// The service's word for a press. `phone-changes` makes it of the press's number.
fn request_of(press: PressId) -> String {
    format!("{:016x}", press.0)
}

/// What the person has made of the values of a card.
#[derive(Clone, Debug, Default, PartialEq)]
struct Typed(BTreeMap<String, String>);

/// Whether the service can give another answer to the same run a moment later.
fn can_know_more(answer: &Value) -> bool {
    let word = answer["outcome"].as_str();
    matches!(word, Some("stop_all_turn_not_ended" | "outcome_unknown"))
}

/// The computer with its service.
#[derive(Default)]
struct Service {
    /// The Fonsos work, and every bit of work changes what a preview says.
    work: i64,
    /// What was answered to each run, by its request id. It's kept for longer than any world lasts.
    answers: BTreeMap<String, Value>,
    /// Runs that wait for an approval, and until when.
    waiting: BTreeMap<String, Pending>,
    /// What each run has done, by its request id: the number, in `ran`.
    ran: Vec<String>,
    /// How many times this process has started. A version of an earlier one is worth nothing.
    process: u32,
}

struct Pending {
    until: Millis,
    answer: Value,
    runs: bool,
}

enum Said {
    Answer(Value),
    Refused(&'static str, Option<Value>),
}

impl Service {
    fn version(&self, request: &Value) -> String {
        let (command, args) = (request["id"].as_str().expect("an id"), &request["args"]);
        // The work isn't in it, as with the real "flush": it's no reason to refuse a run whose facts are only a little older.
        format!("{}/{command}/{args}/{}", self.process, self.work / 4)
    }

    fn preview(&self, request: &Value) -> Said {
        let args = &request["args"];
        if args["count"] == 13 {
            return Said::Refused("invalid_params", Some(json!({"field": "args.count"})));
        }
        // It says the values back, so that nobody can mix them up without being seen.
        let count = args.get("count").cloned().unwrap_or_else(|| json!(20));
        Said::Answer(
            json!({"version": self.version(request), "available": true, "facts": [
            {"label": "Count", "value": count}, {"label": "Work", "value": self.work / 4}]}),
        )
    }

    /// Does what a run says, unless it has done so already.
    fn run(&mut self, request: &Value, random: &mut Random, is_calm: bool, now: Millis) -> Said {
        let id = request["request_id"].as_str().expect("an id").to_owned();
        if let Some(answer) = self.answers.get_mut(&id) {
            if can_know_more(answer) && random.once_in(3) {
                // It has the same number still, so it runs only now.
                answer["outcome"] = json!("applied");
                self.ran.push(id);
            }
            return Said::Answer(answer.clone());
        }
        if self.waiting.contains_key(&id) || !is_calm && random.once_in(12) {
            return Said::Refused("unavailable", None);
        }
        if request["preview_version"] != self.version(request) {
            let answer = json!({"outcome": "preview_stale"});
            self.answers.insert(id, answer.clone());
            return Said::Answer(answer);
        }
        let is_approved = request["id"] == "clear";
        let word = match is_approved {
            true => random.one_of(&[
                "applied",
                "applied",
                "approval_declined",
                "approval_expired",
            ]),
            false => random.one_of(&[
                "applied",
                "scheduled",
                "started",
                "stop_incomplete",
                "stop_all_turn_not_ended",
                "outcome_unknown",
                "not_applied",
                "not_ready",
                "of_the_future",
            ]),
        };
        let runs = matches!(
            word,
            "applied" | "scheduled" | "started" | "stop_incomplete"
        );
        let answer =
            json!({"outcome": word, "facts": [{"label": "Request", "value": 1, "noun": id}]});
        if is_approved {
            let until = now + random.between(0, 5 * MINUTE);
            self.waiting.insert(
                id,
                Pending {
                    until,
                    answer,
                    runs,
                },
            );
            return Said::Refused("still waiting", None);
        }
        if runs {
            self.ran.push(id.clone());
        }
        self.answers.insert(id, answer.clone());
        Said::Answer(answer)
    }

    /// The person at the computer has decided.
    fn decides(&mut self, id: &str) -> Option<Value> {
        let pending = self.waiting.remove(id)?;
        if pending.runs {
            self.ran.push(id.to_owned());
        }
        self.answers.insert(id.to_owned(), pending.answer.clone());
        Some(pending.answer)
    }

    /// An approval that is cut off by it runs nothing, and the service says so when it's asked again.
    fn restarts(&mut self) {
        self.process += 1;
        for (id, _) in std::mem::take(&mut self.waiting) {
            self.answers
                .insert(id, json!({"outcome": "approval_unavailable"}));
        }
    }
}

/// Something on its way.
enum Flight {
    /// The answer to a question.
    Heard(AskId, Came),
    /// A run arrives at the service.
    Arrives(ChangeId, Value, Told),
    /// The person decides about an approval, and this change waits for it.
    Decided(ChangeId, String, Told),
    /// The library says how a change has ended.
    Ends(ChangeId, Outcome),
    /// The storage has written the line of a run.
    LineStored(CommandId),
    /// Android has checked the person.
    Checked(PressId, Checked),
    /// The library says what it knows of a run from before the start.
    Looked(PressId),
}

/// What the phone hears of a run that has arrived.
#[derive(Clone, Copy, PartialEq)]
enum Told {
    Everything,
    /// The answer is lost, and nobody can say more.
    Nothing,
}

/// The line of a run in the storage.
struct Line {
    has_end: bool,
}

/// What the person has pressed.
struct Press {
    /// The page as it was at that moment.
    page: Page,
    typed: Typed,
    chat: Chat,
    was_held: bool,
    was_checked: bool,
    /// The run that has come of it.
    run: Option<Value>,
}

/// What a page has said about a run, and what has to stay true.
#[derive(Clone, Debug, PartialEq)]
enum Claim {
    Done(&'static str),
    NothingRan,
}

pub struct World {
    pub random: Random,
    pub now: Millis,
    commands: Commands,
    changes: Changes,
    service: Service,
    flights: Vec<(Millis, Flight)>,
    is_here: bool,
    in_front: bool,
    open: Option<Chat>,
    /// The two chats. A Fonso that moves gets a new one in the place of the old.
    chats: [String; 2],
    /// What the person has typed into the last card of each chat.
    typed: BTreeMap<Chat, Typed>,
    presses: BTreeMap<PressId, Press>,
    last_answers: BTreeMap<CommandId, Answer>,
    changes_out: BTreeMap<ChangeId, CommandId>,
    /// When each preview was asked for, by its version.
    asked: BTreeMap<AskId, (Millis, Value)>,
    fresh: BTreeMap<String, Millis>,
    // What survives the end of the app.
    kept: BTreeMap<PressId, Kept>,
    lines: BTreeMap<PressId, Line>,
    /// Runs that surely never reach the service, by the library's own record.
    claims: BTreeMap<PressId, Claim>,
    /// What has happened, for a failing case.
    log: Vec<String>,
    /// Everything works from here on.
    is_calm: bool,
    pub seen: BTreeSet<String>,
}

fn at(now: Millis) -> Now {
    Now {
        steady: now,
        real: REAL + now,
    }
}

fn at_changes(now: Millis) -> phone_changes::Now {
    phone_changes::Now {
        steady: now,
        real: REAL + now,
        lasting: REAL + now,
    }
}

fn entries() -> Vec<Value> {
    let count = || json!([{"key": "count", "kind": "number", "label": "Count", "default": 20}]);
    vec![
        entry("water", "Water", &["reversible"], count()),
        entry("flush", "Flush", &["reversible", "context_change"], count()),
        entry(
            "clear",
            "Clear",
            &["destroys"],
            json!([{"key": "count", "kind": "number", "label": "Count"}]),
        ),
        entry("status", "Status", &["read"], json!([])),
    ]
}

impl World {
    pub fn new(seed: u64) -> Self {
        let (commands, _) = Commands::start(Vec::new(), '.', at(0));
        let (mut changes, _) = Changes::start(Found::default(), at_changes(0));
        changes.handle(phone_changes::Event::VaultFound(Vec::new()), at_changes(0));
        Self {
            random: Random::new(seed),
            now: 0,
            commands,
            changes,
            service: Service::default(),
            flights: Vec::new(),
            is_here: false,
            in_front: true,
            open: None,
            chats: ["ses_1".into(), "ses_2".into()],
            typed: BTreeMap::new(),
            presses: BTreeMap::new(),
            last_answers: BTreeMap::new(),
            changes_out: BTreeMap::new(),
            asked: BTreeMap::new(),
            fresh: BTreeMap::new(),
            kept: BTreeMap::new(),
            lines: BTreeMap::new(),
            claims: BTreeMap::new(),
            log: Vec::new(),
            is_calm: false,
            seen: BTreeSet::new(),
        }
    }

    pub fn story(&self) -> String {
        self.log.join("\n")
    }

    fn note(&mut self, what: String) {
        self.log.push(format!("{} {what}", self.now));
    }

    fn fly(&mut self, after: Millis, flight: Flight) {
        self.flights.push((self.now + after, flight));
    }

    fn soon(&mut self) -> Millis {
        match self.random.once_in(5) {
            true => self.random.between(0, 10 * SECOND),
            false => self.random.between(0, 900),
        }
    }

    // The phone

    fn tell(&mut self, event: Event) {
        self.note(format!("{event:?}"));
        let orders = self.commands.handle(event, at(self.now));
        for order in orders {
            self.does(order);
        }
        self.check();
    }

    fn does(&mut self, order: Order) {
        self.note(format!("    {order:?}"));
        match order {
            Order::Ask(ask) => self.is_asked(&ask),
            Order::Forget(id) => {
                // It's still on its way, and comes all the same.
                assert!(self.asked.contains_key(&id));
            }
            Order::EmptyField => {}
            Order::Check(press) => {
                let page = self.presses.get(&press).expect("the person has pressed");
                assert!(page.run.is_none(), "it's out already");
                let checked = match self.random.below(4) {
                    0 if !self.is_calm => Checked::No,
                    _ => Checked::Yes,
                };
                let after = self.random.between(500, 80 * SECOND);
                self.fly(after, Flight::Checked(press, checked));
            }
            Order::Keep(kept) => {
                self.kept.insert(kept.press, kept);
            }
            Order::Unkeep(press) => {
                self.kept.remove(&press);
                if let Some(line) = self.lines.get_mut(&press) {
                    line.has_end = true;
                }
                self.changes(phone_changes::Event::Told(CommandId(press.0)));
            }
            Order::Run(run) => {
                let request = json!({
                    "id": run.command.id, "subject": params(run.subject.get()), "args": params(run.args.get()),
                    "preview_version": run.preview, "request_id": request_of(run.press),
                });
                self.is_right(run.press, &request);
                assert!(
                    self.kept.contains_key(&run.press),
                    "a new start wouldn't know of it"
                );
                let tap = Tap::RunCommand(RunCommand {
                    module: run.command.service,
                    command: run.command.id,
                    subject: run.subject,
                    args: run.args,
                    preview: run.preview,
                });
                self.changes(phone_changes::Event::Tap(Command {
                    id: CommandId(run.press.0),
                    computer: COMPUTER,
                    given: Before::First,
                    tap,
                    until: None,
                }));
            }
            Order::Look(press) => {
                if !self.random.once_in(8) {
                    let after = self.random.between(0, 4 * MINUTE);
                    self.fly(after, Flight::Looked(press));
                }
            }
        }
    }

    /// **Nothing runs with other values than those of the preview on the screen, and one press runs once.**
    fn is_right(&mut self, id: PressId, request: &Value) {
        let press = self
            .presses
            .get_mut(&id)
            .expect("nothing runs without a press");
        assert_eq!(press.run, None, "one press, one run");
        let mut wanted = serde_json::Map::new();
        if let Some(count) = press.typed.0.get("count") {
            let count: i64 = count.parse().expect("only numbers get this far");
            if count != 20 || request["id"] == "clear" {
                wanted.insert("count".into(), count.into());
            }
        }
        assert_eq!(
            request["args"],
            Value::Object(wanted),
            "what the person has typed"
        );
        let card = press.page.card.as_ref().expect("there was a button");
        assert_eq!(card.key.id, request["id"].as_str().expect("an id"));
        assert_eq!(request["subject"]["session"], subject(&press.chat.session));
        let shown = card
            .preview
            .shown
            .as_ref()
            .expect("a preview was on the screen");
        let args = &request["args"];
        let count = args.get("count").and_then(Value::as_i64).unwrap_or(20);
        assert_eq!(
            shown.facts[0].text.as_deref(),
            Some(&count.to_string()[..]),
            "the facts were about it"
        );
        // The version is that of a preview that said the same, and that one is new.
        let version = request["preview_version"].as_str().expect("a version");
        let work = version.rsplit('/').next();
        assert_eq!(
            shown.facts[1].text.as_deref(),
            work,
            "the screen has said something else"
        );
        let read = self.fresh[version];
        assert!(self.now - read <= MINUTE, "a preview of {read}");
        let how = card.run.expect("there was a button").press;
        assert!(press.was_held || !how.is_held, "nobody has held it");
        assert!(press.was_checked || !how.is_checked, "nobody was checked");
        press.run = Some(request.clone());
    }

    fn is_asked(&mut self, ask: &Ask) {
        assert_eq!((&ask.computer[..], ask.service), (STUDIO, "occipital"));
        let request = params(&ask.params);
        self.asked.insert(ask.id, (self.now, request.clone()));
        let bad = !self.is_calm && self.random.once_in(8);
        let came = if !self.is_here || bad {
            match self.random.once_in(3) {
                true if self.is_here => Came::Refused {
                    code: "unavailable".into(),
                    detail: None,
                },
                _ => Came::Nothing,
            }
        } else {
            let said = match ask.operation {
                "session.details" => {
                    let session = request["session"].as_str().expect("a chat");
                    Said::Answer(json!({ "subject": subject(session) }))
                }
                "commands.list" => Said::Answer(json!({ "commands": entries() })),
                "commands.preview" => self.service.preview(&request),
                other => panic!("nobody asks for {other}"),
            };
            match said {
                Said::Answer(body) => Came::Answer(body.to_string().into_bytes()),
                Said::Refused(code, detail) => Came::Refused {
                    code: code.into(),
                    detail: detail.map(|detail| detail.to_string().into_bytes()),
                },
            }
        };
        let after = self.soon();
        self.fly(after, Flight::Heard(ask.id, came));
    }

    // The rules for changes, and the library below them

    fn changes(&mut self, event: phone_changes::Event) {
        let actions = self.changes.handle(event, at_changes(self.now));
        for action in actions {
            self.acts(action);
        }
    }

    fn acts(&mut self, action: Action) {
        match action {
            Action::StoreLine { id, kind, .. } => {
                assert_eq!(kind, Kind::RunCommand);
                self.fly(1, Flight::LineStored(id));
            }
            Action::Send {
                change,
                command,
                call,
                time,
                ..
            } => {
                let id = command.expect("only runs are sent here");
                self.changes_out.insert(change, id);
                self.note(format!("        sends {id:?} for {time}"));
                self.sends(change, params(&call.params), time);
            }
            Action::Reply(reply) => {
                let press = PressId(reply.id.0);
                if let Some(line) = self.lines.get_mut(&press) {
                    line.has_end = true;
                }
                let answer = self.last_answers.remove(&reply.id);
                self.note(format!("        {:?}", reply.end));
                self.ends(press, end_of(reply.end, answer));
            }
            Action::Progress(id, progress) => {
                self.tell(Event::InDoubt(PressId(id.0), progress.is_in_doubt));
            }
            Action::Untold(_) | Action::EndLine(..) => {}
            action => panic!("nothing here does {action:?}"),
        }
    }

    /// What becomes of a send.
    fn sends(&mut self, change: ChangeId, request: Value, time: Millis) {
        let fate = if self.is_calm {
            0
        } else {
            self.random.below(10)
        };
        let soon = self.soon();
        // The library asks what became of it, and says at the end of its time that nobody knows, or sooner.
        let late = match self.random.once_in(2) {
            true => time,
            false => self.random.between(soon, time),
        };
        match fate {
            _ if !self.is_here => {
                let end = Outcome::DidNotRun(WhyNot::NotReady);
                self.fly(soon, Flight::Ends(change, end));
            }
            0..=4 => self.fly(soon, Flight::Arrives(change, request, Told::Everything)),
            5 | 6 => {
                self.fly(soon, Flight::Arrives(change, request, Told::Nothing));
                self.fly(late, Flight::Ends(change, Outcome::Unknown));
            }
            7 => self.fly(late, Flight::Ends(change, Outcome::Unknown)),
            8 => {
                // Nobody knows it, and it arrives after that. The library lets it go only within its own time.
                self.fly(late, Flight::Ends(change, Outcome::Unknown));
                let later = self.random.between(soon, time);
                self.fly(later, Flight::Arrives(change, request, Told::Nothing));
            }
            _ => {
                let why = [WhyNot::NotReady, WhyNot::Updating, WhyNot::Restoring];
                let end = Outcome::DidNotRun(self.random.one_of(&why));
                self.fly(soon, Flight::Ends(change, end));
            }
        }
    }

    fn arrives(&mut self, change: ChangeId, request: &Value, told: Told) {
        let said = self
            .service
            .run(request, &mut self.random, self.is_calm, self.now);
        let id = request["request_id"].as_str().expect("an id").to_owned();
        let answer = match said {
            Said::Refused("still waiting", _) => {
                let until = self.service.waiting[&id].until;
                self.flights
                    .push((until, Flight::Decided(change, id, told)));
                return;
            }
            Said::Refused(code, _) => Answer::Refused {
                code: code.into(),
                detail: None,
                message: None,
            },
            Said::Answer(body) => Answer::Body(body.to_string().into_bytes()),
        };
        if told == Told::Everything {
            let way = self.random.between(0, 500);
            self.fly(way, Flight::Ends(change, Outcome::Ran(answer)));
        }
    }

    // Time

    /// Lets the time go on, and brings what is due in its order.
    pub fn wait(&mut self, span: Millis) {
        let end = self.now + span;
        loop {
            let next = self
                .flights
                .iter()
                .enumerate()
                .min_by_key(|(place, (due, _))| (*due, *place));
            let flight = next.map(|(place, (due, _))| (*due, place));
            let wakes = [self.commands.wake_at(), self.changes.wake_at()];
            let wake = wakes.into_iter().flatten().min();
            match (flight, wake) {
                (Some((due, place)), wake) if due <= end && wake.is_none_or(|at| due <= at) => {
                    let (_, flight) = self.flights.remove(place);
                    self.now = self.now.max(due);
                    self.lands(flight);
                }
                (_, Some(at)) if at <= end => {
                    self.now = self.now.max(at);
                    self.changes(phone_changes::Event::Tick);
                    self.tell(Event::Tick);
                }
                _ => break,
            }
        }
        self.now = end;
    }

    fn lands(&mut self, flight: Flight) {
        match flight {
            Flight::Heard(id, came) => {
                if let (Some((asked, request)), Came::Answer(body)) = (self.asked.get(&id), &came)
                    && request.get("args").is_some()
                {
                    let body = params(std::str::from_utf8(body).expect("it's a text"));
                    let version = body["version"].as_str().expect("a version").to_owned();
                    let newest = self.fresh.entry(version).or_insert(*asked);
                    *newest = (*newest).max(*asked);
                }
                self.tell(Event::Heard(id, came));
            }
            Flight::Arrives(change, request, told) => self.arrives(change, &request, told),
            Flight::Decided(change, id, told) => {
                // A restart of the service has cut it off, and the connection to it with it.
                let answer = self.service.decides(&id);
                let outcome = match (answer, told) {
                    (Some(body), Told::Everything) => {
                        Outcome::Ran(Answer::Body(body.to_string().into_bytes()))
                    }
                    (None, Told::Everything) => Outcome::Unknown,
                    (_, Told::Nothing) => return,
                };
                self.library_says(change, outcome);
            }
            Flight::Ends(change, outcome) => self.library_says(change, outcome),
            Flight::LineStored(id) => {
                self.lines.insert(PressId(id.0), Line { has_end: false });
                self.changes(phone_changes::Event::LineStored(id));
            }
            Flight::Checked(press, checked) => {
                if checked == Checked::Yes {
                    self.presses
                        .get_mut(&press)
                        .expect("somebody has pressed")
                        .was_checked = true;
                }
                self.tell(Event::Checked(press, checked));
            }
            Flight::Looked(press) => {
                let id = request_of(press);
                let end = match self.service.answers.get(&id) {
                    // The service could know more by now, and nobody asks it any more.
                    Some(answer) if can_know_more(answer) => RunEnd::Open { body: None },
                    Some(answer) => RunEnd::Answered(answer.to_string().into_bytes()),
                    None => {
                        let is_on_its_way = self.service.waiting.contains_key(&id)
                            || self.flights.iter().any(|(_, flight)| {
                                matches!(flight, Flight::Arrives(_, request, _) if request["request_id"] == id[..])
                            });
                        match is_on_its_way {
                            true => RunEnd::Open { body: None },
                            false => RunEnd::NotSent,
                        }
                    }
                };
                self.ends(press, end);
            }
        }
    }

    /// A run has ended, and what appears on the page now is about it.
    fn ends(&mut self, press: PressId, end: RunEnd) {
        let before = self.commands.page();
        self.tell(Event::Ended(press, end));
        let page = self.commands.page();
        let was_out = |page: &Page| page.card.as_ref().is_some_and(|card| !card.can_be_dropped);
        if was_out(&before)
            && let Some(card) = &page.card
        {
            // That the reply goes on says nothing of what else has been stopped.
            let goes_on = card.notice == Some(Notice::ReplyNotEnded);
            let is_told = goes_on || matches!(card.notice, Some(Notice::NothingRan(_)));
            let row_says_it = card.rows.iter().any(|row| row.is_not_taken);
            if card.can_be_dropped {
                assert!(
                    is_told || row_says_it,
                    "not a word about it: {}",
                    self.story()
                );
                if !goes_on {
                    self.claims.insert(press, Claim::NothingRan);
                }
            }
        } else if before.end.is_none()
            && let Some(Ended {
                how: How::NothingRan(_),
                ..
            }) = page.end
        {
            self.claims.insert(press, Claim::NothingRan);
        }
        self.check();
    }

    fn library_says(&mut self, change: ChangeId, outcome: Outcome) {
        // One of an app that is gone says nothing to the new one, whose numbers begin anew.
        let Some(id) = self.changes_out.remove(&change) else {
            return;
        };
        if let Outcome::Ran(answer) = &outcome {
            self.last_answers.insert(id, answer.clone());
        }
        self.changes(phone_changes::Event::Ended(change, outcome));
    }

    // What happens

    pub fn session(&mut self, is_here: bool) {
        if is_here == self.is_here {
            return;
        }
        self.is_here = is_here;
        self.changes(match is_here {
            true => phone_changes::Event::SessionUp(COMPUTER),
            false => phone_changes::Event::SessionDown(COMPUTER),
        });
        self.tell(Event::Session(STUDIO.into(), is_here));
    }

    fn opens(&mut self, chat: Chat) {
        self.open = Some(chat.clone());
        self.tell(Event::Open(chat));
        self.tell(Event::Quiet);
    }

    /// Android ends the app, and the person starts it again.
    fn dies(&mut self) {
        self.note("the app ends".into());
        // What was sent is on its way, and what the phone would have heard is gone.
        self.flights.retain(|(_, flight)| match flight {
            Flight::Arrives(..) | Flight::Decided(..) => true,
            Flight::Heard(..) | Flight::Ends(..) | Flight::LineStored(_) => false,
            Flight::Checked(..) | Flight::Looked(_) => false,
        });
        self.changes_out.clear();
        self.last_answers.clear();
        let open = self.lines.iter().filter(|(_, line)| !line.has_end);
        let lines = open.map(|(press, _)| FoundLine {
            id: CommandId(press.0),
            kind: Kind::RunCommand.word().into(),
            computer: Some(COMPUTER),
        });
        let found = Found {
            lines: lines.collect(),
            owed: Vec::new(),
        };
        let (changes, actions) = Changes::start(found, at_changes(self.now));
        self.changes = changes;
        self.changes(phone_changes::Event::VaultFound(Vec::new()));
        for action in actions {
            self.acts(action);
        }
        let kept: Vec<_> = self.kept.values().cloned().collect();
        let (commands, orders) = Commands::start(kept, '.', at(self.now));
        self.commands = commands;
        self.asked.clear();
        self.typed.clear();
        (self.open, self.in_front) = (None, true);
        // Every number that the screen still has was made by the last one.
        for order in orders {
            assert!(
                !matches!(order, Order::Run(_)),
                "a run is never sent again by a new start"
            );
            self.does(order);
        }
        let is_here = std::mem::take(&mut self.is_here);
        self.session(is_here);
    }

    /// The person, or the world, does something.
    pub fn step(&mut self) {
        match self.random.below(40) {
            0 | 1 => {
                let to = chat(&self.chats[self.random.below(2)]);
                self.opens(to);
            }
            2 => {
                self.open = None;
                self.tell(Event::Close);
            }
            3 | 4 => {
                self.in_front = !self.in_front;
                self.tell(Event::Front(self.in_front));
            }
            5 | 6 => self.session(!self.is_here),
            7 => {
                self.note("the service starts again".into());
                self.service.restarts();
            }
            8 if self.random.once_in(3) => self.dies(),
            9 => {
                if let Some(from) = self.open.take() {
                    let to = chat(&format!("ses_{}", self.log.len()));
                    let its = self.chats.iter_mut().find(|its| **its == from.session);
                    *its.expect("it's one of the two") = to.session.clone();
                    if let Some(typed) = self.typed.remove(&from) {
                        self.typed.insert(to.clone(), typed);
                    }
                    self.open = Some(to.clone());
                    self.tell(Event::Moved(to));
                }
            }
            10 | 11 => self.tell(Event::Drop),
            12 => self.tell(Event::Dismiss),
            13..=16 => self.service.work += 1,
            17..=20 => {
                self.tell(Event::Draft {
                    text: "/".into(),
                    has_more: false,
                });
                let rows = self.commands.page().list;
                if !rows.is_empty() {
                    // The one that needs a value, a check and an approval gets to its end the least often.
                    let clear = rows.iter().find(|row| row.key.id == "clear");
                    let any = &rows[self.random.below(rows.len())];
                    let row = clear.filter(|_| self.random.once_in(3)).unwrap_or(any);
                    self.picks(row.key.clone());
                }
            }
            21..=26 => {
                let count = self.random.one_of(&["1", "2", "3", "13", "20", "x", ""]);
                self.types(count);
            }
            _ => self.presses(),
        }
        let span = match self.random.below(12) {
            0 => self.random.between(0, 3 * MINUTE),
            1 | 2 => self.random.between(0, 20 * SECOND),
            _ => self.random.between(0, 700),
        };
        self.wait(span);
    }

    /// Only a chat without a card has a list, so this is always a new one, with the defaults.
    fn picks(&mut self, key: CommandKey) {
        let chat = self.open.clone().expect("a list has a chat");
        self.typed.insert(chat, Typed::default());
        self.tell(Event::Pick(key));
    }

    fn types(&mut self, count: &str) {
        let card = self.commands.page().card;
        if card.is_some_and(|card| card.can_be_changed && !card.rows.is_empty()) {
            let typed = self
                .typed
                .get_mut(self.open.as_ref().expect("a card has a chat"));
            typed
                .expect("a card was chosen")
                .0
                .insert("count".into(), count.into());
        }
        self.tell(Event::Set {
            key: "count".into(),
            given: Given::Text(count.into()),
        });
    }

    /// The person presses what is on the screen. Now and then Android tells it twice, or the finger hits what was there before.
    fn presses(&mut self) {
        let page = self.commands.page();
        let Some(shown) = page
            .card
            .as_ref()
            .and_then(|card| card.preview.shown.as_ref())
        else {
            return;
        };
        let id = PressId(self.presses.len() as u64 + 1);
        let seen = match self.random.once_in(8) {
            true => PreviewId(shown.id.0.saturating_sub(1)),
            false => shown.id,
        };
        let held = !self.random.once_in(5);
        let press = Press {
            page: page.clone(),
            typed: self.typed[self.open.as_ref().expect("a card has a chat")].clone(),
            chat: self.open.clone().expect("a card has a chat"),
            was_held: held,
            was_checked: false,
            run: None,
        };
        self.presses.insert(id, press);
        for _ in 0..=self.random.below(2) {
            self.tell(Event::Press { id, seen, held });
        }
    }

    // The promises

    fn check(&mut self) {
        let page = self.commands.page();
        self.sees(&page);
        // What stands under the values is about them.
        if let Some(card) = &page.card
            && let Some(shown) = &card.preview.shown
            && !card.rows.is_empty()
        {
            let typed = &self.typed[self.open.as_ref().expect("a card has a chat")];
            let typed = typed.0.get("count").map_or("20", |count| &count[..]);
            assert_eq!(
                shown.facts[0].text.as_deref(),
                Some(typed),
                "{}",
                self.story()
            );
        }
        if let Some(card) = &page.card
            && card.run.is_some_and(|run| run.is_on)
        {
            assert_eq!(
                (card.preview.state, &card.doing),
                (PreviewState::IsThere, &None)
            );
        }
        // One press runs once.
        let ran: BTreeSet<_> = self.service.ran.iter().collect();
        assert_eq!(
            ran.len(),
            self.service.ran.len(),
            "it ran twice: {}",
            self.story()
        );
        for id in ran {
            let pressed = self
                .presses
                .iter()
                .any(|(press, its)| request_of(*press) == *id && its.run.is_some());
            assert!(pressed, "nobody has pressed {id}");
        }
        self.believes(&page);
        for (press, claim) in &self.claims {
            let id = request_of(*press);
            let has_run = self.service.ran.contains(&id);
            let said = self
                .service
                .answers
                .get(&id)
                .map(|answer| &answer["outcome"]);
            let is_true = match claim {
                Claim::Done(word) => has_run && said == Some(&json!(word)),
                Claim::NothingRan => !has_run,
            };
            assert!(
                is_true,
                "{press:?} isn't {claim:?}, the service said {said:?}: {}",
                self.story()
            );
        }
    }

    /// Writes down what the page says of a run. From then on it has to be true.
    fn believes(&mut self, page: &Page) {
        let Some(end) = &page.end else {
            return;
        };
        // The page doesn't name the press. The service has put its number into the facts, where there are any.
        let words = end.facts.first().and_then(|fact| fact.text.clone());
        let id = words.and_then(|words| words.strip_prefix("1 ").map(str::to_owned));
        let press = self
            .presses
            .keys()
            .copied()
            .find(|press| Some(request_of(*press)) == id);
        let claim = match &end.how {
            How::Applied => Claim::Done("applied"),
            How::Scheduled => Claim::Done("scheduled"),
            How::Started => Claim::Done("started"),
            How::StopIncomplete => Claim::Done("stop_incomplete"),
            How::NothingRan(_) => Claim::NothingRan,
            How::ReplyNotEnded | How::OtherWord(_) | How::Open => return,
        };
        match press {
            Some(press) => {
                self.claims.entry(press).or_insert(claim);
            }
            None => assert!(
                !matches!(claim, Claim::Done(_)),
                "no service has said it: {}",
                self.story()
            ),
        }
    }

    fn sees(&mut self, page: &Page) {
        let mut sees = |what: &str| {
            if !self.seen.contains(what) {
                self.seen.insert(what.to_owned());
            }
        };
        if let Some(card) = &page.card {
            sees(&format!("{:?}", card.preview.state));
            match &card.doing {
                Some(Doing::Summarizes(_)) => panic!("nobody has asked for a summary"),
                Some(doing) => sees(&format!("{doing:?}")),
                None => {}
            }
            match &card.notice {
                Some(Notice::NothingRan(nothing)) => sees(&format!("notice {nothing:?}")),
                Some(notice) => sees(&format!("{notice:?}")),
                None => {}
            }
        }
        match page.end.as_ref().map(|end| &end.how) {
            Some(How::NothingRan(WhyNothing::Said(word)) | How::OtherWord(word)) => sees(word),
            Some(how) => sees(&format!("{how:?}")),
            None => {}
        }
        if page.open_run.is_some() {
            sees("open run");
        }
    }

    /// Everything works again. After a while nothing is open, and what stands there is what the service says.
    pub fn comes_to_rest(&mut self) {
        self.is_calm = true;
        self.session(true);
        if !self.in_front {
            self.in_front = true;
            self.tell(Event::Front(true));
        }
        self.wait(20 * MINUTE);
        assert!(
            self.kept.is_empty(),
            "nobody hears of these any more: {:?} {}",
            self.kept,
            self.story()
        );
        assert_eq!(self.changes.wake_at(), None, "{}", self.story());

        // A last one from the list to the end, with everything in order.
        self.opens(chat(&self.chats[0].clone()));
        self.tell(Event::Drop);
        // The list can have failed before, and then the sign asks for it once more.
        for text in ["", "/"] {
            self.tell(Event::Draft {
                text: text.into(),
                has_more: false,
            });
        }
        self.wait(MINUTE);
        self.picks(key_of(&entries()[0]));
        self.types("7");
        self.wait(MINUTE);
        let request = json!({"id": "water", "args": {"count": 7}});
        let Said::Answer(truth) = self.service.preview(&request) else {
            panic!("it's a good value");
        };
        let shown = self
            .commands
            .page()
            .card
            .expect("a card")
            .preview
            .shown
            .expect("a preview");
        let facts: Vec<_> = shown
            .facts
            .iter()
            .map(|fact| fact.text.clone().expect("it's readable"))
            .collect();
        let said = truth["facts"].as_array().expect("facts").iter();
        let said: Vec<_> = said.map(|fact| fact["value"].to_string()).collect();
        assert_eq!(facts, said, "{}", self.story());
        self.presses();
        self.wait(6 * MINUTE);
        let (press, last) = self.presses.last_key_value().expect("it was just pressed");
        let answer = self
            .service
            .answers
            .get(&request_of(*press))
            .map(|answer| answer["outcome"].clone());
        if last.run.is_some() {
            let page = self.commands.page();
            let word = answer.and_then(|word| word.as_str().map(str::to_owned));
            let told = match (&page.end, page.card.and_then(|card| card.notice)) {
                (Some(end), _) => match &end.how {
                    How::Applied => "applied",
                    How::Scheduled => "scheduled",
                    How::Started => "started",
                    How::StopIncomplete => "stop_incomplete",
                    How::Open if word.as_deref() == Some("outcome_unknown") => "outcome_unknown",
                    How::NothingRan(WhyNothing::Said(word)) => word,
                    How::OtherWord(word) => word,
                    how => panic!("everything works: {how:?} {}", self.story()),
                },
                (None, Some(Notice::NothingRan(WhyNothing::NotReady))) => "not_ready",
                (None, Some(Notice::ReplyNotEnded)) => "stop_all_turn_not_ended",
                (None, notice) => panic!("everything works: {notice:?} {}", self.story()),
            };
            assert_eq!(Some(told), word.as_deref(), "{}", self.story());
        }
    }
}

/// What the reply of `phone-changes` is for this crate. The work loop does the same.
fn end_of(end: End, answer: Option<Answer>) -> RunEnd {
    let came = || match &answer {
        Some(Answer::Body(body)) => RunEnd::Answered(body.clone()),
        Some(Answer::Refused { code, detail, .. }) => RunEnd::Refused {
            code: code.clone(),
            detail: detail.clone(),
        },
        None => RunEnd::Open { body: None },
    };
    match end {
        End::Done(_) => came(),
        End::Refused(refused) => match refused.why {
            Why::Storage | Why::StorageFull => RunEnd::NotStored,
            _ => came(),
        },
        End::NotSent | End::Restoring | End::TakenBack => RunEnd::NotSent,
        End::MaybeArrived { .. } => RunEnd::Open {
            body: match answer {
                Some(Answer::Body(body)) => Some(body),
                _ => None,
            },
        },
    }
}
