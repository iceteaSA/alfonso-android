//! Computers that answer, and the pages that come out.

pub use phone_connections::*;
pub use serde_json::{Value, json};

pub const NAMES: [&str; 3] = ["studio", "mbp", "attic"];

pub fn key(computer: usize) -> ComputerKey {
    ComputerKey::from(format!("key-of-{}", NAMES[computer]))
}

pub fn computer(index: usize) -> Computer {
    Computer {
        key: key(index),
        name: NAMES[index].into(),
    }
}

/// What the phone knows of a computer that can't say yet how far a rule reaches, so that each rule goes out as it is.
pub fn older(index: usize) -> Here {
    Here {
        computer: std::sync::Arc::new(SheetComputer {
            key: key(index),
            name: NAMES[index].into(),
            mark: None,
        }),
        session: Some(1),
        prepares: false,
        place: phone_signed::Place::default(),
        signer: None,
        tap_key: None,
        ahead: None,
    }
}

pub fn fonso(id: &str, name: &str, on: usize) -> Fonso {
    Fonso {
        id: id.into(),
        name: name.into(),
        on: Some(key(on)),
    }
}

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

pub fn without(mut value: Value, name: &str) -> Value {
    value.as_object_mut().expect("an object").remove(name);
    value
}

/// The connection `mail` of the person's own.
pub fn row(id: &str) -> Value {
    json!({
        "connection_id": id, "app_key": "gmail", "name": "Gmail", "account": "work", "owner": "direct",
        "state": "active", "credential": "oauth:gmail:work",
    })
}

/// A server that the person has added, with so many tools that wait.
pub fn server_row(id: &str, waiting: u64) -> Value {
    json!({
        "connection_id": id, "app_key": "added__docs", "name": "Docs", "owner": "direct", "state": "active",
        "credential": null, "origin": "added", "plugin": "@local/plugin-docs", "url": "https://docs.example.test/mcp",
        "enabled_for": 1, "tools": {"held": waiting, "usable": 1},
    })
}

pub fn overview(digest: &str, rows: &[Value]) -> Value {
    json!({"digest": digest, "connections": rows, "bots": [], "search": []})
}

/// The setting of an action, with or without a word of its own.
pub fn policy(action: &str, setting: Option<&str>, in_force: &str, targets: &[&str]) -> Value {
    json!({
        "action": action, "title": format!("The action {action}"), "setting": setting, "in_force": in_force,
        "default": "ask_first", "targets": targets, "words": {"to": format!("{action} to"), "does": "does"},
    })
}

/// The setting of all others.
pub fn others(setting: Option<&str>) -> Value {
    json!({
        "action": "*", "title": "Actions without their own setting", "setting": setting, "in_force": null,
        "default": null, "targets": [],
    })
}

pub fn rule(id: &str, effect: &str, address: &str) -> Value {
    json!({
        "id": id, "action": "send", "title": "Send", "effect": effect, "holder": {"kind": "any_local"},
        "target": {"kind": "email", "scope": "exact", "value": address},
    })
}

pub fn policies(rows: &[Value], rules: &[Value]) -> Value {
    json!({"policies": rows, "rules": rules})
}

/// What most pages have: an action with addresses and one without.
pub fn plain_policies() -> Value {
    policies(
        &[
            policy("send", None, "ask_first", &["email"]),
            policy("read", None, "ask_first", &[]),
        ],
        &[],
    )
}

pub fn tool(name: &str, revision: u32, status: &str) -> Value {
    let tool = json!({
        "name": name, "title": format!("The tool {name}"), "description": "What the server says", "label": "read",
        "label_source": "server", "revision": format!("sha256:{name}{revision}"), "status": status, "tags": [],
    });
    match status {
        "held" => with(tool, json!({"held_reason": "new_tool_requires_approval"})),
        _ => tool,
    }
}

pub fn tools(rows: &[Value]) -> Value {
    json!({"listing": "listed", "tools": rows})
}

/// A use of the action "Send".
pub fn one_use(id: u64) -> Value {
    json!({
        "journal_id": id, "ts": 1_000 + id, "title": "Send", "holder": {"kind": "agent", "agent_id": "ada"},
        "targets": [{"kind": "email", "value": "bob@x.test", "rule_id": null}], "verdict_code": "allowed",
        "reason_code": "credential_resolved", "outcome_code": null, "rule_id": null,
    })
}

/// A page of the history with these uses, and from where it goes on.
pub fn uses(ids: impl IntoIterator<Item = u64>, next: Option<u64>) -> Value {
    let entries: Vec<Value> = ids.into_iter().map(one_use).collect();
    json!({"entries": entries, "next_cursor": next})
}

pub fn words(words: Option<&TheirWords>) -> Option<&str> {
    words.map(TheirWords::as_str)
}

/// The parts of a name with dots between them.
pub fn name(title: &Title) -> String {
    let parts = [&title.name, &title.purpose, &title.account, &title.address];
    let parts: Vec<&str> = (parts.into_iter().flatten())
        .map(TheirWords::as_str)
        .collect();
    parts.join(" · ")
}

/// The pages, and what they want that nobody has done yet.
pub struct Bench {
    pub all: Connections,
    pub orders: Vec<Order>,
}

impl Bench {
    /// So many paired computers, with Ada on the first and Bo on the second.
    pub fn new(computers: usize) -> Self {
        let mut bench = Self {
            all: Connections::new(),
            orders: Vec::new(),
        };
        bench.does(Event::Computers((0..computers).map(computer).collect()));
        for index in 0..computers {
            bench.does(Event::Here(older(index)));
        }
        bench.does(Event::Fonsos(vec![
            fonso("ada", "Ada", 0),
            fonso("bo", "Bo", 1),
        ]));
        bench
    }

    /// The page of a connection of the first computer, with everything answered.
    pub fn opened(row: &Value, policies: &Value) -> Self {
        let mut bench = Self::new(1);
        bench.opens(0, row["connection_id"].as_str().expect("an id"));
        bench.hears(
            "connections.overview",
            &overview("d1", std::slice::from_ref(row)),
        );
        bench.hears("policies.list", policies);
        bench.hears("audit.list", &uses([], None));
        bench
    }

    /// The tools of a server that the person has added, with everything answered.
    pub fn with_tools(rows: &[Value]) -> Self {
        let mut bench = Self::new(1);
        bench.opens(0, "docs");
        bench.does(Event::Front(Some(Front::Tools)));
        bench.orders.clear();
        bench.does(Event::Pull);
        bench.hears(
            "connections.overview",
            &overview("d1", &[server_row("docs", 1)]),
        );
        bench.hears("connections.tools", &tools(rows));
        bench
    }

    pub fn does(&mut self, event: Event<'_>) {
        let orders = self.all.handle(event);
        self.orders.extend(orders);
    }

    pub fn opens(&mut self, computer: usize, id: &str) {
        let key = ConnectionKey {
            computer: key(computer),
            id: id.into(),
        };
        self.does(Event::Open { key, seen: None });
        self.does(Event::Front(Some(Front::Connection)));
    }

    /// What is asked and has no answer yet, in its order.
    pub fn asked(&self) -> Vec<&'static str> {
        let asks = self.orders.iter().filter_map(|order| match order {
            Order::Ask(ask) => Some(ask.operation),
            _ => None,
        });
        asks.collect()
    }

    /// Takes the oldest question of this kind out.
    pub fn take(&mut self, operation: &str) -> Ask {
        let is_it = |order: &Order| matches!(order, Order::Ask(ask) if ask.operation == operation);
        let at = self.orders.iter().position(is_it);
        let at = at.unwrap_or_else(|| panic!("{operation} isn't asked: {:?}", self.asked()));
        match self.orders.remove(at) {
            Order::Ask(ask) => ask,
            _ => unreachable!(),
        }
    }

    /// The oldest question of this kind is answered.
    pub fn hears(&mut self, operation: &str, body: &Value) {
        let ask = self.take(operation);
        self.answers(&ask, body);
    }

    pub fn answers(&mut self, ask: &Ask, body: &Value) {
        self.does(Event::Heard(
            ask.id,
            Came::Answer(body.to_string().as_bytes()),
        ));
    }

    /// The oldest question of this kind gets no answer.
    pub fn is_silent(&mut self, operation: &str) {
        let ask = self.take(operation);
        self.does(Event::Heard(ask.id, Came::NoAnswer));
    }

    /// The only change that wants to go out.
    pub fn call(&mut self) -> Call {
        let is_it = |order: &Order| matches!(order, Order::Change(_));
        let at = self.orders.iter().position(is_it).expect("a change");
        let Order::Change(call) = self.orders.remove(at) else {
            unreachable!()
        };
        assert!(!self.orders.iter().any(is_it), "one at a time");
        call
    }

    pub fn has_call(&self) -> bool {
        (self.orders.iter()).any(|order| matches!(order, Order::Change(_)))
    }

    /// The list is read before the change goes out, and says the same as before.
    pub fn goes_out(&mut self, row: &Value) -> Call {
        self.hears(
            "connections.overview",
            &overview("d1", std::slice::from_ref(row)),
        );
        self.call()
    }

    pub fn ends(&mut self, call: &Call, body: &Value) {
        self.does(Event::Ended(
            call.id,
            End::Answer(body.to_string().as_bytes()),
        ));
    }

    pub fn is_refused(&mut self, call: &Call, code: &str) {
        self.does(Event::Ended(
            call.id,
            End::Refused {
                code,
                detail: None,
                message: None,
            },
        ));
    }

    pub fn page(&self) -> ConnectionPage {
        self.all.connection().expect("an open connection")
    }

    pub fn policies(&self) -> Policies {
        match self.page().policies {
            Part::Is(policies) => policies,
            other => panic!("no settings: {other:?}"),
        }
    }

    pub fn setting(&self, action: &str) -> SettingRow {
        let settings = self.policies().settings;
        let mut its = settings
            .into_iter()
            .filter(|row| row.action.as_deref() == Some(action));
        its.next()
            .unwrap_or_else(|| panic!("no setting for {action}"))
    }

    /// The person chooses this for an action, as it stands on the screen.
    pub fn sets(&mut self, action: &str, effect: Effect) {
        let row = self.setting(action);
        self.does(Event::Set {
            action: action.into(),
            stamp: row.stamp,
            effect,
        });
    }

    pub fn state(&self) -> Option<ChangeState> {
        self.page().change.map(|change| change.state)
    }

    pub fn tools(&self) -> Tools {
        match self.all.tools().expect("an open connection").tools {
            Part::Is(tools) => tools,
            other => panic!("no tools: {other:?}"),
        }
    }

    pub fn draft(&self) -> DraftPage {
        self.all.draft().expect("a draft")
    }

    /// The person adds the rule as it stands on the screen.
    pub fn adds(&mut self) {
        let stamp = self.draft().stamp;
        self.does(Event::AddRule(stamp));
    }

    /// The history in short: the numbers of the uses, and `None` where there are more.
    pub fn history(&self) -> Vec<Option<u64>> {
        let items = self.all.history().expect("an open connection").items;
        let short = |item: &HistoryItem| match item {
            HistoryItem::Use(one) => Some(one.id.0),
            HistoryItem::More { .. } => None,
        };
        items.iter().map(short).collect()
    }
}

pub fn params(params: &str) -> Value {
    serde_json::from_str(params).expect("JSON")
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Runs a test with many random cases. A failing one says which it was.
pub fn cases(count: u64, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in 0..count {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
