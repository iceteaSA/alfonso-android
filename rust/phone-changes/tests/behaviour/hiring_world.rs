//! The random world of the hires: the real form, the real sends, a storage, and a computer that loses requests and answers, stops
//! between two steps, refuses, and repeats a refusal for the same key. The app can end between any two things that it does.
//!
//! After every step:
//!
//! - There's at most one Fonso for each press, and none that nobody has pressed for.
//! - Nothing is ever sent with a value that wasn't in the form at the press, and the bytes of a key never change.
//! - Unless the person has changed something, no new key goes out while somebody may have been hired under the old one.
//! - A hire that another one has replaced never goes out again by itself.
//! - The page says that somebody exists only when the computer has said so to this phone.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use phone_changes::{
    Action, Answer, ChangeId, Changes, CommandId, Event, Found, Hire, HireLine, Millis, Now, Order,
    Outcome, StorageTrouble, WhyNot,
};
use phone_hiring::{
    Action as Does, Event as Form, Field, FormPage, HireRequest, Hiring, Mark, Model, Opening,
    Place, PlaceKind, Runner, Saved, Stage, Standing,
};
use phone_views::{Asker, ComputerName, Face};
use serde_json::{Value, json};

use crate::support::{MAC, MINUTE, REAL, Random, SECOND, cases};

/// What a computer has under one key.
#[derive(Debug)]
struct Kept {
    words: Value,
    /// The step that comes next, from 0 to 6. With 6 all is done.
    step: usize,
    /// The last word. It's repeated for ever.
    last: Option<Value>,
}

const STEPS: [&str; 6] = ["a", "b", "c", "d", "e", "f"];

/// The computer, by the words of its owner: a final answer is stored under the key, a hire that has stopped goes on from there, and a
/// refusal of the call alone is said before anything is looked up.
#[derive(Debug, Default)]
struct Computer {
    keys: BTreeMap<String, Kept>,
    /// Who was hired, by the key.
    fonsos: Vec<String>,
    /// Requests of which nobody has heard, and that are still under way.
    late: Vec<String>,
    /// It refuses every hire for good.
    refuses: bool,
    /// It lets nobody call it.
    is_closed: bool,
}

impl Computer {
    fn fonso(&self, key: &str) -> Option<String> {
        let place = self.fonsos.iter().position(|its| its == key)?;
        Some(format!("agent_{place}"))
    }

    fn runs(&mut self, params: &str, random: &mut Random, is_calm: bool) -> Outcome {
        let mut words: Value = serde_json::from_str(params).expect("it's JSON");
        let key = words["request_key"].take();
        let key = key.as_str().expect("a key").to_owned();
        let refused = |code: &str| json!({ "state": "refused", "code": code });
        if self.is_closed {
            return match random.below(3) {
                0 => error("caller_not_admitted"),
                1 => answer(&refused("caller_not_admitted")),
                _ => answer(&refused("store_error")),
            };
        }
        if !is_calm && random.once_in(12) {
            return error("internal_error");
        }
        let refuses = self.refuses;
        let kept = self.keys.entry(key.clone()).or_insert_with(|| Kept {
            words: words.clone(),
            step: 0,
            last: refuses.then(|| refused("folder_not_approved")),
        });
        assert_eq!(kept.words, words, "another request under the same key");
        while kept.last.is_none() {
            if !is_calm && random.once_in(8) {
                let fonso = kept.step > 0;
                let mut stopped =
                    json!({ "state": "failed", "step": STEPS[kept.step], "code": "start_failed" });
                if fonso {
                    let place = self.fonsos.iter().position(|its| *its == key);
                    stopped["agent_id"] = format!("agent_{}", place.expect("one")).into();
                }
                if random.once_in(6) {
                    stopped["state"] = "abandoned".into();
                    kept.last = Some(stopped);
                    break;
                }
                return answer(&stopped);
            }
            if kept.step == 0 {
                self.fonsos.push(key.clone());
            }
            kept.step += 1;
            if kept.step == STEPS.len() {
                let place = self.fonsos.iter().position(|its| *its == key);
                let id = format!("agent_{}", place.expect("one"));
                kept.last = Some(json!({ "state": "started", "agent_id": id }));
            }
        }
        answer(kept.last.as_ref().expect("a last word"))
    }

    /// Whether somebody was hired under this key, or still could be.
    fn may_hire(&self, key: &str) -> bool {
        let is_its = |params: &String| params.contains(&format!("\"{key}\""));
        match self.keys.get(key) {
            Some(kept) => {
                let is_no = |last: &Value| last["state"] == "refused";
                !kept.last.as_ref().is_some_and(is_no)
            }
            None => self.late.iter().any(is_its),
        }
    }
}

fn answer(value: &Value) -> Outcome {
    Outcome::Ran(Answer::Body(
        json!({ "result": value }).to_string().into_bytes(),
    ))
}

fn error(code: &str) -> Outcome {
    Outcome::Ran(Answer::Refused {
        code: code.into(),
        detail: None,
        message: None,
    })
}

struct World {
    random: Random,
    now: Millis,
    computer: Computer,

    // What outlives the app.
    lines: BTreeMap<String, HireLine>,
    /// What Android has kept of the form, perhaps a while ago.
    saved: Option<Saved>,

    // The app.
    changes: Changes,
    form: Option<Hiring>,
    to_do: VecDeque<Action>,
    /// What is out at the computer.
    out: Vec<(ChangeId, String)>,
    is_up: bool,
    in_front: bool,

    // What has happened.
    commands: u64,
    /// The bytes of each key, as they were at the press.
    pressed: BTreeMap<String, String>,
    replaced: BTreeSet<String>,
    /// The Fonsos that the computer has named to this phone.
    told: BTreeSet<String>,
    story: Vec<String>,
}

fn asker(id: &str, name: &str) -> Asker {
    Asker {
        fonso: id.into(),
        name: Some(name.into()),
        face: Face::default(),
    }
}

/// The bytes without the key.
fn words(params: &str) -> Value {
    let mut words: Value = serde_json::from_str(params).expect("it's JSON");
    words["request_key"].take();
    words
}

impl World {
    fn new(case: u64) -> Self {
        let now = Now {
            steady: 0,
            real: REAL,
            lasting: REAL,
        };
        let (changes, _) = Changes::start(Found::default(), now);
        let mut world = Self {
            random: Random::new(case),
            now: 0,
            computer: Computer::default(),
            lines: BTreeMap::new(),
            saved: None,
            changes,
            form: None,
            to_do: VecDeque::new(),
            out: Vec::new(),
            is_up: false,
            in_front: true,
            commands: 0,
            pressed: BTreeMap::new(),
            replaced: BTreeSet::new(),
            told: BTreeSet::new(),
            story: Vec::new(),
        };
        world.starts();
        world
    }

    fn says(&mut self, what: impl Into<String>) {
        self.story.push(format!("{:>9}  {}", self.now, what.into()));
    }

    fn event(&mut self, event: Event) {
        let now = Now {
            steady: self.now,
            real: REAL + self.now,
            lasting: REAL + self.now,
        };
        let said = self.changes.handle(event, now);
        self.to_do.extend(said);
    }

    /// The app starts, and does all that it has to before the person can press anything.
    fn starts(&mut self) {
        let now = Now {
            steady: self.now,
            real: REAL + self.now,
            lasting: REAL + self.now,
        };
        (self.changes, _) = Changes::start(Found::default(), now);
        self.to_do.clear();
        self.out.clear();
        self.event(Event::VaultFound(Vec::new()));
        self.event(Event::InFront(self.in_front));
        if self.is_up {
            self.event(Event::SessionUp(MAC));
        }
        let form = self.saved.as_ref().and_then(Hiring::restore);
        self.form = form.map(|(form, _)| form);
        let lines = self.lines.values().cloned().collect();
        self.event(Event::HiresFound(lines));
        while !self.to_do.is_empty() {
            self.does_one();
        }
        self.tell(Form::HiresAreKnown);
        self.gets_everything();
    }

    fn opens(&mut self) {
        let opening = Opening {
            id: std::array::from_fn(|_| self.random.below(256) as u8),
            computer: "key-of-studio".into(),
            computer_name: ComputerName {
                name: "studio".into(),
                mark: None,
            }
            .into(),
            place: Place {
                kind: PlaceKind::Project {
                    id: "p-walk".into(),
                    head: asker("agent_j", "Juniper"),
                },
                name: "Harbour walk".into(),
                folders: vec!["/work".into()],
            },
            reports_to: None,
            taken_names: Vec::new(),
            runners: vec![Runner {
                harness: "opencode2".into(),
                name: "OpenCode".into(),
            }],
            creature: phone_hiring::Creature {
                kind: "creature.wild".into(),
                version: 5,
                seed: std::array::from_fn(|_| self.random.below(256) as u8),
            },
            proposal: None,
        };
        self.form = Some(Hiring::open(opening).0);
        self.gets_everything();
        self.types(Field::Purpose);
    }

    fn gets_everything(&mut self) {
        let Some(form) = &self.form else {
            return;
        };
        let model = |name: &str| Model {
            provider: "anthropic".into(),
            model: name.into(),
            name: name.into(),
            note: None,
            only_by_hand: false,
        };
        let models = Some(vec![model("large"), model("small")]);
        let fingerprint = form.page().creature.clone();
        self.tell(Form::Models {
            harness: "opencode2".into(),
            models,
            why: None,
        });
        self.tell(Form::Picture {
            fingerprint,
            is_there: true,
        });
    }

    /// Gives something to the form and does what it wants.
    fn tell(&mut self, event: Form) {
        let Some(form) = &mut self.form else {
            return;
        };
        let before = form.page().clone();
        let is_press = matches!(event, Form::Hire { .. });
        for action in form.handle(event).actions {
            match action {
                Does::Hire(request) => {
                    assert!(is_press, "nobody has pressed\n{}", self.story());
                    self.hires(request, &before);
                }
                Does::TryAgain(key) => self.event(Event::HireAgain(key)),
                Does::Seen(key) => self.event(Event::HireSeen(key)),
                Does::ReadPersonas
                | Does::ReadModels { .. }
                | Does::ReadMadeOf { .. }
                | Does::Draw(_) => {}
            }
        }
        self.page_is_true();
    }

    /// The person has pressed "Hire" on this page.
    fn hires(&mut self, request: HireRequest, page: &FormPage) {
        self.says(format!("pressed: {request:?}"));
        let words = words(&request.params);
        assert_eq!(words["name"], page.name.text.as_str().trim());
        assert_eq!(words["purpose"], page.purpose.text.as_str().trim());
        assert_eq!(
            words["model"]["model"],
            *page.model.clone().expect("a model")
        );
        assert_eq!(
            words["placement"],
            json!({ "project_id": "p-walk", "hire": true })
        );
        if let Some(bytes) = self.pressed.get(&request.key) {
            assert_eq!(*bytes, request.params, "{}", self.story());
        } else {
            for (key, bytes) in &self.pressed {
                let is_unchanged = self::words(bytes) == words;
                // One that the person has replaced with other words is forgotten. An old form can still bring its words back.
                let is_forgotten = self.replaced.contains(key);
                assert!(
                    !is_unchanged || is_forgotten || !self.computer.may_hire(key),
                    "{key} may have hired, and nothing was changed\n{}",
                    self.story()
                );
            }
        }
        self.pressed
            .insert(request.key.clone(), request.params.clone());
        // The person may press for an old one again: Android has brought back a form from before.
        self.replaced.remove(&request.key);
        self.commands += 1;
        self.event(Event::Hire {
            id: CommandId(self.commands),
            again: false,
            hire: Hire {
                key: request.key,
                computer: MAC,
                params: request.params,
                standing: request.standing,
                instead_of: request.instead_of,
            },
        });
    }

    fn page_is_true(&self) {
        let page = self.form.as_ref().and_then(|form| form.page().hire.clone());
        let Some(page) = page else {
            return;
        };
        let key = self.form.as_ref().and_then(Hiring::key).expect("a key");
        let is_told = (self.computer.fonso(key)).is_some_and(|fonso| self.told.contains(&fonso));
        let claims = page.exists.is_some()
            || page.offers.open.is_some()
            || page.steps.is_some_and(|steps| steps[3] == Mark::Done);
        assert!(!claims || is_told, "nobody has said that\n{}", self.story());
    }

    /// Does the next thing that the app has to do.
    fn does_one(&mut self) {
        let Some(action) = self.to_do.pop_front() else {
            return;
        };
        match action {
            Action::StoreHire {
                id,
                line,
                instead_of,
            } => {
                if self.random.once_in(25) {
                    return self.event(Event::HireNotStored(id, StorageTrouble::Other));
                }
                self.says(format!("stored {line:?} instead of {instead_of:?}"));
                if let Some(old) = instead_of {
                    self.lines.remove(&old);
                    self.replaced.insert(old);
                }
                self.lines.insert(line.key.clone(), line);
                self.event(Event::HireStored(id));
            }
            Action::KeepHire(line) => {
                if self.lines.contains_key(&line.key) {
                    self.lines.insert(line.key.clone(), line);
                }
            }
            Action::DeleteHire(key) => {
                // Nobody waits for it, so nobody hears when it fails.
                if !self.random.once_in(10) {
                    self.lines.remove(&key);
                }
            }
            Action::Send {
                change,
                order,
                call,
                ..
            } => {
                let mut words: Value = serde_json::from_str(&call.params).expect("it's JSON");
                let key = words["request_key"].take();
                let key = key.as_str().expect("a key");
                assert_eq!(order, Order::hire(key));
                assert_eq!(
                    self.pressed.get(key),
                    Some(&call.params),
                    "{}",
                    self.story()
                );
                assert!(
                    self.lines.contains_key(key),
                    "without a line\n{}",
                    self.story()
                );
                assert!(
                    !self.replaced.contains(key),
                    "{key} was replaced\n{}",
                    self.story()
                );
                self.says(format!("sent {key}"));
                self.out.push((change, call.params));
            }
            Action::Hire {
                key, facts, now, ..
            } => {
                self.says(format!("{key}: {now:?}"));
                if let Standing::Exists(fonso) = &now.standing {
                    assert!(self.told.contains(fonso), "{}", self.story());
                }
                if self.form.is_none() && matches!(now.stage, Stage::Rests(_)) {
                    // It stands at the end of the row "Hire a Fonso…", and the person reads it there.
                    self.event(Event::HireSeen(key.clone()));
                }
                self.tell(Form::Hired { key, facts, now });
            }
            Action::Reply(_) => {}
            other => panic!("{other:?}"),
        }
    }

    /// One request that is out comes to an end.
    fn one_ends(&mut self, is_calm: bool) {
        if self.out.is_empty() {
            return;
        }
        let place = self.random.below(self.out.len());
        let (change, params) = self.out.remove(place);
        let outcome = match self.random.below(if is_calm { 1 } else { 6 }) {
            // It never got there.
            1 => Outcome::DidNotRun(WhyNot::NotReady),
            // It's lost on its way, or it's still under way.
            2 => {
                if self.random.once_in(2) {
                    self.computer.late.push(params);
                }
                Outcome::Unknown
            }
            // Only the answer is lost.
            3 => {
                self.computer.runs(&params, &mut self.random, is_calm);
                Outcome::Unknown
            }
            _ => {
                self.first_the_late_ones(&params);
                let outcome = self.computer.runs(&params, &mut self.random, is_calm);
                match self.random.below(if is_calm { 1 } else { 20 }) {
                    1 => Outcome::LeftOut,
                    2 => answer(&json!({ "state": "dancing" })),
                    _ => outcome,
                }
            }
        };
        if let Outcome::Ran(Answer::Body(body)) = &outcome {
            let body: Value = serde_json::from_slice(body).expect("it's JSON");
            if let Some(fonso) = body["result"]["agent_id"].as_str() {
                self.told.insert(fonso.to_owned());
            }
            self.says(format!("answered: {}", body["result"]));
        } else {
            self.says(format!("ended: {outcome:?}"));
        }
        self.event(Event::Ended(change, outcome));
    }

    /// A second request waits for the first one under the same key.
    fn first_the_late_ones(&mut self, params: &str) {
        let late = std::mem::take(&mut self.computer.late);
        let (first, others): (Vec<_>, Vec<_>) = late.into_iter().partition(|its| its == params);
        self.computer.late = others;
        for params in first {
            self.computer.runs(&params, &mut self.random, false);
        }
    }

    fn types(&mut self, field: Field) {
        let Some(form) = &self.form else {
            return;
        };
        let text = match field {
            Field::Purpose => self
                .random
                .one_of(&["The signs.", "The boats.", "The tides."]),
            Field::Name => self.random.one_of(&["Kestrel", "Dunlin"]),
        };
        let number = match field {
            Field::Purpose => form.page().purpose.number,
            Field::Name => form.page().name.number,
        };
        self.tell(Form::Typed {
            field,
            number,
            text: text.into(),
        });
    }

    fn presses(&mut self) {
        let Some(form) = &self.form else {
            return;
        };
        let page = form.page().number;
        // Sometimes it's a finger that comes down twice, or a page that has changed a moment ago.
        let page = page.saturating_sub(self.random.below(2) as u64);
        for _ in 0..1 + self.random.below(2) {
            self.tell(Form::Hire { page });
        }
    }

    /// What the person does with the page of a hire.
    fn reads_the_hire(&mut self) {
        let page = self.form.as_ref().and_then(|form| form.page().hire.clone());
        let Some(page) = page else {
            return;
        };
        self.tell(Form::Seen);
        if page.offers.try_again {
            self.tell(Form::TryAgain);
        } else if page.offers.back {
            self.tell(Form::Back);
        } else if page.steps != Some([Mark::Runs, Mark::Waits, Mark::Waits, Mark::Waits]) {
            // It's hired, or stopped for good. The page closes, and Android forgets it.
            self.form = None;
            self.saved = None;
        }
    }

    fn waits(&mut self, span: Millis) {
        let end = self.now + span;
        while let Some(at) = self.changes.wake_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            self.event(Event::Tick);
        }
        self.now = end;
    }

    fn step(&mut self) {
        match self.random.below(40) {
            0..=11 => self.does_one(),
            12..=16 => self.one_ends(false),
            17..=19 => {
                let span = self.random.between(1, 30 * SECOND);
                self.waits(span);
            }
            20..=22 => match self.form {
                Some(_) => self.presses(),
                None => self.opens(),
            },
            23..=26 => self.reads_the_hire(),
            27 => self.types(Field::Purpose),
            28 => self.types(Field::Name),
            29 => {
                self.is_up = !self.is_up;
                self.event(match self.is_up {
                    true => Event::SessionUp(MAC),
                    false => Event::SessionDown(MAC),
                });
            }
            30 => {
                self.in_front = !self.in_front;
                self.event(Event::InFront(self.in_front));
                if !self.in_front {
                    // Android asks for it when the app leaves the front, and at no other time.
                    self.saved = self.form.as_ref().map(Hiring::save);
                }
            }
            31 => self.computer.refuses = !self.computer.refuses,
            32 => self.computer.is_closed = self.random.once_in(2),
            33 => {
                if let Some(params) = self.computer.late.pop() {
                    self.says("a late one arrives");
                    self.computer.runs(&params, &mut self.random, false);
                }
            }
            34 => {
                self.says("the app ends");
                for (_, params) in std::mem::take(&mut self.out) {
                    // Nobody hears of them any more.
                    if self.random.once_in(2) {
                        self.computer.late.push(params);
                    }
                }
                self.starts();
            }
            _ => self.does_one(),
        }
        self.is_right();
    }

    fn is_right(&self) {
        let mut seen = BTreeSet::new();
        for key in &self.computer.fonsos {
            assert!(
                self.pressed.contains_key(key),
                "nobody has pressed for {key}"
            );
            assert!(seen.insert(key), "two Fonsos for {key}\n{}", self.story());
        }
        self.page_is_true();
    }

    /// Everything works from now on, and the person goes on until the Fonso is there.
    fn ends_well(&mut self) {
        self.computer.refuses = false;
        self.computer.is_closed = false;
        self.in_front = true;
        self.event(Event::InFront(true));
        self.is_up = true;
        self.event(Event::SessionUp(MAC));
        for _ in 0..200 {
            while !self.to_do.is_empty() {
                self.does_one();
            }
            self.one_ends(true);
            if self.form.is_none() {
                self.opens();
            }
            let hire = self
                .form
                .as_ref()
                .and_then(|form| form.page().hire.as_ref());
            match hire {
                Some(hire) if hire.offers.open.is_some() => return,
                Some(_) => self.reads_the_hire(),
                None => self.presses(),
            }
            self.is_right();
            while !self.to_do.is_empty() {
                self.does_one();
            }
            self.waits(MINUTE);
        }
        panic!("it never ends\n{}", self.story());
    }

    fn story(&self) -> String {
        self.story.join("\n")
    }
}

#[test]
fn one_press_never_hires_two() {
    cases("one_press_never_hires_two", 600, |case| {
        let mut world = World::new(case);
        for _ in 0..250 {
            world.step();
        }
        world.ends_well();
    });
}

/// The world is only worth something if the bad things happen in it.
#[test]
fn the_world_loses_stops_refuses_and_ends() {
    let mut seen = BTreeMap::new();
    for case in 0..300 {
        let mut world = World::new(case);
        for _ in 0..250 {
            world.step();
        }
        let story = world.story();
        for word in [
            "the app ends",
            "a late one arrives",
            "ended: Unknown",
            "\"state\":\"failed\"",
            "\"code\":\"folder_not_approved\"",
            "\"code\":\"caller_not_admitted\"",
            "\"state\":\"abandoned\"",
            "\"state\":\"started\"",
            "instead of Some",
            "Exists(",
            "NotStored",
        ] {
            *seen.entry(word).or_insert(0) += story.matches(word).count();
        }
    }
    assert!(seen.values().all(|times| *times >= 10), "{seen:?}");
}
