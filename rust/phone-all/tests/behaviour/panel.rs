//! The model of a Fonso in the toy world: Fonsos whose models are changed by the person and by other devices, and some whose program
//! chooses its model itself.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{OpenPanel, Panel, PanelPage};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, ComputerKey, Event, Facts, Failure, Feature, FleetRow, FonsoId, NextModel, Offers, Order,
    Random, StandIn, TapEnd,
};
use phone_panel::{Below, Choice, Line, ListIs, ModelsWhy, NotChanged, OnPanel, Page};
use serde_json::{Value, json};

use crate::answers;
use crate::by_hand::{PAGE, Phone, facts, fleet_row, fonso, later, not_there, studio, words};

const DETAILS: &str = include_str!(
    "../../../phone-panel/fixtures/runner-head-set-model-v1/details-pending-non-model.json"
);
const CHANGED: &str =
    include_str!("../../../phone-panel/fixtures/runner-head-set-model-v1/changed.json");

const EMPTY: &str =
    include_str!("../../../phone-panel/fixtures/route-head-choices-empty-v1/empty.json");

type Reached = Rc<RefCell<BTreeMap<&'static str, usize>>>;

/// What a Fonso runs with. It takes it along to another computer.
#[derive(Clone, Debug, PartialEq)]
struct Runs {
    module: &'static str,
    harness: Option<&'static str>,
    /// `None` for one whose program chooses its model itself.
    model: Option<Choice>,
    applied: Option<Choice>,
    /// Its row in the list is another one with each change.
    changes: i64,
}

struct Computers {
    runs: RefCell<BTreeMap<FonsoId, Runs>>,
    rows: RefCell<BTreeMap<FonsoId, (i64, Arc<FleetRow>)>>,
    /// Every model that some answer has named, by the Fonso and what the screen can call it.
    said: BTreeSet<(FonsoId, String)>,
    reached: Reached,
}

fn number(fonso: &FonsoId) -> usize {
    let at = fonso.as_str().rsplit('-').next();
    at.and_then(|at| at.parse().ok()).unwrap_or_default()
}

fn choice(model: &str) -> Choice {
    Choice {
        provider: answers::PROVIDER.into(),
        model: model.into(),
        variant: None,
        service_tier: None,
    }
}

impl Runs {
    fn begins(fonso: &FonsoId) -> Self {
        let (module, harness, model) = match number(fonso) % 3 {
            0 => ("broca", None, Some("claude-sonnet-4-5")),
            1 => ("thalamus-harness", Some("pi"), Some("only-pi")),
            _ => ("", None, None),
        };
        Self {
            module,
            harness,
            model: model.map(choice),
            applied: None,
            changes: 0,
        }
    }

    fn program(&self) -> &'static str {
        self.harness.unwrap_or("broca")
    }

    /// The new one waits for the next message.
    fn becomes(&mut self, model: Choice) {
        self.applied = self.model.replace(model);
        self.changes += 1;
    }
}

/// How the screen can call this model: by its name, or by its id as long as nobody has said the name.
fn called(model: &Choice) -> [String; 2] {
    let id = format!("{}/{}", model.provider, model.model);
    [answers::name(&id).unwrap_or_else(|| id.clone()), id]
}

fn body(value: &Value) -> Said {
    Said::Body(json!({ "result": value }).to_string().into())
}

impl Computers {
    fn new(reached: &Reached) -> Self {
        Self {
            runs: RefCell::default(),
            rows: RefCell::default(),
            said: BTreeSet::new(),
            reached: reached.clone(),
        }
    }

    fn reaches(&self, what: &'static str) {
        *self.reached.borrow_mut().entry(what).or_default() += 1;
    }

    fn of(&self, fonso: &FonsoId) -> Runs {
        let mut runs = self.runs.borrow_mut();
        let its = runs.entry(fonso.clone());
        its.or_insert_with(|| Runs::begins(fonso)).clone()
    }

    fn change(&mut self, fonso: &FonsoId, how: impl FnOnce(&mut Runs)) {
        let mut runs = self.of(fonso);
        how(&mut runs);
        self.runs.borrow_mut().insert(fonso.clone(), runs);
    }
}

impl Toy for Computers {
    type Feature = Panel;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenPanel> {
        let fonso = dice.one_of(&facts.fonsos)?.id.clone();
        Some(OpenPanel { fonso })
    }

    fn does(&mut self, page: &PanelPage, dice: &mut Dice) -> Option<OnPanel> {
        let list = &page.its.list;
        if list.is == ListIs::Failed {
            return Some(OnPanel::TriesAgain);
        }
        if !list.is_open {
            return Some(OnPanel::OpensList);
        }
        let row = dice.one_of(&list.rows).cloned();
        let Some(row) = row.filter(|_| !dice.once_in(6)) else {
            let search = ["", "sonnet", "ANTHROPIC", "nothing has this"];
            return Some(match dice.below(5) {
                0 => OnPanel::ClosesList,
                at => OnPanel::Searches(search[at - 1].into()),
            });
        };
        self.reaches("a tap");
        let (provider, model) = (row.provider, row.model);
        let effort = dice.one_of(&row.efforts).cloned();
        let speed = dice.one_of(&row.speeds).cloned();
        Some(match (dice.below(3), effort, speed) {
            (0, Some(chip), _) => OnPanel::TapsEffort {
                provider,
                model,
                effort: chip.effort,
            },
            (1, _, Some(chip)) => OnPanel::TapsSpeed {
                provider,
                model,
                speed: chip.speed,
            },
            _ => OnPanel::TapsRow { provider, model },
        })
    }

    fn answers(&mut self, _: &ComputerKey, call: &Call) -> Said {
        if let Some(answer) = answers::answer(call) {
            return answer.unwrap_or_else(|why| panic!("{why}"));
        }
        assert_eq!(
            (call.service, call.operation),
            ("prefrontal", "agent.details")
        );
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let fonso: FonsoId = params["agentId"].as_str().expect("an id").into();
        let runs = self.of(&fonso);
        let sample: Value = serde_json::from_str(DETAILS).expect("it's JSON");
        let mut details = sample["reply"].clone();
        let all = details.as_object_mut().expect("an object");
        let members = [
            ("runnerHeadModel", json!(runs.model)),
            ("appliedRunnerHeadModel", json!(runs.applied)),
            (
                "runnerModule",
                json!(runs.model.as_ref().map(|_| runs.module)),
            ),
            ("runnerHarness", json!(runs.harness)),
        ];
        for (name, value) in members {
            assert!(all.contains_key(name), "a computer has it, too");
            // A computer leaves out what it doesn't have.
            all.insert(name.to_owned(), value);
            all.retain(|_, value| !value.is_null());
        }
        for name in runs.model.iter().flat_map(called) {
            self.said.insert((fonso.clone(), name));
        }
        body(&details)
    }

    fn frame(&mut self, _: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        panic!("nothing is watched, and not {}", call.operation);
    }

    fn changes(&mut self, _: &ComputerKey, call: &Call) -> Said {
        assert_eq!(call.operation, "runner_head.set_model");
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let fonso: FonsoId = params["agent_id"].as_str().expect("an id").into();
        let wish: Choice = serde_json::from_value(params["model"].clone()).expect("a model");
        let runs = self.of(&fonso);
        if runs.model.is_none() {
            return Said::Refused("runner_head_not_runner_head");
        }
        let listed = answers::choices(runs.program());
        let is_listed = listed.iter().any(|(model, _)| **model == *wish.model);
        assert!(is_listed, "{wish:?} isn't in the list");
        let has_changed = runs.model.as_ref() != Some(&wish);
        if has_changed {
            self.change(&fonso, |runs| runs.becomes(wish.clone()));
            self.reaches("a change");
        }
        let sample: Value = serde_json::from_str(CHANGED).expect("it's JSON");
        let mut reply = sample["reply"].clone();
        reply["agent_id"] = params["agent_id"].clone();
        reply["model"] = json!(wish);
        reply["changed"] = json!(has_changed);
        body(&reply)
    }

    fn row(&self, fonso: &FonsoId) -> Option<Arc<FleetRow>> {
        let changes = self.of(fonso).changes;
        let mut rows = self.rows.borrow_mut();
        if let Some((_, row)) = rows.get(fonso).filter(|(known, _)| *known == changes) {
            return Some(row.clone());
        }
        let row = json!({"agentId": fonso.as_str(), "activity": "idle", "activityAtMs": changes});
        let row = fleet_row(&row);
        rows.insert(fonso.clone(), (changes, row.clone()));
        Some(row)
    }

    fn next_model(&self, fonso: &FonsoId) -> Option<Arc<NextModel>> {
        let runs = self.of(fonso);
        // The chat of some says nothing yet.
        (number(fonso) != 5).then(|| {
            let model = runs.model.unwrap_or_else(|| choice("claude-sonnet-4-5"));
            Arc::new(NextModel {
                provider: model.provider,
                model: model.model,
                default_variant: model.variant.is_none().then(|| "max".into()),
                variant: model.variant,
                service_tier: model.service_tier,
                stands_in: None,
            })
        })
    }

    fn moves(&mut self, dice: &mut Dice) {
        let all: Vec<FonsoId> = self.runs.borrow().keys().cloned().collect();
        let Some(fonso) = dice.one_of(&all).cloned() else {
            return;
        };
        let runs = self.of(&fonso);
        if runs.model.is_none() {
            return;
        }
        if dice.once_in(2) {
            // The next message has gone.
            return self.change(&fonso, |runs| {
                runs.applied = None;
                runs.changes += 1;
            });
        }
        let choices = answers::choices(runs.program());
        if let Some((model, _)) = dice.one_of(&choices) {
            self.change(&fonso, |runs| runs.becomes(choice(model)));
        }
    }

    fn holds(&self, page: Option<&PanelPage>, _: &Facts) -> Result<(), String> {
        let Some(page) = page else { return Ok(()) };
        let checked = page.its.list.rows.iter().filter(|row| row.is_current);
        if checked.count() > 1 {
            return Err("two models are checked".to_owned());
        }
        match &page.its.line {
            Line::Chosen(shown)
                if !self
                    .said
                    .contains(&(page.fonso.clone(), shown.name.to_string())) =>
            {
                Err(format!("no computer has said {}", shown.name))
            }
            _ => Ok(()),
        }
    }

    fn is_right(&self, what: &OpenPanel, page: &PanelPage, facts: &Facts) -> Result<(), String> {
        let on = facts.fonso(&what.fonso).and_then(|its| its.on);
        if on.is_none() {
            return Ok(());
        }
        let runs = self.of(&what.fonso);
        let its = &*page.its;
        let Some(model) = &runs.model else {
            let is_fixed = matches!(its.line, Line::Fixed(_));
            return (is_fixed && its.below == Below::Nothing)
                .then_some(())
                .ok_or_else(|| format!("its program chooses, and the page says {its:?}"));
        };
        let Line::Chosen(shown) = &its.line else {
            return Err(format!(
                "{model:?} is chosen, and the page says {:?}",
                its.line
            ));
        };
        let waits = runs
            .applied
            .as_ref()
            .is_some_and(|applied| applied != model);
        let sent = (!waits && number(&what.fonso) != 5).then_some("max");
        let effort = model.variant.as_deref().or(sent);
        if *shown.name != called(model)[0] || shown.effort.as_deref() != effort {
            return Err(format!("{model:?} is chosen, and the line has {shown:?}"));
        }
        self.reaches("a right line");
        let is_right = match &its.below {
            Below::NotChanged(NotChanged::NotKnown) => {
                self.reaches("nobody knows");
                true
            }
            Below::NotChanged(_) => true,
            Below::FromTheNextMessage => waits,
            Below::Nothing => !waits,
            Below::Room => its.list.is == ListIs::Failed && !waits,
            Below::Changing | Below::Checking | Below::Apart(_) => false,
        };
        if !is_right {
            return Err(format!(
                "{runs:?}, and below the line stands {:?}",
                its.below
            ));
        }
        if matches!(its.list.is, ListIs::Failed | ListIs::NothingFound(_)) {
            return Ok(());
        }
        let current = its.list.rows.iter().find(|row| row.is_current);
        let is_hidden = its.list.rows.len() < answers::choices(runs.program()).len();
        match current {
            None if is_hidden => Ok(()),
            Some(row) if row.model == model.model => {
                self.reaches("a right list");
                Ok(())
            }
            row => Err(format!("{model:?} is chosen, and {row:?} is checked")),
        }
    }
}

#[test]
fn it_keeps_every_promise() {
    let reached = Reached::default();
    run(|_| Computers::new(&reached), 0..1_000);
    let reached = reached.borrow();
    // A page that never opens would keep every promise, too.
    for (what, times) in [
        ("a tap", 1_000),
        ("a change", 300),
        ("a right line", 200),
        ("a right list", 150),
        ("nobody knows", 1),
    ] {
        let its = reached.get(what).copied().unwrap_or_default();
        assert!(its >= times, "{what}: {its} times, {reached:?}");
    }
}

fn moss(model: Option<&str>) -> Facts {
    let studio = studio(Offers::new(
        [
            ("prefrontal", "agent.details"),
            ("prefrontal", "runner_head.set_model"),
            ("striatum", "route.head_choices"),
            ("occipital", "display.model_names"),
        ],
        true,
    ));
    let next = |model: &str| NextModel {
        provider: "openai".into(),
        model: model.into(),
        variant: None,
        default_variant: None,
        service_tier: None,
        stands_in: Some(StandIn {
            requested: "openai/a-head".into(),
            answered: "openai/pinned".into(),
        }),
    };
    let moss = phone_feature::Fonso {
        next_model: model.map(|model| Arc::new(next(model))),
        ..fonso("moss", "Moss", Some(studio.computers[0].id))
    };
    Facts {
        fonsos: Arc::new([moss]),
        ..facts(&studio.computers)
    }
}

type Orders = Vec<Order<OpenPanel, PanelPage>>;

/// The questions among these, by their operations.
fn asked(orders: &Orders) -> Vec<(&'static str, phone_feature::Number)> {
    let asks = orders.iter().filter_map(|order| match order {
        Order::Ask { number, call, .. } => Some((call.operation, *number)),
        _ => None,
    });
    asks.collect()
}

fn says(phone: &mut Phone<Panel>, number: phone_feature::Number, body: &Value) -> Orders {
    phone.hears(Event::Answered(number, Ok(body.to_string().into())))
}

fn page(phone: &Phone<Panel>) -> &Page {
    &phone.page().its
}

#[test]
fn a_change_goes_its_whole_way_and_the_names_come_with_their_providers() {
    let mut phone = Phone::new(Panel::new(Random::system()), moss(None));
    let open = OpenPanel {
        fonso: "moss".into(),
    };
    let orders = phone.hears(Event::Opened(PAGE, open.clone()));
    let [("agent.details", details)] = asked(&orders)[..] else {
        panic!("{orders:?}");
    };
    let model = |model: &str| json!({"provider": "openai", "model": model});
    let runs = |its: &str| json!({"result": {"runnerHeadModel": model(its), "runnerModule": "thalamus-harness", "runnerHarness": "opencode2"}});
    let orders = says(&mut phone, details, &runs("a-head"));
    let [
        ("route.head_choices", models),
        ("display.model_names", first),
    ] = asked(&orders)[..]
    else {
        panic!("{orders:?}");
    };
    says(
        &mut phone,
        models,
        &serde_json::from_str(answers::CHOICES).unwrap(),
    );
    // Two models are called the same, so who offers them is said, by the name of the catalog.
    let name = json!({"name": "Head", "provider": "OpenAI"});
    let orders = says(
        &mut phone,
        first,
        &json!({"result": {"models": {"openai/a-head": name}}}),
    );
    let [("display.model_names", second)] = asked(&orders)[..] else {
        panic!("{orders:?}");
    };
    says(
        &mut phone,
        second,
        &json!({"result": {"models": {"openai/pinned": name}}}),
    );
    let Below::Apart(apart) = &page(&phone).below else {
        panic!("{:?}", page(&phone).below);
    };
    assert_eq!(
        apart.provider.as_ref().map(|its| &*its.name),
        Some("OpenAI")
    );

    // What the chat says comes through the facts.
    assert_eq!(page(&phone).stands_in, None);
    phone.learns(moss(Some("a-head")));
    let stands_in = page(&phone).stands_in.clone().expect("another one answers");
    assert_eq!(
        (&*stands_in.requested, &*stands_in.answered),
        ("Head", "Head")
    );

    let (provider, pinned) = ("openai".into(), "pinned".into());
    let tap = OnPanel::TapsRow {
        provider,
        model: pinned,
    };
    let orders = phone.hears(Event::Input(PAGE, tap));
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}");
    };
    let phone_feature::Change::Call { call, .. } = &tap.change else {
        panic!("it's a call of its own");
    };
    let sent: Value = serde_json::from_str(&call.params).unwrap();
    let wish = json!({"provider": "openai", "model": "pinned", "service_tier": "standard"});
    assert_eq!(sent, json!({"agent_id": "moss", "model": wish}));
    // The panel is closed, and opened again while the change is out.
    let number = tap.number;
    phone.hears(Event::Closed(PAGE));
    phone.now = later(1_000);
    let orders = phone.hears(Event::Opened(PAGE, open));
    assert_eq!(page(&phone).below, Below::Changing);
    assert_eq!(asked(&orders).len(), 2, "{orders:?}");
    let refused = TapEnd::Refused {
        code: "invalid_params".to_owned(),
        detail: Some(br#"{"field": "plan.model", "reason": "unsupported_model"}"#.to_vec()),
        message: None,
    };
    let orders = phone.hears(Event::Tapped(number, refused));
    assert_eq!(
        page(&phone).below,
        Below::NotChanged(NotChanged::NoSuchModel)
    );
    assert!(
        matches!(asked(&orders)[..], [("agent.details", _)]),
        "{orders:?}"
    );
}

/// `None` when the list says nothing about why it's empty.
fn why_empty(harness: &str) -> Option<(ModelsWhy, String)> {
    let mut phone = Phone::new(Panel::new(Random::system()), moss(None));
    let open = OpenPanel {
        fonso: "moss".into(),
    };
    let orders = phone.hears(Event::Opened(PAGE, open));
    let model = json!({"provider": "openai", "model": "a-head"});
    let runs = json!({"runnerHeadModel": model, "runnerModule": "thalamus-harness", "runnerHarness": harness});
    let orders = says(&mut phone, asked(&orders)[0].1, &runs);
    let samples: Value = serde_json::from_str(EMPTY).expect("it's JSON");
    says(
        &mut phone,
        asked(&orders)[0].1,
        &samples["no-login-fits"]["reply"],
    );
    match &page(&phone).list.is {
        ListIs::NothingToChoose(empty) => empty
            .as_ref()
            .map(|its| (its.why.clone(), its.program.to_string())),
        is => panic!("{is:?}"),
    }
}

#[test]
fn an_empty_list_says_why_only_for_a_program_that_has_a_name() {
    let named = Some((ModelsWhy::NoLoginFits, "OpenCode 2".to_owned()));
    assert_eq!(why_empty("opencode2"), named);
    assert_eq!(why_empty("something-new"), None);
}

#[test]
fn the_model_panel_uses_each_recorded_cause_when_the_reply_has_one() {
    let pairs: Value = serde_json::from_str(include_str!(
        "../../../phone-panel/fixtures/route-picker-causes-v1/pairs.json"
    ))
    .unwrap();
    for (name, expected) in [
        (
            "mixed-program-absence",
            Some("The program for this isn’t installed on "),
        ),
        (
            "no-fitting-login",
            Some("None of your sign-ins and keys work with the chosen program."),
        ),
        ("pending", Some("list of models")),
        (
            "selected-disabled-program",
            Some("The program for this is switched off on "),
        ),
        (
            "settings-exclusion-outranks-withheld",
            Some("Your settings leave no model to choose from."),
        ),
        (
            "two-withheld-categories",
            Some("AI Model Routing isn’t allowed to see which keys for AI providers"),
        ),
        ("nonempty", None),
        ("unknown-runner", None),
    ] {
        for reply in ["before", "after"] {
            let mut phone = Phone::new(Panel::new(Random::system()), moss(None));
            let orders = phone.hears(Event::Opened(
                PAGE,
                OpenPanel {
                    fonso: "moss".into(),
                },
            ));
            let details = json!({"runnerHeadModel": {"provider": "openai", "model": "a-head"},
                "runnerModule": "thalamus-harness", "runnerHarness": "opencode2"});
            let orders = says(&mut phone, asked(&orders)[0].1, &details);
            says(&mut phone, asked(&orders)[0].1, &pairs[name][reply]);
            match expected.filter(|_| reply == "after") {
                Some(phrase) => {
                    let trouble = phone.page().trouble.as_ref().expect(name);
                    let said = words(trouble);
                    assert!(said.contains(phrase), "{name}: {said}");
                    if name == "two-withheld-categories" {
                        assert!(
                            sentences::text(trouble.reason.as_ref().unwrap())
                                .contains("OpenRouter")
                        );
                    }
                }
                None => assert_eq!(phone.page().trouble, None, "{name}: {reply}"),
            }
        }
    }
}

#[test]
fn keys_that_routing_may_not_see_are_the_reason_of_an_empty_list() {
    let mut phone = Phone::new(Panel::new(Random::system()), moss(None));
    let open = OpenPanel {
        fonso: "moss".into(),
    };
    let orders = phone.hears(Event::Opened(PAGE, open));
    let model = json!({"provider": "openai", "model": "a-head"});
    let runs = json!({"runnerHeadModel": model, "runnerModule": "thalamus-harness", "runnerHarness": "opencode2"});
    let orders = says(&mut phone, asked(&orders)[0].1, &runs);
    let answer = include_bytes!(
        "../../../phone-panel/fixtures/route-open-causes-v1-preview/05-picker-withheld.new.json"
    );
    phone.hears(Event::Answered(asked(&orders)[0].1, Ok(answer.to_vec())));
    let ListIs::NothingToChoose(Some(empty)) = &page(&phone).list.is else {
        panic!("an empty list with a reason");
    };
    assert_eq!(empty.why, ModelsWhy::KeysWithheld);
    // Only the person can change it, at the computer. So nothing is read again by itself.
    assert!(!empty.why.looks_again());
}

/// "The models couldn't be read." says nothing about why. A list that comes later takes the reason away.
#[test]
fn a_list_that_couldnt_be_read_says_why_until_it_comes() {
    let mut phone = Phone::new(Panel::new(Random::system()), moss(None));
    let opened = phone.hears(Event::Opened(
        PAGE,
        OpenPanel {
            fonso: "moss".into(),
        },
    ));
    let details = json!({"runnerHeadModel": {"provider": "example", "model": "small"},
        "runnerModule": "thalamus-pi"});
    let orders = says(&mut phone, asked(&opened)[0].1, &details);
    let list = asked(&orders)[0].1;
    phone.hears(Event::Answered(
        list,
        Err(Failure::NotThere(not_there("striatum"))),
    ));
    assert_eq!(page(&phone).list.is, ListIs::Failed);
    let trouble = phone.page().trouble.as_ref().expect("the reason");
    assert_eq!(words(trouble), "AI Model Routing doesn’t answer on studio.");
    let orders = phone.hears(Event::Input(PAGE, OnPanel::TriesAgain));
    assert_eq!(phone.page().trouble, None, "it's being read");
    // Without a word of the computer there's nothing to add.
    phone.hears(Event::Answered(asked(&orders)[0].1, Err(Failure::Lost)));
    assert_eq!(page(&phone).list.is, ListIs::Failed);
    assert_eq!(phone.page().trouble, None);
}

fn reads_program_status(details: &Value) -> (Phone<Panel>, phone_feature::Number) {
    let mut facts = moss(None);
    Arc::make_mut(&mut facts.computers)[0].offers = Offers::new(
        [
            ("prefrontal", "agent.details"),
            ("striatum", "route.head_choices"),
            ("thalamus-harness", "harness.status"),
            ("thalamus-harness", "harness.install"),
        ],
        true,
    );
    let mut phone = Phone::new(Panel::new(Random::system()), facts);
    let opened = phone.hears(Event::Opened(
        PAGE,
        OpenPanel {
            fonso: "moss".into(),
        },
    ));
    let orders = says(&mut phone, asked(&opened)[0].1, details);
    let orders = says(&mut phone, asked(&orders)[0].1, &json!({"models": []}));
    let [(call, status)] = &asked(&orders)[..] else {
        panic!("a status check: {orders:?}");
    };
    assert_eq!(*call, "harness.status");
    assert_eq!(page(&phone).list.is, ListIs::Reading);
    (phone, *status)
}

#[test]
fn the_model_picker_checks_pi_on_the_same_computer_before_explaining_the_empty_list() {
    let details = json!({"runnerHeadModel": {"provider": "example", "model": "small"},
        "runnerModule": "thalamus-pi"});
    let (mut phone, status) = reads_program_status(&details);
    let status_reply: Value = serde_json::from_str(include_str!(
        "../../../phone-programs/fixtures/thalamus-harness-install-v1.6/pi-found.reply.json"
    ))
    .unwrap();
    says(&mut phone, status, &status_reply);
    let ListIs::NothingToChoose(Some(empty)) = &page(&phone).list.is else {
        panic!("an empty list with a reason");
    };
    assert_eq!(empty.program.as_ref(), "Pi");
    let ModelsWhy::Program(line) = &empty.why else {
        panic!("a program line");
    };
    assert_eq!(line.program, phone_programs::Program::Pi);
    assert_eq!(line.says, phone_programs::Says::Found);
    assert_eq!(line.button, Some(phone_programs::OpenWith::SetUp));
}

#[test]
fn the_model_picker_shows_each_program_line_even_without_a_routing_reason() {
    let details = json!({"runnerHeadModel": {"provider": "example", "model": "small"},
        "runnerModule": "thalamus-harness", "runnerHarness": "opencode2"});
    for (reply, state, button) in answers::program_rows() {
        let (mut phone, status) = reads_program_status(&details);
        phone.hears(Event::Answered(status, Ok(reply)));
        let ListIs::NothingToChoose(Some(empty)) = &page(&phone).list.is else {
            panic!("expected an empty list with a reason for {state}");
        };
        let ModelsWhy::Program(line) = &empty.why else {
            panic!("expected a program line for {state}");
        };
        assert_eq!(answers::says(line), state);
        assert_eq!(line.program, phone_programs::Program::OpenCode);
        assert_eq!(line.computer, phone.facts.computers[0].key);
        assert_eq!(line.button, button, "{state}");
    }
}

#[test]
fn the_model_picker_redraws_a_program_cause_without_another_status_reply() {
    let details = json!({"runnerHeadModel": {"provider": "example", "model": "small"},
        "runnerModule": "thalamus-harness", "runnerHarness": "claude-code"});
    let (mut phone, status) = reads_program_status(&details);
    let row: Value = serde_json::from_str(include_str!(
        "../../../phone-programs/fixtures/thalamus-causes-health-v1/program-has-fault.row.json"
    ))
    .unwrap();
    says(&mut phone, status, &json!({"harnesses":[row]}));
    let shown = |phone: &Phone<Panel>| {
        let ListIs::NothingToChoose(Some(empty)) = &page(phone).list.is else {
            panic!("the empty model picker");
        };
        let ModelsWhy::Program(line) = &empty.why else {
            panic!("the broken program line");
        };
        let mut line = (**line).clone();
        let why = line.explanation.take().expect("the known cause");
        (line, why.trouble.says)
    };
    let (before, english) = shown(&phone);
    Arc::make_mut(&mut phone.facts).language = phone_feature::causes::Language::German;
    phone.hears(Event::Facts);
    let (after, german) = shown(&phone);
    assert_eq!(before, after);
    assert_ne!(english, german);
}
