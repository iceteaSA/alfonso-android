//! Everything together: the page, the real taps of `phone-changes`, a network that loses things, a person, a second device, and an
//! app that ends anywhere. After each event the promises are looked at.

mod computer;

use std::collections::{BTreeMap, BTreeSet};

use phone_changes::{
    Action, Answer, Call, ChangeId, Changes, Command, CommandId, ComputerId, End as TapEnd,
    Event as TapEvent, Found, FoundLine, Given, Now, OfAFeature, Order as Lane, Outcome,
    PublishPermission, Revoke, Tap as RealTap, WhyNot,
};

use crate::{computer as computer_of_keys, support::*};
pub use computer::*;

const SECOND: Millis = 1_000;
const STUDIO: ComputerId = ComputerId(1);
/// An answer that nobody can read.
const UNREADABLE: &[u8] = b"{\"result\": 5}";

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }

    fn span(&mut self, most: Millis) -> Millis {
        self.below(most as usize) as Millis
    }
}

/// One tap on "Save", with everything that was marked then.
struct Press {
    marks: Truth,
    /// The marks that the computer hasn't had since.
    missing: BTreeSet<String>,
    /// What the computer has done for it.
    done: BTreeSet<String>,
}

struct Sent {
    press: usize,
    call: Call,
    answer: Option<Answer>,
}

/// Something that is under way.
enum Flight {
    /// A request reaches the computer.
    Do(usize),
    /// The person has said yes.
    Yes(usize),
    /// A send ends for the phone.
    End(usize, ChangeId, Told),
    Read(Read, bool),
    SetUp(&'static str),
    /// The person has said yes to Android, or no.
    Signed(SigningId, Option<Vec<u8>>),
    Waited,
    /// Approvals brings a signed permission to Service Connections.
    Brings(String),
    /// A permission ends that was pending.
    EndsPermission(&'static str, String),
}

enum Told {
    Answer,
    Outcome(Outcome),
}

pub struct World {
    pub random: Random,
    now: Millis,
    number: u64,
    pub makeup: Makeup,
    changes: Changes,
    /// How often the app has begun. What was under way for an earlier one reaches only the computer.
    life: u32,
    flights: BTreeMap<(Millis, u64), (u32, Flight)>,
    pub computer: Computer,
    sent: Vec<Sent>,
    steps: BTreeMap<CommandId, (StepId, usize)>,
    lines: BTreeMap<CommandId, String>,
    /// When the last change of each lane has really ended.
    busy: BTreeMap<Lane, Millis>,
    presses: Vec<Press>,
    kept: Option<Vec<u8>>,
    is_up: bool,
    pub is_kind: bool,
    pub bar: Bar,
    pub frame: Option<Frame>,
    pub sheet: Option<SignSheet>,
    /// Every line that stood on a sheet when the person said yes to it.
    signed_lines: BTreeSet<String>,
    /// Which press has published a record.
    published: BTreeMap<String, usize>,
    /// The plugins that the person has signed for all computers, each with its press.
    signed_plugins: BTreeSet<(usize, String)>,
    /// The save hasn't tried everything, for a reason that the person knows: they have gone away or closed the sheet, or something held it
    /// back or ended it early.
    was_left: bool,
    answer: Option<Answer>,
    pub seen: BTreeSet<String>,
    log: Vec<String>,
}

impl World {
    pub fn new(case: u64) -> Self {
        let mut world = Self {
            random: Random::new(case),
            now: 0,
            number: 0,
            makeup: Makeup::new(fonso(), None),
            changes: Changes::start(
                Found::default(),
                Now {
                    steady: 0,
                    real: NOW,
                    lasting: NOW,
                },
            )
            .0,
            life: 0,
            flights: BTreeMap::new(),
            computer: Computer::new(),
            sent: Vec::new(),
            steps: BTreeMap::new(),
            lines: BTreeMap::new(),
            busy: BTreeMap::new(),
            presses: Vec::new(),
            kept: None,
            is_up: false,
            is_kind: false,
            bar: Bar::default(),
            frame: None,
            sheet: None,
            signed_lines: BTreeSet::new(),
            published: BTreeMap::new(),
            signed_plugins: BTreeSet::new(),
            was_left: false,
            answer: None,
            seen: BTreeSet::new(),
            log: Vec::new(),
        };
        if world.random.once_in(4) {
            world.computer.at_once = world.random.one_of(&[None, Some(1), Some(2)]);
        }
        world.computer.can_prepare = !world.random.once_in(8);
        world.computer.has_others = !world.random.once_in(6);
        world.computer.organizer_changes = !case.is_multiple_of(3);
        world.computer.can_save_ability_changes = !case.is_multiple_of(7);
        world.tell(Event::Names(names()));
        world.session(true);
        world.tell(Event::Opens(Tab::Tools));
        world
    }

    pub fn story(&self) -> String {
        format!("\n{}\n{:?}", self.log.join("\n"), self.bar)
    }

    fn note(&mut self, line: String) {
        self.log.push(format!("{:>8} {line}", self.now));
    }

    fn saw(&mut self, what: &str) {
        if !self.seen.contains(what) {
            self.seen.insert(what.into());
        }
    }

    fn fly(&mut self, after: Millis, flight: Flight) {
        self.number += 1;
        let at = (self.now + after.max(0), self.number);
        self.flights.insert(at, (self.life, flight));
    }

    // The page

    pub fn tell(&mut self, event: Event<'_>) {
        if !matches!(event, Event::Heard(..)) {
            self.note(format!("{event:?}"));
        }
        self.was_left |= matches!(event, Event::Runs(Place::Moving | Place::Elsewhere));
        // A doubt ends the save, and the reading behind it can settle what it was about.
        self.was_left |= matches!(
            event,
            Event::Ended(_, End::NotKnown | End::Answered(UNREADABLE))
        );
        let orders = self.makeup.handle(event, NOW + self.now);
        for update in self.makeup.updates() {
            match update {
                Update::Bar(bar) => {
                    for said in bar.said.iter().filter(|said| !self.bar.said.contains(said)) {
                        let word = format!("{said:?}");
                        let word = word.split([' ', '(']).next().unwrap_or_default().to_owned();
                        self.log.push(format!("         says {said:?}"));
                        self.seen.insert(word);
                    }
                    let is_over = self.bar.is_saving && !bar.is_saving;
                    let is_new =
                        bar.said.contains(&Said::Saved) && !self.bar.said.contains(&Said::Saved);
                    self.bar = bar;
                    // It ends the save, too, and is still being done.
                    self.was_left |= self.bar.said.contains(&Said::BeingSetUp);
                    if is_over && !self.was_left {
                        self.every_mark_has_a_reason();
                    }
                    if is_new {
                        let press = self.presses.last().expect("somebody has saved");
                        assert!(
                            press.missing.is_empty(),
                            "not all is saved: {:?}{}",
                            press.missing,
                            self.story()
                        );
                    }
                }
                Update::Frame(frame) => self.frame = Some(frame),
                Update::Sheet(sheet) => {
                    if let Some(sheet) = &sheet {
                        self.saw(if sheet.has_changed {
                            "a sheet for what has changed"
                        } else {
                            "a sheet"
                        });
                    }
                    self.log.push(format!("         sheet {}", sheet.is_some()));
                    self.sheet = sheet;
                }
                _ => {}
            }
        }
        for order in orders {
            match order {
                Order::Read(read) => {
                    let is_lost = !self.is_kind && (self.random.once_in(8) || !self.is_up);
                    self.note(format!(
                        "asks {:?} {} {}",
                        read.id, read.operation, read.params
                    ));
                    let way = self.random.span(3 * SECOND);
                    let after = if is_lost {
                        read.time.min(20 * SECOND)
                    } else {
                        way
                    };
                    self.fly(after, Flight::Read(read, is_lost));
                }
                Order::Do(step, what) => self.goes(step, what),
                Order::Watch(_) | Order::ReadFlows => {}
                Order::Sign(id, bytes) => {
                    let is_yes = self.is_kind || !self.random.once_in(4);
                    let signature = is_yes.then(|| key().sign(&bytes.0));
                    let after = self.random.span(10 * SECOND);
                    self.fly(after, Flight::Signed(id, signature));
                }
                Order::EndSign(_) => self.saw("a check that was taken back"),
                Order::Wait(pause) => self.fly(pause, Flight::Waited),
            }
        }
        self.look();
    }

    /// A plugin that is still to be turned on after a save says why, or the page does.
    fn every_mark_has_a_reason(&self) {
        for line in self.makeup.peek(Tab::Plugins).lines {
            if let Row::Plugin(row) = line.row
                && row.is_changed
                && row.checked == Some(true)
            {
                assert!(
                    row.note.is_some() || !self.bar.said.is_empty(),
                    "{} says nothing{}",
                    row.name,
                    self.story()
                );
            }
        }
    }

    /// The person has read the sheet and says yes, or closes it.
    pub fn answers_the_sheet(&mut self) {
        let Some(shown) = &self.sheet else { return };
        let (sheet, state) = (shown.sheet.id, shown.sheet.state);
        if !self.is_kind && self.random.once_in(5) {
            self.saw("a sheet that was closed");
            self.was_left = true;
            return self.tell(Event::ClosesSheet(sheet));
        }
        if state == SheetState::Signing {
            return;
        }
        let parts = shown.sheet.parts.iter();
        let lines = parts.flat_map(|part| part.lines.iter().map(|line| line.text.clone()));
        self.signed_lines.extend(lines);
        let now = phone_signed::Now {
            ms: NOW + self.now,
            by: phone_signed::Clock::Computer,
        };
        let key = public(&key());
        self.tell(Event::Signs { sheet, key, now });
    }

    /// Looks at the signed permissions in a call: they are good, and their lines were on the screen when the person said yes.
    fn are_what_was_read(&mut self, press: usize, what: &Do) {
        let sent = params(what);
        if what.operation == "ability_access.grant" {
            let items = sent["items"]
                .as_array()
                .map_or_else(|| std::slice::from_ref(&sent), Vec::as_slice);
            for item in items {
                if let Some(changes) = item["changes"].as_bool() {
                    let id = item["ability"].as_str().expect("an id");
                    assert_eq!(
                        self.presses[press].marks[&format!("ability_changes {id}")],
                        changes.to_string(),
                        "{}",
                        self.story()
                    );
                }
            }
        }
        let containers = match what.operation {
            "fleet.record_publish" => sent["containers_b64url"].clone(),
            _ if sent["container_b64url"].is_null() => {
                let package = sent["package"].as_str().unwrap_or_default();
                let name = package.trim_start_matches("@example/").to_owned();
                assert!(
                    !self.signed_plugins.contains(&(press, name)),
                    "signed for all computers, and turned on for this one alone: {package}{}",
                    self.story()
                );
                return;
            }
            _ => json!([sent["container_b64url"]]),
        };
        let trusts = computer_of_keys::Trusts(key().public());
        let call = json!({ "containers_b64url": containers }).to_string();
        let taken = computer_of_keys::taken(&call, &trusts, LAPTOP, NOW + self.now);
        assert!(taken.is_ok(), "{taken:?}{}", self.story());
        for container in containers.as_array().expect("a list") {
            let its = record(container.as_str().expect("a text"));
            let line = format!(
                "Ada may {} with {}.",
                its.label.replace("Read", "read"),
                its.name
            );
            assert!(
                self.signed_lines.contains(&line),
                "nobody has read this: {line} in {:?}{}",
                self.signed_lines,
                self.story()
            );
            self.signed_plugins.insert((press, its.name.to_owned()));
            self.published.insert(its.id, press);
        }
    }

    /// The number at the bottom is the number of rows that are marked.
    fn look(&self) {
        let mut marked = 0;
        for tab in [
            Tab::Tools,
            Tab::Flows,
            Tab::Skills,
            Tab::Plugins,
            Tab::Abilities,
        ] {
            let lines = self.makeup.peek(tab).lines;
            let is_marked = |row: &Row| match row {
                Row::Tool(row) => row.is_changed,
                Row::Flow(row) => row.is_changed,
                Row::Skill(row) => row.is_changed,
                Row::Plugin(row) => row.is_changed,
                Row::Ability(row) => row.is_changed,
                _ => false,
            };
            marked += lines.iter().filter(|line| is_marked(&line.row)).count();
        }
        // After a start, the rows of some changes aren't read yet.
        let is_known = !matches!(
            self.bar.hold,
            Some(
                Hold::Compares
                    | Hold::Silent
                    | Hold::Moved(_)
                    | Hold::NoPlugins
                    | Hold::NoAbilities
            )
        );
        if is_known {
            assert_eq!(self.bar.changes, marked, "{}", self.story());
        }
        assert!(!self.bar.can_save || !self.bar.is_saving);
        // "Save" never rests without a word, and the word names the changes that it's about.
        let rests = self.bar.changes > 0 && !self.bar.is_saving && !self.bar.can_save;
        assert!(!rests || self.bar.hold.is_some(), "{}", self.story());
        let names_none = self.bar.cant_save.is_empty();
        let is_not_possible = self.bar.hold == Some(Hold::NotPossible);
        assert_eq!(is_not_possible, !names_none, "{}", self.story());
    }

    /// What stands on the page, and which of it is marked.
    pub fn page(&mut self) -> (Truth, BTreeSet<String>) {
        let mut all = Truth::new();
        let mut marked = BTreeSet::new();
        let mut put = |name: String, value: String, is_marked: bool| {
            if is_marked {
                marked.insert(name.clone());
            }
            all.insert(name, value);
        };
        for tag in TOOLS {
            let Some(page) = self.makeup.peek_tool(tag) else {
                continue;
            };
            let row = &page.row;
            put(
                format!("{tag} checked"),
                (row.checked == Some(true)).to_string(),
                row.is_changed,
            );
            if row.state == State::CatalogUnavailable {
                continue;
            }
            let way = format!("{:?}", page.way.expect("a way")).to_lowercase();
            put(format!("{tag} way"), way, row.is_changed);
            let service = row.service.clone().expect("a service");
            put(
                format!("{tag} service"),
                service.to_string(),
                row.is_changed,
            );
            let unticked = page
                .tools
                .iter()
                .filter(|(_, on)| !on)
                .map(|(name, _)| &**name);
            put(
                format!("{tag} unticked"),
                unticked.collect::<Vec<_>>().join(","),
                row.is_changed,
            );
        }
        for line in self.makeup.peek(Tab::Flows).lines {
            if let (Key::Flow(package), Row::Flow(row)) = (line.key, line.row) {
                put(
                    format!("flow {package}"),
                    row.checked.to_string(),
                    row.is_changed,
                );
            }
        }
        for line in self.makeup.peek(Tab::Skills).lines {
            if let (Key::Skill(id), Row::Skill(row)) = (line.key, line.row) {
                let chosen = format!("{:?}", row.chosen.expect("a choice")).to_lowercase();
                put(format!("skill {id}"), chosen, row.is_changed);
            }
        }
        for line in self.makeup.peek(Tab::Plugins).lines {
            if let Row::Plugin(row) = line.row {
                let on = (row.checked == Some(true)).to_string();
                put(format!("plugin {}", row.name), on, row.is_changed);
            }
        }
        let rows = self.makeup.peek(Tab::Abilities).lines;
        let rows = rows.into_iter().filter_map(|line| match line.row {
            Row::Ability(row) => Some(row),
            _ => None,
        });
        for row in rows.collect::<Vec<_>>() {
            let ids = |labels: Vec<String>| {
                let ids: BTreeSet<String> =
                    labels.iter().map(|label| label.to_lowercase()).collect();
                ids.into_iter().collect::<Vec<_>>().join(",")
            };
            let picks = if row.checked != Some(true) {
                "off".into()
            } else if row.is_changed {
                // The person opens it to see what is chosen.
                self.tell(Event::OpensAbility {
                    id: row.id.clone(),
                    is_open: true,
                });
                let lines = self.makeup.peek(Tab::Abilities).lines;
                let picked = lines
                    .into_iter()
                    .filter_map(|line| match (line.key, line.row) {
                        (Key::Choice(id, ..), Row::Choice(choice))
                            if id == row.id && choice.is_picked =>
                        {
                            Some(choice.label.to_string())
                        }
                        _ => None,
                    });
                ids(picked.collect())
            } else {
                ids(row
                    .reads
                    .iter()
                    .flatten()
                    .map(|label| label.to_string())
                    .collect())
            };
            put(format!("ability {}", row.id), picks, row.is_changed);
            put(
                format!("ability_changes {}", row.id),
                row.changes.unwrap_or(false).to_string(),
                row.is_changed,
            );
        }
        (all, marked)
    }

    // The save

    pub fn presses_save(&mut self) {
        if !self.bar.can_save {
            return;
        }
        let (all, marked) = self.page();
        let marks: Truth = all
            .into_iter()
            .filter(|(name, _)| marked.contains(name))
            .collect();
        self.note(format!("saves {marks:?}"));
        self.presses.push(Press {
            missing: marks.keys().cloned().collect(),
            marks,
            done: BTreeSet::new(),
        });
        self.settle_marks();
        // While something holds the changes back, "Save" only asks once more for what is being set up.
        self.was_left = self.bar.hold.is_some();
        let key = u128::from(self.presses.len() as u32);
        self.tell(Event::Save { key });
    }

    /// Notes which marks the computer has by now.
    fn settle_marks(&mut self) {
        let truth = self.computer.truth();
        for press in &mut self.presses {
            let marks = &press.marks;
            press.missing.retain(|name| truth[name] != marks[name]);
        }
    }

    /// The page marks a whole tool even when only its check box differs from what the computer has. Everything else about that tool
    /// isn't sent, and another device may have changed it meanwhile.
    fn only_what_was_sent_counts(&mut self, params: &str) {
        let params: Value = serde_json::from_str(params).expect("it's JSON");
        let changes = params["changes"].as_array().expect("a list");
        let press = self.presses.last_mut().expect("somebody has saved");
        for change in changes.iter().filter(|it| it["kind"] == "capability") {
            let id = change["id"].as_str().expect("an id");
            for (word, part) in [
                ("checked", "checked"),
                ("delivery", "way"),
                ("served_by", "service"),
                ("unticked_tools", "unticked"),
            ] {
                if change[word].is_null() {
                    press.missing.remove(&format!("{id} {part}"));
                }
            }
        }
    }

    /// Sends a step as the app does: the end of a permission as the tap that the page of the permissions has, too, and everything else
    /// as a change that only this page knows.
    fn goes(&mut self, step: StepId, what: Do) {
        if what.operation == "agent.configure" {
            self.only_what_was_sent_counts(&what.params);
        }
        assert!(
            self.sheet.is_none(),
            "{} goes before the sheet was answered{}",
            what.operation,
            self.story()
        );
        self.are_what_was_read(self.presses.len() - 1, &what);
        self.saw(what.operation);
        let tap = if what.operation == "permissions.revoke" {
            let body: Value = serde_json::from_str(&what.params).expect("it's JSON");
            if body["scope"] == "all_computers" {
                self.saw("a revoke for all computers");
            }
            let params: Box<serde_json::value::RawValue> =
                serde_json::from_str(&what.params).expect("it's JSON");
            RealTap::Revoke(Revoke {
                params: params.into(),
            })
        } else if what.operation == "fleet.record_publish" {
            let params = serde_json::value::RawValue::from_string(what.params).expect("it's JSON");
            RealTap::PublishPermission(PublishPermission {
                params: params.into(),
            })
        } else {
            RealTap::OfAFeature(OfAFeature {
                call: Call {
                    service: what.service,
                    operation: what.operation,
                    params: what.params,
                },
                order: Lane::feature("makeup", &what.lane),
                check: what.asks_the_person.then_some(300 * SECOND),
                once: false,
            })
        };
        self.number += 1;
        let id = CommandId(self.number);
        self.steps.insert(id, (step, self.presses.len() - 1));
        let computer = STUDIO;
        let given = Given::First;
        self.tap(TapEvent::Tap(Command {
            id,
            computer,
            given,
            tap,
            until: None,
        }));
    }

    fn tap(&mut self, event: TapEvent) {
        let now = Now {
            steady: self.now,
            real: NOW + self.now,
            lasting: NOW + self.now,
        };
        for action in self.changes.handle(event, now) {
            match action {
                Action::StoreLine { id, kind, .. } => {
                    self.lines.insert(id, kind.word().into());
                    self.tap(TapEvent::LineStored(id));
                }
                Action::Send {
                    change,
                    command,
                    order,
                    call,
                    time,
                    ..
                } => {
                    let command = command.expect("a tap");
                    let press = self.steps[&command].1;
                    self.sent.push(Sent {
                        press,
                        call,
                        answer: None,
                    });
                    self.sends(self.sent.len() - 1, change, order, time);
                }
                Action::Look { .. } => panic!("only the page knows what to look at"),
                Action::Reply(reply) => {
                    self.lines.remove(&reply.id);
                    self.replied(reply.id, reply.end);
                }
                _ => {}
            }
        }
    }

    /// Hands on the end of a tap as it came. The core of the app does the same.
    fn replied(&mut self, id: CommandId, end: TapEnd) {
        let (step, _) = self.steps[&id];
        let answer = self.answer.clone();
        let end = match (&end, &answer) {
            (TapEnd::NotSent | TapEnd::Restoring | TapEnd::TakenBack, _) => End::NotSent,
            (TapEnd::MaybeArrived { .. }, _) => End::NotKnown,
            (_, Some(Answer::Body(body))) => End::Answered(body),
            (_, Some(Answer::Refused { code, detail, .. })) => End::Refused {
                code,
                detail: detail.as_deref(),
            },
            (end, None) => panic!("{end:?} without an answer"),
        };
        let body = match end {
            End::Answered(body) => String::from_utf8_lossy(body),
            _ => "".into(),
        };
        self.note(format!("{step:?} ends: {end:?} {body}"));
        self.saw(&format!(
            "end {}",
            format!("{end:?}")
                .split([' ', '('])
                .next()
                .unwrap_or_default()
        ));
        let said: Value = match end {
            End::Refused { code, .. } => json!({ "outcome": code }),
            _ => serde_json::from_str(&body).unwrap_or_default(),
        };
        let code = said["outcome"].as_str().or(said["error"]["code"].as_str());
        if let Some(code) = code {
            self.saw(code);
        }
        self.tell(Event::Ended(step, end));
    }

    /// The library sends it when its turn has come, and the network does with it what it likes.
    fn sends(&mut self, place: usize, change: ChangeId, order: Lane, time: Millis) {
        let wait = (self.busy.get(&order).copied().unwrap_or(0) - self.now).max(0);
        let service = Computer::service(self.sent[place].call.operation);
        let did_not_run = Told::Outcome(Outcome::DidNotRun(WhyNot::NotReady));
        if wait >= time {
            return self.fly(time, Flight::End(place, change, did_not_run));
        }
        if self.computer.down.contains(service) {
            return self.fly(wait + SECOND, Flight::End(place, change, did_not_run));
        }
        let soon = wait + self.random.span(2 * SECOND);
        let fate = if self.is_kind {
            9
        } else {
            self.random.below(10)
        };
        let unknown = || Told::Outcome(Outcome::Unknown);
        let real_end = match fate {
            // The answer is lost.
            0 => {
                self.fly(soon, Flight::Do(place));
                self.fly(time, Flight::End(place, change, unknown()));
                time
            }
            // The request is.
            1 => {
                self.fly(time, Flight::End(place, change, unknown()));
                time
            }
            // It arrives when nobody waits for it any more.
            2 => {
                let late = time + self.random.span(40 * SECOND);
                self.fly(time, Flight::End(place, change, unknown()));
                self.fly(late, Flight::Do(place));
                // The person can take their time with it, too.
                late + 60 * SECOND
            }
            3 => {
                self.fly(soon, Flight::End(place, change, did_not_run));
                soon
            }
            4 => {
                let refused = Answer::Refused {
                    code: "store_busy".into(),
                    detail: None,
                    message: None,
                };
                self.fly(
                    soon,
                    Flight::End(place, change, Told::Outcome(Outcome::Ran(refused))),
                );
                soon
            }
            _ => {
                self.fly(soon, Flight::Do(place));
                // The end is known as soon as the person has answered.
                let answered = if self.asks(place) {
                    60 * SECOND
                } else {
                    SECOND
                };
                // Sometimes it's done, and the answer is one that nobody can read.
                let told = match !self.is_kind && self.random.once_in(15) {
                    true => Told::Outcome(Outcome::Ran(Answer::Body(UNREADABLE.to_vec()))),
                    false => Told::Answer,
                };
                self.fly(soon + answered, Flight::End(place, change, told));
                soon + answered
            }
        };
        self.busy.insert(order, self.now + real_end);
    }

    fn asks(&self, place: usize) -> bool {
        let operation = self.sent[place].call.operation;
        let is_signed = self.sent[place].call.params.contains("container_b64url");
        operation == "plugin_access.grant" && !is_signed || operation == "ability_access.grant"
    }

    fn arrives(&mut self, place: usize, has_said_yes: bool) {
        let call = self.sent[place].call.clone();
        let sets_up = self.random.once_in(2);
        let pends = self.random.once_in(3);
        let served = self.computer.serve(&call, has_said_yes, sets_up, pends);
        self.log.push(format!(
            "{:>8} {} {}",
            self.now, call.operation, call.params
        ));
        match served {
            Served::Answer(answer) => {
                self.sent[place].answer = Some(answer);
            }
            Served::AsksThePerson => {
                let is_no = !self.is_kind && self.random.once_in(4);
                // Each of the two services has a form of its own for a "no".
                let is_about_a_plugin = self.sent[place].call.operation == "plugin_access.grant";
                let refused = |code: &str| {
                    let body = match is_about_a_plugin {
                        true => json!({"error": {"code": code}}),
                        false => json!({ "outcome": code }),
                    };
                    Answer::Body(body.to_string().into_bytes())
                };
                // Until then there's no answer, and after a no or a silence it's this one.
                let code = match self.random.once_in(2) {
                    true => "operator_confirmation_declined",
                    false => "operator_confirmation_unavailable",
                };
                self.sent[place].answer = Some(refused(code));
                if !is_no {
                    let after = self.random.span(50 * SECOND);
                    self.fly(after, Flight::Yes(place));
                }
            }
        }
        if call.operation == "fleet.record_publish" {
            for id in self.computer.published.keys().cloned().collect::<Vec<_>>() {
                let after = self.random.span(90 * SECOND);
                self.fly(after, Flight::Brings(id));
            }
        }
        self.is_done(self.sent[place].press);
    }

    /// Everything that the computer has just done was saved by this press, and once.
    fn is_done(&mut self, press: usize) {
        for (name, value) in std::mem::take(&mut self.computer.done) {
            let story = self.story();
            let press = &mut self.presses[press];
            assert_eq!(
                press.marks.get(&name),
                Some(&value),
                "nobody has saved this: {name} {value}{story}"
            );
            assert!(
                press.done.insert(name.clone()),
                "it's done twice: {name}{story}"
            );
            if let Some(package) = name.strip_prefix("flow ")
                && let Some((package, _)) = self.computer.flows.get_key_value(package)
                && self.computer.setups.contains_key(*package)
            {
                let after = self.random.span(90 * SECOND);
                self.fly(after, Flight::SetUp(package));
            }
            if let Some(plugin) = name.strip_prefix("plugin ")
                && value == "false"
                && let Some((plugin, Some(permission))) =
                    self.computer.plugins.get_key_value(plugin)
            {
                let after = self.random.span(90 * SECOND);
                self.fly(after, Flight::EndsPermission(plugin, permission.clone()));
            }
        }
        self.settle_marks();
    }

    fn land(&mut self, life: u32, flight: Flight) {
        let is_mine = life == self.life;
        match flight {
            Flight::Do(place) => self.arrives(place, false),
            Flight::Yes(place) => self.arrives(place, true),
            Flight::SetUp(package) => {
                let is_fine = self.is_kind || !self.random.once_in(5);
                self.computer.is_set_up(package, is_fine);
                self.settle_marks();
            }
            Flight::EndsPermission(plugin, permission) => {
                if self.computer.plugins[plugin].as_ref() == Some(&permission) {
                    self.computer.turn_off_plugin(plugin);
                    self.settle_marks();
                }
            }
            Flight::End(place, change, told) if is_mine => {
                let outcome = match told {
                    Told::Answer => {
                        Outcome::Ran(self.sent[place].answer.clone().expect("it was done before"))
                    }
                    Told::Outcome(outcome) => outcome,
                };
                self.answer = match &outcome {
                    Outcome::Ran(answer) => Some(answer.clone()),
                    _ => None,
                };
                self.tap(TapEvent::Ended(change, outcome));
                self.answer = None;
            }
            Flight::Brings(id) => {
                let Some(container) = self.computer.published.remove(&id) else {
                    return;
                };
                self.computer.done.clear();
                if self.computer.takes(&container).is_ok() {
                    self.saw("a permission that came by itself");
                    self.is_done(self.published[&id]);
                }
            }
            Flight::Signed(id, signature) if is_mine => {
                let end = match &signature {
                    Some(signature) => SignEnd::Signature(signature),
                    None => SignEnd::NotVerified,
                };
                self.note(format!("Android's check ends: {end:?}"));
                self.tell(Event::Signed(id, end));
            }
            Flight::Waited if is_mine => self.tell(Event::Waited),
            Flight::Read(read, is_lost) if is_mine => {
                let call = Call {
                    service: read.service,
                    operation: read.operation,
                    params: read.params,
                };
                let is_silent = self
                    .computer
                    .down
                    .contains(Computer::service(call.operation));
                self.note(format!(
                    "hears {:?}, lost: {}",
                    read.id,
                    is_lost || is_silent
                ));
                if is_lost || is_silent {
                    return self.tell(Event::Heard(read.id, Came::NoAnswer));
                }
                match self.reads(&call) {
                    Answer::Body(body) => self.tell(Event::Heard(read.id, Came::Answer(&body))),
                    Answer::Refused { code, .. } => {
                        let came = Came::Refused {
                            code: &code,
                            detail: None,
                        };
                        self.tell(Event::Heard(read.id, came));
                    }
                }
            }
            _ => {}
        }
    }

    fn reads(&mut self, call: &Call) -> Answer {
        self.computer.now = NOW + self.now;
        match self.computer.serve(call, false, false, false) {
            Served::Answer(answer) => answer,
            Served::AsksThePerson => panic!("a question asks nobody"),
        }
    }

    // What happens

    /// Lets the next thing happen that is under way. Says whether there was one.
    pub fn goes_on(&mut self) -> bool {
        let flight = self.flights.keys().next().copied();
        let wake = self.changes.wake_at();
        match (flight, wake) {
            (Some((at, _)), wake) if wake.is_none_or(|wake| at <= wake) => {
                self.now = self.now.max(at);
                let (life, flight) = self
                    .flights
                    .remove(&flight.expect("it's there"))
                    .expect("it's there");
                self.land(life, flight);
            }
            (_, Some(wake)) => {
                self.now = self.now.max(wake);
                self.tap(TapEvent::Tick);
            }
            _ => return false,
        }
        true
    }

    pub fn session(&mut self, is_up: bool) {
        if self.is_up == is_up {
            return;
        }
        self.is_up = is_up;
        self.note(format!("session {is_up}"));
        match is_up {
            true => {
                self.tap(TapEvent::SessionUp(STUDIO));
                self.tell(Event::SessionUp);
            }
            false => self.tap(TapEvent::SessionDown(STUDIO)),
        }
    }

    /// The person looks something up in another app.
    pub fn leaves(&mut self) {
        self.was_left = true;
        self.tell(Event::InFront(false));
        self.kept = self.makeup.to_keep();
    }

    /// Android ends the app, and the person opens it again with what the last pause has kept.
    pub fn ends(&mut self) {
        self.note(format!(
            "the app ends, kept {:?}",
            self.kept.as_ref().map(Vec::len)
        ));
        self.life += 1;
        self.makeup = Makeup::new(fonso(), self.kept.as_deref());
        self.bar = Bar::default();
        self.frame = None;
        self.sheet = None;
        self.was_left = true;
        self.tell(Event::Names(names()));
        let lines = self.lines.iter().map(|(id, kind)| FoundLine {
            id: *id,
            kind: kind.clone(),
            computer: Some(STUDIO),
        });
        let found = Found {
            lines: lines.collect(),
            owed: Vec::new(),
        };
        self.lines.clear();
        let now = Now {
            steady: self.now,
            real: NOW + self.now,
            lasting: NOW + self.now,
        };
        self.changes = Changes::start(found, now).0;
        self.is_up = false;
        self.session(true);
        self.tell(Event::Opens(Tab::Tools));
        self.saw(if self.bar.changes > 0 {
            "a draft after a start"
        } else {
            "a start"
        });
    }

    /// Another device changes something.
    pub fn meddles(&mut self) {
        let computer = &mut self.computer;
        let what = self.random.below(18);
        match what {
            0 | 1 => {
                let now = computer
                    .tools
                    .get_mut(if what == 0 { "code" } else { "web" })
                    .unwrap();
                now.checked = !now.checked;
                if computer.has_a_clash() {
                    computer.tools.get_mut("web").unwrap().checked = false;
                }
                computer.revision += 1;
            }
            2 => {
                let package = self.random.one_of(&FLOWS);
                computer.flows.insert(package, !computer.flows[package]);
                computer.revision += 1;
            }
            3 => {
                let id = self.random.one_of(&SKILLS);
                computer
                    .skills
                    .insert(id, Some(self.random.one_of(&["off", "pinned"]).into()));
                computer.inventory += 1;
                computer.revision += 1;
            }
            4 => computer.inventory += 1,
            5 => computer.is_catalog_away = !computer.is_catalog_away,
            6 | 7 => {
                let name = self.random.one_of(&PLUGINS);
                match computer.plugins[name].is_some() && self.random.once_in(2) {
                    true => computer.turn_off_plugin(name),
                    false => computer.turn_on_plugin(name),
                }
            }
            8 | 9 => {
                let id = self.random.one_of(&ABILITIES);
                let pick = self.random.one_of(&PICKS[..2]).to_owned();
                let picks = (!self.random.once_in(3)).then(|| [pick].into());
                computer.abilities.insert(id, picks);
                if computer.abilities[id].is_none() {
                    computer.ability_changes.remove(id);
                }
            }
            10 => computer.has_home = !computer.has_home,
            11 | 12 => computer.update_plugin(self.random.one_of(&PLUGINS)),
            13 => computer.knows_the_key = !computer.knows_the_key,
            14 => computer.has_others = !computer.has_others,
            15 => {
                // A version update and another device can both happen between the list and the save.
                computer.turns_on_calendar_changes();
            }
            _ => computer.digest += 1,
        }
        self.note(format!("another device: {what}"));
        self.settle_marks();
        // It isn't always heard of.
        if self.random.once_in(2) && self.is_up {
            let revision = self.computer.revision;
            let notice =
                json!({"agentId": "agent_1", "kind": "changed", "revision": revision}).to_string();
            self.tell(Event::Notice(notice.as_bytes()));
        }
    }
}
