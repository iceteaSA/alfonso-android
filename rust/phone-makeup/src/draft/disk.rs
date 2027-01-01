//! The draft as bytes for Android's saved state. The app can be ended while the person looks something up in another one.
//!
//! What can't be read as a whole is no draft: half of one would look like a decision that nobody has made.

use std::{collections::BTreeMap, sync::Arc};

use serde::{Deserialize, Serialize};

use super::{AbilityWish, Change, Changed, Draft, Grant, Item, PluginWish, ToolChange};
use crate::facts::{Access, Picks, Plugin, PluginFleet, SkillWish, Use, Way};

/// It's raised whenever the bytes mean something else.
const VERSION: u32 = 1;

/// Android gives the saved states of all pages together one megabyte. A draft is a few hundred bytes, and a long choice of an
/// ability two thousand.
pub(crate) const MOST: usize = 64 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kept {
    version: u32,
    fonso: Arc<str>,
    computer: Arc<str>,
    skills_from: Option<Arc<str>>,
    tools: Vec<KeptTool>,
    flows: Vec<(Arc<str>, Arc<str>, bool)>,
    /// The id, the name, and the choice. `None` goes back to the default.
    skills: Vec<(Arc<str>, Arc<str>, Option<String>)>,
    plugins: Vec<KeptPlugin>,
    abilities: Vec<KeptAbility>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct KeptTool {
    tag: Arc<str>,
    name: Arc<str>,
    checked: Option<bool>,
    way: Option<String>,
    served_by: Option<Arc<str>>,
    unticked: Option<Vec<Arc<str>>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct KeptPlugin {
    package: Arc<str>,
    title: Option<Arc<str>>,
    permission: Option<Arc<str>>,
    #[serde(default, skip_serializing_if = "is_false")]
    is_shared: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fleet: Option<PluginFleet>,
    /// What the person wants. The row said the opposite.
    on: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct KeptAbility {
    id: Arc<str>,
    name: Arc<str>,
    grant: Option<(Arc<str>, Picks)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    changes: Option<bool>,
}

fn is_false(it: &bool) -> bool {
    !it
}

impl Draft {
    /// `None` if there's nothing to keep, or more than fits.
    pub fn write(&self, fonso: &Arc<str>, computer: &Arc<str>) -> Option<Vec<u8>> {
        if self.count() == 0 {
            return None;
        }
        let mut kept = Kept {
            version: VERSION,
            fonso: fonso.clone(),
            computer: computer.clone(),
            skills_from: self.skills_from.clone(),
            tools: Vec::new(),
            flows: Vec::new(),
            skills: Vec::new(),
            plugins: Vec::new(),
            abilities: Vec::new(),
        };
        for (item, Changed { name, change }) in &self.items {
            let name = name.clone();
            match (item, change) {
                (Item::Tool(tag), Change::Tool(change)) => kept.tools.push(KeptTool {
                    tag: tag.clone(),
                    name,
                    checked: change.checked,
                    way: change.way.map(|way| way.word().into()),
                    served_by: change.served_by.clone(),
                    unticked: (change.unticked.as_ref()).map(|it| it.iter().cloned().collect()),
                }),
                (Item::Flow(package), Change::Flow(on)) => {
                    kept.flows.push((package.clone(), name, *on));
                }
                (Item::Skill(id), Change::Skill(wish)) => {
                    let word = match wish {
                        SkillWish::Default => None,
                        SkillWish::To(one) => Some(one.word().into()),
                    };
                    kept.skills.push((id.clone(), name, word));
                }
                _ => return None,
            }
        }
        for (package, wish) in &self.plugins {
            kept.plugins.push(KeptPlugin {
                package: package.clone(),
                title: wish.row.title.clone(),
                permission: wish.row.permission.clone(),
                is_shared: wish.row.is_shared,
                fleet: wish.row.fleet.clone(),
                on: wish.on,
            });
        }
        for (id, wish) in &self.abilities {
            let grant = wish.grant.as_ref();
            kept.abilities.push(KeptAbility {
                id: id.clone(),
                name: wish.name.clone(),
                grant: grant.map(|it| (it.reach_digest.clone(), it.picks.clone())),
                changes: grant.and_then(|it| it.changes),
            });
        }
        let bytes = serde_json::to_vec(&kept).ok()?;
        (bytes.len() <= MOST).then_some(bytes)
    }

    /// `None` if this version can't read all of it, or if it's about another Fonso or another computer.
    pub fn read(bytes: &[u8], fonso: &Arc<str>, computer: &Arc<str>) -> Option<Self> {
        if bytes.len() > MOST {
            return None;
        }
        let kept: Kept = serde_json::from_slice(bytes).ok()?;
        let is_ours = kept.version == VERSION && kept.fonso == *fonso && kept.computer == *computer;
        if !is_ours || kept.skills.is_empty() != kept.skills_from.is_none() {
            return None;
        }
        let mut items = BTreeMap::new();
        // The same thing twice says two different things.
        let mut put = |item, name, change| {
            let changed = Changed { name, change };
            items.insert(item, changed).is_none().then_some(())
        };
        for tool in kept.tools {
            let way = match tool.way {
                Some(word) => Some(Way::of(&word)?),
                None => None,
            };
            let change = ToolChange {
                checked: tool.checked,
                way,
                served_by: tool.served_by,
                unticked: tool.unticked.map(|names| names.into_iter().collect()),
            };
            if change.is_empty() {
                return None;
            }
            put(Item::Tool(tool.tag), tool.name, Change::Tool(change))?;
        }
        for (package, name, on) in kept.flows {
            put(Item::Flow(package), name, Change::Flow(on))?;
        }
        for (id, name, word) in kept.skills {
            let wish = match word {
                Some(word) => SkillWish::To(Use::of(&word)?),
                None => SkillWish::Default,
            };
            put(Item::Skill(id), name, Change::Skill(wish))?;
        }
        let mut draft = Self {
            items,
            skills_from: kept.skills_from,
            ..Self::default()
        };
        for KeptPlugin {
            package,
            title,
            permission,
            is_shared,
            fleet,
            on,
        } in kept.plugins
        {
            let row = Plugin {
                package: package.clone(),
                title,
                access: if on { Access::Off } else { Access::On },
                permission,
                is_shared,
                fleet,
                problem: None,
            };
            let is_first = draft
                .plugins
                .insert(package, PluginWish { on, row })
                .is_none();
            is_first.then_some(())?;
        }
        for KeptAbility {
            id,
            name,
            grant,
            changes,
        } in kept.abilities
        {
            if grant.is_none() && changes.is_some() {
                return None;
            }
            let grant = grant.map(|(reach_digest, picks)| Grant {
                reach_digest,
                picks,
                changes,
            });
            let wish = AbilityWish { name, grant };
            draft.abilities.insert(id, wish).is_none().then_some(())?;
        }
        (draft.count() > 0).then_some(draft)
    }
}
