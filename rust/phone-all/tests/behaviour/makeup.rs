//! What a Fonso is made of, in the toy world: computers that answer as the recorded samples do, a person who changes everything that can
//! be changed, and somebody else who does so at the same time.
//!
//! **After each save the computers are compared with what the page says.** What was marked when the person tapped "Save" is read from the
//! draft that the page gives to the screen, so nothing here relies on the rules that made the page.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::{Arc, LazyLock};

use phone_all::{Makeup, MakeupPage, OnMakeup, OpenMakeup};
use phone_approval::Signer;
use phone_changes::Tap as KnownTap;
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Change, ChatOf, Computer, ComputerId, ComputerKey, Event, Facts, Failure, Feature,
    FleetRow, Fonso, FonsoId, Millis, NotHere, Number, Order, Portrait, PortraitSize, Random,
    Sentence, SignEnd, SigningHere, TapEnd, Whose,
};
use phone_makeup::{
    Group, Hold, Job, Key, Line, Memory, NotSigned, Place, PluginNote, RefusedAt, Remark, Row,
    Said as Says, SheetState, SkillWish, State, Summary, Tab, Tap, Use, Way, phone_signed,
};
use serde_json::{Value, json};

use crate::by_hand::{
    PAGE, Phone, TOO_OLD, computer, facts, fonso, key, later, publish_call, refused_with_a_reason,
    row as row_of, words,
};
use crate::records;

// What the computers say, in the form of the recorded answers

fn sample(text: &str) -> Value {
    serde_json::from_str(text).expect("a sample")
}

macro_rules! samples {
    ($($name:ident = $file:literal;)*) => {
        $(static $name: LazyLock<Value> =
            LazyLock::new(|| sample(include_str!(concat!("../../../", $file))));)*
    };
}

samples! {
    CONFIGURATIONS = "phone-makeup/fixtures/agent-configuration-v1/samples.json";
    SKILL_CHANGES = "phone-makeup/fixtures/agent-configuration-skills-v1/skill-changes.json";
    PLUGIN_LISTS = "phone-makeup/fixtures/plugin-access-v1/list-two-grants.json";
    PLUGIN_GRANT = "phone-makeup/fixtures/plugin-access-v1/paired-grant.json";
    PLUGIN_REFUSALS = "phone-makeup/fixtures/plugin-access-v1/switch-confirmation-refusals.json";
    SIGNER_UNKNOWN =
        "phone-makeup/fixtures/shared-permissions-writing-v1/switch-grant-signer-unknown.json";
    GRANT_CHANGED =
        "phone-makeup/fixtures/shared-permissions-writing-v1/switch-grant-changed.json";
    ABILITY_LIST = "phone-makeup/fixtures/ability-access-v1/management/list.granted.reply.json";
    CHOICES = "phone-makeup/fixtures/ability-access-v1/management/choices.granted.reply.json";
    ABILITY_GRANT = "phone-makeup/fixtures/ability-access-v1/management/grant.reply.json";
    ABILITY_REVOKE = "phone-makeup/fixtures/ability-access-v1/management/revoke.reply.json";
    ABILITY_CHANGED = "phone-makeup/fixtures/ability-access-v1/management/ability_changed.reply.json";
    ABILITY_DECLINED =
        "phone-makeup/fixtures/ability-access-v1/management/operator_confirmation_declined.reply.json";
    ABILITIES_GRANT = "phone-makeup/fixtures/ability-access-grant-items-v1/accepted.reply.json";
    ROLES = "phone-makeup/fixtures/worker-roles-v1/persona-delegate.json";
    PACKS = "phone-makeup/fixtures/project-pack-v1/served.json";
    FLOWS = "phone-automations/fixtures/flows-phone-v1.13/overview.json";
    RUNNERS = "phone-chat/fixtures/agent-sessions-v1/session-for-harness.json";
}

fn body(answer: &Value) -> Said {
    Said::Body(answer.to_string().into())
}

/// The recorded refusal with this name. Its code has the same name.
fn refusal(name: &'static str) -> Said {
    let reply = &CONFIGURATIONS[name]["reply"];
    assert_eq!(reply["code"], name);
    let detail = &reply["detail"];
    Said::RefusedWith {
        code: name,
        detail: (!detail.is_null()).then(|| detail.to_string().into()),
        message: reply["message"].as_str().map(Into::into),
    }
}

const TOOLS: [&str; 2] = ["code", "web"];
/// Those of the persona, and those that go alone when they are added.
const OWN: [&str; 2] = ["tidy", "sort"];
const EXTRAS: [&str; 2] = ["extra", "more"];
const SKILLS: [&str; 3] = ["notes", "review", "rules"];
const PLUGINS: [&str; 3] = ["drive", "notion", "maps"];
const ABILITIES: [&str; 3] = ["calendar", "mail", "contacts"];
/// The computer that has a flow for a workspace.
const WITH_A_WORKSPACE: u32 = 3;
/// The workspace that it's for.
const WORKSPACE: &str = "workspace_phone_synthetic";

/// In which workspace a Fonso is.
#[derive(Clone, Copy, PartialEq)]
enum Seat {
    /// In the one with the flow.
    Here,
    /// In another one, or in none.
    NotHere(Option<&'static str>),
    /// Its computer has no row of it.
    NotSaid,
}

fn seat_of(fonso: &str) -> Seat {
    match fonso {
        "fonso-0" => Seat::Here,
        "fonso-1" => Seat::NotHere(None),
        "fonso-2" => Seat::NotHere(Some("workspace_other")),
        _ => Seat::NotSaid,
    }
}
const PICKS: [&str; 3] = ["all", "work", "home"];

fn package(plugin: &str) -> String {
    format!("@example/{plugin}")
}

fn has(names: &[&str], name: &str) -> bool {
    names.contains(&name)
}

/// The single tools that a service has. Two services have one with the same name.
fn tools_of(tag: &str, service: &str) -> Vec<String> {
    match (tag, service) {
        ("web", _) | (_, "two") => vec!["grep".into()],
        _ => vec![format!("{tag}_a"), format!("{tag}_b")],
    }
}

fn joined<'a>(names: impl IntoIterator<Item = &'a String>) -> String {
    let names: Vec<&str> = names.into_iter().map(String::as_str).collect();
    names.join(",")
}

/// A single thing by its name, such as "code way", and how it stands: "pinned". The computers and the page both give these.
type Things = BTreeMap<String, String>;

#[derive(Clone)]
struct ToolNow {
    is_checked: bool,
    way: String,
    service: String,
    unticked: BTreeSet<String>,
}

/// The key of the phone.
fn approval_key() -> records::Phone {
    records::Phone::new(7)
}

fn signer() -> SigningHere {
    static SIGNER: LazyLock<Signer> = LazyLock::new(|| Signer {
        key: phone_signed::PublicKey::new(&approval_key().public()).expect("a key"),
        pairing: None,
        session: None,
    });
    SigningHere::Ready(Box::new(SIGNER.clone()))
}

/// The id of the machine of the toy computer with this number.
fn machine(number: u32) -> String {
    format!("{number:032x}")
}

/// What one Fonso is made of at one computer.
struct Made {
    fonso: String,
    revision: i64,
    tools: BTreeMap<&'static str, ToolNow>,
    /// The single tools of "code" can't be listed.
    is_catalog_away: bool,
    flows: BTreeMap<&'static str, bool>,
    /// The flows that are still being set up, with the key of the request.
    setups: BTreeMap<String, String>,
    /// What was chosen for each skill, if anything was.
    skills: BTreeMap<&'static str, Option<String>>,
    inventory: u32,
    /// What was answered under each key, for a request that comes again.
    keys: BTreeMap<String, Result<i64, &'static str>>,
    /// The permission of each plugin that is on.
    plugins: BTreeMap<&'static str, Option<String>>,
    /// Those that are on for all computers.
    shared: BTreeSet<&'static str>,
    /// How often its plugins were updated. It stands in the line of what is signed.
    version: u32,
    /// Permissions that the computer has promised to end.
    pending: BTreeSet<String>,
    abilities: BTreeMap<&'static str, Option<BTreeSet<String>>>,
    digest: u32,
    has_home: bool,
    at_once: Option<usize>,
    is_moving: bool,
    /// Its computer has a flow for a workspace.
    has_a_workspace: bool,
    /// Which of its flows that run rest.
    paused: BTreeSet<String>,
    /// Somebody else has changed something of which no notice speaks, since the list was read last.
    is_plugins_news: bool,
    is_abilities_news: bool,
}

impl Made {
    fn new(fonso: String, dice: &mut Dice) -> Self {
        let tool = |is_checked, service: &str| ToolNow {
            is_checked,
            way: "direct".into(),
            service: service.into(),
            unticked: BTreeSet::new(),
        };
        let at_once = [None, Some(1), Some(2), Some(16), Some(16), Some(16)];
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
                ("notion", Some(format!("plx_{fonso}"))),
                ("maps", None),
            ]
            .into(),
            shared: BTreeSet::new(),
            version: 1,
            pending: BTreeSet::new(),
            abilities: [
                ("calendar", None),
                ("mail", Some(["work".to_owned()].into())),
                ("contacts", None),
            ]
            .into(),
            digest: 1,
            has_home: true,
            at_once: at_once[dice.below(6)],
            is_moving: false,
            has_a_workspace: false,
            paused: BTreeSet::new(),
            is_plugins_news: false,
            is_abilities_news: false,
            fonso,
        }
    }

    fn things(&self) -> Things {
        let mut things = Things::new();
        let mut put = |name: String, value: String| drop(things.insert(name, value));
        for (tag, tool) in &self.tools {
            put(format!("{tag} checked"), tool.is_checked.to_string());
            put(format!("{tag} way"), tool.way.clone());
            put(format!("{tag} service"), tool.service.clone());
            put(format!("{tag} unticked"), joined(&tool.unticked));
        }
        for (name, is_on) in &self.flows {
            put(format!("flow {name}"), is_on.to_string());
        }
        for (id, chosen) in &self.skills {
            let chosen = chosen.clone().unwrap_or("default".into());
            put(format!("skill {id}"), chosen);
        }
        for (name, permission) in &self.plugins {
            put(format!("plugin {name}"), permission.is_some().to_string());
        }
        for (id, picks) in &self.abilities {
            let picks = picks.as_ref().map_or("off".into(), joined);
            put(format!("ability {id}"), picks);
        }
        things
    }

    /// What the page says of these when nothing of it is marked. A flow says that it's on as soon as its setup has begun, and a skill
    /// without a choice shows what counts.
    fn rows(&self) -> Things {
        let mut rows = self.things();
        for name in self.setups.keys() {
            rows.insert(format!("flow {name}"), "true".into());
        }
        for (name, chosen) in &mut rows {
            if name.starts_with("skill ") && chosen == "default" {
                *chosen = "search".into();
            }
        }
        rows
    }

    fn configuration(&self) -> Value {
        let mut answer = CONFIGURATIONS["ability_flow"]["reply"].clone();
        let its = &mut answer["result"];
        let tool = its["capabilities"][1].take();
        let flow = its["flows"][0].take();
        let is_whole = |item: &&Value| item["allowed"].as_array().is_some_and(|all| all.len() == 3);
        let inventory = &SKILL_CHANGES["before_changes"]["reply"]["result"]["skillInventory"];
        let mut items = inventory["items"].as_array().expect("skills").iter();
        let skill = items.find(is_whole).expect("one that can be changed");

        let tools = self.tools.iter().map(|(tag, now)| {
            let mut row = tool.clone();
            let list = |service: &str| {
                let is_its = service == now.service;
                let names = tools_of(tag, service).into_iter();
                let row = |name: String| json!({"name": name, "unticked": is_its && now.unticked.contains(&name)});
                names.map(row).collect::<Vec<_>>()
            };
            let services: &[&str] = if *tag == "web" { &["four"] } else { &["one", "two"] };
            (row["tag"], row["title"]) = (json!(tag), json!(tag.to_uppercase()));
            (row["checked"], row["delivery"]) = (json!(now.is_checked), json!(now.way));
            (row["served_by"], row["tools"]) = (json!(now.service), json!(list(&now.service)));
            row["candidates"] = json!(services);
            let lists = services.iter().map(|one| ((*one).to_owned(), json!(list(one))));
            row["candidate_tools"] = Value::Object(lists.collect());
            if *tag == "code" && self.is_catalog_away {
                row["state"] = json!("catalog_unavailable");
            }
            row
        });
        its["capabilities"] = tools.collect();
        let flows = |names: [&str; 2]| -> Value {
            let row = |name: &str| {
                let (is_on, is_set_up) = (self.flows[name], self.setups.contains_key(name));
                let mut row = flow.clone();
                (row["package"], row["title"]) = (json!(name), json!(name.to_uppercase()));
                (row["runs"], row["flow_ids"]) = (json!("automatic"), json!([self.copy_of(name)]));
                row["checked"] = json!(is_on || is_set_up);
                row["can_turn_on"] = json!(!is_on && !is_set_up);
                row["can_turn_off"] = json!(is_on);
                row
            };
            names.into_iter().map(row).collect()
        };
        its["flows"] = flows(OWN);
        its["other"] = json!({"capabilities": [], "flows": flows(EXTRAS), "skills": []});
        let skills = self.skills.iter().map(|(id, chosen)| {
            let mut row = skill.clone();
            (row["id"], row["title"]) = (json!(id), json!(id.to_uppercase()));
            row["override"] = json!(chosen);
            row["effective"] = json!(chosen.as_deref().unwrap_or("search"));
            row
        });
        its["skillInventory"]["items"] = skills.collect();
        its["skillInventory"]["unavailableSources"] = json!([]);
        its["skillInventory"]["revision"] = json!(format!("s{}", self.inventory));
        its["revision"] = json!(self.revision);
        answer
    }

    fn copy_of(&self, flow: &str) -> String {
        format!("{}-{flow}", self.fonso)
    }

    fn plugin_list(&self) -> Value {
        let mut answer = PLUGIN_LISTS["list_before"].clone();
        let row = answer["result"]["plugins"][0].take();
        let rows = self.plugins.iter().map(|(name, permission)| {
            let mut row = row.clone();
            row["package"] = json!(package(name));
            row["title"] = json!(name);
            match permission {
                Some(id) => {
                    row["permission_id"] = json!(id);
                    if self.shared.contains(name) {
                        row["shared"] = json!(true);
                    }
                }
                None => {
                    row["state"] = json!("none");
                    row.as_object_mut().expect("a row").remove("permission_id");
                }
            }
            row
        });
        answer["result"]["plugins"] = rows.collect();
        answer
    }

    fn ability_list(&self) -> Value {
        let mut answer = ABILITY_LIST.clone();
        let its = &mut answer["result"];
        let row = its["abilities"][0].take();
        let rows = self.abilities.iter().map(|(id, picks)| {
            let mut row = row.clone();
            (row["ability"], row["title"]) = (json!(id), json!(id.to_uppercase()));
            let state = if picks.is_some() { "granted" } else { "none" };
            row["state"] = json!(state);
            row
        });
        its["abilities"] = rows.collect();
        match self.at_once {
            Some(max) => its["grant_items"] = json!({ "max": max }),
            None => drop(its.as_object_mut().expect("a list").remove("grant_items")),
        }
        answer
    }

    fn offered(&self) -> Vec<&'static str> {
        let is_there = |pick: &&str| self.has_home || *pick != "home";
        PICKS.into_iter().filter(is_there).collect()
    }

    fn digest(&self) -> String {
        format!("sha256:{}", self.digest)
    }

    fn choices(&self, ability: &str) -> Value {
        let mut answer = CHOICES.clone();
        let its = &mut answer["result"];
        let offered = self.offered();
        let option = |id: &&str| json!({"id": id, "label": id.to_uppercase()});
        its["sections"][0]["options"] = offered.iter().map(option).collect();
        its["sections"][0]["exclusive"] = json!(["all"]);
        its["reach_digest"] = json!(self.digest());
        match &self.abilities[ability] {
            Some(picks) => {
                let there: Vec<_> = offered
                    .iter()
                    .filter(|pick| picks.contains(**pick))
                    .collect();
                its["picks"] = json!({ "calendar": there });
            }
            None => drop(its.as_object_mut().expect("choices").remove("picks")),
        }
        answer
    }

    /// The flows that run for this Fonso.
    fn running(&self) -> Vec<Value> {
        let row = FLOWS["flows"][2].clone();
        let is_on = |name: &&&str| self.flows[**name];
        let names = OWN.iter().chain(&EXTRAS).filter(is_on);
        let rows = names.map(|name| {
            let mut row = row.clone();
            let id = self.copy_of(name);
            let state = if self.paused.contains(&id) {
                "disabled"
            } else {
                "enabled"
            };
            (row["state"], row["title"]) = (json!(state), json!(name.to_uppercase()));
            (row["flow_id"], row["owner"]) = (json!(id), json!(self.fonso));
            row
        });
        rows.collect()
    }

    /// Makes a change that a request asks for, with every single thing that it has changed.
    fn configures(
        &mut self,
        params: &Value,
        sets_up: bool,
        done: &mut Vec<(String, String)>,
    ) -> Said {
        let key = params["requestKey"].as_str().expect("a key").to_owned();
        let revision = |revision: i64| {
            let mut answer = CONFIGURATIONS["configure"]["reply"].clone();
            answer["result"]["revision"] = json!(revision);
            body(&answer)
        };
        match self.keys.get(&key) {
            Some(Ok(its)) => return revision(*its),
            Some(Err(code)) => return refusal(code),
            None => {}
        }
        if self.setups.values().any(|its| *its == key) {
            return refusal("flow_change_unconfirmed");
        }
        if self.is_moving {
            return refusal("agent_moving");
        }
        if params["expectedRevision"] != self.revision {
            return refusal("configuration_changed");
        }
        let changes = params["changes"].as_array().expect("changes").clone();
        let has_skills = changes.iter().any(|change| change["kind"] == "skill");
        if has_skills && params["skillInventoryRevision"] != format!("s{}", self.inventory) {
            return Said::Refused("skill_inventory_stale");
        }
        for change in &changes {
            let id = change["id"].as_str().expect("an id");
            let text = |name: &str| change[name].as_str().map(str::to_owned);
            match change["kind"].as_str().expect("a kind") {
                "capability" => {
                    let now = self.tools.get_mut(id).expect("a tool");
                    let mut put =
                        |part: &str, value: String| done.push((format!("{id} {part}"), value));
                    if let Some(is_checked) = change["checked"].as_bool() {
                        now.is_checked = is_checked;
                        put("checked", is_checked.to_string());
                    }
                    if let Some(way) = text("delivery") {
                        now.way = way.clone();
                        put("way", way);
                    }
                    if let Some(service) = text("served_by") {
                        (now.service, now.unticked) = (service.clone(), BTreeSet::new());
                        put("service", service);
                    }
                    if let Some(names) = change["unticked_tools"].as_array() {
                        let names = names.iter().filter_map(Value::as_str);
                        now.unticked = names.map(str::to_owned).collect();
                        put("unticked", joined(&now.unticked));
                    }
                }
                "flow" => {
                    let is_on = change["checked"].as_bool().expect("yes or no");
                    let is_new = is_on && has(&EXTRAS, id);
                    if is_new && changes.len() > 1 {
                        return refusal("flow_change_must_be_alone");
                    }
                    if is_new && self.setups.contains_key(id) {
                        return refusal("flow_change_pending");
                    }
                    done.push((format!("flow {id}"), is_on.to_string()));
                    if is_new && sets_up {
                        self.setups.insert(id.into(), key);
                        return refusal("flow_change_unconfirmed");
                    }
                    *self.flows.get_mut(id).expect("a flow") = is_on;
                }
                _ => {
                    let wish = text("delivery").expect("a choice");
                    done.push((format!("skill {id}"), wish.clone()));
                    let chosen = Some(wish).filter(|wish| wish != "default");
                    *self.skills.get_mut(id).expect("a skill") = chosen;
                }
            }
        }
        self.inventory += u32::from(has_skills);
        self.revision += 1;
        self.keys.insert(key, Ok(self.revision));
        revision(self.revision)
    }

    fn grants(&mut self, params: &Value, says_no: bool, done: &mut Vec<(String, String)>) -> Said {
        let items = match params["items"].as_array() {
            Some(items) => items.clone(),
            None => vec![params.clone()],
        };
        let picks = |item: &Value| -> BTreeSet<String> {
            let picks = item["picks"]["calendar"].as_array().into_iter().flatten();
            picks.filter_map(Value::as_str).map(str::to_owned).collect()
        };
        for item in &items {
            if item["reach_digest"] != self.digest() {
                let mut answer = ABILITY_CHANGED.clone();
                answer["detail"] = json!({ "ability": item["ability"] });
                return body(&answer);
            }
            let offered = self.offered();
            if !picks(item).iter().all(|pick| has(&offered, pick)) {
                let detail =
                    json!({"field": "picks", "reason": "not_offered", "ability": item["ability"]});
                return body(&json!({"outcome": "invalid_request", "detail": detail}));
            }
        }
        if says_no {
            return body(&ABILITY_DECLINED);
        }
        for item in &items {
            let (id, picks) = (item["ability"].as_str().expect("an id"), picks(item));
            done.push((format!("ability {id}"), joined(&picks)));
            *self.abilities.get_mut(id).expect("an ability") = Some(picks);
        }
        if params["items"].is_null() {
            return body(&ABILITY_GRANT);
        }
        let mut answer = ABILITIES_GRANT.clone();
        let granted = |item: &Value| json!({"ability": item["ability"], "state": "granted"});
        answer["result"]["items"] = items.iter().map(granted).collect();
        body(&answer)
    }

    /// Something happens by itself, or somebody else changes something.
    fn moves(&mut self, dice: &mut Dice, last: u64) {
        match dice.below(16) {
            0 => {
                let tag = TOOLS[dice.below(2)];
                let tool = self.tools.get_mut(tag).expect("a tool");
                tool.is_checked = !tool.is_checked;
                self.revision += 1;
            }
            1 => {
                let is_on = self.flows.get_mut(OWN[dice.below(2)]).expect("a flow");
                *is_on = !*is_on;
                self.revision += 1;
            }
            2 => {
                let choice = [Some("off"), Some("pinned"), None][dice.below(3)];
                let id = SKILLS[dice.below(3)];
                self.skills.insert(id, choice.map(str::to_owned));
                self.inventory += 1;
                self.revision += 1;
            }
            // The computer counts this as a change, too, and so its notice speaks of it.
            3 => {
                self.is_catalog_away = !self.is_catalog_away;
                self.revision += 1;
            }
            4 => {
                let name = PLUGINS[dice.below(3)];
                let is_on = self.plugins[name].is_some();
                let permission = (!is_on).then(|| format!("plx_{last}"));
                self.plugins.insert(name, permission);
                self.shared.remove(name);
                self.version += u32::from(dice.once_in(2));
                self.is_plugins_news = true;
            }
            5 => {
                let picks = (!dice.once_in(3)).then(|| [PICKS[dice.below(2)].to_owned()].into());
                self.abilities.insert(ABILITIES[dice.below(3)], picks);
                self.is_abilities_news = true;
            }
            6 => {
                self.has_home = !self.has_home;
                self.is_abilities_news = true;
            }
            7 => {
                self.digest += 1;
                self.is_abilities_news = true;
            }
            8 => self.is_moving = !self.is_moving && dice.once_in(3),
            9 => {
                let id = self.copy_of(OWN[dice.below(2)]);
                if !self.paused.remove(&id) {
                    self.paused.insert(id);
                }
            }
            10..13 => {
                let Some((name, key)) = self.setups.pop_first() else {
                    return;
                };
                if dice.once_in(5) {
                    self.keys.insert(key, Err("flow_change_refused"));
                } else {
                    *self.flows.get_mut(&*name).expect("a flow") = true;
                    self.keys.insert(key, Ok(self.revision + 1));
                }
                self.revision += 1;
            }
            _ => {
                let ended = std::mem::take(&mut self.pending);
                for permission in self.plugins.values_mut() {
                    permission.take_if(|its| ended.contains(its));
                }
            }
        }
    }
}

// What the page says

/// Everything in a draft, by single things.
fn marks(draft: Option<&Vec<u8>>) -> Things {
    let mut marks = Things::new();
    let Some(draft) = draft else { return marks };
    let draft: Value = serde_json::from_slice(draft).expect("a draft");
    let list = |name: &str| draft[name].as_array().expect("a list").clone();
    let text = |value: &Value| value.as_str().map(str::to_owned);
    let names = |value: &Value| {
        let names = value.as_array()?.iter().filter_map(Value::as_str);
        let names: BTreeSet<String> = names.map(str::to_owned).collect();
        Some(joined(&names))
    };
    for tool in list("tools") {
        let tag = text(&tool["tag"]).expect("a tag");
        let parts = [
            (
                "checked",
                tool["checked"].as_bool().map(|on| on.to_string()),
            ),
            ("way", text(&tool["way"])),
            ("service", text(&tool["served_by"])),
            ("unticked", names(&tool["unticked"])),
        ];
        let parts = parts.into_iter();
        marks.extend(parts.filter_map(|(part, value)| Some((format!("{tag} {part}"), value?))));
    }
    for flow in list("flows") {
        let name = text(&flow[0]).expect("a package");
        marks.insert(format!("flow {name}"), flow[2].to_string());
    }
    for skill in list("skills") {
        let id = text(&skill[0]).expect("an id");
        let wish = text(&skill[2]).unwrap_or("default".into());
        marks.insert(format!("skill {id}"), wish);
    }
    for plugin in list("plugins") {
        let package = text(&plugin["package"]).expect("a package");
        let name = package.trim_start_matches("@example/");
        marks.insert(format!("plugin {name}"), plugin["on"].to_string());
    }
    for ability in list("abilities") {
        let id = text(&ability["id"]).expect("an id");
        let picks = names(&ability["grant"][1]["calendar"]);
        let is_off = ability["grant"].is_null();
        let picks = if is_off {
            "off".into()
        } else {
            picks.unwrap_or_default()
        };
        marks.insert(format!("ability {id}"), picks);
    }
    marks
}

/// How many rows a draft has.
fn count_in(draft: Option<&Vec<u8>>) -> usize {
    let Some(draft) = draft else { return 0 };
    let draft: Value = serde_json::from_slice(draft).expect("a draft");
    let lists = ["tools", "flows", "skills", "plugins", "abilities"];
    let counts = lists.map(|name| draft[name].as_array().map_or(0, Vec::len));
    counts.into_iter().sum()
}

/// One single thing on the page.
struct OnPage {
    name: String,
    value: String,
    is_marked: bool,
    /// A flow that the computer still sets up, or did until a moment ago. It's marked until the computer says so to its own request, and
    /// only "Save" asks that.
    is_being_set_up: bool,
}

/// What stands on the rows of the tab in front.
fn on_page(page: &MakeupPage, lines: &[Line]) -> Vec<OnPage> {
    let mut all = Vec::new();
    let mut put = |name: String, value: String, is_marked: bool| {
        all.push(OnPage {
            name,
            value,
            is_marked,
            is_being_set_up: false,
        });
    };
    for line in lines {
        match (&line.key, &line.row) {
            (Key::Tool(tag), Row::Tool(row)) => {
                let is_checked = row.checked == Some(true);
                put(
                    format!("{tag} checked"),
                    is_checked.to_string(),
                    row.is_changed,
                );
                if let Some(way) = row.way {
                    let way = format!("{way:?}").to_lowercase();
                    put(format!("{tag} way"), way, row.is_changed);
                }
                let service = row.service.as_deref().unwrap_or("none");
                put(format!("{tag} service"), service.into(), row.is_changed);
                let is_open = |open: &&phone_all::OpenTool| open.tag == *tag;
                let open = page.tool.as_ref().filter(is_open);
                if let Some(open) = open.and_then(|open| open.page.as_ref()) {
                    if row.state != State::Fine {
                        continue;
                    }
                    let off = open.tools.iter().filter(|(_, is_on)| !is_on);
                    let off: BTreeSet<String> = off.map(|(name, _)| name.to_string()).collect();
                    put(format!("{tag} unticked"), joined(&off), row.is_changed);
                }
            }
            (Key::Flow(name), Row::Flow(row)) => {
                put(
                    format!("flow {name}"),
                    row.checked.to_string(),
                    row.is_changed,
                );
            }
            (Key::Skill(id), Row::Skill(row)) => {
                let chosen = format!("{:?}", row.chosen.expect("a choice")).to_lowercase();
                put(format!("skill {id}"), chosen, row.is_changed);
            }
            (Key::Plugin(_), Row::Plugin(row)) => {
                let is_on = row.checked == Some(true);
                put(
                    format!("plugin {}", row.name),
                    is_on.to_string(),
                    row.is_changed,
                );
            }
            (Key::Ability(id), Row::Ability(row)) => {
                let picks = match (&row.reads, row.checked) {
                    (_, Some(false)) => "off".into(),
                    // What it reads couldn't be read, and the row names nothing.
                    (None, _) => "?".into(),
                    (Some(reads), _) => {
                        let reads = reads.iter().map(|label| label.to_lowercase());
                        joined(&reads.collect::<BTreeSet<_>>())
                    }
                };
                put(format!("ability {id}"), picks, row.is_changed);
            }
            _ => {}
        }
    }
    for its in &mut all {
        let is_it = |line: &Line| match (&line.key, &line.row) {
            (Key::Flow(name), Row::Flow(row)) => {
                row.is_being_set_up && its.name == format!("flow {name}")
            }
            _ => false,
        };
        its.is_being_set_up = lines.iter().any(is_it);
    }
    all
}

/// Compares the flows that run, their cards and the numbers beside them.
fn flows_are_right(made: &Made, page: &MakeupPage, lines: &[Line]) -> Result<(), String> {
    let mut expected: BTreeMap<String, bool> = made
        .running()
        .iter()
        .filter(|row| row["owner"] == *made.fonso)
        .map(|row| {
            (
                row["flow_id"].as_str().unwrap_or_default().to_owned(),
                row["state"] == "enabled",
            )
        })
        .collect();
    expected.insert("flow-phone-global".into(), true);
    let seat = seat_of(&made.fonso);
    let is_unplaced = made.has_a_workspace && seat == Seat::NotSaid;
    if made.has_a_workspace && seat == Seat::Here {
        expected.insert("flow-phone-workspace".into(), true);
    }
    let shown = lines.iter().filter_map(|line| match &line.row {
        Row::Running(row) => Some((row.id.to_string(), row.is_active)),
        _ => None,
    });
    let shown: BTreeMap<String, bool> = shown.collect();
    if shown != expected {
        return Err(format!("{shown:?} run and not {expected:?}"));
    }
    let cards: BTreeSet<&str> = page.running.iter().map(|card| &*card.key.id).collect();
    if !cards.into_iter().eq(expected.keys().map(String::as_str)) {
        return Err("a flow that runs has no card".to_owned());
    }
    let owners: Vec<&str> = page.owners.iter().map(|its| its.id.as_str()).collect();
    let has_own = expected.keys().any(|id| id.starts_with(&made.fonso));
    if owners != Vec::from_iter(has_own.then_some(&*made.fonso)) {
        return Err(format!("these own the flows: {owners:?}"));
    }
    let incomplete = Row::Remark(Remark::FlowsIncomplete);
    if lines.iter().any(|line| line.row == incomplete) != is_unplaced {
        return Err("some flows can't be placed, and it doesn't say so".to_owned());
    }
    for line in lines {
        let (Key::Flow(name), Row::Flow(row)) = (&line.key, &line.row) else {
            continue;
        };
        let runs = expected.get(&made.copy_of(name)) == Some(&true);
        let active = (runs && !is_unplaced).then_some(1);
        if row.active != active {
            return Err(format!(
                "{name} has {:?} copies and not {active:?}",
                row.active
            ));
        }
    }
    Ok(())
}

// The toy

/// One tap on "Save", with everything that was marked then.
struct Press {
    of: (ComputerKey, String),
    marks: Things,
    /// The marks that the computer hasn't had since.
    missing: BTreeSet<String>,
    done: BTreeSet<String>,
}

/// What has happened in all lives together, by a word for each. A world in which something never happens proves nothing about it.
type Counts = Rc<RefCell<BTreeMap<String, u32>>>;

struct Computers {
    all: BTreeMap<(ComputerKey, String), Made>,
    dice: Dice,
    last: u64,
    presses: Vec<Press>,
    /// The page that is looked at, so that things happen where somebody sees them.
    open: RefCell<Option<(ComputerKey, String)>>,
    /// The draft that the screen has got last, for each Fonso.
    kept: RefCell<BTreeMap<String, Option<Vec<u8>>>>,
    /// The toy world lets one thing that the person does lead to one tap. A save has a step for each kind of change, and the person has
    /// done something for each. So the toy person only saves when they have done enough since the app began, also with a draft from before.
    touches: Cell<usize>,
    counts: Counts,
    wrong: Option<String>,
    now: Millis,
    /// Every line that stood on a sheet to which the person said yes.
    signed_lines: BTreeSet<String>,
    /// The signed permissions that a service has refused once, because it didn't know the key yet.
    late_for: BTreeSet<String>,
}

impl Computers {
    fn new(dice: &mut Dice, counts: &Counts) -> Self {
        let mut all = BTreeMap::new();
        for computer in 1..=3 {
            for number in 0..4 {
                let fonso = format!("fonso-{number}");
                let mut made = Made::new(fonso.clone(), dice);
                made.has_a_workspace = computer == WITH_A_WORKSPACE;
                all.insert((key(computer), fonso), made);
            }
        }
        Self {
            all,
            dice: Dice::new(dice.number()),
            last: 0,
            presses: Vec::new(),
            open: RefCell::default(),
            kept: RefCell::default(),
            touches: Cell::new(0),
            counts: counts.clone(),
            wrong: None,
            now: 0,
            signed_lines: BTreeSet::new(),
            late_for: BTreeSet::new(),
        }
    }

    fn counts(&self, what: impl Into<String>) {
        *self.counts.borrow_mut().entry(what.into()).or_default() += 1;
    }

    /// What this computer prepares for a plugin. The second one has no others for which it could count.
    fn prepares(&mut self, computer: &ComputerKey, fonso: &str, package: &str) -> Value {
        if *computer == key(2) {
            return json!({"result": {"records": [], "reason": "this_computer_only"}});
        }
        self.last += 1;
        let version = self.all[&(computer.clone(), fonso.to_owned())].version;
        let names = [1, 3].map(|number| (machine(number), "studio".to_owned()));
        let prepared = records::prepare_plugin(
            &machine(self.last as u32),
            (fonso, package),
            &format!("Read version {version}"),
            &names.into(),
            self.now,
        );
        json!({ "result": prepared })
    }

    /// Looks at signed permissions as a computer does. Their lines were on the sheet when the person said yes. Gives what each lets the
    /// Fonso do.
    fn takes(&mut self, containers: &Value) -> Vec<String> {
        let trusts = records::Trusts(approval_key().public());
        let call = json!({ "containers_b64url": containers }).to_string();
        if let Err(why) = records::taken(&call, &trusts, &machine(1), self.now) {
            self.wrong = Some(format!("no computer takes this: {why}"));
        }
        let mut labels = Vec::new();
        for container in containers.as_array().expect("a list") {
            let payload = records::payload_of(container.as_str().expect("a text"));
            let row = &payload["rows"][0];
            let text = |value: &Value| value.as_str().expect("a text").to_owned();
            let label = text(&row["actions"][0]["label"]);
            let package = text(&row["subject"]["id"]);
            let name = package.trim_start_matches("@example/");
            // The computer calls each of them Ada, and the person has to read the name that this phone knows.
            let fonso = text(&row["holder"]["agent_id"]).replace("fonso-", "Fonso ");
            let line = format!("{fonso} may {} with {name}.", label.replace("Read", "read"));
            if !self.signed_lines.contains(&line) {
                self.wrong = Some(format!("nobody has read this: {line}"));
            }
            labels.push(label);
        }
        labels
    }

    /// Notes what a request has changed. Each of it has to be something that the person has marked and saved.
    fn has_done(&mut self, of: &(ComputerKey, String), done: Vec<(String, String)>) {
        for (name, value) in done {
            let press = self.presses.last_mut().filter(|press| press.of == *of);
            let is_wanted = press
                .as_ref()
                .is_some_and(|its| its.marks.get(&name) == Some(&value));
            if !is_wanted {
                self.wrong = Some(format!("nobody has saved this: {name} {value}"));
            } else if press.is_some_and(|press| !press.done.insert(name.clone())) {
                self.wrong = Some(format!("it's done twice: {name}"));
            }
        }
        self.settles_marks();
    }

    fn settles_marks(&mut self) {
        if let Some(press) = self.presses.last_mut() {
            let things = self.all[&press.of].things();
            press
                .missing
                .retain(|name| things[name] != press.marks[name]);
        }
    }

    fn saves(&mut self, page: &MakeupPage) -> Option<OnMakeup> {
        let marks = marks(page.draft.as_ref());
        let of = self.open.borrow().clone()?;
        // Those that are still being set up are asked for again.
        let steps = count_in(page.draft.as_ref()) + EXTRAS.len();
        let touches = self.touches.get().checked_sub(steps)?;
        self.touches.set(touches);
        let missing = marks.keys().cloned().collect();
        self.presses.push(Press {
            of,
            marks,
            missing,
            done: BTreeSet::new(),
        });
        self.settles_marks();
        self.counts("saves");
        Some(OnMakeup::Save)
    }

    /// Something on the tab that they see.
    fn changes_something(&mut self, page: &MakeupPage, dice: &mut Dice) -> Option<OnMakeup> {
        let rows = page.rows.as_ref()?;
        let is_on = dice.once_in(2);
        if rows.tab == Tab::Tools && dice.once_in(6) {
            let tag: Option<Arc<str>> = (!dice.once_in(4)).then(|| TOOLS[dice.below(2)].into());
            return Some(OnMakeup::OpensTool(tag));
        }
        let can_be_changed = |line: &&Line| {
            !matches!(
                line.row,
                Row::Group { .. }
                    | Row::Remark(_)
                    | Row::Section(_)
                    | Row::Running(_)
                    | Row::Role(_)
                    | Row::Memory(_)
            )
        };
        let lines: Vec<&Line> = rows.lines.iter().filter(can_be_changed).collect();
        let line = *dice.one_of(&lines)?;
        Some(OnMakeup::Changes(match (&line.key, &line.row) {
            (Key::Tool(tag), _) => {
                let tag = tag.clone();
                match dice.below(6) {
                    0 | 1 => Tap::Way {
                        tag,
                        way: Way::ALL[dice.below(3)],
                    },
                    2 => Tap::ServedBy {
                        tag,
                        service: if is_on { "one".into() } else { "two".into() },
                    },
                    3 => Tap::Single {
                        tag,
                        name: ["code_a", "code_b", "grep"][dice.below(3)].into(),
                        on: is_on,
                    },
                    _ => Tap::Tool { tag, on: is_on },
                }
            }
            (Key::Flow(package), Row::Flow(row)) => Tap::Flow {
                package: package.clone(),
                on: !row.checked,
            },
            (Key::Skill(id), Row::Skill(row)) => Tap::Skill {
                id: id.clone(),
                wish: match dice.below(4) {
                    0 => SkillWish::Default,
                    _ => SkillWish::To(Use::ALL[dice.below(3)]),
                },
                list: row.list.clone(),
            },
            (Key::Plugin(package), Row::Plugin(row)) => Tap::Plugin {
                package: package.clone(),
                on: row.checked != Some(true),
            },
            (Key::Ability(id), Row::Ability(row)) if row.can_open && dice.once_in(3) => {
                let is_open = !row.is_open;
                let id = id.clone();
                return Some(OnMakeup::OpensAbility { id, is_open });
            }
            (Key::Ability(id), Row::Ability(row)) => Tap::Ability {
                id: id.clone(),
                on: row.checked != Some(true),
            },
            (Key::Choice(ability, section, id), _) => Tap::Pick {
                ability: ability.clone(),
                section: section.clone(),
                id: id.clone(),
            },
            _ => return None,
        }))
    }

    /// What holds the save back, they settle first.
    fn settles_the_hold(&self, page: &MakeupPage, dice: &mut Dice) -> Option<OnMakeup> {
        let tap = match page.bar.as_ref()?.hold.as_ref()? {
            Hold::Clash(clash) => Tap::Tool {
                tag: clash.tags[1].clone(),
                on: false,
            },
            Hold::Choose { ability, .. } => Tap::Pick {
                ability: ability.to_lowercase().into(),
                section: "calendar".into(),
                id: PICKS[dice.below(3)].into(),
            },
            _ => return None,
        };
        Some(OnMakeup::Changes(tap))
    }

    /// Whether every mark of this tab is about something that differs.
    fn marks_are_right(&self, made: &Made, marks: &Things, name: &str) -> bool {
        let things = made.things();
        let (first, _) = name.split_once(' ').expect("two words");
        if has(&TOOLS, first) {
            // What was changed besides the check box waits until the computer can list the tools again.
            let mut its = marks.iter().filter(|(name, _)| name.starts_with(first));
            return made.is_catalog_away || its.any(|(name, value)| things[name] != *value);
        }
        // What was saved for an ability can be gone, and then it's no choice any more that anybody can see.
        let is_gone = first == "ability" && things[name].contains("home") && !made.has_home;
        is_gone || marks.get(name).is_some_and(|value| things[name] != *value)
    }

    fn tab_is_right(
        &self,
        made: &Made,
        page: &MakeupPage,
        tab: Tab,
        lines: &[Line],
    ) -> Result<(), String> {
        let rows = made.rows();
        let marks = marks(page.draft.as_ref());
        let is_news = match tab {
            Tab::Plugins => made.is_plugins_news,
            Tab::Abilities => made.is_abilities_news,
            _ => false,
        };
        if is_news {
            // No notice speaks of these, and the page doesn't read them all the time.
            self.counts("news that nobody could know");
            return Ok(());
        }
        let shown = on_page(page, lines);
        let names: BTreeSet<&str> = (shown.iter())
            .map(|its| its.name.split_once(' ').expect("two words"))
            .map(|(first, second)| if has(&TOOLS, first) { first } else { second })
            .collect();
        let expected: &[&str] = match tab {
            Tab::Tools => &TOOLS,
            Tab::Flows => &["extra", "more", "sort", "tidy"],
            Tab::Skills => &SKILLS,
            Tab::Plugins => &["drive", "maps", "notion"],
            Tab::Abilities => &["calendar", "contacts", "mail"],
            Tab::Workers | Tab::Memory => &[],
        };
        if !names.iter().eq(expected) {
            return Err(format!("{names:?} stand there, and not {expected:?}"));
        }
        for its in &shown {
            let name = &its.name;
            if its.is_being_set_up {
                self.counts("a flow was being set up at the end");
                continue;
            }
            if its.is_marked {
                self.counts("a mark at the end");
                if !self.marks_are_right(made, &marks, name) {
                    return Err(format!("{name} is marked, and nothing differs"));
                }
                continue;
            }
            let is_gone =
                name.starts_with("ability") && rows[name].contains("home") && !made.has_home;
            if its.value == "?" {
                self.counts("choices that couldn't be read");
            } else if rows[name] != its.value && !is_gone {
                return Err(format!("{name} is {} and not {}", its.value, rows[name]));
            }
        }
        match tab {
            Tab::Flows => flows_are_right(made, page, lines)?,
            Tab::Workers => {
                let reader = lines.iter().find_map(|line| match &line.row {
                    Row::Role(role) if role.job == Job::Sidekicks => role.package.clone(),
                    _ => None,
                });
                let role = &ROLES["result"]["contracts"][1]["role"];
                if reader.is_none_or(|(package, _)| role["package"] != *package) {
                    return Err("the Sidekicks have another role".to_owned());
                }
            }
            Tab::Memory => {
                let memory = lines.iter().find_map(|line| match &line.row {
                    Row::Memory(memory) => Some(memory),
                    _ => None,
                });
                let is_right = match has_a_pack(&made.fonso) {
                    true => {
                        matches!(memory, Some(Memory::Pack { name, .. }) if **name == *OF_THE_PROJECT)
                    }
                    false => memory == Some(&Memory::BuiltIn),
                };
                if !is_right {
                    return Err(format!("{memory:?} isn't its memory"));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

const OF_THE_PROJECT: &str = "@example/project-memory";

/// Two Fonsos are in one project, and two in the other one. Only the first project has a pack of its own.
fn has_a_pack(fonso: &str) -> bool {
    matches!(fonso, "fonso-0" | "fonso-2")
}

/// The computer whose page it is. All toy computers have the same name, and only the mark behind it tells them apart.
fn computer_of<'a>(page: &MakeupPage, facts: &'a Facts) -> Option<&'a Computer> {
    let on = page.computer.as_ref()?;
    facts.computers.iter().find(|its| its.name == on.name)
}

impl Toy for Computers {
    type Feature = Makeup;

    fn begins(&self, random: Random) -> Makeup {
        self.touches.set(0);
        Makeup::new(random)
    }

    fn row(&self, fonso: &FonsoId) -> Option<Arc<FleetRow>> {
        let workspace = match seat_of(fonso.as_str()) {
            Seat::Here => Some(WORKSPACE),
            Seat::NotHere(other) => other,
            Seat::NotSaid => return None,
        };
        let workspace = workspace.map(|id| json!({ "id": id }));
        row_of(fonso, &json!({ "workspace": workspace }))
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenMakeup> {
        // Mostly they stay on the page that they have.
        if self.open.borrow().is_some() && !dice.once_in(3) {
            return None;
        }
        let fonso = dice.one_of(&facts.fonsos)?.id.clone();
        let tabs = [None, None].into_iter().chain(Tab::ALL.map(Some));
        let tab = *dice.one_of(&tabs.collect::<Vec<_>>())?;
        let kept = self.kept.borrow().get(fonso.as_str()).cloned().flatten();
        let draft = kept.filter(|_| !dice.once_in(4));
        self.counts(if draft.is_some() {
            "opened with a draft"
        } else {
            "opened"
        });
        Some(OpenMakeup { fonso, tab, draft })
    }

    fn may_sign(&self, computer: &ComputerKey) -> SigningHere {
        // The third computer needs a while for the phone's key.
        match *computer == key(3) && self.now % 60_000 < 5_000 {
            true => SigningHere::Not(NotHere::Preparing),
            false => signer(),
        }
    }

    fn signs(&mut self, bytes: &[u8]) -> Vec<u8> {
        approval_key().sign(bytes)
    }

    fn is_now(&mut self, now: phone_feature::Now) {
        self.now = now.real;
    }

    /// The same signed permission goes again after a refusal that says that nothing has happened.
    fn may_go_again(&self, call: &Call) -> bool {
        call.params.contains("container_b64url")
    }

    fn does(&mut self, page: &MakeupPage, dice: &mut Dice) -> Option<OnMakeup> {
        if let Some(shown) = &page.sheet {
            let sheet = &shown.sheet;
            if dice.once_in(8) {
                self.counts("closes the sheet");
                return Some(OnMakeup::ClosesSheet(sheet.id));
            }
            if page.cannot_sign.is_some() {
                self.counts("cannot sign yet");
                return None;
            }
            let lines = sheet.parts.iter().flat_map(|part| &part.lines);
            self.signed_lines
                .extend(lines.map(|line| line.text.clone()));
            return Some(OnMakeup::Signs(sheet.id));
        }
        if page.frame.is_some() && dice.once_in(6) {
            // Otherwise it's one of too many things for a save with a plugin to come up often. Their list is only read on their tab.
            self.touches.set(self.touches.get() + 1);
            if page
                .rows
                .as_ref()
                .is_none_or(|rows| rows.tab != Tab::Plugins)
            {
                return Some(OnMakeup::Shows(Tab::Plugins));
            }
            let package = package(["drive", "maps"][dice.below(2)]).into();
            return Some(OnMakeup::Changes(Tap::Plugin { package, on: true }));
        }
        let tab = Tab::ALL[dice.below(7)];
        let input = if page.frame.is_none() {
            OnMakeup::Opens(tab)
        } else {
            let can_save = page.bar.as_ref().is_some_and(|bar| bar.can_save);
            let save = match can_save && dice.once_in(3) {
                true => self.saves(page),
                false => None,
            };
            let input = save.or_else(|| self.settles_the_hold(page, dice));
            match input {
                Some(input) => input,
                None => match dice.below(14) {
                    0 | 1 => OnMakeup::Shows(tab),
                    2 if dice.once_in(4) => OnMakeup::Leaves,
                    3 if dice.once_in(4) => OnMakeup::Discard,
                    _ => self.changes_something(page, dice)?,
                },
            }
        };
        self.touches.set(self.touches.get() + 1);
        Some(input)
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let id = params["agentId"].as_str().or(params["agent_id"].as_str());
        let of = (computer.clone(), id.unwrap_or_default().to_owned());
        if call.operation == "plugin_access.prepare" {
            let package = params["package"].as_str().expect("a package");
            return body(&self.prepares(computer, &of.1, package));
        }
        let made = self.all.get_mut(&of);
        match (call.operation, made) {
            ("agent.configuration", Some(made)) => body(&made.configuration()),
            ("worker.roles", Some(_)) => body(&json!({ "result": ROLES["result"] })),
            ("plugin_access.list", Some(made)) => {
                made.is_plugins_news = false;
                body(&made.plugin_list())
            }
            ("ability_access.list", Some(made)) => {
                made.is_abilities_news = false;
                body(&made.ability_list())
            }
            ("ability_access.choices", Some(made)) => {
                body(&made.choices(params["ability"].as_str().expect("an ability")))
            }
            ("project.get_pack", _) => {
                let mut packs = PACKS.as_array().expect("cases").iter();
                let pack = packs.find(|its| its["method"] == "project.get_pack");
                let mut answer = pack.expect("a pack")["reply"].clone();
                match params["project_id"] == "project-0" {
                    true => answer["result"]["pack"]["name"] = json!(OF_THE_PROJECT),
                    false => answer["result"] = json!({"state": "unset"}),
                }
                body(&answer)
            }
            // No answer of `session_data.read` with the section `meta` is recorded, so this one is made up, as in the tests of
            // `phone-makeup`.
            ("session_data.read", _) => {
                assert_eq!(params["session"]["runner"], "broca");
                let pack = json!({"state": "chosen", "name": "@cortexkit/memory-swe"});
                let row = json!({"memory_packs": { "project": pack }});
                body(&json!({"result": {"state": "ready", "row": row}}))
            }
            ("flow.overview", _) => {
                let mut answer = FLOWS.clone();
                let its = self.all.iter().filter(|((at, _), _)| at == computer);
                let mut rows: Vec<Value> = its.flat_map(|(_, made)| made.running()).collect();
                rows.push(FLOWS["flows"][0].clone());
                if *computer == key(WITH_A_WORKSPACE) {
                    rows.push(FLOWS["flows"][3].clone());
                }
                answer["flows"] = json!(rows);
                body(&json!({ "result": answer }))
            }
            ("flow.templates", _) => body(&json!({"result": {"templates": []}})),
            (other, _) => panic!("nobody answers {other} {params}"),
        }
    }

    fn frame(&mut self, computer: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let id = params["agentId"].as_str().expect("a Fonso");
        let revision = self.all[&(computer.clone(), id.to_owned())].revision;
        let mut notice = CONFIGURATIONS["watch_hint"]["reply"]["initial"].clone();
        (notice["agentId"], notice["revision"]) = (json!(id), json!(revision));
        Some(notice.to_string().into())
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        self.counts(call.operation);
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let signed = &params["container_b64url"];
        let signed = signed
            .is_string()
            .then(|| self.takes(&json!([signed])).remove(0));
        // The service of the first computer hears of the phone's key only after it has got something signed with it.
        let is_unknown = signed.is_some()
            && *computer == key(1)
            && self.late_for.insert(params["container_b64url"].to_string());
        let id = params["agentId"].as_str().or(params["agent_id"].as_str());
        let of = (computer.clone(), id.expect("a Fonso").to_owned());
        let (sets_up, says_no) = (self.dice.once_in(2), self.dice.once_in(6));
        self.last += 1;
        let permission = format!("plx_{}_{}", of.1, self.last);
        let made = self.all.get_mut(&of).expect("it's there");
        let mut done = Vec::new();
        let said = match call.operation {
            "agent.configure" => made.configures(&params, sets_up, &mut done),
            "plugin_access.grant" if is_unknown => {
                self.counts
                    .borrow_mut()
                    .entry("signer_unknown".into())
                    .and_modify(|its| *its += 1)
                    .or_insert(1);
                body(&SIGNER_UNKNOWN["reply"])
            }
            "plugin_access.grant"
                if signed
                    .as_ref()
                    .is_some_and(|its| *its != format!("Read version {}", made.version)) =>
            {
                body(&GRANT_CHANGED["reply"])
            }
            "plugin_access.grant" if says_no && signed.is_none() => {
                body(&PLUGIN_REFUSALS["operator_declined"])
            }
            "plugin_access.grant" => {
                let package = params["package"].as_str().expect("a package");
                let name = package.trim_start_matches("@example/");
                let (name, its) = made
                    .plugins
                    .iter_mut()
                    .find(|(its, _)| **its == name)
                    .expect("a plugin");
                *its = Some(permission);
                match signed.is_some() {
                    true => made.shared.insert(name),
                    false => made.shared.remove(name),
                };
                done.push((format!("plugin {name}"), "true".to_owned()));
                body(&PLUGIN_GRANT["reply"])
            }
            "ability_access.grant" => made.grants(&params, says_no, &mut done),
            "ability_access.revoke" => {
                let id = params["ability"].as_str().expect("an ability");
                *made.abilities.get_mut(id).expect("an ability") = None;
                done.push((format!("ability {id}"), "off".to_owned()));
                body(&ABILITY_REVOKE)
            }
            other => panic!("nobody does {other}"),
        };
        self.has_done(&of, done);
        said
    }

    fn changes_what_is_known(&mut self, computer: &ComputerKey, tap: &KnownTap) -> Said {
        if let KnownTap::PublishPermission(publish) = tap {
            self.counts("fleet.record_publish");
            let params: Value = serde_json::from_str(publish.params.get()).expect("it's JSON");
            let containers = &params["containers_b64url"];
            self.takes(containers);
            let one = |its: &Value| {
                let payload = records::payload_of(its.as_str().expect("a text"));
                json!({"id": payload["grant_id"], "record_digest": "d", "state": "queued"})
            };
            let all = containers.as_array().expect("a list").iter().map(one);
            return body(&json!({"result": {"records": all.collect::<Vec<_>>()}}));
        }
        let KnownTap::Revoke(revoke) = tap else {
            panic!("this page has no other: {tap:?}");
        };
        self.counts("permissions.revoke");
        let params: Value = serde_json::from_str(revoke.params.get()).expect("it's JSON");
        assert_eq!(params["module"], "plexus");
        let id = params["id"].as_str().expect("an id").to_owned();
        let pends = self.dice.once_in(3);
        for (of, made) in self.all.iter_mut().filter(|((at, _), _)| at == computer) {
            let mut its = made.plugins.iter_mut();
            let its = its.find(|(_, permission)| permission.as_deref() == Some(&*id));
            let Some((name, permission)) = its else {
                continue;
            };
            let done = (format!("plugin {name}"), "false".to_owned());
            let of = of.clone();
            if pends {
                made.pending.insert(id);
            } else {
                *permission = None;
            }
            self.has_done(&of, vec![done]);
            let outcome = if pends { "pending" } else { "revoked" };
            return body(&json!({"result": { "outcome": outcome }}));
        }
        body(&json!({"result": {"outcome": "already_gone"}}))
    }

    fn moves(&mut self, dice: &mut Dice) {
        self.last += 1;
        let open = self.open.borrow().clone().filter(|_| !dice.once_in(4));
        let of = match open {
            Some(open) => open,
            None => {
                let all: Vec<_> = self.all.keys().cloned().collect();
                all[dice.below(all.len())].clone()
            }
        };
        let last = self.last;
        self.all.get_mut(&of).expect("it's there").moves(dice, last);
        self.settles_marks();
    }

    fn holds(&self, page: Option<&MakeupPage>, facts: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let Some(page) = page else { return Ok(()) };
        let id = page.fonso.id.as_str().to_owned();
        self.kept
            .borrow_mut()
            .insert(id.clone(), page.draft.clone());
        *self.open.borrow_mut() = computer_of(page, facts).map(|on| (on.key.clone(), id));
        let (Some(frame), Some(bar)) = (&page.frame, &page.bar) else {
            return Ok(());
        };
        for said in &bar.said {
            let word = format!("{said:?}");
            let word = word.split([' ', '(']).next().unwrap_or_default();
            self.counts(format!("says {word}"));
        }
        if bar.said.contains(&Says::Saved)
            && let Some(press) = self.presses.last()
            && !press.missing.is_empty()
        {
            return Err(format!("it isn't all saved: {:?}", press.missing));
        }
        let kept = count_in(page.draft.as_ref());
        // A flow that is still being set up is marked, and not in the draft: nobody has to save it once more after an end of the app.
        let is_right = (kept..=kept + EXTRAS.len()).contains(&bar.changes);
        if frame.place != Place::Elsewhere && !bar.is_saving && !is_right {
            return Err(format!("{} changes, and {kept} are kept", bar.changes));
        }
        Ok(())
    }

    fn is_right(&self, what: &OpenMakeup, page: &MakeupPage, facts: &Facts) -> Result<(), String> {
        let fonso = facts.fonso(&what.fonso).expect("it's there");
        let portrait = Portrait {
            of: Whose::Fonso(what.fonso.clone()),
            size: PortraitSize::Head,
        };
        let is_its_face = page.fonso.id == what.fonso && page.fonso.face == facts.face(&portrait);
        if !is_its_face || page.fonso.name != fonso.name {
            return Err(format!("{:?} isn't {fonso:?}", page.fonso));
        }
        let on = fonso.on.and_then(|on| facts.computer(on));
        let Some((at, on)) = computer_of(page, facts).zip(on) else {
            // The computer isn't paired any more, or the Fonso went to one that isn't.
            self.counts("nobody knows where it is");
            let is_known = page.computer.is_none() && on.is_some() && page.frame.is_none();
            return if is_known {
                Err("it's known where it is".to_owned())
            } else {
                Ok(())
            };
        };
        if at.key != on.key {
            let place = page.frame.as_ref().map(|frame| frame.place);
            self.counts("elsewhere");
            return match (place, &page.draft) {
                (Some(Place::Elsewhere), None) => Ok(()),
                other => Err(format!("it's on another computer: {other:?}")),
            };
        }
        let made = &self.all[&(at.key.clone(), what.fonso.as_str().to_owned())];
        let summary = Summary {
            tools: 2,
            flows: 2,
            skills: Some(3),
        };
        if page.summary != Some(summary) {
            return Err(format!("{:?} for the row of Setup", page.summary));
        }
        let Some(frame) = &page.frame else {
            self.counts("the row of Setup was right");
            return Ok(());
        };
        if page.sheet.is_some() {
            // The save waits for the person, and nothing is read back before that.
            self.counts("a sheet at the end");
            return Ok(());
        }
        let bar = page.bar.as_ref().ok_or("there's no bar")?;
        let is_calm = frame.silent.is_none() && frame.refused.is_none();
        if !is_calm || frame.place != Place::Here || !frame.is_open || bar.is_saving {
            return Err(format!("{frame:?} {bar:?}"));
        }
        let rows = page.rows.as_ref().ok_or("there are no rows")?;
        self.tab_is_right(made, page, rows.tab, &rows.lines)?;
        // The other tabs aren't seen, but the watch tells of everything that their marks are about.
        let marks = marks(page.draft.as_ref());
        for name in marks.keys() {
            let is_told = !name.starts_with("plugin ") && !name.starts_with("ability ");
            if is_told && !self.marks_are_right(made, &marks, name) {
                return Err(format!("{name} is kept, and nothing differs"));
            }
        }
        self.counts(format!("{:?} was right", rows.tab));
        if page.tool.as_ref().is_some_and(|tool| tool.page.is_some()) {
            self.counts("the page of a tool was there");
        }
        Ok(())
    }
}

fn lives(range: std::ops::Range<u64>) -> Counts {
    let counts = Counts::default();
    run(|dice| Computers::new(dice, &counts), range);
    counts
}

fn have_happened(counts: &Counts, least: u32) {
    let counts = counts.borrow();
    let enough = [
        "opened",
        "opened with a draft",
        "saves",
        "the row of Setup was right",
        "Tools was right",
        "Flows was right",
        "Skills was right",
        "Workers was right",
        "Plugins was right",
        "Abilities was right",
        "Memory was right",
        "the page of a tool was there",
        "elsewhere",
        "a mark at the end",
        "agent.configure",
        "plugin_access.grant",
        "fleet.record_publish",
        "signer_unknown",
        "closes the sheet",
        "permissions.revoke",
        "ability_access.grant",
        "ability_access.revoke",
        "says Saved",
        "says NotKnown",
        "says BeingSetUp",
        "says Changed",
    ];
    let few: Vec<_> = (enough.iter())
        .filter(|its| counts.get(**its).is_none_or(|count| *count < least))
        .collect();
    assert!(few.is_empty(), "too seldom: {few:?} in {counts:#?}");
}

#[test]
fn what_a_fonso_is_made_of_keeps_every_promise() {
    have_happened(&lives(0..1_500), 5);
}

#[test]
#[ignore = "it takes minutes"]
fn what_a_fonso_is_made_of_does_so_in_many_lives() {
    let counts = lives(0..20_000);
    eprintln!("{:#?}", counts.borrow());
    have_happened(&counts, 100);
}

// By hand: what the toy world never says, and what a single order looks like

const ADA: &str = "ada";

/// Ada on the first of two computers, in this session.
fn at_studio(session: Option<u64>) -> Facts {
    let computers = [
        computer(1, "studio", session),
        computer(2, "laptop", Some(90)),
    ];
    let mut ada = fonso(ADA, "Ada", Some(computers[0].id));
    ada.project_id = Some("project-1".into());
    with_ada(facts(&computers), ada)
}

fn with_ada(facts: Facts, ada: Fonso) -> Facts {
    Facts {
        fonsos: Arc::new([ada]),
        ..facts
    }
}

struct Hands {
    phone: Phone<Makeup>,
    made: Made,
    /// What the computer prepares for a plugin.
    prepared: Value,
}

type Orders = Vec<Order<OpenMakeup, MakeupPage>>;

impl Hands {
    fn new(facts: Facts, tab: Option<Tab>, draft: Option<Vec<u8>>) -> (Self, Orders) {
        let mut phone = Phone::new(Makeup::new(Random::system()), facts);
        let open = open(tab, draft);
        let orders = phone.hears(Event::Opened(PAGE, open));
        let mut made = Made::new(ADA.into(), &mut Dice::new(1));
        made.at_once = Some(16);
        let prepared = json!({"result": {"records": [], "reason": "this_computer_only"}});
        let hands = Self {
            phone,
            made,
            prepared,
        };
        (hands, without_pictures(orders))
    }

    fn does(&mut self, input: OnMakeup) -> Orders {
        self.phone.hears(Event::Input(PAGE, input))
    }

    /// Answers all of these questions, and gives everything else that comes.
    fn answers(&mut self, orders: Orders) -> Orders {
        let mut others = Vec::new();
        let mut waits = orders;
        while !waits.is_empty() {
            for order in std::mem::take(&mut waits) {
                let Order::Ask { number, call, .. } = &order else {
                    others.push(order);
                    continue;
                };
                let answer = self.answer(call);
                waits.extend(self.phone.hears(Event::Answered(*number, Ok(answer))));
            }
        }
        others
    }

    fn answer(&self, call: &Call) -> Vec<u8> {
        let answer = match call.operation {
            "agent.configuration" => self.made.configuration(),
            "plugin_access.list" => self.made.plugin_list(),
            "plugin_access.prepare" => self.prepared.clone(),
            "ability_access.list" => self.made.ability_list(),
            "ability_access.choices" => self.made.choices("mail"),
            "project.get_pack" => json!({"result": {"state": "unset"}}),
            other => panic!("nobody answers {other}"),
        };
        answer.to_string().into()
    }
}

fn open(tab: Option<Tab>, draft: Option<Vec<u8>>) -> OpenMakeup {
    OpenMakeup {
        fonso: ADA.into(),
        tab,
        draft,
    }
}

fn without_pictures(mut orders: Orders) -> Orders {
    orders.retain(|order| !matches!(order, Order::Portraits(..)));
    orders
}

fn check(tag: &str, on: bool) -> OnMakeup {
    let tag = tag.into();
    OnMakeup::Changes(Tap::Tool { tag, on })
}

#[track_caller]
fn asked(order: &Order<OpenMakeup, MakeupPage>) -> (Number, &'static str) {
    match order {
        Order::Ask { number, call, .. } => (*number, call.operation),
        other => panic!("no question: {other:?}"),
    }
}

/// The page is open, and everything was read.
fn opened(tab: Tab) -> Hands {
    let (mut hands, orders) = Hands::new(at_studio(Some(7)), Some(tab), None);
    hands.answers(orders);
    hands
}

#[test]
fn setup_asks_only_when_it_has_rested_in_front() {
    let (mut hands, orders) = Hands::new(at_studio(Some(7)), None, None);
    assert_eq!(orders, []);
    assert_eq!(hands.phone.feature.wake_at(), Some(later(300).steady));
    hands.phone.now = later(300);
    let orders = hands.phone.hears(Event::Wakes);
    let [order] = &orders[..] else {
        panic!("{orders:?}")
    };
    let (number, operation) = asked(order);
    assert_eq!(operation, "agent.configuration");

    // It fails, and nobody has to open the page before it's asked for again.
    let too_slow = Event::Answered(number, Err(Failure::TooSlow));
    assert_eq!(hands.phone.hears(too_slow), []);
    hands.phone.now = later(30_000);
    let orders = hands.phone.hears(Event::Wakes);
    assert_eq!(hands.answers(orders), []);
    let page = hands.phone.page();
    assert!(page.summary.is_some() && page.frame.is_none());

    // The page opens at once with what is known already, and is read once more beside the watch.
    let orders = hands.does(OnMakeup::Opens(Tab::Tools));
    assert!(
        matches!(orders[..], [Order::Ask { .. }, Order::Watch { .. }]),
        "{orders:?}"
    );
    let rows = hands.phone.page().rows.clone().expect("rows");
    assert!(
        rows.lines
            .iter()
            .any(|line| line.key == Key::Tool("code".into()))
    );
    let orders = hands.does(OnMakeup::Leaves);
    assert!(matches!(orders[..], [Order::Forget(_)]), "{orders:?}");
    let page = hands.phone.page();
    assert!(page.summary.is_some() && page.rows.is_none());
}

/// The app has just been started. Its first questions wait for the session and for the word that the service is there, and go once.
#[test]
fn the_first_questions_wait_for_the_computer() {
    let (mut hands, orders) = Hands::new(at_studio(None), Some(Tab::Tools), None);
    assert_eq!(orders, []);
    assert!(
        hands
            .phone
            .page()
            .frame
            .as_ref()
            .is_some_and(|its| its.silent.is_none())
    );
    let mut facts = at_studio(Some(7));
    let mut computers = facts.computers.to_vec();
    computers[0].offers = Default::default();
    facts.computers = computers.into();
    assert_eq!(hands.phone.learns(facts), []);
    hands.phone.now = later(2_000);
    let orders = hands.phone.learns(at_studio(Some(7)));
    assert!(
        matches!(orders[..], [Order::Ask { .. }, Order::Watch { .. }]),
        "{orders:?}"
    );

    // Without a session nobody waits for ever.
    let (mut hands, _) = Hands::new(at_studio(None), Some(Tab::Tools), None);
    hands.phone.now = later(20_000);
    hands.phone.hears(Event::Wakes);
    let frame = hands.phone.page().frame.clone().expect("a frame");
    assert!(frame.silent.is_some());
}

/// The end of a session isn't the silence of the computer: what was asked in it goes again in the next one.
#[test]
fn a_question_goes_again_after_the_end_of_its_session() {
    let (mut hands, orders) = Hands::new(at_studio(Some(7)), Some(Tab::Tools), None);
    let (number, _) = asked(&orders[0]);
    let Order::Watch { number: watch, .. } = orders[1] else {
        panic!("{orders:?}")
    };
    assert_eq!(hands.phone.learns(at_studio(None)), []);
    hands
        .phone
        .hears(Event::Answered(number, Err(Failure::Lost)));
    hands
        .phone
        .hears(Event::WatchEnded(watch, Err(Failure::Lost)));
    assert!(
        hands
            .phone
            .page()
            .frame
            .as_ref()
            .is_some_and(|its| its.silent.is_none())
    );
    hands.phone.now = later(1_000);
    let orders = hands.phone.learns(at_studio(Some(8)));
    assert!(
        matches!(
            orders[..],
            [
                Order::Ask { session: 8, .. },
                Order::Watch { session: 8, .. }
            ]
        ),
        "{orders:?}"
    );
}

/// Turning a plugin off is the tap of the page of the permissions. One of the others goes as a call of this page, in its lane, and has five
/// minutes when the computer asks the person.
#[test]
fn each_step_goes_as_the_tap_that_it_is() {
    let mut hands = opened(Tab::Plugins);
    for (name, on) in [("notion", false), ("drive", true)] {
        let package = package(name).into();
        hands.does(OnMakeup::Changes(Tap::Plugin { package, on }));
    }
    let orders = hands.does(OnMakeup::Save);
    let orders = hands.answers(orders);
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}")
    };
    let Change::Call {
        call, lane, check, ..
    } = &tap.change
    else {
        panic!("{tap:?}")
    };
    assert_eq!(
        (call.operation, *check),
        ("plugin_access.grant", Some(300_000))
    );
    assert_eq!(*lane, phone_feature::Lane::InTurn("permissions".into()));
    assert_eq!(tap.computer, hands.phone.facts.computers[0].id);
    let done = TapEnd::Done(PLUGIN_GRANT["reply"].to_string().into());
    let orders = hands.phone.hears(Event::Tapped(tap.number, done));
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}")
    };
    let Change::Known(known) = &tap.change else {
        panic!("{tap:?}")
    };
    let KnownTap::Revoke(revoke) = &**known else {
        panic!("{known:?}")
    };
    let params: Value = serde_json::from_str(revoke.params.get()).unwrap();
    assert_eq!(params, json!({"module": "plexus", "id": "plx_ada"}));
}

/// The sheet lies over the page with this phone's own names, the signature goes through the border, and each call goes as a tap.
#[test]
fn a_plugin_for_all_computers_is_signed_once() {
    let mut here = at_studio(Some(7));
    let mut computers = here.computers.to_vec();
    let not_yet = here.clone();
    computers[0].signing = signer();
    computers[0].clock_ahead = Some(later(0).real - later(0).steady);
    here.computers = computers.into();
    let (mut hands, orders) = Hands::new(not_yet, Some(Tab::Plugins), None);
    hands.answers(orders);
    let names = [(machine(1), "Studio"), (machine(2), "Computer 2")];
    let prepared = records::prepare_plugin(
        &machine(5),
        (ADA, "@example/drive"),
        "Read",
        &names.map(|(id, name)| (id, name.to_owned())).into(),
        later(0).real,
    );
    hands.prepared = json!({ "result": prepared });
    let package: Arc<str> = package("drive").into();
    hands.does(OnMakeup::Changes(Tap::Plugin {
        package: package.clone(),
        on: true,
    }));
    let orders = hands.does(OnMakeup::Save);
    let [Order::Ask { call, patience, .. }] = &orders[..] else {
        panic!("{orders:?}")
    };
    assert_eq!(
        (call.operation, *patience),
        ("plugin_access.prepare", 10_000)
    );
    assert_eq!(hands.answers(orders), []);

    let page = hands.phone.page();
    let sheet = page.sheet.clone().expect("a sheet");
    assert_eq!(page.cannot_sign, Some(NotHere::Preparing));
    let part = &sheet.sheet.parts[0];
    assert_eq!(part.lines[0].text, "Ada may read with drive.");
    let computers = part.computers.iter().flatten();
    let computers: Vec<_> = computers.map(|its| its.name.as_deref()).collect();
    assert_eq!(
        computers,
        [Some("studio"), Some("laptop")],
        "as this phone calls them"
    );
    assert_eq!(&*sheet.sheet.computer.name, "studio");
    assert!(!format!("{page:?}").contains("drive"));
    let id = sheet.sheet.id;
    assert_eq!(
        hands.does(OnMakeup::Signs(id)),
        [],
        "the phone can't sign yet"
    );
    assert_eq!(hands.phone.learns(here), []);
    assert_eq!(hands.phone.page().cannot_sign, None);

    // Another app comes over it, and Android's check closes.
    let signs = |hands: &mut Hands| {
        let orders = hands.does(OnMakeup::Signs(id));
        let [
            Order::Sign {
                number,
                bytes,
                sentence: Sentence::ConfirmsPermission,
            },
        ] = &orders[..]
        else {
            panic!("{orders:?}")
        };
        (*number, bytes.clone())
    };
    let (number, _) = signs(&mut hands);
    let orders = hands.phone.hears(Event::Locked);
    assert_eq!(orders[0], Order::Forget(number));
    // What the page reads anew doesn't touch the sheet.
    hands.answers(orders);
    let (number, _) = signs(&mut hands);
    hands.phone.hears(Event::Signed(number, SignEnd::Cancelled));
    let state = |hands: &Hands| hands.phone.page().sheet.as_ref().unwrap().sheet.state;
    assert_eq!(state(&hands), SheetState::NotSigned(NotSigned::NotVerified));

    let (number, bytes) = signs(&mut hands);
    let signature = SignEnd::Signature(approval_key().sign(&bytes));
    let orders = hands.phone.hears(Event::Signed(number, signature));
    assert_eq!(hands.phone.page().sheet, None);
    let [Order::Tap(publish)] = &orders[..] else {
        panic!("{orders:?}");
    };
    assert_eq!((publish.computer, publish.until), (ComputerId(1), None));
    let call = publish_call(publish, hands.phone.now);
    assert_eq!(
        (call.service, call.operation),
        ("cingulate", "fleet.record_publish")
    );
    let params: Value = serde_json::from_str(&call.params).expect("publish parameters");
    assert_eq!(
        params["subject_names"],
        hands.prepared["result"]["subject_names"]
    );
    let said = json!({"result": {"records": [{"id": machine(5), "record_digest": "d", "state": "queued"}]}});
    let done = TapEnd::Done(said.to_string().into());
    let orders = hands.phone.hears(Event::Tapped(publish.number, done));

    let tapped = |orders: &Orders| {
        let [Order::Tap(tap)] = &orders[..] else {
            panic!("{orders:?}")
        };
        let Change::Call {
            call, lane, check, ..
        } = &tap.change
        else {
            panic!("{tap:?}")
        };
        assert_eq!(
            (lane, *check),
            (&phone_feature::Lane::InTurn("permissions".into()), None)
        );
        (tap.number, call.clone())
    };
    let (number, first) = tapped(&orders);
    assert_eq!(
        (first.service, first.operation),
        ("plexus", "plugin_access.grant")
    );
    let grant: Value = serde_json::from_str(&first.params).expect("plugin grant parameters");
    assert_eq!(
        params["containers_b64url"],
        json!([grant["container_b64url"]])
    );

    // The service hasn't heard of the key yet, and gets the very same call a moment later.
    let unknown = TapEnd::Done(SIGNER_UNKNOWN["reply"].to_string().into());
    assert_eq!(hands.phone.hears(Event::Tapped(number, unknown)), []);
    assert_eq!(hands.phone.feature.wake_at(), Some(later(1_000).steady));
    hands.phone.now = later(1_000);
    let orders = hands.phone.hears(Event::Wakes);
    let (number, second) = tapped(&orders);
    assert_eq!(second, first);
    hands.made.plugins.insert("drive", Some("plx_9".into()));
    hands.made.shared.insert("drive");
    let done = TapEnd::Done(PLUGIN_GRANT["reply"].to_string().into());
    let orders = hands.phone.hears(Event::Tapped(number, done));
    assert_eq!(hands.answers(orders), []);
    let page = hands.phone.page();
    assert_eq!(page.bar.as_ref().unwrap().said, [Says::Saved]);
    let lines = &page.rows.as_ref().unwrap().lines;
    let row = lines
        .iter()
        .find(|line| line.key == Key::Plugin(package.clone()));
    assert!(matches!(&row.unwrap().row, Row::Plugin(row) if row.is_shared));
}

/// A computer that surely doesn't have the question isn't asked, and turns the plugin on as before. One that is silent says so.
/// The permission is about the machine of the laptop. The name that the person has given to the laptop stands there only when no other paired
/// computer says that it's that machine.
#[test]
fn a_machine_on_the_sheet_has_a_name_only_when_one_computer_has_its_id() {
    for (what, is_named) in [("the laptop", true), ("nobody", false), ("two", false)] {
        let mut here = at_studio(Some(7));
        let mut computers = here.computers.to_vec();
        match what {
            "nobody" => computers[1].machine = None,
            "two" => {
                let mut twin = computers[1].clone();
                twin.id = ComputerId(99);
                twin.key = "99".repeat(32).as_str().into();
                computers.push(twin);
            }
            _ => {}
        }
        here.computers = computers.into();
        let (mut hands, orders) = Hands::new(here, Some(Tab::Plugins), None);
        hands.answers(orders);
        let names = [(machine(1), "Studio"), (machine(2), "Computer 2")];
        let prepared = records::prepare_plugin(
            &machine(5),
            (ADA, "@example/drive"),
            "Read",
            &names.map(|(id, name)| (id, name.to_owned())).into(),
            later(0).real,
        );
        hands.prepared = json!({ "result": prepared });
        hands.does(OnMakeup::Changes(Tap::Plugin {
            package: package("drive").into(),
            on: true,
        }));
        let orders = hands.does(OnMakeup::Save);
        assert_eq!(hands.answers(orders), []);
        let sheet = hands.phone.page().sheet.clone().expect("a sheet");
        let computers = sheet.sheet.parts[0].computers.iter().flatten();
        let computers: Vec<_> = computers.map(|its| its.name.as_deref()).collect();
        assert_eq!(computers[0], Some("studio"));
        assert_eq!(
            computers[1] == Some("laptop"),
            is_named,
            "{what}: {computers:?}"
        );
    }
}

#[test]
fn an_older_computer_turns_a_plugin_on_as_before() {
    let mut hands = opened(Tab::Plugins);
    let turns_on = |hands: &mut Hands| {
        let package = package("drive").into();
        hands.does(OnMakeup::Changes(Tap::Plugin { package, on: true }));
        hands.does(OnMakeup::Save)
    };
    let mut facts = Facts::clone(&hands.phone.facts);
    let mut computers = facts.computers.to_vec();
    let all = phone_wire::operations::OPERATIONS.iter();
    let old = all.filter(|(_, operation, _)| *operation != "plugin_access.prepare");
    let old = old.map(|(service, operation, _)| (*service, *operation));
    computers[0].offers = phone_feature::Offers::new(old, true);
    facts.computers = computers.into();
    hands.phone.learns(facts);
    let orders = turns_on(&mut hands);
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}")
    };
    assert!(matches!(
        &tap.change,
        Change::Call {
            check: Some(300_000),
            ..
        }
    ));

    let mut hands = opened(Tab::Plugins);
    let orders = turns_on(&mut hands);
    let (number, _) = asked(&orders[0]);
    let too_slow = Event::Answered(number, Err(Failure::TooSlow));
    assert_eq!(hands.phone.hears(too_slow), []);
    let rows = hands.phone.page().rows.clone().unwrap();
    let is_marked = |line: &Line| matches!(&line.row, Row::Plugin(row) if row.is_changed && matches!(row.note, Some(PluginNote::NotSaved(_))));
    assert!(rows.lines.iter().any(is_marked), "{rows:?}");
}

/// "Service Connections refused, so it stays off." says nothing about why.
#[test]
fn a_plugin_that_was_refused_for_an_unknown_reason_says_what_the_service_says() {
    for (code, expected) in [
        ("a_code_of_tomorrow", vec![TOO_OLD.to_owned()]),
        ("store_failure", vec![]),
    ] {
        let mut hands = opened(Tab::Plugins);
        let package: Arc<str> = package("drive").into();
        let on = Tap::Plugin {
            package: package.clone(),
            on: true,
        };
        hands.does(OnMakeup::Changes(on));
        let orders = hands.does(OnMakeup::Save);
        let orders = hands.answers(orders);
        let [Order::Tap(tap)] = &orders[..] else {
            panic!("{orders:?}")
        };
        let orders = (hands.phone).hears(Event::Tapped(tap.number, refused_with_a_reason(code)));
        hands.answers(orders);
        let refused = hands.phone.page().refused.clone();
        let said: Vec<_> = refused.iter().map(|its| words(&its.trouble)).collect();
        assert_eq!(said, expected, "{code}");
        let at = RefusedAt::Row(Key::Plugin(package));
        assert!(refused.iter().all(|its| its.at == at), "{refused:?}");
    }
}

/// Somebody else can have the phone in their hand by then.
#[test]
fn a_locked_phone_sends_no_further_step() {
    let mut hands = opened(Tab::Abilities);
    hands.does(check("code", false));
    let id: Arc<str> = "mail".into();
    hands.does(OnMakeup::Changes(Tap::Ability { id, on: false }));
    let orders = hands.does(OnMakeup::Save);
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}")
    };
    let number = tap.number;
    hands.phone.hears(Event::Locked);
    let done = json!({"result": {"revision": 2}}).to_string().into();
    let orders = hands.phone.hears(Event::Tapped(number, TapEnd::Done(done)));
    assert!(
        !orders.iter().any(|order| matches!(order, Order::Tap(_))),
        "{orders:?}"
    );
    let marks = marks(hands.phone.page().draft.as_ref());
    assert_eq!(marks, Things::from([("ability mail".into(), "off".into())]));
}

/// The page is closed while a step is out, and opened again before its end. It still knows what it was doing.
#[test]
fn a_page_that_opens_again_goes_on_with_its_save() {
    let mut hands = opened(Tab::Tools);
    hands.does(check("code", false));
    let orders = hands.does(OnMakeup::Save);
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}")
    };
    let number = tap.number;
    let orders = hands.phone.hears(Event::Closed(PAGE));
    assert!(
        matches!(orders[..], [Order::Forget(_)]),
        "only the watch: {orders:?}"
    );
    let orders = hands
        .phone
        .hears(Event::Opened(PAGE, open(Some(Tab::Tools), None)));
    let bar = hands.phone.page().bar.clone().expect("a bar");
    assert!(bar.is_saving && bar.changes == 1, "{bar:?}");
    // The configuration of before the end of the step says nothing, so it's read behind it.
    let old: Vec<Number> = orders
        .iter()
        .filter_map(|order| match order {
            Order::Ask { number, .. } => Some(*number),
            _ => None,
        })
        .collect();
    hands.made.tools.get_mut("code").unwrap().is_checked = false;
    hands.made.revision = 2;
    let done = json!({"result": {"revision": 2}}).to_string().into();
    let orders = hands.phone.hears(Event::Tapped(number, TapEnd::Done(done)));
    hands.answers(orders);
    let answer: Vec<u8> = hands.made.configuration().to_string().into();
    for number in old {
        let orders = hands
            .phone
            .hears(Event::Answered(number, Ok(answer.clone())));
        hands.answers(orders);
    }
    let page = hands.phone.page();
    assert_eq!(page.bar.as_ref().unwrap().said, [Says::Saved]);
    assert_eq!(page.draft, None);
}

/// When nobody opens it again, the end of the step is the last thing that it hears.
#[test]
fn a_closed_page_asks_nothing_when_its_step_ends() {
    let mut hands = opened(Tab::Tools);
    hands.does(check("code", false));
    let orders = hands.does(OnMakeup::Save);
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}")
    };
    let number = tap.number;
    hands.phone.hears(Event::Closed(PAGE));
    assert_eq!(
        hands.phone.hears(Event::Tapped(number, TapEnd::MayHaveRun)),
        []
    );
    assert_eq!(hands.phone.feature.wake_at(), None);
}

/// Android has ended the app. The page gets back what it has given, also while nobody knows yet where the Fonso is.
#[test]
fn the_draft_comes_back_and_its_words_stay_out_of_every_record() {
    let mut hands = opened(Tab::Tools);
    hands.does(check("code", false));
    let draft = hands.phone.page().draft.clone().expect("a draft");
    let nobody = facts(&[]);
    let (mut hands, orders) = Hands::new(nobody, Some(Tab::Tools), Some(draft.clone()));
    assert_eq!(
        (orders, &hands.phone.page().draft),
        (vec![], &Some(draft.clone()))
    );
    let orders = hands.phone.learns(at_studio(Some(7)));
    assert_eq!(hands.phone.page().draft, Some(draft.clone()));
    hands.answers(orders);
    assert_eq!(hands.phone.page().bar.as_ref().unwrap().changes, 1);

    let shown = format!("{:?} {:?}", hands.phone.page(), open(None, Some(draft)));
    assert!(
        !shown.contains("CODE") && !shown.contains("Some(["),
        "{shown}"
    );
}

/// It belongs to the computer that it was opened for, and says so when the Fonso isn't there any more.
#[test]
fn a_fonso_that_moves_and_comes_back() {
    let mut hands = opened(Tab::Tools);
    hands.does(check("code", false));
    let here = at_studio(Some(7));
    let mut ada = here.fonsos[0].clone();
    ada.chat = ChatOf::Moving;
    hands.phone.learns(with_ada(here.clone(), ada.clone()));
    let place = |hands: &Hands| hands.phone.page().frame.as_ref().expect("a frame").place;
    assert_eq!(place(&hands), Place::Moving);
    (ada.on, ada.chat) = (Some(here.computers[1].id), ChatOf::Unknown);
    let orders = hands.phone.learns(with_ada(here.clone(), ada));
    assert!(matches!(orders[..], [Order::Forget(_)]), "{orders:?}");
    assert_eq!(place(&hands), Place::Elsewhere);
    let page = hands.phone.page();
    assert_eq!(&*page.computer.as_ref().unwrap().name.name, "studio");
    assert_eq!(page.draft, None);
    let moved = Facts::clone(&hands.phone.facts);
    let orders = hands.phone.learns(here);
    assert_eq!(asked(&orders[0]).1, "agent.configuration");
    assert_eq!(place(&hands), Place::Here);

    // The row of Setup is about no computer in particular, so it goes along.
    hands.phone.learns(moved);
    assert_eq!(place(&hands), Place::Elsewhere);
    hands.does(OnMakeup::Leaves);
    let on = hands.phone.page().computer.clone().expect("a computer");
    assert_eq!(&*on.name.name, "laptop");
    hands.phone.now = later(300);
    let orders = hands.phone.hears(Event::Wakes);
    assert!(
        matches!(orders[..], [Order::Ask { session: 90, .. }]),
        "{orders:?}"
    );
}

#[test]
fn a_fonso_out_of_reach_is_no_longer_moving_on_its_makeup_page() {
    let mut hands = opened(Tab::Tools);
    let here = at_studio(Some(7));
    let mut ada = here.fonsos[0].clone();
    ada.chat = ChatOf::Moving;
    hands.phone.learns(with_ada(here.clone(), ada.clone()));
    let place = |hands: &Hands| hands.phone.page().frame.as_ref().expect("a frame").place;
    assert_eq!(place(&hands), Place::Moving);
    (ada.on, ada.chat) = (None, ChatOf::OutOfReach);
    hands.phone.learns(with_ada(here, ada));
    assert_eq!(place(&hands), Place::Elsewhere);
}

/// Only Fonsos and Projects knows by whom a chat of another program is run, and only then the pack that the chat uses can be read.
/// What the tab says of the memory.
fn memory(hands: &Hands) -> Option<Memory> {
    let rows = hands.phone.page().rows.clone()?;
    rows.lines.iter().find_map(|line| match &line.row {
        Row::Memory(memory) => Some(memory.clone()),
        _ => None,
    })
}

#[test]
fn the_memory_of_a_chat_that_another_program_runs() {
    let mut here = at_studio(Some(7));
    let mut ada = here.fonsos[0].clone();
    let case = &RUNNERS[0];
    let text = |name: &str| case["request"]["params"][name].as_str().unwrap().to_owned();
    ada.chat = ChatOf::At {
        computer: key(1),
        harness: text("harness"),
        session: text("session"),
    };
    here = with_ada(here, ada);
    let (mut hands, orders) = Hands::new(here, Some(Tab::Memory), None);
    let is_runner = |order: &Order<_, _>| matches!(order, Order::Ask { call, .. } if call.operation == "agent.session_for_harness");
    let (runner, others): (Vec<_>, Vec<_>) = orders.into_iter().partition(is_runner);
    hands.answers(others);
    assert_eq!(memory(&hands), Some(Memory::NotSaid));
    let [Order::Ask { number, call, .. }] = &runner[..] else {
        panic!("{runner:?}")
    };
    let params: Value = serde_json::from_str(&call.params).unwrap();
    assert_eq!(params, case["request"]["params"]);
    let answer = case["reply"].to_string().into();
    let orders = hands.phone.hears(Event::Answered(*number, Ok(answer)));
    let (number, operation) = asked(&orders[0]);
    assert_eq!(operation, "project.get_pack");
    let unset = json!({"result": {"state": "unset"}}).to_string().into();
    let orders = hands.phone.hears(Event::Answered(number, Ok(unset)));
    let [Order::Ask { call, .. }] = &orders[..] else {
        panic!("{orders:?}")
    };
    let params: Value = serde_json::from_str(&call.params).unwrap();
    let chat = json!({"runner": "broca", "harness": "pi", "session": "worker"});
    assert_eq!(
        (call.operation, &params["session"]),
        ("session_data.read", &chat)
    );
}

/// The numbers beside the flows would be wrong if one is missing, so the group stays without them until the whole list is there.
/// The names say it of nobody. Only the row that its computer has of the Fonso can.
#[test]
fn only_its_computer_says_that_a_fonso_has_no_project() {
    let without_one = |row: Option<Value>| {
        let mut facts = at_studio(Some(7));
        let mut ada = facts.fonsos[0].clone();
        ada.project_id = None;
        ada.row = row.and_then(|members| row_of(&ada.id, &members));
        facts = with_ada(facts, ada);
        let (mut hands, orders) = Hands::new(facts, Some(Tab::Memory), None);
        hands.answers(orders);
        memory(&hands)
    };
    assert_eq!(without_one(None), None);
    let strange = json!({"project": ["not a project"]});
    assert_eq!(without_one(Some(strange)), None);
    let none = json!({"project": null});
    assert_eq!(without_one(Some(none)), Some(Memory::NoProject));
}

#[test]
fn a_computer_that_does_not_show_its_flows_says_so() {
    let (mut hands, orders) = Hands::new(at_studio(Some(7)), Some(Tab::Flows), None);
    let list = orders.iter().find_map(|order| match order {
        Order::Ask { number, call, .. } if call.operation == "flow.overview" => Some(*number),
        _ => None,
    });
    let refused = Failure::Refused {
        code: "not_permitted".into(),
        detail: None,
        message: None,
    };
    hands
        .phone
        .hears(Event::Answered(list.expect("the list"), Err(refused)));
    let rows = hands.phone.page().rows.clone().expect("rows");
    let not_shared = Row::Remark(Remark::FlowsNotShared);
    assert!(
        rows.lines.iter().any(|line| line.row == not_shared),
        "{rows:?}"
    );
    let active = rows
        .lines
        .iter()
        .find(|line| line.key == Key::Group(Group::Active));
    let count = active.map(|line| &line.row);
    assert!(
        matches!(count, Some(Row::Group { count: None, .. })),
        "{count:?}"
    );
}
