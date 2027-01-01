//! From the bytes of an answer to its facts, each row by itself. A row that can't be read is left out and counted.

use std::{collections::BTreeMap, collections::BTreeSet, sync::Arc};

use serde_json::value::RawValue;

use crate::{
    facts::*,
    json::{Member, Members},
};

/// `agent.configuration`. `None` if it isn't one.
pub(crate) fn configuration(body: &[u8]) -> Option<Configuration> {
    let answer = Members::of_answer(body)?;
    configuration_of(&answer)
}

pub(crate) fn configuration_of(answer: &Members<'_>) -> Option<Configuration> {
    let persona = answer.object("persona")?.text("id")?;
    let mut seen = BTreeSet::new();
    let (tools, unread) = rows(&answer.list("capabilities")?, tool, |it| &it.tag, &mut seen);
    let other = answer.object("other");
    let others = |name| other.as_ref().and_then(|other| other.list(name));
    let (other_tools, more) = match others("capabilities") {
        Some(list) => rows(&list, tool, |it| &it.tag, &mut seen),
        None => (Vec::new(), 0),
    };
    let unreadable_tools = unread + more;
    let mut seen = BTreeSet::new();
    let own = |raw: &RawValue| flow(raw, false);
    let (mut flows, unread) = rows(&answer.list("flows")?, own, |it| &it.package, &mut seen);
    let mut unreadable_flows = unread;
    if let Some(list) = others("flows") {
        // One that the persona lists, too, isn't a second one. Its own row counts.
        let declared = seen.clone();
        let is_new = |raw: &&RawValue| {
            let package = Members::of(raw).and_then(|row| row.text("package"));
            package.is_none_or(|package| !declared.contains(&package))
        };
        let list: Vec<&RawValue> = list.into_iter().filter(is_new).collect();
        let (more, unread) = rows(&list, |raw| flow(raw, true), |it| &it.package, &mut seen);
        flows.extend(more);
        unreadable_flows += unread;
    }
    Some(Configuration {
        revision: answer.read("revision"),
        persona,
        persona_info: answer
            .read("persona")
            .as_ref()
            .and_then(phone_wire::PersonaInfo::read),
        persona_pair: persona_pair(answer),
        tools,
        other_tools,
        flows,
        skills: answer.object("skillInventory").and_then(|it| skills(&it)),
        unreadable_tools,
        unreadable_flows,
    })
}

fn persona_pair(
    answer: &Members<'_>,
) -> Option<(phone_wire::PersonaIdentity, phone_wire::PersonaIdentity)> {
    let read = |key| phone_wire::PersonaIdentity::read(&answer.read(key)?);
    Some((read("persona_in_effect")?, read("persona")?))
}

/// Reads the rows of a list, each once. Gives those that could be read, and how many couldn't.
fn rows<T>(
    list: &[&RawValue],
    read: impl Fn(&RawValue) -> Option<T>,
    id: impl Fn(&T) -> &Arc<str>,
    seen: &mut BTreeSet<Arc<str>>,
) -> (Vec<Arc<T>>, usize) {
    let mut found = Vec::with_capacity(list.len());
    for raw in list {
        let row = read(raw).filter(|row| !id(row).is_empty() && !seen.contains(id(row)));
        if let Some(row) = row {
            seen.insert(id(&row).clone());
            found.push(Arc::new(row));
        }
    }
    let unread = list.len() - found.len();
    (found, unread)
}

fn need(row: &Members<'_>) -> Option<Option<Need>> {
    let word = row.get::<String>("need").unless_broken()?;
    Some(word.map(|word| Need::of(word.into())))
}

fn singles(list: Vec<&RawValue>) -> Option<Vec<Single>> {
    let read = |raw: &RawValue| {
        let tool = Members::of(raw)?;
        Some(Single {
            name: tool.text("name")?,
            unticked: tool.read("unticked")?,
        })
    };
    list.into_iter().map(read).collect()
}

fn tool(raw: &RawValue) -> Option<Tool> {
    let row = Members::of(raw)?;
    let mut candidate_tools = BTreeMap::new();
    let lists: BTreeMap<String, &RawValue> = row.read("candidate_tools").unwrap_or_default();
    for (service, list) in lists {
        // One that can't be read is like one that isn't there: its tools can't be unchecked.
        let list = serde_json::from_str(list.get()).ok();
        if let Some(tools) = list.and_then(singles) {
            candidate_tools.insert(service.into(), tools);
        }
    }
    Some(Tool {
        tag: row.text("tag")?,
        title: row.text("title")?,
        summary: row.words("summary"),
        checked: row.read("checked")?,
        locked: row.read("locked")?,
        need: need(&row)?,
        state: State::of(row.text("state")?),
        delivery: row.text("delivery")?,
        deliveries: row.texts("deliveries")?,
        served_by: (row.get::<String>("served_by").unless_broken()?).map(Into::into),
        candidates: row.texts("candidates")?,
        tools: singles(row.list("tools")?)?,
        candidate_tools,
    })
}

fn flow(raw: &RawValue, is_extra: bool) -> Option<Flow> {
    let row = Members::of(raw)?;
    Some(Flow {
        package: row.text("package")?,
        title: row.text("title")?,
        purpose: row.words("purpose"),
        checked: row.read("checked")?,
        locked: row.read("locked")?,
        need: need(&row)?,
        state: State::of(row.text("state")?),
        starts: match row.text("runs").as_deref() {
            Some("automatic") => Starts::Automatic,
            Some("on_demand") => Starts::OnDemand,
            _ => Starts::Other,
        },
        modules: (row.object("requires"))
            .and_then(|requires| requires.texts("modules"))
            .unwrap_or_default(),
        template: row.text("template_id"),
        copies: row.texts("flow_ids").unwrap_or_default(),
        can_turn_on: row.get("can_turn_on").unless_broken()?,
        can_turn_off: row.get("can_turn_off").unless_broken()?,
        from_ability: (row.get::<String>("from_ability").unless_broken()?).map(Into::into),
        is_extra,
    })
}

fn skills(inventory: &Members<'_>) -> Option<Skills> {
    let revision = inventory.text("revision").filter(|it| !it.is_empty())?;
    let list = inventory.list("items")?;
    let (items, unreadable) = rows(&list, skill, |it| &it.id, &mut BTreeSet::new());
    let silent = inventory.list("unavailableSources").unwrap_or_default();
    let silent = silent.into_iter().map(|raw| {
        let source = Members::of(raw);
        let words = |name| source.as_ref().and_then(|source| source.words(name));
        SilentSource {
            kind: words("kind").unwrap_or_default(),
            reason_code: words("reasonCode"),
            reason: words("reason"),
        }
    });
    Some(Skills {
        revision,
        items,
        silent: silent.collect(),
        unreadable,
    })
}

fn skill(raw: &RawValue) -> Option<Skill> {
    let row = Members::of(raw)?;
    let source = row.object("source")?;
    // A word that isn't known is as if there were none. Only for the saved choice that would be wrong: it would look as if the
    // person had never chosen.
    let known = |name| row.text(name).and_then(|word| Use::of(&word));
    let chosen = match row.get::<String>("override") {
        Member::Absent => None,
        Member::Is(word) => Some(Use::of(&word)?),
        Member::Broken => return None,
    };
    Some(Skill {
        id: row.text("id")?,
        title: row.text("title")?,
        source: Source {
            kind: source.words("kind").unwrap_or_default(),
            label: source.words("label").unwrap_or_default(),
            reference: source.words("reference"),
        },
        need: (row.get::<String>("personaNeed").unless_broken()?).map(|it| Need::of(it.into())),
        effective: known("effective"),
        default: known("default"),
        allowed: (row.texts("allowed").unwrap_or_default().iter())
            .filter_map(|word| Use::of(word))
            .collect(),
        chosen,
        reason_code: (row.get::<String>("reasonCode").unless_broken()?).map(Into::into),
        reason: row.words("reason"),
        shortcut: match row.text("pinState").as_deref() {
            Some("absent" | "present") => Shortcut::Settled,
            Some("pending_add") => Shortcut::WillBeAdded,
            Some("pending_remove") => Shortcut::WillBeRemoved,
            _ => Shortcut::Unknown,
        },
    })
}

/// `plugin_access.list`.
pub(crate) fn plugins(body: &[u8]) -> Option<Plugins> {
    let list = Members::of_answer(body)?.list("plugins")?;
    let read: Vec<(Option<Plugin>, Option<Arc<str>>)> =
        list.iter().map(|raw| plugin(raw)).collect();
    let mut packages: BTreeMap<Arc<str>, usize> = BTreeMap::new();
    let mut permissions: BTreeMap<Arc<str>, usize> = BTreeMap::new();
    for (row, permission) in &read {
        if let Some(row) = row {
            *packages.entry(row.package.clone()).or_default() += 1;
        }
        // A permission on a row without a package makes it unclear all the same.
        if let Some(permission) = permission {
            *permissions.entry(permission.clone()).or_default() += 1;
        }
    }
    let rows: Vec<Plugin> = (read.into_iter())
        .filter_map(|(row, permission)| {
            let mut row = row?;
            let is_shared = permission.is_some_and(|it| permissions[&it] > 1);
            if packages[&row.package] > 1 {
                row.problem = Some(PluginProblem::Twice);
            } else if is_shared {
                row.problem = Some(PluginProblem::SharedPermission);
            }
            if row.problem.is_some() {
                row.permission = None;
            }
            Some(row)
        })
        .collect();
    Some(Plugins {
        unreadable: list.len() - rows.len(),
        rows,
    })
}

/// A plugin if the row names one, and the permission that stands in the row.
fn plugin(raw: &RawValue) -> (Option<Plugin>, Option<Arc<str>>) {
    let Some(row) = Members::of(raw) else {
        return (None, None);
    };
    let permission = row.get::<String>("permission_id");
    let is_broken = match &permission {
        Member::Absent => row.has("permission_id"),
        Member::Is(id) => id.is_empty(),
        Member::Broken => true,
    };
    let permission: Option<Arc<str>> = permission
        .if_readable()
        .filter(|id| !id.is_empty())
        .map(Into::into);
    let Some(package) = row.text("package") else {
        return (None, permission);
    };
    let state = row.text("state");
    let is_broken = is_broken || package.is_empty() || state.is_none();
    let fleet = row.get::<PluginFleet>("fleet");
    let is_shared = !matches!(&fleet, Member::Absent) || row.read("shared") == Some(true);
    let fleet = fleet
        .if_readable()
        .filter(|fleet| !fleet.grant_id.trim().is_empty() && !fleet.row_key.trim().is_empty());
    let plugin = Plugin {
        package,
        title: row.words("title"),
        access: Access::of(state.unwrap_or_default()),
        permission: permission.clone().filter(|_| !is_broken),
        is_shared,
        fleet,
        problem: is_broken.then_some(PluginProblem::Unreadable),
    };
    (Some(plugin), permission)
}

/// `ability_access.list`.
pub(crate) fn abilities(body: &[u8]) -> Option<Abilities> {
    let answer = Members::of_answer(body)?;
    let list = answer.list("abilities")?;
    let read = |raw: &RawValue| {
        let row = Members::of(raw)?;
        let changes = row.get("changes").unless_broken()?;
        if row.has("changes") && changes.is_none() {
            return None;
        }
        Some(Ability {
            id: row.text("ability")?,
            title: row.text("title")?,
            version: row.text("version")?,
            acts: row.read("acts")?,
            access: Access::of(row.text("state")?),
            changes,
            unavailable: (row.get::<String>("unavailable").unless_broken()?).map(Into::into),
            may_still_finish: row.text("withdrawal").as_deref() == Some("unconfirmed"),
            message: row.words("message"),
        })
    };
    let (rows, unreadable) = rows(&list, read, |it| &it.id, &mut BTreeSet::new());
    let at_once = answer.object("grant_items").and_then(|it| it.read("max"));
    Some(Abilities {
        rows,
        at_once: at_once.filter(|max| *max > 0),
        unreadable,
    })
}

/// `ability_access.choices`. A choice is one decision, so one broken part makes all of it unreadable.
pub(crate) fn choices(body: &[u8]) -> Option<Choices> {
    let answer = Members::of_answer(body)?;
    let read = |raw: &RawValue| {
        let section = Members::of(raw)?;
        let choice = |raw: &RawValue| {
            let choice = Members::of(raw)?;
            Some(Choice {
                id: choice.text("id")?,
                label: choice.text("label")?,
                detail: choice.words("detail"),
            })
        };
        let texts = |name| -> Option<Vec<Arc<str>>> {
            let texts: Option<Vec<String>> = section.get(name).unless_broken()?;
            Some(
                texts
                    .unwrap_or_default()
                    .into_iter()
                    .map(Into::into)
                    .collect(),
            )
        };
        let choices: Option<Vec<Choice>> =
            section.list("options")?.into_iter().map(choice).collect();
        Some(Section {
            key: section.text("key")?,
            label: section.text("label")?,
            noun: section.text("item_noun")?,
            min: section.read("min")?,
            max: section.read("max")?,
            choices: choices?,
            default: texts("default")?,
            exclusive: texts("exclusive")?,
            searchable: section.read("searchable") == Some(true),
            empty: section.words("empty"),
        })
    };
    let sections: Option<Vec<Section>> = answer.list("sections")?.into_iter().map(read).collect();
    let picks: Option<BTreeMap<String, Vec<String>>> = answer.get("picks").unless_broken()?;
    let shared = |(section, ids): (String, Vec<String>)| {
        (section.into(), ids.into_iter().map(Into::into).collect())
    };
    Some(Choices {
        reach_digest: answer.text("reach_digest").filter(|it| !it.is_empty())?,
        sections: sections?,
        picks: picks.map(|picks| picks.into_iter().map(shared).collect()),
    })
}

/// `worker.roles`: the three jobs, in the order of the page.
pub(crate) fn roles(body: &[u8]) -> Option<Vec<Role>> {
    let list = Members::of_answer(body)?.list("contracts")?;
    let rows: Vec<Members<'_>> = list.into_iter().filter_map(Members::of).collect();
    let role = |(contract, job): (&str, Job)| {
        let row = (rows.iter()).find(|row| row.text("contract").as_deref() == Some(contract));
        let word = |name| row.and_then(|row| row.text(name));
        let role = row.and_then(|row| row.object("role"));
        Role {
            job,
            from: match word("source").as_deref() {
                Some("builtin") => RoleFrom::BuiltIn,
                Some("computer") => RoleFrom::Computer,
                Some("persona") => RoleFrom::Persona,
                _ => RoleFrom::Unknown,
            },
            package: role.and_then(|role| Some((role.text("package")?, role.text("version")?))),
            is_invalid: word("state").as_deref() == Some("invalid"),
        }
    };
    let jobs = [
        ("prefrontal/worker.swe@1", Job::Masons),
        ("prefrontal/reader@1", Job::Sidekicks),
        ("prefrontal/panelist@1", Job::Panel),
    ];
    Some(jobs.into_iter().map(role).collect())
}

/// What `project.get_pack` says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ProjectPack {
    Set(Memory),
    /// The project names none. The chat knows which one it uses.
    Unset,
}

pub(crate) fn project_pack(body: &[u8]) -> Option<ProjectPack> {
    let answer = Members::of_answer(body)?;
    match &*answer.text("state")? {
        "set" => {
            let pack = answer.object("pack")?;
            Some(ProjectPack::Set(Memory::Pack {
                name: pack.text("name")?,
                version: pack.text("version"),
            }))
        }
        "unset" => Some(ProjectPack::Unset),
        _ => None,
    }
}

/// The built-in memory pack. A chat names it like any other.
const BUILT_IN: &str = "@cortexkit/memory-swe";

/// The section `meta` of `session_data.read`: the pack that the chat uses for its project.
pub(crate) fn pack_in_use(body: &[u8]) -> Option<Memory> {
    let answer = Members::of_answer(body)?;
    if answer.text("state").as_deref() != Some("ready") {
        return Some(Memory::NotSaid);
    }
    let packs = answer
        .object("row")
        .and_then(|row| row.object("memory_packs"));
    let Some(chosen) = packs.and_then(|packs| packs.object("project")) else {
        return Some(Memory::NotSaid);
    };
    Some(match &*chosen.text("state")? {
        "chosen" => match chosen.text("name") {
            Some(name) if &*name == BUILT_IN => Memory::BuiltIn,
            Some(name) => Memory::Pack {
                name,
                version: chosen.text("version"),
            },
            None => Memory::NotSaid,
        },
        "unresolved" => Memory::Unresolved,
        _ => Memory::NotInUse,
    })
}

/// A notice of `agent.configuration_watch`: whether something has changed, and the revision by then. `None` if it's about
/// another Fonso or can't be read.
pub(crate) fn notice(body: &[u8], fonso: &str) -> Option<(bool, Option<i64>)> {
    let notice = Members::of_answer(body)?;
    if notice.text("agentId").as_deref() != Some(fonso) {
        return None;
    }
    let is_first = notice.text("kind").as_deref() == Some("resync");
    Some((!is_first, notice.read("revision")))
}
