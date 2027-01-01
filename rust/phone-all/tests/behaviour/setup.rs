//! With whom a Fonso works and what it runs on, in the toy world: plans that are replaced, moves that end in every way, and a person who
//! turns it all on and off.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{OnSetup, OpenSetup, Setup, SetupPage};
use phone_changes::{Tap as Known, When, Whom};
use phone_feature::world::{Dice, Said, Toy, computer, fonso, run};
use phone_feature::{
    Call, Change, Computer, ComputerId, ComputerKey, Event, Facts, Feature, FonsoId, Number,
    Offers, Order, Random, TapEnd,
};
use phone_setup::{
    ApplyButton, Known as Read, ModelList, ModelsWhy, MoveCard, MoveSheet, MoveState, Offered,
    Place, PlanNews, PlanRow, PlanSheet, Quiet, QuietKind, Refused, ReportsTo, Role, SetupTab,
    StartState, StepName, StepState, Until, Zone,
};
use phone_wire::FleetRow;
use sentences::{Language, Piece, TimeForm, text};
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::answers;
use crate::by_hand::{PAGE, Phone, TOO_OLD, facts, fleet_row, refused_with_a_reason, words};

/// The answers of the toy computers have the form of these samples.
const DETAILS: &str =
    include_str!("../../../phone-setup/fixtures/agent-details-v2/broca-work.json");
const PLAN: &str =
    include_str!("../../../phone-setup/fixtures/runner-head-flush-v1/pending-tools-only.json");
const NO_PLAN: &str =
    include_str!("../../../phone-setup/fixtures/runner-head-flush-v1/pending-none.json");
const FLUSHED: &str =
    include_str!("../../../phone-setup/fixtures/runner-head-flush-v1/changed.json");
const TARGETS: &str = include_str!(
    "../../../phone-setup/fixtures/harness-switch-targets-v2/targets-sealed-first.json"
);
const MOVE: &str =
    include_str!("../../../phone-setup/fixtures/harness-switch-app-v2/status-hold-running.json");

/// The harnesses that a Fonso can move to, with the notice that one of them has.
const HARNESSES: [&str; 3] = ["opencode2", "claude-code", "broca"];
const NOTICE: &str = "Its older messages stay in this chat.";

type Reached = Rc<RefCell<BTreeMap<String, usize>>>;

#[derive(Clone, Debug, PartialEq)]
struct Waits {
    generation: u64,
    mode: &'static str,
    can_wait: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Switch {
    id: String,
    to: String,
    state: &'static str,
    cancellable: bool,
    is_cancelled: bool,
}

impl Switch {
    fn is_open(&self) -> bool {
        matches!(self.state, "running" | "stuck")
    }
}

/// What one computer has about one Fonso. A Fonso takes nothing of it along when it moves to another computer.
#[derive(Clone, Debug, PartialEq)]
struct There {
    harness: String,
    plan: Option<Waits>,
    /// The number of the last plan, and of the last one that was taken over.
    plans: u64,
    applied: u64,
    switch: Option<Switch>,
    switches: usize,
    /// It can't move to this one just now.
    closed: Option<&'static str>,
    quiet: Option<Option<i64>>,
    asleep: Option<Option<i64>>,
}

impl Default for There {
    fn default() -> Self {
        Self {
            harness: "opencode2".to_owned(),
            plan: Some(Waits {
                generation: 1,
                mode: "free_points",
                can_wait: true,
            }),
            plans: 1,
            applied: 0,
            switch: None,
            switches: 0,
            closed: None,
            quiet: None,
            asleep: None,
        }
    }
}

impl There {
    /// The move gets a step further, fails or ends.
    fn goes_on(&mut self, how: usize) {
        let running = self.switch.as_mut().filter(|its| its.state == "running");
        let Some(switch) = running else {
            return;
        };
        match how {
            _ if switch.is_cancelled => switch.state = "aborted",
            0 | 1 if switch.cancellable => switch.cancellable = false,
            2 if switch.cancellable => {
                switch.state = "aborted";
                switch.cancellable = false;
            }
            0 | 1 => switch.state = "stuck",
            2 | 3 if !switch.cancellable => {
                switch.state = "done";
                self.harness = switch.to.clone();
            }
            _ => {}
        }
    }
}

struct Samples {
    details: Value,
    plan: Value,
    no_plan: Value,
    flushed: Value,
    targets: Value,
    switch: Value,
}

impl Samples {
    fn new() -> Self {
        let read = |text| serde_json::from_str::<Value>(text).expect("it's JSON");
        let mut details = read(DETAILS)["reply"].take();
        for row in details["result"]
            .as_object_mut()
            .expect("an object")
            .values_mut()
        {
            // What a Fonso has done belongs to another page, and it's long.
            if let Some(list) = row.as_array_mut() {
                list.clear();
            }
        }
        Self {
            details,
            plan: read(PLAN)["reply"].take(),
            no_plan: read(NO_PLAN)["reply"].take(),
            flushed: read(FLUSHED)["reply"].take(),
            targets: read(TARGETS)["replies"][0].take(),
            switch: read(MOVE)["replies"][0]["switch"].take(),
        }
    }

    fn switch_of(&self, its: Option<&Switch>, fonso: &str) -> Value {
        let Some(its) = its else {
            return Value::Null;
        };
        let mut switch = self.switch.clone();
        switch["agentId"] = json!(fonso);
        switch["switchId"] = json!(its.id);
        switch["state"] = json!(its.state);
        switch["cancellable"] = json!(its.cancellable);
        switch["to"]["harness"] = json!(its.to);
        if its.is_cancelled {
            switch["stopped"] = json!({"code": "cancelled", "message": "Stopped."});
        }
        switch
    }
}

struct Computers {
    samples: Rc<Samples>,
    there: BTreeMap<(ComputerKey, String), There>,
    /// Those that somebody has asked about, so that things happen where somebody looks.
    asked: Vec<(ComputerKey, String)>,
    /// Where each Fonso was a step ago. Its row comes from there, so it's sometimes late, as in life.
    on: RefCell<BTreeMap<FonsoId, ComputerKey>>,
    /// The last row of each Fonso and what it was made from. The world wants all of them whenever something happens.
    rows: RefCell<BTreeMap<FonsoId, (There, Arc<FleetRow>)>>,
    /// The plans whose button was tapped while they were on the screen.
    plans_tapped: BTreeSet<(String, u64)>,
    /// Whether the notice was on the screen at the last yes, and whether a yes was given at all since the last move.
    yes: Option<bool>,
    wrong: Option<String>,
    reached: Reached,
}

fn whom(whom: &Whom) -> &str {
    match whom {
        Whom::Fonso(id) | Whom::Asleep(id) => id,
        Whom::All => "",
    }
}

fn body(value: &Value) -> Said {
    Said::Body(value.to_string().into())
}

impl Computers {
    fn new(samples: &Rc<Samples>, reached: &Reached) -> Self {
        Self {
            samples: samples.clone(),
            there: BTreeMap::new(),
            asked: Vec::new(),
            on: RefCell::default(),
            rows: RefCell::default(),
            plans_tapped: BTreeSet::new(),
            yes: None,
            wrong: None,
            reached: reached.clone(),
        }
    }

    fn reaches(&self, what: impl Into<String>) {
        *self.reached.borrow_mut().entry(what.into()).or_default() += 1;
    }

    fn of(&self, computer: &ComputerKey, fonso: &str) -> There {
        let its = self.there.get(&(computer.clone(), fonso.to_owned()));
        its.cloned().unwrap_or_default()
    }

    fn at(&mut self, computer: &ComputerKey, fonso: &str) -> &mut There {
        let its = (computer.clone(), fonso.to_owned());
        if !self.asked.contains(&its) {
            self.asked.push(its.clone());
        }
        self.there.entry(its).or_default()
    }
}

/// What this Fonso is for, as the toy computers say it.
fn purpose(fonso: &str) -> String {
    format!("It keeps the garden of {fonso}.")
}

impl Toy for Computers {
    type Feature = Setup;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenSetup> {
        let fonso = dice.one_of(&facts.fonsos)?.id.clone();
        let place = match dice.below(10) {
            0 => Place::Chat,
            1 => Place::Context,
            2 => Place::Panel,
            3 => Place::Team,
            _ => Place::Setup,
        };
        let (offset, changes) = (3_600_000, Vec::new());
        let zone = Zone { offset, changes };
        Some(OpenSetup { fonso, place, zone })
    }

    fn does(&mut self, page: &SetupPage, dice: &mut Dice) -> Option<OnSetup> {
        let its = page.its.as_ref()?;
        let tab = &its.setup;
        if page.place != Place::Setup || dice.once_in(15) {
            let places = [Place::Team, Place::Setup, Place::Setup, Place::Context];
            return Some(OnSetup::Turn(*dice.one_of(&places)?));
        }
        if let Some(sheet) = &tab.plan_sheet {
            return Some(match sheet {
                PlanSheet::Waits(plan) if plan.can_tap && !dice.once_in(4) => {
                    let generation = plan.generation?;
                    self.plans_tapped
                        .insert((its.fonso.to_string(), generation));
                    let button = *dice.one_of(plan.buttons)?;
                    OnSetup::Apply { generation, button }
                }
                _ if dice.once_in(2) => OnSetup::ReadAnew,
                _ => OnSetup::ClosePlan,
            });
        }
        if let Some(sheet) = &tab.move_sheet {
            if dice.once_in(8) {
                return Some(OnSetup::CloseMove);
            }
            return Some(match sheet {
                MoveSheet::Harnesses { targets } => {
                    let offered =
                        |its: &&phone_setup::Target| matches!(its.offer, Offered::Yes { .. });
                    let offered: Vec<_> = targets.iter().filter(offered).collect();
                    OnSetup::ChooseHarness {
                        harness: dice.one_of(&offered)?.harness.id.clone(),
                    }
                }
                MoveSheet::Models {
                    models: Some(phone_setup::ModelList::Models { models }),
                    ..
                } => OnSetup::ChooseModel(dice.one_of(models)?.clone()),
                MoveSheet::Models { .. } => OnSetup::BackInMove,
                MoveSheet::Question(question) if question.can_confirm => {
                    self.yes = Some(question.notice.is_some());
                    OnSetup::Confirm(question.id)
                }
                MoveSheet::Question(question) => OnSetup::NoticeShown(question.id),
            });
        }
        if let Some(card) = &tab.card
            && dice.once_in(2)
        {
            if card.can_try_again {
                self.yes = Some(false);
                return Some(OnSetup::TryAgain {
                    switch: card.switch.clone(),
                });
            }
            if card.can_stop {
                return Some(OnSetup::StopMove {
                    switch: card.switch.clone(),
                });
            }
        }
        if tab.card.is_some()
            && dice.once_in(2)
            && let Some(computer) = &its.computer
        {
            // It takes as long as the person looks at it.
            let there = (computer.clone(), its.fonso.to_string());
            if let Some(there) = self.there.get_mut(&there) {
                there.goes_on(dice.below(4));
            }
            return None;
        }
        if tab.can_move && !dice.once_in(4) {
            return Some(OnSetup::OpenMove);
        }
        if tab.plan.is_some() && !dice.once_in(4) {
            return Some(OnSetup::OpenPlan);
        }
        let row = &tab.quiet[dice.below(2)];
        if row.is_sending {
            return None;
        }
        Some(match dice.one_of(&row.choices) {
            Some(until) if !row.can_end || dice.once_in(2) => OnSetup::Quieten(row.kind, *until),
            _ if row.can_end => OnSetup::EndQuiet(row.kind),
            _ => OnSetup::ReadAnew,
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        if let Some(said) = answers::answer(call) {
            return said.unwrap_or_else(|wrong| {
                self.wrong = Some(wrong);
                Said::Refused("no_route")
            });
        }
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let fonso = params["agentId"].as_str().or(params["agent_id"].as_str());
        let fonso = fonso.expect("each question is about a Fonso").to_owned();
        let its = self.at(computer, &fonso).clone();
        match call.operation {
            "agent.details" => {
                let mut details = self.samples.details.clone();
                let result = &mut details["result"];
                result["purpose"] = json!(purpose(&fonso));
                result["runnerModule"] = json!(module(&its.harness));
                result["runnerHarness"] = json!(its.harness);
                result["runnerHeadModel"] =
                    json!({"provider": answers::PROVIDER, "model": "claude-sonnet-4-5"});
                result["project"] = Value::Null;
                body(&details)
            }
            "runner_head.pending_changes" => {
                let Some(plan) = &its.plan else {
                    let mut nothing = self.samples.no_plan.clone();
                    nothing["agent_id"] = json!(fonso);
                    nothing["applied_generation"] = json!(its.applied);
                    return body(&nothing);
                };
                let mut waits = self.samples.plan.clone();
                waits["agent_id"] = json!(fonso);
                waits["generation"] = json!(plan.generation);
                waits["pending_generation"] = json!(plan.generation);
                waits["apply_mode"] = json!(plan.mode);
                waits["next_view_supported"] = json!(plan.can_wait);
                waits["tools_added"] = json!([format!("tool {}", plan.generation)]);
                body(&waits)
            }
            "agent.switch_targets" => {
                let mut targets = self.samples.targets.clone();
                let all = targets["targets"].as_array_mut().expect("a list");
                all.retain(|row| HARNESSES.contains(&row["harness"].as_str().unwrap_or_default()));
                for row in all {
                    let harness = row["harness"].as_str().unwrap_or_default().to_owned();
                    let is_closed = its.closed == Some(harness.as_str());
                    let is_it = harness == its.harness;
                    row["offered"] = json!(!is_closed && !is_it);
                    if is_it || is_closed {
                        let why = if is_it {
                            "same_harness"
                        } else {
                            "harness_unsupported"
                        };
                        row["reason"] = json!(why);
                        row["history"].take();
                        let row = row.as_object_mut().expect("an object");
                        row.remove("history");
                        row.remove("notice");
                    } else {
                        row["history"] = json!("sealed");
                        row.as_object_mut().expect("an object").remove("reason");
                        row.as_object_mut().expect("an object").remove("notice");
                        if harness == "claude-code" {
                            row["notice"] = json!(NOTICE);
                        }
                    }
                }
                body(&targets)
            }
            "agent.switch_status" => {
                body(&json!({"switch": self.samples.switch_of(its.switch.as_ref(), &fonso)}))
            }
            other => {
                self.wrong = Some(format!("nobody asks {other}"));
                Said::Refused("unknown_op")
            }
        }
    }

    fn frame(&mut self, computer: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let fonso = params["agentId"].as_str().expect("a Fonso");
        let its = self.of(computer, fonso);
        let switch = self.samples.switch_of(its.switch.as_ref(), fonso);
        Some(
            json!({"kind": "changes", "switch": switch})
                .to_string()
                .into(),
        )
    }

    fn changes(&mut self, _: &ComputerKey, call: &Call) -> Said {
        self.wrong = Some(format!("{} isn't a tap of this page", call.operation));
        Said::Refused("unknown_op")
    }

    fn changes_what_is_known(&mut self, computer: &ComputerKey, tap: &Known) -> Said {
        match tap {
            Known::ApplyPlan(tap) => {
                if !self
                    .plans_tapped
                    .contains(&(tap.fonso.clone(), tap.generation))
                {
                    self.wrong = Some(format!("nobody has seen the plan {}", tap.generation));
                }
                let mut answer = self.samples.flushed.clone();
                answer["agent_id"] = json!(tap.fonso);
                let its = self.at(computer, &tap.fonso);
                let plan = its
                    .plan
                    .as_mut()
                    .filter(|its| its.generation == tap.generation);
                let Some(plan) = plan else {
                    self.reaches("a plan that has been replaced");
                    // Some versions refuse in the answer itself.
                    answer["outcome"] = json!("refused");
                    answer["code"] = json!("pending_changed");
                    return body(&answer);
                };
                if tap.when == When::NextReduction && !plan.can_wait {
                    return Said::Refused("next_view_unsupported");
                }
                match tap.when {
                    When::Now => its.applied = its.plan.take().map_or(0, |plan| plan.generation),
                    When::NextReduction => plan.mode = "next_view",
                }
                self.reaches(format!("a plan applied {:?}", tap.when));
                body(&answer)
            }
            Known::StartMove(tap) => {
                let had_notice = self.yes.take();
                if had_notice != Some(tap.notice_shown) {
                    self.wrong =
                        Some("a notice was claimed that nobody has seen, or the other way".into());
                }
                let its = self.at(computer, &tap.fonso);
                if let Some(switch) = its.switch.as_mut().filter(|its| its.is_open()) {
                    if switch.state != "stuck" || switch.to != tap.harness {
                        return Said::Refused("switch_in_progress");
                    }
                    switch.state = "running";
                    let id = switch.id.clone();
                    self.reaches("a stuck move goes on");
                    return body(&json!({ "switchId": id }));
                }
                if its.harness == tap.harness {
                    return Said::Refused("same_harness");
                }
                if its.closed == Some(tap.harness.as_str()) {
                    return Said::Refused("harness_unsupported");
                }
                if tap.harness == "claude-code" && !tap.notice_shown {
                    return Said::Refused("switch_notice_required");
                }
                its.switches += 1;
                let id = format!(
                    "{}-{}-{}",
                    &computer.as_str()[60..],
                    tap.fonso,
                    its.switches
                );
                its.switch = Some(Switch {
                    id: id.clone(),
                    to: tap.harness.clone(),
                    state: "running",
                    cancellable: true,
                    is_cancelled: false,
                });
                self.reaches("a move has begun");
                body(&json!({ "switchId": id }))
            }
            Known::StopMove(tap) => {
                let samples = self.samples.clone();
                let its = self.at(computer, &tap.fonso);
                let switch = its.switch.as_mut().filter(|its| its.id == tap.switch);
                match switch {
                    Some(switch) if switch.cancellable && switch.is_open() => {
                        (switch.cancellable, switch.is_cancelled) = (false, true);
                        let answer = json!({"switch": samples.switch_of(Some(switch), &tap.fonso)});
                        self.reaches("a move was stopped");
                        body(&answer)
                    }
                    _ => {
                        self.reaches("a stop that comes too late");
                        Said::Refused("switch_not_cancellable")
                    }
                }
            }
            Known::SetDnd(tap) => {
                let its = self.at(computer, whom(&tap.whom));
                match tap.whom {
                    Whom::Asleep(_) => its.asleep = Some(tap.until),
                    _ => its.quiet = Some(tap.until),
                }
                self.reaches("quiet");
                body(&json!({"ok": true, "replaced_until_ms": null}))
            }
            Known::ClearDnd(tap) => {
                let its = self.at(computer, whom(&tap.whom));
                match tap.whom {
                    Whom::Asleep(_) => its.asleep = None,
                    _ => its.quiet = None,
                }
                self.reaches("not quiet any more");
                body(&json!({"ok": true, "cleared": true}))
            }
            other => {
                self.wrong = Some(format!("{other:?} isn't a tap of this page"));
                Said::Refused("unknown_op")
            }
        }
    }

    /// Two projects: Fonso 0 leads the first and has hired 2, and 1 leads the second and has hired 3.
    fn row(&self, fonso: &FonsoId) -> Option<Arc<FleetRow>> {
        let on = self.on.borrow().get(fonso)?.clone();
        let its = self.of(&on, fonso.as_str());
        if let Some((there, row)) = self.rows.borrow().get(fonso)
            && *there == its
        {
            return Some(row.clone());
        }
        let number: usize = fonso.as_str().strip_prefix("fonso-")?.parse().ok()?;
        let project = format!("project-{}", number % 2);
        let mut row = json!({"agentId": fonso.as_str(), "activity": "idle",
            "project": {"id": project, "name": "garden"},
            "residence": {"harness": its.harness, "state": "active"}});
        if number >= 2 {
            row["supervisorAgentId"] = json!(format!("fonso-{}", number % 2));
        }
        if let Some(plan) = &its.plan {
            row["plan"] = json!({"pending": 1, "pending_generation": plan.generation, "apply_mode": plan.mode});
        }
        if let Some(switch) = its.switch.as_ref().filter(|its| its.is_open()) {
            row["switch"] =
                json!({"switchId": switch.id, "state": switch.state, "to": {"harness": switch.to}});
        }
        let quiet = its
            .quiet
            .map(|until| json!({"layer": "user_agent", "until_ms": until}));
        let asleep = its.asleep.map(|until| {
            json!({"layer": "move_hold", "held_by": [{"claim": "person", "until_ms": until}]})
        });
        let layers: Vec<_> = quiet.into_iter().chain(asleep).collect();
        if !layers.is_empty() {
            row["dnd_layers"] = layers.into();
        }
        let row = fleet_row(&row);
        let made = (its, row.clone());
        self.rows.borrow_mut().insert(fonso.clone(), made);
        Some(row)
    }

    fn moves(&mut self, dice: &mut Dice) {
        let Some((computer, fonso)) = dice.one_of(&self.asked).cloned() else {
            return;
        };
        // Where something moves, mostly that goes on.
        let is_moving = |its: &There| its.switch.as_ref().is_some_and(Switch::is_open);
        let moving: Vec<_> = self
            .there
            .iter()
            .filter(|(_, its)| is_moving(its))
            .collect();
        let moving = dice.one_of(&moving).map(|(at, _)| (*at).clone());
        let (computer, fonso, what) = match moving.filter(|_| !dice.once_in(5)) {
            Some((computer, fonso)) => (computer, fonso, 9),
            None => (computer, fonso, dice.below(9)),
        };
        let how = dice.below(5);
        let can_wait = !dice.once_in(3);
        let its = self.at(&computer, &fonso);
        match what {
            0..=2 => {
                its.plans += 1;
                its.plan = Some(Waits {
                    generation: its.plans,
                    mode: "free_points",
                    can_wait,
                });
            }
            3 => its.applied = its.plan.take().map_or(its.applied, |plan| plan.generation),
            4 => {
                its.closed = match its.closed {
                    None => HARNESSES.get(how).copied(),
                    Some(_) => None,
                }
            }
            // Somebody moves it with another app.
            8 if its.switch.as_ref().is_none_or(|its| !its.is_open()) && its.harness != "broca" => {
                its.switches += 1;
                its.switch = Some(Switch {
                    id: format!("{}-{fonso}-{}", &computer.as_str()[60..], its.switches),
                    to: "broca".to_owned(),
                    state: "running",
                    cancellable: true,
                    is_cancelled: false,
                });
            }
            _ => its.goes_on(how),
        }
    }

    fn holds(&self, page: Option<&SetupPage>, facts: &Facts) -> Result<(), String> {
        for its in facts.fonsos.iter() {
            if let Some(on) = its.on.and_then(|id| facts.computer(id)) {
                let mut all = self.on.borrow_mut();
                all.insert(its.id.clone(), on.key.clone());
            }
        }
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let Some(its) = page.and_then(|page| page.its.as_ref()) else {
            return Ok(());
        };
        let tab = &its.setup;
        if let Some(card) = &tab.card {
            self.reaches(format!("card {}", word(&card.state)));
            if card.stop_news.is_some() {
                self.reaches("news about a stop");
            }
        }
        if let Some(PlanSheet::Waits(plan)) = &tab.plan_sheet {
            match &plan.news {
                Some(PlanNews::Replaced) => self.reaches("a replaced plan is told"),
                Some(PlanNews::Trouble(_)) => self.reaches("trouble with a plan is told"),
                _ => {}
            }
        }
        if let Some(start) = &tab.start
            && let StartState::Trouble(_) = start.state
        {
            self.reaches("trouble with a move is told");
        }
        Ok(())
    }

    fn is_right(&self, _: &OpenSetup, page: &SetupPage, facts: &Facts) -> Result<(), String> {
        let its = page.its.as_ref().ok_or("it was seen, and has nothing")?;
        let there = facts.fonso(&its.fonso).ok_or("nobody knows the Fonso")?;
        if page.name != there.name || page.is_starting {
            return Err("its head is wrong".to_owned());
        }
        let Some(on) = there.on.and_then(|id| facts.computer(id)) else {
            self.reaches("right without a computer");
            return match (&its.computer, &page.on) {
                (None, None) => Ok(()),
                other => Err(format!(
                    "it isn't on any computer, and the page has {other:?}"
                )),
            };
        };
        if its.computer.as_ref() != Some(&on.key) || page.on.as_ref() != Some(&on.name) {
            return Err(format!("it's on another computer than {:?}", its.computer));
        }
        let state = self.of(&on.key, its.fonso.as_str());
        self.is_the_team_right(page, there, facts)?;
        match page.place {
            // Nothing is read there but a move that is under way.
            Place::Chat => {
                if state.switch.as_ref().is_some_and(Switch::is_open) {
                    self.is_the_move_right(&its.setup, &state)?;
                }
            }
            // It reads the details once, for the model in the head, and nothing of the team stands there.
            Place::Context if its.details == Read::Yes => {}
            _ if its.details == Read::Yes => {
                let wanted = purpose(its.fonso.as_str());
                if its.team.purpose.as_deref() != Some(&*wanted) {
                    return Err(format!("the purpose is {:?}", its.team.purpose));
                }
            }
            _ => return Err(format!("the details are {:?}", its.details)),
        }
        if page.place != Place::Setup {
            self.reaches(format!("right {:?}", page.place));
            return Ok(());
        }
        self.is_setup_right(page, &state)?;
        self.reaches("right Setup");
        Ok(())
    }
}

/// The service that runs this harness.
fn module(harness: &str) -> &'static str {
    match harness {
        "broca" => "broca",
        _ => "thalamus-harness",
    }
}

fn word(state: &MoveState) -> String {
    let word = format!("{state:?}");
    word.split(' ').next().unwrap_or_default().to_owned()
}

fn has_row(fonso: &phone_feature::Fonso) -> bool {
    fonso.row.is_some()
}

fn same<T: std::fmt::Debug + PartialEq>(what: &str, shown: &T, there: &T) -> Result<(), String> {
    match shown == there {
        true => Ok(()),
        false => Err(format!(
            "{what}: the page has {shown:?}, and it's {there:?}"
        )),
    }
}

impl Computers {
    fn is_the_team_right(
        &self,
        page: &SetupPage,
        there: &phone_feature::Fonso,
        facts: &Facts,
    ) -> Result<(), String> {
        let its = page.its.as_ref().expect("it was looked at already");
        let picture = |of: &FonsoId, size| {
            let of = phone_feature::Whose::Fonso(of.clone());
            facts.face(&phone_feature::Portrait { of, size })
        };
        let head = picture(&there.id, phone_feature::PortraitSize::Head);
        same("the picture", &page.face, &head)?;
        for its in page.faces.iter() {
            let face = picture(&its.fonso, phone_feature::PortraitSize::Row);
            same("a picture in the team", &its.face, &face)?;
        }
        let members = its.team.in_project.iter().map(|its| &its.fonso);
        let reports_to = match &its.team.reports_to {
            Some(ReportsTo::Fonso(head)) => Some(&head.fonso),
            Some(ReportsTo::You) | None => None,
        };
        for member in members.clone().chain(reports_to) {
            if !page.faces.iter().any(|its| its.fonso == *member) {
                return Err(format!("{member:?} has no face"));
            }
        }
        if !has_row(there) {
            return Err("its computer is here, and nobody has its row".to_owned());
        }
        // The head of the project stands first, and then everybody whose computer is known.
        let its_project =
            |other: &&phone_feature::Fonso| other.project_id == there.project_id && has_row(other);
        let all: Vec<_> = facts.fonsos.iter().filter(its_project).collect();
        let heads = facts.fonsos.iter().filter(|its| its.leads);
        let head = heads
            .filter(|its| its.project_id == there.project_id)
            .map(|its| its.id.clone());
        let others = all
            .iter()
            .filter(|its| !its.leads)
            .map(|its| its.id.clone());
        let expected: Vec<_> = head.chain(others).collect();
        let shown: Vec<_> = members.cloned().collect();
        same("the team", &shown, &expected)?;
        let is_head = its.team.in_project[0].role == Some(Role::Head);
        same("its head", &is_head, &true)
    }

    fn is_setup_right(&self, page: &SetupPage, there: &There) -> Result<(), String> {
        let its = page.its.as_ref().expect("it was looked at already");
        let tab = &its.setup;
        let model = tab.model.as_ref().map(|its| its.model.to_string());
        same("the model", &model, &Some("claude-sonnet-4-5".to_owned()))?;
        for named in page.models.iter() {
            let name = answers::name(&named.id);
            same("a name", &Some(named.name.to_string()), &name)?;
        }
        if page.models.is_empty() {
            return Err("the model has no name".to_owned());
        }
        same(
            "the plan",
            &tab.plan,
            &there.plan.as_ref().map(|_| PlanRow::Waits),
        )?;
        match (&tab.plan_sheet, &there.plan) {
            (None, _) | (Some(PlanSheet::Latest | PlanSheet::NothingWaits), None) => {}
            (Some(PlanSheet::Waits(sheet)), Some(plan)) => {
                same(
                    "the plan's number",
                    &sheet.generation,
                    &Some(plan.generation),
                )?;
                same(
                    "its buttons work",
                    &(sheet.can_tap, sheet.tap),
                    &(true, None),
                )?;
                let waits = sheet.buttons.contains(&ApplyButton::AtReduction);
                same(
                    "it can wait",
                    &waits,
                    &(plan.can_wait && plan.mode == "free_points"),
                )?;
            }
            (sheet, plan) => return Err(format!("{sheet:?} for {plan:?}")),
        }
        let switch = there.switch.as_ref();
        let open = switch.filter(|its| its.is_open());
        same("it can move", &tab.can_move, &open.is_none())?;
        let start = tab.start.as_ref().map(|its| &its.state);
        if let Some(StartState::OnItsWay(where_it_is)) = start {
            return Err(format!("a move is still {where_it_is:?}"));
        }
        self.is_the_move_right(tab, there)?;
        for (row, there) in tab.quiet.iter().zip([there.quiet, there.asleep]) {
            same("a tap is on its way", &row.is_sending, &false)?;
            same(
                "quiet",
                &row.state,
                &there.map(|until| Quiet::ByPerson { until }),
            )?;
        }
        let harness = tab.harness.as_ref().map(|its| its.id.to_string());
        same("the harness", &harness, &Some(there.harness.clone()))
    }

    fn is_the_move_right(&self, tab: &SetupTab, there: &There) -> Result<(), String> {
        let switch = there.switch.as_ref();
        let open = switch.filter(|its| its.is_open());
        match (open, &tab.card) {
            (Some(switch), Some(card)) => {
                same("the move", &card.switch.to_string(), &switch.id)?;
                same("where to", &card.to.id.to_string(), &switch.to)?;
                let state = match (switch.state, switch.is_cancelled) {
                    ("stuck", _) => MoveState::Stuck { says: None },
                    (_, true) => MoveState::GoesBack,
                    _ => MoveState::Moves,
                };
                same("the move's state", &card.state, &state)?;
                same("the end of a stop", &card.stop, &None)?;
                same("a stop", &card.can_stop, &switch.cancellable)?;
                same(
                    "another try",
                    &card.can_try_again,
                    &(switch.state == "stuck"),
                )?;
                self.reaches("right with a move");
            }
            (None, None) => {}
            (None, Some(card)) if switch.is_some_and(|its| *its.id == *card.switch) => {
                let is_over = matches!(card.state, MoveState::Done | MoveState::Stopped { .. });
                same("the move is over", &is_over, &true)?;
            }
            (open, card) => return Err(format!("{card:?} for {open:?}")),
        }
        Ok(())
    }
}

/// So often each of these has to happen in a thousand lives. A world in which something never happens proves nothing about it.
fn check(reached: &Reached) {
    let reached = reached.borrow();
    let expected = [
        ("right Setup", 200),
        ("right Team", 50),
        ("right Chat", 20),
        ("right with a move", 5),
        ("a plan applied Now", 20),
        ("a plan applied NextReduction", 10),
        ("a plan that has been replaced", 1),
        ("a move has begun", 7),
        ("a stuck move goes on", 1),
        ("a move was stopped", 5),
        ("quiet", 100),
        ("not quiet any more", 1),
        ("card Moves", 50),
        ("card Stuck", 3),
        ("card Done", 3),
        ("card GoesBack", 3),
        ("card Stopped", 3),
        ("trouble with a plan is told", 3),
        ("trouble with a move is told", 3),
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
fn a_fonsos_setup_keeps_every_promise() {
    let reached = Reached::default();
    let samples = Rc::new(Samples::new());
    run(|_| Computers::new(&samples, &reached), 0..1_000);
    check(&reached);
}

#[test]
#[ignore = "it takes minutes"]
fn a_fonsos_setup_does_so_in_many_lives() {
    let reached = Reached::default();
    let samples = Rc::new(Samples::new());
    run(|_| Computers::new(&samples, &reached), 1_000..21_000);
    check(&reached);
    println!("{:#?}", reached.borrow());
}

// Single cases

fn ada(on: u32) -> phone_feature::Fonso {
    fonso("ada", "Ada", Some(ComputerId(on)))
}

fn opened(place: Place, computers: &[Computer]) -> (Phone<Setup>, Vec<String>) {
    let facts = Facts {
        fonsos: Arc::new([ada(1)]),
        ..facts(computers)
    };
    let mut phone = Phone::new(Setup::new(Random::system()), facts);
    let zone = Zone {
        offset: 0,
        changes: Vec::new(),
    };
    let fonso = "ada".into();
    let mut orders = phone.hears(Event::Opened(PAGE, OpenSetup { fonso, place, zone }));
    orders.extend(rests(&mut phone));
    let asked = asked(&orders);
    (phone, asked)
}

/// The page has rested long enough to be worth a reading.
fn rests(phone: &mut Phone<Setup>) -> Vec<Order<OpenSetup, SetupPage>> {
    let at = phone.feature.wake_at().expect("it reads something");
    let span = at - phone.now.steady;
    phone.now.steady += span;
    phone.now.real += span;
    phone.hears(Event::Wakes)
}

fn asked(orders: &[Order<OpenSetup, SetupPage>]) -> Vec<String> {
    let operation = |order: &Order<_, _>| match order {
        Order::Ask { call, .. } | Order::Watch { call, .. } => Some(call.operation.to_owned()),
        _ => None,
    };
    orders.iter().filter_map(operation).collect()
}

/// The rules never ask again in a session for what a computer doesn't offer. In the first seconds of a session that would be everything.
#[test]
fn nothing_is_asked_before_the_computer_has_said_what_it_offers() {
    let starts = Computer {
        offers: Offers::default(),
        ..computer(1, "studio", Some(5))
    };
    let mut phone = Phone::new(
        Setup::new(Random::system()),
        Facts {
            fonsos: Arc::new([ada(1)]),
            ..facts(std::slice::from_ref(&starts))
        },
    );
    let zone = Zone {
        offset: 0,
        changes: Vec::new(),
    };
    let (fonso, place) = ("ada".into(), Place::Setup);
    let orders = phone.hears(Event::Opened(PAGE, OpenSetup { fonso, place, zone }));
    assert_eq!(asked(&orders), [""; 0]);
    assert!(phone.page().is_starting);
    let there = Facts {
        fonsos: Arc::new([ada(1)]),
        ..facts(&[computer(1, "studio", Some(5))])
    };
    let mut orders = phone.learns(there);
    if asked(&orders).is_empty() {
        orders = rests(&mut phone);
    }
    assert!(asked(&orders).contains(&"agent.details".to_owned()));
    assert!(!phone.page().is_starting);
}

/// The chat lies over this page, so it's never uppermost, and it hears of a move all the same.
#[test]
fn the_page_for_the_chat_is_seen_although_it_is_never_uppermost() {
    let facts = |on_top| Facts {
        fonsos: Arc::new([ada(1)]),
        on_top,
        ..facts(&[computer(1, "studio", Some(5))])
    };
    let mut phone = Phone::new(Setup::new(Random::system()), facts(None));
    let zone = Zone {
        offset: 0,
        changes: Vec::new(),
    };
    let (fonso, place) = ("ada".into(), Place::Chat);
    phone.hears(Event::Opened(PAGE, OpenSetup { fonso, place, zone }));
    assert!(phone.page().its.is_some());
}

/// A page that isn't uppermost asks nothing, and what was asked for it is given up.
#[test]
fn a_page_under_another_one_lets_go() {
    let (mut phone, asked) = opened(Place::Setup, &[computer(1, "studio", Some(5))]);
    assert_eq!(asked.len(), 4, "{asked:?}");
    let covered = Facts {
        on_top: Some(PAGE + 1),
        ..(*phone.facts).clone()
    };
    let orders = phone.learns(covered);
    let forgotten = orders.iter().filter(|its| matches!(its, Order::Forget(_)));
    assert_eq!(forgotten.count(), 4);
}

/// Some computers refuse in the answer itself. The page mustn't take that for a yes.
#[test]
fn a_refusal_inside_an_answer_is_one() {
    let (mut phone, _) = opened(Place::Setup, &[computer(1, "studio", Some(5))]);
    // Everything is quiet, and the person wants a rest for Ada.
    let orders = phone.hears(Event::Input(
        PAGE,
        OnSetup::Quieten(QuietKind::DoNotDisturb, Until::IEndIt),
    ));
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}");
    };
    let Change::Known(known) = &tap.change else {
        panic!("{tap:?}");
    };
    assert!(matches!(&**known, Known::SetDnd(its) if its.until.is_none()));
    let refused = br#"{"result": {"ok": false, "code": "agent_move_frozen"}}"#.to_vec();
    phone.hears(Event::Tapped(tap.number, TapEnd::Done(refused)));
    let row = &phone.page().its.as_ref().expect("a page").setup.quiet[0];
    let trouble = phone_setup::Trouble::Refused(phone_setup::Refusal::FonsoMoves);
    assert_eq!((row.state, &row.news), (None, &Some(trouble)));
}

/// The page has a sentence for the codes that it knows. For any other one it says only that it didn't work, and there stands why.
#[test]
fn a_refusal_without_a_sentence_of_its_own_says_what_the_computer_says() {
    for (code, expected) in [
        ("a_code_of_tomorrow", vec![(Refused::DoNotDisturb, TOO_OLD)]),
        ("until_not_in_future", vec![]),
    ] {
        let (mut phone, _) = opened(Place::Setup, &[computer(1, "studio", Some(5))]);
        let quiet = OnSetup::Quieten(QuietKind::DoNotDisturb, Until::IEndIt);
        let orders = phone.hears(Event::Input(PAGE, quiet));
        let [Order::Tap(tap)] = &orders[..] else {
            panic!("{orders:?}");
        };
        phone.hears(Event::Tapped(tap.number, refused_with_a_reason(code)));
        assert!(
            phone.page().its.as_ref().expect("a page").setup.quiet[0]
                .news
                .is_some()
        );
        let said: Vec<_> = (phone.page().refused.iter())
            .map(|its| (its.of, words(&its.trouble)))
            .collect();
        let expected: Vec<_> = (expected.into_iter())
            .map(|(of, text)| (of, text.to_owned()))
            .collect();
        assert_eq!(said, expected, "{code}");
    }
}

const STOPPED_FOR_SPENDING: &str = include_str!(
    "../../../phone-setup/fixtures/harness-switch-app-v2/status-aborted-spend-limit.json"
);
const MOVE_CLOCK_AHEAD: i64 = 1_699_999_000_000;

fn spend_limit_reply() -> &'static str {
    let recording: BTreeMap<&str, &RawValue> = serde_json::from_str(STOPPED_FOR_SPENDING).unwrap();
    let replies: Vec<&RawValue> = serde_json::from_str(recording["replies"].get()).unwrap();
    replies[0].get()
}

fn move_card(phone: &Phone<Setup>) -> &MoveCard {
    phone
        .page()
        .its
        .as_ref()
        .unwrap()
        .setup
        .card
        .as_ref()
        .unwrap()
}

fn moving_setup() -> (Phone<Setup>, Number) {
    let studio = Computer {
        clock_ahead: Some(MOVE_CLOCK_AHEAD),
        ..computer(1, "studio", Some(5))
    };
    let other = Computer {
        clock_ahead: Some(MOVE_CLOCK_AHEAD + 600_000),
        ..computer(2, "attic", Some(6))
    };
    let reply: Value = serde_json::from_str(spend_limit_reply()).unwrap();
    let id = reply["switch"]["agentId"].as_str().unwrap();
    let mut phone = Phone::new(
        Setup::new(Random::system()),
        Facts {
            fonsos: Arc::new([fonso(id, "Juniper", Some(ComputerId(1)))]),
            language: Language::English,
            ..facts(&[other, studio])
        },
    );
    let mut orders = phone.hears(Event::Opened(
        PAGE,
        OpenSetup {
            fonso: id.into(),
            place: Place::Setup,
            zone: Zone {
                offset: 0,
                changes: Vec::new(),
            },
        },
    ));
    orders.extend(rests(&mut phone));
    let status = switch_status_ask(&orders);
    let mut running = reply;
    let state = running["switch"].as_object_mut().unwrap();
    state.remove("stopped");
    state.insert("state".to_owned(), json!("running"));
    state.insert("cancellable".to_owned(), json!(true));
    running["switch"]["steps"][1]["state"] = json!("running");
    let orders = phone.hears(Event::Answered(
        status,
        Ok(running.to_string().into_bytes()),
    ));
    let watch = orders
        .iter()
        .find_map(|order| match order {
            Order::Watch { number, call, .. } if call.operation == "agent.switch_status_watch" => {
                Some(*number)
            }
            _ => None,
        })
        .expect("a running move is watched");
    assert_eq!(move_card(&phone).state, MoveState::Moves);
    assert!(phone.page().stopped_explanation.is_none());
    (phone, watch)
}

fn switch_status_ask(orders: &[Order<OpenSetup, SetupPage>]) -> Number {
    orders
        .iter()
        .find_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == "agent.switch_status" => {
                Some(*number)
            }
            _ => None,
        })
        .expect("a read of the move's status")
}

#[test]
fn spend_limit_ends_the_move_and_explains_it_in_the_current_language() {
    let (mut phone, watch) = moving_setup();
    phone.hears(Event::Frame(watch, spend_limit_reply().as_bytes().to_vec()));
    let card = move_card(&phone);
    assert_eq!(
        card.state,
        MoveState::Stopped {
            by_person: false,
            during: Some(StepName::Summarize),
            says: None,
        }
    );
    assert_eq!(card.steps.len(), 7);
    assert_eq!(card.steps[1].state, StepState::Failed);
    assert!(!card.can_stop && card.stop.is_none() && !card.can_try_again);
    let switch = card.switch.clone();
    let explanation = phone
        .page()
        .stopped_explanation
        .as_ref()
        .expect("the recorded cause is shown");
    assert_eq!(explanation.says.language, Language::English);
    assert!(
        text(&explanation.says)
            .contains("a spending limit is reached. Nothing moved. Limit reset:")
    );
    let reset = Piece::Time {
        at: 1_700_007_200_000,
        form: TimeForm::Moment,
    };
    assert!(explanation.says.pieces.contains(&reset), "{explanation:?}");
    assert_eq!(
        text(explanation.help.as_ref().unwrap()),
        "Raise the limit or wait for it to reset before starting a new move."
    );

    let orders = phone.hears(Event::Input(PAGE, OnSetup::TryAgain { switch }));
    assert!(!orders.iter().any(|order| matches!(order, Order::Tap(_))));
    phone.learns(Facts {
        language: Language::German,
        ..(*phone.facts).clone()
    });
    let explanation = phone.page().stopped_explanation.as_ref().unwrap();
    assert_eq!(explanation.says.language, Language::German);
    assert!(text(&explanation.says).contains("Nichts wurde verschoben."));
    assert!(explanation.says.pieces.contains(&reset), "{explanation:?}");
    assert!(text(explanation.help.as_ref().unwrap()).starts_with("Erhöhe das Limit"));
}

#[test]
fn spend_limit_in_an_obsolete_status_answer_does_not_explain_a_new_move() {
    let (mut phone, watch) = moving_setup();
    let status = switch_status_ask(&phone.hears(Event::Input(PAGE, OnSetup::ReadAnew)));
    let mut newer: Value = serde_json::from_str(spend_limit_reply()).unwrap();
    newer["switch"]["switchId"] = json!("00000000000000000000000000000002");
    newer["switch"]["state"] = json!("running");
    newer["switch"].as_object_mut().unwrap().remove("stopped");
    phone.hears(Event::Frame(watch, newer.to_string().into_bytes()));
    let new_card = move_card(&phone).clone();
    assert_eq!(&*new_card.switch, "00000000000000000000000000000002");
    phone.hears(Event::Answered(
        status,
        Ok(spend_limit_reply().as_bytes().to_vec()),
    ));
    assert_eq!(*move_card(&phone), new_card);
    assert!(phone.page().stopped_explanation.is_none());
}

#[test]
fn spend_limit_leaves_the_existing_card_when_no_explanation_applies() {
    let recorded: Value = serde_json::from_str(spend_limit_reply()).unwrap();
    let mut malformed = recorded["switch"]["stopped"]["causes"].clone();
    malformed
        .as_array_mut()
        .unwrap()
        .push(json!({"group": "limit"}));
    for (state, code, causes) in [
        ("aborted", "wrap_up_failed", None),
        ("aborted", "wrap_up_failed", Some(malformed)),
        (
            "aborted",
            "wrap_up_failed",
            Some(json!([{"group": "limit", "code": "future_limit"}])),
        ),
        (
            "aborted",
            "cancelled",
            Some(recorded["switch"]["stopped"]["causes"].clone()),
        ),
        (
            "stuck",
            "wrap_up_failed",
            Some(recorded["switch"]["stopped"]["causes"].clone()),
        ),
    ] {
        let (mut phone, watch) = moving_setup();
        let mut reply = recorded.clone();
        reply["switch"]["state"] = json!(state);
        let stopped = reply["switch"]["stopped"].as_object_mut().unwrap();
        stopped.insert("code".to_owned(), json!(code));
        stopped.remove("causes");
        if let Some(causes) = causes {
            stopped.insert("causes".to_owned(), causes);
        }
        phone.hears(Event::Frame(watch, reply.to_string().into_bytes()));
        assert!(
            phone.page().stopped_explanation.is_none(),
            "{state}, {code}"
        );
        let card = move_card(&phone);
        let expected = if state == "stuck" {
            MoveState::Stuck { says: None }
        } else {
            MoveState::Stopped {
                by_person: code == "cancelled",
                during: Some(StepName::Summarize),
                says: None,
            }
        };
        assert_eq!(card.state, expected);
        assert_eq!(card.can_try_again, state == "stuck");
    }
}

// Why no models are offered in the move sheet, and the ten-second reading while a program starts.

const EMPTY_MODELS: &str =
    include_str!("../../../phone-panel/fixtures/route-head-choices-empty-v1/empty.json");

fn empty_samples() -> Value {
    serde_json::from_str(EMPTY_MODELS).expect("it's JSON")
}

fn move_targets() -> Value {
    json!({"targets": [
        {"harness": "claude-code", "runnerModule": "thalamus-harness", "title": "Claude Code",
            "offered": true, "history": "copy"},
        {"harness": "opencode2", "runnerModule": "thalamus-harness", "title": "OpenCode 2",
            "offered": true, "history": "copy"},
        {"harness": "mystery", "runnerModule": "thalamus-harness", "title": "",
            "offered": true, "history": "copy"}
    ]})
}

fn model_asks(orders: &[Order<OpenSetup, SetupPage>]) -> Vec<phone_feature::Number> {
    orders
        .iter()
        .filter_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == "route.head_choices" => {
                Some(*number)
            }
            _ => None,
        })
        .collect()
}

fn move_sheet(phone: &Phone<Setup>) -> Option<MoveSheet> {
    phone.page().its.as_ref()?.setup.move_sheet.clone()
}

fn sheet_models(phone: &Phone<Setup>) -> Option<ModelList> {
    match move_sheet(phone) {
        Some(MoveSheet::Models { models, .. }) => models,
        other => panic!("no models sheet: {other:?}"),
    }
}

/// The setup page in front with its first readings answered, so nothing but the model list has a timer.
fn at_move_setup() -> Phone<Setup> {
    let samples = Samples::new();
    let mut studio = computer(1, "studio", Some(5));
    // These recorded model-list cases also cover computers that don't offer the status reading.
    studio.offers = phone_feature::Offers::new(
        phone_wire::operations::OPERATIONS
            .iter()
            .filter_map(|(service, operation, _)| {
                (*operation != "harness.status").then_some((*service, *operation))
            }),
        true,
    );
    let facts = Facts {
        fonsos: Arc::new([ada(1)]),
        ..facts(std::slice::from_ref(&studio))
    };
    let mut phone = Phone::new(Setup::new(Random::system()), facts);
    let zone = Zone {
        offset: 0,
        changes: Vec::new(),
    };
    let mut orders = phone.hears(Event::Opened(
        PAGE,
        OpenSetup {
            fonso: "ada".into(),
            place: Place::Setup,
            zone,
        },
    ));
    orders.extend(rests(&mut phone));
    let asks: Vec<_> = orders
        .into_iter()
        .filter_map(|order| match order {
            Order::Ask { number, call, .. } => Some((number, call.operation)),
            _ => None,
        })
        .collect();
    for (number, operation) in asks {
        let answer = match operation {
            "agent.details" => samples.details.to_string().into_bytes(),
            "runner_head.pending_changes" => {
                json!({"agent_id": "ada", "applied_generation": 0, "pending": false})
                    .to_string()
                    .into_bytes()
            }
            "agent.switch_targets" => move_targets().to_string().into_bytes(),
            "agent.switch_status" => json!({"switch": null}).to_string().into_bytes(),
            other => panic!("unexpected question {other}"),
        };
        phone.hears(Event::Answered(number, Ok(answer)));
    }
    assert_eq!(phone.feature.wake_at(), None, "the page is at rest");
    phone
}

/// Opens the move sheet and chooses `harness`, giving the number and moment of its models question.
fn at_models_move(harness: &str) -> (Phone<Setup>, phone_feature::Number, i64) {
    let mut phone = at_move_setup();
    let orders = phone.hears(Event::Input(PAGE, OnSetup::OpenMove));
    assert!(matches!(
        move_sheet(&phone),
        Some(MoveSheet::Harnesses { .. })
    ));
    // Opening the sheet also asks for the harnesses once more; answer that so only models have a timer.
    for number in orders
        .iter()
        .filter_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == "agent.switch_targets" => {
                Some(*number)
            }
            _ => None,
        })
        .collect::<Vec<_>>()
    {
        phone.hears(Event::Answered(
            number,
            Ok(move_targets().to_string().into_bytes()),
        ));
    }
    let at = phone.now.steady;
    let orders = phone.hears(Event::Input(
        PAGE,
        OnSetup::ChooseHarness {
            harness: harness.into(),
        },
    ));
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "{orders:?}");
    (phone, asks[0], at)
}

fn advance(phone: &mut Phone<Setup>, span: i64) {
    phone.now.steady += span;
    phone.now.real += span;
}

fn pending_reply() -> Vec<u8> {
    empty_samples()["list-pending"]["reply"]
        .to_string()
        .into_bytes()
}

#[test]
fn the_move_model_picker_checks_program_status_and_keeps_the_reason_if_it_does_not_answer() {
    let (mut phone, models, _) = at_models_move("opencode2");
    let mut facts = (*phone.facts).clone();
    let existing = phone_wire::operations::OPERATIONS
        .iter()
        .map(|(service, operation, _)| (*service, *operation));
    Arc::make_mut(&mut facts.computers)[0].offers = phone_feature::Offers::new(
        existing.chain([("thalamus-harness", "harness.status")]),
        true,
    );
    phone.learns(facts);
    let body = empty_samples()["no-login-fits"]["reply"]
        .to_string()
        .into_bytes();
    let orders = phone.hears(Event::Answered(models, Ok(body)));
    let status = orders
        .iter()
        .find_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == "harness.status" => Some(*number),
            _ => None,
        })
        .expect("one status check");
    assert_eq!(sheet_models(&phone), None);
    phone.hears(Event::Answered(
        status,
        Err(phone_feature::Failure::TooSlow),
    ));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::NoLoginFits))
    );
}

#[test]
fn moving_shows_a_cause_above_the_legacy_empty_model_reason() {
    let pairs: Value = serde_json::from_str(include_str!(
        "../../../phone-panel/fixtures/route-picker-causes-v1/pairs.json"
    ))
    .unwrap();
    let (mut phone, number, _) = at_models_move("opencode2");
    phone.hears(Event::Answered(
        number,
        Ok(pairs["settings-exclusion-outranks-withheld"]["after"]
            .to_string()
            .into_bytes()),
    ));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::SwitchedOff))
    );
    let trouble = phone
        .page()
        .models_trouble
        .as_ref()
        .expect("the routing cause");
    assert_eq!(
        sentences::text(&trouble.says),
        "Your settings leave no model to choose from."
    );
}

#[test]
fn move_says_why_the_four_recorded_lists_are_empty() {
    let samples = empty_samples();
    for (name, expected) in [
        ("list-pending", Some(ModelsWhy::Pending)),
        ("no-login-fits", Some(ModelsWhy::NoLoginFits)),
        ("switched-off", Some(ModelsWhy::SwitchedOff)),
        ("unknown-runner", None),
    ] {
        let (mut phone, number, at) = at_models_move("opencode2");
        phone.hears(Event::Answered(
            number,
            Ok(samples[name]["reply"].to_string().into_bytes()),
        ));
        match (name, expected.clone()) {
            (_, Some(why)) => {
                assert_eq!(
                    sheet_models(&phone),
                    Some(ModelList::NothingToChoose(why)),
                    "{name}"
                );
                let Some(MoveSheet::Models { to, .. }) = move_sheet(&phone) else {
                    panic!("models sheet");
                };
                assert_eq!(to.name.as_deref(), Some("OpenCode 2"));
                assert_eq!(
                    phone.page().on.as_ref().map(|on| on.name.as_ref()),
                    Some("studio")
                );
            }
            ("unknown-runner", None) => {
                assert_eq!(
                    sheet_models(&phone),
                    Some(ModelList::Models {
                        models: Vec::new().into()
                    }),
                    "no reason says what the page said today"
                );
            }
            _ => unreachable!(),
        }
        if expected == Some(ModelsWhy::Pending) {
            assert_eq!(phone.feature.wake_at(), Some(at + 10_000));
        } else {
            assert_eq!(phone.feature.wake_at(), None, "{name}");
            advance(&mut phone, 30_000);
            let orders = phone.hears(Event::Wakes);
            assert!(model_asks(&orders).is_empty(), "{name}: {orders:?}");
        }
    }

    // An unknown reason is no reason, and models never carry a reason even with `empty` beside them.
    for body in [
        json!({"result": {"models": [], "empty": {"reason": "later-version"}}}),
        json!({"result": {"models": [{"provider": "openai", "model": "sol"}], "empty": {"reason": "list_pending"}}}),
    ] {
        let (mut phone, number, _) = at_models_move("opencode2");
        phone.hears(Event::Answered(number, Ok(body.to_string().into_bytes())));
        assert_eq!(phone.feature.wake_at(), None);
        match sheet_models(&phone) {
            Some(ModelList::Models { models }) => {
                assert_eq!(
                    models.len(),
                    body["result"]["models"].as_array().map_or(0, Vec::len)
                );
            }
            other => panic!("expected Models, got {other:?} for {body}"),
        }
    }

    // An unnamed program shows no reason either, and is still read again every ten seconds.
    let (mut phone, number, at) = at_models_move("mystery");
    phone.hears(Event::Answered(number, Ok(pending_reply())));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::Models {
            models: Vec::new().into()
        })
    );
    assert_eq!(phone.feature.wake_at(), Some(at + 10_000));
    advance(&mut phone, 10_000);
    let orders = phone.hears(Event::Wakes);
    assert_eq!(model_asks(&orders).len(), 1, "{orders:?}");
}

#[test]
fn move_asks_a_starting_list_twice_and_then_shows_models() {
    let (mut phone, first, t0) = at_models_move("opencode2");
    phone.hears(Event::Answered(first, Ok(pending_reply())));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::Pending))
    );
    assert_eq!(phone.feature.wake_at(), Some(t0 + 10_000));

    advance(&mut phone, 9_999);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
    advance(&mut phone, 1);
    let orders = phone.hears(Event::Wakes);
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "{orders:?}");
    let second = asks[0];
    // While the repeat is out the reason stays, and no overlapping question goes out.
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::Pending))
    );
    assert_eq!(phone.feature.wake_at(), None);
    advance(&mut phone, 1_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());

    advance(&mut phone, 1_000);
    phone.hears(Event::Answered(second, Ok(pending_reply())));
    assert_eq!(phone.feature.wake_at(), Some(t0 + 20_000));
    advance(&mut phone, 8_000);
    let orders = phone.hears(Event::Wakes);
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1, "{orders:?}");
    let third = asks[0];

    phone.hears(Event::Answered(
        third,
        Ok(answers::CHOICES.as_bytes().to_vec()),
    ));
    match sheet_models(&phone) {
        Some(ModelList::Models { models }) => assert!(!models.is_empty()),
        other => panic!("models expected, got {other:?}"),
    }
    assert_eq!(phone.feature.wake_at(), None);
    advance(&mut phone, 60_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
}

#[test]
fn move_keeps_the_pending_list_when_a_repeat_fails_and_retries_after_ten_seconds() {
    let (mut phone, first, t0) = at_models_move("opencode2");
    phone.hears(Event::Answered(first, Ok(pending_reply())));
    advance(&mut phone, 10_000);
    let orders = phone.hears(Event::Wakes);
    let second = model_asks(&orders)[0];

    advance(&mut phone, 1_000);
    phone.hears(Event::Answered(second, Err(phone_feature::Failure::Lost)));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::Pending))
    );
    assert_eq!(phone.feature.wake_at(), Some(t0 + 20_000));

    advance(&mut phone, 4_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty(), "{orders:?}");
    advance(&mut phone, 5_000);
    let orders = phone.hears(Event::Wakes);
    let asks = model_asks(&orders);
    assert_eq!(asks.len(), 1);
    phone.hears(Event::Answered(asks[0], Ok(b"garbage".to_vec())));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::Pending))
    );
    assert_eq!(phone.feature.wake_at(), Some(t0 + 30_000));
}

#[test]
fn move_chosen_left_and_chosen_again_and_closed_count_no_old_answer() {
    let (mut phone, first, _) = at_models_move("claude-code");
    let orders = phone.hears(Event::Input(PAGE, OnSetup::BackInMove));
    assert!(orders.contains(&Order::Forget(first)), "{orders:?}");
    assert!(matches!(
        move_sheet(&phone),
        Some(MoveSheet::Harnesses { .. })
    ));

    let at = phone.now.steady;
    let orders = phone.hears(Event::Input(
        PAGE,
        OnSetup::ChooseHarness {
            harness: "claude-code".into(),
        },
    ));
    let current = model_asks(&orders)[0];
    assert_ne!(current, first);

    // An answer to the first, given-up question doesn't fill the sheet.
    phone.hears(Event::Answered(
        first,
        Ok(answers::CHOICES.as_bytes().to_vec()),
    ));
    assert_eq!(sheet_models(&phone), None);

    // Nor does an answer to the right question after the sheet was closed.
    phone.hears(Event::Answered(current, Ok(pending_reply())));
    assert_eq!(phone.feature.wake_at(), Some(at + 10_000));
    phone.hears(Event::Input(PAGE, OnSetup::CloseMove));
    assert_eq!(move_sheet(&phone), None);
    assert_eq!(phone.feature.wake_at(), None);
    advance(&mut phone, 60_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty(), "{orders:?}");

    // Closed while a repeat is out: the question is forgotten and its late answer ignored.
    let (mut phone, first, _) = at_models_move("claude-code");
    phone.hears(Event::Answered(first, Ok(pending_reply())));
    advance(&mut phone, 10_000);
    let orders = phone.hears(Event::Wakes);
    let repeat = model_asks(&orders)[0];
    let orders = phone.hears(Event::Closed(PAGE));
    assert!(orders.contains(&Order::Forget(repeat)), "{orders:?}");
    let orders = phone.hears(Event::Answered(
        repeat,
        Ok(answers::CHOICES.as_bytes().to_vec()),
    ));
    assert!(orders.is_empty(), "{orders:?}");
    advance(&mut phone, 60_000);
    let orders = phone.hears(Event::Wakes);
    assert!(model_asks(&orders).is_empty());
}
