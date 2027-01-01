//! The automations of all computers in the toy world. The rows, the details and the templates are those that the real service has
//! given to a phone, with other ids and states.

use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{Automations, AutomationsPage, OnAutomations};
use phone_automations::{
    self as rules, Action, AutomationKey, Card, Details, Filter, Head, InWorkspace, Line, LineKey,
    ListChange, More, Note, Sheet, Shows, Standing, Tapped, View,
};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Computer, ComputerKey, Event, Facts, Failure, Feature, Millis, Now, Number, Offers,
    Order, Random,
};
use phone_wire::operations::OPERATIONS;
use serde_json::{Value, json};

use crate::by_hand::studio;

macro_rules! recorded {
    ($file:literal) => {
        include_str!(concat!(
            "../../../phone-automations/fixtures/",
            $file,
            ".json"
        ))
    };
}

/// Lists of a computer of today, and one of a computer that doesn't say yet what is allowed.
const LISTS: [&str; 9] = [
    recorded!("flows-phone-v1.13/overview"),
    recorded!("flows-phone-v1.13/overview-own-cron"),
    recorded!("flows-phone-v1.13/overview-own-remind-at"),
    recorded!("flows-phone-v1.13/overview-copies-and-removed"),
    recorded!("flows-phone-v1.13/overview-persona-off"),
    recorded!("flows-phone-v1.13/overview-held"),
    recorded!("flows-phone-v1.13/overview-managed-by-persona"),
    recorded!("flows-phone-v1.13/overview-catalog-update-open"),
    recorded!("flows-phone-v1/overview"),
];
const TEMPLATES: &str = recorded!("flows-phone-v1.13/templates");
const DETAILS: &str = recorded!("flows-phone-v1.13/details");

/// The computer gives so many removed ones at once, so that there's more than one page of them.
const REMOVED_AT_ONCE: usize = 2;

fn json(text: &str) -> Value {
    serde_json::from_str(text).expect("it's JSON")
}

/// `value` with the members of `more` over its own.
fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    let more = more.as_object().expect("an object").clone();
    members.extend(more);
    value
}

fn bytes(value: &Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

/// What runs on one computer.
#[derive(Default)]
struct There {
    flows: BTreeMap<String, Value>,
    /// The newest last.
    removed: Vec<Value>,
    /// Its list is too long for a frame of the watch, so that only says that there's another one.
    is_long: bool,
    /// It can't give the removed ones alone.
    is_old: bool,
    /// How often something has changed.
    turns: u64,
}

impl There {
    fn body(&self) -> Value {
        let flows: Vec<&Value> = self.flows.values().collect();
        json!({"as_of_ms": 1_777_593_600_000_i64, "flows": flows, "removed_count": self.removed.len(), "removed_next_cursor": null})
    }

    fn frame(&self) -> Value {
        let digest = format!("{:064x}", self.turns);
        match self.is_long {
            true => json!({"frame": "hint", "digest": digest}),
            false => json!({"frame": "snapshot", "digest": digest, "body": self.body()}),
        }
    }

    fn answers(&self, operation: &str, params: &str) -> Result<Value, &'static str> {
        let params = json(params);
        match operation {
            "flow.restore_status" if params == json!({}) => Ok(json!({"restore":null})),
            "flow.templates" => Ok(json(TEMPLATES)),
            "flow.details" => {
                let id = params["flow_id"].as_str().expect("it names one");
                let is_it = |row: &&Value| row["flow_id"] == id;
                let row = self.flows.values().chain(&self.removed).find(is_it);
                let row = row.ok_or("not_found")?.clone();
                // One run for each that has ended, so that details that are too old can be told.
                let mut run = json(DETAILS)["runs"][0].clone();
                run["run_id"] = format!("run-{}", row["last_run"]["at_ms"]).into();
                run["outcome"] = row["last_run"]["outcome"].clone();
                let runs: Vec<Value> = (!row["last_run"].is_null())
                    .then_some(run)
                    .into_iter()
                    .collect();
                Ok(with(with(json(DETAILS), row), json!({"runs": runs})))
            }
            "flow.overview" if params == json!({}) => Ok(self.body()),
            "flow.overview" => {
                if self.is_old && params.get("only_removed").is_some() {
                    return Err("invalid_params");
                }
                let from = params["removed_cursor"].as_str();
                let from: usize = from.map_or(0, |at| at.parse().expect("it's a place"));
                let removed = self.removed.iter().rev().skip(from).take(REMOVED_AT_ONCE);
                let mut rows: Vec<Value> = removed.cloned().collect();
                let next = from + REMOVED_AT_ONCE;
                let next = (next < self.removed.len()).then(|| next.to_string());
                if params.get("include_removed").is_some() {
                    rows.extend(self.flows.values().cloned());
                }
                let more = json!({"flows": rows, "removed_next_cursor": next});
                Ok(with(self.body(), more))
            }
            _ => panic!("{operation} isn't a question"),
        }
    }

    fn put(&mut self, row: Value) {
        let id = row["flow_id"].as_str().expect("it has an id").to_owned();
        self.flows.insert(id, row);
        self.turns += 1;
    }

    /// Somebody pauses it or lets it go on.
    fn is_switched(&mut self, id: &str, is_on: bool) {
        let row = self.flows[id].clone();
        let disabled = json!({"by": "operator", "reason": "disabled by request"});
        let (state, disabled, action, other) = match is_on {
            true => ("enabled", Value::Null, "pause", "resume"),
            false => ("disabled", disabled, "resume", "pause"),
        };
        let mut row = with(row, json!({"state": state, "disabled": disabled}));
        if let Some(allowed) = row["allowed_actions"].as_array_mut() {
            for one in allowed.iter_mut().filter(|one| **one == other) {
                *one = action.into();
            }
        }
        self.put(row);
    }

    fn is_uninstalled(&mut self, id: &str) {
        if let Some(row) = self.flows.remove(id) {
            let disabled = json!({"by": "operator", "reason": "uninstalled"});
            let gone = json!({"state": "removed", "allowed_actions": [], "disabled": disabled});
            self.removed.push(with(row, gone));
            self.turns += 1;
        }
    }

    fn changes(&mut self, operation: &str, id: &str) -> Result<Value, &'static str> {
        let Some(row) = self.flows.get(id) else {
            let was_there = self.removed.iter().any(|row| row["flow_id"] == id);
            return match operation {
                "flow.uninstall" if was_there => {
                    Ok(json!({"flow_id": id, "removed": true, "changed": false}))
                }
                "flow.enable" if was_there => Err("flow_removed"),
                _ => Err("not_found"),
            };
        };
        if operation == "flow.uninstall" {
            self.is_uninstalled(id);
            return Ok(json!({"flow_id": id, "removed": true, "changed": true}));
        }
        let state = match operation {
            "flow.enable" => "enabled",
            _ => "disabled",
        };
        let is_other = row["state"] != state;
        if is_other {
            self.is_switched(id, operation == "flow.enable");
        }
        Ok(json!({"flow_id": id, "state": state, "changed": is_other}))
    }
}

/// A tap that the person has made: on which computer, with which operation, on what.
type Wanted = (ComputerKey, &'static str, String);

struct Computers {
    all: BTreeMap<ComputerKey, There>,
    /// Every row that was ever recorded.
    rows: Vec<Value>,
    last: usize,
    /// What the page was opened with, and what the person has looked at last.
    looks: [Option<View>; 2],
    /// Taps that no computer has got yet.
    wanted: Vec<Wanted>,
    /// A computer has got something that nobody has tapped.
    unwanted: Option<String>,
    reached: Rc<Reached>,
}

/// How often it came to what this test is about, in all lives together.
#[derive(Default)]
struct Reached {
    taps: Cell<usize>,
    /// Sheets that were open at the end.
    sheets: Cell<usize>,
    /// Pages of what was removed that had something at the end.
    removed: Cell<usize>,
}

fn once_more(count: &Cell<usize>) {
    count.set(count.get() + 1);
}

fn key_of(at: usize) -> ComputerKey {
    format!("{at:064x}").into()
}

impl Computers {
    fn new(dice: &mut Dice, reached: &Rc<Reached>) -> Self {
        let rows = LISTS
            .iter()
            .flat_map(|list| json(list)["flows"].as_array().cloned())
            .flatten()
            .filter(|row| row["state"] != "removed");
        let there = |at| {
            let there = There {
                is_long: dice.once_in(4),
                is_old: dice.once_in(4),
                ..There::default()
            };
            (key_of(at), there)
        };
        let mut computers = Self {
            all: (1..=3).map(there).collect(),
            rows: rows.collect(),
            last: 0,
            looks: [None, None],
            wanted: Vec::new(),
            unwanted: None,
            reached: reached.clone(),
        };
        (0..12).for_each(|_| computers.moves(dice));
        computers
    }

    /// A new automation after a recorded one, mostly for a Fonso that the phone knows.
    fn comes(&mut self, dice: &mut Dice) -> Value {
        self.last += 1;
        let mut row = dice.one_of(&self.rows).expect("some are recorded").clone();
        row["flow_id"] = format!("flow-{}", self.last).into();
        if !row["owner"].is_null() && !dice.once_in(4) {
            let fonso = format!("fonso-{}", dice.below(4));
            if row["audience"]["kind"] == "agent" {
                row["audience"]["id"] = fonso.clone().into();
            }
            row["owner"] = fonso.into();
        }
        if row["when"]["repeats"] == false {
            // In the year 9000, so that its words and its place are the same whenever somebody looks.
            row["next_run_at_ms"] = 221_845_392_000_000_i64.into();
        }
        row
    }

    /// What the page is about, by chance.
    fn view(&self, dice: &mut Dice) -> View {
        let search = dice.one_of(&["", "synthetic", "Fonso 1", "nobody"]);
        let search = search.copied().unwrap_or_default().to_owned();
        let some = dice.once_in(2);
        let filter = Filter {
            fonsos: (some
                .then(|| format!("fonso-{}", dice.below(4)).into())
                .into_iter())
            .collect(),
            workspaces: Vec::new(),
        };
        match dice.below(9) {
            0 | 7 => View::Removed,
            1 => View::Templates { search },
            2 => View::Template("phone-template".into()),
            3 => View::Kind {
                id: "phone-template".into(),
                filter,
            },
            4 => View::All { search, filter },
            5 => View::Paused { filter },
            _ => whole_list(),
        }
    }

    fn presses(&mut self, card: &Card, dice: &mut Dice) -> OnAutomations {
        let actions = [Action::Pause, Action::Resume, Action::Uninstall];
        let offered = actions.into_iter().filter(|one| card.offer.has(*one));
        let offered: Vec<Action> = offered.collect();
        // Now and then a finger is quicker than the page.
        let any = dice.one_of(&actions).copied().unwrap_or(Action::Pause);
        let action = dice.one_of(&offered).copied().unwrap_or(any);
        let operation = match action {
            Action::Pause => "flow.disable",
            Action::Resume => "flow.enable",
            Action::Uninstall => return OnAutomations::Press(card.key.clone(), action),
        };
        self.wants(&card.key, operation);
        OnAutomations::Press(card.key.clone(), action)
    }

    fn wants(&mut self, key: &AutomationKey, operation: &'static str) {
        let its = (key.computer.clone(), operation, key.id.to_string());
        self.wanted.push(its);
    }
}

fn cards(lines: &[Line]) -> Vec<Arc<Card>> {
    let card = |line: &Line| match &line.shows {
        Shows::Automation(card, _) => Some(card.clone()),
        _ => None,
    };
    lines.iter().filter_map(card).collect()
}

fn said(answer: Result<Value, &'static str>) -> Said {
    match answer {
        Ok(body) => Said::Body(bytes(&json!({ "result": body }))),
        Err(code) => Said::Refused(code),
    }
}

impl Toy for Computers {
    type Feature = Automations;

    fn opens(&mut self, _: &Facts, dice: &mut Dice) -> Option<View> {
        // Mostly the person stays for a while, or there would be hardly a page on which something has happened.
        if self.looks[0].is_some() && !dice.once_in(6) {
            return None;
        }
        let view = self.view(dice);
        self.looks = [Some(view.clone()), None];
        Some(view)
    }

    fn does(&mut self, page: &AutomationsPage, dice: &mut Dice) -> Option<OnAutomations> {
        if let Some(sheet) = &page.sheet
            && !dice.once_in(4)
        {
            return Some(match &sheet.asking {
                Some(question) if !dice.once_in(4) => {
                    self.wants(&question.key, "flow.uninstall");
                    OnAutomations::Confirm(question.id)
                }
                Some(_) => OnAutomations::Dismiss,
                None if sheet.details == Details::NotRead => OnAutomations::ReadAgain,
                None => self.presses(&sheet.card, dice),
            });
        }
        let cards = cards(&page.lines);
        let card = dice.one_of(&cards);
        let kind = |line: &Line| match &line.shows {
            Shows::Kind(kind) => Some(kind.id.clone()),
            _ => None,
        };
        let kinds: Vec<Arc<str>> = page.lines.iter().filter_map(kind).collect();
        // From a page without anything on it the person mostly goes back to the whole list.
        if page.lines.is_empty() && page.view != whole_list() && !dice.once_in(3) {
            self.looks[1] = Some(whole_list());
            return Some(OnAutomations::Look(whole_list()));
        }
        if let Some(id) = dice.one_of(&kinds)
            && dice.once_in(2)
        {
            let view = View::Kind {
                id: id.clone(),
                filter: Filter::default(),
            };
            self.looks[1] = Some(view.clone());
            return Some(OnAutomations::Look(view));
        }
        Some(match (dice.below(10), card) {
            (0..=4, Some(card)) => OnAutomations::OpenSheet(card.key.clone()),
            (5, Some(card)) => self.presses(card, dice),
            (5 | 6, _) => OnAutomations::MoreRemoved(key_of(dice.below(3) + 1)),
            (7, _) => OnAutomations::CloseSheet,
            _ => {
                let view = self.view(dice);
                self.looks[1] = Some(view.clone());
                OnAutomations::Look(view)
            }
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        said(self.all[computer].answers(call.operation, &call.params))
    }

    fn frame(&mut self, computer: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        Some(bytes(&self.all[computer].frame()))
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        once_more(&self.reached.taps);
        let id = json(&call.params)["flow_id"].as_str().map(str::to_owned);
        let its = (computer.clone(), call.operation, id.expect("it names one"));
        match self.wanted.iter().position(|wanted| *wanted == its) {
            Some(at) => _ = self.wanted.remove(at),
            None => self.unwanted = Some(format!("nobody has tapped {its:?}")),
        }
        let there = self.all.get_mut(computer).expect("it's one of them");
        said(there.changes(call.operation, &its.2))
    }

    fn moves(&mut self, dice: &mut Dice) {
        let new = self.comes(dice);
        let there = self.all.get_mut(&key_of(dice.below(3) + 1));
        let there = there.expect("it's one of them");
        let ids: Vec<String> = there.flows.keys().cloned().collect();
        let (what, some) = (dice.below(10), dice.one_of(&ids));
        match (what, some) {
            (0..=3, _) | (_, None) => there.put(new),
            (4 | 5, Some(id)) => {
                let outcome = dice.one_of(&["succeeded", "failed"]).copied();
                let at = 1_777_593_600_000 + there.turns;
                let run = json!({"last_run": {"at_ms": at, "outcome": outcome}});
                let row = with(there.flows[id].clone(), run);
                there.put(row);
            }
            (6 | 7, Some(id)) => {
                let is_on = there.flows[id]["state"] == "enabled";
                there.is_switched(id, !is_on);
            }
            (_, Some(id)) => there.is_uninstalled(id),
        }
    }

    fn holds(&self, page: Option<&AutomationsPage>, _: &Facts) -> Result<(), String> {
        if let Some(unwanted) = &self.unwanted {
            return Err(unwanted.clone());
        }
        let mut lines = page.iter().flat_map(|page| page.lines.iter());
        let mut keys = HashSet::new();
        match lines.find(|line| !keys.insert(&line.key)) {
            Some(twice) => Err(format!("{:?} is there twice", twice.key)),
            None => Ok(()),
        }
    }

    fn is_right(&self, _: &View, page: &AutomationsPage, facts: &Facts) -> Result<(), String> {
        let is_looked_at = self.looks.iter().flatten().any(|view| *view == page.view);
        if !is_looked_at {
            return Err(format!("nobody looks at {:?}", page.view));
        }
        if page.fonsos != facts.fonsos {
            return Err("the Fonsos are others".to_owned());
        }
        self.says_what_is_there(page, facts)?;
        let sheet = page.sheet.as_deref();
        if sheet.is_some() {
            once_more(&self.reached.sheets);
        }
        if page.view == View::Removed && !page.lines.is_empty() {
            once_more(&self.reached.removed);
        }
        let mut truth = Truth::new(self, &page.view, sheet, facts);
        truth.is_the_same(page)
    }
}

/// What a state on the computer can be called on a card.
fn stands_so(state: &str, standing: &Standing) -> bool {
    match standing {
        Standing::Removed => state == "removed",
        Standing::Paused { .. } | Standing::WaitsAfterMove | Standing::AfterMove { .. } => {
            state == "disabled"
        }
        Standing::Running | Standing::Waiting | Standing::LastRunFailed => state == "enabled",
        // The switch of a persona goes over the state of what comes with it.
        Standing::TurnedOff { .. } => true,
        _ => false,
    }
}

impl Computers {
    /// The cards against the rows, without the rules between them.
    fn says_what_is_there(&self, page: &AutomationsPage, facts: &Facts) -> Result<(), String> {
        let shown = cards(&page.lines);
        for card in &shown {
            let there = &self.all[&card.key.computer];
            let id = &*card.key.id;
            let mut removed = there.removed.iter();
            let row = there.flows.get(id);
            let row = row.or_else(|| removed.find(|row| row["flow_id"] == id));
            let state = row.and_then(|row| row["state"].as_str());
            if !state.is_some_and(|state| stands_so(state, &card.standing)) {
                return Err(format!("{:?} is {state:?}: {:?}", card.key, card.standing));
            }
            if matches!(card.tapped, Some(Tapped::UnderWay(_))) {
                return Err(format!("{:?} waits for ever", card.key));
            }
        }
        let is_whole = page.view == whole_list();
        // Everything that runs is in a row or in a number, and what needs the person stands there once more.
        let runs = |line: &Line| match (&line.key, &line.shows) {
            (LineKey::Kind(_), Shows::Kind(kind)) => kind.count.unwrap_or(0) as usize,
            (LineKey::Automation(_), _) => 1,
            _ => 0,
        };
        let count: usize = page.lines.iter().map(runs).sum();
        let is_on = |row: &&Value| {
            let is_off = matches!(row["state"].as_str(), Some("disabled" | "pending_approval"));
            !is_off && row["persona"]["off"] != true
        };
        let paired = facts.computers.iter().map(|its| &self.all[&its.key]);
        let there: usize = paired
            .map(|there| there.flows.values().filter(is_on).count())
            .sum();
        match is_whole && count != there {
            true => Err(format!("{there} run, and the page has {count}")),
            false => Ok(()),
        }
    }
}

/// The page of a phone that has got every answer in this moment. The rules make it from what the computers have.
struct Truth {
    lines: Vec<Line>,
    facts: rules::Facts,
    sheet: Option<Sheet>,
}

impl Truth {
    fn new(computers: &Computers, view: &View, sheet: Option<&Sheet>, facts: &Facts) -> Self {
        let now = rules::Now::default();
        let mut all = rules::Automations::new();
        let computer = |its: &Computer| rules::Computer {
            key: its.key.clone(),
            name: its.name.name.clone(),
        };
        all.set_computers(facts.computers.iter().map(computer).collect());
        let fonso = |its: &phone_feature::Fonso| rules::Fonso {
            id: its.id.clone(),
            name: its.name.clone().unwrap_or_default(),
            on: (its.on.and_then(|on| facts.computer(on))).map(|its| its.key.clone()),
            workspace: InWorkspace::NotKnown,
        };
        all.set_fonsos(facts.fonsos.iter().map(fonso).collect());
        for its in facts.computers.iter() {
            let offers = rules::Offers::of(|_| true);
            let here = rules::Reach::Here { session: 1, offers };
            all.set_reach(&its.key, here, now);
        }
        all.set_shown(true, now);
        all.look(view.clone());
        if let Some(sheet) = sheet {
            // Its row has to be there first.
            Self::reads(computers, &mut all, now);
            all.open(&sheet.card.key);
        }
        Self::reads(computers, &mut all, now);
        let reader = rules::Reader {
            now,
            zone: rules::Zone::Local,
            language: rules::Language::English,
        };
        let news = all.take(reader).expect("everything is new");
        let ListChange::Fresh(lines) = news.lines else {
            panic!("everything is new");
        };
        Self {
            lines,
            facts: news.facts,
            sheet: all.sheet(rules::Language::English),
        }
    }

    fn reads(computers: &Computers, all: &mut rules::Automations, now: rules::Now) {
        loop {
            let orders = all.orders(now);
            if orders.is_empty() {
                break;
            }
            for order in orders {
                match order {
                    rules::Order::Ask(ask) => {
                        let there = &computers.all[&ask.computer];
                        match there.answers(ask.operation, &ask.params) {
                            Ok(body) => all.heard(ask.id, rules::Came::Answer(&bytes(&body)), now),
                            Err(code) => all.heard(ask.id, rules::Came::Refused(code, None), now),
                        };
                    }
                    rules::Order::OpenWatch { id, computer, .. } => {
                        let frame = There {
                            flows: computers.all[&computer].flows.clone(),
                            removed: computers.all[&computer].removed.clone(),
                            ..There::default()
                        };
                        assert_eq!(all.told(id, &bytes(&frame.frame()), now), None);
                    }
                    rules::Order::CloseWatch(_) => {}
                }
                // All of what was removed, however many pages that is.
                (1..=3).for_each(|at| all.more_removed(&key_of(at)));
            }
        }
    }

    fn is_the_same(&mut self, page: &AutomationsPage) -> Result<(), String> {
        self.sheet_is_the_same(page.sheet.as_deref())?;
        // Where a reading has failed, the page says so until the person tries again, also when nothing was removed there.
        let is_unread =
            |line: &Line| matches!(&line.shows, Shows::Removed(on) if on.more == More::NotRead);
        if page.lines.iter().any(is_unread) {
            self.facts.empty = None;
        }
        if *page.facts != self.facts {
            let (its, ours) = (&page.facts, &self.facts);
            return Err(format!("the page says {its:?} and not {ours:?}"));
        }
        let shown: Vec<Line> = page.lines.iter().map(untapped).collect();
        if !matches!(page.facts.head, Head::Removed { .. }) {
            return match shown == self.lines {
                true => Ok(()),
                false => Err(format!("the lines are {shown:?} and not {:?}", self.lines)),
            };
        }
        self.removed_are_the_same(&shown)
    }

    /// The person may not have asked for all of them. So those of each computer are the first ones of the truth.
    fn removed_are_the_same(&self, shown: &[Line]) -> Result<(), String> {
        let of = |lines: &[Line], computer: &ComputerKey| -> Vec<Line> {
            let is_its = |line: &&Line| match &line.key {
                LineKey::Automation(key) => key.computer == *computer,
                _ => false,
            };
            lines.iter().filter(is_its).cloned().collect()
        };
        let on = |lines: &[Line]| -> Vec<Arc<rules::RemovedOn>> {
            let on = |line: &Line| match &line.shows {
                Shows::Removed(on) => Some(on.clone()),
                _ => None,
            };
            lines.iter().filter_map(on).collect()
        };
        let (shown_on, there_on) = (on(shown), on(&self.lines));
        let is_there = |on: &Arc<rules::RemovedOn>| {
            let mut shown = shown_on.iter();
            shown.any(|its| its.computer == on.computer)
        };
        if !there_on.iter().all(is_there) {
            return Err(format!("removed on {shown_on:?} and not {there_on:?}"));
        }
        for its in &shown_on {
            let key = &its.computer.key;
            let mut there = there_on.iter();
            let Some(truth) = there.find(|on| on.computer == its.computer) else {
                match its.more == More::NotRead && its.here == 0 {
                    true => continue,
                    false => return Err(format!("nothing was removed: {its:?}")),
                }
            };
            let (some, all) = (of(shown, key), of(&self.lines, key));
            let is_right = match its.more {
                More::No => some == all,
                More::Yes => all.starts_with(&some) && some.len() < all.len(),
                // Newer ones can stand before those that were read last.
                More::NotRead => some.iter().all(|line| all.contains(line)),
                More::OnItsWay => false,
            };
            let is_counted = its.total == truth.total || its.more == More::NotRead;
            if !is_right || !is_counted {
                return Err(format!("removed: {its:?} and not {truth:?}"));
            }
        }
        Ok(())
    }

    fn sheet_is_the_same(&mut self, shown: Option<&Sheet>) -> Result<(), String> {
        let Some(shown) = shown else { return Ok(()) };
        let mut shown = shown.clone();
        shown.card = Arc::new(Card {
            tapped: None,
            ..Card::clone(&shown.card)
        });
        shown.asking = None;
        let Some(truth) = &mut self.sheet else {
            // It was removed, and what was removed is only read on its own page.
            let is_gone = shown.card.standing == Standing::Removed
                && shown.card.offer == rules::Offer::default();
            return match is_gone {
                true => Ok(()),
                false => Err(format!("{:?} isn't there", shown.card)),
            };
        };
        if shown.details == Details::NotRead {
            truth.details = Details::NotRead;
            truth.runs = None;
            truth.came_from = shown.came_from.clone();
        }
        match shown == *truth {
            true => Ok(()),
            false => Err(format!("the sheet is {shown:?} and not {truth:?}")),
        }
    }
}

/// A line without what became of the last tap. The computers don't know that.
fn untapped(line: &Line) -> Line {
    let shows = match &line.shows {
        Shows::Automation(card, beside) => {
            let card = Card {
                tapped: None,
                ..Card::clone(card)
            };
            Shows::Automation(Arc::new(card), beside.clone())
        }
        other => other.clone(),
    };
    Line {
        key: line.key.clone(),
        shows,
    }
}

#[test]
fn the_automations_keep_every_promise() {
    let reached = Rc::<Reached>::default();
    run(|dice| Computers::new(dice, &reached), 0..1_000);
    let counts = [&reached.taps, &reached.sheets, &reached.removed].map(Cell::get);
    assert!(
        counts.iter().all(|count| *count >= 5),
        "{counts:?} taps, sheets and pages of what was removed: the cases have to happen"
    );
}

/// What a computer of today offers.
fn everything() -> Offers {
    let all = OPERATIONS.iter();
    let all = all.map(|(service, operation, _)| (*service, *operation));
    Offers::new(all, true)
}

/// An app with one computer that is there, and with the page on top.
struct Bench {
    feature: Automations,
    facts: Arc<Facts>,
    now: Millis,
    page: Option<AutomationsPage>,
    asks: Vec<(Number, &'static str)>,
    watches: Vec<Number>,
    /// The moments of all questions, by their operations.
    asked: Vec<(&'static str, Millis)>,
    watched: Vec<Millis>,
}

impl Bench {
    fn new(view: View) -> Self {
        let mut bench = Self {
            feature: Automations::new(Random::system()),
            facts: studio(everything()),
            now: 1_000_000,
            page: None,
            asks: Vec::new(),
            watches: Vec::new(),
            asked: Vec::new(),
            watched: Vec::new(),
        };
        bench.hears(Event::Opened(7, view));
        bench
    }

    fn hears(&mut self, event: Event<View, OnAutomations>) {
        let now = Now {
            steady: self.now,
            real: self.now,
        };
        for order in self.feature.hears(event, &self.facts, now) {
            match order {
                Order::Ask { number, call, .. } => {
                    self.asks.push((number, call.operation));
                    self.asked.push((call.operation, self.now));
                }
                Order::Watch { number, .. } => {
                    self.watches.push(number);
                    self.watched.push(self.now);
                }
                Order::Shows(_, page) => self.page = Some(page),
                Order::Forget(number) => self.watches.retain(|its| *its != number),
                other => panic!("{other:?}"),
            }
        }
    }

    /// Nothing but an answer that is too long for the phone comes back, which ends like one that was lost.
    fn loses_everything_for(&mut self, span: Millis) {
        let until = self.now + span;
        loop {
            // Each way through takes a moment, as it does on every phone.
            while !(self.asks.is_empty() && self.watches.is_empty()) {
                self.now += 100;
                if let Some((number, _)) = self.asks.pop() {
                    self.hears(Event::Answered(number, Err(Failure::Lost)));
                }
                if let Some(number) = self.watches.pop() {
                    self.hears(Event::WatchEnded(number, Err(Failure::Lost)));
                }
            }
            let next = self.feature.wake_at().filter(|at| *at <= until);
            let Some(next) = next else { break };
            self.now = self.now.max(next);
            self.hears(Event::Wakes);
        }
    }

    fn page(&self) -> &AutomationsPage {
        self.page.as_ref().expect("it's shown at once")
    }

    fn times(&self, operation: &str) -> usize {
        let its = self.asked.iter().filter(|(name, _)| *name == operation);
        its.count()
    }
}

fn whole_list() -> View {
    View::All {
        search: String::new(),
        filter: Filter::default(),
    }
}

#[test]
fn removed_explanations_reach_the_page_with_the_matching_key() {
    let recording = json(recorded!("flows-causes-v1-pretag4/phone-undo-automation"));
    let mut bench = Bench::new(whole_list());
    let watch = bench.watches.pop().expect("the list is watched");
    let snapshot = json!({
        "frame": "snapshot",
        "digest": "d1",
        "body": {"flows": [], "removed_count": 1},
    });
    bench.hears(Event::Frame(watch, bytes(&snapshot)));
    assert!(bench.page().row_explanations.is_empty());

    bench.hears(Event::Input(7, OnAutomations::Look(View::Removed)));
    let last_ask = |bench: &Bench, operation| {
        bench
            .asks
            .iter()
            .rev()
            .find(|ask| ask.1 == operation)
            .unwrap()
            .0
    };
    let ask = last_ask(&bench, "flow.overview");
    bench.hears(Event::Answered(ask, Ok(bytes(&recording["overview"]))));
    let key = cards(&bench.page().lines)[0].key.clone();
    let [explanation] = bench.page().row_explanations.as_slice() else {
        panic!("the removed row needs its explanation");
    };
    assert_eq!(explanation.key, key);
    let reason = explanation.trouble.says.clone();

    bench.hears(Event::Input(7, OnAutomations::OpenSheet(key)));
    let ask = last_ask(&bench, "flow.details");
    bench.hears(Event::Answered(ask, Ok(bytes(&recording["details"]))));
    let page = bench.page();
    assert!(matches!(
        page.sheet.as_ref().unwrap().details,
        Details::Here(_)
    ));
    assert_eq!(page.standing_explanation.as_ref().unwrap().says, reason);
}

/// The phone takes 4 MB. A longer answer never arrives, however often it's asked for.
#[test]
fn a_list_that_is_too_long_is_said_not_to_be_read_and_is_asked_for_with_pauses() {
    let mut bench = Bench::new(whole_list());
    bench.loses_everything_for(600_000);
    let notes = &bench.page().facts.notes;
    assert!(
        matches!(notes[..], [Note::Silent { since: None, .. }]),
        "{notes:?}"
    );
    let reads = bench.times("flow.overview");
    assert!((2..=20).contains(&reads), "{reads} readings in ten minutes");
    let watched = bench.watched.len();
    assert!(
        (2..=20).contains(&watched),
        "{watched} watches in ten minutes"
    );
}

#[test]
fn details_that_are_too_long_are_said_not_to_be_read_and_wait_for_the_person() {
    let mut bench = Bench::new(whole_list());
    let mut there = There::default();
    there.put(json(LISTS[0])["flows"][0].clone());
    let watch = bench.watches.pop().expect("the list is watched");
    bench.hears(Event::Frame(watch, bytes(&there.frame())));
    let card = cards(&bench.page().lines)[0].clone();
    bench.hears(Event::Input(7, OnAutomations::OpenSheet(card.key.clone())));
    bench.loses_everything_for(600_000);
    let sheet = bench.page().sheet.as_ref().expect("it's open");
    assert_eq!(sheet.details, Details::NotRead);
    assert_eq!(bench.times("flow.details"), 1);
    bench.hears(Event::Input(7, OnAutomations::ReadAgain));
    assert_eq!(bench.times("flow.details"), 2);
}

/// In the first seconds of a session some services are still starting, and that's no reason to call a computer too old.
#[test]
fn a_computer_whose_services_are_starting_isnt_called_too_old() {
    let mut bench = Bench::new(whole_list());
    let mut offers = |known: &[&'static str], is_settled| {
        let mut computer = bench.facts.computers[0].clone();
        computer.session = Some(2);
        let known = known.iter().map(|name| ("basal", *name));
        computer.offers = Offers::new(known, is_settled);
        let facts = Facts {
            computers: [computer].into(),
            ..Facts::clone(&bench.facts)
        };
        bench.facts = Arc::new(facts);
        // They end with the old session.
        bench.watches.clear();
        bench.asks.clear();
        bench.hears(Event::Facts);
        (bench.page().facts.notes.to_vec(), bench.watches.len())
    };
    let (notes, watches) = offers(&[], false);
    assert!(matches!(notes[..], [Note::NotYetRead { .. }]), "{notes:?}");
    assert_eq!(watches, 0);
    let (notes, _) = offers(&[], true);
    assert!(matches!(notes[..], [Note::NotOffered { .. }]), "{notes:?}");
    // An older one has the list, and neither a pause nor a watch.
    let (notes, watches) = offers(&["flow.overview", "flow.uninstall"], true);
    assert!(matches!(notes[..], [Note::NotYetRead { .. }]), "{notes:?}");
    assert_eq!((watches, bench.asks.len()), (0, 1));
}

/// Two taps on the same automation wait for each other, and those on another one don't.
#[test]
fn a_pause_and_a_resume_never_overtake_each_other() {
    let mut feature = Automations::new(Random::system());
    let bench = Bench::new(whole_list());
    let now = Now {
        steady: 1_000,
        real: 1_000,
    };
    let opening = feature.hears(Event::Opened(7, whole_list()), &bench.facts, now);
    let orders = feature.hears(Event::Facts, &bench.facts, now);
    assert!(orders.is_empty(), "nothing is new: {orders:?}");
    let mut there = There::default();
    let row = json(LISTS[0])["flows"][0].clone();
    there.put(row.clone());
    there.put(with(row, json!({"flow_id": "another"})));
    let watches: Vec<_> = opening
        .iter()
        .filter_map(|order| match order {
            Order::Watch { number, call, .. } if call.operation == "flow.overview_watch" => {
                Some(*number)
            }
            _ => None,
        })
        .collect();
    let [watch] = watches[..] else {
        panic!("expected one overview watch: {opening:?}")
    };
    let orders = feature.hears(
        Event::Frame(watch, bytes(&there.frame())),
        &bench.facts,
        now,
    );
    let Some(Order::Shows(_, page)) = orders.last() else {
        panic!("the list is there: {orders:?}");
    };
    let taps: Vec<_> = cards(&page.lines)
        .iter()
        .map(|card| {
            let press = OnAutomations::Press(card.key.clone(), Action::Pause);
            let orders = feature.hears(Event::Input(7, press), &bench.facts, now);
            let Some(Order::Tap(tap)) = orders.first() else {
                panic!("a tap: {orders:?}");
            };
            let phone_feature::Change::Call { lane, check, .. } = &tap.change else {
                panic!("a call of its own");
            };
            assert_eq!((check, tap.until), (&None, None));
            assert_eq!(*lane, phone_feature::Lane::InTurn(card.key.id.to_string()));
            tap.number
        })
        .collect();
    assert_eq!(taps.len(), 2);
}

/// The templates are read once a minute as long as they don't come, and the page says meanwhile that they can't be read.
#[test]
fn templates_that_are_too_long_are_said_not_to_be_read() {
    let mut bench = Bench::new(View::Templates {
        search: String::new(),
    });
    let watch = bench.watches.pop().expect("the list is watched");
    bench.hears(Event::Frame(watch, bytes(&There::default().frame())));
    assert_eq!(bench.page().facts.empty, Some(rules::Empty::Reading));
    bench.loses_everything_for(600_000);
    let facts = &bench.page().facts;
    assert_eq!(facts.empty, Some(rules::Empty::NotKnown));
    assert!(
        matches!(facts.notes[..], [Note::NoTemplates { .. }]),
        "{:?}",
        facts.notes
    );
    let times = bench.times("flow.templates");
    assert!((9..=12).contains(&times), "{times} readings in ten minutes");
}
