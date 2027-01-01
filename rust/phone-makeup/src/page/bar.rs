//! What stands around the rows: the tabs, the line at the bottom, and what holds a save back.

use std::sync::Arc;

use super::*;
use crate::{
    draft::{Clash, Item},
    events::{Place, Tab},
    facts::RunningFlows,
    makeup::{LeavingPhase, Makeup},
    reading::{Trouble, What},
};

impl Makeup {
    /// `None` before the computer has said what the Fonso is made of.
    pub(super) fn summary(&self) -> Option<Summary> {
        let now = self.reading.configuration.as_ref()?;
        let skills = now.skills.as_ref();
        let whole = skills.filter(|skills| skills.silent.is_empty() && skills.unreadable == 0);
        Some(Summary {
            tools: now.tools.len(),
            flows: now.flows.iter().filter(|flow| !flow.is_extra).count(),
            skills: whole.map(|skills| skills.items.len()),
        })
    }

    pub(super) fn frame(&self) -> Frame {
        Frame {
            tabs: Tab::ALL
                .into_iter()
                .filter(|tab| self.has_tab(*tab))
                .collect(),
            place: self.place,
            silent: self.is_silent().then_some(Silent {
                said_at: self.reading.read_at,
            }),
            refused: match self.reading.trouble(&What::Configuration) {
                Some(Trouble::Refused { code, .. }) => Some(code.clone()),
                _ => None,
            },
            is_open: self.can_be_changed(),
        }
    }

    fn has_tab(&self, tab: Tab) -> bool {
        // Whoever has it in front isn't sent away.
        if tab == self.tab {
            return true;
        }
        let now = self.reading.configuration.as_ref();
        match tab {
            Tab::Tools | Tab::Workers | Tab::Plugins | Tab::Abilities => true,
            Tab::Flows => {
                let runs =
                    matches!(&self.running, RunningFlows::Read { flows, .. } if !flows.is_empty());
                runs || now.is_some_and(|now| !now.flows.is_empty() || now.unreadable_flows > 0)
            }
            // One that can't be read stands there and says so. Only a list that is surely empty has no tab.
            Tab::Skills => now.is_some_and(|now| {
                (now.skills.as_ref()).is_none_or(|skills| {
                    !skills.items.is_empty() || !skills.silent.is_empty() || skills.unreadable > 0
                })
            }),
            Tab::Memory => self.place != Place::Elsewhere,
        }
    }

    pub(crate) fn clash(&self) -> Option<Clash> {
        self.draft.clash(self.reading.configuration.as_ref()?)
    }

    /// How many rows differ from what the computer has. A plugin that is just being turned off has left the draft and still
    /// differs.
    fn changes(&self) -> usize {
        let out = self
            .leaving
            .values()
            .filter(|it| it.phase == LeavingPhase::Out);
        self.draft.count() + out.count()
    }

    /// Why the changes can't be saved now. The first reason counts, and the next one shows when it's gone.
    pub(crate) fn hold(&self) -> Option<Hold> {
        if self.is_silent() {
            return Some(Hold::Silent);
        }
        if self.place != Place::Here {
            return Some(Hold::Moved(self.place));
        }
        let draft = &self.draft;
        let Some(now) = &self.reading.configuration else {
            return Some(Hold::Compares);
        };
        let has_failed = |what: &What| self.reading.trouble(what).is_some();
        if !draft.plugins.is_empty() && has_failed(&What::Plugins) {
            return Some(Hold::NoPlugins);
        }
        if !draft.abilities.is_empty() && has_failed(&What::Abilities) {
            return Some(Hold::NoAbilities);
        }
        if !self.uncompared.is_empty() {
            return Some(Hold::Compares);
        }
        if let Some(name) = draft.waits_for_tools(now) {
            return Some(Hold::WaitsForTools { tool: name });
        }
        if let Some(clash) = self.clash() {
            return Some(Hold::Clash(clash));
        }
        if let Some(hold) = self.choices_hold() {
            return Some(hold);
        }
        let grants = draft
            .abilities
            .values()
            .filter(|wish| wish.grant.is_some())
            .count();
        let at_once = self
            .reading
            .abilities
            .as_ref()
            .and_then(|abilities| abilities.at_once);
        if let Some(most) = at_once.filter(|most| grants > *most) {
            // Two requests would ask the person twice, and one of them could be refused.
            return Some(Hold::TooManyAbilities(most));
        }
        (!self.cant_save().is_empty()).then_some(Hold::NotPossible)
    }

    /// The changes that the computer wouldn't take, by what it has said last.
    fn cant_save(&self) -> Vec<CantSave> {
        let (draft, Some(now)) = (&self.draft, &self.reading.configuration) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        let mut look = |tab, row, name: Arc<str>, problem: Option<WhyNotSaved>| {
            let why = match (now.revision, problem) {
                (None, _) => WhyNotSaved::NoRevision,
                (Some(_), Some(problem)) => problem,
                (Some(_), None) => return,
            };
            found.push(CantSave {
                tab,
                row,
                name,
                why,
            });
        };
        for (item, changed) in &draft.items {
            let (tab, row) = match item {
                Item::Tool(tag) => (Tab::Tools, Key::Tool(tag.clone())),
                Item::Flow(package) => (Tab::Flows, Key::Flow(package.clone())),
                Item::Skill(id) => (Tab::Skills, Key::Skill(id.clone())),
            };
            // What the computer is still setting up is asked again as it was.
            let is_known = (self.being_set_up.iter()).any(|asked| asked.items.contains_key(item));
            let is_offered = is_known || changed.is_offered(item, now);
            let problem = (!is_offered).then(|| {
                changed
                    .provider_down(item, now)
                    .map_or(WhyNotSaved::NotOffered, WhyNotSaved::ProviderDown)
            });
            look(tab, row, changed.name.clone(), problem);
        }
        for (package, wish) in &draft.plugins {
            // One can only be turned off through its permission.
            let is_offered = wish.on || wish.row.permission.is_some();
            let row = Key::Plugin(package.clone());
            look(
                Tab::Plugins,
                row,
                wish.row.name(),
                (!is_offered).then_some(WhyNotSaved::NotOffered),
            );
        }
        for (id, wish) in &draft.abilities {
            let row = Key::Ability(id.clone());
            look(Tab::Abilities, row, wish.name.clone(), None);
        }
        found
    }

    fn choices_hold(&self) -> Option<Hold> {
        let abilities = self.reading.abilities.as_ref()?;
        for row in &abilities.rows {
            let wish = self.draft.abilities.get(&row.id);
            let is_wanted = wish.is_some_and(|wish| wish.grant.is_some());
            if !is_wanted && !self.starting.contains(&row.id) {
                continue;
            }
            let what = What::Choices(row.id.clone());
            let choosing = self.choosing.get(&row.id).filter(|_| is_wanted);
            let must_wait = self.choose_anew.contains(&row.id);
            match choosing.filter(|_| !must_wait) {
                Some(choosing) => {
                    if let Some(missing) = choosing.missing() {
                        let ability = row.title.clone();
                        return Some(Hold::Choose { ability, missing });
                    }
                }
                None if self.reading.trouble(&what).is_some() && !self.reading.is_out(&what) => {
                    return Some(Hold::ChoicesNotRead {
                        ability: row.title.clone(),
                    });
                }
                None => {
                    return Some(Hold::ReadsChoices {
                        ability: row.title.clone(),
                    });
                }
            }
        }
        None
    }

    pub(crate) fn can_save(&self) -> bool {
        if !self.can_be_changed() || self.revision().is_none() {
            return false;
        }
        !self.being_set_up.is_empty() || (self.draft.count() > 0 && self.hold().is_none())
    }

    pub(super) fn bar(&self) -> Bar {
        let changes = self.changes();
        let has_any = changes > 0 || !self.starting.is_empty();
        let hold = self.hold().filter(|_| has_any && self.saving.is_none());
        let is_not_possible = hold == Some(Hold::NotPossible);
        let plugins = self.draft.plugins.values();
        Bar {
            changes,
            cant_save: match is_not_possible {
                true => self.cant_save(),
                false => Vec::new(),
            },
            ends_elsewhere: plugins
                .filter(|wish| !wish.on && wish.row.is_shared)
                .count(),
            hold,
            said: self.said.clone(),
            can_save: self.can_save(),
            is_saving: self.saving.is_some(),
            needs_check: self
                .draft
                .needs_check(self.reading.abilities.as_ref(), &self.reading.choices),
            can_leave: !self.has_sent_a_step(),
        }
    }
}
