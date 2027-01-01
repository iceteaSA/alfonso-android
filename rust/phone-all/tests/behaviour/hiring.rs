//! Hiring a Fonso in the toy world: the form with everything that it reads, the lists in which its place is picked and changed at any moment, a
//! changed proposal, and hires whose answers get lost, at three computers. **A hire names the place that was on the pressed page.** **At the end there's never a second Fonso for the same words.**

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{
    Hiring, HiringAt, HiringPage, LooksPage, OnHiring, OpenHiring, Picker, PickerPage, PickerRow,
    Picks, PlaceRows, PlaceToMake, ProposalNow, ReadNow,
};
use phone_feature::world::{Dice, Said, Toy, computer, fonso, run};
use phone_feature::{
    Call, Computer, ComputerId, ComputerKey, Event, Face, Facts, Feature, FonsoId, Heard,
    HireFacts, HireNow, HireRequest, Offer, Offered, OpenHire, Order, Portrait, PortraitSize,
    QuestionId, Random, Stage, Standing, Whose,
};
use phone_hiring::ModelsWhy;
use phone_hiring::{
    Around, ComputerThere, Field, FormPage, InWorkspace, Mark, Member, NewProject, NewWorkspace,
    NotYet, Place, PlaceKind, RegisterStatus, Saved, places, read_elsewhere, read_inventory,
};
use phone_views::Asker;
use phone_wire::FleetRow;
use serde_json::{Value, json};

use crate::answers;
use crate::by_hand::{PAGE, Phone, differences, facts, fleet_row, words as reads};

/// The answers of the toy computers have the form of these samples.
const HIRES: &str = include_str!("../../../phone-hiring/fixtures/hire-app-v1/samples.json");
const LISTS: &str = include_str!("../../fixtures/projects-place-v1.16/list.json");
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

struct Registered {
    words: Value,
    project: String,
    workspace: String,
}

struct Computers {
    samples: Rc<Samples>,
    rows: Vec<Arc<FleetRow>>,
    /// Those that differ from the sample: which workspaces are on which computer.
    workspaces: BTreeMap<ComputerKey, Vec<Workspace>>,
    questions: BTreeMap<(ComputerKey, String), Value>,
    keys: BTreeMap<(ComputerKey, String), Kept>,
    registered: BTreeMap<(ComputerKey, String), Registered>,
    hired: usize,
    /// The newest state of a form that Android would have kept.
    saved: RefCell<Option<Saved>>,
    /// The places of the pages on which somebody has pressed "Hire", each with its computer.
    pressed: Vec<(ComputerKey, Value)>,
    pressed_register: Vec<(ComputerKey, Value)>,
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
            registered: BTreeMap::new(),
            hired: 0,
            saved: RefCell::new(None),
            pressed: Vec::new(),
            pressed_register: Vec::new(),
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
        // Nobody leads the last two, and every computer has them. The last one has no folder anywhere.
        let projects = (0..4).map(|number| {
            let mut row = project.clone();
            row["projectId"] = json!(format!("project-{number}"));
            row["name"] = json!(format!("Garden {number}"));
            row["workspaceId"] = json!(["workspace-0", "workspace-1", "workspace-0", ""][number]);
            if number == 3 {
                row["roots"] = json!([]);
            }
            row
        });
        let made = self.registered.iter().filter(|((on, _), _)| on == computer);
        let new_workspaces = made.clone().filter_map(|(_, its)| {
            let name = its.words["workspace"]["name"].as_str()?;
            Some(json!({"workspaceId": its.workspace, "name": name}))
        });
        let new_projects = made.map(|(_, its)| {
            json!({"projectId": its.project, "name": its.words["name"], "workspaceId": its.workspace, "roots": []})
        });
        list["result"]["workspaces"] = workspaces.chain(new_workspaces).collect();
        list["result"]["projects"] = projects.chain(new_projects).collect();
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
        if !self
            .pressed
            .contains(&(computer.clone(), words["placement"].clone()))
        {
            self.wrong = Some(format!("no page had {} there", words["placement"]));
        }
        let is_there = |its: &Kept| its.words == words && its.fonso.is_some();
        // At another computer the same words are another hire: the person has changed the computer in between.
        let others = (self.keys.iter()).filter(|(its, _)| **its != at && its.0 == at.0);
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

    /// The registry replays a made project before checking names or asking the person again.
    fn registers(&mut self, computer: &ComputerKey, params: &str) -> Said {
        let mut words: Value = serde_json::from_str(params).expect("register params");
        let key = words
            .as_object_mut()
            .and_then(|words| words.remove("requestKey"));
        let key = key.as_ref().and_then(Value::as_str).expect("a request key");
        let at = (computer.clone(), key.to_owned());
        let made = |its: &Registered| {
            body(
                &json!({ "result": {"projectId": its.project, "workspaceId": its.workspace, "name": its.words["name"]} }),
            )
        };
        if !self
            .pressed_register
            .contains(&(computer.clone(), words.clone()))
        {
            self.wrong = Some("register sent something that wasn't on the pressed page".into());
        }
        if let Some(its) = self.registered.get(&at) {
            if its.words != words {
                self.wrong = Some("register replayed a key with different words".into());
            }
            self.reaches("register replays a project");
            return made(its);
        }
        if self.dice.once_in(7) {
            return Said::Refused("operator_declined");
        }
        let inventory = self.inventory(computer);
        let (workspace, new) = match words["workspaceId"].as_str() {
            Some(id)
                if inventory["result"]["workspaces"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|workspace| workspace["workspaceId"] == id) =>
            {
                (id.to_owned(), false)
            }
            Some(_) => return Said::Refused("workspace_unknown"),
            None => (format!("workspace-new-{}", self.registered.len()), true),
        };
        if let Some(existing) = inventory["result"]["projects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|its| its["name"] == words["name"] && its["workspaceId"] == workspace)
        {
            return Said::RefusedWith {
                code: "name_taken",
                detail: Some(
                    json!({"project_id": existing["projectId"]})
                        .to_string()
                        .into_bytes(),
                ),
                message: None,
            };
        }
        if new
            && let Some(existing) = inventory["result"]["workspaces"]
                .as_array()
                .unwrap()
                .iter()
                .find(|its| its["name"] == words["workspace"]["name"])
        {
            return Said::RefusedWith {
                code: "name_taken",
                detail: Some(
                    json!({"workspace_id": existing["workspaceId"]})
                        .to_string()
                        .into_bytes(),
                ),
                message: None,
            };
        }
        let project = format!("project-new-{}", self.registered.len());
        self.pressed
            .push((computer.clone(), json!({"project_id": project})));
        let its = Registered {
            words,
            project,
            workspace,
        };
        let result = if self.dice.once_in(3) {
            Said::Refused("hub_write_unsettled")
        } else {
            made(&its)
        };
        self.registered.insert(at, its);
        self.reaches("register creates a project");
        result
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
            2..=5 => {
                let saved = self.saved.borrow().clone()?;
                OpenHiring::Again { saved }
            }
            _ => {
                let begun_at = format!("fonso-{}", dice.below(4));
                OpenHiring::New(dice.once_in(2).then(|| begun_at.as_str().into()))
            }
        })
    }

    fn does(&mut self, page: &HiringPage, dice: &mut Dice) -> Option<OnHiring> {
        match &page.at {
            HiringAt::Proposal(_) => None,
            HiringAt::Form {
                form,
                place,
                picker,
                computer,
                looks,
                ..
            } => {
                if form.hire.is_none() && dice.once_in(8) {
                    let row = looks.as_ref().and_then(|its| dice.one_of(&its.kinds));
                    return Some(match row.filter(|_| !dice.once_in(3)) {
                        Some(row) => OnHiring::Kind {
                            kind: row.kind.clone(),
                        },
                        None => OnHiring::Looks {
                            open: looks.is_none(),
                        },
                    });
                }
                if form.hire.is_none()
                    && dice.once_in(4)
                    && let Some(hire) = dice.one_of(&page.hires)
                {
                    // It came from another form, and has a row here.
                    let key = hire.key.clone();
                    self.reaches("a hire of another form");
                    return Some(match hire.page.offers.try_again && !dice.once_in(4) {
                        true => OnHiring::TryAgainOf { key },
                        false => OnHiring::SeenOf { key },
                    });
                }
                let did = match picker {
                    Some(picker) if form.hire.is_none() => picks(picker, dice),
                    _ => self.fills_in(form, place, dice),
                };
                if let (Some(OnHiring::Hire { .. }), Some(computer), Some(place)) =
                    (&did, computer, &form.place)
                {
                    match &place.kind {
                        PlaceKind::New { project, workspace } => {
                            let name = match project {
                                NewProject::Named(name) => name,
                                NewProject::LikeTheFonso => form.name.text.as_str().trim(),
                            };
                            let mut words = json!({"name": name, "roots": []});
                            match workspace {
                                NewWorkspace::There { id, .. } => words["workspaceId"] = json!(id),
                                NewWorkspace::Named(name) => {
                                    words["workspace"] = json!({"name": name})
                                }
                                NewWorkspace::Missing => return did,
                            }
                            self.pressed_register.push((computer.clone(), words));
                        }
                        _ => self
                            .pressed
                            .push((computer.clone(), placement(place, form))),
                    }
                }
                did
            }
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
        match call.operation {
            "register" => self.registers(computer, &call.params),
            "agent.hire" => self.hires(computer, &call.params),
            other => {
                self.wrong = Some(format!("{other} isn't a hire or project registration"));
                Said::Refused("unknown_op")
            }
        }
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
        if let HiringAt::Form {
            form,
            computer,
            saved,
            ..
        } = &page.at
        {
            let there = [
                form.place.is_some(),
                form.computer.is_some(),
                computer.is_some(),
            ];
            if there != [form.place.is_some(); 3] {
                return Err(format!("a place without a computer: {form:?}"));
            }
            if form.place.is_none() && (form.can.is_ok() || !form.models.is_empty()) {
                return Err(format!("a form without a place has {form:?}"));
            }
            if saved.bytes().is_empty() || saved.bytes().len() > 4_096 {
                return Err(format!("a form of {} bytes is kept", saved.bytes().len()));
            }
            *self.saved.borrow_mut() = Some(saved.clone());
            if form.can == Err(NotYet::Checking) {
                self.reaches("a form that came back is checked");
            }
        }
        let shown = match &page.at {
            HiringAt::Form { form, .. } => form.hire.as_ref(),
            HiringAt::Proposal(_) => None,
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
            HiringAt::Proposal(_) => None,
        };
        if let Some(hire) = hire.filter(|its| its.offers.try_again)
            && !(page.hires.iter())
                .any(|its| its.page.offers.try_again && its.page.said == hire.said)
        {
            return Err(format!("nothing can be tried again: {hire:?}"));
        }
        for its in page.hires.iter() {
            self.is_hire_right(&its.key, &its.page)?;
        }
        match &page.at {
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
                picker,
                looks,
                creature,
                ..
            } => {
                if let Some(picker) = picker {
                    self.is_picker_right(picker, form, facts)?;
                }
                if let Some(looks) = looks {
                    self.reaches("right looks");
                    are_looks_right(looks, creature, form, facts)?;
                }
                let Some(computer) = computer else {
                    self.reaches("right form without a place");
                    return Ok(());
                };
                self.is_form_right(form, *models, facts)?;
                if facts.computer_with_key(computer).is_none() {
                    return Err("nobody can hire there".to_owned());
                }
                self.reaches("right form");
                Ok(())
            }
        }
    }
}

/// The page has every kind that is offered, one of them is the creature of the form, and each has its own picture.
fn are_looks_right(
    looks: &LooksPage,
    creature: &Face,
    form: &FormPage,
    facts: &Facts,
) -> Result<(), String> {
    let kinds = looks.kinds.iter().map(|its| &its.kind);
    if !kinds.eq(facts.creatures.iter().map(|its| &its.kind)) {
        return Err(format!("these kinds aren't the ones on offer: {looks:?}"));
    }
    let chosen: Vec<_> = looks.kinds.iter().filter(|its| its.is_chosen).collect();
    let [chosen] = chosen[..] else {
        return Err(format!("not one is chosen: {looks:?}"));
    };
    if chosen.of != form.creature || chosen.creature != *creature {
        return Err("another creature is chosen than the form has".to_owned());
    }
    if form.hire.is_some() {
        return Err("the look can be changed while the hire goes".to_owned());
    }
    // The toy world leaves a third of all pictures undrawn. But each row has what there is of its own creature, and never the picture of another one.
    let face = |of: &str, size| {
        let mut all = facts.portraits.iter();
        let is_it = |its: &Portrait| matches!(&its.of, Whose::Creature(creature) if *creature.fingerprint() == *of);
        let its = all.find(|(its, _)| its.size == size && is_it(its));
        its.map(|(_, face)| face.clone())
    };
    let is_right = |its: &phone_all::LookRow| {
        face(&its.of, PortraitSize::Head).as_ref() == Some(&its.creature)
    };
    let large = face(&chosen.of, PortraitSize::Large);
    match large.as_ref() == Some(&looks.creature) && looks.kinds.iter().all(is_right) {
        true => Ok(()),
        false => Err(format!("a picture belongs to another creature: {looks:?}")),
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

/// What a hire into this place says.
fn placement(place: &Place, form: &FormPage) -> Value {
    match &place.kind {
        // A proposal names its head, too, and goes back as it came.
        PlaceKind::Project { id, head: Some(_) } => json!({"project_id": id, "hire": true}),
        PlaceKind::Project { id, head: None } => json!({"project_id": id}),
        PlaceKind::Workspace { id, .. } => {
            let mut placement = json!({"role": "workspace_head", "workspace_id": id});
            if let Some(head) = form.reports_to.as_ref().and_then(|its| its.now.as_ref()) {
                placement["reports_to"] = json!(head.as_str());
            }
            placement
        }
        PlaceKind::New { .. } => panic!("a new project has to be registered before hiring"),
    }
}

/// Picks something in the open list, types above it, or closes it.
fn picks(picker: &PickerPage, dice: &mut Dice) -> Option<OnHiring> {
    let rows: Vec<&PickerRow> = picker.sections.iter().flat_map(|its| &its.rows).collect();
    if dice.once_in(5) {
        let text = *dice.one_of(&["", "garden", "2", "harbour", "nothing"])?;
        return Some(OnHiring::Search { text: text.into() });
    }
    // The list is closed with the pick, as the screen does it, or a moment later.
    match dice.one_of(&rows).filter(|_| !dice.once_in(3)) {
        Some(row) => Some(tapped(row)),
        None => Some(OnHiring::Look(None)),
    }
}

fn tapped(row: &PickerRow) -> OnHiring {
    match row.picks.clone() {
        Picks::Project { id } => OnHiring::Project { id },
        Picks::Workspace { id } => OnHiring::Workspace { id },
        Picks::WorkspaceHead { id } => OnHiring::WorkspaceHead { id },
        Picks::Name => OnHiring::Search {
            text: "Kestrel cove".into(),
        },
        Picks::Make(choice) => OnHiring::Make(choice),
    }
}

fn portrait(fonso: &FonsoId) -> Portrait {
    Portrait {
        of: Whose::Fonso(fonso.clone()),
        size: PortraitSize::Row,
    }
}

impl Computers {
    fn fills_in(&self, form: &FormPage, place: &PlaceRows, dice: &mut Dice) -> Option<OnHiring> {
        if let Some(hire) = &form.hire {
            return if hire.offers.try_again && !dice.once_in(5) {
                Some(OnHiring::TryAgain)
            } else if hire.offers.back && !dice.once_in(3) {
                Some(OnHiring::Back)
            } else {
                Some(OnHiring::Seen)
            };
        }
        if form.register == Some(RegisterStatus::Unknown) {
            return Some(OnHiring::TryAgain);
        }
        let types = |field, number, text: String| OnHiring::Typed {
            field,
            number,
            text: text.into(),
        };
        if place.can_change && (form.place.is_none() || dice.once_in(6)) {
            let computer = dice.one_of(&place.computers).filter(|_| dice.once_in(2));
            return Some(match computer {
                Some(computer) => OnHiring::Computer {
                    key: computer.key.clone(),
                },
                None if dice.once_in(4) => OnHiring::Look(Some(Picker::Workspace)),
                None => OnHiring::Look(Some(Picker::Project)),
            });
        }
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
                _ => OnHiring::ReportsTo(None),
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
            Err(NotYet::WorkspaceMissing) => Some(OnHiring::Look(Some(Picker::Workspace))),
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
            led: ["project-0".into(), "project-1".into()].into(),
        }
    }

    fn is_picker_right(
        &self,
        picker: &PickerPage,
        form: &FormPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let read = |its: &phone_all::ComputerOfPlaces| (its.read, its.cannot_hire);
        let all: Vec<_> = picker.computers.iter().map(read).collect();
        if all != vec![(ReadNow::Yes, false); facts.computers.len()] {
            return Err(format!("the computers are {all:?}"));
        }
        let expected = places(&self.around(facts));
        let mut shown = BTreeSet::new();
        for row in picker.sections.iter().flat_map(|its| &its.rows) {
            let (id, is_there) = match &row.picks {
                Picks::Project { id } => (format!("{id}"), expected.project(id).is_some()),
                Picks::Workspace { id: None } => ("none".to_owned(), true),
                Picks::Workspace { id: Some(id) } => {
                    (format!("{id}"), expected.workspace(id).is_some())
                }
                Picks::WorkspaceHead { id } => {
                    let its = expected.workspace(id);
                    let can = its.is_some_and(|its| !its.offers.is_empty());
                    (format!("head of {id}"), can)
                }
                Picks::Name => ("name".to_owned(), true),
                Picks::Make(choice) => (format!("make {choice:?}"), true),
            };
            if !is_there {
                return Err(format!("nobody can be hired at {id}"));
            }
            if !shown.insert(id.clone()) {
                return Err(format!("{id} is there twice"));
            }
        }
        if picker.typed.is_empty() {
            let of = |id: &String| id.starts_with("project-");
            let all: BTreeSet<String> = match picker.picker {
                Picker::Project
                    if matches!(
                        form.place.as_ref().map(|its| &its.kind),
                        Some(PlaceKind::New {
                            workspace: NewWorkspace::Named(_),
                            ..
                        })
                    ) =>
                {
                    BTreeSet::new()
                }
                Picker::Project => expected.projects.iter().map(|its| its.id.clone()).collect(),
                Picker::Workspace => expected
                    .workspaces
                    .iter()
                    .map(|its| its.id.clone())
                    .collect(),
            };
            let is_projects = picker.picker == Picker::Project;
            shown.retain(|id| of(id) || (!is_projects && id.starts_with("workspace-")));
            if shown != all {
                return Err(format!("it shows {shown:?} and not {all:?}"));
            }
            self.reaches(format!("right list with {}", all.len().min(3)));
        } else {
            self.reaches("right search");
        }
        let chosen = picker.sections.iter().flat_map(|its| &its.rows);
        let chosen = chosen.filter(|row| row.is_chosen).count();
        if chosen > 1 || (chosen == 1 && form.place.is_none() && form.workspace.is_none()) {
            return Err(format!("{chosen} rows are chosen"));
        }
        Ok(())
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
        let heads = match &form.place.as_ref().ok_or("no place")?.kind {
            PlaceKind::Project { head, .. } => head.as_slice(),
            PlaceKind::Workspace { heads, .. } => heads,
            PlaceKind::New { .. } => &[],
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
        ("right list with 3", 20),
        ("right search", 10),
        ("right form without a place", 20),
        ("right form", 50),
        ("right hire", 5),
        ("a hire of another form", 5),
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
    serves_with(phone, orders, &mut toy);
}

fn serves_with(
    phone: &mut Phone<Hiring>,
    orders: Vec<Order<OpenHiring, HiringPage>>,
    toy: &mut Computers,
) {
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
            Order::Dictates(page, fields) => {
                assert_eq!(page, PAGE);
                assert!(fields.len() <= 1);
                assert!(fields.iter().all(|field| field.name == "purpose"));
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
                (!matches!(*operation, "harness.status" | "register"))
                    .then_some((*service, *operation))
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
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::New(None)));
    serves(&mut phone, orders);
    let choose = OnHiring::Project {
        id: "project-0".into(),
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

#[test]
fn the_purpose_stays_the_same_field_while_its_microphone_is_unavailable() {
    let mut phone = filled(Some(Arc::new([])));
    let field_of = |orders: Vec<Order<OpenHiring, HiringPage>>| {
        orders
            .into_iter()
            .find_map(|order| match order {
                Order::Dictates(PAGE, mut fields) => fields.pop(),
                _ => None,
            })
            .expect("the purpose still belongs to this form")
    };
    let available = field_of(phone.hears(Event::Said(
        PAGE,
        "purpose".into(),
        phone_feature::Said {
            recording: "short".into(),
            words: "Look again.".into(),
            cursor: None,
        },
    )));
    assert_eq!(
        available.speaker,
        Some((phone.facts.computers[0].key.clone(), "fonso-0".into()))
    );

    let waiting = Facts {
        speaking_fields: Arc::new([(available.form.clone(), available.name.clone())]),
        ..(*phone.facts).clone()
    };
    phone.learns(waiting);
    assert_eq!(form(&phone).can, Err(NotYet::Checking));
    let ready = Facts {
        speaking_fields: Arc::new([]),
        ..(*phone.facts).clone()
    };
    phone.learns(ready);
    let unavailable = field_of(phone.hears(Event::Said(
        PAGE,
        available.name.clone(),
        phone_feature::Said {
            recording: "one".into(),
            words: "Look again. ".repeat(50),
            cursor: None,
        },
    )));
    assert_eq!(form(&phone).can, Err(NotYet::PurposeTooLong));
    assert_eq!(
        (unavailable.form, unavailable.name),
        (available.form, available.name)
    );
    assert!(unavailable.edition > available.edition);
    assert_eq!(unavailable.speaker, None);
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
    let mut later = Phone::new(Hiring::new(Random::system()), forgotten);
    let orders = later.hears(Event::Opened(PAGE, OpenHiring::Again { saved }));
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
        assert_eq!(
            &*form(&phone).computer.as_ref().expect("a computer").name,
            "studio"
        );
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
    phone.hears(Event::Closed(PAGE));
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::Again { saved }));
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
    let orders = phone.hears(Event::Closed(PAGE));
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
    let there = phone_hiring::Chosen {
        computer: studio.key.clone(),
        computer_name: studio.name.clone(),
        place: Place {
            kind: PlaceKind::Project {
                id: "project-0".into(),
                head: Some(juniper),
            },
            name: "garden".into(),
            workspace: InWorkspace::Nowhere,
            folders: vec!["/work/garden".into()],
            has_own_folder: false,
        },
        reports_to: None,
        taken_names: Vec::new(),
        runners: vec![phone_hiring::Runner {
            harness: "mystery".into(),
            name: "".into(),
        }],
    };
    let opening = phone_hiring::Opening {
        id: [5; 32],
        at: phone_hiring::Where::Here(Box::new(there)),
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
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::Again { saved }));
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

// The lists in which the place is picked

/// Two computers with the four projects of the toy world. Juniper leads the first one, at the studio.
fn two_computers() -> Phone<Hiring> {
    let studio = without_program_status();
    let mut attic = computer(2, "attic", Some(6));
    attic.offers = studio.offers.clone();
    let juniper = phone_feature::Fonso {
        row: Some(row(0)),
        ..fonso("fonso-0", "Juniper", Some(ComputerId(1)))
    };
    let facts = Facts {
        fonsos: Arc::new([juniper]),
        hires: Some(Arc::new([])),
        ..facts(&[studio, attic])
    };
    Phone::new(Hiring::new(Random::system()), facts)
}

fn says(phone: &mut Phone<Hiring>, what: OnHiring) {
    let orders = phone.hears(Event::Input(PAGE, what));
    serves(phone, orders);
}

fn picker(phone: &Phone<Hiring>) -> &PickerPage {
    match &phone.page().at {
        HiringAt::Form {
            picker: Some(picker),
            ..
        } => picker,
        other => panic!("no list: {other:?}"),
    }
}

/// The rows in short, each section with its title in front.
fn list(phone: &Phone<Hiring>) -> Vec<String> {
    let mut all = Vec::new();
    for section in &picker(phone).sections {
        if let Some(title) = &section.title {
            all.push(format!("# {}", sentences::text(title)));
        }
        for row in &section.rows {
            let mark = if row.is_chosen { "* " } else { "" };
            all.push(format!("{mark}{}", sentences::text(&row.title)));
        }
    }
    all
}

fn place_rows(phone: &Phone<Hiring>) -> &PlaceRows {
    match &phone.page().at {
        HiringAt::Form { place, .. } => place,
        other => panic!("no form: {other:?}"),
    }
}

fn supports_register() -> Computer {
    let mut studio = without_program_status();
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

#[test]
fn register_starts_with_no_project_and_waits_for_all_workspaces() {
    let studio = supports_register();
    let mut attic = computer(2, "attic", Some(6));
    attic.offers = studio.offers.clone();
    let mut phone = Phone::new(
        Hiring::new(Random::system()),
        Facts {
            hires: Some(Arc::new([])),
            ..facts(&[studio, attic])
        },
    );
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::New(None)));
    let reads = orders
        .iter()
        .filter_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == "enumerate" => Some(*number),
            _ => None,
        })
        .collect::<Vec<_>>();
    let [first, second] = reads.as_slice() else {
        panic!("two inventories")
    };
    assert_eq!(form(&phone).can, Err(NotYet::WorkspaceMissing));
    let workspace = |id, name| {
        json!({"result": {"workspaces": [{"workspaceId": id, "name": name}], "projects": []}})
            .to_string()
            .into_bytes()
    };
    phone.hears(Event::Answered(*first, Ok(workspace("w-1", "Harbour"))));
    assert_eq!(form(&phone).can, Err(NotYet::WorkspaceMissing));
    phone.hears(Event::Answered(*second, Ok(workspace("w-2", "Garden"))));
    assert_eq!(form(&phone).can, Err(NotYet::WorkspaceMissing));
    phone.hears(Event::Input(
        PAGE,
        OnHiring::Workspace {
            id: Some("w-1".into()),
        },
    ));
    assert_eq!(place_rows(&phone).computers.len(), 1);
    assert_eq!(place_rows(&phone).computers[0].name.name.as_ref(), "studio");
    assert!(
        matches!(form(&phone).place.as_ref().map(|its| &its.kind), Some(PlaceKind::New { project: NewProject::LikeTheFonso, workspace: NewWorkspace::There { id, .. } }) if id == "w-1")
    );
}

fn presses_register(phone: &mut Phone<Hiring>, input: OnHiring) -> (phone_feature::Number, Call) {
    let orders = phone.hears(Event::Input(PAGE, input));
    let mut taps = orders.into_iter().filter_map(|order| match order {
        Order::TapOnce(tap) => Some(tap),
        Order::Hire(hire) => panic!("hire before register: {hire:?}"),
        _ => None,
    });
    let tap = taps.next().expect("one attempt");
    assert!(taps.next().is_none());
    let phone_feature::Change::Call { call, check, .. } = tap.change else {
        panic!("it's a registry call")
    };
    assert_eq!(check, Some(phone_feature::LONGEST_CHECK));
    (tap.number, call)
}

#[test]
fn register_retries_the_exact_tap_and_never_hires_on_a_covered_page() {
    let studio = supports_register();
    let mut phone = Phone::new(
        Hiring::new(Random::system()),
        Facts {
            hires: Some(Arc::new([])),
            ..facts(&[studio])
        },
    );
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::New(None)));
    serves(&mut phone, orders);
    says(&mut phone, OnHiring::Look(Some(Picker::Workspace)));
    says(
        &mut phone,
        OnHiring::Search {
            text: " Field  notes ".into(),
        },
    );
    says(
        &mut phone,
        OnHiring::Make(PlaceToMake::Workspace("Field notes".into())),
    );
    says(&mut phone, OnHiring::Look(None));
    says(&mut phone, OnHiring::Look(Some(Picker::Project)));
    assert!(
        picker(&phone)
            .sections
            .iter()
            .flat_map(|section| &section.rows)
            .all(|row| !matches!(row.picks, Picks::Project { .. }))
    );
    let draft = form(&phone).place.clone();
    says(
        &mut phone,
        OnHiring::Project {
            id: "project-0".into(),
        },
    );
    assert_eq!(form(&phone).place, draft);
    says(&mut phone, OnHiring::Look(None));
    let number = form(&phone).name.number;
    says(
        &mut phone,
        OnHiring::Typed {
            field: Field::Name,
            number,
            text: "Juniper".into(),
        },
    );
    let page = form(&phone).number;
    let (number, first) = presses_register(&mut phone, OnHiring::Hire { page });
    assert_eq!((first.service, first.operation), ("entorhinal", "register"));
    phone.hears(Event::Tapped(number, phone_feature::TapEnd::MayHaveRun));
    let (retry, again) = presses_register(&mut phone, OnHiring::TryAgain);
    assert_eq!(again.params, first.params);
    let made = || {
        phone_feature::TapEnd::Done(
            br#"{"result":{"projectId":"p-1","workspaceId":"w-1"}}"#.to_vec(),
        )
    };
    phone.hears(Event::Tapped(number, made()));
    assert!(matches!(
        form(&phone).register,
        Some(RegisterStatus::Making { .. })
    ));
    phone.learns(Facts {
        in_front: false,
        ..(*phone.facts).clone()
    });
    let orders = phone.hears(Event::Tapped(retry, made()));
    assert!(!orders.iter().any(|order| matches!(order, Order::Hire(_))));
    assert!(
        matches!(&form(&phone).place.as_ref().unwrap().kind, PlaceKind::Project { id, head: None } if id == "p-1")
    );
    phone.learns(Facts {
        in_front: true,
        ..(*phone.facts).clone()
    });
    assert_eq!(presses(&mut phone).len(), 1);
}

#[test]
fn the_form_is_open_at_once_and_hires_nobody_without_a_place() {
    let mut phone = two_computers();
    // The phone knows no Fonso yet, or its project would stand there already.
    let nobody = Facts {
        fonsos: Arc::new([]),
        ..(*phone.facts).clone()
    };
    phone.learns(nobody);
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::New(None)));
    // Nobody has answered yet, and the form stands there.
    assert_eq!(form(&phone).can, Err(NotYet::PlaceMissing));
    assert!(!place_rows(&phone).shows_computer);
    phone.hears(Event::Input(PAGE, OnHiring::Look(Some(Picker::Project))));
    let line = picker(&phone).line.as_ref().map(sentences::text);
    assert_eq!(line.as_deref(), Some("Reading the projects…"));
    serves(&mut phone, orders);
    assert_eq!(picker(&phone).line, None);
    assert_eq!(presses(&mut phone), []);
    // What wasn't in any list can't be picked.
    let unknown = OnHiring::Project {
        id: "project-9".into(),
    };
    says(&mut phone, unknown);
    assert_eq!(form(&phone).place, None);
}

#[test]
fn a_project_decides_its_workspace_and_its_computer() {
    let mut phone = two_computers();
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::New(None)));
    serves(&mut phone, orders);
    says(&mut phone, OnHiring::Look(Some(Picker::Project)));
    assert_eq!(
        list(&phone),
        ["# Projects", "Garden 0", "Garden 1", "Garden 2", "Garden 3"]
    );
    let heads: Vec<_> = picker(&phone).sections[0]
        .rows
        .iter()
        .map(|row| row.head.clone())
        .collect();
    assert_eq!(heads, [Some("fonso-0".into()), None, None, None]);
    let first = tapped(&picker(&phone).sections[0].rows[0]);
    says(&mut phone, first);
    says(&mut phone, OnHiring::Look(None));
    let on = |phone: &Phone<Hiring>| {
        form(phone)
            .computer
            .as_ref()
            .map(|its| its.name.to_string())
    };
    assert_eq!(on(&phone).as_deref(), Some("studio"));
    // Only the computer of its head can hire there.
    assert_eq!(place_rows(&phone).computers.len(), 1);
    assert!(place_rows(&phone).shows_computer);
    assert_eq!(form(&phone).name.text.as_str(), "Juniper-2");

    // Nobody leads this one, and both have it. The first by its name is chosen, and the person can take the other.
    says(
        &mut phone,
        OnHiring::Project {
            id: "project-2".into(),
        },
    );
    assert_eq!(on(&phone).as_deref(), Some("attic"));
    let studio = phone.facts.computers[0].key.clone();
    says(
        &mut phone,
        OnHiring::Computer {
            key: studio.clone(),
        },
    );
    assert_eq!(on(&phone).as_deref(), Some("studio"));
    let typed = OnHiring::Typed {
        field: Field::Name,
        number: form(&phone).name.number,
        text: "Kestrel".into(),
    };
    says(&mut phone, typed);
    let request = presses(&mut phone).remove(0);
    let (_, words) = words(&request.params);
    assert_eq!(request.computer, studio);
    assert_eq!(words["placement"], json!({"project_id": "project-2"}));
}

#[test]
fn a_search_finds_and_can_find_nothing() {
    let mut phone = two_computers();
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::New(None)));
    serves(&mut phone, orders);
    // Before a list is open there's nothing to search in.
    says(&mut phone, OnHiring::Search { text: "2".into() });
    says(&mut phone, OnHiring::Look(Some(Picker::Project)));
    assert_eq!(&*picker(&phone).typed, "");
    says(&mut phone, OnHiring::Search { text: "n 2".into() });
    assert_eq!(list(&phone), ["# Projects", "Garden 2"]);
    says(
        &mut phone,
        OnHiring::Search {
            text: "boat".into(),
        },
    );
    let page = picker(&phone);
    assert_eq!((page.sections.len(), &page.line), (0, &None));
    // The next time it begins without the old words.
    says(&mut phone, OnHiring::Look(None));
    says(&mut phone, OnHiring::Look(Some(Picker::Project)));
    assert_eq!(&*picker(&phone).typed, "");
}

#[test]
fn another_workspace_moves_no_project_and_the_same_one_changes_nothing() {
    let mut phone = with_workspaces();
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::New(None)));
    phone_with_workspaces_serves(&mut phone, orders);
    let does = |phone: &mut Phone<Hiring>, what| {
        let orders = phone.hears(Event::Input(PAGE, what));
        phone_with_workspaces_serves(phone, orders);
    };
    let project = |id: &str| OnHiring::Project { id: id.into() };
    does(&mut phone, project("project-0"));
    let before = form(&phone).clone();
    let workspace = |id: &str| OnHiring::Workspace {
        id: Some(id.into()),
    };
    does(&mut phone, workspace("workspace-0"));
    assert_eq!(form(&phone), &before);
    does(&mut phone, workspace("workspace-1"));
    assert_eq!(form(&phone).place, None);
    assert_eq!(form(&phone).can, Err(NotYet::PlaceMissing));
    does(&mut phone, OnHiring::Look(Some(Picker::Project)));
    // Its projects come first.
    assert_eq!(
        list(&phone)[..3],
        ["# Harbour 1", "Garden 1", "# Other projects"]
    );
    does(&mut phone, OnHiring::Look(Some(Picker::Workspace)));
    assert_eq!(
        list(&phone),
        [
            "Harbour 0",
            "* Harbour 1",
            "No workspace",
            "Head of Harbour 1"
        ]
    );
    let head = picker(&phone).sections[1].rows[0].clone();
    does(&mut phone, tapped(&head));
    let place = form(&phone).place.clone().expect("a place");
    assert!(place.is_workspace());
    assert_eq!(
        list(&phone)[1..],
        ["Harbour 1", "No workspace", "* Head of Harbour 1"]
    );
    // From the head they can still go to the projects of the same workspace.
    does(&mut phone, workspace("workspace-1"));
    assert_eq!(form(&phone).place, None);
}

/// One computer with two workspaces whose folders are allowed.
fn with_workspaces() -> Phone<Hiring> {
    let mut phone = two_computers();
    let facts = Facts {
        computers: phone.facts.computers[..1].into(),
        ..(*phone.facts).clone()
    };
    phone.learns(facts);
    phone
}

fn phone_with_workspaces_serves(
    phone: &mut Phone<Hiring>,
    orders: Vec<Order<OpenHiring, HiringPage>>,
) {
    let samples = Rc::new(Samples::new());
    let mut toy = Computers::new(&samples, &mut Dice::new(1), &Reached::default());
    let studio = phone.facts.computers[0].key.clone();
    let both = (0..2).map(|number| Workspace {
        number,
        is_approved: true,
    });
    toy.workspaces.insert(studio.clone(), both.collect());
    serves_with(phone, orders, &mut toy);
}

/// The person comes from a Fonso, and its place is chosen as soon as it's known. Whatever they have picked by then counts.
#[test]
fn a_form_begins_at_the_place_of_the_fonso_it_was_opened_from() {
    let mut phone = two_computers();
    let begun = || Event::Opened(PAGE, OpenHiring::New(Some("fonso-0".into())));
    let orders = phone.hears(begun());
    // The list of the Fonsos is there already, and it knows the project.
    let id = |phone: &Phone<Hiring>| match form(phone).place.as_ref().map(|its| its.kind.clone()) {
        Some(PlaceKind::Project { id, .. }) => Some(id),
        _ => None,
    };
    assert_eq!(id(&phone).as_deref(), Some("project-0"));
    serves(&mut phone, orders);
    // By now a computer has said the project's name and its workspace.
    assert_eq!(
        &*form(&phone).place.as_ref().expect("a place").name,
        "Garden 0"
    );

    says(
        &mut phone,
        OnHiring::Project {
            id: "project-3".into(),
        },
    );
    assert_eq!(id(&phone).as_deref(), Some("project-3"));
    phone.learns((*phone.facts).clone());
    assert_eq!(id(&phone).as_deref(), Some("project-3"));
}

/// What the first computer has goes on standing there while the second is read, and one that is off has a line.
#[test]
fn one_computer_waits_for_no_other() {
    let mut phone = two_computers();
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::New(None)));
    let studio = phone.facts.computers[0].key.clone();
    let session = phone.facts.computers[0].session;
    let (here, _): (Vec<_>, Vec<_>) = (orders.into_iter()).partition(
        |order| matches!(order, Order::Ask { session: its, .. } if Some(*its) == session),
    );
    assert!(!here.is_empty());
    phone.hears(Event::Input(PAGE, OnHiring::Look(Some(Picker::Project))));
    serves(&mut phone, here);
    let read = |phone: &Phone<Hiring>| -> Vec<ReadNow> {
        picker(phone).computers.iter().map(|its| its.read).collect()
    };
    assert_eq!(read(&phone), [ReadNow::Yes, ReadNow::NotYet]);
    assert_eq!(list(&phone).len(), 5);
    let mut computers = phone.facts.computers.to_vec();
    computers[1].session = None;
    computers[1].reach = phone_feature::Reach::Connecting { last_answer: None };
    let facts = Facts {
        computers: computers.into(),
        ..(*phone.facts).clone()
    };
    phone.learns(facts);
    assert_eq!(read(&phone), [ReadNow::Yes, ReadNow::Away]);
    // It's asked nothing, and nobody is hired there.
    says(
        &mut phone,
        OnHiring::Project {
            id: "project-2".into(),
        },
    );
    assert_eq!(place_rows(&phone).computers.len(), 1);
    assert_eq!(place_rows(&phone).computers[0].key, studio);
}

// The page on which the look is picked

fn library() -> Arc<[Offered]> {
    let kinds = [
        ("creature.wild", 6),
        ("creature.sprouts", 4),
        ("creature.small-robots", 2),
    ];
    let offered = |(kind, version): (&str, u32)| Offered {
        kind: kind.into(),
        version,
        versions: (1..=version).collect(),
    };
    kinds.into_iter().map(offered).collect()
}

/// The form filled in, in an app whose library offers three kinds.
fn with_a_library() -> Phone<Hiring> {
    let mut phone = filled(Some(Arc::new([])));
    let facts = Facts {
        creatures: library(),
        new_creature: ("creature.wild".into(), 6),
        ..(*phone.facts).clone()
    };
    phone.learns(facts);
    phone.hears(Event::Closed(PAGE));
    let begun_at = Some("fonso-0".into());
    let orders = phone.hears(Event::Opened(PAGE, OpenHiring::New(begun_at)));
    serves(&mut phone, orders);
    let number = form(&phone).purpose.number;
    says(
        &mut phone,
        OnHiring::Typed {
            field: Field::Purpose,
            number,
            text: "The signs along the harbour.".into(),
        },
    );
    phone
}

fn looks(phone: &Phone<Hiring>) -> Option<&LooksPage> {
    match &phone.page().at {
        HiringAt::Form { looks, .. } => looks.as_deref(),
        other => panic!("no form: {other:?}"),
    }
}

fn kinds(phone: &Phone<Hiring>) -> Vec<(String, bool)> {
    let page = looks(phone).expect("it's open");
    let row = |its: &phone_all::LookRow| (its.kind.to_string(), its.is_chosen);
    page.kinds.iter().map(row).collect()
}

/// The creatures of a list of pictures, with their sizes.
fn creatures(
    orders: &[Order<OpenHiring, HiringPage>],
) -> Vec<(phone_feature::Creature, PortraitSize)> {
    let portraits = orders.iter().find_map(|order| match order {
        Order::Portraits(_, portraits) => Some(portraits.clone()),
        _ => None,
    });
    let creature = |its: Portrait| match its.of {
        Whose::Creature(creature) => Some((creature, its.size)),
        Whose::Fonso(_) => None,
    };
    let all = portraits.into_iter().flatten();
    all.filter_map(creature).collect()
}

fn avatar(request: &HireRequest) -> Value {
    let params: Value = serde_json::from_str(&request.params).expect("it's JSON");
    params["avatar"].clone()
}

#[test]
fn the_look_is_picked_on_a_page_over_the_form_and_hired_as_it_was_seen() {
    let mut phone = with_a_library();
    assert_eq!(looks(&phone), None);
    // Eight more drawings are only worth it for somebody who looks at them.
    let orders = phone.hears(Event::Input(PAGE, OnHiring::Looks { open: true }));
    let wanted = creatures(&orders);
    let sizes: Vec<_> = (wanted.iter())
        .map(|(its, size)| (&*its.kind, its.version, *size))
        .collect();
    assert_eq!(
        sizes,
        [
            ("creature.wild", 6, PortraitSize::Head),
            ("creature.sprouts", 4, PortraitSize::Head),
            ("creature.small-robots", 2, PortraitSize::Head),
            ("creature.wild", 6, PortraitSize::Large),
        ]
    );
    let seed = wanted[0].0.seed;
    assert!(wanted.iter().all(|(its, _)| its.seed == seed));
    serves(&mut phone, orders);
    let named = ["creature.wild", "creature.sprouts", "creature.small-robots"];
    let chosen = |chosen: usize| {
        let all = (0..).zip(named);
        all.map(|(at, kind)| (kind.to_owned(), at == chosen))
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(&phone), chosen(0));

    // Its small picture is there already, so nothing has to be waited for.
    let kind = || OnHiring::Kind {
        kind: "creature.small-robots".into(),
    };
    let orders = phone.hears(Event::Input(PAGE, kind()));
    assert_eq!(form(&phone).can, Ok(()));
    let (robots, size) = creatures(&orders).remove(0);
    assert_eq!((robots.seed, size), (seed, PortraitSize::Head));
    serves(&mut phone, orders);
    assert_eq!(kinds(&phone), chosen(2));
    assert_eq!(form(&phone).creature, robots.fingerprint());

    // The page needn't be left for another one, and each of its pictures belongs to the new creature.
    let orders = phone.hears(Event::Input(PAGE, OnHiring::Another));
    let page = looks(&phone).expect("it stays open");
    assert_eq!(page.creature, Face::default());
    assert!(page.kinds.iter().all(|its| its.creature == Face::default()));
    let (new, _) = creatures(&orders).remove(0);
    assert_eq!(&*new.kind, "creature.small-robots");
    assert_ne!(new.seed, seed);
    serves(&mut phone, orders);

    says(&mut phone, OnHiring::Looks { open: false });
    assert_eq!(looks(&phone), None);
    let hired = avatar(&presses(&mut phone)[0]);
    assert_eq!(hired["type"], "creature.small-robots");
    assert_eq!(hired["version"], 2);
    let genome: String = (new.genome().iter())
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(hired["genome"], genome);
}

#[test]
fn while_the_hire_goes_the_page_with_the_looks_stays_closed() {
    let mut phone = with_a_library();
    says(&mut phone, OnHiring::Looks { open: true });
    let request = presses(&mut phone).remove(0);
    assert_eq!(looks(&phone), None);
    let creature = form(&phone).creature.clone();
    for input in [
        OnHiring::Looks { open: true },
        OnHiring::Another,
        OnHiring::Kind {
            kind: "creature.sprouts".into(),
        },
    ] {
        let orders = phone.hears(Event::Input(PAGE, input));
        assert!(creatures(&orders).is_empty(), "{orders:?}");
        assert_eq!(looks(&phone), None);
        assert_eq!(form(&phone).creature, creature);
    }
    assert_eq!(avatar(&request)["type"], "creature.wild");
}

#[test]
fn a_form_that_android_has_kept_has_its_look_and_an_update_can_take_it() {
    let mut phone = with_a_library();
    says(
        &mut phone,
        OnHiring::Kind {
            kind: "creature.sprouts".into(),
        },
    );
    let HiringAt::Form { saved, .. } = phone.page().at.clone() else {
        panic!("no form");
    };
    let creature = form(&phone).creature.clone();
    let opens = |creatures: Arc<[Offered]>| {
        let facts = Facts {
            creatures,
            ..(*phone.facts).clone()
        };
        let mut later = Phone::new(Hiring::new(Random::system()), facts);
        let saved = saved.clone();
        let orders = later.hears(Event::Opened(PAGE, OpenHiring::Again { saved }));
        serves(&mut later, orders);
        later
    };
    let mut later = opens(library());
    assert_eq!(form(&later).creature, creature);
    assert_eq!(avatar(&presses(&mut later)[0])["type"], "creature.sprouts");

    let mut later = opens(library()[..1].into());
    assert_ne!(form(&later).creature, creature);
    let hired = avatar(&presses(&mut later)[0]);
    assert_eq!(
        (&hired["type"], &hired["version"]),
        (&"creature.wild".into(), &6.into())
    );
}
