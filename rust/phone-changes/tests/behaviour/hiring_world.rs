//! The random world of the hires: the real form, the real sends, a storage, and two computers that lose requests and answers, stop
//! between two steps, refuse, and repeat a refusal for the same key. The app can end between any two things that it does. The person picks
//! another place at any moment: between two answers, during a hire, and before and after the app ends.
//!
//! After every step:
//!
//! - There's at most one Fonso for each press, and none that nobody has pressed for.
//! - Nothing is ever sent with a value that wasn't in the form at the press, and the bytes of a key never change.
//! - Unless the person has changed something, no new key goes out while somebody may have been hired under the old one.
//! - A hire that another one has replaced never goes out again by itself.
//! - A hire goes to the place and the computer that were on the page that was pressed.
//! - Nothing of another computer stands on the page: no persona, no model, no runner, and no name made after a head elsewhere.
//! - The page says that somebody exists only when the computer has said so to this phone.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use phone_changes::{
    Action, Answer, ChangeId, Changes, CommandId, ComputerId, Event, Found, Hire, HireLine, Millis,
    Now, Order, Outcome, StorageTrouble, WhyNot,
};
use phone_hiring::{
    Action as Does, Chosen, Event as Form, Field, FormPage, HireRequest, Hiring, InWorkspace, Mark,
    Model, Opening, Place, PlaceKind, Runner, Saved, Stage, Standing, Where,
};
use phone_views::{Asker, ComputerName, Face};
use serde_json::{Value, json};

use crate::support::{MAC, MINUTE, REAL, Random, SECOND, cases};

/// The second computer.
const ATTIC: ComputerId = ComputerId(MAC.0 + 1);

/// Everything that can be picked: two projects under a head, one without a head that both computers have, a workspace, only a workspace, and
/// nothing.
const PLACES: usize = 7;

/// What a computer has for the form: its models, its personas, and the runners.
struct Has {
    models: [&'static str; 2],
    personas: [&'static str; 2],
    runners: [&'static str; 2],
}

const STUDIO_HAS: Has = Has {
    models: ["large", "small"],
    personas: ["swe-head", "writer"],
    runners: ["opencode2", "broca"],
};
const ATTIC_HAS: Has = Has {
    models: ["tiny", "small"],
    personas: ["painter", "writer"],
    runners: ["broca", "claude-code"],
};

fn key_of(computer: ComputerId) -> &'static str {
    match computer == MAC {
        true => "key-of-studio",
        false => "key-of-attic",
    }
}

fn has(computer: &str) -> &'static Has {
    match computer {
        "key-of-studio" => &STUDIO_HAS,
        "key-of-attic" => &ATTIC_HAS,
        other => panic!("no computer {other}"),
    }
}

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
    /// The first part of the ids of its Fonsos.
    name: &'static str,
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
        Some(format!("{}_{place}", self.name))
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
                    stopped["agent_id"] = format!("{}_{}", self.name, place.expect("one")).into();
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
                let id = format!("{}_{}", self.name, place.expect("one"));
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
    computers: [Computer; 2],

    // What outlives the app.
    lines: BTreeMap<String, HireLine>,
    /// What Android has kept of the form, perhaps a while ago.
    saved: Option<Saved>,

    // The app.
    changes: Changes,
    form: Option<Hiring>,
    to_do: VecDeque<Action>,
    /// What is out at the computer.
    out: Vec<(ChangeId, ComputerId, String)>,
    /// What the form has asked a computer for and hasn't heard. It can be about a computer that isn't chosen any more.
    asked: Vec<Does>,
    is_up: [bool; 2],
    in_front: bool,

    // What has happened.
    commands: u64,
    /// The computer and the bytes of each key, as they were at the press.
    pressed: BTreeMap<String, (ComputerId, String)>,
    replaced: BTreeSet<String>,
    /// The Fonsos that the computer has named to this phone.
    told: BTreeSet<String>,
    story: Vec<String>,
}

fn at(computer: ComputerId) -> usize {
    usize::from(computer != MAC)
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
            computers: ["studio", "attic"].map(|name| Computer {
                name,
                ..Computer::default()
            }),
            lines: BTreeMap::new(),
            saved: None,
            changes,
            form: None,
            to_do: VecDeque::new(),
            out: Vec::new(),
            asked: Vec::new(),
            is_up: [false; 2],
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
        self.asked.clear();
        self.event(Event::VaultFound(Vec::new()));
        self.event(Event::InFront(self.in_front));
        for computer in [MAC, ATTIC] {
            if self.is_up[at(computer)] {
                self.event(Event::SessionUp(computer));
            }
        }
        let form = self.saved.as_ref().and_then(Hiring::restore);
        if let Some((form, output)) = form {
            self.form = Some(form);
            self.asks(output.actions);
        } else {
            self.form = None;
        }
        let lines = self.lines.values().cloned().collect();
        self.event(Event::HiresFound(lines));
        while !self.to_do.is_empty() {
            self.does_one();
        }
        if self.random.once_in(3) {
            self.picks();
        }
        self.tell(Form::HiresAreKnown);
        if self.random.once_in(2) {
            self.gets_everything();
        }
    }

    fn opens(&mut self) {
        let opening = Opening {
            id: std::array::from_fn(|_| self.random.below(256) as u8),
            at: self.random_place(),
            creature: phone_hiring::Creature {
                kind: "creature.wild".into(),
                version: 5,
                seed: std::array::from_fn(|_| self.random.below(256) as u8),
            },
            proposal: None,
        };
        let (form, output) = Hiring::open(opening);
        self.form = Some(form);
        self.asks(output.actions);
        if !self.random.once_in(4) {
            self.gets_everything();
        }
        self.types(Field::Purpose);
    }

    fn random_place(&mut self) -> Where {
        let place = self.random.below(PLACES);
        self.place(place)
    }

    fn place(&mut self, place: usize) -> Where {
        let harbour = InWorkspace::In {
            id: "w-harbour".into(),
            name: "Harbour".into(),
        };
        let project = |id: &str, head: Option<Asker>| PlaceKind::Project {
            id: id.into(),
            head,
        };
        let (kind, computer) = match place {
            0 => (project("p-walk", Some(asker("agent_j", "Juniper"))), MAC),
            1 => (project("p-boats", Some(asker("agent_w", "Wren"))), ATTIC),
            2 => (project("p-cove", None), MAC),
            3 => (project("p-cove", None), ATTIC),
            4 => {
                let heads = vec![asker("agent_t", "Tally")];
                let id = "w-harbour".into();
                (PlaceKind::Workspace { id, heads }, MAC)
            }
            5 => return Where::Workspace(harbour),
            _ => return Where::Nowhere,
        };
        let key = key_of(computer);
        let runner = |harness: &str| Runner {
            harness: harness.into(),
            name: harness.into(),
        };
        Where::Here(Box::new(Chosen {
            computer: key.into(),
            computer_name: ComputerName {
                name: key.into(),
                mark: None,
            }
            .into(),
            place: Place {
                name: "Harbour walk".into(),
                workspace: harbour,
                folders: vec!["/work".into()],
                has_own_folder: false,
                kind,
            },
            reports_to: None,
            taken_names: Vec::new(),
            runners: has(key).runners.map(runner).into(),
        }))
    }

    /// The person picks another place.
    fn picks(&mut self) {
        let to = self.random_place();
        let before = self.form.as_ref().map(|form| form.page().clone());
        self.says(format!("picks {to:?}"));
        self.tell(Form::Place(to));
        let after = self.form.as_ref().map(|form| form.page().clone());
        if let Some((before, after)) = before.zip(after)
            && before.hire.is_some()
        {
            assert_eq!(before, after, "it moved during a hire\n{}", self.story());
        }
    }

    /// What the form wants from its computer comes later, or never.
    fn asks(&mut self, actions: Vec<Does>) {
        let is_question = |action: &Does| {
            matches!(
                action,
                Does::ReadPersonas { .. } | Does::ReadModels { .. } | Does::ReadMadeOf { .. }
            )
        };
        self.asked.extend(actions.into_iter().filter(is_question));
    }

    /// One of the questions is answered, not always the oldest.
    fn one_is_answered(&mut self) {
        if self.asked.is_empty() {
            return;
        }
        let at = self.random.below(self.asked.len());
        match self.asked.remove(at) {
            Does::ReadPersonas { computer } => {
                let choices = has(computer.as_str()).personas.map(|id| {
                    json!({ "id": id, "title": format!("{id} of {computer}"), "selectable": true, "source": { "kind": "builtin" } })
                });
                let body = json!({ "choices": choices }).to_string().into_bytes();
                self.tell(Form::Personas {
                    computer,
                    body: Some(body),
                });
            }
            Does::ReadModels { computer, harness } => {
                let models = has(computer.as_str()).models.map(|name| Model {
                    provider: "anthropic".into(),
                    model: name.into(),
                    name: format!("{name} of {computer}").into(),
                    note: None,
                    only_by_hand: false,
                });
                self.tell(Form::Models {
                    computer,
                    harness,
                    models: Some(models.into()),
                    why: None,
                });
            }
            Does::ReadMadeOf { computer, persona } => {
                // So many that everybody sees whose they are.
                let capabilities = computer.as_str().len();
                self.tell(Form::MadeOf {
                    computer,
                    persona,
                    made_of: Some(phone_hiring::MadeOf {
                        capabilities,
                        flows: 0,
                        skills: None,
                    }),
                });
            }
            other => panic!("nobody answers {other:?}"),
        }
    }

    /// They take another one of what there is to choose.
    fn chooses(&mut self) {
        let Some(page) = self.form.as_ref().map(|form| form.page().clone()) else {
            return;
        };
        let number = self.random.below(8);
        let of = |many: usize| number % many.max(1);
        let event = match self.random.below(4) {
            0 => (page.runners.get(of(page.runners.len())))
                .map(|row| Form::Runner(row.runner.harness.clone())),
            1 => (page.personas.get(of(page.personas.len())))
                .map(|row| Form::Persona(row.persona.id.clone())),
            2 => page.reports_to.map(|its| {
                let heads = its.heads;
                Form::ReportsTo(
                    heads
                        .first()
                        .filter(|_| number.is_multiple_of(2))
                        .map(|head| head.fonso.clone()),
                )
            }),
            _ => (page.models.get(of(page.models.len()))).map(|row| Form::Model {
                provider: row.model.provider.clone(),
                model: row.model.model.clone(),
            }),
        };
        if let Some(event) = event {
            self.tell(event);
        }
    }

    fn gets_everything(&mut self) {
        while !self.asked.is_empty() {
            self.one_is_answered();
        }
        let Some(form) = &self.form else {
            return;
        };
        let fingerprint = form.page().creature.clone();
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
                Does::ReadPersonas { .. } | Does::ReadModels { .. } | Does::ReadMadeOf { .. } => {
                    self.asks(vec![action])
                }
                Does::Draw(_) => {}
                Does::Register(_) => panic!("this world only has existing projects"),
            }
        }
        self.page_is_true();
    }

    /// The person has pressed "Hire" on this page.
    fn hires(&mut self, request: HireRequest, page: &FormPage) {
        self.says(format!("pressed: {request:?}"));
        let words = words(&request.params);
        assert_eq!(words["name"], page.name.text.as_str().trim());
        let purpose = page.purpose.text.as_str().trim();
        assert_eq!(words["purpose"].as_str().unwrap_or_default(), purpose);
        let computer = page.computer.as_ref().expect("a computer");
        assert_eq!(request.computer.as_str(), &*computer.name);
        let model = format!(
            "{} of {}",
            words["model"]["model"].as_str().expect("one"),
            computer.name
        );
        assert_eq!(model, *page.model.clone().expect("a model"));
        let persona = words["persona"].as_str().expect("one");
        match &page.persona.title {
            Some(title) => assert_eq!(**title, format!("{persona} of {}", computer.name)),
            None => assert_eq!(persona, "swe-head"),
        }
        let expected = match &page.place.as_ref().expect("a place").kind {
            PlaceKind::Project { id, head: Some(_) } => json!({ "project_id": id, "hire": true }),
            PlaceKind::Project { id, head: None } => json!({ "project_id": id }),
            PlaceKind::Workspace { id, .. } => {
                let mut placement = json!({ "role": "workspace_head", "workspace_id": id });
                let reports_to = page.reports_to.as_ref().expect("a choice");
                if let Some(head) = &reports_to.now {
                    placement["reports_to"] = head.as_str().into();
                }
                placement
            }
            PlaceKind::New { .. } => panic!("the hire needs an existing project"),
        };
        assert_eq!(words["placement"], expected);
        let computer = match request.computer.as_str() == key_of(MAC) {
            true => MAC,
            false => ATTIC,
        };
        let sent = (computer, request.params.clone());
        if let Some(before) = self.pressed.get(&request.key) {
            assert_eq!(*before, sent, "{}", self.story());
        } else {
            for (key, (its, bytes)) in &self.pressed {
                let is_unchanged = *its == computer && self::words(bytes) == words;
                // One that the person has replaced with other words is forgotten. An old form can still bring its words back.
                let is_forgotten = self.replaced.contains(key);
                assert!(
                    !is_unchanged || is_forgotten || !self.computers[at(*its)].may_hire(key),
                    "{key} may have hired, and nothing was changed\n{}",
                    self.story()
                );
            }
        }
        self.pressed.insert(request.key.clone(), sent);
        // The person may press for an old one again: Android has brought back a form from before.
        self.replaced.remove(&request.key);
        self.commands += 1;
        self.event(Event::Hire {
            id: CommandId(self.commands),
            again: false,
            hire: Hire {
                key: request.key,
                computer,
                params: request.params,
                standing: request.standing,
                instead_of: request.instead_of,
            },
        });
    }

    fn page_is_true(&self) {
        if let Some(form) = &self.form {
            self.page_is_of_its_place(form.page());
        }
        let page = self.form.as_ref().and_then(|form| form.page().hire.clone());
        let Some(page) = page else {
            return;
        };
        let key = self.form.as_ref().and_then(Hiring::key).expect("a key");
        let its = self.computers.iter().find_map(|its| its.fonso(key));
        let is_told = its.is_some_and(|fonso| self.told.contains(&fonso));
        let claims = page.exists.is_some()
            || page.offers.open.is_some()
            || page.steps.is_some_and(|steps| steps[3] == Mark::Done);
        assert!(!claims || is_told, "nobody has said that\n{}", self.story());
    }

    /// Nothing of another computer stands there.
    fn page_is_of_its_place(&self, page: &FormPage) {
        let story = || self.story();
        let Some(computer) = &page.computer else {
            assert_eq!(page.place, None);
            let is_empty = page.models.is_empty()
                && page.personas.is_empty()
                && page.runners.is_empty()
                && page.model.is_none()
                && page.persona.title.is_none()
                && page.made_of.is_none();
            assert!(is_empty, "{page:?} without a computer\n{}", story());
            return;
        };
        let own = format!(" of {}", computer.name);
        let models = page.models.iter().map(|row| &row.model.name);
        for name in models.chain(page.personas.iter().map(|row| &row.persona.title)) {
            assert!(name.ends_with(&own), "{name} at {own}\n{}", story());
        }
        // Before its lists have come, a form that Android has brought back only knows the ids of what was chosen.
        for name in page.model.iter().chain(&page.persona.title) {
            assert!(
                name.ends_with(&own) || !name.contains(" of "),
                "{name} at {own}\n{}",
                story()
            );
        }
        let runners: Vec<_> = page
            .runners
            .iter()
            .map(|row| &*row.runner.harness)
            .collect();
        assert_eq!(runners, has(&computer.name).runners);
        if let Some(made_of) = page.made_of {
            assert_eq!(made_of.capabilities, computer.name.len());
        }
        let place = page.place.as_ref().expect("a place");
        let head = match &place.kind {
            PlaceKind::Project { head, .. } => head.as_ref().and_then(|head| head.name.as_deref()),
            PlaceKind::Workspace { .. } | PlaceKind::New { .. } => None,
        };
        let name = page.name.text.as_str();
        let is_typed = ["Kestrel", "Dunlin"].contains(&name);
        let made = head.map(|head| format!("{head}-2")).unwrap_or_default();
        assert!(
            is_typed || name == made,
            "{name} under {head:?}\n{}",
            story()
        );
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
                computer,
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
                    Some(&(computer, call.params.clone())),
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
                let on = if computer == MAC { "studio" } else { "attic" };
                self.says(format!("sent to the {on}: {key}"));
                if words["placement"]["project_id"].is_string()
                    && words["placement"]["hire"].is_null()
                {
                    self.says("without a head");
                }
                self.out.push((change, computer, call.params));
            }
            Action::Hire {
                key,
                computer,
                facts,
                now,
            } => {
                self.says(format!("{key}: {now:?}"));
                if let Standing::Exists(fonso) = &now.standing {
                    assert!(self.told.contains(fonso), "{}", self.story());
                }
                if self.form.is_none() && matches!(now.stage, Stage::Rests(_)) {
                    // It stands at the end of the row "Hire a Fonso…", and the person reads it there.
                    self.event(Event::HireSeen(key.clone()));
                }
                self.tell(Form::Hired {
                    key,
                    computer: key_of(computer).into(),
                    facts,
                    now,
                });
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
        let (change, computer, params) = self.out.remove(place);
        let its = at(computer);
        let outcome = match self.random.below(if is_calm { 1 } else { 6 }) {
            // It never got there.
            1 => Outcome::DidNotRun(WhyNot::NotReady),
            // It's lost on its way, or it's still under way.
            2 => {
                if self.random.once_in(2) {
                    self.computers[its].late.push(params);
                }
                Outcome::Unknown
            }
            // Only the answer is lost.
            3 => {
                self.computers[its].runs(&params, &mut self.random, is_calm);
                Outcome::Unknown
            }
            _ => {
                self.first_the_late_ones(its, &params);
                let outcome = self.computers[its].runs(&params, &mut self.random, is_calm);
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
    fn first_the_late_ones(&mut self, computer: usize, params: &str) {
        let its = &mut self.computers[computer];
        let late = std::mem::take(&mut its.late);
        let (first, others): (Vec<_>, Vec<_>) = late.into_iter().partition(|its| its == params);
        its.late = others;
        for params in first {
            its.runs(&params, &mut self.random, false);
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

    /// They fill in what is missing, and press. Not always: a press on a form that isn't complete has to hire nobody.
    fn completes_and_presses(&mut self) {
        if !self.random.once_in(4) {
            self.completes();
        }
        self.presses();
    }

    fn completes(&mut self) {
        self.gets_everything();
        let Some(page) = self.form.as_ref().map(|form| form.page().clone()) else {
            return;
        };
        if page.place.is_none() {
            let place = self.random.below(5);
            let place = self.place(place);
            self.tell(Form::Place(place));
            self.gets_everything();
        }
        let is_nameless = |form: &Hiring| form.page().name.text.as_str().is_empty();
        if self.form.as_ref().is_some_and(is_nameless) {
            self.types(Field::Name);
        }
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
        match self.random.below(48) {
            0..=11 => self.does_one(),
            12..=16 => self.one_ends(false),
            17..=19 => {
                let span = self.random.between(1, 30 * SECOND);
                self.waits(span);
            }
            20..=22 => match self.form {
                Some(_) => self.completes_and_presses(),
                None => self.opens(),
            },
            23..=26 => self.reads_the_hire(),
            27 => self.types(Field::Purpose),
            28 => self.types(Field::Name),
            29 => {
                let computer = if self.random.once_in(2) { MAC } else { ATTIC };
                let is_up = &mut self.is_up[at(computer)];
                *is_up = !*is_up;
                self.event(match self.is_up[at(computer)] {
                    true => Event::SessionUp(computer),
                    false => Event::SessionDown(computer),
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
            31 => {
                let its = self.random.below(2);
                self.computers[its].refuses = !self.computers[its].refuses;
            }
            32 => {
                let its = self.random.below(2);
                self.computers[its].is_closed = self.random.once_in(2);
            }
            33 => {
                let its = self.random.below(2);
                if let Some(params) = self.computers[its].late.pop() {
                    self.says("a late one arrives");
                    self.computers[its].runs(&params, &mut self.random, false);
                }
            }
            34 => {
                self.says("the app ends");
                for (_, computer, params) in std::mem::take(&mut self.out) {
                    // Nobody hears of them any more.
                    if self.random.once_in(2) {
                        self.computers[at(computer)].late.push(params);
                    }
                }
                self.starts();
            }
            35..=36 => self.picks(),
            37..=41 => self.one_is_answered(),
            42 => self.chooses(),
            43 => self.gets_everything(),
            _ => self.does_one(),
        }
        self.is_right();
    }

    fn is_right(&self) {
        let mut seen = BTreeSet::new();
        for (its, computer) in self.computers.iter().zip([MAC, ATTIC]) {
            for key in &its.fonsos {
                let pressed = self.pressed.get(key).map(|(computer, _)| *computer);
                assert_eq!(
                    pressed,
                    Some(computer),
                    "nobody has pressed for {key} there"
                );
                assert!(seen.insert(key), "two Fonsos for {key}\n{}", self.story());
            }
        }
        self.page_is_true();
    }

    /// Everything works from now on, and the person goes on until the Fonso is there.
    fn ends_well(&mut self) {
        for its in &mut self.computers {
            (its.refuses, its.is_closed) = (false, false);
        }
        self.in_front = true;
        self.event(Event::InFront(true));
        self.is_up = [true; 2];
        for computer in [MAC, ATTIC] {
            self.event(Event::SessionUp(computer));
        }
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
                None => {
                    self.completes();
                    self.presses();
                }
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

/// The same with many more lives, for whoever has changed something about it.
#[test]
#[ignore = "it takes minutes"]
fn one_press_never_hires_two_in_many_lives() {
    let lives = 200_000;
    let threads = std::thread::available_parallelism().map_or(2, |its| its.get() as u64);
    std::thread::scope(|scope| {
        for thread in 0..threads {
            scope.spawn(move || {
                for case in (thread..lives).step_by(threads as usize) {
                    let mut world = World::new(1_000_000 + case);
                    for _ in 0..250 {
                        world.step();
                    }
                    world.ends_well();
                }
            });
        }
    });
    println!("{lives} worlds with 250 steps each");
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
            "picks Here",
            "picks Workspace",
            "picks Nowhere",
            "sent to the attic",
            "without a head",
        ] {
            *seen.entry(word).or_insert(0) += story.matches(word).count();
        }
    }
    assert!(seen.values().all(|times| *times >= 10), "{seen:?}");
}
