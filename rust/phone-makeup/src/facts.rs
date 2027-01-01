//! What a computer says about a Fonso, and what may be changed of it. The three parts of the crate have only these types in
//! common.
//!
//! The rules about a single row stand here, because the page needs them to draw it, and the draft to take a tap.

use std::{collections::BTreeMap, sync::Arc};

/// A pending persona change that has a name for the persona in effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PersonaChange {
    /// A different persona with a title.
    Named {
        /// The title of the persona in effect.
        current: Arc<str>,
        /// The title of the chosen persona.
        next: Arc<str>,
    },
    /// A different persona whose title is not known.
    Unnamed {
        /// The title of the persona in effect.
        current: Arc<str>,
    },
    /// A different version of the same persona.
    Version {
        /// The title of the persona in effect.
        current: Arc<str>,
    },
}

/// How important a persona finds something.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Need {
    /// It can't be without it.
    Mandatory,
    /// It works better with it.
    Recommended,
    /// It can use it.
    Optional,
    /// A word that this app doesn't know. Nothing can be changed then, because the word may forbid it.
    Other(Arc<str>),
}

impl Need {
    pub(crate) fn of(word: Arc<str>) -> Self {
        match &*word {
            "mandatory" => Self::Mandatory,
            "recommended" => Self::Recommended,
            "optional" => Self::Optional,
            _ => Self::Other(word),
        }
    }

    /// Something without a need isn't in the persona, and that forbids nothing.
    fn allows_changes(need: Option<&Self>) -> bool {
        matches!(need, None | Some(Self::Recommended | Self::Optional))
    }
}

/// How a tool or a flow stands on the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It's there: on, off, served or started.
    Fine,
    /// Nothing on the computer has it.
    ProviderMissing,
    /// What has it isn't running.
    ProviderDown,
    /// The computer has refused it.
    Refused,
    /// The tools of a group couldn't be listed just now.
    CatalogUnavailable,
    /// A flow that isn't set up yet.
    NeedsSetup,
    /// A word that this app doesn't know.
    Other(Arc<str>),
}

impl State {
    pub(crate) fn of(word: Arc<str>) -> Self {
        match &*word {
            "on" | "off" | "served" | "started" => Self::Fine,
            "provider_missing" => Self::ProviderMissing,
            "provider_down" => Self::ProviderDown,
            "refused" => Self::Refused,
            "catalog_unavailable" => Self::CatalogUnavailable,
            "needs_setup" => Self::NeedsSetup,
            _ => Self::Other(word),
        }
    }
}

/// How a Fonso gets a tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Way {
    /// It stands in the list of its tools.
    Direct,
    /// A short note in the prompt says how it's called from code.
    Pinned,
    /// The Fonso finds it when it looks for it.
    Search,
}

impl Way {
    /// All of them, in the order of the buttons.
    pub const ALL: [Self; 3] = [Self::Direct, Self::Pinned, Self::Search];

    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Pinned => "pinned",
            Self::Search => "search",
        }
    }

    pub(crate) fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|way| way.word() == word)
    }
}

/// One single tool of a group, for example `grep` of the group that searches code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Single {
    /// Its name.
    pub name: Arc<str>,
    /// The person has unchecked it.
    pub unticked: bool,
}

/// A group of tools, which the computer calls a capability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    /// What it's known by.
    pub tag: Arc<str>,
    /// Its name. Empty if it has none.
    pub title: Arc<str>,
    /// What it does.
    pub summary: Option<Arc<str>>,
    /// The Fonso has it.
    pub checked: bool,
    /// The computer lets nobody change it.
    pub locked: bool,
    /// How important it is to the persona.
    pub need: Option<Need>,
    /// How it stands.
    pub state: State,
    /// How the Fonso gets it, as the computer's word, which this app may not know.
    pub delivery: Arc<str>,
    /// The words that can be chosen.
    pub deliveries: Vec<Arc<str>>,
    /// The service that has it.
    pub served_by: Option<Arc<str>>,
    /// The services that could have it.
    pub candidates: Vec<Arc<str>>,
    /// The single tools of the service that has it.
    pub tools: Vec<Single>,
    /// The single tools of each candidate. One whose tools the computer can't read isn't in it.
    pub candidate_tools: BTreeMap<Arc<str>, Vec<Single>>,
}

impl Tool {
    /// Its name, or its tag if it has none.
    pub fn name(&self) -> &Arc<str> {
        match self.title.is_empty() {
            true => &self.tag,
            false => &self.title,
        }
    }

    /// The single tools with this service. `None` if the computer doesn't list them, and then none can be unchecked.
    pub(crate) fn tools_of(&self, service: Option<&Arc<str>>) -> Option<&[Single]> {
        match service {
            Some(service) if Some(service) != self.served_by.as_ref() => {
                self.candidate_tools.get(service).map(Vec::as_slice)
            }
            _ => Some(&self.tools),
        }
    }

    /// Whether its check box may be changed.
    pub(crate) fn can_be_switched(&self) -> bool {
        !self.locked
            && Need::allows_changes(self.need.as_ref())
            && Way::of(&self.delivery).is_some()
            && matches!(self.state, State::Fine | State::CatalogUnavailable)
    }

    /// Whether the rest may be changed, too: how the Fonso gets it, which service has it, and the single tools.
    pub(crate) fn can_be_changed(&self) -> bool {
        self.can_be_switched() && self.state != State::CatalogUnavailable
    }

    /// It has a lock in the place of a check box.
    pub(crate) fn has_a_lock(&self) -> bool {
        self.locked || self.need == Some(Need::Mandatory)
    }
}

/// How a flow starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Starts {
    /// By itself, for example at a time.
    Automatic,
    /// When the Fonso starts it.
    OnDemand,
    /// In a way that this app doesn't know.
    Other,
}

/// One flow in the settings of a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    /// What it's known by.
    pub package: Arc<str>,
    /// Its name. Empty if it has none.
    pub title: Arc<str>,
    /// What it's for.
    pub purpose: Option<Arc<str>>,
    /// It's on for the Fonso.
    pub checked: bool,
    /// The computer lets nobody change it.
    pub locked: bool,
    /// How important it is to the persona.
    pub need: Option<Need>,
    /// How it stands.
    pub state: State,
    /// How it starts.
    pub starts: Starts,
    /// The services that it needs.
    pub modules: Vec<Arc<str>>,
    /// The template of its copies.
    pub template: Option<Arc<str>>,
    /// The copies that the computer has made for the Fonso from this setting.
    pub copies: Vec<Arc<str>>,
    /// `None` on older computers.
    pub can_turn_on: Option<bool>,
    /// `None` on older computers.
    pub can_turn_off: Option<bool>,
    /// The ability that it comes with. It runs while that one is on.
    pub from_ability: Option<Arc<str>>,
    /// The persona doesn't list it. Turning such a flow on is a request of its own.
    pub is_extra: bool,
}

impl Flow {
    /// Its name, or its package if it has none.
    pub fn name(&self) -> &Arc<str> {
        match self.title.is_empty() {
            true => &self.package,
            false => &self.title,
        }
    }

    /// It has a lock in the place of a check box. A mandatory one that was off before it became mandatory can be turned on.
    pub(crate) fn has_a_lock(&self) -> bool {
        let is_mandatory = self.need == Some(Need::Mandatory);
        self.locked || self.from_ability.is_some() || (is_mandatory && self.checked)
    }

    pub(crate) fn can_be_switched(&self) -> bool {
        let need = self.need.as_ref();
        if self.has_a_lock() || !(need == Some(&Need::Mandatory) || Need::allows_changes(need)) {
            return false;
        }
        match (self.can_turn_on, self.can_turn_off) {
            // Only older computers leave out both. With the two, a flow whose module is off can still be switched.
            (None, None) => self.state == State::Fine,
            (on, off) => (if self.checked { off } else { on }) == Some(true),
        }
    }
}

/// What a Fonso does with a skill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Use {
    /// It doesn't see it.
    Off,
    /// It finds it when it looks for it.
    Search,
    /// Its prompt has a shortcut to it, too.
    Pinned,
}

impl Use {
    /// All of them, in the order of the buttons.
    pub const ALL: [Self; 3] = [Self::Off, Self::Search, Self::Pinned];

    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Search => "search",
            Self::Pinned => "pinned",
        }
    }

    pub(crate) fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.word() == word)
    }
}

/// What the person wants for a skill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SkillWish {
    /// What the skill has without a choice.
    Default,
    /// This.
    To(Use),
}

/// Whether the shortcut of a skill stands in the prompt that the Fonso runs with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    /// It's as it should be.
    Settled,
    /// It will be added.
    WillBeAdded,
    /// It will be removed.
    WillBeRemoved,
    /// The computer can't say it.
    Unknown,
}

/// Where a skill is from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The computer's word for the kind.
    pub kind: Arc<str>,
    /// The words for the person.
    pub label: Arc<str>,
    /// The exact place, if it has one.
    pub reference: Option<Arc<str>>,
}

/// One skill.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skill {
    /// What it's known by.
    pub id: Arc<str>,
    /// Its name.
    pub title: Arc<str>,
    /// Where it's from.
    pub source: Source,
    /// How important it is to the persona.
    pub need: Option<Need>,
    /// What counts now. `None` if the Fonso can't use it.
    pub effective: Option<Use>,
    /// What counts without a choice. `None` if the computer doesn't say it, and then there's no way back to it.
    pub default: Option<Use>,
    /// What may be chosen.
    pub allowed: Vec<Use>,
    /// What was chosen.
    pub chosen: Option<Use>,
    /// Why it can't be changed, or what has to be settled.
    pub reason_code: Option<Arc<str>>,
    /// The computer's sentence about it.
    pub reason: Option<Arc<str>>,
    /// How far its shortcut is.
    pub shortcut: Shortcut,
}

impl Skill {
    fn has_reason(&self, code: &str) -> bool {
        self.reason_code.as_deref() == Some(code)
    }

    /// The person can't change it at all. Older choices that disagree and a pin over the limit are theirs to settle. Every
    /// other reason holds the skill, one that this app doesn't know included.
    pub(crate) fn is_locked(&self) -> bool {
        match self.reason_code.as_deref() {
            None | Some("conflicting_choices" | "pin_limit") => {
                self.effective.is_none()
                    || self.need == Some(Need::Mandatory)
                    || self.choices().is_empty()
            }
            Some(_) => true,
        }
    }

    /// One that is over the limit never takes `Pinned`, even if the row lists it.
    fn choices(&self) -> Vec<Use> {
        let mut choices = self.allowed.clone();
        if self.has_reason("pin_limit") {
            choices.retain(|one| *one != Use::Pinned);
        }
        choices
    }

    /// What the person may choose now.
    pub(crate) fn offered(&self) -> Vec<Use> {
        match self.is_locked() {
            true => Vec::new(),
            false => self.choices(),
        }
    }

    pub(crate) fn can_be_reset(&self) -> bool {
        !self.is_locked() && self.chosen.is_some() && self.default.is_some()
    }

    /// The saved pin is over the limit, so `Search` counts without being what the person has saved.
    pub(crate) fn is_over_the_limit(&self) -> bool {
        self.has_reason("pin_limit")
            && self.chosen == Some(Use::Pinned)
            && self.effective == Some(Use::Search)
    }

    fn choices_disagree(&self) -> bool {
        self.has_reason("conflicting_choices")
    }

    /// What counts now, where the person never settled on it. It's shown as chosen already, and a tap on a chosen button does
    /// nothing. So it needs a button of its own.
    pub(crate) fn to_confirm(&self) -> Option<Use> {
        let effective = self.effective?;
        let is_open = self.is_over_the_limit() || self.choices_disagree();
        (is_open && self.offered().contains(&effective)).then_some(effective)
    }

    pub(crate) fn permits(&self, wish: SkillWish) -> bool {
        match wish {
            SkillWish::Default => self.can_be_reset(),
            SkillWish::To(one) => self.offered().contains(&one),
        }
    }

    /// While older choices disagree, none of them counts as saved: any choice settles it.
    pub(crate) fn has_saved(&self, wish: SkillWish) -> bool {
        match wish {
            SkillWish::Default => self.chosen.is_none(),
            SkillWish::To(one) => self.chosen == Some(one) && !self.choices_disagree(),
        }
    }

    /// Whether choosing this would save something, while `waits` is in the draft.
    pub(crate) fn changes_with(&self, wish: SkillWish, waits: Option<SkillWish>) -> bool {
        let SkillWish::To(one) = wish else {
            return true;
        };
        if self.choices_disagree() {
            return true;
        }
        if self.has_saved(wish) {
            return false;
        }
        if self.effective != Some(one) {
            return true;
        }
        // It follows its default to this already, or it's the chosen button with nothing in the draft.
        self.chosen.is_some() && (waits.is_some() || self.is_over_the_limit())
    }
}

/// A place from which skills couldn't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SilentSource {
    /// The computer's word for its kind.
    pub kind: Arc<str>,
    /// The code of the reason.
    pub reason_code: Option<Arc<str>>,
    /// The computer's sentence about it.
    pub reason: Option<Arc<str>>,
}

/// All skills of a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skills {
    /// The version of the list. A choice counts only for the list that it was made from.
    pub revision: Arc<str>,
    /// The skills, each once.
    pub items: Vec<Arc<Skill>>,
    /// Places that couldn't be read, so that skills may be missing.
    pub silent: Vec<SilentSource>,
    /// Rows that can't be read.
    pub unreadable: usize,
}

/// The tools, flows and skills of a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    /// How often it was changed. A change names it. `None` if the computer doesn't say it, and then nothing can be saved.
    pub revision: Option<i64>,
    /// The persona's id.
    pub persona: Arc<str>,
    /// The persona title and origin, if reported by the computer.
    pub persona_info: Option<phone_wire::PersonaInfo>,
    /// The chosen persona and the one still applied, when the computer names both.
    pub(crate) persona_pair: Option<(phone_wire::PersonaIdentity, phone_wire::PersonaIdentity)>,
    /// The tools of the persona.
    pub tools: Vec<Arc<Tool>>,
    /// Tools of the computer that the persona doesn't list.
    pub other_tools: Vec<Arc<Tool>>,
    /// The flows of the persona, and then those that it doesn't list.
    pub flows: Vec<Arc<Flow>>,
    /// `None` if the computer doesn't say it in a way that can be read. The older lists of skills never take its place.
    pub skills: Option<Skills>,
    /// Tools that can't be read, or that stand there twice.
    pub unreadable_tools: usize,
    /// The same for flows.
    pub unreadable_flows: usize,
}

impl Configuration {
    pub(crate) fn tool(&self, tag: &str) -> Option<&Arc<Tool>> {
        self.all_tools().find(|tool| *tool.tag == *tag)
    }

    pub(crate) fn all_tools(&self) -> impl Iterator<Item = &Arc<Tool>> {
        self.tools.iter().chain(&self.other_tools)
    }

    pub(crate) fn flow(&self, package: &str) -> Option<&Arc<Flow>> {
        self.flows.iter().find(|flow| *flow.package == *package)
    }

    pub(crate) fn skill(&self, id: &str) -> Option<&Arc<Skill>> {
        let mut items = self.skills.iter().flat_map(|skills| &skills.items);
        items.find(|skill| *skill.id == *id)
    }
}

/// Whether a Fonso may use something, as the services say it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Access {
    /// It may.
    On,
    /// It may not.
    Off,
    /// A word that this app doesn't know.
    Other(Arc<str>),
}

impl Access {
    pub(crate) fn of(word: Arc<str>) -> Self {
        match &*word {
            "granted" => Self::On,
            "none" => Self::Off,
            _ => Self::Other(word),
        }
    }
}

/// Why a plugin can't be switched, whatever it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginProblem {
    /// Its row can't be read as a whole.
    Unreadable,
    /// The list has it twice.
    Twice,
    /// Another plugin has the same permission, so the permission names neither alone.
    SharedPermission,
}

/// One plugin on the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plugin {
    /// What it's known by.
    pub package: Arc<str>,
    /// Its name, if the computer has one.
    pub title: Option<Arc<str>>,
    /// Whether the Fonso may use it.
    pub access: Access,
    /// The permission that turning it off ends, exactly as it came.
    pub permission: Option<Arc<str>>,
    /// The permission counts on all computers that it names, and turning it off ends it on all of them. Otherwise it's for this one.
    pub is_shared: bool,
    /// The fleet row that was shown, if the access list already identifies it.
    pub(crate) fleet: Option<PluginFleet>,
    /// Why it can't be switched.
    pub problem: Option<PluginProblem>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct PluginFleet {
    pub grant_id: Arc<str>,
    pub row_key: Arc<str>,
}

impl Plugin {
    /// Its name, or the last part of its package if it has none.
    pub fn name(&self) -> Arc<str> {
        let last = || self.package.rsplit('/').find(|part| !part.is_empty());
        match &self.title {
            Some(title) => title.clone(),
            None => last().unwrap_or(&self.package).into(),
        }
    }

    /// One that is on can only be turned off through its permission. One that is off can be turned on, also if an old permission
    /// is still in the list.
    pub(crate) fn can_be_switched(&self) -> bool {
        let is_known = match self.access {
            Access::On => self.permission.is_some(),
            Access::Off => true,
            Access::Other(_) => false,
        };
        is_known && self.problem.is_none()
    }
}

/// The plugins of a computer, with what one Fonso may use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plugins {
    /// The rows in the order of the answer.
    pub rows: Vec<Plugin>,
    /// Rows without a readable package. Each could be another copy of any plugin, so with one of them the list can't show that
    /// a plugin is off for good.
    pub unreadable: usize,
}

impl Plugins {
    /// The row of this plugin, if it's there exactly once.
    pub(crate) fn sole(&self, package: &str) -> Option<&Plugin> {
        let mut rows = self.rows.iter().filter(|row| *row.package == *package);
        let row = rows.next()?;
        rows.next().is_none().then_some(row)
    }
}

/// Something that a Fonso may read or do on the computer itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ability {
    /// What it's known by.
    pub id: Arc<str>,
    /// Its name.
    pub title: Arc<str>,
    /// Its version.
    pub version: Arc<str>,
    /// It can also change something.
    pub acts: bool,
    /// Whether it's on for the Fonso.
    pub access: Access,
    /// What is saved for making changes. No member means the computer cannot offer it.
    pub changes: Option<bool>,
    /// The code why it can't be used.
    pub unavailable: Option<Arc<str>>,
    /// It's off, and what was begun before may still end.
    pub may_still_finish: bool,
    /// The computer's sentence about that.
    pub message: Option<Arc<str>>,
}

/// The abilities of a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Abilities {
    /// The rows in the order of the answer, each once.
    pub rows: Vec<Arc<Ability>>,
    /// How many one request may turn on. `None` if the computer takes only one in each.
    pub at_once: Option<usize>,
    /// Rows that can't be read, or that stand there twice.
    pub unreadable: usize,
}

impl Abilities {
    pub(crate) fn find(&self, id: &str) -> Option<&Arc<Ability>> {
        self.rows.iter().find(|row| *row.id == *id)
    }
}

/// One thing that can be chosen for an ability, for example a calendar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// What it's known by. It goes back exactly as it came.
    pub id: Arc<str>,
    /// Its name.
    pub label: Arc<str>,
    /// A second line.
    pub detail: Option<Arc<str>>,
}

/// One list to choose from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// What it's known by.
    pub key: Arc<str>,
    /// Its title.
    pub label: Arc<str>,
    /// What a single thing in it is called, for example "calendar".
    pub noun: Arc<str>,
    /// At least so many have to be chosen.
    pub min: usize,
    /// At most so many can be chosen.
    pub max: usize,
    /// What can be chosen, in the order of the screen.
    pub choices: Vec<Choice>,
    /// What is chosen at first, for an ability that was never on.
    pub default: Vec<Arc<str>>,
    /// What can only be chosen alone.
    pub exclusive: Vec<Arc<str>>,
    /// It can be long, so there's a search.
    pub searchable: bool,
    /// The computer's words for a list without anything of its own.
    pub empty: Option<Arc<str>>,
}

impl Section {
    /// The computer's words for it when it only offers what covers everything, such as "All chats".
    pub(crate) fn empty_words(&self) -> Option<&Arc<str>> {
        let covers = |choice: &Choice| self.exclusive.contains(&choice.id);
        self.empty
            .as_ref()
            .filter(|_| self.choices.iter().all(covers))
    }
}

/// What is chosen, by section.
pub type Picks = BTreeMap<Arc<str>, Vec<Arc<str>>>;

/// What an ability may reach, and what of it is chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choices {
    /// It names what the ability may reach at all. A choice counts only together with it.
    pub reach_digest: Arc<str>,
    /// The lists.
    pub sections: Vec<Section>,
    /// What is saved. `None` if nothing ever was.
    pub picks: Option<Picks>,
}

/// Whose job a worker does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Job {
    /// They change files, in copies of their own.
    Masons,
    /// They look things up.
    Sidekicks,
    /// Several models that judge by themselves.
    Panel,
}

/// Where the role of a worker comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoleFrom {
    /// It's built in.
    BuiltIn,
    /// Somebody has chosen it for the whole computer.
    Computer,
    /// The Fonso's persona brings it.
    Persona,
    /// The computer doesn't say it, or in a word that this app doesn't know.
    Unknown,
}

/// The role of one kind of worker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Role {
    /// The job.
    pub job: Job,
    /// Where the role comes from.
    pub from: RoleFrom,
    /// The package and the version, if it's one of the catalog.
    pub package: Option<(Arc<str>, Arc<str>)>,
    /// The role has failed its check, so no such worker starts.
    pub is_invalid: bool,
}

/// The memory pack of the Fonso's project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Memory {
    /// The Fonso has no project.
    NoProject,
    /// This pack.
    Pack {
        /// Its package.
        name: Arc<str>,
        /// Its version.
        version: Option<Arc<str>>,
    },
    /// The built-in one for software projects.
    BuiltIn,
    /// None for this kind of project is installed.
    Unresolved,
    /// None is used.
    NotInUse,
    /// The project has none of its own, and the chat doesn't say yet which one it uses.
    NotSaid,
}

/// Something about the flows that run for this Fonso, from the list of the automations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum RunningFlows {
    /// Nobody has asked yet.
    #[default]
    NotRead,
    /// It couldn't be read.
    Failed,
    /// The computer doesn't tell this phone.
    NotShared,
    /// This is what runs.
    Read {
        /// The flows that reach the Fonso, those that rest included.
        flows: Vec<RunningFlow>,
        /// The newest reading has failed, and this is the one before it.
        is_old: bool,
        /// The computer couldn't say which flows reach the Fonso through its workspace.
        is_incomplete: bool,
    },
}

/// One flow that reaches the Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunningFlow {
    /// Its id, with which its own page is opened.
    pub id: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
    /// It's on, and nothing holds it.
    pub is_active: bool,
    /// The Fonso that owns it.
    pub owner: Option<Arc<str>>,
    /// The template that it was made from.
    pub template: Option<Arc<str>>,
}
