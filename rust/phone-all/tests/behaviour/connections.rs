//! The connections of the plugins, in the toy world and by hand. The computers answer in the form of the recorded samples: each row is one
//! of theirs with other names and states.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use phone_all::{Connections, ConnectionsAt, ConnectionsPage, OnConnections, OpenConnection};
use phone_connections::{
    ConnectionKey, Edit, Effect, HistoryItem, ListRow, Missing, Note, Part, Reach as Reaches,
    Removal, RuleAction, RuleEffect, RuleRow, Seen, SettingFrom, SettingName, SettingNow,
    SettingRow, Standing, TargetKind, TheirWords, ToolRow, ToolStanding, ToolSwitch, UseId, UseRow,
    Who,
};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Change, Computer, ComputerKey, Event, Facts, Failure, Feature, GoTo, LONGEST_CHECK, Lane,
    Millis, Now, Number, Offers, Order, Portrait, PortraitSize, Random, Reach, Removable,
    ServiceRules, TapEnd, Whose,
};
use phone_wire::services::{MCP_STDIO_ADAPTER, PLEXUS};
use serde_json::{Value, json};

use crate::by_hand::{NOW, PAGE, Phone, computer, differences, facts, fonso, key, later};

const RULES: &str =
    include_str!("../../../phone-connections/fixtures/person-action-rules-v1.12/app-ops.json");
const TOOLS: &str =
    include_str!("../../../phone-connections/fixtures/connections-app-v1.25/phone-tools-held.json");
const LIST: &str =
    include_str!("../../../phone-connections/fixtures/connections-app-v1.25/phone-overview.json");
const PROBLEMS: &str = include_str!(
    "../../../phone-connections/fixtures/connections-app-v1.25/overview-problems.json"
);
const ASKS: &str = include_str!(
    "../../../phone-connections/fixtures/plugin-more-access-v1.2/overview-open-request.json"
);

const OVERVIEW: &str = "connections.overview";

/// The connections that a computer can have. The second one leads to a server on the computer itself.
const IDS: [&str; 2] = ["mail", "notes"];
/// The actions of the sample.
const ACTIONS: [&str; 4] = ["inspect", "navigate", "send", "*"];
const EFFECTS: [&str; 3] = ["ask_first", "allow", "block"];
const TOOL_NAMES: [&str; 3] = ["remove", "search", "write"];

fn sample(text: &str) -> Value {
    serde_json::from_str(text).expect("it's JSON")
}

fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    members.extend(more.as_object().expect("an object").clone());
    value
}

/// The recorded rows of which the computers here make theirs.
struct Samples {
    row: Value,
    problem: Value,
    policies: Vec<Value>,
    rule: Value,
    entry: Value,
    tools: Vec<Value>,
    /// The answers to the changes that have a sample.
    ops: Value,
}

impl Samples {
    fn new() -> Self {
        let ops = sample(RULES);
        let policies = &ops["policies_list"]["reply"]["body"];
        let list = |value: &Value| value.as_array().expect("a list").clone();
        let problems = sample(PROBLEMS);
        let its_problem = list(&problems["connections"]);
        let its_problem = its_problem.iter().find_map(|row| row.get("problem"));
        Self {
            row: sample(LIST)["reply"]["body"]["connections"][0].clone(),
            problem: its_problem.expect("one has a problem").clone(),
            policies: list(&policies["policies"]),
            rule: policies["rules"][0].clone(),
            entry: ops["audit_list"]["reply"]["body"]["entries"][0].clone(),
            tools: list(&sample(TOOLS)["reply"]["body"]["tools"]),
            ops,
        }
    }

    fn policy(&self, action: &str) -> &Value {
        let mut all = self.policies.iter();
        all.find(|row| row["action"] == action)
            .expect("an action of the sample")
    }

    /// The title of an action, as it stands on the page.
    fn title(&self, action: &str) -> &str {
        self.policy(action)["title"].as_str().expect("a title")
    }

    fn answer(&self, op: &str) -> Said {
        said(&self.ops[op]["reply"]["body"])
    }
}

fn said(body: &Value) -> Said {
    Said::Body(body.to_string().into())
}

/// What is so about one connection.
#[derive(Clone)]
struct Truth {
    /// Whose sign-in it is. Each number comes once.
    account: u32,
    is_working: bool,
    settings: BTreeMap<&'static str, &'static str>,
    /// By their ids: what `rules.add` has brought.
    rules: BTreeMap<String, Value>,
    /// Each with its revision and its status.
    tools: BTreeMap<&'static str, (u32, &'static str)>,
    asks: bool,
    /// The number of each use, and the Fonso.
    uses: BTreeMap<u64, usize>,
}

impl Truth {
    fn count(&self, status: &str) -> usize {
        let tools = self.tools.values();
        tools.filter(|(_, its)| *its == status).count()
    }

    fn row(&self, id: &str, samples: &Samples) -> Value {
        let row = with(
            samples.row.clone(),
            json!({
                "connection_id": id, "app_key": format!("ck__{id}"), "name": format!("The {id}"),
                "account": format!("account {}", self.account), "credential": format!("oauth:{id}:{}", self.account),
                "state": if self.is_working { "active" } else { "degraded" }, "ask_for_access": self.asks,
                "tools": {"held": self.count("held"), "usable": self.count("active")},
            }),
        );
        let row = match self.is_working {
            true => row,
            false => with(row, json!({"problem": samples.problem})),
        };
        match id {
            "notes" => with(row, json!({"kind": "local", "server": "notes"})),
            _ => row,
        }
    }

    fn own(&self, action: &str) -> Option<&'static str> {
        self.settings.get(action).copied()
    }

    fn policies(&self, samples: &Samples) -> Value {
        let row = |action: &&str| {
            let policy = samples.policy(action);
            let own = self.own(action);
            let default = policy["default"].as_str();
            let in_force = match *action {
                "*" => None,
                _ => own.or(self.own("*")).or(default),
            };
            with(
                policy.clone(),
                json!({"setting": own, "in_force": in_force}),
            )
        };
        let rules = self.rules.iter().map(|(id, rule)| {
            let row = with(samples.rule.clone(), rule.clone());
            let row = with(row, json!({"id": id, "title": samples.title(rule["action"].as_str().expect("an action"))}));
            let row = match rule.get("target") {
                Some(_) => row,
                None => without(row, "target"),
            };
            match self.stopped(rule) {
                Some(by) => with(row, json!({"stopped_by": by})),
                None => row,
            }
        });
        json!({"policies": ACTIONS.iter().map(row).collect::<Vec<_>>(), "rules": rules.collect::<Vec<_>>()})
    }

    /// The "no" for everybody about just the same thing.
    fn stopped(&self, rule: &Value) -> Option<&String> {
        let covers = |no: &Value| {
            no["effect"] == "deny"
                && no["holder"]["kind"] == "any_local"
                && no["action"] == rule["action"]
                && no.get("target") == rule.get("target")
        };
        let mut all = self.rules.iter().filter(|_| rule["effect"] == "allow");
        all.find(|(_, no)| covers(no)).map(|(id, _)| id)
    }

    fn tool_list(&self, samples: &Samples) -> Value {
        let row = |(name, (revision, status)): (&&str, &(u32, &str))| {
            let known = samples.tools.iter().find(|its| its["name"] == **name);
            let row = without(known.unwrap_or(&samples.tools[1]).clone(), "held_reason");
            let row = with(
                row,
                json!({"name": name, "title": format!("The tool {name}"), "revision": revision_of(name, *revision), "status": status}),
            );
            match *status {
                "held" => with(row, json!({"held_reason": "new_tool_requires_approval"})),
                _ => row,
            }
        };
        json!({"listing": "listed", "tools": self.tools.iter().map(row).collect::<Vec<_>>()})
    }

    /// The first pages are small, so that there are places at which more is to be read.
    fn uses(&self, params: &Value, samples: &Samples) -> Value {
        let limit = params["limit"].as_u64().expect("a limit").min(6) as usize;
        let before = params["cursor"].as_u64().unwrap_or(u64::MAX);
        let mut older = self.uses.range(..before).rev();
        let page: Vec<_> = older.by_ref().take(limit).collect();
        let next = older.next().and(page.last().map(|(id, _)| **id));
        let entry = |(id, fonso): &(&u64, &usize)| {
            let holder = json!({"kind": "agent", "agent_id": format!("fonso-{fonso}")});
            with(
                samples.entry.clone(),
                json!({"journal_id": id, "holder": holder}),
            )
        };
        json!({"entries": page.iter().map(entry).collect::<Vec<_>>(), "next_cursor": next})
    }
}

fn without(mut value: Value, name: &str) -> Value {
    value.as_object_mut().expect("an object").remove(name);
    value
}

fn revision_of(name: &str, revision: u32) -> String {
    format!("sha256:{name}-{revision}")
}

/// Older computers don't let a phone watch their list.
fn has_no_watch(computer: &ComputerKey) -> bool {
    computer.as_str().ends_with('2')
}

/// No answer comes later than this. Android can stop the app for ten minutes, and what has come meanwhile waits.
const ANSWERS_TAKE: Millis = 700_000;

/// What a tap has to lead to: the computer, the operation and its parameters.
type Tapped = (ComputerKey, &'static str, Value);

/// How often the lives of this test have got to what matters. A page that says that nothing can be read would keep every promise, too.
#[derive(Default)]
struct Reached {
    counts: [AtomicUsize; COUNTED.len()],
}

/// Each with how often it has to happen at least.
const COUNTED: [(&str, usize); 16] = [
    ("a list was right", 15),
    ("a connection was right", 15),
    ("its tools were right", 15),
    ("its history was right", 15),
    ("a draft was right", 15),
    ("a sheet with a use was right", 15),
    ("a connection was gone", 15),
    ("a problem stood on the page", 15),
    ("policies.set", 15),
    ("rules.add", 15),
    ("connections.tools.approve", 15),
    ("connections.tools.set", 15),
    ("connections.ask_for_access.set", 15),
    ("a rule was removed", 15),
    ("a new rule was stopped by another one", 1),
    ("a tap arrived after its page was closed", 1),
];

impl Reached {
    fn count(&self, what: &str) {
        let at = COUNTED.iter().position(|(its, _)| *its == what);
        self.counts[at.expect("it's counted")].fetch_add(1, Ordering::Relaxed);
    }
}

struct Computers {
    samples: Arc<Samples>,
    connections: BTreeMap<ComputerKey, BTreeMap<&'static str, Truth>>,
    digests: BTreeMap<ComputerKey, u64>,
    last: u32,
    /// What the person has tapped and hasn't arrived yet.
    tapped: Vec<Tapped>,
    /// The rows that the person has seen last.
    rows: RefCell<Vec<(ConnectionKey, Seen)>>,
    now: Millis,
    opened_at: Millis,
    /// When a connection was removed, came back or got another sign-in last. An answer from before that can still arrive long afterwards.
    changed_hands_at: Millis,
    is_open: Cell<bool>,
    is_wrong: RefCell<Option<String>>,
    reached: Arc<Reached>,
}

impl Computers {
    fn new(dice: &mut Dice, samples: &Arc<Samples>, reached: &Arc<Reached>) -> Self {
        let mut computers = Self {
            samples: samples.clone(),
            connections: BTreeMap::new(),
            digests: BTreeMap::new(),
            last: 0,
            tapped: Vec::new(),
            rows: RefCell::default(),
            now: 0,
            opened_at: 0,
            changed_hands_at: Millis::MIN,
            is_open: Cell::new(false),
            is_wrong: RefCell::default(),
            reached: reached.clone(),
        };
        for number in 1..=3 {
            for id in IDS {
                let new = computers.connection(dice);
                let its = computers.connections.entry(key(number)).or_default();
                its.insert(id, new);
            }
        }
        for _ in 0..60 {
            computers.goes_on(dice);
        }
        computers
    }

    fn next(&mut self) -> u32 {
        self.last += 1;
        self.last
    }

    fn connection(&mut self, dice: &mut Dice) -> Truth {
        let tools = TOOL_NAMES.map(|name| (name, (0, "held")));
        Truth {
            account: self.next(),
            is_working: true,
            settings: BTreeMap::new(),
            rules: BTreeMap::new(),
            tools: tools.into_iter().take(dice.below(4)).collect(),
            asks: dice.once_in(2),
            uses: BTreeMap::new(),
        }
    }

    fn says(&self, wrong: String) {
        self.is_wrong.borrow_mut().get_or_insert(wrong);
    }

    /// Something of one connection changes by itself.
    fn goes_on(&mut self, dice: &mut Dice) {
        let computer = key(u32::try_from(dice.below(3)).expect("a small number") + 1);
        let id = IDS[dice.below(IDS.len())];
        let new = self.connection(dice);
        let number = self.next();
        *self.digests.entry(computer.clone()).or_default() += 1;
        let its = self.connections.entry(computer).or_default();
        let Some(truth) = its.get_mut(id) else {
            its.insert(id, new);
            // A page that has called it gone stays so.
            self.changed_hands_at = self.now;
            return;
        };
        match dice.below(16) {
            0 if dice.once_in(3) => {
                its.remove(id);
                self.changed_hands_at = self.now;
            }
            1 if dice.once_in(3) => {
                truth.account = number;
                self.changed_hands_at = self.now;
            }
            0 | 1 => truth.asks = !truth.asks,
            2 => truth.is_working = !truth.is_working,
            3 | 4 => {
                let action = ACTIONS[dice.below(ACTIONS.len())];
                let effect = EFFECTS[dice.below(EFFECTS.len())];
                truth.settings.insert(action, effect);
            }
            5 | 6 => {
                let effect = ["allow", "deny", "deny"][dice.below(3)];
                let holder = match dice.once_in(3) {
                    false => json!({"kind": "any_local"}),
                    true => {
                        json!({"kind": "agent", "agent_id": format!("fonso-{}", dice.below(4))})
                    }
                };
                // The same addresses and sites that the person types.
                let targets = [
                    ("send", "email", "bob@example.com"),
                    ("navigate", "web.host", "docs.example.com"),
                ];
                let (action, kind, value) = targets[dice.below(2)];
                let mut rule = json!({"action": action, "effect": effect, "holder": holder});
                if !dice.once_in(3) {
                    rule["target"] = json!({"kind": kind, "scope": "exact", "value": value});
                }
                truth.rules.insert(format!("rule-{number}"), rule);
            }
            7 => {
                let nth = dice.below(4);
                let gone = truth.rules.keys().nth(nth).cloned();
                gone.map(|gone| truth.rules.remove(&gone));
            }
            8 | 9 => {
                let name = TOOL_NAMES[dice.below(TOOL_NAMES.len())];
                let status = ["held", "active", "off"][dice.below(3)];
                truth.tools.insert(name, (number, status));
            }
            _ => {
                for more in 0..dice.below(4) as u64 {
                    let id = u64::from(number) * 10 + more;
                    truth.uses.insert(id, dice.below(4));
                }
            }
        }
    }

    fn truth(&self, key: &ConnectionKey) -> Option<&Truth> {
        self.connections.get(&key.computer)?.get(&*key.id)
    }

    fn looks_at(&self, call: &Call) -> Value {
        if !self.is_open.get() && call.operation != OVERVIEW {
            self.says(format!("{} is asked without a page", call.operation));
        }
        sample(&call.params)
    }

    /// The person taps something that changes the open connection. If the page says that nothing can be changed now, nothing may leave.
    fn taps(&mut self, page: &ConnectionsPage, operation: &'static str, params: Value) {
        let one = page.one.as_ref().expect("a connection is open");
        if one.can_change {
            let params = with(params, json!({"connection_id": &*one.key.id}));
            let computer = one.key.computer.clone();
            self.tapped.push((computer, operation, params));
        }
    }

    fn chooses_a_place(&self, page: &ConnectionsPage, dice: &mut Dice) -> Option<ConnectionsAt> {
        let Some(one) = &page.one else {
            let row = dice.one_of(&page.list.rows)?;
            return Some(ConnectionsAt::One(OpenConnection {
                key: row.key.clone(),
                seen: Some(row.seen),
            }));
        };
        let one = OpenConnection {
            key: one.key.clone(),
            seen: None,
        };
        Some(match dice.below(7) {
            0 => ConnectionsAt::List,
            1 | 2 => ConnectionsAt::Tools(one),
            3 | 4 => ConnectionsAt::History(one),
            _ => ConnectionsAt::One(one),
        })
    }

    fn does_with_the_draft(
        &mut self,
        page: &ConnectionsPage,
        dice: &mut Dice,
    ) -> Option<OnConnections> {
        let draft = page.draft.as_ref()?;
        if draft.can_add && !dice.once_in(4) {
            let rule = draft.rule.as_ref().expect("nothing is missing");
            let action = draft.action.as_ref().expect("it's chosen");
            let holder = match &rule.who {
                Who::Fonso { id, .. } => json!({"kind": "agent", "agent_id": id.as_str()}),
                _ => json!({"kind": "any_local"}),
            };
            let effect = match rule.effect {
                RuleEffect::Allow => "allow",
                RuleEffect::Deny => "deny",
            };
            let mut params = json!({"action": &*action.id, "holder": holder, "effect": effect});
            let target = |kind: &str, scope: &str, value: &TheirWords| json!({"kind": kind, "scope": scope, "value": value.as_str()});
            match &rule.reach {
                Reaches::Everything => {}
                Reaches::Address { address: its } => {
                    params["target"] = target("email", "exact", its)
                }
                Reaches::AnyoneAt { domain: its } => {
                    params["target"] = target("email", "domain", its)
                }
                Reaches::Site { site: its } => params["target"] = target("web.host", "exact", its),
                Reaches::SiteAndBelow { site: its } => {
                    params["target"] = target("web.host", "domain", its)
                }
                Reaches::Unknown => return None,
            }
            self.taps(page, "rules.add", params);
            return Some(OnConnections::AddRule(draft.stamp));
        }
        // Mostly they fill in what is missing.
        let next = match draft.missing {
            Some(Missing::Who) => 1,
            Some(Missing::Action) => 2,
            _ if draft.text.is_empty() => 7,
            _ => dice.below(8),
        };
        let edit = match next {
            0 if dice.once_in(4) => return Some(OnConnections::EndRule),
            0 | 1 => match dice.one_of(&draft.who_choices)? {
                Who::Fonso { id, .. } => Edit::Fonso {
                    id: id.as_str().into(),
                },
                _ => Edit::AnyFonso,
            },
            2 => Edit::Action {
                id: dice.one_of(&draft.action_choices)?.id.clone(),
            },
            3 => Edit::Effect([RuleEffect::Allow, RuleEffect::Deny][dice.below(2)]),
            4 => Edit::WholeDomain(!draft.whole_domain),
            _ => Edit::Text(match draft.kind {
                Some(TargetKind::Site) => "docs.example.com".to_owned(),
                _ => "bob@example.com".to_owned(),
            }),
        };
        Some(OnConnections::Draft(edit))
    }

    fn does_with_a_setting(
        &mut self,
        page: &ConnectionsPage,
        dice: &mut Dice,
    ) -> Option<OnConnections> {
        let Part::Is(policies) = &page.one.as_ref()?.policies else {
            return Some(OnConnections::Pull);
        };
        let offered = |rule: &&RuleRow| matches!(rule.removal, Removal::Offered { .. });
        let rules: Vec<&RuleRow> = policies.rules.iter().filter(offered).collect();
        if dice.once_in(2)
            && let Some(rule) = dice.one_of(&rules)
        {
            return Some(OnConnections::RemoveRule {
                rule: rule.id.clone(),
                stamp: rule.stamp,
            });
        }
        let row = dice.one_of(&policies.settings)?;
        let action = row.action.clone()?;
        let free: Vec<Effect> = (row.choices.iter())
            .filter(|choice| !choice.is_set)
            .map(|choice| choice.effect)
            .collect();
        let effect = *dice.one_of(&free)?;
        let params = json!({"action": &*action, "effect": word(effect)});
        self.taps(page, "policies.set", params);
        Some(OnConnections::Set {
            action,
            stamp: row.stamp,
            effect,
        })
    }

    fn does_with_the_tools(
        &mut self,
        page: &ConnectionsPage,
        dice: &mut Dice,
    ) -> Option<OnConnections> {
        let Part::Is(tools) = &page.tools.as_ref()?.tools else {
            return Some(OnConnections::Pull);
        };
        if tools.approve.goes > 0 && dice.once_in(2) {
            let is_chosen =
                |row: &&ToolRow| matches!(row.standing, ToolStanding::Waits { chosen: true, .. });
            let chosen = tools.waiting.iter().filter(is_chosen);
            let chosen = chosen.filter_map(|row| row.key.as_ref());
            let chosen = chosen.map(|key| json!({"name": &*key.name, "revision": &*key.revision}));
            let params = json!({"tools": chosen.collect::<Vec<_>>()});
            self.taps(page, "connections.tools.approve", params);
            return Some(OnConnections::Approve(tools.approve.stamp));
        }
        if dice.once_in(2)
            && let Some(row) = dice.one_of(&tools.waiting)
        {
            return Some(OnConnections::Choose(row.key.clone()?, dice.once_in(3)));
        }
        let row = dice.one_of(&tools.others)?;
        let key = row.key.clone()?;
        let on = row.switch? == ToolSwitch::On;
        let mut params = json!({"tool": &*key.name, "off": !on});
        if on {
            params["revision"] = (&*key.revision).into();
        }
        self.taps(page, "connections.tools.set", params);
        Some(OnConnections::SwitchTool(key, on))
    }

    fn does_with_the_uses(page: &ConnectionsPage, dice: &mut Dice) -> Option<OnConnections> {
        if page.one_use.is_some() && dice.once_in(3) {
            return Some(OnConnections::CloseUse);
        }
        let Some(history) = &page.history else {
            let one = dice.one_of(&page.one.as_ref()?.uses)?;
            return Some(OnConnections::OpenUse(one.id));
        };
        Some(match dice.one_of(&history.items)? {
            HistoryItem::Use(one) => OnConnections::OpenUse(one.id),
            HistoryItem::More { after, .. } => match dice.once_in(6) {
                true => OnConnections::HistoryAnew,
                false => OnConnections::MoreUses(*after),
            },
        })
    }
}

fn word(effect: Effect) -> &'static str {
    match effect {
        Effect::AskFirst => "ask_first",
        Effect::Allow => "allow",
        Effect::Block => "block",
    }
}

impl Toy for Computers {
    type Feature = Connections;

    fn is_now(&mut self, now: Now) {
        self.now = now.steady;
    }

    /// A tap still leaves when the page is closed right behind it. What else is asked without a page is looked at in
    /// [`looks_at`](Computers::looks_at).
    fn works_alone(&self) -> bool {
        true
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<ConnectionsAt> {
        self.opened_at = self.now;
        self.is_open.set(true);
        if dice.once_in(4) {
            return Some(ConnectionsAt::List);
        }
        let rows = self.rows.borrow();
        let one = match dice.one_of(&rows).filter(|_| dice.once_in(2)) {
            Some((key, seen)) => OpenConnection {
                key: key.clone(),
                seen: Some(*seen),
            },
            None => OpenConnection {
                key: ConnectionKey {
                    computer: dice.one_of(&facts.computers)?.key.clone(),
                    id: IDS[dice.below(IDS.len())].into(),
                },
                seen: None,
            },
        };
        Some(match dice.below(5) {
            0 => ConnectionsAt::Tools(one),
            1 => ConnectionsAt::History(one),
            _ => ConnectionsAt::One(one),
        })
    }

    fn does(&mut self, page: &ConnectionsPage, dice: &mut Dice) -> Option<OnConnections> {
        if dice.once_in(8) {
            return Some(OnConnections::Pull);
        }
        // Whoever has begun a rule mostly stays until it's added.
        let leaves = if page.draft.is_some() { 12 } else { 4 };
        if page.one.is_none() || dice.once_in(leaves) {
            return self.chooses_a_place(page, dice).map(OnConnections::Goes);
        }
        if page.draft.is_some() && !dice.once_in(10) {
            return self.does_with_the_draft(page, dice);
        }
        match (&page.at, dice.below(8)) {
            (ConnectionsAt::Tools(_), 1..) => self.does_with_the_tools(page, dice),
            (ConnectionsAt::History(_), _) => Self::does_with_the_uses(page, dice),
            (_, 0) => Self::does_with_the_uses(page, dice),
            (_, 1..=3) => Some(OnConnections::StartRule),
            (_, 4) => {
                let on = !page.one.as_ref()?.facts.as_ref()?.ask_for_access?;
                self.taps(page, "connections.ask_for_access.set", json!({"on": on}));
                Some(OnConnections::AskForAccess(on))
            }
            _ => self.does_with_a_setting(page, dice),
        }
    }

    fn refuses(&self, computer: &ComputerKey, _: &Call) -> Option<&'static str> {
        has_no_watch(computer).then_some("caller_not_allowed")
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params = self.looks_at(call);
        let samples = &self.samples;
        let nothing = BTreeMap::new();
        let its = self.connections.get(computer).unwrap_or(&nothing);
        if call.service == MCP_STDIO_ADAPTER {
            // Made up after the description of that program, as in the tests of the crate.
            let access = json!({"effective": "folders_offline", "folders": ["/home/a/notes"]});
            let row = json!({"id": "mcp:notes", "access": access, "status": {"state": "running"}});
            return said(&json!({"rows": [row], "access_choices": []}));
        }
        if call.operation == OVERVIEW {
            let rows: Vec<Value> = its.iter().map(|(id, its)| its.row(id, samples)).collect();
            let digest = self.digests.get(computer).copied().unwrap_or_default();
            let digest = format!("sha256:{digest}");
            return said(&json!({"digest": digest, "connections": rows, "bots": [], "search": []}));
        }
        let id = params["connection_id"].as_str().expect("an id");
        let Some(its) = its.get(id) else {
            return Said::Refused("unknown_connection");
        };
        if call.operation == "rules.prepare" {
            let is_it =
                |its: &Tapped| (&its.0, its.1) == (computer, "rules.add") && its.2 == params;
            if !self.tapped.iter().any(is_it) || params["effect"] != "allow" {
                self.says(format!("{params} is prepared, and nobody wants that"));
            }
            // Some computers know no others, and some keep a rule to themselves.
            return said(&match params["holder"]["kind"] == "any_local" {
                true => json!({"records": [], "reason": "stays_here"}),
                false => json!({"records": [], "reason": "this_computer_only"}),
            });
        }
        said(&match call.operation {
            "policies.list" => its.policies(samples),
            "connections.tools" => its.tool_list(samples),
            "audit.list" => its.uses(&params, samples),
            other => panic!("{other} isn't for this computer"),
        })
    }

    fn frame(&mut self, computer: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        if !self.is_open.get() {
            self.says("something is watched without a page".to_owned());
        }
        let digest = self.digests.get(computer).copied().unwrap_or_default();
        let body = json!({"digest": format!("sha256:{digest}")});
        Some(body.to_string().into())
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params = sample(&call.params);
        let is_it = |its: &Tapped| its.0 == *computer && its.1 == call.operation && its.2 == params;
        match self.tapped.iter().position(is_it) {
            Some(at) => drop(self.tapped.remove(at)),
            None => self.says(format!("{} with {params} was never tapped", call.operation)),
        }
        if !self.is_open.get() {
            self.reached
                .count("a tap arrived after its page was closed");
        }
        let number = self.next();
        let id = params["connection_id"].as_str().expect("an id");
        let its = self.connections.get_mut(computer);
        let Some(its) = its.and_then(|its| its.get_mut(id)) else {
            return Said::Refused("unknown_connection");
        };
        // The person at the computer says no once in a while.
        let allows = params["effect"] == "allow"
            || call.operation == "connections.tools.approve"
            || params["off"] == false;
        if allows && number.is_multiple_of(7) {
            return self.samples.answer("check_declined");
        }
        let known = |all: &[&'static str], word: &Value| {
            *(all.iter().find(|its| *word == **its)).expect("a known word")
        };
        let stale = |name: &str| Said::RefusedWith {
            code: "tool_revision_changed",
            detail: Some(json!({"tool": name}).to_string().into()),
            message: None,
        };
        let answer = match call.operation {
            "policies.set" => {
                let effect = known(&EFFECTS, &params["effect"]);
                its.settings
                    .insert(known(&ACTIONS, &params["action"]), effect);
                self.samples.answer("policies_set")
            }
            "rules.add" => {
                assert!(
                    params.get("email").is_none(),
                    "a rule about mail is made on the card of the email"
                );
                let rule = without(params.clone(), "connection_id");
                if let Some(by) = its.stopped(&rule) {
                    self.reached.count("a new rule was stopped by another one");
                    let refusal = &self.samples.ops["rules_add_stopped_by_deny"]["reply"]["body"];
                    return Said::RefusedWith {
                        code: "stopped_by_deny",
                        detail: Some(json!({"rule_id": by}).to_string().into()),
                        message: refusal["message"].as_str().map(str::to_owned),
                    };
                }
                if let Some((id, _)) = its.rules.iter().find(|(_, its)| **its == rule) {
                    said(&json!({"outcome": "unchanged", "rule_id": id}))
                } else {
                    let id = format!("rule-{number}");
                    its.rules.insert(id.clone(), rule);
                    said(&json!({"outcome": "added", "rule_id": id}))
                }
            }
            "connections.tools.approve" => {
                let wanted = params["tools"].as_array().expect("tools");
                let wanted: Vec<_> = (wanted.iter())
                    .map(|tool| (known(&TOOL_NAMES, &tool["name"]), &tool["revision"]))
                    .collect();
                for (name, revision) in &wanted {
                    let now = its.tools.get(name).map(|(now, _)| revision_of(name, *now));
                    if now.is_none_or(|now| **revision != now) {
                        return stale(name);
                    }
                }
                for (name, _) in &wanted {
                    its.tools.entry(name).and_modify(|its| its.1 = "active");
                }
                said(&json!({"outcome": "approved", "tools": []}))
            }
            "connections.tools.set" => {
                let name = known(&TOOL_NAMES, &params["tool"]);
                let is_off = params["off"] == true;
                let Some((revision, status)) = its.tools.get_mut(name) else {
                    return Said::Refused("unknown_tool");
                };
                if !is_off && params["revision"] != revision_of(name, *revision) {
                    return stale(name);
                }
                *status = if is_off { "off" } else { "active" };
                said(&json!({"outcome": "updated", "tool": name}))
            }
            "connections.ask_for_access.set" => {
                its.asks = params["on"] == true;
                said(&json!({"connection_id": id, "ask_for_access": its.asks}))
            }
            other => panic!("{other} is no change of this page"),
        };
        self.reached.count(call.operation);
        *self.digests.entry(computer.clone()).or_default() += 1;
        answer
    }

    fn service_rules(&self, computer: &ComputerKey) -> Vec<(Arc<str>, Removable)> {
        let all = self.connections.get(computer).into_iter().flatten();
        let rules = all.flat_map(|(_, its)| &its.rules);
        let rules = rules.map(|(id, rule)| {
            let asks_the_person = rule["effect"] == "deny";
            (id.as_str().into(), Removable::Offered { asks_the_person })
        });
        rules.collect()
    }

    fn removes(&mut self, computer: &ComputerKey, module: &str, id: &str) {
        if module != PLEXUS {
            self.says(format!("a rule of {module} is removed"));
        }
        let its = self.connections.get_mut(computer).into_iter().flatten();
        for (_, its) in its {
            if its.rules.remove(id).is_some() {
                self.reached.count("a rule was removed");
            }
        }
    }

    fn moves(&mut self, dice: &mut Dice) {
        for _ in 0..3 {
            self.goes_on(dice);
        }
    }

    fn holds(&self, page: Option<&ConnectionsPage>, facts: &Facts) -> Result<(), String> {
        self.is_open.set(page.is_some());
        if let Some(wrong) = self.is_wrong.borrow().clone() {
            return Err(wrong);
        }
        let Some(page) = page else { return Ok(()) };
        if page.at == ConnectionsAt::List {
            let rows = page.list.rows.iter();
            *self.rows.borrow_mut() = rows.map(|row| (row.key.clone(), row.seen)).collect();
        }
        if (page.at == ConnectionsAt::List) != page.one.is_none() {
            return Err(format!("{:?} and {:?}", page.at, page.one));
        }
        if page.is_adding && !page.is_changing {
            return Err("a rule is added, and nothing changes".to_owned());
        }
        faces_are_right(page, facts)
    }

    fn is_right(
        &self,
        _: &ConnectionsAt,
        page: &ConnectionsPage,
        facts: &Facts,
    ) -> Result<(), String> {
        faces_are_right(page, facts)?;
        match page.at {
            ConnectionsAt::List => self.has_the_right_list(page, facts),
            _ => self.has_the_right_connection(page, facts),
        }
    }
}

/// Everybody whose id stands anywhere on the page has a face, and nobody else.
fn faces_are_right(page: &ConnectionsPage, facts: &Facts) -> Result<(), String> {
    let text = format!(
        "{:?}{:?}{:?}{:?}",
        page.one, page.history, page.draft, page.one_use
    );
    let ids = (0..4).map(|at| format!("fonso-{at}"));
    let named: BTreeSet<String> = ids.filter(|id| text.contains(id.as_str())).collect();
    let faces: BTreeSet<String> = (page.faces.iter())
        .map(|its| its.fonso.as_str().to_owned())
        .collect();
    let is_drawn = page.faces.iter().all(|its| {
        let portrait = Portrait {
            of: Whose::Fonso(its.fonso.clone()),
            size: PortraitSize::Row,
        };
        its.face == facts.face(&portrait)
    });
    match named == faces && faces.len() == page.faces.len() && is_drawn {
        true => Ok(()),
        false => Err(format!("{named:?} are named, and {:?} there", page.faces)),
    }
}

fn text(words: Option<&TheirWords>) -> Option<String> {
    words.map(|words| words.as_str().to_owned())
}

/// A row of the list in full, but for the mark of its sign-in.
fn list_row(row: &ListRow) -> Value {
    json!({
        "computer": row.key.computer.as_str(), "id": &*row.key.id,
        "title": [text(row.title.name.as_ref()), text(row.title.purpose.as_ref()), text(row.title.account.as_ref()),
            text(row.title.address.as_ref())],
        "on": row.computer.as_ref().map(|its| its.key.as_str()), "app": &*row.app, "site": row.site,
        "state": format!("{:?}", row.state), "start_error": row.start_error.is_some(), "waiting": row.waiting_tools,
        "needs_access": row.needs_access,
    })
}

fn who(who: &Who) -> Value {
    match who {
        Who::Fonso { id, name } => json!([id.as_str(), name]),
        Who::AnyFonso => "everybody".into(),
        other => format!("{other:?}").into(),
    }
}

fn setting(row: &SettingRow) -> Value {
    let choices = row.choices.iter();
    let choices = choices.map(|its| json!([word(its.effect), its.is_set, its.asks_the_person]));
    json!({
        "action": row.action,
        "name": match &row.name {
            SettingName::Action { title } => title.as_str(),
            SettingName::OtherActions => "the others",
            SettingName::Unnamed => "nobody can read it",
        },
        "now": match row.now {
            SettingNow::Is(effect) => word(effect),
            SettingNow::Default => "default",
            _ => "unknown",
        },
        "from": match row.from {
            None => "itself",
            Some(SettingFrom::Default) => "default",
            Some(SettingFrom::OtherActions) => "the others",
            Some(SettingFrom::Unknown) => "unknown",
        },
        "mail": row.has_mail_rules, "choices": choices.collect::<Vec<_>>(), "changing": row.changing,
    })
}

fn rule(row: &RuleRow) -> Value {
    let reach = match &row.reach {
        Reaches::Everything => json!("everything"),
        Reaches::Address { address: its } => json!(["email", "exact", its.as_str()]),
        Reaches::AnyoneAt { domain: its } => json!(["email", "domain", its.as_str()]),
        Reaches::Site { site: its } => json!(["web.host", "exact", its.as_str()]),
        Reaches::SiteAndBelow { site: its } => json!(["web.host", "domain", its.as_str()]),
        Reaches::Unknown => json!("unknown"),
    };
    let stopped_by = row.stopped_by.as_ref().map(|its| {
        let its = its.rule.as_ref().expect("it's in the same list");
        &*its.id
    });
    json!({
        "id": &*row.id, "who": who(&row.who),
        "action": match &row.action {
            RuleAction::One { title } => title.as_str(),
            RuleAction::Every { .. } => "every",
        },
        "reach": reach,
        "effect": row.effect.map(|effect| match effect {
            RuleEffect::Allow => "allow",
            RuleEffect::Deny => "deny",
        }),
        "stopped_by": stopped_by, "unavailable": row.unavailable, "from_a_card": row.from_a_card,
        "removal": match &row.removal {
            Removal::Offered { asks_the_person: false } => "offered",
            Removal::Offered { asks_the_person: true } => "offered, and asks",
            _ => "another thing",
        },
    })
}

fn tool(row: &ToolRow) -> Value {
    json!({
        "key": row.key.as_ref().map(|key| [&*key.name, &*key.revision]), "title": row.title.as_str(),
        "standing": match row.standing {
            ToolStanding::Usable => "active",
            ToolStanding::SwitchedOff => "off",
            ToolStanding::Waits { can_be_approved: true, .. } => "held",
            _ => "unknown",
        },
        "switch": row.switch.map(|its| match its {
            ToolSwitch::Off => "off",
            ToolSwitch::On => "on",
        }),
        "changing": row.changing, "not_offered": row.not_offered.is_some(),
    })
}

fn name_of(facts: &Facts, holder: &Value) -> Value {
    if holder["kind"] == "any_local" {
        return "everybody".into();
    }
    let id = holder["agent_id"].as_str().expect("a Fonso");
    let known = facts.fonso(&id.into());
    json!([id, known.and_then(|its| its.name.clone())])
}

impl Truth {
    fn settings_on_the_page(&self, samples: &Samples) -> Vec<Value> {
        let row = |action: &&str| {
            let own = self.own(action);
            let default = samples.policy(action)["default"].as_str();
            let (name, now, from) = match (*action, own, self.own("*")) {
                ("*", own, _) => ("the others", own.unwrap_or("default"), "itself"),
                (_, Some(own), _) => (samples.title(action), own, "itself"),
                (_, None, Some(others)) => (samples.title(action), others, "the others"),
                (_, None, None) => (samples.title(action), default.expect("a word"), "default"),
            };
            let lifts = |its| its == "allow" || (its == "ask_first" && now == "block");
            let choices = EFFECTS.map(|its| json!([its, own == Some(its), lifts(its)]));
            json!({
                "action": action, "name": name, "now": now, "from": from, "mail": false, "choices": choices,
                "changing": false,
            })
        };
        ACTIONS.iter().map(row).collect()
    }

    fn rules_on_the_page(&self, samples: &Samples, facts: &Facts) -> Vec<Value> {
        let row = |(id, rule): (&String, &Value)| {
            let action = rule["action"].as_str().expect("an action");
            let reach = match rule.get("target") {
                None => json!("everything"),
                Some(target) => json!([target["kind"], target["scope"], target["value"]]),
            };
            let removal = match rule["effect"] == "deny" {
                true => "offered, and asks",
                false => "offered",
            };
            json!({
                "id": id, "who": name_of(facts, &rule["holder"]),
                "action": if action == "*" { "every" } else { samples.title(action) },
                "reach": reach, "effect": rule["effect"], "stopped_by": self.stopped(rule), "unavailable": false,
                "from_a_card": false, "removal": removal,
            })
        };
        self.rules.iter().map(row).collect()
    }

    fn tools_on_the_page(&self) -> [Vec<Value>; 2] {
        let row = |(name, (revision, status)): (&&str, &(u32, &str))| {
            let switch = match *status {
                "active" => Some("off"),
                "off" => Some("on"),
                _ => None,
            };
            json!({
                "key": [name, &*revision_of(name, *revision)], "title": format!("The tool {name}"), "standing": status,
                "switch": switch, "changing": false, "not_offered": false,
            })
        };
        let (waiting, others): (Vec<_>, Vec<_>) = self
            .tools
            .iter()
            .partition(|(_, (_, status))| *status == "held");
        [waiting, others].map(|tools| tools.into_iter().map(row).collect())
    }
}

fn is_same(what: &str, shown: &Value, expected: &Value) -> Result<(), String> {
    match shown == expected {
        true => Ok(()),
        false => Err(format!("{what}: {}", differences(shown, expected))),
    }
}

impl Computers {
    fn has_the_right_list(&self, page: &ConnectionsPage, facts: &Facts) -> Result<(), String> {
        let list = &page.list;
        let silent: Vec<&ComputerKey> = (list.notes.iter())
            .filter_map(|note| match note {
                Note::NotAnswering { computer } | Note::CantRead { computer } => {
                    Some(&computer.key)
                }
                Note::GithubEnded { .. } => None,
            })
            .collect();
        let mut expected = Vec::new();
        let there = facts.computers.iter().map(|its| &its.key);
        for computer in there.filter(|its| !silent.contains(its)) {
            for (id, its) in self.connections.get(computer).into_iter().flatten() {
                expected.push(json!({
                    "computer": computer.as_str(), "id": id,
                    "title": [format!("The {id}"), null, format!("account {}", its.account), null],
                    "on": (facts.computers.len() > 1).then(|| computer.as_str()), "app": format!("ck__{id}"), "site": null,
                    "state": if its.is_working { "Active" } else { "NotWorking" }, "start_error": false,
                    "waiting": its.count("held"), "needs_access": false,
                }));
            }
        }
        let nothing = expected.is_empty() && silent.is_empty() && !facts.computers.is_empty();
        let shown: Vec<Value> = list.rows.iter().map(list_row).collect();
        is_same(
            "the list",
            &json!([shown, list.nothing, list.reading]),
            &json!([expected, nothing, false]),
        )?;
        if silent.is_empty() && !facts.computers.is_empty() {
            self.reached.count("a list was right");
        }
        Ok(())
    }

    fn has_the_right_connection(
        &self,
        page: &ConnectionsPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let one = page.one.as_ref().ok_or("no connection is open")?;
        if one.reading {
            return Err("it's still being read".to_owned());
        }
        let is_paired = facts.computer_with_key(&one.key.computer).is_some();
        let truth = self.truth(&one.key);
        match &one.standing {
            Standing::Unpaired if !is_paired => return Ok(()),
            // One that was unpaired and is paired again is another one, too.
            Standing::Unpaired | Standing::NotAnswering | Standing::CantRead => return Ok(()),
            Standing::Gone
                if truth.is_none() || self.changed_hands_at > self.opened_at - ANSWERS_TAKE =>
            {
                self.reached.count("a connection was gone");
                return Ok(());
            }
            Standing::Gone => {
                let (ConnectionsAt::One(its)
                | ConnectionsAt::Tools(its)
                | ConnectionsAt::History(its)) = &page.at
                else {
                    return Err("it's at the list".to_owned());
                };
                // The row was an old one.
                return match its.seen {
                    Some(_) => Ok(()),
                    None => Err("it's there, and the page says that it's gone".to_owned()),
                };
            }
            Standing::Here if is_paired && truth.is_some() => {}
            other => return Err(format!("it stands as {other:?}")),
        }
        let truth = truth.expect("it's there");
        if page.is_changing {
            return Err(format!("it still changes: {:?}", one.change));
        }
        let its = one.facts.as_ref().ok_or("the page has no facts")?;
        let title = [
            text(its.title.name.as_ref()),
            text(its.title.account.as_ref()),
        ];
        let shown = json!({
            "title": title, "state": format!("{:?}", its.state), "problem": text(its.problem.as_ref()), "app": &*its.app,
            "tools": its.tools.map(|tools| [tools.usable, tools.waiting]), "asks": its.ask_for_access,
            "needs": its.needs_access.is_some() || its.lacks_access.is_some(), "start_error": its.start_error.is_some(),
            "can_change": one.can_change, "names_computer": one.names_computer,
        });
        let id = &*one.key.id;
        let problem = (!truth.is_working).then(|| self.samples.problem["text"].clone());
        if problem.is_some() {
            self.reached.count("a problem stood on the page");
        }
        let expected = json!({
            "title": [format!("The {id}"), format!("account {}", truth.account)],
            "state": if truth.is_working { "Active" } else { "NotWorking" }, "problem": problem, "app": format!("ck__{id}"),
            "tools": [truth.count("active"), truth.count("held")], "asks": truth.asks, "needs": false, "start_error": false,
            "can_change": true, "names_computer": facts.computers.len() > 1,
        });
        is_same("the connection", &shown, &expected)?;
        if let Some(draft) = &page.draft {
            let here = facts.computer_with_key(&one.key.computer).map(|its| its.id);
            let here = facts.fonsos.iter().filter(|its| its.on == here);
            let here = here.map(|its| json!([its.id.as_str(), its.name]));
            let expected: Vec<Value> = std::iter::once("everybody".into()).chain(here).collect();
            let shown: Vec<Value> = draft.who_choices.iter().map(who).collect();
            is_same("who can be chosen", &shown.into(), &expected.into())?;
            self.reached.count("a draft was right");
        }
        if let Some(open) = &page.one_use {
            let fonso = truth.uses.get(&open.row.id.0).ok_or("nobody did that")?;
            let expected = json!({"kind": "agent", "agent_id": format!("fonso-{fonso}")});
            is_same("a use", &who(&open.row.who), &name_of(facts, &expected))?;
            self.reached.count("a sheet with a use was right");
        }
        match &page.at {
            ConnectionsAt::Tools(_) => self.has_the_right_tools(page, truth),
            ConnectionsAt::History(_) => self.has_the_right_history(page, truth),
            _ => self.has_the_right_settings(page, truth, facts),
        }
    }

    fn has_the_right_settings(
        &self,
        page: &ConnectionsPage,
        truth: &Truth,
        facts: &Facts,
    ) -> Result<(), String> {
        let one = page.one.as_ref().expect("it's open");
        let is_local = &*one.key.id == "notes";
        match &one.sandbox {
            None if !is_local => {}
            Some(Part::Is(_) | Part::CantRead) if is_local => {}
            other => return Err(format!("the sandbox is {other:?}")),
        }
        let policies = match &one.policies {
            Part::Is(policies) => policies,
            Part::CantRead => return Ok(()),
            Part::Reading => return Err("the settings are still being read".to_owned()),
        };
        let shown = json!({
            "settings": policies.settings.iter().map(setting).collect::<Vec<_>>(),
            "rules": policies.rules.iter().map(rule).collect::<Vec<_>>(),
            "no_rules": policies.no_rules, "unreadable": policies.unreadable_rules, "can_add": policies.can_add_rule,
        });
        let expected = json!({
            "settings": truth.settings_on_the_page(&self.samples),
            "rules": truth.rules_on_the_page(&self.samples, facts),
            "no_rules": truth.rules.is_empty(), "unreadable": 0, "can_add": true,
        });
        is_same("the settings", &shown, &expected)?;
        if one.uses_state.reading {
            return Err("the uses are still being read".to_owned());
        }
        if one.uses_state.cant_read {
            return Ok(());
        }
        let row = |one: &UseRow| json!([one.id.0, who(&one.who)]);
        let shown: Vec<Value> = one.uses.iter().map(row).collect();
        let expected = truth.uses.iter().rev().take(5).map(|(id, fonso)| {
            let holder = json!({"kind": "agent", "agent_id": format!("fonso-{fonso}")});
            json!([id, name_of(facts, &holder)])
        });
        let expected: Vec<Value> = expected.collect();
        let nothing = expected.is_empty();
        is_same("the uses", &shown.into(), &expected.into())?;
        if one.uses_state.nothing != nothing {
            return Err(format!("nothing was done: {}", one.uses_state.nothing));
        }
        self.reached.count("a connection was right");
        Ok(())
    }

    fn has_the_right_tools(&self, page: &ConnectionsPage, truth: &Truth) -> Result<(), String> {
        let tools = page.tools.as_ref().ok_or("there are no tools")?;
        let tools = match &tools.tools {
            Part::Is(tools) => tools,
            Part::CantRead => return Ok(()),
            Part::Reading => return Err("the tools are still being read".to_owned()),
        };
        let rows = |rows: &[ToolRow]| rows.iter().map(tool).collect::<Vec<_>>();
        let shown = json!([rows(&tools.waiting), rows(&tools.others)]);
        is_same("the tools", &shown, &json!(truth.tools_on_the_page()))?;
        self.reached.count("its tools were right");
        Ok(())
    }

    /// Where nothing says that more is to be read, nothing may be missing.
    fn has_the_right_history(&self, page: &ConnectionsPage, truth: &Truth) -> Result<(), String> {
        let history = page.history.as_ref().ok_or("there is no history")?;
        if history.state.reading {
            return Err("the history is still being read".to_owned());
        }
        if history.state.cant_read {
            return Ok(());
        }
        let mut left = truth.uses.keys().rev().copied().peekable();
        for item in &history.items {
            match item {
                HistoryItem::Use(one) if left.next() == Some(one.id.0) => {}
                HistoryItem::Use(one) => return Err(format!("{:?} isn't the next one", one.id)),
                HistoryItem::More { after, .. } => {
                    let shown = history.items.iter().filter_map(|item| match item {
                        HistoryItem::Use(one) => Some(one.id),
                        HistoryItem::More { .. } => None,
                    });
                    let next = shown.into_iter().find(|id| Some(*id) < *after);
                    let is_there = |id: &u64| next.is_none_or(|UseId(next)| *id > next);
                    while left.next_if(is_there).is_some() {}
                }
            }
        }
        match left.next() {
            Some(id) => return Err(format!("{id} isn't on the page")),
            None => self.reached.count("its history was right"),
        }
        Ok(())
    }
}

fn lives(count: u64) {
    let reached = Arc::new(Reached::default());
    let samples = Arc::new(Samples::new());
    run(|dice| Computers::new(dice, &samples, &reached), 0..count);
    let counts = reached.counts.iter();
    let counts = counts.map(|count| count.load(Ordering::Relaxed));
    let counts: Vec<_> = COUNTED.iter().zip(counts).collect();
    let mut rare = Vec::new();
    for ((what, least), count) in counts {
        println!("{what}: {count}");
        if count < *least {
            rare.push(what);
        }
    }
    assert!(rare.is_empty(), "too rare: {rare:?}");
}

#[test]
fn the_connections_keep_every_promise() {
    // Two of the things that are counted happen about once in a thousand lives.
    lives(4_000);
}

#[test]
#[ignore = "it takes minutes"]
fn the_connections_do_so_in_many_lives() {
    lives(20_000);
}

// By hand

type Screen = Phone<Connections>;
type Orders = Vec<Order<ConnectionsAt, ConnectionsPage>>;

fn mail() -> OpenConnection {
    OpenConnection {
        key: ConnectionKey {
            computer: key(1),
            id: "mail".into(),
        },
        seen: None,
    }
}

fn truth() -> Truth {
    Truth {
        account: 1,
        is_working: true,
        settings: BTreeMap::new(),
        rules: BTreeMap::from([(
            "no".to_owned(),
            json!({"action": "send", "effect": "deny", "holder": {"kind": "any_local"}}),
        )]),
        tools: BTreeMap::new(),
        asks: false,
        uses: BTreeMap::new(),
    }
}

/// The page of `mail`, with nothing answered yet. One computer in its first session, and Ada lives on it.
fn opened(its: Computer) -> (Screen, Orders) {
    let mut facts = facts(std::slice::from_ref(&its));
    facts.fonsos = [fonso("ada", "Ada", Some(its.id))].into();
    let mut phone = Phone::new(Connections::new(Random::system()), facts);
    let orders = phone.hears(Event::Opened(PAGE, ConnectionsAt::One(mail())));
    (phone, orders)
}

fn studio() -> Computer {
    computer(1, "studio", Some(1))
}

/// The number of the only question about this.
fn asked(orders: &Orders, operation: &str) -> Number {
    let mut its = orders.iter().filter_map(|order| match order {
        Order::Ask { number, call, .. } if call.operation == operation => Some(*number),
        _ => None,
    });
    let number = its
        .next()
        .unwrap_or_else(|| panic!("{operation} in {orders:?}"));
    assert_eq!(its.next(), None, "{operation} is asked once");
    number
}

fn asks_nothing(orders: &Orders) -> bool {
    !orders
        .iter()
        .any(|order| matches!(order, Order::Ask { .. }))
}

impl Screen {
    fn answers(&mut self, number: Number, body: &Value) -> Orders {
        self.hears(Event::Answered(number, Ok(body.to_string().into())))
    }

    /// The list says that `mail` is still as in this truth.
    fn has_the_list(&mut self, number: Number, truth: &Truth) -> Orders {
        let row = truth.row("mail", &Samples::new());
        self.answers(number, &json!({"digest": "d1", "connections": [row]}))
    }

    /// Everything that the page of `mail` needs has come.
    fn is_read(&mut self, orders: &Orders, truth: &Truth) {
        let samples = Samples::new();
        let parts = self.has_the_list(asked(orders, OVERVIEW), truth);
        let policies = truth.policies(&samples);
        let _ = self.answers(asked(&parts, "policies.list"), &policies);
        let uses = truth.uses(&json!({"limit": 5}), &samples);
        let _ = self.answers(asked(&parts, "audit.list"), &uses);
    }

    /// The person allows "Send mail" without asking.
    fn allows(&mut self) -> Orders {
        let row = self.settings().iter();
        let row = row
            .clone()
            .find(|row| row.action.as_deref() == Some("send"));
        let row = row.expect("the action");
        let (action, stamp) = (row.action.clone().expect("its id"), row.stamp);
        let effect = Effect::Allow;
        self.hears(Event::Input(
            PAGE,
            OnConnections::Set {
                action,
                stamp,
                effect,
            },
        ))
    }

    fn policies(&self) -> &Part<phone_connections::Policies> {
        &self.page().one.as_ref().expect("a connection").policies
    }

    fn settings(&self) -> &[SettingRow] {
        match self.policies() {
            Part::Is(its) => &its.settings,
            other => panic!("no settings: {other:?}"),
        }
    }
}

fn read() -> Screen {
    let (mut phone, orders) = opened(studio());
    phone.is_read(&orders, &truth());
    phone
}

/// Right behind the tap the person goes back. They have seen "Saving", so it has to be saved.
#[test]
fn a_tap_leaves_also_when_the_page_is_closed_behind_it() {
    let mut phone = read();
    let list = asked(&phone.allows(), OVERVIEW);
    let orders = phone.hears(Event::Closed(PAGE));
    assert!(asks_nothing(&orders));
    let forgets = Order::Forget(list);
    assert!(!orders.contains(&forgets), "the change waits for it");
    let orders = phone.has_the_list(list, &truth());
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}");
    };
    let Change::Call {
        call, lane, check, ..
    } = &tap.change
    else {
        panic!("{tap:?}");
    };
    assert_eq!((call.service, call.operation), (PLEXUS, "policies.set"));
    let params = json!({"connection_id": "mail", "action": "send", "effect": "allow"});
    assert_eq!(sample(&call.params), params);
    assert_eq!(*lane, Lane::InTurn("connection mail".to_owned()));
    assert_eq!(*check, Some(LONGEST_CHECK), "the person is asked there");
    // Nothing is read behind its end, because nobody looks.
    let end = TapEnd::Done(br#"{"outcome":"set"}"#.to_vec());
    assert_eq!(phone.hears(Event::Tapped(tap.number, end)), []);
}

#[test]
fn a_policy_that_loosens_a_block_is_still_saving_when_the_answer_comes_at_280_seconds() {
    use phone_connections::ChangeState;

    // Without a setting nobody can say whether it loosens one. Then the phone waits as long, and the page doesn't claim that the
    // computer asks.
    for (action, setting, effect, asks, is_certain) in [
        ("send", Some("block"), Effect::AskFirst, true, true),
        ("*", Some("block"), Effect::AskFirst, true, true),
        ("send", None, Effect::AskFirst, true, false),
        ("send", Some("allow"), Effect::AskFirst, false, false),
    ] {
        let (mut phone, orders) = opened(studio());
        let mut state = truth();
        let parts = phone.has_the_list(asked(&orders, OVERVIEW), &state);
        let mut policies = state.policies(&Samples::new());
        let policy = policies["policies"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row["action"] == action)
            .unwrap();
        policy["in_force"] = json!(setting);
        policy["setting"] = json!(setting);
        phone.answers(asked(&parts, "policies.list"), &policies);
        let row = phone
            .settings()
            .iter()
            .find(|row| row.action.as_deref() == Some(action))
            .unwrap();
        let orders = phone.hears(Event::Input(
            PAGE,
            OnConnections::Set {
                action: action.into(),
                stamp: row.stamp,
                effect,
            },
        ));
        let orders = phone.has_the_list(asked(&orders, OVERVIEW), &state);
        let [Order::Tap(tap)] = &orders[..] else {
            panic!("{orders:?}");
        };
        let Change::Call { call, check, .. } = &tap.change else {
            panic!("{tap:?}");
        };
        assert_eq!(call.operation, "policies.set");
        assert_eq!(*check, asks.then_some(LONGEST_CHECK));
        if asks {
            phone.now = later(280_000);
            assert!(check.unwrap() > 280_000);
            phone.hears(Event::Wakes);
            let saving = &phone
                .page()
                .one
                .as_ref()
                .unwrap()
                .change
                .as_ref()
                .unwrap()
                .state;
            assert_eq!(
                saving,
                &ChangeState::Saving {
                    asks_the_person: is_certain
                }
            );
            state.settings.insert(action, "ask_first");
            let orders = phone.hears(Event::Tapped(
                tap.number,
                TapEnd::Done(br#"{"outcome":"set"}"#.to_vec()),
            ));
            phone.answers(
                asked(&orders, "policies.list"),
                &state.policies(&Samples::new()),
            );
            let saved = &phone
                .page()
                .one
                .as_ref()
                .unwrap()
                .change
                .as_ref()
                .unwrap()
                .state;
            assert_eq!(saved, &ChangeState::Saved);
        }
    }
}

/// Another sign-in stands under the id by now, so it's a setting for somebody else's mail.
#[test]
fn a_tap_never_goes_to_another_sign_in() {
    let mut phone = read();
    let list = asked(&phone.allows(), OVERVIEW);
    let other = Truth {
        account: 2,
        ..truth()
    };
    let orders = phone.has_the_list(list, &other);
    let is_tap = |order: &Order<_, _>| matches!(order, Order::Tap(_));
    assert!(!orders.iter().any(is_tap), "{orders:?}");
    let standing = &phone.page().one.as_ref().expect("the page stays").standing;
    assert_eq!(*standing, Standing::Gone);
}

/// The computer doesn't answer, and half a minute later nobody expects any more that the tap still leaves.
#[test]
fn a_tap_that_cannot_leave_soon_never_does() {
    let mut phone = read();
    let list = asked(&phone.allows(), OVERVIEW);
    phone.now = later(20_000);
    // A new session in between doesn't begin the half minute anew.
    let again = Computer {
        session: Some(2),
        ..studio()
    };
    let orders = phone.learns(facts(&[again]));
    let list = match asked(&orders, OVERVIEW) {
        number if number != list => number,
        number => panic!("{number:?} was of the last session"),
    };
    assert_eq!(phone.feature.wake_at(), Some(NOW.steady + 30_000));
    phone.now = later(30_000);
    assert_eq!(phone.hears(Event::Wakes), [Order::Forget(list)]);
    let one = phone.page().one.as_ref().expect("the page");
    let state = &one.change.as_ref().expect("the change").state;
    assert_eq!(*state, phone_connections::ChangeState::NotSent);
    assert_eq!(phone.has_the_list(list, &truth()), [], "it's over");
    assert_eq!(phone.feature.wake_at(), None);
}

/// The first seconds after a start: no session, and then services that haven't started.
#[test]
fn a_question_waits_for_its_session_and_for_the_services() {
    let connecting = Computer {
        session: None,
        reach: Reach::Connecting { last_answer: None },
        ..studio()
    };
    let (mut phone, orders) = opened(connecting.clone());
    assert!(asks_nothing(&orders));
    phone.now = later(20_000);
    let starts = Computer {
        offers: Offers::default(),
        ..studio()
    };
    let orders = phone.learns(facts(&[starts]));
    assert!(asks_nothing(&orders), "it isn't known yet what is offered");
    let reading = |phone: &Screen| phone.page().one.as_ref().expect("the page").reading;
    assert!(reading(&phone));
    let orders = phone.learns(facts(&[studio()]));
    phone.is_read(&orders, &truth());
    assert!(!reading(&phone));

    // Nobody comes, and after half a minute the page says so.
    let (mut phone, _) = opened(connecting);
    phone.now = later(29_999);
    assert_eq!(phone.hears(Event::Wakes), []);
    assert_eq!(phone.feature.wake_at(), Some(NOW.steady + 30_000));
    phone.now = later(30_000);
    let _ = phone.hears(Event::Wakes);
    let standing = &phone.page().one.as_ref().expect("the page").standing;
    assert_eq!(*standing, Standing::NotAnswering);
    assert_eq!(phone.feature.wake_at(), None);
}

/// Nothing is watched there, so only the end of the session says that nobody knows any more what is allowed.
#[test]
fn what_a_silent_computer_allows_does_not_stay_on_the_page() {
    let mut phone = read();
    let gone = Computer {
        session: None,
        reach: Reach::Connecting { last_answer: None },
        ..studio()
    };
    let _ = phone.learns(facts(&[gone]));
    assert!(!phone.settings().is_empty(), "it may be back at once");
    phone.now = later(30_000);
    let _ = phone.hears(Event::Wakes);
    assert_eq!(*phone.policies(), Part::Reading);
    // It's back, and everything is read once more.
    let again = Computer {
        session: Some(2),
        ..studio()
    };
    let orders = phone.learns(facts(&[again]));
    phone.is_read(&orders, &truth());
    assert!(!phone.settings().is_empty());
}

/// The sentence is the computer's, and it's the only one that names what is in the way.
#[test]
fn the_sentence_of_a_refusal_reaches_the_page() {
    let mut phone = read();
    let list = asked(&phone.allows(), OVERVIEW);
    let orders = phone.has_the_list(list, &truth());
    let taps = orders.iter().filter_map(|order| match order {
        Order::Tap(tap) => Some(tap.number),
        _ => None,
    });
    let [number] = taps.collect::<Vec<_>>()[..] else {
        panic!("{orders:?}");
    };
    let refusal = &sample(RULES)["rules_add_stopped_by_deny"]["reply"]["body"];
    let message = refusal["message"].as_str().expect("a sentence");
    let _ = phone.hears(Event::Tapped(
        number,
        TapEnd::Refused {
            code: "stopped_by_deny".to_owned(),
            detail: Some(refusal["detail"].to_string().into()),
            message: Some(message.to_owned()),
        },
    ));
    let one = phone.page().one.as_ref().expect("the page");
    let state = &one.change.as_ref().expect("the change").state;
    let phone_connections::ChangeState::Refused(phone_connections::Refused::StoppedByRule {
        message: shown,
        rule,
    }) = state
    else {
        panic!("{state:?}");
    };
    assert_eq!(shown.as_ref().map(TheirWords::as_str), Some(message));
    assert_eq!(rule.as_deref(), Some("plxr_fixture_deny"));
}

/// A Fonso has asked for more access, and the approval opens from the page of its connection.
#[test]
fn the_approval_for_more_access_opens_from_the_page() {
    let asks = sample(ASKS);
    let id = asks["connections"][0]["connection_id"].as_str();
    let at = OpenConnection {
        key: ConnectionKey {
            computer: key(1),
            id: id.expect("an id").into(),
        },
        seen: None,
    };
    let mut phone = Phone::new(
        Connections::new(Random::system()),
        facts(std::slice::from_ref(&studio())),
    );
    let orders = phone.hears(Event::Opened(PAGE, ConnectionsAt::One(at)));
    let _ = phone.answers(asked(&orders, OVERVIEW), &asks);
    let one = phone.page().one.as_ref().expect("the page");
    let needs = one.facts.as_ref().and_then(|its| its.needs_access.as_ref());
    let card = needs.and_then(|its| its.card.clone()).expect("a card");
    let orders = phone.hears(Event::Input(PAGE, OnConnections::OpenCard { card }));
    let there = GoTo::Approval {
        computer: key(1),
        card: "el_1".into(),
    };
    assert_eq!(orders, [Order::GoTo(there)]);
}

/// From the row to the question, and from what becomes of it back to the row.
#[test]
fn a_rule_is_removed_by_the_page_of_the_permissions() {
    let (mut phone, orders) = opened(studio());
    assert!(orders.contains(&Order::ServiceRules(PAGE, Some(key(1)))));
    phone.is_read(&orders, &truth());
    let removal = |phone: &Screen| match phone.policies() {
        Part::Is(its) => its.rules[0].removal.clone(),
        other => panic!("no rules: {other:?}"),
    };
    assert_eq!(removal(&phone), Removal::NotOffered);
    let says = |phone: &mut Screen, computer: u32, how_far| {
        let mut facts = Facts::clone(&phone.facts);
        facts.service_rules = Some(Arc::new(ServiceRules {
            computer: key(computer),
            rules: vec![("no".into(), how_far)],
        }));
        phone.learns(facts)
    };
    let free = Removable::Offered {
        asks_the_person: true,
    };
    // Those of another computer, for a page that lay on top before.
    let _ = says(&mut phone, 2, free);
    assert_eq!(removal(&phone), Removal::NotOffered);
    let _ = says(&mut phone, 1, free);
    let Part::Is(policies) = phone.policies() else {
        panic!("no rules");
    };
    let stamp = policies.rules[0].stamp;
    let rule = "no".into();
    let orders = phone.hears(Event::Input(
        PAGE,
        OnConnections::RemoveRule { rule, stamp },
    ));
    let there = GoTo::Removal {
        computer: key(1),
        module: "plexus".into(),
        id: "no".into(),
    };
    assert_eq!(orders, [Order::GoTo(there)]);
    let _ = says(&mut phone, 1, Removable::Underway);
    assert_eq!(removal(&phone), Removal::Underway);
    let orders = says(&mut phone, 1, Removable::Removed);
    let number = asked(&orders, "policies.list");
    let mut without = truth();
    without.rules.clear();
    let _ = phone.answers(number, &without.policies(&Samples::new()));
    assert!(matches!(phone.policies(), Part::Is(its) if its.no_rules));
    // The list shows no rules, so nobody has to read any for it.
    let list = OnConnections::Goes(ConnectionsAt::List);
    let orders = phone.hears(Event::Input(PAGE, list));
    assert!(orders.contains(&Order::ServiceRules(PAGE, None)));
}

/// The app has ended, and the screen opens the page once more with the mark of the row that was tapped.
#[test]
fn a_row_from_before_the_start_does_not_open_another_sign_in() {
    let mut phone = Phone::new(Connections::new(Random::system()), facts(&[studio()]));
    let orders = phone.hears(Event::Opened(PAGE, ConnectionsAt::List));
    let _ = phone.has_the_list(asked(&orders, OVERVIEW), &truth());
    let row = &phone.page().list.rows[0];
    let tapped = OpenConnection {
        key: row.key.clone(),
        seen: Some(row.seen),
    };
    for (account, standing) in [(1, Standing::Here), (2, Standing::Gone)] {
        let mut phone = Phone::new(Connections::new(Random::system()), facts(&[studio()]));
        let at = ConnectionsAt::Tools(tapped.clone());
        let orders = phone.hears(Event::Opened(PAGE, at));
        let its = Truth { account, ..truth() };
        let _ = phone.has_the_list(asked(&orders, OVERVIEW), &its);
        assert_eq!(phone.page().one.as_ref().expect("it").standing, standing);
    }
}

/// A computer that surely doesn't offer the list isn't asked, and one that is asked in vain isn't silent for ever.
#[test]
fn what_is_not_offered_is_not_asked_until_it_is() {
    let older = Computer {
        offers: Offers::new([], true),
        ..studio()
    };
    let (mut phone, orders) = opened(older);
    assert!(asks_nothing(&orders));
    let standing = |phone: &Screen| {
        phone
            .page()
            .one
            .as_ref()
            .expect("the page")
            .standing
            .clone()
    };
    assert_eq!(standing(&phone), Standing::CantRead);
    // It was updated.
    let orders = phone.learns(facts(&[studio()]));
    let number = asked(&orders, OVERVIEW);
    let _ = phone.hears(Event::Answered(number, Err(Failure::TooSlow)));
    assert_eq!(standing(&phone), Standing::NotAnswering);
}
