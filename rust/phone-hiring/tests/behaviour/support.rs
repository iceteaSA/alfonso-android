//! The recorded samples, and an invented harbour with its Fonsos.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_hiring::{
    Action, Chosen, Creature, Event, Field, HireFacts, HireNow, HireRequest, Hiring, InWorkspace,
    Model, Names, Opening, Output, Place, PlaceKind, Proposal, Runner, Stage, Standing, Where,
};
use phone_merge::ComputerKey;
use phone_views::{Asker, ComputerName, Face};
use serde_json::{Map, Value, json};

pub const APP: &str = "hire-app-v1/samples.json";
pub const PERSONA: &str = "hire-persona-v1/samples.json";

/// All cases of a file, by their names.
pub fn samples(path: &str) -> Map<String, Value> {
    let path = format!("{}/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).expect(&path);
    match serde_json::from_str(&text).expect(&path) {
        Value::Object(cases) => cases,
        _ => panic!("no cases in {path}"),
    }
}

pub fn sample(path: &str, name: &str) -> Value {
    samples(path)[name].clone()
}

pub fn bytes(value: &Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

pub fn asker(id: &str, name: &str) -> Asker {
    Asker {
        fonso: id.into(),
        name: Some(name.into()),
        face: Face::default(),
    }
}

pub fn named(name: &str) -> Arc<ComputerName> {
    Arc::new(ComputerName {
        name: name.into(),
        mark: None,
    })
}

pub fn studio() -> ComputerKey {
    "key-of-studio".into()
}

fn harbour() -> InWorkspace {
    InWorkspace::In {
        id: "workspace-ocean".into(),
        name: "Harbour".into(),
    }
}

/// "Lighthouse", a project that nobody leads.
pub fn without_a_head() -> Place {
    Place {
        kind: PlaceKind::Project {
            id: "project-cove".into(),
            head: None,
        },
        name: "Lighthouse".into(),
        workspace: InWorkspace::Nowhere,
        folders: Vec::new(),
        has_own_folder: true,
    }
}

/// "Harbour walk", with Juniper as its head.
pub fn project() -> Place {
    Place {
        kind: PlaceKind::Project {
            id: "project-reef".into(),
            head: Some(asker("agent_00000002", "Juniper")),
        },
        name: "Harbour walk".into(),
        workspace: harbour(),
        folders: vec!["/work/harbour".into()],
        has_own_folder: false,
    }
}

/// The workspace "Harbour", with two heads.
pub fn workspace() -> Place {
    Place {
        kind: PlaceKind::Workspace {
            id: "workspace-ocean".into(),
            heads: vec![
                asker("agent_00000003", "Tally"),
                asker("agent_00000005", "Wren"),
            ],
        },
        name: "Harbour".into(),
        workspace: harbour(),
        folders: vec!["/work".into()],
        has_own_folder: false,
    }
}

/// The names of everything in the samples.
pub fn names() -> Names {
    let of = |all: &[(&str, &str)]| -> BTreeMap<String, Arc<str>> {
        let all = all.iter();
        all.map(|(id, name)| ((*id).into(), (*name).into()))
            .collect()
    };
    let fonsos = [
        asker("agent_00000002", "Juniper"),
        asker("agent_00000003", "Tally"),
    ];
    Names {
        projects: of(&[("project-reef", "Harbour walk")]),
        workspaces: of(&[("workspace-ocean", "Harbour")]),
        fonsos: (fonsos.into_iter())
            .map(|asker| (asker.fonso.clone(), asker))
            .collect(),
        heads: [("project-reef".into(), "agent_00000002".into())].into(),
        runners: of(&[("opencode2", "OpenCode"), ("broca", "Model Runner")]),
        models: of(&[("anthropic/claude-opus-4-7", "Opus 4.7")]),
        personas: of(&[("@cortexkit/persona-swe-head", "SWE head")]),
        working: BTreeMap::new(),
        is_reading: false,
    }
}

pub fn runners() -> Vec<Runner> {
    let all = [("opencode2", "OpenCode"), ("broca", "Model Runner")];
    all.map(|(harness, name)| Runner {
        harness: harness.into(),
        name: name.into(),
    })
    .into()
}

pub fn model(name: &str) -> Model {
    Model {
        provider: "anthropic".into(),
        model: name.into(),
        name: name.to_uppercase().into(),
        note: None,
        only_by_hand: name.starts_with("old"),
    }
}

/// This place at a computer.
pub fn chosen(place: Place, computer: &str) -> Chosen {
    Chosen {
        computer: format!("key-of-{computer}").into(),
        computer_name: named(computer),
        place,
        reports_to: None,
        taken_names: vec!["Juniper".into(), "Tally".into()],
        runners: runners(),
    }
}

pub fn at(place: Place, computer: &str) -> Where {
    Where::Here(Box::new(chosen(place, computer)))
}

pub fn opening(place: Place) -> Opening {
    Opening {
        id: [3; 32],
        at: at(place, "studio"),
        creature: Creature {
            kind: "creature.wild".into(),
            version: 5,
            seed: [1; 32],
        },
        proposal: None,
    }
}

/// The form for a proposal that a question carries.
pub fn change_first(record: &Value) -> Opening {
    let proposal = Proposal::read(record).expect("a proposal");
    let place = Place::of_proposal(&proposal, &names()).expect("its names are known");
    let question = record["requestID"].as_str().expect("an id").into();
    Opening {
        proposal: Some((question, proposal)),
        ..opening(place)
    }
}

/// The form on a phone.
pub struct Phone {
    pub hiring: Hiring,
    /// Everything that was to be done since it was looked at last.
    pub actions: Vec<Action>,
    /// The keys that were seen so far. Nobody can read them, so the tests call them "key-1", "key-2" and so on. A form that has come back
    /// takes the list along.
    pub keys: Vec<String>,
    /// What went out last under each key.
    pub sent: BTreeMap<String, (ComputerKey, Arc<HireFacts>)>,
}

impl Phone {
    pub fn opens(opening: Opening) -> Self {
        Self::with(Hiring::open(opening))
    }

    pub fn with((hiring, output): (Hiring, Output)) -> Self {
        Self {
            hiring,
            actions: output.actions,
            keys: Vec::new(),
            sent: BTreeMap::new(),
        }
    }

    /// The test's name for a key.
    pub fn name(&mut self, key: &str) -> String {
        let known = self.keys.iter().position(|its| its == key);
        let place = known.unwrap_or_else(|| {
            self.keys.push(key.to_owned());
            self.keys.len() - 1
        });
        format!("key-{}", place + 1)
    }

    /// The key behind a name. Any other text stands for itself.
    pub fn key(&self, name: &str) -> String {
        let place = name
            .strip_prefix("key-")
            .and_then(|it| it.parse::<usize>().ok());
        let key = place.and_then(|place| self.keys.get(place - 1));
        key.cloned().unwrap_or_else(|| name.to_owned())
    }

    /// The name of the key of the form's last hire.
    pub fn last(&mut self) -> Option<String> {
        let key = self.hiring.key()?.to_owned();
        Some(self.name(&key))
    }

    fn named(&mut self, action: Action) -> Action {
        match action {
            Action::Hire(request) => {
                let key = self.name(&request.key);
                Action::Hire(HireRequest {
                    params: request.params.replace(&request.key, &key),
                    instead_of: request.instead_of.map(|old| self.name(&old)),
                    key,
                    ..request
                })
            }
            Action::TryAgain(key) => Action::TryAgain(self.name(&key)),
            Action::Seen(key) => Action::Seen(self.name(&key)),
            other => other,
        }
    }

    /// Everything that was asked for has come.
    pub fn ready(opening: Opening) -> Self {
        let mut phone = Self::opens(opening);
        phone.gets_everything();
        phone
    }

    pub fn gets_everything(&mut self) {
        let computer = self.hiring.computer().cloned().expect("a computer");
        self.does(Event::Personas {
            computer: computer.clone(),
            body: Some(personas()),
        });
        let harness = self.runner();
        self.does(Event::Models {
            computer,
            harness,
            models: Some(vec![
                model("old-one"),
                model("claude-opus-4-7"),
                model("small"),
            ]),
            why: None,
        });
        self.draws();
        self.actions.clear();
    }

    pub fn runner(&self) -> Arc<str> {
        let rows = &self.hiring.page().runners;
        let chosen = rows.iter().find(|row| row.is_chosen).expect("a runner");
        chosen.runner.harness.clone()
    }

    pub fn draws(&mut self) {
        let fingerprint = self.hiring.page().creature.clone();
        self.does(Event::Picture {
            fingerprint,
            is_there: true,
        });
    }

    pub fn does(&mut self, event: Event) -> &mut Self {
        let output = self.hiring.handle(event);
        for action in output.actions {
            let action = self.named(action);
            self.actions.push(action);
        }
        self
    }

    pub fn types(&mut self, field: Field, text: &str) -> &mut Self {
        let page = self.hiring.page();
        let number = match field {
            Field::Purpose => page.purpose.number,
            Field::Name => page.name.number,
        };
        self.does(Event::Typed {
            field,
            number,
            text: text.into(),
        })
    }

    /// The person presses "Hire" on the page that they see.
    pub fn presses(&mut self) -> Option<HireRequest> {
        let press = Event::Hire {
            page: self.hiring.page().number,
        };
        self.actions.clear();
        self.does(press);
        match &self.actions[..] {
            [] => None,
            [Action::Hire(request)] => {
                let facts = Arc::new(HireFacts::read(&request.params));
                let sent = (request.computer.clone(), facts);
                self.sent.insert(request.key.clone(), sent);
                Some(request.clone())
            }
            other => panic!("{other:?}"),
        }
    }

    /// The hire stands so now.
    pub fn stands(&mut self, key: &str, standing: Standing, stage: Stage) -> &mut Self {
        let sent = self.sent.get(key).cloned();
        let (computer, facts) = sent.unwrap_or_else(|| (studio(), Arc::default()));
        self.does(Event::Hired {
            key: self.key(key),
            computer,
            facts,
            now: HireNow { standing, stage },
        })
    }
}

pub fn personas() -> Vec<u8> {
    bytes(&json!({ "result": { "choices": [
        { "id": "@example/diver", "title": "Diver", "selectable": true, "source": { "kind": "catalog", "package": "@example/diver" } },
        { "id": "@cortexkit/persona-swe-head", "title": "SWE head", "selectable": true, "default": true,
          "source": { "kind": "catalog", "package": "@cortexkit/persona-swe-head" } },
        { "id": "mason", "title": "Mason", "selectable": false, "source": { "kind": "builtin" } },
    ] } }))
}

/// Everything that a hire carries beside its key.
pub fn words(request: &HireRequest) -> Value {
    let mut words = params(request);
    words["request_key"].take();
    words
}

pub fn params(request: &HireRequest) -> Value {
    serde_json::from_str(&request.params).expect("it's JSON")
}

pub const HIRING: Stage = Stage::Hiring {
    waits_for_computer: false,
};
