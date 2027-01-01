//! The rows of each tab, and the page of a single tool.

use std::{collections::BTreeSet, sync::Arc};

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use super::*;
use crate::{
    draft::{Choosing, Item, unticked_of},
    events::Tab,
    facts::*,
    makeup::{LeavingPhase, Makeup},
    reading::What,
};

/// With more choices than this, a list has a field to search in it.
const WITHOUT_SEARCH: usize = 5;

fn group(group: Group, count: impl Into<Option<usize>>) -> Line {
    let count = count.into();
    Line {
        key: Key::Group(group),
        row: Row::Group { count, on: None },
    }
}

/// Collects the rows of one tab.
struct Lines(Vec<Line>, u8);

impl Lines {
    fn new() -> Self {
        Self(Vec::new(), 0)
    }

    fn put(&mut self, key: Key, row: Row) {
        self.0.push(Line { key, row });
    }

    fn remark(&mut self, remark: Remark) {
        self.put(Key::Remark(self.1), Row::Remark(remark));
        self.1 += 1;
    }

    fn unreadable(&mut self, count: usize) {
        if count > 0 {
            self.remark(Remark::Unreadable(count));
        }
    }
}

impl Makeup {
    pub(super) fn page(&self) -> Page {
        self.page_of(self.tab)
    }

    pub(crate) fn page_of(&self, tab: Tab) -> Page {
        let mut lines = Lines::new();
        match tab {
            Tab::Tools => self.tools(&mut lines),
            Tab::Flows => self.flows(&mut lines),
            Tab::Skills => self.skills(&mut lines),
            Tab::Workers => self.workers(&mut lines),
            Tab::Plugins => self.plugins(&mut lines),
            Tab::Abilities => self.abilities(&mut lines),
            Tab::Memory => self.memory(&mut lines),
        }
        Page {
            tab,
            lines: lines.0,
        }
    }

    /// Says that something isn't there yet, or that its newest reading has failed.
    fn not_read(&self, what: &What, is_there: bool, lines: &mut Lines) {
        match self.reading.trouble(what) {
            // The frame says already that the computer is silent.
            Some(_) if self.is_silent() => {}
            Some(trouble) => lines.remark(Remark::NotRead(trouble.clone())),
            None if !is_there => lines.remark(Remark::Reading),
            None => {}
        }
    }

    // Tools

    /// By what the persona says of them, and never by whether they are checked. So no tap moves a row.
    fn tools(&self, lines: &mut Lines) {
        let Some(now) = &self.reading.configuration else {
            return self.not_read(&What::Configuration, false, lines);
        };
        Self::list_tools(now, lines, Some(self));
    }

    fn list_tools(now: &Configuration, lines: &mut Lines, live: Option<&Self>) {
        let mut needs = vec![Need::Mandatory, Need::Recommended, Need::Optional];
        for need in now.tools.iter().filter_map(|tool| tool.need.as_ref()) {
            if !needs.contains(need) {
                needs.push(need.clone());
            }
        }
        let mut put = |name: Group, tools: Vec<&Arc<Tool>>| {
            if !tools.is_empty() {
                lines.0.push(group(name, tools.len()));
            }
            for tool in tools {
                lines.put(
                    Key::Tool(tool.tag.clone()),
                    Row::Tool(Self::tool_row(tool, now, live)),
                );
            }
        };
        for need in needs {
            let its = now
                .tools
                .iter()
                .filter(|tool| tool.need.as_ref() == Some(&need));
            put(Group::Tools(need.clone()), its.collect());
        }
        let without = now.tools.iter().filter(|tool| tool.need.is_none());
        put(Group::OtherTools, without.chain(&now.other_tools).collect());
        lines.unreadable(now.unreadable_tools);
        if lines.0.is_empty() {
            lines.remark(Remark::Nothing);
        }
    }

    fn tool_row(tool: &Tool, now: &Configuration, live: Option<&Self>) -> ToolRow {
        let change = live.and_then(|live| live.draft.tool(&tool.tag));
        let is_locked = tool.has_a_lock();
        let on = change
            .and_then(|change| change.checked)
            .unwrap_or(tool.checked);
        let saved = Way::of(&tool.delivery);
        let is_known = saved.is_some()
            && !matches!(tool.state, State::Other(_) | State::NeedsSetup)
            && !matches!(tool.need, Some(Need::Other(_)));
        let service = change.and_then(|change| change.served_by.as_ref());
        ToolRow {
            name: tool.name().clone(),
            summary: tool.summary.clone(),
            checked: is_known.then_some(on),
            is_locked,
            can_change: live.is_some() && tool.can_be_switched() && now.revision.is_some(),
            is_changed: change.is_some(),
            way: live
                .map_or(saved, |live| live.way(tool))
                .filter(|_| on && !is_locked),
            other_way: saved.is_none().then(|| tool.delivery.clone()),
            state: tool.state.clone(),
            service: service
                .or(tool.served_by.as_ref())
                .or(tool.candidates.first())
                .cloned(),
        }
    }

    /// The way that is chosen. While the computer can't list the single tools, the draft's choice waits and the saved one counts.
    fn way(&self, tool: &Tool) -> Option<Way> {
        let change = self.draft.tool(&tool.tag);
        let wanted = change.filter(|_| tool.state != State::CatalogUnavailable);
        wanted
            .and_then(|change| change.way)
            .or(Way::of(&tool.delivery))
    }

    pub(crate) fn tool_page(&self, tag: &str) -> Option<ToolPage> {
        let now = self.reading.configuration.as_ref()?;
        let tool = now.tool(tag)?;
        let change = self.draft.tool(tag);
        let is_listed = tool.state != State::CatalogUnavailable;
        let is_locked = tool.has_a_lock();
        let can_change = tool.can_be_changed() && now.revision.is_some();
        let ways = tool.deliveries.iter().filter_map(|word| Way::of(word));
        let service = change.and_then(|change| change.served_by.as_ref());
        let chosen = service.or(tool.served_by.as_ref());
        let services = tool
            .candidates
            .iter()
            .map(|one| (one.clone(), Some(one) == chosen));
        let tools = tool
            .tools_of(service)
            .filter(|_| is_listed)
            .unwrap_or_default();
        let own = unticked_of(tools);
        let unticked = change
            .and_then(|change| change.unticked.as_ref())
            .unwrap_or(&own);
        let has_several = tool.candidates.len() > 1 && !is_locked && is_listed;
        Some(ToolPage {
            tag: tool.tag.clone(),
            row: Self::tool_row(tool, now, Some(self)),
            ways: if can_change {
                ways.collect()
            } else {
                Vec::new()
            },
            way: self.way(tool),
            services: if has_several {
                services.collect()
            } else {
                Vec::new()
            },
            tools: (tools.iter())
                .map(|tool| (tool.name.clone(), !unticked.contains(&tool.name)))
                .collect(),
            can_change,
            clash: self.clash().filter(|clash| clash.tags.contains(&tool.tag)),
        })
    }

    // Flows

    fn flows(&self, lines: &mut Lines) {
        let mut counts = None;
        match &self.running {
            RunningFlows::NotRead => {
                lines.0.push(group(Group::Active, None));
                lines.remark(Remark::Reading);
            }
            RunningFlows::Failed => {
                lines.0.push(group(Group::Active, None));
                lines.remark(Remark::NotRead(crate::reading::Trouble::NoAnswer));
            }
            RunningFlows::NotShared => {
                lines.0.push(group(Group::Active, None));
                lines.remark(Remark::FlowsNotShared);
            }
            RunningFlows::Read {
                flows,
                is_old,
                is_incomplete,
            } => {
                let mut seen = BTreeSet::new();
                let flows: Vec<&RunningFlow> =
                    flows.iter().filter(|it| seen.insert(&it.id)).collect();
                // One that may be missing makes every number a guess.
                let known = |count| (!is_incomplete).then_some(count);
                let (active, rest): (Vec<&RunningFlow>, Vec<&RunningFlow>) =
                    flows.iter().partition(|flow| flow.is_active);
                let put = |flows: &[&RunningFlow], lines: &mut Lines| {
                    for flow in flows {
                        let row = Row::Running((*flow).clone());
                        lines.put(Key::Running(flow.id.clone()), row);
                    }
                };
                lines.0.push(group(Group::Active, known(active.len())));
                put(&active, lines);
                if !is_incomplete && flows.is_empty() {
                    lines.remark(Remark::Nothing);
                }
                if *is_incomplete {
                    lines.remark(Remark::FlowsIncomplete);
                }
                if *is_old {
                    lines.remark(Remark::FlowsAreOld);
                }
                if !rest.is_empty() {
                    lines.0.push(group(Group::NotActive, known(rest.len())));
                    put(&rest, lines);
                }
                if !is_incomplete {
                    counts = Some(active);
                }
            }
        }
        let Some(now) = &self.reading.configuration else {
            return self.not_read(&What::Configuration, false, lines);
        };
        let active = |flow: &Flow| {
            let counts = counts.as_ref()?;
            let is_its_copy = |copy: &&&RunningFlow| match flow.starts {
                Starts::Automatic => flow.copies.contains(&copy.id),
                Starts::OnDemand => {
                    copy.owner.as_ref() == Some(&self.fonso.id)
                        && copy.template.is_some()
                        && copy.template.as_deref() == template_of(flow)
                }
                Starts::Other => false,
            };
            Some(counts.iter().filter(is_its_copy).count()).filter(|count| *count > 0)
        };
        Self::list_flows(now, lines, Some(self), active);
    }

    fn list_flows(
        now: &Configuration,
        lines: &mut Lines,
        live: Option<&Self>,
        active: impl Fn(&Flow) -> Option<usize>,
    ) {
        let mut put = |name: Group, flows: Vec<&Arc<Flow>>| {
            if !flows.is_empty() {
                lines.0.push(group(name, flows.len()));
            }
            for flow in flows {
                let row = Row::Flow(Self::flow_row(flow, now, active(flow), live));
                lines.put(Key::Flow(flow.package.clone()), row);
            }
        };
        // By what is saved, so that a tap doesn't move the row.
        let is_ready = |flow: &&Arc<Flow>| flow.is_extra && !flow.checked;
        put(
            Group::ReadyToAdd,
            now.flows.iter().filter(is_ready).collect(),
        );
        for starts in [Starts::Automatic, Starts::OnDemand, Starts::Other] {
            let its = now
                .flows
                .iter()
                .filter(|flow| !is_ready(flow) && flow.starts == starts);
            put(Group::Available(starts), its.collect());
        }
        lines.unreadable(now.unreadable_flows);
    }

    fn flow_row(
        flow: &Flow,
        now: &Configuration,
        active: Option<usize>,
        live: Option<&Self>,
    ) -> FlowRow {
        let change = live.and_then(|live| live.draft.flow(&flow.package));
        let item = Item::Flow(flow.package.clone());
        let is_being_set_up = live.is_some_and(|live| {
            live.being_set_up
                .iter()
                .any(|request| request.items.contains_key(&item))
        });
        let is_locked = flow.has_a_lock();
        let needs_a_word = match &flow.need {
            Some(Need::Mandatory) => !is_locked,
            Some(Need::Other(_)) => true,
            _ => false,
        };
        let ability = |id: &Arc<str>| {
            let abilities = live.and_then(|live| live.reading.abilities.as_ref());
            let its = abilities.and_then(|abilities| abilities.find(id));
            its.map_or_else(|| id.clone(), |ability| ability.title.clone())
        };
        FlowRow {
            name: flow.name().clone(),
            package: (flow.name() != &flow.package).then(|| flow.package.clone()),
            purpose: flow.purpose.clone(),
            checked: change.unwrap_or(flow.checked),
            is_locked,
            can_change: live.is_some()
                && flow.can_be_switched()
                && !is_being_set_up
                && now.revision.is_some(),
            is_changed: change.is_some(),
            need: flow.need.clone().filter(|_| needs_a_word),
            is_outside: flow.need.is_none(),
            state: flow.state.clone(),
            module: flow.modules.last().cloned(),
            comes_with: flow.from_ability.as_ref().map(ability),
            active,
            is_being_set_up,
            not_saved: live
                .and_then(|live| live.flow_notes.get(&flow.package))
                .cloned(),
        }
    }

    // Skills

    fn skills(&self, lines: &mut Lines) {
        let Some(now) = &self.reading.configuration else {
            return self.not_read(&What::Configuration, false, lines);
        };
        Self::list_skills(now, lines, Some(self));
    }

    fn list_skills(now: &Configuration, lines: &mut Lines, live: Option<&Self>) {
        let Some(skills) = &now.skills else {
            return lines.remark(Remark::NoSkillsNow);
        };
        lines.0.push(group(Group::Skills, skills.items.len()));
        for (number, source) in skills.silent.iter().enumerate() {
            lines.put(Key::Source(number), Row::Source(source.clone()));
        }
        for skill in &skills.items {
            let row = Self::skill_row(skill, &skills.revision, now, live);
            lines.put(Key::Skill(skill.id.clone()), Row::Skill(row));
        }
        lines.unreadable(skills.unreadable);
        if skills.items.is_empty() && skills.silent.is_empty() && skills.unreadable == 0 {
            lines.remark(Remark::Nothing);
        }
    }

    fn skill_row(
        skill: &Skill,
        list: &Arc<str>,
        now: &Configuration,
        live: Option<&Self>,
    ) -> SkillRow {
        let waits = live.and_then(|live| live.draft.skill(&skill.id));
        let is_resetting = waits == Some(SkillWish::Default);
        let can_change = live.is_some() && now.revision.is_some();
        let offered = if can_change {
            skill.offered()
        } else {
            Vec::new()
        };
        let is_locked = skill.is_locked();
        let chosen = match waits {
            Some(SkillWish::Default) => skill.default.filter(|one| skill.offered().contains(one)),
            Some(SkillWish::To(one)) => Some(one),
            None => skill.effective,
        };
        let is_over_the_limit = skill.is_over_the_limit();
        let confirm = skill
            .to_confirm()
            .filter(|one| waits != Some(SkillWish::To(*one)) && can_change);
        let has_to_explain =
            skill.reason_code.is_some() || (is_locked && skill.effective.is_some());
        SkillRow {
            title: skill.title.clone(),
            source: skill.source.clone(),
            chosen,
            offered,
            is_locked,
            is_unavailable: skill.effective.is_none(),
            is_changed: waits.is_some(),
            back_to: skill
                .default
                .filter(|_| skill.can_be_reset() && !is_resetting && can_change),
            resets_to: skill.default.filter(|_| is_resetting && chosen.is_none()),
            confirm: confirm.map(|one| match is_over_the_limit {
                true => Confirm::Use(one),
                false => Confirm::Keep(one),
            }),
            need: (skill.need.clone())
                .filter(|need| matches!(need, Need::Mandatory | Need::Recommended)),
            is_over_the_limit,
            reason_code: skill.reason_code.clone(),
            reason: skill.reason.clone(),
            needs_a_reason: skill.reason.is_none()
                && has_to_explain
                && skill.need != Some(Need::Mandatory),
            // One that can't be used has no shortcut to speak of.
            shortcut: if live.is_some() && skill.effective.is_some() {
                skill.shortcut
            } else {
                Shortcut::Settled
            },
            list: list.clone(),
        }
    }

    pub(crate) fn preview_page(now: &Configuration, tab: crate::PreviewTab) -> Page {
        let mut lines = Lines::new();
        let tab = match tab {
            crate::PreviewTab::Tools => {
                Self::list_tools(now, &mut lines, None);
                Tab::Tools
            }
            crate::PreviewTab::Flows => {
                // There is no Fonso yet, and therefore no list of flows already running for one.
                Self::list_flows(now, &mut lines, None, |_| None);
                if lines.0.is_empty() {
                    lines.remark(Remark::Nothing);
                }
                Tab::Flows
            }
            crate::PreviewTab::Skills => {
                Self::list_skills(now, &mut lines, None);
                Tab::Skills
            }
        };
        Page {
            tab,
            lines: lines.0,
        }
    }

    // Workers and memory

    fn workers(&self, lines: &mut Lines) {
        let roles = self.reading.roles.as_ref();
        lines.0.push(group(Group::Workers, roles.map(Vec::len)));
        self.not_read(&What::Roles, roles.is_some(), lines);
        for role in roles.into_iter().flatten() {
            lines.put(Key::Role(role.job), Row::Role(role.clone()));
        }
    }

    fn memory(&self, lines: &mut Lines) {
        lines.0.push(group(Group::Memory, None));
        let memory = self.reading.memory.as_ref();
        let of_the_chat = self.reading.trouble(&What::PackInUse).is_some();
        let what = if of_the_chat {
            What::PackInUse
        } else {
            What::Pack
        };
        self.not_read(&what, memory.is_some(), lines);
        if let Some(memory) = memory {
            lines.put(Key::Memory, Row::Memory(memory.clone()));
        }
    }

    // Plugins

    fn plugins(&self, lines: &mut Lines) {
        let plugins = self.reading.plugins.as_ref();
        let rows: Vec<PluginRow> = (plugins.iter())
            .flat_map(|plugins| &plugins.rows)
            .map(|plugin| self.plugin_row(plugin))
            .collect();
        let on = rows.iter().filter(|row| row.checked == Some(true)).count();
        lines.0.push(Line {
            key: Key::Group(Group::Plugins),
            row: Row::Group {
                count: plugins.map(|_| rows.len()),
                on: plugins.map(|_| on),
            },
        });
        self.not_read(&What::Plugins, plugins.is_some(), lines);
        let mut seen = BTreeSet::new();
        for (number, row) in rows.into_iter().enumerate() {
            let package = row.package.clone();
            let key = match seen.insert(package.clone()) {
                true => Key::Plugin(package),
                false => Key::PluginAgain(package, number),
            };
            lines.put(key, Row::Plugin(row));
        }
        if let Some(plugins) = plugins {
            lines.unreadable(plugins.unreadable);
            if plugins.rows.is_empty() && plugins.unreadable == 0 {
                lines.remark(Remark::Nothing);
            }
        }
    }

    fn plugin_row(&self, plugin: &Plugin) -> PluginRow {
        let wish = self
            .draft
            .plugins
            .get(&plugin.package)
            .filter(|_| plugin.problem.is_none());
        let leaving = self
            .leaving
            .get(&plugin.package)
            .map(|leaving| &leaving.phase);
        let on = match (wish, leaving) {
            (Some(wish), _) => wish.on,
            // The person has turned it off, and nothing says anything else yet.
            (None, Some(LeavingPhase::Out | LeavingPhase::Taken)) => false,
            _ => plugin.access == Access::On,
        };
        let note = match leaving {
            Some(LeavingPhase::Out | LeavingPhase::Taken) => Some(PluginNote::TurningOff),
            Some(LeavingPhase::Pending(message)) => Some(PluginNote::NotOffYet {
                message: message.clone(),
            }),
            Some(LeavingPhase::NotKnown) => Some(PluginNote::NotKnown),
            None => self.plugin_notes.get(&plugin.package).cloned(),
        };
        PluginRow {
            package: plugin.package.clone(),
            name: plugin.name(),
            checked: (!matches!(plugin.access, Access::Other(_))).then_some(on),
            can_change: self.can_switch_plugin(plugin),
            is_changed: wish.is_some() || leaving == Some(&LeavingPhase::Out),
            is_shared: plugin.is_shared && plugin.access == Access::On,
            only_here: self.only_here.contains(&plugin.package),
            problem: plugin.problem,
            note,
        }
    }

    // Abilities

    fn abilities(&self, lines: &mut Lines) {
        let abilities = self.reading.abilities.as_ref();
        let rows = abilities
            .map(|abilities| &abilities.rows[..])
            .unwrap_or_default();
        let on = rows.iter().filter(|row| self.is_ability_on(row)).count();
        lines.0.push(Line {
            key: Key::Group(Group::Abilities),
            row: Row::Group {
                count: abilities.map(|_| rows.len()),
                on: abilities.map(|_| on),
            },
        });
        self.not_read(&What::Abilities, abilities.is_some(), lines);
        for ability in rows {
            let row = self.ability_row(ability);
            let is_open = row.is_open && !row.is_reading;
            lines.put(Key::Ability(ability.id.clone()), Row::Ability(row));
            if let Some(choosing) = self.choosing.get(&ability.id).filter(|_| is_open) {
                self.choices(&ability.id, choosing, lines);
            }
        }
        if let Some(abilities) = abilities {
            lines.unreadable(abilities.unreadable);
            if rows.is_empty() && abilities.unreadable == 0 {
                lines.remark(Remark::Nothing);
            }
        }
    }

    fn ability_row(&self, ability: &Ability) -> AbilityRow {
        let id = &ability.id;
        let on = self.is_ability_on(ability);
        let checked = (!matches!(ability.access, Access::Other(_))).then_some(on);
        let wish = self.draft.abilities.get(id);
        let is_reading = self.reading.is_out(&What::Choices(id.clone()))
            && (self.starting.contains(id) || !self.choosing.contains_key(id));
        let can_open = on && ability.unavailable.is_none();
        let is_open = can_open && self.open.contains(id);
        let saved = self
            .reading
            .choices
            .get(id)
            .filter(|_| ability.access == Access::On && on);
        AbilityRow {
            id: id.clone(),
            title: ability.title.clone(),
            version: ability.version.clone(),
            acts: ability.acts,
            checked,
            saved_changes: ability.access == Access::On && ability.changes == Some(true),
            changes: checked
                .filter(|on| *on)
                .and_then(|_| self.chosen_changes(ability)),
            can_edit_changes: self.can_edit_changes(ability),
            can_change: self.can_switch_ability(ability),
            is_changed: wish.is_some(),
            unavailable: ability.unavailable.clone(),
            reads: saved.map(names_of_the_saved),
            is_reading: is_reading && (is_open || self.starting.contains(id)),
            is_open,
            can_open,
            note: match self.ability_notes.get(id) {
                None if !on && ability.may_still_finish => Some(AbilityNote::MayStillFinish {
                    message: ability.message.clone(),
                }),
                note => note.cloned(),
            },
        }
    }

    fn choices(&self, id: &Arc<str>, choosing: &Choosing, lines: &mut Lines) {
        for section in &choosing.choices.sections {
            let empty = section.empty_words().cloned();
            let has_search =
                (section.searchable && empty.is_none()) || section.choices.len() > WITHOUT_SEARCH;
            let row = SectionRow {
                label: section.label.clone(),
                min: section.min,
                max: section.max,
                has_search,
                empty,
            };
            lines.put(
                Key::Section(id.clone(), section.key.clone()),
                Row::Section(row),
            );
            let search = self.searches.get(&(id.clone(), section.key.clone()));
            let needle = search.map(|text| folded(text.trim())).unwrap_or_default();
            let has_it = |text: &str| needle.is_empty() || folded(text).contains(&needle);
            let picked = choosing.picked(&section.key);
            for choice in &section.choices {
                if !has_it(&choice.label) && !choice.detail.as_deref().is_some_and(has_it) {
                    continue;
                }
                let key = Key::Choice(id.clone(), section.key.clone(), choice.id.clone());
                let row = ChoiceRow {
                    label: choice.label.clone(),
                    detail: choice.detail.clone(),
                    is_picked: picked.contains(&choice.id),
                    is_round: section.max == 1,
                };
                lines.put(key, Row::Choice(row));
            }
        }
    }
}

/// The template whose copies belong to a flow that the Fonso starts by itself. Only a plain package is the name of its template.
fn template_of(flow: &Flow) -> Option<&str> {
    match &flow.template {
        Some(template) => Some(&**template).filter(|template| !template.is_empty()),
        None => Some(&*flow.package)
            .filter(|package| !package.contains('/') && !package.starts_with('@')),
    }
}

fn names_of_the_saved(choices: &Choices) -> Vec<Arc<str>> {
    let Some(picks) = &choices.picks else {
        return Vec::new();
    };
    let names = choices.sections.iter().flat_map(|section| {
        let picked = picks
            .get(&section.key)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let is_picked = |choice: &&Choice| picked.contains(&choice.id);
        section
            .choices
            .iter()
            .filter(is_picked)
            .map(|choice| choice.label.clone())
    });
    names.collect()
}

/// How a text is compared in a search: without capitals and accents.
fn folded(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.nfd()
        .filter(|one| !is_combining_mark(*one))
        .flat_map(char::to_lowercase)
        .collect()
}
