//! The computer of the random world: three services that say what one Fonso is made of, and that change it by the rules of their
//! owners. It writes down everything that it does.

use std::collections::{BTreeMap, BTreeSet};

use phone_changes::{Answer, Call};

use crate::{computer, support::*};

/// What stands somewhere, by a name for each single thing: "code way" → "pinned". The computer and the page both give one.
pub type Truth = BTreeMap<String, String>;

pub const TOOLS: [&str; 2] = ["code", "web"];
pub const FLOWS: [&str; 2] = ["tidy", "sort"];
pub const EXTRAS: [&str; 2] = ["extra", "more"];
pub const SKILLS: [&str; 3] = ["notes", "review", "rules"];
pub const PLUGINS: [&str; 3] = ["drive", "notion", "maps"];
pub const ABILITIES: [&str; 3] = ["calendar", "mail", "contacts"];
pub const PICKS: [&str; 3] = ["all", "work", "home"];

pub struct ToolNow {
    pub checked: bool,
    pub way: &'static str,
    pub service: String,
    pub unticked: BTreeSet<String>,
}

pub struct Computer {
    pub revision: i64,
    pub tools: BTreeMap<&'static str, ToolNow>,
    /// The tools of this group can't be listed.
    pub is_catalog_away: bool,
    pub flows: BTreeMap<&'static str, bool>,
    /// The flows that are still being set up, with the key of the request.
    pub setups: BTreeMap<String, String>,
    pub skills: BTreeMap<&'static str, Option<String>>,
    pub inventory: u32,
    /// What was answered under each key.
    keys: BTreeMap<String, Result<i64, &'static str>>,
    /// The permission of each plugin that is on.
    pub plugins: BTreeMap<&'static str, Option<String>>,
    permissions: u32,
    pub abilities: BTreeMap<&'static str, Option<BTreeSet<String>>>,
    pub organizer_changes: bool,
    pub ability_changes: BTreeSet<String>,
    pub can_save_ability_changes: bool,
    pub digest: u32,
    pub has_home: bool,
    pub at_once: Option<usize>,
    pub is_moving: bool,
    pub is_elsewhere: bool,
    /// Which services don't run.
    pub down: BTreeSet<&'static str>,
    /// The time of day. The records are made at it.
    pub now: Millis,
    /// Its Service Connections prepares permissions for other computers. An older one doesn't know the question.
    pub can_prepare: bool,
    /// It has other computers for which a permission can count.
    pub has_others: bool,
    /// Service Connections has heard of the phone's key.
    pub knows_the_key: bool,
    /// Which version of each plugin is installed. It stands in the line that the person reads.
    pub versions: BTreeMap<&'static str, u32>,
    /// The shared grants applied here, by plugin.
    shared: BTreeMap<&'static str, String>,
    /// The plugins whose shared permissions are still applied on the other computer.
    pub elsewhere: BTreeSet<&'static str>,
    records: u32,
    /// Records that count here already or were ended by turning the plugin off. A second time they do nothing.
    settled: BTreeSet<String>,
    /// Records that this computer has prepared for something else than what it was asked for. Nobody may ever sign them.
    pub wrong: BTreeSet<String>,
    /// What Approvals has taken and will bring to Service Connections in a while: the container, by the record's id.
    pub published: BTreeMap<String, String>,
    /// The single things that the request which is served just now has changed.
    pub done: Vec<(String, String)>,
}

/// What a request leads to.
pub enum Served {
    Answer(Answer),
    /// The person has to say yes first.
    AsksThePerson,
}

fn refuse(code: &str, detail: Value) -> Served {
    Served::Answer(Answer::Refused {
        code: code.into(),
        detail: (!detail.is_null()).then(|| detail.to_string().into_bytes()),
        message: None,
    })
}

fn says(body: Value) -> Served {
    Served::Answer(Answer::Body(
        json!({ "result": body }).to_string().into_bytes(),
    ))
}

/// Service Connections refuses in one, too.
fn error(code: &str) -> Served {
    let body = json!({"error": {"code": code}}).to_string();
    Served::Answer(Answer::Body(body.into_bytes()))
}

/// What a signed permission is about.
#[derive(Clone, Debug)]
pub struct Record {
    pub id: String,
    pub name: &'static str,
    /// What it lets the Fonso do, as it stands in the line.
    pub label: String,
}

pub fn record(container: &str) -> Record {
    let payload = computer::payload_of(container);
    let text = |value: &Value| value.as_str().expect("a text").to_owned();
    let package = text(&payload["rows"][0]["subject"]["id"]);
    let name = package.trim_start_matches("@example/");
    let name = PLUGINS.into_iter().find(|its| *its == name);
    Record {
        id: text(&payload["grant_id"]),
        name: name.unwrap_or("mail"),
        label: text(&payload["rows"][0]["actions"][0]["label"]),
    }
}

/// The services of the abilities refuse in the body of an answer.
fn outcome(code: &str, detail: Value) -> Served {
    let mut body = json!({ "outcome": code });
    if !detail.is_null() {
        body["detail"] = detail;
    }
    Served::Answer(Answer::Body(body.to_string().into_bytes()))
}

fn tools_of(tag: &str, service: &str) -> Vec<String> {
    match (tag, service) {
        ("web", _) | (_, "two") => vec!["grep".into()],
        _ => vec![format!("{tag}_a"), format!("{tag}_b")],
    }
}

fn fleet_row_key(name: &str) -> String {
    format!("computer|connection:@example/{name}|*")
}

fn joined<'a>(names: impl IntoIterator<Item = &'a String>) -> String {
    let names: Vec<&str> = names.into_iter().map(|name| &**name).collect();
    names.join(",")
}

impl Computer {
    pub fn new() -> Self {
        let tool = |checked, service: &str| ToolNow {
            checked,
            way: "direct",
            service: service.into(),
            unticked: BTreeSet::new(),
        };
        Self {
            revision: 1,
            tools: [("code", tool(true, "one")), ("web", tool(false, "four"))].into(),
            is_catalog_away: false,
            flows: [
                ("tidy", true),
                ("sort", false),
                ("extra", false),
                ("more", false),
            ]
            .into(),
            setups: BTreeMap::new(),
            skills: [
                ("notes", None),
                ("review", Some("pinned".into())),
                ("rules", None),
            ]
            .into(),
            inventory: 1,
            keys: BTreeMap::new(),
            plugins: [
                ("drive", None),
                ("notion", Some("plx_0".into())),
                ("maps", None),
            ]
            .into(),
            permissions: 0,
            abilities: [
                ("calendar", None),
                ("mail", Some(["work".to_owned()].into())),
                ("contacts", None),
            ]
            .into(),
            organizer_changes: false,
            ability_changes: BTreeSet::new(),
            can_save_ability_changes: true,
            digest: 1,
            has_home: true,
            at_once: Some(3),
            is_moving: false,
            is_elsewhere: false,
            down: BTreeSet::new(),
            done: Vec::new(),
            now: 0,
            can_prepare: true,
            has_others: true,
            knows_the_key: true,
            versions: PLUGINS.map(|name| (name, 1)).into(),
            shared: BTreeMap::new(),
            elsewhere: BTreeSet::new(),
            records: 0,
            settled: BTreeSet::new(),
            wrong: BTreeSet::new(),
            published: BTreeMap::new(),
        }
    }

    pub fn truth(&self) -> Truth {
        let mut truth = Truth::new();
        for (tag, tool) in &self.tools {
            truth.insert(format!("{tag} checked"), tool.checked.to_string());
            truth.insert(format!("{tag} way"), tool.way.into());
            truth.insert(format!("{tag} service"), tool.service.clone());
            truth.insert(format!("{tag} unticked"), joined(&tool.unticked));
        }
        for (package, on) in &self.flows {
            truth.insert(format!("flow {package}"), on.to_string());
        }
        for (id, chosen) in &self.skills {
            truth.insert(
                format!("skill {id}"),
                chosen.clone().unwrap_or("search".into()),
            );
        }
        for (name, permission) in &self.plugins {
            truth.insert(format!("plugin {name}"), permission.is_some().to_string());
        }
        for (id, picks) in &self.abilities {
            let picks = picks.as_ref().map_or("off".into(), joined);
            truth.insert(format!("ability {id}"), picks);
            truth.insert(
                format!("ability_changes {id}"),
                self.ability_changes.contains(*id).to_string(),
            );
        }
        truth
    }

    fn options(&self) -> impl Iterator<Item = &'static str> {
        let has_home = self.has_home;
        PICKS
            .into_iter()
            .filter(move |pick| has_home || *pick != "home")
    }

    pub fn turn_on_plugin(&mut self, name: &str) {
        self.permissions += 1;
        let permission = format!("plx_{}", self.permissions);
        *self.plugins.get_mut(name).expect("a plugin") = Some(permission);
        self.shared.remove(name);
        self.elsewhere.remove(name);
    }

    /// Ends the permission on both computers, also if its record is still on the way.
    pub fn turn_off_plugin(&mut self, name: &'static str) {
        self.elsewhere.remove(name);
        self.turn_off_plugin_here(name);
    }

    fn turn_off_plugin_here(&mut self, name: &'static str) {
        self.plugins.insert(name, None);
        self.shared.remove(name);
        let is_its = |container: &String| record(container).name == name;
        let ended = self.published.extract_if(.., |_, its| is_its(its));
        self.settled.extend(ended.map(|(id, _)| id));
    }

    /// Another version is installed. What was signed for the old one doesn't count any more.
    pub fn update_plugin(&mut self, name: &'static str) {
        *self.versions.get_mut(name).expect("a plugin") += 1;
        if self.shared.contains_key(name) {
            self.turn_off_plugin(name);
        }
    }

    /// What stands in the line of the version that is installed.
    fn label(&self, name: &str) -> String {
        format!("Read version {}", self.versions[name])
    }

    /// Service Connections takes a signed permission in, from the page or from Approvals. Gives the code of its refusal.
    pub fn takes(&mut self, container: &str) -> Result<(), &'static str> {
        let its = record(container);
        assert!(
            !self.wrong.contains(&its.id),
            "nobody may sign this: {its:?}"
        );
        if self.settled.contains(&its.id) {
            return Ok(());
        }
        if its.label != self.label(its.name) {
            return Err("grant_changed");
        }
        self.turn_on_plugin(its.name);
        self.shared.insert(its.name, its.id.clone());
        self.elsewhere.insert(its.name);
        self.published.remove(&its.id);
        self.settled.insert(its.id);
        self.done
            .push((format!("plugin {}", its.name), "true".into()));
        Ok(())
    }

    fn prepare(&mut self, params: &Value) -> Served {
        if !self.can_prepare {
            return refuse("unknown_method", Value::Null);
        }
        if !self.has_others {
            return says(only_here());
        }
        let package = params["package"].as_str().expect("a package");
        let name = package.trim_start_matches("@example/");
        self.records += 1;
        let id = format!("{:032x}", self.records);
        // Now and then it's one for another plugin.
        let is_wrong = self.records.is_multiple_of(23);
        let of = if is_wrong { "mail" } else { name };
        if is_wrong {
            self.wrong.insert(id.clone());
        }
        says(on_both(&id, of, &self.label(name), self.now))
    }

    fn revoke_plugin(&mut self, params: &Value, mut pends: bool) -> Served {
        let all = params["scope"] == "all_computers";
        let target = if all { &params["targets"][0] } else { params };
        assert_eq!(target["module"], "plexus");
        let id = target["id"].as_str().expect("an id");
        let answer = |outcome| {
            if all {
                says(json!({"results": [{"module": "plexus", "id": id, "outcome": outcome}]}))
            } else {
                says(json!({"outcome": outcome}))
            }
        };
        let its = self
            .plugins
            .iter()
            .find(|(_, it)| it.as_deref() == Some(id));
        let Some((&name, _)) = its else {
            return answer("already_gone");
        };
        if all {
            let grant = self.shared.get(name);
            if grant.map(String::as_str) != target["grant_id"].as_str()
                || target["row_key"] != fleet_row_key(name)
            {
                return answer("row_changed");
            }
        } else if self.shared.contains_key(name) {
            // A local revoke leaves the other computer's grant in place.
            pends = false;
        }
        self.done.push((format!("plugin {name}"), "false".into()));
        if pends {
            return answer("pending");
        }
        if all {
            self.turn_off_plugin(name);
        } else {
            self.turn_off_plugin_here(name);
        }
        answer("revoked")
    }

    /// Which service an operation belongs to.
    pub fn service(operation: &str) -> &'static str {
        match operation {
            it if it.starts_with("plugin_access") => "plexus",
            it if it.starts_with("ability_access") => "cerebellum",
            it if it.starts_with("permissions") || it.starts_with("fleet") => "cingulate",
            _ => "prefrontal",
        }
    }

    /// Serves a request. `has_said_yes` is only true after [`Served::AsksThePerson`]. `sets_up` makes the setup of a flow take a
    /// while, and `pends` the end of a permission.
    pub fn serve(&mut self, call: &Call, has_said_yes: bool, sets_up: bool, pends: bool) -> Served {
        self.done.clear();
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let is_about_the_fonso = Self::service(call.operation) == "prefrontal";
        if is_about_the_fonso && self.is_elsewhere {
            return refuse("agent_held_elsewhere", Value::Null);
        }
        match call.operation {
            "agent.configuration" => says(self.configuration()),
            "agent.configure" => self.configure(&params, sets_up),
            "plugin_access.list" => {
                let rows = self.plugins.iter().map(|(name, it)| {
                    let mut row = plugin(name, it.as_deref());
                    if self.shared.contains_key(name) {
                        row["shared"] = true.into();
                    }
                    row
                });
                says(json!({"plugins": rows.collect::<Vec<_>>()}))
            }
            "plugin_access.prepare" => self.prepare(&params),
            "permissions.list_all" => {
                assert_eq!(params, json!({}));
                let grants: Vec<Value> = self.shared.iter().map(|(name, grant_id)| json!({
                    "id": self.plugins[name], "module": "plexus", "scope": "plugin_access",
                    "scope_label": name, "subject_label": name, "agent_id": "agent_1",
                    "holder": {"agent_id": "agent_1", "kind": "agent"},
                    "fleet": {"grant_id": grant_id, "row_key": fleet_row_key(name), "revoke_all": true}
                })).collect();
                says(json!({"modules": [{"module": "plexus", "status": "ok", "grants": grants}]}))
            }
            "fleet.record_publish" => {
                let containers = params["containers_b64url"].as_array().expect("a list");
                let rows = containers.iter().map(|container| {
                    let container = container.as_str().expect("a text");
                    let its = record(container);
                    assert!(
                        !self.wrong.contains(&its.id),
                        "nobody may sign this: {its:?}"
                    );
                    if !self.settled.contains(&its.id) {
                        self.published.insert(its.id.clone(), container.to_owned());
                    }
                    json!({"id": its.id, "record_digest": "d", "state": "queued"})
                });
                says(json!({"records": rows.collect::<Vec<_>>()}))
            }
            "plugin_access.grant" if params["container_b64url"].is_string() => {
                if !self.knows_the_key {
                    return error("signer_unknown");
                }
                match self.takes(params["container_b64url"].as_str().expect("a text")) {
                    Ok(()) => says(json!({"state": "granted"})),
                    Err(code) => error(code),
                }
            }
            "plugin_access.grant" if !has_said_yes => Served::AsksThePerson,
            "plugin_access.grant" => {
                let package = params["package"].as_str().expect("a package");
                let name = package.trim_start_matches("@example/").to_owned();
                self.turn_on_plugin(&name);
                self.done.push((format!("plugin {name}"), "true".into()));
                says(json!({"state": "granted"}))
            }
            "permissions.revoke" => self.revoke_plugin(&params, pends),
            "ability_access.list" => {
                let rows = self.abilities.iter().map(|(id, it)| {
                    let mut row = ability(id, it.is_some());
                    if self.offers_changes(id) {
                        row["changes"] = self.ability_changes.contains(*id).into();
                    }
                    row
                });
                let mut list = json!({"abilities": rows.collect::<Vec<_>>()});
                if let Some(max) = self.at_once {
                    list["grant_items"] = json!({ "max": max });
                }
                says(list)
            }
            "ability_access.choices" => {
                let id = params["ability"].as_str().expect("an id");
                let mut its = choices(None);
                its["reach_digest"] = format!("sha256:{}", self.digest).into();
                if !self.has_home {
                    its["sections"][0]["options"]
                        .as_array_mut()
                        .unwrap()
                        .remove(2);
                }
                if let Some(picks) = &self.abilities[id] {
                    let there: Vec<&str> = self
                        .options()
                        .filter(|pick| picks.contains(*pick))
                        .collect();
                    its["picks"] = json!({ "calendar": there });
                }
                says(its)
            }
            "ability_access.grant" => self.grant(&params, has_said_yes),
            "ability_access.revoke" => {
                let id = params["ability"].as_str().expect("an id");
                *self.abilities.get_mut(id).expect("an ability") = None;
                self.ability_changes.remove(id);
                self.done.push((format!("ability {id}"), "off".into()));
                says(json!({"state": "none"}))
            }
            // Nothing of these can be changed on the page.
            "worker.roles" => says(json!({"contracts": []})),
            "project.get_pack" => says(json!({"state": "unset"})),
            "session_data.read" => says(json!({"state": "waiting"})),
            other => panic!("nobody serves {other}"),
        }
    }

    fn offers_changes(&self, id: &str) -> bool {
        self.organizer_changes && matches!(id, "calendar" | "contacts")
    }

    pub fn turns_on_calendar_changes(&mut self) {
        self.organizer_changes = true;
        self.abilities
            .insert("calendar", Some(["work".into()].into()));
        self.ability_changes.insert("calendar".into());
    }

    fn grant(&mut self, params: &Value, has_said_yes: bool) -> Served {
        let items = match params["items"].as_array() {
            Some(items) => {
                assert!(items.len() > 1 && Some(items.len()) <= self.at_once);
                items.clone()
            }
            None => vec![params.clone()],
        };
        let digest = format!("sha256:{}", self.digest);
        let mut wrong = Vec::new();
        let mut widens = false;
        for item in &items {
            let id = item["ability"].as_str().expect("an id");
            let changes = item["changes"].as_bool();
            let saved = self.ability_changes.contains(id);
            let offers = self.offers_changes(id);
            if !offers && item.get("changes").is_some() {
                return outcome(
                    "invalid_request",
                    json!({"ability": id, "field": "changes"}),
                );
            }
            if saved && changes.is_none() {
                return outcome("ability_changes_required", json!({"ability": id}));
            }
            let picks = item["picks"]["calendar"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            assert!((1..=2).contains(&picks.len()), "{item}");
            let is_offered = |pick: &Value| self.options().any(|it| *pick == it);
            widens |= !offers
                || changes == Some(true) && !saved
                || self.abilities[id].as_ref().is_none_or(|saved| {
                    picks
                        .iter()
                        .any(|pick| !saved.contains(pick.as_str().expect("a pick")))
                });
            if item["reach_digest"] != digest {
                wrong.push(item["ability"].clone());
            } else if !picks.iter().all(is_offered) {
                let detail =
                    json!({"field": "picks", "reason": "not_offered", "ability": item["ability"]});
                return outcome("invalid_request", detail);
            }
        }
        if let Some(first) = wrong.first() {
            let mut detail = json!({ "ability": first });
            if wrong.len() > 1 {
                detail["abilities"] = wrong.clone().into();
            }
            return outcome("ability_changed", detail);
        }
        if widens && !has_said_yes {
            return Served::AsksThePerson;
        }
        let mut replies = Vec::new();
        for item in &items {
            let id = item["ability"].as_str().expect("an id");
            let picks = item["picks"]["calendar"].as_array().expect("a list").iter();
            let picks: BTreeSet<String> = picks.map(|it| it.as_str().unwrap().to_owned()).collect();
            self.done.push((format!("ability {id}"), joined(&picks)));
            *self.abilities.get_mut(id).expect("an ability") = Some(picks);
            let mut reply = json!({"ability": id, "state": "granted"});
            if self.offers_changes(id) {
                let asked = item["changes"].as_bool().unwrap_or(false);
                let saved =
                    asked && (self.can_save_ability_changes || self.ability_changes.contains(id));
                if saved {
                    self.ability_changes.insert(id.into());
                } else {
                    self.ability_changes.remove(id);
                }
                if item.get("changes").is_some() && asked == saved {
                    self.done
                        .push((format!("ability_changes {id}"), saved.to_string()));
                }
                reply["changes"] = saved.into();
            }
            replies.push(reply);
        }
        if params["items"].is_null() {
            let mut reply = replies.remove(0);
            reply.as_object_mut().unwrap().remove("ability");
            says(reply)
        } else {
            says(json!({"items": replies}))
        }
    }

    fn configuration(&self) -> Value {
        let mut rows = Vec::new();
        for (tag, now) in &self.tools {
            let mut row = tool(tag, now.checked);
            let list = |service: &str| {
                let names = tools_of(tag, service).into_iter();
                let is_its = service == now.service;
                let row = |name: String| json!({"name": name, "unticked": is_its && now.unticked.contains(&name)});
                names.map(row).collect::<Vec<Value>>()
            };
            row["delivery"] = now.way.into();
            row["served_by"] = now.service.clone().into();
            row["tools"] = list(&now.service).into();
            let candidates = if *tag == "web" {
                vec!["four"]
            } else {
                vec!["one", "two"]
            };
            row["candidate_tools"] = candidates
                .iter()
                .map(|it| ((*it).to_owned(), Value::from(list(it))))
                .collect::<serde_json::Map<_, _>>()
                .into();
            row["candidates"] = candidates.into();
            if *tag == "code" && self.is_catalog_away {
                row["state"] = "catalog_unavailable".into();
            }
            rows.push(row);
        }
        let flow = |package: &&str| {
            let on = self.flows[*package];
            let runs = self.setups.contains_key(*package);
            // While it's being set up, its row says already that it's on.
            let mut row = flow(package, on || runs);
            row["can_turn_on"] = (!on && !runs).into();
            row["can_turn_off"] = on.into();
            row
        };
        let skills = self.skills.iter().map(|(id, it)| skill(id, it.as_deref()));
        json!({"revision": self.revision, "persona": {"id": "swe"}, "capabilities": rows,
            "flows": FLOWS.iter().map(flow).collect::<Vec<_>>(),
            "other": {"capabilities": [], "flows": EXTRAS.iter().map(flow).collect::<Vec<_>>()},
            "skillInventory": {"revision": format!("s{}", self.inventory), "unavailableSources": [],
                "items": skills.collect::<Vec<_>>()}})
    }

    /// The names that stand in the list of tools twice, from two services.
    pub fn has_a_clash(&self) -> bool {
        let names = self
            .tools
            .iter()
            .filter(|(_, now)| now.checked && now.way == "direct");
        let mut names = names.flat_map(|(tag, now)| {
            let tools = tools_of(tag, &now.service).into_iter();
            tools
                .filter(|name| !now.unticked.contains(name))
                .collect::<Vec<_>>()
        });
        let mut seen = BTreeSet::new();
        names.any(|name| !seen.insert(name))
    }

    fn configure(&mut self, params: &Value, sets_up: bool) -> Served {
        let key = params["requestKey"].as_str().expect("a key").to_owned();
        match self.keys.get(&key) {
            Some(Ok(revision)) => return says(json!({ "revision": revision })),
            Some(Err(code)) => return refuse(code, json!({"code": "version_revoked"})),
            None => {}
        }
        if self.setups.values().any(|its| *its == key) {
            return refuse("flow_change_unconfirmed", json!({"retryable": true}));
        }
        if self.is_moving {
            return refuse("agent_moving", Value::Null);
        }
        if params["expectedRevision"] != self.revision {
            return refuse(
                "configuration_changed",
                json!({"currentRevision": self.revision}),
            );
        }
        let changes = params["changes"].as_array().expect("a list").clone();
        assert!(!changes.is_empty());
        let has_skills = changes.iter().any(|change| change["kind"] == "skill");
        assert_eq!(has_skills, !params["skillInventoryRevision"].is_null());
        if has_skills && params["skillInventoryRevision"] != format!("s{}", self.inventory) {
            return refuse("skill_inventory_stale", Value::Null);
        }
        for change in &changes {
            let id = change["id"].as_str().expect("an id");
            let text = |name: &str| change[name].as_str().map(str::to_owned);
            match change["kind"].as_str().expect("a kind") {
                "capability" => {
                    let now = self.tools.get_mut(id).expect("a tool");
                    if let Some(checked) = change["checked"].as_bool() {
                        now.checked = checked;
                        self.done
                            .push((format!("{id} checked"), checked.to_string()));
                    }
                    if let Some(way) = text("delivery") {
                        now.way = Way::ALL
                            .map(|way| match way {
                                Way::Direct => "direct",
                                Way::Pinned => "pinned",
                                Way::Search => "search",
                            })
                            .into_iter()
                            .find(|word| *word == way)
                            .expect("a way");
                        self.done.push((format!("{id} way"), way));
                    }
                    if let Some(service) = text("served_by") {
                        now.service = service.clone();
                        now.unticked.clear();
                        self.done.push((format!("{id} service"), service));
                    }
                    if let Some(names) = change["unticked_tools"].as_array() {
                        now.unticked = names
                            .iter()
                            .map(|it| it.as_str().unwrap().to_owned())
                            .collect();
                        let there = tools_of(id, &now.service);
                        assert!(now.unticked.iter().all(|name| there.contains(name)));
                        self.done
                            .push((format!("{id} unticked"), joined(&now.unticked)));
                    }
                }
                "flow" => {
                    let on = change["checked"].as_bool().expect("yes or no");
                    let is_new = EXTRAS.contains(&id) && on;
                    if is_new && changes.len() > 1 {
                        panic!("a flow to add goes alone: {params}");
                    }
                    if is_new && self.setups.contains_key(id) {
                        return refuse("flow_change_pending", Value::Null);
                    }
                    self.done.push((format!("flow {id}"), on.to_string()));
                    if is_new && sets_up {
                        self.setups.insert(id.into(), key);
                        return refuse("flow_change_unconfirmed", json!({"retryable": true}));
                    }
                    *self.flows.get_mut(id).expect("a flow") = on;
                }
                _ => {
                    let wish = text("delivery").expect("a choice");
                    let shown = if wish == "default" {
                        "search".into()
                    } else {
                        wish.clone()
                    };
                    self.done.push((format!("skill {id}"), shown));
                    let chosen = (wish != "default").then_some(wish);
                    *self.skills.get_mut(id).expect("a skill") = chosen;
                }
            }
        }
        if has_skills {
            self.inventory += 1;
        }
        self.revision += 1;
        self.keys.insert(key, Ok(self.revision));
        says(json!({ "revision": self.revision }))
    }

    /// The setup of a flow has ended.
    pub fn is_set_up(&mut self, package: &'static str, is_fine: bool) {
        let Some(key) = self.setups.remove(package) else {
            return;
        };
        if is_fine {
            self.flows.insert(package, true);
            self.revision += 1;
            self.keys.insert(key, Ok(self.revision));
        } else {
            self.keys.insert(key, Err("flow_change_refused"));
        }
    }
}
