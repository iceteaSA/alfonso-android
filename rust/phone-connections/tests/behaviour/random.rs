//! Three computers with the same ids and names, whose settings, rules, tools and accounts change from elsewhere, with answers that
//! come late or never. After each step the pages show what their computers have said, and nothing has changed that wasn't tapped.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::support::*;

const IDS: [&str; 2] = ["mail", "docs"];
const ACTIONS: [&str; 3] = ["send", "read", "*"];
const EFFECTS: [&str; 3] = ["ask_first", "allow", "block"];

/// The truth about one connection.
#[derive(Clone, Debug)]
struct Truth {
    credential: u32,
    settings: BTreeMap<&'static str, &'static str>,
    /// By their ids.
    rules: BTreeMap<String, Value>,
    /// Each with its revision and its status.
    tools: BTreeMap<String, (u32, &'static str)>,
    asks: bool,
    uses: BTreeSet<u64>,
}

#[derive(Debug)]
struct Studio {
    connections: BTreeMap<&'static str, Truth>,
    digest: u64,
    number: u64,
}

impl Truth {
    fn new(credential: u32) -> Self {
        Self {
            credential,
            settings: BTreeMap::new(),
            rules: BTreeMap::new(),
            tools: BTreeMap::new(),
            asks: true,
            uses: BTreeSet::new(),
        }
    }

    fn row(&self, id: &str) -> Value {
        let waiting = self
            .tools
            .values()
            .filter(|(_, status)| *status == "held")
            .count();
        let more = json!({
            "credential": format!("oauth:{}", self.credential), "ask_for_access": self.asks,
            "tools": {"held": waiting, "usable": self.tools.len() - waiting},
        });
        with(row(id), more)
    }

    fn policies(&self) -> Value {
        let own = |action: &str| self.settings.get(action).copied();
        let others_say = own("*").unwrap_or("ask_first");
        let mut rows: Vec<Value> = (ACTIONS[..2].iter())
            .map(|action| {
                let kinds: &[&str] = if *action == "send" { &["email"] } else { &[] };
                policy(
                    action,
                    own(action),
                    own(action).unwrap_or(others_say),
                    kinds,
                )
            })
            .collect();
        rows.push(others(own("*")));
        policies(&rows, &self.rules.values().cloned().collect::<Vec<_>>())
    }

    fn tool_list(&self) -> Value {
        let rows: Vec<Value> = (self.tools.iter())
            .map(|(name, (revision, status))| tool(name, *revision, status))
            .collect();
        tools(&rows)
    }

    fn uses(&self, params: &Value) -> Value {
        let limit = params["limit"].as_u64().expect("a limit") as usize;
        // Small pages, so that there are holes to fall into.
        let limit = if limit == 5 { 2 } else { 4 };
        let before = params["cursor"].as_u64().unwrap_or(u64::MAX);
        let mut older = self.uses.range(..before).rev().copied();
        let page: Vec<u64> = older.by_ref().take(limit).collect();
        let next = older.next().and(page.last().copied());
        uses(page, next)
    }
}

impl Studio {
    fn new(index: u32) -> Self {
        Self {
            connections: IDS.map(|id| (id, Truth::new(index))).into(),
            digest: 0,
            number: 0,
        }
    }

    fn answer(&self, ask: &Ask) -> Came2 {
        let params = params(&ask.params);
        if ask.operation == "connections.overview" {
            let rows: Vec<Value> = self
                .connections
                .iter()
                .map(|(id, its)| its.row(id))
                .collect();
            return Came2::Body(overview(&format!("d{}", self.digest), &rows));
        }
        let id = params["connection_id"].as_str().expect("an id");
        let Some(its) = self.connections.get(id) else {
            return Came2::Refused("unknown_connection");
        };
        Came2::Body(match ask.operation {
            "policies.list" => its.policies(),
            "connections.tools" => its.tool_list(),
            "audit.list" => its.uses(&params),
            other => panic!("{other} isn't for this computer"),
        })
    }

    /// Does what a call says. The answer is that of the real service.
    fn runs(&mut self, call: &Call) -> Result<Value, (&'static str, Option<Value>)> {
        let params = params(&call.params);
        self.number += 1;
        let number = self.number;
        let Some(its) = self.connections.get_mut(&*call.connection) else {
            return Err(("unknown_connection", None));
        };
        self.digest += 1;
        Ok(match call.operation {
            Operation::SetPolicy => {
                let known = |all: &[&'static str], word: &Value| {
                    *all.iter().find(|its| *word == **its).expect("a known word")
                };
                let effect = known(&EFFECTS, &params["effect"]);
                its.settings
                    .insert(known(&ACTIONS, &params["action"]), effect);
                json!({"outcome": "set"})
            }
            Operation::AddRule => {
                let mut stored = without(params, "connection_id");
                let there = its.rules.iter().find(|(_, rule)| {
                    let same = |name: &str| rule.get(name) == stored.get(name);
                    ["action", "effect", "holder", "target"]
                        .into_iter()
                        .all(same)
                });
                if let Some((id, _)) = there {
                    return Ok(json!({"outcome": "unchanged", "rule_id": id}));
                }
                let id = format!("rule {number}");
                stored = with(stored, json!({"id": id, "title": "A rule"}));
                its.rules.insert(id.clone(), stored);
                json!({"outcome": "added", "rule_id": id})
            }
            Operation::ApproveTools => {
                let wanted: Vec<(String, String)> =
                    (params["tools"].as_array().expect("tools").iter())
                        .map(|tool| {
                            let word = |name: &str| tool[name].as_str().expect("a text").to_owned();
                            (word("name"), word("revision"))
                        })
                        .collect();
                for (name, revision) in &wanted {
                    match its.tools.get(name) {
                        None => return Err(("unknown_tool", None)),
                        Some((now, _)) if format!("sha256:{name}{now}") != *revision => {
                            return Err(("tool_revision_changed", Some(json!({ "tool": name }))));
                        }
                        Some(_) => {}
                    }
                }
                for (name, _) in &wanted {
                    its.tools.get_mut(name).expect("a tool").1 = "active";
                }
                json!({"outcome": "approved", "tools": []})
            }
            Operation::SetTool => {
                let name = params["tool"].as_str().expect("a name");
                let is_off = params["off"] == true;
                let Some((revision, status)) = its.tools.get_mut(name) else {
                    return Err(("unknown_tool", None));
                };
                if !is_off && params["revision"] != format!("sha256:{name}{revision}") {
                    return Err(("tool_revision_changed", None));
                }
                *status = if is_off { "off" } else { "active" };
                json!({"outcome": "updated", "tool": name})
            }
            Operation::AskForAccess => {
                its.asks = params["on"] == true;
                json!({"connection_id": &*call.connection, "ask_for_access": its.asks})
            }
        })
    }
}

/// How something comes back.
#[derive(Clone, Debug)]
enum Came2 {
    Body(Value),
    Refused(&'static str),
    Nothing,
}

/// A change that the person has tapped.
#[derive(Clone, Debug)]
struct Tapped {
    /// Whose sign-in stood on the screen.
    credential: u32,
    operation: Operation,
    /// What the parameters have to be.
    params: Value,
}

struct World {
    bench: Bench,
    studios: Vec<Studio>,
    /// The answers that are on their way, each made when the question arrived.
    answers: Vec<(Ask, Came2)>,
    calls: Vec<Call>,
    /// What stood on the last answer about the list that the phone has taken, for each computer.
    told: BTreeMap<usize, (u64, Option<Value>)>,
    /// The newest answer that counts for each part of the open page.
    told_parts: BTreeMap<&'static str, Value>,
    /// The newest question about each part.
    asked_parts: BTreeMap<&'static str, AskId>,
    /// By their computer and connection. Only one can be under way for each.
    tapped: BTreeMap<(usize, String), Tapped>,
    gone_out: usize,
    taps: usize,
    /// The uses on the page, since it was opened.
    shown_uses: BTreeSet<u64>,
    /// The tools that waited when the page of the tools was opened, or that the person has chosen since.
    seen_tools: Option<HashSet<ToolKey>>,
    /// Which page was in front last.
    last_page: Option<Front>,
    front: Option<Front>,
    watches: BTreeMap<usize, WatchId>,
    seen_ends: BTreeSet<&'static str>,
}

fn index_of(key: &ComputerKey) -> usize {
    NAMES
        .iter()
        .position(|name| key.as_str().ends_with(name))
        .expect("one of three")
}

fn credential(row: &Value) -> u32 {
    let word = row["credential"].as_str().expect("a credential");
    word.trim_start_matches("oauth:").parse().expect("a number")
}

impl World {
    fn new() -> Self {
        Self {
            bench: Bench::new(3),
            studios: (0..3).map(Studio::new).collect(),
            answers: Vec::new(),
            calls: Vec::new(),
            told: BTreeMap::new(),
            told_parts: BTreeMap::new(),
            asked_parts: BTreeMap::new(),
            tapped: BTreeMap::new(),
            gone_out: 0,
            taps: 0,
            shown_uses: BTreeSet::new(),
            seen_tools: None,
            last_page: None,
            front: None,
            watches: BTreeMap::new(),
            seen_ends: BTreeSet::new(),
        }
    }

    fn does(&mut self, event: Event<'_>, random: &mut Random) {
        let is_front = matches!(event, Event::Front(_));
        self.bench.does(event);
        for order in std::mem::take(&mut self.bench.orders) {
            match order {
                Order::Ask(ask) => {
                    let is_look = ask.operation == "connections.overview";
                    assert!(
                        self.front.is_some() || is_front || is_look && !self.tapped.is_empty(),
                        "nothing is read for nobody: {ask:?}"
                    );
                    if !is_look {
                        self.asked_parts.insert(ask.operation, ask.id);
                    }
                    let came = match random.below(12) {
                        0 => Came2::Nothing,
                        _ => self.studios[index_of(&ask.computer)].answer(&ask),
                    };
                    self.answers.push((ask, came));
                }
                Order::Change(call) => self.goes_out(call),
                Order::Prepare(_)
                | Order::Forget(_)
                | Order::Sign(..)
                | Order::SignByTap { .. }
                | Order::EndSign(_)
                | Order::Wait(_)
                | Order::Publish(_) => panic!("these computers are too old for that"),
                Order::Remove { .. } | Order::OpenCard { .. } => panic!("nobody has tapped that"),
                Order::Watch {
                    id,
                    computer,
                    params: its,
                    ..
                } => {
                    let at = index_of(&computer);
                    assert!(self.front.is_some() || is_front);
                    let (_, told) = &self.told[&at];
                    assert_eq!(
                        params(&its)["digest"],
                        told.as_ref().expect("a list")["digest"]
                    );
                    assert!(
                        self.watches.insert(at, id).is_none(),
                        "one for each computer"
                    );
                }
                Order::Unwatch(id) => self.watches.retain(|_, its| *its != id),
                Order::Record { unexpected, .. } => panic!("{unexpected}"),
            }
        }
    }

    /// A change leaves the phone: it's the one that was tapped, once, and the last list says that the sign-in is the same.
    fn goes_out(&mut self, call: Call) {
        self.gone_out += 1;
        assert!(self.gone_out <= self.taps, "nothing goes twice: {call:?}");
        let place = (index_of(&call.computer), call.connection.to_string());
        let tapped = self.tapped.remove(&place).expect("somebody has tapped");
        assert_eq!(call.operation, tapped.operation);
        assert_eq!(params(&call.params), tapped.params);
        let (_, told) = &self.told[&place.0];
        let rows = told.as_ref().expect("a list")["connections"]
            .as_array()
            .expect("rows");
        let row = rows
            .iter()
            .find(|row| row["connection_id"] == *call.connection);
        assert_eq!(
            credential(row.expect("it's there")),
            tapped.credential,
            "{call:?}"
        );
        self.calls.push(call);
    }

    /// An answer reaches the phone, not always in the order of the questions.
    fn delivers(&mut self, random: &mut Random) {
        if self.answers.is_empty() {
            return;
        }
        let at = if random.once_in(4) {
            random.below(self.answers.len())
        } else {
            0
        };
        let (ask, came) = self.answers.remove(at);
        let computer = index_of(&ask.computer);
        if ask.operation == "connections.overview" {
            let number = self.number(&ask);
            let is_newer = self
                .told
                .get(&computer)
                .is_none_or(|(before, _)| *before < number);
            if is_newer {
                let told = match &came {
                    Came2::Body(body) => Some(body.clone()),
                    _ => None,
                };
                if told.is_none() && self.open_on() == Some(computer) {
                    self.told_parts.clear();
                }
                self.told.insert(computer, (number, told));
            }
        } else if self.asked_parts.get(ask.operation) == Some(&ask.id)
            && self
                .bench
                .all
                .connection()
                .is_some_and(|page| page.standing == Standing::Here)
        {
            match &came {
                Came2::Body(body) => {
                    self.told_parts.insert(ask.operation, body.clone());
                }
                _ => {
                    self.told_parts.remove(ask.operation);
                }
            }
        }
        let text;
        let came = match &came {
            Came2::Body(body) => {
                text = body.to_string();
                Came::Answer(text.as_bytes())
            }
            Came2::Refused(code) => Came::Refused(code),
            Came2::Nothing => Came::NoAnswer,
        };
        self.does(Event::Heard(ask.id, came), random);
    }

    /// The questions are numbered in the order in which they were asked.
    fn number(&self, ask: &Ask) -> u64 {
        let text = format!("{:?}", ask.id);
        text.trim_matches(|one: char| !one.is_ascii_digit())
            .parse()
            .expect("a number")
    }

    /// A change arrives, runs or doesn't, and its end comes back or gets lost.
    fn ends_a_call(&mut self, random: &mut Random) {
        if self.calls.is_empty() {
            return;
        }
        let call = self.calls.remove(random.below(self.calls.len()));
        let studio = &mut self.studios[index_of(&call.computer)];
        if call.operation == Operation::ApproveTools && random.once_in(3) {
            // The server lists a new form of a tool while the computer asks who is there.
            studio.number += 1;
            studio.digest += 1;
            let revision = studio.number as u32;
            let its = studio.connections.get_mut(&*call.connection);
            for (_, tool) in its.into_iter().flat_map(|its| &mut its.tools) {
                *tool = (revision, "held");
            }
        }
        let fate = random.below(10);
        let text;
        let detail_text;
        let end = match fate {
            0 => End::NotSent,
            1 if call.may_ask_the_person => End::Answer(br#"{"outcome":"declined"}"#),
            2 => End::NotKnown,
            3 => {
                // It ran, and nobody heard of it.
                let _ = studio.runs(&call);
                End::NotKnown
            }
            _ => match studio.runs(&call) {
                Ok(body) => {
                    text = body.to_string();
                    End::Answer(text.as_bytes())
                }
                Err((code, detail)) => {
                    detail_text = detail.map(|detail| detail.to_string());
                    let detail = detail_text.as_ref().map(String::as_bytes);
                    End::Refused {
                        code,
                        detail,
                        message: None,
                    }
                }
            },
        };
        self.does(Event::Ended(call.id, end), random);
    }

    fn open_on(&self) -> Option<usize> {
        self.bench
            .all
            .connection()
            .map(|page| index_of(&page.key.computer))
    }

    /// Something happens at a computer, by another device or by itself.
    fn meddles(&mut self, random: &mut Random) {
        let at = random.below(3);
        let studio = &mut self.studios[at];
        studio.number += 1;
        let number = studio.number;
        let id = *random.one_of(&IDS);
        let Some(its) = studio.connections.get_mut(id) else {
            let truth = Truth::new(100 + number as u32);
            studio.connections.insert(id, truth);
            studio.digest += 1;
            return;
        };
        match random.below(12) {
            0 | 1 => {
                its.settings
                    .insert(random.one_of(&ACTIONS), random.one_of(&EFFECTS));
            }
            2 => {
                let word = format!("other {number}");
                let effect = *random.one_of(&["allow", "deny"]);
                its.rules
                    .insert(word.clone(), rule(&word, effect, "meddler@x.test"));
            }
            3 => {
                its.rules.pop_first();
            }
            4..=6 => {
                // The numbers count the uses of all connections, so there are holes in them.
                let mut last = its.uses.last().copied().unwrap_or_default();
                for _ in 0..=random.below(5) {
                    last += 1 + random.below(3) as u64;
                    its.uses.insert(last);
                }
            }
            7 | 8 => {
                let name = format!("tool{}", random.below(4));
                let revision = number as u32;
                its.tools
                    .insert(name, (revision, random.one_of(&["held", "active", "off"])));
                studio.digest += 1;
            }
            9 => {
                its.asks = !its.asks;
                studio.digest += 1;
            }
            10 if random.once_in(3) => {
                *its = Truth::new(100 + number as u32);
                studio.digest += 1;
            }
            11 if random.once_in(4) => {
                studio.connections.remove(id);
                studio.digest += 1;
            }
            _ => {}
        }
    }

    fn notices(&mut self, random: &mut Random) {
        let Some((at, id)) = self.watches.iter().map(|(at, id)| (*at, *id)).nth(0) else {
            return;
        };
        if random.once_in(5) {
            self.watches.remove(&at);
            let end = *random.one_of(&[WatchEnd::Lost, WatchEnd::Refused]);
            return self.does(Event::WatchEnded(id, end), random);
        }
        let body = json!({"digest": format!("d{}", self.studios[at].digest)}).to_string();
        self.does(Event::Notice(id, body.as_bytes()), random);
    }

    fn goes_to(&mut self, front: Option<Front>, random: &mut Random) {
        self.front = front;
        if let Some(front) = front
            && self.last_page.replace(front) != Some(front)
            && front == Front::Tools
        {
            // The person comes from another page, and reads the whole list.
            self.seen_tools = None;
        }
        self.does(Event::Front(front), random);
    }

    fn moves_around(&mut self, random: &mut Random) {
        let is_open = self.bench.all.connection().is_some();
        match random.below(8) {
            0 => self.goes_to(None, random),
            1 => {
                self.closes(random);
                self.goes_to(Some(Front::List), random);
            }
            2 | 3 if is_open => self.goes_to(Some(Front::Connection), random),
            4 if is_open => self.goes_to(Some(Front::Tools), random),
            5 if is_open => self.goes_to(Some(Front::History), random),
            _ => {
                let rows = self.bench.all.list(phone_causes::Language::English).rows;
                if rows.is_empty() {
                    return;
                }
                let row = random.one_of(&rows).clone();
                self.closes(random);
                let seen = Some(row.seen);
                self.does(Event::Open { key: row.key, seen }, random);
                self.goes_to(Some(Front::Connection), random);
            }
        }
    }

    fn closes(&mut self, random: &mut Random) {
        self.front = None;
        self.told_parts.clear();
        self.asked_parts.clear();
        self.shown_uses.clear();
        self.seen_tools = None;
        self.last_page = None;
        self.does(Event::Close, random);
    }

    /// The person taps something on the open page.
    fn taps(&mut self, random: &mut Random) {
        let Some(page) = self.bench.all.connection().filter(|page| page.can_change) else {
            return;
        };
        if self.front.is_none() {
            return;
        }
        let computer = index_of(&page.key.computer);
        let id = page.key.id.to_string();
        // Nothing can be changed before the list has said whose it is.
        let (_, told) = &self.told[&computer];
        let rows = told.as_ref().expect("a list")["connections"]
            .as_array()
            .expect("rows");
        let row = rows
            .iter()
            .find(|row| row["connection_id"] == id)
            .expect("its row")
            .clone();
        let will = |operation, params: Value| Tapped {
            credential: credential(&row),
            operation,
            params: with(json!({ "connection_id": id }), params),
        };
        let (tapped, events) = match random.below(5) {
            0 => {
                let Some(list) = page.policies.content() else {
                    return;
                };
                let row = random.one_of(&list.settings).clone();
                let choice = *random.one_of(&row.choices);
                if choice.is_set {
                    return;
                }
                let action = row.action.expect("an action");
                let word = match choice.effect {
                    Effect::AskFirst => "ask_first",
                    Effect::Allow => "allow",
                    Effect::Block => "block",
                };
                let tapped = will(
                    Operation::SetPolicy,
                    json!({"action": &*action, "effect": word}),
                );
                let event = Event::Set {
                    action,
                    stamp: row.stamp,
                    effect: choice.effect,
                };
                (tapped, vec![event])
            }
            1 => {
                if page.policies.content().is_none() {
                    return;
                }
                let to = format!("x{}@x.test", random.below(3));
                let holder = Edit::AnyFonso;
                self.does(Event::StartRule, random);
                self.does(Event::Draft(holder), random);
                self.does(Event::Draft(Edit::Text(to.clone())), random);
                let draft = self.bench.draft();
                assert!(draft.can_add);
                let target = json!({"kind": "email", "scope": "exact", "value": to});
                let tapped = will(
                    Operation::AddRule,
                    json!({"action": "send", "effect": "allow", "holder": {"kind": "any_local"}, "target": target}),
                );
                (tapped, vec![Event::AddRule(draft.stamp)])
            }
            2 => {
                let Some(asks) = page.facts.and_then(|facts| facts.ask_for_access) else {
                    return;
                };
                let tapped = will(Operation::AskForAccess, json!({ "on": !asks }));
                (tapped, vec![Event::AskForAccess(!asks)])
            }
            3 if self.front == Some(Front::Tools) => {
                let tools = self.bench.all.tools().expect("an open connection").tools;
                let Some(tools) = tools.content() else {
                    return;
                };
                let batch: Vec<Value> = (tools.waiting.iter())
                    .filter(|row| matches!(row.standing, ToolStanding::Waits { chosen: true, .. }))
                    .map(|row| row.key.as_ref().expect("a key"))
                    .map(|key| json!({"name": &*key.name, "revision": &*key.revision}))
                    .collect();
                if batch.is_empty() {
                    return;
                }
                let tapped = will(Operation::ApproveTools, json!({ "tools": batch }));
                (tapped, vec![Event::Approve(tools.approve.stamp)])
            }
            4 if self.front == Some(Front::Tools) => {
                let tools = self.bench.all.tools().expect("an open connection").tools;
                let others = tools
                    .content()
                    .map(|tools| tools.others.clone())
                    .unwrap_or_default();
                if others.is_empty() {
                    return;
                }
                let row = random.one_of(&others);
                let key = row.key.clone().expect("a key");
                let on = row.switch == Some(ToolSwitch::On);
                let params = if on {
                    json!({"tool": &*key.name, "off": false, "revision": &*key.revision})
                } else {
                    json!({"tool": &*key.name, "off": true})
                };
                (
                    will(Operation::SetTool, params),
                    vec![Event::SwitchTool(key, on)],
                )
            }
            _ => return,
        };
        self.taps += 1;
        self.tapped.insert((computer, id.clone()), tapped);
        for event in events {
            self.does(event, random);
        }
    }

    fn chooses(&mut self, random: &mut Random) {
        let Some(tools) = self.bench.all.tools() else {
            return;
        };
        let waiting = tools
            .tools
            .content()
            .map(|tools| tools.waiting.clone())
            .unwrap_or_default();
        if waiting.is_empty() || self.front != Some(Front::Tools) {
            return;
        }
        let key = random.one_of(&waiting).key.clone().expect("a key");
        let is_chosen = random.once_in(2);
        if is_chosen {
            self.seen_tools.get_or_insert_default().insert(key.clone());
        }
        self.does(Event::Choose(key, is_chosen), random);
    }

    fn reads_on(&mut self, random: &mut Random) {
        let Some(page) = self.bench.all.history() else {
            return;
        };
        let places: Vec<Option<UseId>> = (page.items.iter())
            .filter_map(|item| match item {
                HistoryItem::More { after, .. } => Some(*after),
                HistoryItem::Use(_) => None,
            })
            .collect();
        if self.front == Some(Front::History) && !places.is_empty() {
            let place = *random.one_of(&places);
            self.does(Event::MoreUses(place), random);
        }
    }

    /// The rules that hold at every moment.
    fn check(&mut self) {
        self.check_list();
        let Some(page) = self.bench.all.connection() else {
            return;
        };
        let at = index_of(&page.key.computer);
        let id = page.key.id.to_string();
        if let Some(change) = &page.change {
            self.seen_ends.insert(match change.state {
                ChangeState::Saving { .. } => "saving",
                ChangeState::Checking => "checking",
                ChangeState::Saved => "saved",
                ChangeState::SavedNotShown => "saved, not shown",
                ChangeState::WasThere => "was there",
                ChangeState::NotVerified => "not verified",
                ChangeState::NotSent => "not sent",
                ChangeState::Refused(_) => "refused",
                ChangeState::NotKnown => "not known",
            });
        }
        match page.standing {
            Standing::Here => {}
            Standing::Gone => {
                self.seen_ends.insert("gone");
                assert!(!page.can_change && page.uses.is_empty());
                self.shown_uses.clear();
                return;
            }
            _ => {
                assert!(!page.can_change);
                assert!(
                    page.policies.content().is_none(),
                    "nothing old looks allowed"
                );
                return self.check_uses(at, &id);
            }
        }
        if let Some(list) = page.policies.content() {
            let told = &self.told_parts["policies.list"];
            self.check_policies(list, told);
        }
        self.check_uses(at, &id);
        self.check_tools();
    }

    fn check_list(&self) {
        let page = self.bench.all.list(phone_causes::Language::English);
        let mut shown = page.rows.iter();
        for (at, (_, told)) in &self.told {
            let Some(told) = told else {
                let is_said = |note: &Note| matches!(note, Note::NotAnswering { computer } if computer.key == key(*at));
                assert!(page.notes.iter().any(is_said));
                continue;
            };
            for row in told["connections"].as_array().expect("rows") {
                // One that the computer has disowned since then is gone already.
                let is_it = |shown: &&ListRow| {
                    shown.key.computer == key(*at) && row["connection_id"] == *shown.key.id
                };
                let mut rest = shown.clone();
                if let Some(its) = rest.next().filter(is_it) {
                    assert_eq!(row["tools"]["held"], its.waiting_tools);
                    shown = rest;
                }
            }
        }
        assert_eq!(shown.next(), None, "a row that no computer has");
    }

    fn check_policies(&self, list: &Policies, told: &Value) {
        let rows = told["policies"].as_array().expect("rows");
        assert_eq!(list.settings.len(), rows.len());
        for (shown, told) in list.settings.iter().zip(rows) {
            assert_eq!(told["action"], *shown.action.as_deref().expect("an action"));
            let word = match shown.now {
                SettingNow::Is(Effect::AskFirst) => "ask_first",
                SettingNow::Is(Effect::Allow) => "allow",
                SettingNow::Is(Effect::Block) => "block",
                SettingNow::Default => "default",
                other => panic!("{other:?}"),
            };
            let said = match told["action"] == "*" {
                true => told["setting"].as_str().unwrap_or("default"),
                false => told["in_force"].as_str().expect("a word"),
            };
            assert_eq!(word, said);
        }
        let rules = told["rules"].as_array().expect("rules");
        assert_eq!(list.rules.len(), rules.len());
        for (shown, told) in list.rules.iter().zip(rules) {
            assert_eq!(told["id"], *shown.id);
            let effect = if told["effect"] == "allow" {
                RuleEffect::Allow
            } else {
                RuleEffect::Deny
            };
            assert_eq!(shown.effect, Some(effect));
        }
    }

    /// No use twice, none that never was, none missing between two that stand side by side, and none that was there is gone.
    fn check_uses(&mut self, at: usize, id: &str) {
        let items = self.bench.history();
        let shown: Vec<u64> = items.iter().flatten().copied().collect();
        assert!(shown.is_sorted_by(|one, next| one > next), "{shown:?}");
        let shown_set: BTreeSet<u64> = shown.iter().copied().collect();
        assert!(
            self.shown_uses.is_subset(&shown_set),
            "{:?} {shown:?}",
            self.shown_uses
        );
        self.shown_uses = shown_set;
        let page = self.bench.page();
        let five: Vec<u64> = page.uses.iter().map(|one| one.id.0).collect();
        assert!(shown.starts_with(&five));
        // Another sign-in under this id has uses of its own, and the page doesn't know yet that it's over.
        let truth = self.studios[at].connections.get(id);
        let Some(truth) = truth.filter(|truth| self.is_still(at, id, truth.credential)) else {
            return;
        };
        for pair in items.windows(2) {
            if let [Some(newer), Some(older)] = pair {
                let between = truth.uses.range(older + 1..*newer).next();
                assert_eq!(between, None, "one is missing: {items:?}");
            }
        }
    }

    /// The sign-in on the page is the one that is there now.
    fn is_still(&self, at: usize, id: &str, now: u32) -> bool {
        let told = self.told.get(&at).and_then(|(_, told)| told.as_ref());
        let rows = told.and_then(|told| told["connections"].as_array());
        let row = rows
            .into_iter()
            .flatten()
            .find(|row| row["connection_id"] == id);
        row.is_some_and(|row| credential(row) == now)
    }

    fn check_tools(&mut self) {
        let tools = self.bench.all.tools().expect("an open connection").tools;
        let Some(tools) = tools.content() else {
            return;
        };
        let told = self.told_parts["connections.tools"]["tools"]
            .as_array()
            .expect("tools");
        assert_eq!(tools.waiting.len() + tools.others.len(), told.len());
        let mut chosen = 0;
        let waiting: HashSet<ToolKey> = tools
            .waiting
            .iter()
            .filter_map(|row| row.key.clone())
            .collect();
        let seen = self.seen_tools.get_or_insert(waiting);
        for row in &tools.waiting {
            let key = row.key.as_ref().expect("a key");
            let is_told = told.iter().any(|told| {
                told["name"] == *key.name
                    && told["revision"] == *key.revision
                    && told["status"] == "held"
            });
            assert!(is_told, "{row:?}");
            if let ToolStanding::Waits { chosen: true, .. } = row.standing {
                chosen += 1;
                assert!(
                    seen.contains(key),
                    "it was never chosen by a person: {key:?}"
                );
            }
        }
        assert_eq!((tools.approve.chosen, tools.approve.goes), (chosen, chosen));
    }

    /// Everything arrives, and the page is pulled once more.
    fn comes_to_rest(&mut self, random: &mut Random) {
        let mut steps = 0;
        for _ in 0..2 {
            while !self.answers.is_empty() || !self.calls.is_empty() {
                for (ask, came) in &mut self.answers {
                    // The network is good now.
                    if matches!(came, Came2::Nothing) {
                        *came = self.studios[index_of(&ask.computer)].answer(ask);
                    }
                }
                self.delivers(random);
                self.ends_a_call(random);
                self.check();
                steps += 1;
                assert!(steps < 1_000, "it never ends");
            }
            self.does(Event::Pull, random);
        }
        while !self.answers.is_empty() {
            for (ask, came) in &mut self.answers {
                *came = self.studios[index_of(&ask.computer)].answer(ask);
            }
            self.delivers(random);
        }
        self.check();
        let Some(page) = self.bench.all.connection() else {
            return;
        };
        if self.front.is_none() || page.standing != Standing::Here {
            return;
        }
        let at = index_of(&page.key.computer);
        let truth = &self.studios[at].connections[&*page.key.id];
        assert!(page.change.is_none_or(|change| !change.state.is_open()));
        if self.front == Some(Front::Connection) {
            self.check_policies(
                page.policies.content().expect("they're read"),
                &truth.policies(),
            );
        }
    }
}

#[test]
fn whatever_happens_the_pages_say_what_their_computers_say() {
    let mut ends = BTreeSet::new();
    let mut gone_out = 0;
    cases(1_000, |random| {
        let mut world = World::new();
        world.goes_to(Some(Front::List), random);
        for _ in 0..120 {
            match random.below(20) {
                0..=7 => world.delivers(random),
                8..=10 => world.ends_a_call(random),
                11 | 12 => world.meddles(random),
                13 => world.moves_around(random),
                14 | 15 => world.taps(random),
                16 => world.chooses(random),
                17 => world.reads_on(random),
                18 => world.notices(random),
                _ if world.front.is_some() => world.does(Event::Pull, random),
                _ => {}
            }
            world.check();
        }
        world.comes_to_rest(random);
        gone_out += world.gone_out;
        ends.extend(world.seen_ends);
    });
    // The world is only worth something if everything happens in it.
    let all = [
        "checking",
        "gone",
        "not known",
        "not sent",
        "not verified",
        "refused",
        "saved",
        "saved, not shown",
        "saving",
        "was there",
    ];
    assert_eq!(ends.into_iter().collect::<Vec<_>>(), all);
    assert!(gone_out > 1_000, "{gone_out}");
}
