//! What the person has changed and not saved yet. It holds only what differs from what the computer has, so its length is the
//! number of changes.

mod choice;
mod disk;
mod tools;

use std::{collections::BTreeMap, sync::Arc};

pub(crate) use choice::Choosing;
pub use choice::Missing;
pub(crate) use tools::unticked_of;
pub use tools::{Change, Clash, Item, ToolChange};
use tools::{tool_left, tool_permits};

use crate::facts::*;

/// One changed item, with the name that it had on the screen. The computer may not list it any more when the name is needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Changed {
    pub name: Arc<str>,
    pub change: Change,
}

impl Changed {
    /// Whether the computer would take it, by what it has said last.
    pub fn is_offered(&self, item: &Item, now: &Configuration) -> bool {
        match (item, &self.change) {
            (Item::Tool(tag), Change::Tool(change)) => {
                now.tool(tag).is_some_and(|tool| tool_permits(tool, change))
            }
            (Item::Flow(package), Change::Flow(_)) => {
                now.flow(package).is_some_and(|flow| flow.can_be_switched())
            }
            (Item::Skill(id), Change::Skill(wish)) => {
                now.skill(id).is_some_and(|skill| skill.permits(*wish))
            }
            _ => false,
        }
    }

    /// The provider, when a choice is waiting for one that isn't running.
    pub fn provider_down(&self, item: &Item, now: &Configuration) -> Option<Arc<str>> {
        match (item, &self.change) {
            (Item::Tool(tag), Change::Tool(change)) => {
                let tool = now
                    .tool(tag)
                    .filter(|tool| tool.state == State::ProviderDown)?;
                let provider = change.served_by.as_ref().or(tool.served_by.as_ref());
                Some(
                    provider
                        .or(tool.candidates.first())
                        .unwrap_or(tool.name())
                        .clone(),
                )
            }
            (Item::Flow(package), Change::Flow(_)) => {
                let flow = now
                    .flow(package)
                    .filter(|flow| flow.state == State::ProviderDown)?;
                Some(flow.modules.last().unwrap_or(flow.name()).clone())
            }
            _ => None,
        }
    }
}

/// A plugin that is to be switched, with the row that was on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PluginWish {
    pub on: bool,
    pub row: Plugin,
}

/// What the person wants of an ability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AbilityWish {
    pub name: Arc<str>,
    /// `None` turns it off.
    pub grant: Option<Grant>,
}

/// An ability that is turned on, or that gets another choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    /// The `reach_digest` of the choices that the person has seen.
    pub reach_digest: Arc<str>,
    /// What is chosen, by section, without empty sections.
    pub picks: Picks,
    /// What the person wants for making changes, only when the computer offers the choice.
    pub changes: Option<bool>,
}

/// What has fallen out of the draft because it isn't possible any more. What is so already falls out without a word.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Fallen {
    pub names: Vec<Arc<str>>,
    /// Changes to locked rows had to go because the person couldn't undo them there.
    pub locked: bool,
    /// All changes to skills, because they were made from another list.
    pub skills: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Draft {
    pub items: BTreeMap<Item, Changed>,
    /// The version of the list from which the changes to skills were made.
    skills_from: Option<Arc<str>>,
    pub plugins: BTreeMap<Arc<str>, PluginWish>,
    pub abilities: BTreeMap<Arc<str>, AbilityWish>,
}

impl Draft {
    /// How many changes there are. Everything about one row is one change.
    pub fn count(&self) -> usize {
        self.items.len() + self.plugins.len() + self.abilities.len()
    }

    pub fn has_skills(&self) -> bool {
        self.items.keys().any(|item| matches!(item, Item::Skill(_)))
    }

    /// The person has to verify that it's them before all of it can be saved.
    pub fn needs_check(
        &self,
        now: Option<&Abilities>,
        choices: &BTreeMap<Arc<str>, Choices>,
    ) -> bool {
        self.abilities.iter().any(|(id, wish)| {
            let Some(grant) = &wish.grant else {
                return false;
            };
            let (Some(row), Some(choices)) = (now.and_then(|now| now.find(id)), choices.get(id))
            else {
                return true;
            };
            // Older computers can ask for any grant. With the new choice, dropping access does not need a check.
            grant.changes.is_none()
                || row.access != Access::On
                || grant.changes == Some(true) && row.changes != Some(true)
                || grant.picks.iter().any(|(section, picks)| {
                    let saved = choices.picks.as_ref().and_then(|saved| saved.get(section));
                    picks
                        .iter()
                        .any(|id| !saved.is_some_and(|ids| ids.contains(id)))
                })
        })
    }

    // Taps

    /// Changes something at a tool. Says whether the draft is another one now.
    pub fn edit_tool(
        &mut self,
        now: &Configuration,
        tag: &str,
        edit: impl FnOnce(&Tool, &mut ToolChange),
    ) -> bool {
        let Some(tool) = now.tool(tag).cloned() else {
            return false;
        };
        let item = Item::Tool(tool.tag.clone());
        let held = self.tool(tag).cloned().unwrap_or_default();
        let mut wanted = held.clone();
        edit(&tool, &mut wanted);
        // While its tools can't be listed, only the check box can be changed. Details that were chosen before stay.
        let mut only_switched = held.clone();
        only_switched.checked = wanted.checked;
        let is_possible = match tool.can_be_changed() {
            true => tool_permits(&tool, &wanted),
            false => tool.can_be_switched() && wanted == only_switched,
        };
        if !is_possible || wanted == held {
            return false;
        }
        let left = tool_left(&tool, &wanted);
        self.put(
            item,
            tool.name(),
            Change::Tool(left.clone()),
            left.is_empty(),
        );
        left != held
    }

    pub fn switch_flow(&mut self, now: &Configuration, package: &str, on: bool) -> bool {
        let Some(flow) = now.flow(package).filter(|flow| flow.can_be_switched()) else {
            return false;
        };
        let item = Item::Flow(flow.package.clone());
        let was = self.flow(package).unwrap_or(flow.checked);
        self.put(item, flow.name(), Change::Flow(on), on == flow.checked);
        was != on
    }

    /// `seen` is the version of the list that was on the screen.
    pub fn choose_skill(
        &mut self,
        now: &Configuration,
        id: &str,
        wish: SkillWish,
        seen: &str,
    ) -> bool {
        let Some(skills) = now
            .skills
            .as_ref()
            .filter(|skills| *skills.revision == *seen)
        else {
            return false;
        };
        let Some(skill) = now.skill(id).filter(|skill| skill.permits(wish)) else {
            return false;
        };
        let waits = self.skill(id);
        if waits == Some(wish) {
            return false;
        }
        let changes_nothing = !skill.changes_with(wish, waits) || skill.has_saved(wish);
        let item = Item::Skill(skill.id.clone());
        self.put(item, &skill.title, Change::Skill(wish), changes_nothing);
        self.skills_from = self.has_skills().then(|| skills.revision.clone());
        waits.is_some() || !changes_nothing
    }

    /// `row` is the one that was on the screen and is still in the list.
    pub fn switch_plugin(&mut self, row: &Plugin, on: bool) -> bool {
        let was = self.plugins.get(&row.package).map(|wish| wish.on);
        if on == (row.access == Access::On) {
            self.plugins.remove(&row.package);
            return was.is_some();
        }
        let row = row.clone();
        self.plugins
            .insert(row.package.clone(), PluginWish { on, row });
        was != Some(on)
    }

    fn put(&mut self, item: Item, name: &Arc<str>, change: Change, is_nothing: bool) {
        if is_nothing {
            self.items.remove(&item);
        } else {
            let name = name.clone();
            self.items.insert(item, Changed { name, change });
        }
    }

    // What is in it

    pub fn tool(&self, tag: &str) -> Option<&ToolChange> {
        match &self.items.get(&Item::Tool(tag.into()))?.change {
            Change::Tool(change) => Some(change),
            _ => None,
        }
    }

    pub fn flow(&self, package: &str) -> Option<bool> {
        match self.items.get(&Item::Flow(package.into()))?.change {
            Change::Flow(on) => Some(on),
            _ => None,
        }
    }

    pub fn skill(&self, id: &str) -> Option<SkillWish> {
        match self.items.get(&Item::Skill(id.into()))?.change {
            Change::Skill(wish) => Some(wish),
            _ => None,
        }
    }

    // What becomes of it

    /// All changes to skills fall out. Says whether there were any.
    pub fn drop_skills(&mut self) -> bool {
        let had_any = self.has_skills();
        self.items.retain(|item, _| !matches!(item, Item::Skill(_)));
        self.skills_from = None;
        had_any
    }

    /// Compares each change to a tool, a flow or a skill with what the computer has now. `waits` is what the computer is still
    /// setting up. The row can say already that such a flow is on, and that proves nothing.
    pub fn compare_items(&mut self, now: &Configuration, waits: &[Item]) -> Fallen {
        let mut fallen = Fallen::default();
        let revision = now.skills.as_ref().map(|skills| &skills.revision);
        if self.has_skills() && self.skills_from.as_ref() != revision {
            // A skill can come from another place now, or under another rule. The choice was made for the old one.
            fallen.skills = self.drop_skills();
        }
        self.items.retain(|item, changed| {
            if waits.contains(item) {
                return true;
            }
            let is_so = match (item, &mut changed.change) {
                (Item::Tool(tag), Change::Tool(change)) => now.tool(tag).and_then(|tool| {
                    let left = tool_left(tool, change);
                    if left.is_empty() {
                        return Some(true);
                    }
                    if tool.has_a_lock() {
                        fallen.locked = true;
                        return Some(true);
                    }
                    *change = left;
                    (tool.can_be_switched() || tool.state == State::ProviderDown).then_some(false)
                }),
                (Item::Flow(package), Change::Flow(on)) => now.flow(package).and_then(|flow| {
                    let is_so = flow.checked == *on;
                    if !is_so && flow.has_a_lock() {
                        fallen.locked = true;
                        return Some(true);
                    }
                    (is_so || flow.can_be_switched() || flow.state == State::ProviderDown)
                        .then_some(is_so)
                }),
                (Item::Skill(id), Change::Skill(wish)) => now.skill(id).map(|skill| {
                    let is_so = skill.has_saved(*wish);
                    if !is_so && skill.is_locked() {
                        fallen.locked = true;
                        return true;
                    }
                    is_so
                }),
                _ => None,
            };
            if is_so.is_none() {
                fallen.names.push(changed.name.clone());
            }
            is_so == Some(false)
        });
        if !self.has_skills() {
            self.skills_from = None;
        }
        fallen
    }

    /// A change to a plugin stays only while its row is exactly the one that the person has seen. It never goes over to a row
    /// that has taken its place.
    pub fn compare_plugins(&mut self, now: &Plugins) -> Fallen {
        let mut fallen = Fallen::default();
        self.plugins.retain(|package, wish| {
            let row = now.sole(package);
            if row == Some(&wish.row) {
                return true;
            }
            let is_so = row.is_some_and(|row| {
                let wanted = if wish.on { Access::On } else { Access::Off };
                row.problem.is_none() && row.access == wanted
            });
            if !is_so {
                fallen.names.push(wish.row.name());
            }
            false
        });
        fallen
    }

    /// Whether the choice of an ability that is on by now is the one of the draft, is said by its choices and not by this list.
    pub fn compare_abilities(&mut self, now: &Abilities) -> Fallen {
        let mut fallen = Fallen::default();
        self.abilities.retain(|id, wish| {
            let is_so = now
                .find(id)
                .and_then(|row| match (&wish.grant, &row.access) {
                    (None, Access::Off) => Some(true),
                    (None, Access::On) => Some(false),
                    (Some(grant), Access::On | Access::Off)
                        if row.unavailable.is_none()
                            && grant.changes.is_some() == row.changes.is_some() =>
                    {
                        Some(false)
                    }
                    _ => None,
                });
            if is_so.is_none() {
                fallen.names.push(wish.name.clone());
            }
            is_so == Some(false)
        });
        fallen
    }

    // What holds it back

    /// A tool whose details were changed, while the computer can't list its tools. Nobody can say then whether they fit.
    pub fn waits_for_tools(&self, now: &Configuration) -> Option<Arc<str>> {
        let waits = |tool: &&Arc<Tool>| {
            tool.state == State::CatalogUnavailable
                && self.tool(&tool.tag).is_some_and(ToolChange::has_details)
        };
        now.all_tools().find(waits).map(|tool| tool.name().clone())
    }

    /// Two tools with one name, as things would be after a save.
    pub fn clash(&self, now: &Configuration) -> Option<Clash> {
        let mut names: BTreeMap<&Arc<str>, (&Tool, &Arc<str>)> = BTreeMap::new();
        for tool in now.all_tools() {
            let change = self.tool(&tool.tag);
            let is_on = change.and_then(|it| it.checked).unwrap_or(tool.checked);
            let is_direct = match change.and_then(|change| change.way) {
                Some(way) => way == Way::Direct,
                None => *tool.delivery == *Way::Direct.word(),
            };
            let service = change.and_then(|change| change.served_by.as_ref());
            let (Some(tools), Some(service)) =
                (tool.tools_of(service), service.or(tool.served_by.as_ref()))
            else {
                continue;
            };
            if !is_on || !is_direct {
                continue;
            }
            let own = unticked_of(tools);
            let unticked = change.and_then(|it| it.unticked.as_ref()).unwrap_or(&own);
            for single in tools
                .iter()
                .filter(|single| !unticked.contains(&single.name))
            {
                match names.get(&single.name) {
                    Some((first, theirs)) if *theirs != service => {
                        return Some(Clash {
                            name: single.name.clone(),
                            tags: [first.tag.clone(), tool.tag.clone()],
                            services: [(*theirs).clone(), service.clone()],
                            titles: [first.name().clone(), tool.name().clone()],
                        });
                    }
                    _ => {
                        names.insert(&single.name, (tool, service));
                    }
                }
            }
        }
        None
    }

    pub fn skills_from(&self) -> Option<&Arc<str>> {
        self.skills_from.as_ref()
    }
}
