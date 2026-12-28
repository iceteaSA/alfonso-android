//! Hiring a Fonso in the toy world: the places of three computers, the form with everything that it reads, a changed proposal, and hires
//! whose answers get lost. **At the end there's never a second Fonso for the same words.**

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{Hiring, HiringAt, HiringPage, OnHiring, OpenHiring, ProposalNow, ReadNow};
use phone_feature::world::{Dice, Said, Toy, computer, fonso, run};
use phone_feature::{
    Call, Computer, ComputerId, ComputerKey, Event, Face, Facts, Feature, FonsoId, Heard,
    HireFacts, HireNow, HireRequest, Offer, OpenHire, Order, Portrait, PortraitSize, QuestionId,
    Random, Stage, Standing, Whose,
};
use phone_hiring::ModelsWhy;
use phone_hiring::{
    Around, ComputerThere, Field, FormPage, Mark, Member, NotYet, PlaceKind, PlaceRow, Saved,
    places, read_elsewhere, read_inventory,
};
use phone_views::Asker;
use phone_wire::FleetRow;
use serde_json::{Value, json};

use crate::answers;
use crate::by_hand::{PAGE, Phone, differences, facts, fleet_row, words as reads};

/// The answers of the toy computers have the form of these samples.
const HIRES: &str = include_str!("../../../phone-hiring/fixtures/hire-app-v1/samples.json");
const LISTS: &str = include_str!("../../../phone-folders/fixtures/projects-place-v1.16/list.json");
const ELSEWHERE: &str =
    include_str!("../../../phone-hiring/fixtures/project-computers-v1/fleet-v1.1.json");

type Reached = Rc<RefCell<BTreeMap<String, usize>>>;

struct Samples {
    personas: Value,
    made_of: Value,
    proposal: Value,
    retirement: Value,
    question: Value,
    list: Value,
    elsewhere: Value,
}

impl Samples {
    fn new() -> Self {
        let read = |text| serde_json::from_str::<Value>(text).expect("it's JSON");
        let mut hires = read(HIRES);
        let mut reply = |name: &str| hires[name]["reply"].take();
        let mut proposals = reply("ask-list-open-proposals");
        Self {
            personas: reply("persona-choices-paired-desktop"),
            made_of: reply("configuration-preview-paired-desktop"),
            proposal: proposals["result"][0].take(),
            retirement: proposals["result"][1].take(),
            question: reply("ask-ordinary-no-proposal")["result"].take(),
            list: read(LISTS)[0]["reply"].take(),
            elsewhere: read(ELSEWHERE)[0]["reply"].take(),
        }
    }
}

#[derive(Clone, Debug)]
struct Workspace {
    number: usize,
    is_approved: bool,
}

/// What a computer has under the key of a hire.
#[derive(Clone, Debug)]
struct Kept {
    words: Value,
    /// Its last word, which it repeats for ever. Without one it goes on with the next request.
    last: Option<Value>,
    fonso: Option<String>,
}

struct Computers {
    samples: Rc<Samples>,
    rows: Vec<Arc<FleetRow>>,
    /// Those that differ from the sample: which workspaces are on which computer.
    workspaces: BTreeMap<ComputerKey, Vec<Workspace>>,
    questions: BTreeMap<(ComputerKey, String), Value>,
    keys: BTreeMap<(ComputerKey, String), Kept>,
    hired: usize,
    /// The newest state of a form that Android would have kept.
    saved: RefCell<Option<(ComputerKey, Saved)>>,
    /// The keys of hires that a page has named.
    seen: RefCell<BTreeSet<Arc<str>>>,
    dice: Dice,
    wrong: Option<String>,
    reached: Reached,
}

fn body(value: &Value) -> Said {
    Said::Body(value.to_string().into())
}

fn machine(computer: &ComputerKey) -> &str {
    &computer.as_str()[32..]
}

fn workspace_id(number: usize) -> String {
    format!("workspace-{number}")
}

/// Everything that a request says beside its key.
fn words(params: &str) -> (String, Value) {
    let mut words: Value = serde_json::from_str(params).expect("it's JSON");
    let key = words
        .as_object_mut()
        .and_then(|its| its.remove("request_key"));
    let key = key.as_ref().and_then(Value::as_str).expect("a key");
    (key.to_owned(), words)
}

/// The row of one of the four Fonsos of the toy world: two lead a project, one is hired under the first of them, and one leads a
/// workspace.
fn row(at: usize) -> Arc<FleetRow> {
    let mut row = json!({
        "agentId": format!("fonso-{at}"), "activity": "idle",
        "residence": {"harness": "opencode2", "state": "active", "session": "ses_1"},
    });
    match at {
        3 => {
            row["seat"] = json!("workspace_head");
            row["workspace"] = json!({"id": workspace_id(0), "name": "Harbour 0"});
        }
        _ => {
            let project = json!({"id": format!("project-{}", at % 2), "name": "garden", "roots": ["/work/garden"], "working_root": "/work/garden"});
            row["project"] = project;
        }
    }
    if at == 2 {
        row["supervisorAgentId"] = json!("fonso-0");
    }
    fleet_row(&row)
}

impl Computers {
    fn new(samples: &Rc<Samples>, dice: &mut Dice, reached: &Reached) -> Self {
        let mut computers = Self {
            samples: samples.clone(),
            rows: (0..4).map(row).collect(),
            workspaces: BTreeMap::new(),
            questions: BTreeMap::new(),
            keys: BTreeMap::new(),
            hired: 0,
            saved: RefCell::new(None),
            seen: RefCell::new(BTreeSet::new()),
            dice: Dice::new(dice.number()),
            wrong: None,
            reached: reached.clone(),
        };
        for number in 1..=3 {
            let key = computer(number, "studio", None).key;
            computers.workspaces.insert(key.clone(), Vec::new());
            computers.files_questions(&key);
        }
        for _ in 0..6 {
            computers.moves(dice);
        }
        computers
    }

    fn reaches(&self, what: impl Into<String>) {
        *self.reached.borrow_mut().entry(what.into()).or_default() += 1;
    }

    /// Two proposals to hire, one to retire somebody, and a question about something else.
    fn files_questions(&mut self, computer: &ComputerKey) {
        let samples = self.samples.clone();
        let mut project = samples.proposal.clone();
        project["hireDecision"]["placement"] = json!({"hire": true, "project_id": "project-0"});
        let mut workspace = samples.proposal.clone();
        workspace["hireDecision"]["placement"] = json!({"role": "workspace_head", "workspace_id": workspace_id(0), "reports_to": "fonso-3"});
        workspace["hireDecision"]["name"] = json!("Mole");
        let all = [
            ("ask-project", project),
            ("ask-workspace", workspace),
            ("ask-retire", samples.retirement.clone()),
            ("ask-other", samples.question.clone()),
        ];
        for (id, mut record) in all {
            record["requestID"] = json!(id);
            self.questions
                .insert((computer.clone(), id.to_owned()), record);
        }
    }

    fn inventory(&self, computer: &ComputerKey) -> Value {
        let mut list = self.samples.list.clone();
        let (workspace, project) = (
            list["result"]["workspaces"][0].clone(),
            list["result"]["projects"][0].clone(),
        );
        let workspaces = self.workspaces[computer].iter().map(|its| {
            let mut row = workspace.clone();
            row["workspaceId"] = json!(workspace_id(its.number));
            row["name"] = json!(format!("Harbour {}", its.number));
            row["root"] = json!(format!("/work/{}", its.number));
            row["approval"]["state"] = json!(if its.is_approved {
                "approved"
            } else {
                "unapproved"
            });
            row
        });
        let projects = (0..2).map(|number| {
            let mut row = project.clone();
            row["projectId"] = json!(format!("project-{number}"));
            row["name"] = json!(format!("Garden {number}"));
            row
        });
        list["result"]["workspaces"] = workspaces.collect();
        list["result"]["projects"] = projects.collect();
        list
    }

    /// What every computer knows of all of them.
    fn elsewhere(&self) -> Value {
        let on = |computer: &ComputerKey| json!({"machine": machine(computer), "name": "Studio"});
        let workspaces = (0..3).map(|number| {
            let has =
                |its: &&ComputerKey| self.workspaces[*its].iter().any(|its| its.number == number);
            let on: Vec<Value> = self.workspaces.keys().filter(has).map(on).collect();
            json!({"workspaceId": workspace_id(number), "computers": on})
        });
        let mut elsewhere = self.samples.elsewhere.clone();
        elsewhere["result"]["workspaces"] = workspaces.collect();
        elsewhere["result"]["projects"] = json!([]);
        elsewhere
    }

    /// Hires, as the service does it: a last word stays under the key, a hire that has stopped goes on from there, and a refusal of the
    /// call alone is said before anything is looked up.
    fn hires(&mut self, computer: &ComputerKey, params: &str) -> Said {
        let (key, words) = words(params);
        if self.dice.once_in(10) {
            return Said::Refused("internal_error");
        }
        if self.dice.once_in(10) {
            // It keeps nothing of this one. The same key can hire the next time.
            self.reaches("a refusal that isn't kept");
            let refused = json!({"state": "refused", "code": "store_error"});
            return body(&json!({ "result": refused }));
        }
        let at = (computer.clone(), key.clone());
        if let Some(kept) = self.keys.get(&at)
            && kept.words != words
        {
            self.wrong = Some(format!("{key} came with other words"));
        }
        let is_there = |its: &Kept| its.words == words && its.fonso.is_some();
        let others = self.keys.iter().filter(|(its, _)| **its != at);
        if others.clone().any(|(_, its)| is_there(its)) {
            self.wrong = Some(format!("{key} hires the same Fonso a second time"));
        }
        let (refuses, stops) = (self.dice.once_in(6), self.dice.once_in(5));
        let hired = self.hired;
        let kept = self.keys.entry(at).or_insert_with(|| Kept {
            words,
            last: refuses.then(|| json!({"state": "refused", "code": "folder_not_approved"})),
            fonso: None,
        });
        if let Some(last) = &kept.last {
            let last = json!({ "result": last });
            self.reaches("a last word is repeated");
            return body(&last);
        }
        if kept.fonso.is_none() {
            kept.fonso = Some(format!("hired-{hired}"));
            self.hired += 1;
        }
        let fonso = kept.fonso.clone();
        if stops {
            let stopped =
                json!({"state": "failed", "step": "d", "code": "start_failed", "agent_id": fonso});
            self.reaches("a hire has stopped");
            return body(&json!({ "result": stopped }));
        }
        let started = json!({"state": "started", "agent_id": fonso});
        kept.last = Some(started.clone());
        let question = kept
            .words
            .get("proposal")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if let Some(question) = question {
            self.reaches("a changed proposal is hired");
            if let Some(record) = self.questions.get_mut(&(computer.clone(), question)) {
                record["answer"] = json!("approved_with_changes");
                record["answeredAt"] = json!(1_700_000_000_001_i64);
                record["resolution"] = json!("started");
                record["hireDecision"]["resultAgentId"] = json!(fonso);
            }
        }
        self.reaches("hired");
        body(&json!({ "result": started }))
    }
}

impl Toy for Computers {
    type Feature = Hiring;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenHiring> {
        // Hiring takes several steps, so they mostly stay.
        if !dice.once_in(3) {
            return None;
        }
        let computer = dice.one_of(&facts.computers)?.key.clone();
        Some(match dice.below(10) {
            0 | 1 => {
                let question = ["ask-project", "ask-workspace", "ask-retire", "ask-other"];
                let question: QuestionId = (*dice.one_of(&question)?).into();
                OpenHiring::ChangeFirst { computer, question }
            }
            2 | 3 => {
                let seen: Vec<_> = self.seen.borrow().iter().cloned().collect();
                OpenHiring::Hire {
                    key: dice.one_of(&seen)?.clone(),
                }
            }
            4 | 5 => {
                let (computer, saved) = self.saved.borrow().clone()?;
                OpenHiring::Again { computer, saved }
            }
            _ => OpenHiring::Places(dice.once_in(2).then(|| "fonso-3".into())),
        })
    }

    fn does(&mut self, page: &HiringPage, dice: &mut Dice) -> Option<OnHiring> {
        match &page.at {
            HiringAt::Places(places) => {
                let can = |row: &&PlaceRow| row.can_be_chosen;
                let rows: Vec<_> = places.rows.iter().filter(can).collect();
                let Some(row) = dice.one_of(&rows).filter(|_| !dice.once_in(9)) else {
                    return Some(OnHiring::Look);
                };
                let (is_workspace, place) = match &row.place.kind {
                    PlaceKind::Project { id, .. } => (false, id.as_str().into()),
                    PlaceKind::Workspace { id, .. } => (true, id.as_str().into()),
                };
                let computer = row.computer.clone();
                Some(OnHiring::Choose {
                    computer,
                    is_workspace,
                    place,
                })
            }
            HiringAt::Proposal(_) => None,
            HiringAt::Hire(its) => {
                let page = &its.as_ref()?.page;
                match page.offers.try_again && !dice.once_in(4) {
                    true => Some(OnHiring::TryAgain),
                    false => page.rests.then_some(OnHiring::Seen),
                }
            }
            HiringAt::Form { form, .. } => self.fills_in(form, dice),
        }
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        if let Some(said) = answers::answer(call) {
            return said.unwrap_or_else(|wrong| {
                self.wrong = Some(wrong);
                Said::Refused("no_route")
            });
        }
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        match call.operation {
            "enumerate" => body(&self.inventory(computer)),
            "project.computers" => body(&self.elsewhere()),
            "agent.persona_choices" => body(&self.samples.personas),
            "agent.configuration" => {
                let Some(selector) = params["personaId"].as_str() else {
                    self.wrong = Some(format!("whose is {params}?"));
                    return Said::Refused("invalid_params");
                };
                let mut reply = self.samples.made_of.clone();
                // The toy computer uses the same inventory for its personas, but identifies the one it was asked for.
                reply["result"]["persona"]["id"] = selector.into();
                body(&reply)
            }
            "ask.get" => {
                let id = params["requestID"].as_str().unwrap_or_default().to_owned();
                if params["clientFeatures"] != json!(["hire-change-titles"]) {
                    self.wrong = Some("the titles of the changes aren't asked for".to_owned());
                }
                match self.questions.get(&(computer.clone(), id)) {
                    Some(record) => body(&json!({ "result": record })),
                    None => Said::Refused("ask_not_found"),
                }
            }
            other => {
                self.wrong = Some(format!("nobody asks {other}"));
                Said::Refused("unknown_op")
            }
        }
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        if call.operation != "agent.hire" {
            self.wrong = Some(format!("{} isn't a hire", call.operation));
        }
        self.hires(computer, &call.params)
    }

    fn row(&self, fonso: &FonsoId) -> Option<Arc<FleetRow>> {
        let mut rows = self.rows.iter();
        rows.find(|row| row.agent_id == fonso.as_str()).cloned()
    }

    fn moves(&mut self, dice: &mut Dice) {
        let computers: Vec<_> = self.workspaces.keys().cloned().collect();
        let Some(computer) = dice.one_of(&computers) else {
            return;
        };
        let number = dice.below(3);
        let is_approved = !dice.once_in(3);
        let its = self.workspaces.entry(computer.clone()).or_default();
        match its.iter_mut().find(|its| its.number == number) {
            Some(workspace) if dice.once_in(2) => workspace.is_approved = is_approved,
            Some(_) => its.retain(|its| its.number != number),
            None => its.push(Workspace {
                number,
                is_approved,
            }),
        }
    }

    fn holds(&self, page: Option<&HiringPage>, _: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let Some(page) = page else {
            return Ok(());
        };
        self.seen
            .borrow_mut()
            .extend(page.hires.iter().map(|its| its.key.clone()));
        if let HiringAt::Form {
            form,
            computer,
            saved,
            ..
        } = &page.at
        {
            if saved.bytes().is_empty() || saved.bytes().len() > 4_096 {
                return Err(format!("a form of {} bytes is kept", saved.bytes().len()));
            }
            *self.saved.borrow_mut() = Some((computer.clone(), saved.clone()));
            if form.can == Err(NotYet::Checking) {
                self.reaches("a form that came back is checked");
            }
        }
        let shown = match &page.at {
            HiringAt::Form { form, .. } => form.hire.as_ref(),
            HiringAt::Hire(its) => its.as_ref().map(|its| &its.page),
            _ => None,
        };
        // "It exists" is only said of somebody who does.
        for its in page.hires.iter().map(|its| &its.page).chain(shown) {
            let is_said = its.offers.open.is_some()
                || its.exists.is_some()
                || its.steps.is_some_and(|steps| steps[3] == Mark::Done);
            if let Some(open) = &its.offers.open {
                let mut all = self.keys.values();
                if !all.any(|kept| kept.fonso.as_deref() == Some(open.as_str())) {
                    return Err(format!("{open:?} was never hired"));
                }
            }
            if is_said {
                self.reaches("somebody exists");
            }
            if its.rests && its.offers.try_again {
                self.reaches("another try is offered");
            }
        }
        Ok(())
    }

    fn is_right(&self, _: &OpenHiring, page: &HiringPage, facts: &Facts) -> Result<(), String> {
        for its in page.faces.iter() {
            let face = facts.face(&portrait(&its.fonso));
            if its.face != face {
                return Err(format!("the face of {:?} is an old one", its.fonso));
            }
        }
        let open = facts.hires.as_ref().ok_or("nobody knows the hires")?;
        let there: Vec<_> = open.iter().map(|its| &its.key).collect();
        let shown: Vec<_> = page.hires.iter().map(|its| &its.key).collect();
        if shown != there {
            return Err(format!("the hires are {there:?}, and it shows {shown:?}"));
        }
        // Behind each "Try again" there's a hire that can go once more.
        let hire = match &page.at {
            HiringAt::Form { form, .. } => form.hire.as_ref(),
            HiringAt::Hire(its) => its.as_ref().map(|its| &its.page),
            _ => None,
        };
        if let Some(hire) = hire.filter(|its| its.offers.try_again)
            && !(page.hires.iter())
                .any(|its| its.page.offers.try_again && its.page.said == hire.said)
        {
            return Err(format!("nothing can be tried again: {hire:?}"));
        }
        match &page.at {
            HiringAt::Places(shown) => {
                let expected = places(&self.around(facts));
                if shown.rows != expected {
                    return Err(differences(&shown.rows, &expected));
                }
                let read = |its: &phone_all::ComputerOfPlaces| (its.read, its.cannot_hire);
                let all: Vec<_> = shown.computers.iter().map(read).collect();
                if all != vec![(ReadNow::Yes, false); facts.computers.len()] {
                    return Err(format!("the computers are {all:?}"));
                }
                self.reaches("right places");
                self.reaches(format!("right with {} places", expected.len().min(3)));
                Ok(())
            }
            HiringAt::Proposal(now) => {
                self.reaches(format!("right proposal {}", word(now)));
                match now {
                    ProposalNow::NotAHire | ProposalNow::Over(_) => Ok(()),
                    // Its head can be on a computer that isn't paired, or the workspace isn't there any more.
                    ProposalNow::Cannot(_) => Ok(()),
                    ProposalNow::Reading(how) => Err(format!("a proposal is still {how:?}")),
                }
            }
            HiringAt::Form {
                form,
                models,
                computer,
                ..
            } => {
                self.is_form_right(form, *models, facts)?;
                if facts.computer_with_key(computer).is_none() {
                    return Err("nobody can hire there".to_owned());
                }
                self.reaches("right form");
                Ok(())
            }
            HiringAt::Hire(None) => Ok(()),
            HiringAt::Hire(Some(its)) => self.is_hire_right(&its.key, &its.page),
        }
    }
}

/// What the core knows of a Fonso out of the list of its computer.
fn member(fonso: &phone_feature::Fonso) -> Option<Member> {
    fonso.row.as_deref().map(Member::of)
}

fn word(now: &ProposalNow) -> String {
    let word = format!("{now:?}");
    word.split('(').next().unwrap_or_default().to_owned()
}

fn portrait(fonso: &FonsoId) -> Portrait {
    Portrait {
        of: Whose::Fonso(fonso.clone()),
        size: PortraitSize::Row,
    }
}

impl Computers {
    fn fills_in(&self, form: &FormPage, dice: &mut Dice) -> Option<OnHiring> {
        if let Some(hire) = &form.hire {
            return if hire.offers.try_again && !dice.once_in(5) {
                Some(OnHiring::TryAgain)
            } else if hire.offers.back && !dice.once_in(3) {
                Some(OnHiring::Back)
            } else {
                Some(OnHiring::Seen)
            };
        }
        let types = |field, number, text: String| OnHiring::Typed {
            field,
            number,
            text: text.into(),
        };
        if dice.once_in(6) {
            let runner = &dice.one_of(&form.runners)?.runner;
            let model = dice.one_of(&form.models).map(|row| &row.model);
            return Some(match (dice.below(5), model) {
                (0, _) => OnHiring::Runner {
                    id: runner.harness.clone(),
                },
                (1, Some(model)) => OnHiring::Model {
                    provider: model.provider.clone(),
                    model: model.model.clone(),
                },
                (2, _) => types(
                    Field::Name,
                    form.name.number,
                    format!("Otter {}", dice.below(3)),
                ),
                (3, _) => OnHiring::ReportsTo(None),
                _ => OnHiring::ToPlaces,
            });
        }
        match form.can {
            Ok(()) => Some(OnHiring::Hire { page: form.number }),
            Err(NotYet::PurposeMissing) => Some(types(
                Field::Purpose,
                form.purpose.number,
                "The signs along the harbour.".to_owned(),
            )),
            Err(NotYet::NameMissing | NotYet::NameTooLong) => {
                Some(types(Field::Name, form.name.number, "Otter".to_owned()))
            }
            Err(NotYet::PictureMissing) => dice.once_in(2).then_some(OnHiring::Another),
            Err(_) => None,
        }
    }

    /// Everything about the places, as a page that has read all of it would know it.
    fn around(&self, facts: &Facts) -> Around {
        let asker = |its: &phone_feature::Fonso| Asker {
            fonso: its.id.clone(),
            name: its.name.clone(),
            face: facts.face(&portrait(&its.id)),
        };
        let on = |its: &phone_feature::Fonso| facts.computer(its.on?);
        let computer = |its: &Computer| {
            let here = facts.fonsos.iter().filter(|fonso| fonso.on == Some(its.id));
            let bytes = |value: &Value| value.to_string().into_bytes();
            ComputerThere {
                key: its.key.clone(),
                name: its.name.clone(),
                machine: its.machine.as_deref().map(str::to_owned),
                answers: its.session.is_some(),
                can_hire: its.offers.of("prefrontal", "agent.hire") == Offer::Yes,
                members: here.filter_map(member).collect(),
                inventory: read_inventory(&bytes(&self.inventory(&its.key))),
                elsewhere: read_elsewhere(&bytes(&self.elsewhere())),
            }
        };
        let holder = |its: &phone_feature::Fonso| Some((its.id.clone(), on(its)?.key.clone()));
        Around {
            computers: facts.computers.iter().map(computer).collect(),
            holders: facts.fonsos.iter().filter_map(holder).collect(),
            fonsos: facts
                .fonsos
                .iter()
                .map(|its| (its.id.clone(), asker(its)))
                .collect(),
        }
    }

    fn is_form_right(&self, form: &FormPage, models: ReadNow, facts: &Facts) -> Result<(), String> {
        if form.can == Err(NotYet::Checking) || models != ReadNow::Yes {
            return Err(format!(
                "the form is {:?}, and its models are {models:?}",
                form.can
            ));
        }
        let chosen = form
            .runners
            .iter()
            .find(|row| row.is_chosen)
            .ok_or("no runner")?;
        let expected = answers::choices(&chosen.runner.harness);
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(model, by_hand)| {
                let name = answers::name(&format!("anthropic/{model}"));
                (name.unwrap_or_else(|| model.clone()), model, by_hand)
            })
            .collect();
        let shown = form.models.iter().map(|row| &row.model);
        let shown: Vec<_> = shown
            .map(|its| {
                (
                    its.name.to_string(),
                    its.model.to_string(),
                    its.only_by_hand,
                )
            })
            .collect();
        if shown != expected {
            return Err(differences(&shown, &expected));
        }
        let personas = form.personas.len() + usize::from(form.proposed_persona.is_some());
        let made_of = form
            .made_of
            .map(|its| (its.capabilities, its.flows, its.skills));
        if personas == 0 || made_of != Some((4, 1, None)) {
            return Err(format!(
                "{personas} personas, and one is made of {made_of:?}"
            ));
        }
        let heads = match &form.place.kind {
            PlaceKind::Project { head, .. } => std::slice::from_ref(head),
            PlaceKind::Workspace { heads, .. } => heads,
        };
        for head in heads {
            if head.face != facts.face(&portrait(&head.fonso)) {
                return Err("the form shows an old face".to_owned());
            }
        }
        match &form.hire {
            Some(hire) if !hire.rests => Err(format!("a hire never rests: {hire:?}")),
            _ => Ok(()),
        }
    }

    fn is_hire_right(&self, key: &str, page: &phone_hiring::HirePage) -> Result<(), String> {
        if !page.rests {
            return Err(format!("the hire {key} never rests: {page:?}"));
        }
        let kept = self.keys.iter().find(|((_, its), _)| its == key);
        let is_started = |its: &Kept| {
            its.last
                .as_ref()
                .is_some_and(|last| last["state"] == "started")
        };
        let is_done = page.steps == Some([Mark::Done; 4]);
        if is_done && !kept.is_some_and(|(_, its)| is_started(its)) {
            return Err(format!("{key} isn't done"));
        }
        self.reaches("right hire");
        Ok(())
    }
}

fn check(reached: &Reached) {
    let reached = reached.borrow();
    let expected = [
        ("right places", 100),
        ("right with 3 places", 20),
        ("right form", 50),
        ("right hire", 5),
        ("right proposal NotAHire", 5),
        ("right proposal Over", 1),
        ("hired", 100),
        ("a changed proposal is hired", 5),
        ("a hire has stopped", 10),
        ("a last word is repeated", 5),
        ("a refusal that isn't kept", 20),
        ("somebody exists", 50),
        ("another try is offered", 5),
    ];
    let too_little: Vec<_> = expected
        .iter()
        .filter(|(what, least)| reached.get(*what).copied().unwrap_or_default() < *least)
        .collect();
    assert!(
        too_little.is_empty(),
        "too little of {too_little:?} in {reached:#?}"
    );
}

#[test]
fn hiring_keeps_every_promise() {
    let (samples, reached) = (Rc::new(Samples::new()), Reached::default());
    run(|dice| Computers::new(&samples, dice, &reached), 0..1_000);
    check(&reached);
}

#[test]
#[ignore = "it takes minutes"]
fn hiring_does_so_in_many_lives() {
    let (samples, reached) = (Rc::new(Samples::new()), Reached::default());
    run(
        |dice| Computers::new(&samples, dice, &reached),
        1_000..21_000,
    );
    check(&reached);
    println!("{:#?}", reached.borrow());
}

// Single cases

/// Lets a toy computer answer everything that is asked, and draws every picture that the page wants.
fn serves(phone: &mut Phone<Hiring>, orders: Vec<Order<OpenHiring, HiringPage>>) {
    let samples = Rc::new(Samples::new());
    let mut toy = Computers::new(&samples, &mut Dice::new(1), &Reached::default());
    let studio = phone.facts.computers[0].key.clone();
    let mut orders = VecDeque::from(orders);
    while let Some(order) = orders.pop_front() {
        match order {
            Order::Ask { number, call, .. } => {
                let Said::Body(body) = toy.answers(&studio, &call) else {
                    panic!("nobody answers {call:?}");
                };
                orders.extend(phone.hears(Event::Answered(number, Ok(body))));
            }
            Order::Portraits(_, portraits) => {
                let drawn = |its: Portrait| {
                    let file = Some("a picture".into());
                    (
                        its,
                        Face {
                            file,
                            ..Face::default()
                        },
                    )
                };
                let facts = Facts {
                    portraits: portraits.into_iter().map(drawn).collect(),
                    ..(*phone.facts).clone()
                };
                orders.extend(phone.learns(facts));
            }
            Order::Forget(number) => {
                let is_it = |its: &Order<_, _>| matches!(its, Order::Ask { number: one, .. } if *one == number);
                orders.retain(|its| !is_it(its));
            }
            other => panic!("it only reads: {other:?}"),
        }
    }
}

fn without_program_status() -> phone_feature::Computer {
    let mut studio = computer(1, "studio", Some(5));
    // The form tests without a status reply use a computer that doesn't offer that reading.
    studio.offers = phone_feature::Offers::new(
        phone_wire::operations::OPERATIONS
            .iter()
            .filter_map(|(service, operation, _)| {
                (*operation != "harness.status").then_some((*service, *operation))
            }),
        true,
    );
    studio
}

/// The form for a new Fonso under Juniper, filled in.
fn filled(hires: Option<Arc<[OpenHire]>>) -> Phone<Hiring> {
    let studio = without_program_status();
    let juniper = phone_feature::Fonso {
        row: Some(row(0)),
        ..fonso("fonso-0", "Juniper", Some(ComputerId(1)))
    };
    let facts = Facts {
        fonsos: Arc::new([juniper]),
        hires,
        ..facts(std::slice::from_ref(&studio))
    };
    let mut phone = Phone::new(Hiring::new(Random::system()), facts);
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::Places(None)));
    serves(&mut phone, orders);
    let choose = OnHiring::Choose {
        computer: studio.key,
        is_workspace: false,
        place: "project-0".into(),
    };
    let orders = phone.hears(Event::Input(PAGE, choose));
    serves(&mut phone, orders);
    let typed = OnHiring::Typed {
        field: Field::Purpose,
        number: 1,
        text: "The signs along the harbour.".into(),
    };
    phone.hears(Event::Input(PAGE, typed));
    phone
}

fn form(phone: &Phone<Hiring>) -> &FormPage {
    match &phone.page().at {
        HiringAt::Form { form, .. } => form,
        other => panic!("no form: {other:?}"),
    }
}

fn presses(phone: &mut Phone<Hiring>) -> Vec<HireRequest> {
    let press = OnHiring::Hire {
        page: form(phone).number,
    };
    let orders = phone.hears(Event::Input(PAGE, press)).into_iter();
    let hire = |order| match order {
        Order::Hire(request) => Some(request),
        _ => None,
    };
    orders.filter_map(hire).collect()
}

/// The answers to this hire were lost, so the page offers "Try again".
fn lost(request: &HireRequest) -> Option<Arc<[OpenHire]>> {
    let hire = OpenHire {
        key: request.key.as_str().into(),
        computer: request.computer.clone(),
        facts: Arc::new(HireFacts::read(&request.params)),
        now: HireNow {
            standing: Standing::MayHaveHired,
            stage: Stage::Rests(Heard::NoAnswer),
        },
    };
    Some(Arc::new([hire]))
}

#[test]
fn two_presses_of_one_finger_hire_once() {
    let mut phone = filled(Some(Arc::new([])));
    assert_eq!(form(&phone).can, Ok(()));
    let [request] = &presses(&mut phone)[..] else {
        panic!("it hires");
    };
    assert_eq!(request.computer, phone.facts.computers[0].key);
    assert_eq!(presses(&mut phone), []);
}

/// The same hire can have been sent before the app was started. Under another key it would hire a second Fonso.
#[test]
fn nobody_can_hire_before_the_last_hires_are_known() {
    let mut phone = filled(None);
    assert_eq!(form(&phone).can, Err(NotYet::Checking));
    assert_eq!(presses(&mut phone), []);
    let known = Facts {
        hires: Some(Arc::new([])),
        ..(*phone.facts).clone()
    };
    phone.learns(known);
    assert_eq!(form(&phone).can, Ok(()));
    assert_eq!(presses(&mut phone).len(), 1);
}

/// A hire that is tried again can end as it did before, and the page may never see it on its way in between. The form still has to hear of
/// that second end, or it would wait for ever.
#[test]
fn the_same_end_is_heard_a_second_time() {
    let mut phone = filled(Some(Arc::new([])));
    let request = presses(&mut phone).remove(0);
    let ended = |phone: &mut Phone<Hiring>| {
        let facts = Facts {
            hires: lost(&request),
            ..(*phone.facts).clone()
        };
        phone.learns(facts);
        form(phone).hire.clone().expect("the page of the hire")
    };
    assert!(ended(&mut phone).offers.try_again);
    let orders = phone.hears(Event::Input(PAGE, OnHiring::TryAgain));
    assert!(matches!(&orders[..], [Order::HireAgain(key)] if *key == request.key));
    // The facts of this moment still say how the first send has ended.
    assert!(!form(&phone).hire.as_ref().expect("its page").rests);
    assert!(ended(&mut phone).offers.try_again);
}

/// The app crashes in front, after the person has read that the Fonso is hired. The phone has forgotten the hire by then, and Android only
/// has the form from before the press. The computer knows the key, and repeats its answer.
#[test]
fn a_crash_after_a_hire_leads_to_no_second_fonso() {
    let mut phone = filled(Some(Arc::new([])));
    let saved = match &phone.page().at {
        HiringAt::Form { saved, .. } => saved.clone(),
        other => panic!("no form: {other:?}"),
    };
    let first = presses(&mut phone).remove(0);
    let started = |request: &HireRequest| OpenHire {
        key: request.key.as_str().into(),
        computer: request.computer.clone(),
        facts: Arc::new(HireFacts::read(&request.params)),
        now: HireNow {
            standing: Standing::Settled,
            stage: Stage::Rests(Heard::Started {
                fonso: Some("hired-0".into()),
            }),
        },
    };
    let with = |phone: &Phone<Hiring>, hires: Vec<OpenHire>| Facts {
        hires: Some(hires.into()),
        ..(*phone.facts).clone()
    };
    phone.learns(with(&phone, vec![started(&first)]));
    let orders = phone.hears(Event::Input(PAGE, OnHiring::Seen));
    assert!(matches!(&orders[..], [Order::HireSeen(key)] if *key == first.key));

    let forgotten = Facts {
        portraits: Arc::new([]),
        ..with(&phone, Vec::new())
    };
    let computer = first.computer.clone();
    let mut later = Phone::new(Hiring::new(Random::system()), forgotten);
    let orders = later.hears(Event::Opened(PAGE, OpenHiring::Again { computer, saved }));
    serves(&mut later, orders);
    assert_eq!(form(&later).can, Ok(()));
    let again = presses(&mut later).remove(0);
    assert_eq!((&again.key, &again.params), (&first.key, &first.params));
    later.learns(with(&later, vec![started(&again)]));
    let page = form(&later).hire.as_ref().expect("the page of the hire");
    assert_eq!(page.offers.open, Some("hired-0".into()));
}

// Why no models are offered on the hiring form, and the ten-second reading while a program starts.

const EMPTY_MODELS: &str =
    include_str!("../../../phone-panel/fixtures/route-head-choices-empty-v1/empty.json");

fn empty_samples() -> Value {
    serde_json::from_str(EMPTY_MODELS).expect("it's JSON")
}

fn model_asks(orders: &[Order<OpenHiring, HiringPage>]) -> Vec<(phone_feature::Number, Call)> {
    orders
        .iter()
        .filter_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == "route.head_choices" => {
                Some((*number, call.clone()))
            }
            _ => None,
        })
        .collect()
}

/// Switches the form to `opencode2` and gives the number and moment of the models question that went out.
fn asks_opencode2(phone: &mut Phone<Hiring>) -> (phone_feature::Number, i64) {
    let at = phone.now.steady;
    let orders = phone.hears(Event::Input(
        PAGE,
        OnHiring::Runner {
            id: "opencode2".to_owned().into(),
        },
    ));
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "{orders:?}");
    (asks[0].0, at)
}

fn models_progress(phone: &Phone<Hiring>) -> ReadNow {
    match &phone.page().at {
        HiringAt::Form { models, .. } => *models,
        other => panic!("no form: {other:?}"),
    }
}

fn advance(phone: &mut Phone<Hiring>, span: i64) {
    phone.now.steady += span;
    phone.now.real += span;
}

fn pending_reply() -> Vec<u8> {
    empty_samples()["list-pending"]["reply"]
        .to_string()
        .into_bytes()
}

fn with_program_status() -> Phone<Hiring> {
    let mut phone = filled(Some(Arc::new([])));
    let mut facts = (*phone.facts).clone();
    Arc::make_mut(&mut facts.computers)[0].offers = phone_feature::Offers::new(
        [
            ("striatum", "route.head_choices"),
            ("thalamus-harness", "harness.status"),
            ("thalamus-harness", "harness.install"),
        ],
        true,
    );
    phone.learns(facts);
    phone
}

fn no_login() -> Vec<u8> {
    empty_samples()["no-login-fits"]["reply"]
        .to_string()
        .into_bytes()
}

fn status_of(orders: &[Order<OpenHiring, HiringPage>]) -> phone_feature::Number {
    let asked: Vec<_> = orders
        .iter()
        .filter_map(|order| match order {
            Order::Ask {
                number,
                session,
                call,
                ..
            } if call.operation == "harness.status" => {
                assert_eq!(
                    (*session, call.service, call.params.as_str()),
                    (5, "thalamus-harness", "{}")
                );
                Some(*number)
            }
            _ => None,
        })
        .collect();
    let [status] = asked.as_slice() else {
        panic!("one status check: {orders:?}");
    };
    *status
}

#[test]
fn hiring_checks_empty_models_until_the_program_is_ready_and_gives_it_time_to_find_logins() {
    let mut phone = with_program_status();
    let (first, at) = asks_opencode2(&mut phone);
    let status = status_of(&phone.hears(Event::Answered(first, Ok(no_login()))));
    assert_eq!(models_progress(&phone), ReadNow::NotYet);
    assert_eq!(form(&phone).models_empty, None);
    phone.hears(Event::Answered(
        status,
        Ok(answers::program_reply("opencode-in-progress")),
    ));
    assert!(
        matches!(&form(&phone).models_empty, Some(ModelsWhy::Program(line))
        if matches!(line.says, phone_programs::Says::Installing(_)))
    );
    assert_eq!(phone.feature.wake_at(), Some(at + 10_000));

    let ready = include_bytes!(
        "../../../phone-programs/fixtures/thalamus-harness-install-v1.6/opencode-own-ready.reply.json"
    );
    for (after, expected) in [
        (10_000, ModelsWhy::Pending),
        (329_999, ModelsWhy::Pending),
        (10_000, ModelsWhy::NoLoginFits),
    ] {
        advance(&mut phone, after);
        let orders = phone.hears(Event::Wakes);
        let [(ask, _)] = model_asks(&orders)[..] else {
            panic!("poll: {orders:?}");
        };
        let status = status_of(&phone.hears(Event::Answered(ask, Ok(no_login()))));
        phone.hears(Event::Answered(status, Ok(ready.to_vec())));
        assert_eq!(form(&phone).models_empty, Some(expected));
    }
    assert_eq!(phone.feature.wake_at(), None);
}

#[test]
fn hiring_shows_each_program_line_ahead_of_the_routing_reason() {
    for (reply, state, button) in answers::program_rows() {
        let mut phone = with_program_status();
        let (models, _) = asks_opencode2(&mut phone);
        let status = status_of(&phone.hears(Event::Answered(models, Ok(no_login()))));
        phone.hears(Event::Answered(status, Ok(reply)));
        let Some(ModelsWhy::Program(line)) = &form(&phone).models_empty else {
            panic!("expected a program line for {state}");
        };
        assert_eq!(answers::says(line), state);
        assert_eq!(line.program, phone_programs::Program::OpenCode);
        assert_eq!(line.computer, phone.facts.computers[0].key);
        assert_eq!(line.button, button, "{state}");
    }
}

#[test]
fn hiring_updates_install_bytes_without_touching_the_form() {
    let mut phone = with_program_status();
    let (first, _) = asks_opencode2(&mut phone);
    let status = status_of(&phone.hears(Event::Answered(first, Ok(no_login()))));
    let body = answers::program_reply("opencode-in-progress");
    phone.hears(Event::Answered(status, Ok(body.clone())));
    for (field, number, text) in [
        (
            Field::Purpose,
            form(&phone).purpose.number,
            "Count seal pups.",
        ),
        (Field::Name, form(&phone).name.number, "Nereid"),
    ] {
        phone.hears(Event::Input(
            PAGE,
            OnHiring::Typed {
                field,
                number,
                text: text.to_owned().into(),
            },
        ));
    }
    let mut before = form(&phone).clone();
    let Some(ModelsWhy::Program(line)) = before.models_empty.take() else {
        panic!("installing line");
    };
    assert!(matches!(
        line.says,
        phone_programs::Says::Installing(phone_programs::Bar::Loading { received: 4196, .. })
    ));
    advance(&mut phone, 10_000);
    let models = model_asks(&phone.hears(Event::Wakes))[0].0;
    let status = status_of(&phone.hears(Event::Answered(models, Ok(no_login()))));
    let mut later: Value = serde_json::from_slice(&body).unwrap();
    later["result"]["harnesses"][2]["received_bytes"] = json!(8200);
    phone.hears(Event::Answered(status, Ok(later.to_string().into_bytes())));
    let mut after = form(&phone).clone();
    let Some(ModelsWhy::Program(line)) = after.models_empty.take() else {
        panic!("updated installing line");
    };
    assert!(matches!(
        line.says,
        phone_programs::Says::Installing(phone_programs::Bar::Loading { received: 8200, .. })
    ));
    assert!(after.number > before.number);
    after.number = before.number;
    assert_eq!(after, before);
}

#[test]
fn hiring_shows_a_cause_above_the_legacy_empty_model_reason() {
    let pairs: Value = serde_json::from_str(include_str!(
        "../../../phone-panel/fixtures/route-picker-causes-v1/pairs.json"
    ))
    .unwrap();
    let mut phone = filled(Some(Arc::new([])));
    let (number, _) = asks_opencode2(&mut phone);
    phone.hears(Event::Answered(
        number,
        Ok(pairs["no-fitting-login"]["after"].to_string().into_bytes()),
    ));
    assert_eq!(form(&phone).models_empty, Some(ModelsWhy::NoLoginFits));
    let HiringAt::Form {
        models_trouble: Some(trouble),
        ..
    } = &phone.page().at
    else {
        panic!("the form should explain why there are no models");
    };
    assert_eq!(
        sentences::text(&trouble.says),
        "None of your sign-ins and keys work with the chosen program."
    );
}

#[test]
fn hiring_says_why_the_four_recorded_lists_are_empty() {
    let samples = empty_samples();
    assert_eq!(samples.as_object().map(|it| it.len()), Some(4));
    for (name, expected) in [
        ("list-pending", Some(ModelsWhy::Pending)),
        ("no-login-fits", Some(ModelsWhy::NoLoginFits)),
        ("switched-off", Some(ModelsWhy::SwitchedOff)),
        ("unknown-runner", None),
    ] {
        let mut phone = filled(Some(Arc::new([])));
        let (number, at) = asks_opencode2(&mut phone);
        let reply = samples[name]["reply"].to_string().into_bytes();
        phone.hears(Event::Answered(number, Ok(reply)));
        assert_eq!(form(&phone).models_empty, expected, "{name}");
        assert!(form(&phone).models.is_empty(), "{name}");
        assert_eq!(models_progress(&phone), ReadNow::Yes, "{name}");
        assert_eq!(form(&phone).computer.name.as_ref(), "studio");
        let chosen = form(&phone)
            .runners
            .iter()
            .find(|row| row.is_chosen)
            .map(|row| row.runner.name.as_ref());
        assert_eq!(chosen, Some("OpenCode 2"));
        if expected == Some(ModelsWhy::Pending) {
            assert_eq!(phone.feature.wake_at(), Some(at + 10_000));
        } else {
            // Only a program that is still starting is read again by itself.
            assert_eq!(phone.feature.wake_at(), None, "{name}");
            advance(&mut phone, 30_000);
            let orders = phone.hears(Event::Wakes);
            assert!(model_asks(&orders).is_empty(), "{name}: {orders:?}");
        }
    }

    // A reason this version doesn't know is no reason, and an answer with models never has one.
    for body in [
        json!({"result": {"models": [], "empty": {"reason": "from-a-later-version"}}}),
        json!({"result": {"models": [], "empty": "list_pending"}}),
        json!({"result": {"models": [{"provider": "openai", "model": "sol"}], "empty": {"reason": "list_pending"}}}),
    ] {
        let mut phone = filled(Some(Arc::new([])));
        let (number, _) = asks_opencode2(&mut phone);
        phone.hears(Event::Answered(number, Ok(body.to_string().into_bytes())));
        assert_eq!(form(&phone).models_empty, None, "{body}");
        assert_eq!(
            form(&phone).models.is_empty(),
            body["result"]["models"]
                .as_array()
                .is_none_or(Vec::is_empty)
        );
        assert_eq!(phone.feature.wake_at(), None, "{body}");
    }
}

#[test]
fn hiring_asks_a_starting_program_every_ten_seconds_and_keeps_choices() {
    let mut phone = filled(Some(Arc::new([])));
    let (first, t0) = asks_opencode2(&mut phone);
    phone.hears(Event::Answered(first, Ok(pending_reply())));
    assert_eq!(form(&phone).models_empty, Some(ModelsWhy::Pending));
    assert_eq!(phone.feature.wake_at(), Some(t0 + 10_000));

    // While it waits, the person writes the form.
    let purpose_number = form(&phone).purpose.number;
    let name_number = form(&phone).name.number;
    for (field, number, text) in [
        (Field::Purpose, purpose_number, "Count the harbour seals."),
        (Field::Name, name_number, "Nereid"),
    ] {
        phone.hears(Event::Input(
            PAGE,
            OnHiring::Typed {
                field,
                number,
                text: text.to_owned().into(),
            },
        ));
    }

    advance(&mut phone, 9_999);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
    advance(&mut phone, 1);
    let orders = phone.hears(Event::Wakes);
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "{orders:?}");
    let second = asks[0].0;
    // During the repeat the old list and reason stay, and `ReadNow` stays Yes.
    assert_eq!(form(&phone).models_empty, Some(ModelsWhy::Pending));
    assert_eq!(models_progress(&phone), ReadNow::Yes);

    // No second question while the repeat is still out.
    advance(&mut phone, 1_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());

    // The second answer is still starting: next question ten seconds after the last question left.
    advance(&mut phone, 1_000);
    phone.hears(Event::Answered(second, Ok(pending_reply())));
    assert_eq!(form(&phone).models_empty, Some(ModelsWhy::Pending));
    assert_eq!(phone.feature.wake_at(), Some(t0 + 20_000));

    advance(&mut phone, 8_000);
    let orders = phone.hears(Event::Wakes);
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "{orders:?}");
    let third = asks[0].0;

    phone.hears(Event::Answered(
        third,
        Ok(answers::CHOICES.as_bytes().to_vec()),
    ));
    assert_eq!(form(&phone).models_empty, None);
    assert!(!form(&phone).models.is_empty());
    assert!(form(&phone).model.is_some());
    assert_eq!(
        form(&phone).purpose.text.as_str(),
        "Count the harbour seals."
    );
    assert_eq!(form(&phone).name.text.as_str(), "Nereid");
    assert_eq!(phone.feature.wake_at(), None);

    advance(&mut phone, 60_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
}

#[test]
fn hiring_keeps_the_pending_reason_when_a_repeat_fails_and_waits_ten_seconds() {
    let mut phone = filled(Some(Arc::new([])));
    let (first, t0) = asks_opencode2(&mut phone);
    phone.hears(Event::Answered(first, Ok(pending_reply())));

    advance(&mut phone, 10_000);
    let orders = phone.hears(Event::Wakes);
    let second = model_asks(&orders)[0].0;

    advance(&mut phone, 1_000);
    phone.hears(Event::Answered(second, Err(phone_feature::Failure::Lost)));
    assert_eq!(form(&phone).models_empty, Some(ModelsWhy::Pending));
    assert_eq!(models_progress(&phone), ReadNow::Yes);
    // Not the five-second failure pause: the next try is at the next ten-second mark.
    assert_eq!(phone.feature.wake_at(), Some(t0 + 20_000));

    advance(&mut phone, 4_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
    advance(&mut phone, 5_000);
    let orders = phone.hears(Event::Wakes);
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1);
    let third = asks[0].0;

    // An answer that can't be read at all is a failed repeat too.
    advance(&mut phone, 1_000);
    phone.hears(Event::Answered(third, Ok(b"not json".to_vec())));
    assert_eq!(form(&phone).models_empty, Some(ModelsWhy::Pending));
    assert_eq!(models_progress(&phone), ReadNow::Yes);
    assert_eq!(phone.feature.wake_at(), Some(t0 + 30_000));
}

#[test]
fn hiring_pauses_when_not_seen_and_stops_when_closed() {
    let mut phone = filled(Some(Arc::new([])));
    let (first, t0) = asks_opencode2(&mut phone);
    phone.hears(Event::Answered(first, Ok(pending_reply())));

    // App to the back: nothing is asked on the timer. Back in front after ten seconds: asked at once.
    let back = Facts {
        in_front: false,
        ..(*phone.facts).clone()
    };
    phone.learns(back);
    advance(&mut phone, 20_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
    let front = Facts {
        in_front: true,
        ..(*phone.facts).clone()
    };
    let orders = phone.learns(front);
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "it didn't ask at once on coming back");
    phone.hears(Event::Answered(asks[0].0, Ok(pending_reply())));
    assert_eq!(phone.feature.wake_at(), Some(t0 + 30_000));

    // Covered by another page: paused as well.
    let covered = Facts {
        on_top: Some(PAGE + 1),
        ..(*phone.facts).clone()
    };
    phone.learns(covered);
    advance(&mut phone, 10_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
    assert_eq!(phone.feature.wake_at(), None);

    // Uncovered: ten seconds have passed since the last question left, so it asks at once.
    let uncovered = Facts {
        on_top: Some(PAGE),
        ..(*phone.facts).clone()
    };
    let orders = phone.learns(uncovered);
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "{orders:?}");
    phone.hears(Event::Answered(asks[0].0, Ok(pending_reply())));

    // Closed while the timer waits: never asked again.
    phone.hears(Event::Closed(PAGE));
    assert_eq!(phone.feature.wake_at(), None);
    advance(&mut phone, 60_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
}

/// "The hire couldn't be made." is all that the page has for a code without a sentence of its own.
#[test]
fn a_hire_that_was_refused_for_an_unknown_reason_says_what_the_computer_says() {
    let samples: Value = serde_json::from_str(HIRES).expect("JSON");
    for (name, expected) in [
        (
            "hire-purpose-too-long",
            Some(
                "Your description of what this Fonso is for is too long. It can have at most 500 characters.",
            ),
        ),
        ("hire-placement-taken", None),
    ] {
        let mut phone = filled(Some(Arc::new([])));
        let request = presses(&mut phone).pop().expect("the hire went out");
        let answer = samples[name]["reply"].to_string();
        let hire = OpenHire {
            now: HireNow {
                standing: Standing::Settled,
                stage: Stage::Rests(Heard::read(answer.as_bytes())),
            },
            ..lost(&request).expect("a hire")[0].clone()
        };
        phone.learns(Facts {
            hires: Some(Arc::new([hire])),
            ..(*phone.facts).clone()
        });
        assert!(form(&phone).hire.is_some());
        let said = phone.page().refused.as_deref().map(reads);
        assert_eq!(said.as_deref(), expected, "{name}");
    }
}

#[test]
fn hiring_paused_while_the_hires_status_lies_over_the_form() {
    let mut phone = filled(Some(Arc::new([])));
    let number = form(&phone).number;
    let orders = phone.hears(Event::Input(PAGE, OnHiring::Hire { page: number }));
    assert!(form(&phone).hire.is_some());
    let request = orders
        .iter()
        .find_map(|order| match order {
            Order::Hire(request) => Some(request.clone()),
            _ => None,
        })
        .expect("the hire went out");
    // The computer knows of this hire, so a restored form finds it again and keeps its page.
    phone.learns(Facts {
        hires: lost(&request),
        ..(*phone.facts).clone()
    });
    let saved = match &phone.page().at {
        HiringAt::Form { saved, .. } => saved.clone(),
        other => panic!("no form: {other:?}"),
    };
    let computer = phone.facts.computers[0].key.clone();
    phone.hears(Event::Closed(PAGE));
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::Again { computer, saved }));
    assert!(
        form(&phone).hire.is_some(),
        "the hire's status stands in front"
    );
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "{orders:?}");
    phone.hears(Event::Answered(asks[0].0, Ok(pending_reply())));
    assert_eq!(form(&phone).models_empty, Some(ModelsWhy::Pending));

    advance(&mut phone, 30_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty(), "{orders:?}");
}

#[test]
fn hiring_counts_no_old_answer_when_chosen_left_and_chosen_again() {
    let mut phone = filled(Some(Arc::new([])));
    let (first, _) = asks_opencode2(&mut phone);

    // Leave `opencode2` for `broca` and come back before either answered.
    let orders = phone.hears(Event::Input(PAGE, OnHiring::Runner { id: "broca".into() }));
    assert!(orders.contains(&Order::Forget(first)), "{orders:?}");
    let broca = model_asks(&orders)[0].0;
    let orders = phone.hears(Event::Input(
        PAGE,
        OnHiring::Runner {
            id: "opencode2".into(),
        },
    ));
    assert!(orders.contains(&Order::Forget(broca)), "{orders:?}");
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1);
    let current = asks[0].0;
    assert_ne!(current, first);

    // Late answers to the two earlier questions don't fill the form.
    phone.hears(Event::Answered(
        first,
        Ok(answers::CHOICES.as_bytes().to_vec()),
    ));
    assert!(form(&phone).models.is_empty());
    assert_eq!(form(&phone).models_empty, None);
    phone.hears(Event::Answered(current, Ok(pending_reply())));
    assert_eq!(form(&phone).models_empty, Some(ModelsWhy::Pending));

    // Leaving the form also stops its model timer.
    let orders = phone.hears(Event::Input(PAGE, OnHiring::ToPlaces));
    assert!(model_asks(&orders).is_empty());
    advance(&mut phone, 60_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
}

#[test]
fn hiring_reads_a_starting_program_even_without_a_name_for_it() {
    // A proposal's runner that isn't among the named ones has no name for people on the page.
    let studio = without_program_status();
    let juniper = Asker {
        fonso: "fonso-0".into(),
        name: Some("Juniper".into()),
        face: Face::default(),
    };
    let opening = phone_hiring::Opening {
        id: [9; 32],
        computer: studio.key.clone(),
        computer_name: Arc::new(phone_views::ComputerName {
            name: "studio".into(),
            mark: None,
        }),
        place: phone_hiring::Place {
            kind: PlaceKind::Project {
                id: "project-0".into(),
                head: juniper,
            },
            name: "garden".into(),
            folders: vec!["/work/garden".into()],
        },
        reports_to: None,
        taken_names: Vec::new(),
        runners: vec![phone_hiring::Runner {
            harness: "mystery".into(),
            name: "".into(),
        }],
        creature: phone_hiring::Creature {
            kind: "creature.wild".into(),
            version: 1,
            seed: [3; 32],
        },
        proposal: None,
    };
    let (rules_form, _) = phone_hiring::Hiring::open(opening);
    let saved = rules_form.save();

    let mut phone = Phone::new(
        Hiring::new(Random::system()),
        facts(std::slice::from_ref(&studio)),
    );
    let orders = phone.hears(Event::Opened(
        PAGE,
        OpenHiring::Again {
            computer: studio.key.clone(),
            saved,
        },
    ));
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "{orders:?}");
    let t0 = phone.now.steady;
    phone.hears(Event::Answered(asks[0].0, Ok(pending_reply())));
    assert_eq!(form(&phone).models_empty, None);
    assert_eq!(phone.feature.wake_at(), Some(t0 + 10_000));

    advance(&mut phone, 10_000);
    let orders = phone.hears(Event::Wakes);
    assert_eq!(model_asks(&orders).len(), 1, "{orders:?}");
}

#[test]
fn hiring_closed_while_a_repeat_is_out_forgets_it_and_ignores_its_answer() {
    let mut phone = filled(Some(Arc::new([])));
    let (first, _) = asks_opencode2(&mut phone);
    phone.hears(Event::Answered(first, Ok(pending_reply())));
    advance(&mut phone, 10_000);
    let orders = phone.hears(Event::Wakes);
    let repeat = model_asks(&orders)[0].0;

    let orders = phone.hears(Event::Closed(PAGE));
    assert!(orders.contains(&Order::Forget(repeat)), "{orders:?}");
    assert_eq!(phone.feature.wake_at(), None);

    let orders = phone.hears(Event::Answered(
        repeat,
        Ok(answers::CHOICES.as_bytes().to_vec()),
    ));
    assert!(orders.is_empty(), "{orders:?}");
    assert!(form(&phone).models.is_empty());
    assert_eq!(phone.feature.wake_at(), None);
}
