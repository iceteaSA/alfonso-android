//! What may be done without asking on the computers of a test, and the service that lists and ends it.
//!
//! It works like Approvals: it asks every module that watches over permissions, answers for all of them, and remembers what each has
//! said last. Its version is made of nothing but what the list says.

use std::collections::{BTreeMap, BTreeSet};

use cortexkit_fleet_records::{Record, Verified};
use phone_core::phone_changes::Answer;
use phone_core::phone_permissions::CLIENT_FEATURES;
use phone_core::{Call, Millis};
use serde_json::{Value, json};

use crate::computer::{bytes, params};
use crate::signing_computer::{
    Held, Trusts, confirmed, permission, prepare_confirm, prepare_lift, refusal, sha256, taken,
};
use crate::support::Random;
use crate::truth::{At, box_of, name_of};

/// The modules that watch over permissions.
pub const MODULES: [&str; 2] = ["vault", "browser"];

/// Service Connections, with its rules. Only a computer that was [given one](Allowed::rule) has it.
pub const SERVICES: &str = "plexus";

/// One permission on one computer.
#[derive(Clone, Debug)]
struct Grant {
    /// The Fonso that has it. `None` for a program.
    fonso: Option<String>,
    /// It doesn't allow, it forbids.
    refuses: bool,
    sentence: String,
    /// The computers for which it was given, if it's one of several.
    shared: Vec<At>,
    /// A revoke is kept until the module is back.
    is_pending: bool,
    pub ends_at: Option<Millis>,
    /// What its module has of it, for one that can be confirmed or lifted with a signature.
    record: Option<Held>,
    /// It doesn't count on this computer before the person has confirmed it.
    waits: bool,
    /// The id of the permission that this one ends with.
    ends_with: Option<String>,
    /// It's for GitHub.
    is_github: bool,
}

/// How a module is.
#[derive(Clone, Debug, Default)]
struct Guard {
    /// What the service had last read, and whether that was all. The module is off since then.
    off: Option<Option<(BTreeSet<String>, bool)>>,
    /// It can't read this one of its own.
    unread: Option<String>,
    is_unnamed: bool,
}

fn refused_with((code, causes): &(&str, Value)) -> Answer {
    Answer::Refused {
        code: (*code).to_owned(),
        detail: Some(bytes(&json!({"causes": causes}))),
        message: None,
    }
}

/// What is allowed on all computers.
#[derive(Clone, Debug, Default)]
pub struct Allowed {
    live: BTreeMap<(At, &'static str, String), Grant>,
    guards: BTreeMap<(At, &'static str), Guard>,
    services: BTreeSet<At>,
    /// These have just started: they name no module yet, and say that some are missing.
    pub starting: BTreeSet<At>,
    /// What a computer says of missing modules in place of that.
    pub says_oddly: BTreeMap<At, Value>,
    /// These don't show it to this phone.
    pub hides: BTreeSet<At>,
    /// What the next revoke on a computer leads to, instead of what it should.
    pub next: BTreeMap<At, &'static str>,
    /// With this code and this reason a computer refuses its list.
    pub refuses_its_list: BTreeMap<At, (&'static str, Value)>,
    /// With this code and this reason a whole call that ends something is refused, or one that prepares a signature.
    pub refuses_calls: Option<(&'static str, Value)>,
    /// The reason that a computer gives beside the end of the next revoke, whatever that end is.
    pub reasons: BTreeMap<At, Value>,
    /// The reason why modules are off, by the word of the list.
    pub reasons_of_modules: BTreeMap<At, Value>,
    /// With this code the next signed records are refused.
    pub refuses_records: Option<&'static str>,
    /// The parameters of every call with signed records that has run.
    pub published: Vec<(At, String)>,
    last: u64,
}

impl Allowed {
    /// Allows something, on one computer or on several at once. Returns its id, which no other one ever has.
    pub fn allow(&mut self, module: &'static str, on: &[At], fonso: Option<&str>) -> String {
        self.last += 1;
        let id = format!("grant-{}", self.last);
        for at in on {
            let grant = Grant {
                fonso: fonso.map(Into::into),
                refuses: false,
                sentence: format!("use {id} for the weather"),
                shared: if on.len() > 1 { on.into() } else { Vec::new() },
                is_pending: false,
                ends_at: None,
                record: None,
                waits: false,
                ends_with: None,
                is_github: false,
            };
            self.live.insert((*at, module, id.clone()), grant);
        }
        id
    }

    /// Forbids something.
    pub fn forbid(&mut self, module: &'static str, on: &[At], fonso: Option<&str>) -> String {
        let id = self.allow(module, on, fonso);
        for ((_, _, its), grant) in &mut self.live {
            grant.refuses |= *its == id;
        }
        id
    }

    /// A rule of Service Connections, which allows something or forbids it.
    pub fn rule(&mut self, at: At, refuses: bool) -> String {
        self.services.insert(at);
        match refuses {
            true => self.forbid(SERVICES, &[at], None),
            false => self.allow(SERVICES, &[at], None),
        }
    }

    /// A bot may use a repository of GitHub, by the word of Service Connections.
    pub fn repository(&mut self, on: &[At], fonso: &str) -> String {
        self.services.extend(on);
        let id = self.allow(SERVICES, on, Some(fonso));
        for ((_, _, its), grant) in &mut self.live {
            grant.is_github |= *its == id;
        }
        id
    }

    /// Allows something more that ends together with this one, for the same Fonso and in the same module.
    pub fn extra(&mut self, parent: &str, on: &[At]) -> String {
        let mut all = self.live.iter();
        let its = all.find(|((_, _, id), _)| id == parent);
        let ((_, module, _), grant) = its.expect("the other one is there");
        let (module, fonso) = (*module, grant.fonso.clone());
        let is_github = grant.is_github;
        let extra = self.allow(module, on, fonso.as_deref());
        for ((_, _, its), grant) in &mut self.live {
            if *its == extra {
                grant.ends_with = Some(parent.to_owned());
                grant.is_github = is_github;
            }
        }
        extra
    }

    /// Its module has the record that belongs to it, so that it can be signed for. On `waits` it doesn't count yet.
    pub fn has_a_record(&mut self, id: &str, waits: Option<At>, real: Millis) {
        let number: u64 =
            (id.strip_prefix("grant-").expect("it's one of ours").parse()).expect("a number");
        let record_id = format!("{number:032x}");
        let to = format!("{id}@post.test");
        for ((at, module, its), grant) in &mut self.live {
            if its != id {
                continue;
            }
            let about = (record_id.as_str(), *module);
            let on: Vec<String> = grant.shared.iter().map(|at| box_of(*at)).collect();
            let on: Vec<&str> = on.iter().map(String::as_str).collect();
            grant.record = Some(match grant.refuses {
                true => refusal(about, None, &[&to], real),
                false => permission(about, &on, (&["ada"], &[&to]), (real, None), &[]),
            });
            grant.waits = waits == Some(*at);
        }
    }

    pub fn waits(&self, at: At, id: &str) -> bool {
        let mut its = self.live.iter();
        its.any(|((on, _, one), grant)| *on == at && one == id && grant.waits)
    }

    pub fn ends_at(&mut self, id: &str, at: Millis) {
        for ((_, _, its), grant) in &mut self.live {
            if its == id {
                grant.ends_at = Some(at);
            }
        }
    }

    /// It ends on this computer, by itself or because somebody else has revoked it.
    pub fn end(&mut self, at: At, id: &str) {
        self.live.retain(|(its, _, one), _| *its != at || one != id);
    }

    pub fn is_live(&self, at: At, id: &str) -> bool {
        self.live
            .keys()
            .any(|(its, _, one)| *its == at && one == id)
    }

    pub fn all_on(&self, at: At) -> BTreeSet<String> {
        let on = self.live.keys().filter(|(its, ..)| *its == at);
        on.map(|(_, _, id)| id.clone()).collect()
    }

    /// The same with the module of each.
    pub fn named_on(&self, at: At) -> Vec<(&'static str, String)> {
        let on = self.live.keys().filter(|(its, ..)| *its == at);
        on.map(|(_, module, id)| (*module, id.clone())).collect()
    }

    pub fn is_off(&mut self, at: At, module: &'static str, off: bool) {
        let memory = self.readable(at, module);
        let guard = self.guards.entry((at, module)).or_default();
        guard.off = off.then_some(Some(memory));
    }

    /// Everything can be read again. What was kept is done now, or the module refuses it.
    pub fn is_well(&mut self) {
        self.guards.clear();
        self.hides.clear();
        self.next.clear();
        self.do_what_is_kept(None, true);
    }

    fn do_what_is_kept(&mut self, only: Option<(At, &'static str)>, is_done: bool) {
        self.live.retain(|(at, module, _), grant| {
            let is_it = only.is_none_or(|only| only == (*at, *module));
            let was_kept = is_it && std::mem::take(&mut grant.is_pending);
            !(was_kept && is_done)
        });
    }

    /// Something of it is another one now.
    pub fn change(&mut self, random: &mut Random, computers: usize, fonsos: &[String]) {
        let at = random.below(computers);
        let module = random.one_of(&MODULES);
        match random.below(14) {
            0..4 => {
                let on: Vec<At> = match random.once_in(2) {
                    true => (0..computers).collect(),
                    false => vec![at],
                };
                // One that is off can't allow anything new either.
                let is_on = |at: &At| {
                    let guard = self.guards.get(&(*at, module));
                    guard.is_none_or(|guard| guard.off.is_none())
                };
                let on: Vec<At> = on.into_iter().filter(is_on).collect();
                let fonso = match random.once_in(4) || fonsos.is_empty() {
                    true => None,
                    false => Some(random.one_of(fonsos)),
                };
                if random.once_in(4) {
                    self.forbid(module, &on, fonso.as_deref());
                } else {
                    self.allow(module, &on, fonso.as_deref());
                }
            }
            4 | 5 => {
                let ids: Vec<String> = self.all_on(at).into_iter().collect();
                if !ids.is_empty() {
                    self.end(at, &random.one_of(&ids));
                }
            }
            6 => {
                let mut of_it = self.live.iter_mut().filter(|((its, ..), _)| *its == at);
                if let Some((_, grant)) = of_it.next_back() {
                    grant.sentence = format!("another sentence {}", random.below(3));
                }
            }
            7 | 8 => {
                let guard = self.guards.get(&(at, module));
                let is_off = guard.is_some_and(|guard| guard.off.is_some());
                self.is_off(at, module, !is_off);
                if is_off {
                    let is_done = !random.once_in(3);
                    self.do_what_is_kept(Some((at, module)), is_done);
                } else if random.once_in(3)
                    && let Some(guard) = self.guards.get_mut(&(at, module))
                {
                    guard.off = Some(None);
                }
            }
            9 => {
                let first = self
                    .live
                    .keys()
                    .find(|(its, one, _)| (*its, *one) == (at, module));
                let first = first.map(|(_, _, id)| id.clone());
                let guard = self.guards.entry((at, module)).or_default();
                guard.unread = match guard.unread {
                    None => first,
                    Some(_) => None,
                };
            }
            10 => {
                let guard = self.guards.entry((at, module)).or_default();
                guard.is_unnamed = !guard.is_unnamed;
            }
            11 if random.once_in(3) => {
                if !self.hides.remove(&at) {
                    self.hides.insert(at);
                }
            }
            _ => {
                let word =
                    random.one_of(&["stopping", "declined", "module_unreachable", "row_changed"]);
                self.next.insert(at, word);
            }
        }
    }

    /// What a module can read now, and whether that's all.
    fn readable(&self, at: At, module: &str) -> (BTreeSet<String>, bool) {
        let guard = self
            .guards
            .iter()
            .find(|((its, one), _)| (*its, *one) == (at, module));
        if let Some((
            _,
            Guard {
                off: Some(Some(memory)),
                ..
            },
        )) = guard
        {
            return memory.clone();
        }
        let unread = guard.and_then(|(_, guard)| guard.unread.as_ref());
        let of_it = self
            .live
            .keys()
            .filter(|(its, one, _)| (*its, *one) == (at, module));
        let ids = of_it.map(|(_, _, id)| id).filter(|id| Some(*id) != unread);
        (ids.cloned().collect(), unread.is_none())
    }

    fn row(&self, (at, module): (At, &'static str), id: &String) -> Option<Value> {
        let grant = self.live.get(&(at, module, id.clone()))?;
        let holder = match &grant.fonso {
            Some(fonso) => json!({"kind": "agent", "agent_id": fonso}),
            None => json!({"kind": "enrolled", "name": "weather-station"}),
        };
        let number = id.strip_prefix("grant-").expect("it's one of ours");
        let mut row = json!({
            "id": id, "module": module, "holder": holder, "subject_label": format!("key {number}."),
            "scope": if module == SERVICES { "action_rule" } else { "api_key" }, "scope_label": grant.sentence, "granted_at_ms": 1000,
        });
        if let Some(fonso) = &grant.fonso {
            row["agent_id"] = fonso.as_str().into();
        }
        if let Some(parent) = &grant.ends_with {
            row["ends_with_row"] = parent.as_str().into();
        }
        if grant.is_github {
            row["service"] = "github".into();
        }
        if grant.refuses {
            row["effect"] = "deny".into();
        }
        if grant.is_pending {
            row["revoke_pending"] = json!({"requested_at_ms": 2000});
        }
        if let Some(at) = grant.ends_at {
            row["expires_at_ms"] = at.into();
        }
        if !grant.shared.is_empty() {
            let computers = grant.shared.iter().map(|other| {
                let is_there = self.is_live(*other, id);
                json!({
                    "machine_id": box_of(*other), "name": name_of(*other), "name_source": "paired", "revision": 1,
                    "state": if is_there { "applied" } else { "removed" }, "this_computer": *other == at,
                })
            });
            let computers: Vec<Value> = computers.collect();
            let number: u64 = number.parse().expect("a number");
            row["fleet"] = json!({
                "record_digest": format!("{number:064x}"), "row_key": format!("key|{id}"),
                "computers": computers,
            });
            let id = format!("{number:032x}");
            row["fleet"][if grant.refuses { "deny_id" } else { "grant_id" }] = id.into();
            if let Some(record) = &grant.record {
                row["fleet"] = record.fleets(&computers).remove(0);
            }
            if grant.waits {
                row["waiting"] = json!({"reason": "needs_check"});
            }
        }
        Some(row)
    }

    /// Everything that this computer says now.
    pub fn list(&self, at: At) -> Value {
        let mut modules = Vec::new();
        let services = self.services.contains(&at).then_some(SERVICES);
        for module in MODULES.into_iter().chain(services) {
            let guard = self.guards.get(&(at, module)).cloned().unwrap_or_default();
            if guard.is_unnamed || self.starting.contains(&at) {
                continue;
            }
            let (ids, is_whole) = self.readable(at, module);
            let rows: Vec<Value> = (ids.iter())
                .filter_map(|id| self.row((at, module), id))
                .collect();
            let mut part = json!({ "grants": rows });
            if !is_whole {
                part["incomplete"] = true.into();
            }
            modules.push(match guard.off {
                None => {
                    part["module"] = module.into();
                    part["status"] = "ok".into();
                    part
                }
                Some(None) => json!({"module": module, "status": "unreachable"}),
                Some(Some(_)) => {
                    part["read_at_ms"] = 3000.into();
                    json!({"module": module, "status": "unreachable", "last_read": part})
                }
            });
            if let (Some(reason), Some(entry)) =
                (self.reasons_of_modules.get(&at), modules.last_mut())
                && entry["status"] != "ok"
            {
                entry["causes"] = reason.clone();
            }
        }
        let version = json!(modules).to_string();
        let version = version.bytes().fold(7_u64, |sum, byte| {
            sum.wrapping_mul(31).wrapping_add(byte.into())
        });
        json!({"version": format!("{version:064x}"), "modules": modules})
    }

    /// The answer of `permissions.list_all`, or the code of the refusal with its reason.
    pub fn answer(&self, at: At, call: &Call) -> Result<Vec<u8>, (&'static str, Value)> {
        let mut params = params(call, &["clientFeatures", "since_version"]);
        let features = params.remove("clientFeatures");
        assert_eq!(features, Some(json!(CLIENT_FEATURES)), "the features");
        if self.hides.contains(&at) {
            return Err(("permissions_operator_required", Value::Null));
        }
        if let Some(refusal) = self.refuses_its_list.get(&at) {
            return Err(refusal.clone());
        }
        let list = self.list(at);
        let is_held = params.get("since_version") == Some(&list["version"]);
        let unchanged = json!({"version": list["version"], "unchanged": true});
        let mut answer = if is_held { unchanged } else { list };
        let odd = self.says_oddly.get(&at).cloned();
        let is_starting = self.starting.contains(&at).then_some(Value::Bool(true));
        if let Some(missing) = odd.or(is_starting) {
            answer["catalog_incomplete"] = missing;
        }
        Ok(bytes(&answer))
    }

    /// The answer of `permissions.prepare`. Only the modules that have [records](Self::has_a_record) answer to that.
    pub fn prepare(&self, at: At, call: &Call, real: Millis) -> Answer {
        if let Some(refusal) = &self.refuses_calls {
            return refused_with(refusal);
        }
        let mut params = params(call, &["action", "clientFeatures", "targets"]);
        assert_eq!(
            params.remove("clientFeatures"),
            Some(json!(["permissions-sign"]))
        );
        let mut targets = params.remove("targets").expect("something");
        let held = targets.as_array().expect("a list").iter().map(|target| {
            let mut on = self.live.iter().filter(|((its, ..), _)| *its == at);
            let digest = target["record_digest"].as_str();
            let (_, grant) = on.find(|((_, module, id), _)| {
                target["module"] == **module && target["id"] == **id
            })?;
            grant
                .record
                .clone()
                .filter(|held| Some(&*held.digest()) == digest)
        });
        if let Some(held) = held.collect::<Option<Vec<Held>>>() {
            let names = (0..3).map(|at| (box_of(at), name_of(at))).collect();
            let reply = match params["action"].as_str() {
                Some("lift") => prepare_lift(&format!("{real:032x}"), &held, &names, real),
                _ => prepare_confirm(&held, &names, real),
            };
            return Answer::Body(bytes(&json!({ "result": reply })));
        }
        for target in targets.as_array_mut().expect("a list") {
            let target = target.as_object_mut().expect("an object");
            assert!(target.remove("record_digest").is_some());
        }
        let refusal =
            json!({"outcome": "refused", "code": "module_unreachable", "targets": targets});
        Answer::Body(bytes(&json!({ "result": refusal })))
    }

    /// Takes signed records as a real computer does, and tells all others at once.
    pub fn publish(&mut self, at: At, call: &Call, key: Vec<u8>, real: Millis) -> Answer {
        params(call, &["containers_b64url"]);
        self.published.push((at, call.params.clone()));
        if let Some(code) = self.refuses_records.take() {
            return Answer::Refused {
                code: code.to_owned(),
                detail: None,
                message: None,
            };
        }
        let records =
            taken(&call.params, &Trusts(key), &box_of(at), real).expect("it's signed by the phone");
        let mut said = Vec::new();
        for Verified {
            record, payload, ..
        } in records
        {
            let digest = sha256(&record.canonical_bytes().expect("it can be written"));
            let id = match &record {
                Record::Grant(grant) => {
                    let new = Held {
                        record: record.canonical_bytes().expect("it can be written"),
                        payload: payload.expect("what it allows"),
                    };
                    for old in self.live.values_mut() {
                        let is_replaced = (old.record.as_ref())
                            .is_some_and(|old| confirmed(old, real).id() == new.id());
                        if is_replaced {
                            old.record = Some(new.clone());
                            old.waits = false;
                        }
                    }
                    grant.id.clone()
                }
                Record::DenyLift(lift) => {
                    let is_lifted = |held: &Held| {
                        lift.lifts
                            .iter()
                            .any(|one| one.deny_digest == held.digest())
                    };
                    self.live
                        .retain(|_, grant| !grant.record.as_ref().is_some_and(is_lifted));
                    lift.id.clone()
                }
                other => panic!("{other:?}"),
            };
            said.push(json!({"id": id, "record_digest": digest, "state": "queued"}));
        }
        Answer::Body(bytes(&json!({"result": {"records": said}})))
    }

    /// Does what `permissions.revoke` says.
    pub fn revoke(&mut self, at: At, call: &Call) -> Answer {
        if let Some(refusal) = &self.refuses_calls {
            return refused_with(refusal);
        }
        let all: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let target = match all.get("targets") {
            None => &all,
            Some(targets) => {
                assert_eq!(all["scope"], "this_computer");
                &targets[0]
            }
        };
        let id = target["id"].as_str().expect("an id").to_owned();
        let mut modules = MODULES.into_iter().chain([SERVICES]);
        let module = modules.find(|one| target["module"] == **one);
        let module = module.expect("a module");
        let is_off = (self.guards.get(&(at, module))).is_some_and(|guard| guard.off.is_some());
        let key = (at, module, id.clone());
        let next = self.next.remove(&at);
        let mut answer = match (self.live.get_mut(&key), next) {
            (_, Some("declined")) => {
                json!({"outcome": "refused", "code": "operator_confirmation_declined"})
            }
            (_, Some(code @ ("row_changed" | "store_error"))) => {
                json!({"outcome": "refused", "code": code})
            }
            (_, Some("module_unreachable")) => json!({"outcome": "module_unreachable"}),
            (None, _) => json!({"outcome": "already_gone"}),
            (Some(grant), _) if is_off => {
                grant.is_pending = true;
                json!({"outcome": "pending", "message": "It waits for the module."})
            }
            (Some(_), next) => {
                self.live.remove(&key);
                self.live.retain(|(its, one, _), grant| {
                    (*its, *one) != (at, module) || grant.ends_with.as_ref() != Some(&id)
                });
                json!({"outcome": next.unwrap_or("revoked")})
            }
        };
        if let Some(reason) = self.reasons.remove(&at) {
            answer["causes"] = reason;
            if answer["outcome"] == "stopping" {
                answer["message"] = "One run is ending.".into();
            }
        }
        if all.get("targets").is_some() {
            answer["id"] = id.into();
            answer["module"] = module.into();
            answer = json!({ "results": [answer] });
        }
        Answer::Body(bytes(&json!({ "result": answer })))
    }
}
