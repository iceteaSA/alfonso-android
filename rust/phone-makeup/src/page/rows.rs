//! What the screen shows. There are only codes, numbers and names here, and the words of the computers. The screens have the
//! sentences.

use std::sync::Arc;

use phone_causes::Reasons;

use crate::{
    draft::{Clash, Missing},
    events::{Millis, Place, Tab},
    facts::*,
    reading::Trouble,
    sharing::SignSheet,
};

/// The row of Setup that leads to the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    /// The tools of the persona.
    pub tools: usize,
    /// The flows of the persona.
    pub flows: usize,
    /// The skills. `None` if they can't be read, or not all of them.
    pub skills: Option<usize>,
}

/// What stands around the rows, whichever tab is in front.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The tabs that this Fonso has.
    pub tabs: Vec<Tab>,
    /// Where the Fonso is. If not here, nothing can be changed.
    pub place: Place,
    /// The computer doesn't answer.
    pub silent: Option<Silent>,
    /// The computer has refused to say what the Fonso is made of.
    pub refused: Option<Arc<str>>,
    /// Whether a tap changes anything at the moment. Which rows can be changed at all stands at each row.
    pub is_open: bool,
}

/// A computer that doesn't answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Silent {
    /// When it has said what stands on the page. `None` if there's nothing yet.
    pub said_at: Option<Millis>,
}

/// One tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Which one.
    pub tab: Tab,
    /// Its rows from top to bottom.
    pub lines: Vec<Line>,
}

/// One row of a tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What it's known by in its tab.
    pub key: Key,
    /// What stands on it.
    pub row: Row,
}

/// What a row is known by in its tab.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {
    /// A heading.
    Group(Group),
    /// A remark.
    Remark(u8),
    /// A place without skills, by its number.
    Source(usize),
    /// A tool, by its tag.
    Tool(Arc<str>),
    /// A flow that runs, by its id.
    Running(Arc<str>),
    /// A flow of the settings, by its package.
    Flow(Arc<str>),
    /// A skill, by its id.
    Skill(Arc<str>),
    /// A job of the workers.
    Role(Job),
    /// A plugin, by its package.
    Plugin(Arc<str>),
    /// Another row of a plugin that stands in the list more than once.
    PluginAgain(Arc<str>, usize),
    /// An ability, by its id.
    Ability(Arc<str>),
    /// A list of an ability.
    Section(Arc<str>, Arc<str>),
    /// Something in a list of an ability.
    Choice(Arc<str>, Arc<str>, Arc<str>),
    /// The memory pack.
    Memory,
}

/// A heading.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// Tools with this need.
    Tools(Need),
    /// All other tools.
    OtherTools,
    /// Flows that run.
    Active,
    /// Flows that reach the Fonso and don't run.
    NotActive,
    /// Flows that could be added.
    ReadyToAdd,
    /// The other flows of the settings, by how they start.
    Available(Starts),
    /// The skills.
    Skills,
    /// The workers.
    Workers,
    /// The plugins.
    Plugins,
    /// The abilities.
    Abilities,
    /// The memory pack.
    Memory,
}

/// What stands on a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// A heading with its numbers.
    Group {
        /// How many rows belong to it. `None` if that isn't known for sure.
        count: Option<usize>,
        /// How many of them are on, with what is changed and not saved.
        on: Option<usize>,
    },
    /// Something about the tab as a whole.
    Remark(Remark),
    /// A place from which skills couldn't be read.
    Source(SilentSource),
    /// A tool.
    Tool(ToolRow),
    /// A flow that reaches the Fonso.
    Running(RunningFlow),
    /// A flow of the settings.
    Flow(FlowRow),
    /// A skill.
    Skill(SkillRow),
    /// Whose role a kind of worker has.
    Role(Role),
    /// A plugin.
    Plugin(PluginRow),
    /// An ability.
    Ability(AbilityRow),
    /// A list of an ability.
    Section(SectionRow),
    /// Something in such a list.
    Choice(ChoiceRow),
    /// The memory pack.
    Memory(Memory),
}

/// Something about a tab as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Remark {
    /// It's being read for the first time.
    Reading,
    /// It couldn't be read. Rows that stand there are the last ones that are known.
    NotRead(Trouble),
    /// There's nothing.
    Nothing,
    /// So many rows can't be shown, because this app can't read them.
    Unreadable(usize),
    /// The skills can't be read at all.
    NoSkillsNow,
    /// The computer doesn't tell this phone which flows run.
    FlowsNotShared,
    /// The newest reading of the flows that run has failed.
    FlowsAreOld,
    /// Some flows of the Fonso's workspace may be missing.
    FlowsIncomplete,
}

/// A tool in its list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolRow {
    /// Its name.
    pub name: Arc<str>,
    /// What it does.
    pub summary: Option<Arc<str>>,
    /// Its check box, with what is changed and not saved. `None` if this app doesn't understand how it stands.
    pub checked: Option<bool>,
    /// There's a lock in the place of the check box.
    pub is_locked: bool,
    /// The check box can be changed.
    pub can_change: bool,
    /// Something about it is changed and not saved.
    pub is_changed: bool,
    /// How the Fonso gets it, if it has it and this app knows the word.
    pub way: Option<Way>,
    /// The computer's word for that, if this app doesn't know it.
    pub other_way: Option<Arc<str>>,
    /// How it stands.
    pub state: State,
    /// The service that has it, or that it would need.
    pub service: Option<Arc<str>>,
}

/// The page of a single tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolPage {
    /// Its tag.
    pub tag: Arc<str>,
    /// What its row says.
    pub row: ToolRow,
    /// What can be chosen for [`ToolRow::way`]. Empty if nothing can.
    pub ways: Vec<Way>,
    /// The way that is chosen, also for a tool that isn't checked.
    pub way: Option<Way>,
    /// The services that could have it, if there are several, and which one is chosen.
    pub services: Vec<(Arc<str>, bool)>,
    /// The single tools with their check boxes. Empty if the computer doesn't list those of the chosen service.
    pub tools: Vec<(Arc<str>, bool)>,
    /// Whether everything below the check box can be changed.
    pub can_change: bool,
    /// Two tools have the same name, and this is one of them.
    pub clash: Option<Clash>,
}

/// A flow of the settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowRow {
    /// Its name.
    pub name: Arc<str>,
    /// Its package, if the name says something else.
    pub package: Option<Arc<str>>,
    /// What it's for.
    pub purpose: Option<Arc<str>>,
    /// Its check box, with what is changed and not saved.
    pub checked: bool,
    /// There's a lock in the place of the check box.
    pub is_locked: bool,
    /// The check box can be changed.
    pub can_change: bool,
    /// It's changed and not saved.
    pub is_changed: bool,
    /// The need, if the row has to say it: one that this app doesn't know, or a mandatory one that is off.
    pub need: Option<Need>,
    /// The persona doesn't say how important it is, because the flow isn't in it.
    pub is_outside: bool,
    /// How it stands.
    pub state: State,
    /// The service that it needs.
    pub module: Option<Arc<str>>,
    /// The ability that it comes with: its name, or its id if the abilities aren't read.
    pub comes_with: Option<Arc<str>>,
    /// How many copies of it run for the Fonso, if any.
    pub active: Option<usize>,
    /// The computer has saved it and is still setting it up. "Save" asks how far that is.
    pub is_being_set_up: bool,
    /// Why it wasn't saved.
    pub not_saved: Option<NotSaved>,
}

/// A skill.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillRow {
    /// Its name.
    pub title: Arc<str>,
    /// Where it's from.
    pub source: Source,
    /// The button that is chosen, with what is changed and not saved. `None` if none is.
    pub chosen: Option<Use>,
    /// The buttons that can be tapped.
    pub offered: Vec<Use>,
    /// It has a lock.
    pub is_locked: bool,
    /// The Fonso can't use it, and then it has no buttons.
    pub is_unavailable: bool,
    /// It's changed and not saved.
    pub is_changed: bool,
    /// The arrow back leads to this. `None` if there's no arrow.
    pub back_to: Option<Use>,
    /// It goes back to this default with the next save, which can't be shown as a button.
    pub resets_to: Option<Use>,
    /// A button of its own saves what counts already.
    pub confirm: Option<Confirm>,
    /// What the persona says of it, if it needs or recommends it.
    pub need: Option<Need>,
    /// What was saved doesn't count, because too many skills are pinned.
    pub is_over_the_limit: bool,
    /// Why it stands like that. The code also when there's a sentence, and `None` with [`needs_a_reason`](Self::needs_a_reason)
    /// if the computer has said nothing.
    pub reason_code: Option<Arc<str>>,
    /// The computer's sentence about it.
    pub reason: Option<Arc<str>>,
    /// The row has to say why, also when the computer didn't: then in general words.
    pub needs_a_reason: bool,
    /// How far its shortcut is.
    pub shortcut: Shortcut,
    /// The version of the list that it stands in. A tap on it brings this along.
    pub list: Arc<str>,
}

/// The button that saves what counts already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirm {
    /// "Keep …": older choices disagree.
    Keep(Use),
    /// "Use …": more isn't possible, because too many skills are pinned.
    Use(Use),
}

/// A plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginRow {
    /// Its package.
    pub package: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
    /// Its check box, with what is changed and not saved. `None` if this app doesn't understand how it stands.
    pub checked: Option<bool>,
    /// The check box can be changed.
    pub can_change: bool,
    /// It's changed and not saved.
    pub is_changed: bool,
    /// It's on for the Fonso on all computers that its permission names. **The question before turning it off has to say so,** because that
    /// ends it on all of them.
    pub is_shared: bool,
    /// While others of the same save can count on all computers, this one is only turned on for this computer.
    pub only_here: bool,
    /// Why it can't be switched, whatever it says.
    pub problem: Option<PluginProblem>,
    /// What became of the last save.
    pub note: Option<PluginNote>,
}

/// What became of switching a plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginNote {
    /// It wasn't saved, and is still marked.
    NotSaved(NotSaved),
    /// It's being turned off, or the computer has done it and its list hasn't been read since.
    TurningOff,
    /// The computer has taken it back, and it isn't off yet, by the last list.
    NotOffYet {
        /// The computer's sentence.
        message: Option<Arc<str>>,
    },
    /// The computer has said that it's off, or nobody could say it, and a newer list still has it. It's marked again.
    StillOn,
    /// Nobody knows whether it was saved.
    NotKnown,
    /// It has changed since the person looked at it, and so the change has fallen out.
    HasChanged,
    /// "Notes would only count on studio now, so it stays off. Save again if you want that." The person has signed for all computers, and
    /// meanwhile there's nothing left to sign for the others. The next save asks anew, and may turn it on here alone.
    OnlyHereNow,
    /// What the computer has prepared for all computers isn't clear to this app, so the person can't sign it here: "This version of
    /// Alfonso can't confirm this. Do it on a computer." It's still marked.
    CantConfirm,
    /// The computer can't revoke this permission on all computers. The plugin stays on.
    CannotRevokeAll,
    /// The permission couldn't be identified, so nothing was revoked and the plugin stays on.
    UnclearRevokeTarget,
}

/// An ability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbilityRow {
    /// Its id. The part before the slash names who has made it.
    pub id: Arc<str>,
    /// Its name.
    pub title: Arc<str>,
    /// Its version.
    pub version: Arc<str>,
    /// It can also change something.
    pub acts: bool,
    /// Its check box, with what is changed and not saved. `None` if this app doesn't understand how it stands.
    pub checked: Option<bool>,
    /// What is saved, even when the draft says otherwise.
    pub saved_changes: bool,
    /// The second check box, only while the ability is checked and the computer offers it.
    pub changes: Option<bool>,
    /// The second check box can be changed once its choices are ready.
    pub can_edit_changes: bool,
    /// The check box can be changed.
    pub can_change: bool,
    /// It's changed and not saved.
    pub is_changed: bool,
    /// The code why it can't be used.
    pub unavailable: Option<Arc<str>>,
    /// What it reads now, by name, as it's saved. `None` if it's off or that isn't known yet.
    pub reads: Option<Vec<Arc<str>>>,
    /// What it may reach is being read.
    pub is_reading: bool,
    /// Its choice is open below it.
    pub is_open: bool,
    /// Its choice can be opened.
    pub can_open: bool,
    /// Something that the row has to say.
    pub note: Option<AbilityNote>,
}

/// What an ability has to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbilityNote {
    /// It's off, and what was begun before may still end.
    MayStillFinish {
        /// The computer's sentence.
        message: Option<Arc<str>>,
    },
    /// It wasn't saved, and is still marked.
    NotSaved(NotSaved),
    /// What it may reach couldn't be read, so it can't be turned on.
    NotRead(Trouble),
    /// What it may reach has changed, and the choice has to be made again.
    ChooseAgain,
    /// The access was saved, but permission to make changes wasn't.
    ChangesStillOff,
    /// The computer couldn't confirm whether it saved the choice.
    SaveUnconfirmed,
    /// Nobody knows whether it was saved.
    NotKnown,
}

/// Why something wasn't saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotSaved {
    /// The computer's code. `None` if it was never reached.
    pub code: Option<Arc<str>>,
    /// The code of a closer reason.
    pub reason: Option<Arc<str>>,
    /// What the reason is about, for example `cap/calendar.read@1`.
    pub token: Option<Arc<str>>,
    /// It was to be turned on, or to get another choice. So it stays as it was before: off, or on with the old choice.
    pub turning_on: bool,
    /// What the service says about it, for a code that the screen has no words for.
    pub reasons: Option<Reasons>,
}

/// A list of an ability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionRow {
    /// Its title.
    pub label: Arc<str>,
    /// At least so many have to be chosen.
    pub min: usize,
    /// At most so many can be chosen.
    pub max: usize,
    /// There's a field to search in it.
    pub has_search: bool,
    /// The computer's words for a list without anything of its own.
    pub empty: Option<Arc<str>>,
}

/// Something in a list of an ability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceRow {
    /// Its name.
    pub label: Arc<str>,
    /// A second line.
    pub detail: Option<Arc<str>>,
    /// It's chosen.
    pub is_picked: bool,
    /// Only one of the list can be chosen, so it's a round button.
    pub is_round: bool,
}

/// What stands at the bottom, and on the page of a single tool, too.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bar {
    /// "2 changes": how many rows differ from what the computer has.
    pub changes: usize,
    /// What holds the save back. It stands in the place of the number.
    pub hold: Option<Hold>,
    /// What has to be said after a save or a fresh reading.
    pub said: Vec<Said>,
    /// "Save" can be tapped. If it can't although there are changes and no save is under way, [`hold`](Self::hold) says why.
    pub can_save: bool,
    /// Which of the changes the computer wouldn't take, and why, in the order of the tabs. There are some exactly when
    /// [`hold`](Self::hold) is [`Hold::NotPossible`]. All others could be saved once these are taken back.
    pub cant_save: Vec<CantSave>,
    /// How many plugins a save would turn off on other computers because their permissions count there too.
    /// The question before saving says it, whichever tab is open.
    pub ends_elsewhere: usize,
    /// A save is under way, and nothing can be changed.
    pub is_saving: bool,
    /// The person has to verify that it's them, and the button says so before.
    pub needs_check: bool,
    /// "Cancel" and the way back can be used. They ask first if there are changes. Also while a save hasn't sent anything yet.
    pub can_leave: bool,
}

/// Why nothing can be saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hold {
    /// The computer doesn't answer.
    Silent,
    /// The Fonso is moving, or it's elsewhere.
    Moved(Place),
    /// What was changed before the app ended is being compared with what the computer has.
    Compares,
    /// The computer can't list the single tools of this tool, and some of them were changed.
    WaitsForTools {
        /// Its name.
        tool: Arc<str>,
    },
    /// "Uncheck one grep first."
    Clash(Clash),
    /// What this ability may reach is being read.
    ReadsChoices {
        /// Its name.
        ability: Arc<str>,
    },
    /// What this ability may reach couldn't be read.
    ChoicesNotRead {
        /// Its name.
        ability: Arc<str>,
    },
    /// "Choose at least one calendar first."
    Choose {
        /// The name of the ability.
        ability: Arc<str>,
        /// What is missing.
        missing: Missing,
    },
    /// One save can turn on or change at most so many abilities.
    TooManyAbilities(usize),
    /// Service Connections doesn't answer, and a plugin is changed.
    NoPlugins,
    /// Browser and Computer Use doesn't answer, and an ability is changed.
    NoAbilities,
    /// The computer wouldn't take some of the changes: those in [`Bar::cant_save`].
    NotPossible,
}

/// A change that can't be saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CantSave {
    /// The tab on which its row stands.
    pub tab: Tab,
    /// The row: [`Key::Tool`], [`Key::Flow`], [`Key::Skill`], [`Key::Plugin`] or [`Key::Ability`].
    pub row: Key,
    /// Its name.
    pub name: Arc<str>,
    /// Why it can't be saved.
    pub why: WhyNotSaved,
}

/// Why the computer wouldn't take a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyNotSaved {
    /// The computer doesn't say how often the Fonso was changed, and every change has to name that. So nothing at all can be saved
    /// there. Only an old version of CortexKit is like that.
    NoRevision,
    /// The choice isn't offered any more, but the row can still be changed.
    NotOffered,
    /// The provider of this choice isn't running now. The change waits for it.
    ProviderDown(Arc<str>),
}

/// Something that the person has to hear about their changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// Everything is saved.
    Saved,
    /// Somebody else has changed the Fonso, and so the computer has refused the save.
    Changed,
    /// The list of the skills is another one, and all changes to skills have fallen out.
    SkillsChanged,
    /// A row was locked while its change was waiting, so the change had to be removed.
    RowLocked,
    /// These changes weren't possible any more and have fallen out.
    FellOut(Vec<Arc<str>>),
    /// The computer has refused the change of tools, flows and skills. Nothing of it was saved.
    Refused {
        /// Its code.
        code: Arc<str>,
        /// The code of a closer reason.
        reason: Option<Arc<str>>,
        /// What the computer says about it, for a code that the screen has no words for.
        reasons: Option<Reasons>,
    },
    /// Nothing was sent, or nothing was saved, for a reason that stands at the rows or that is only a missing answer.
    NotSaved,
    /// The person wasn't verified, so none of the abilities was saved.
    NotVerified,
    /// The computer takes at most so many abilities at once, because it has to name them all.
    AtMost {
        /// How many.
        most: usize,
    },
    /// A flow is saved, and the computer still sets it up. "Save" asks how far that is.
    BeingSetUp,
    /// Nobody knows whether something was saved. What isn't by the next answer stays marked.
    NotKnown,
}

/// A part of what the screen shows that is another one now.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(
    clippy::large_enum_variant,
    reason = "there are never more than a few, and they live for the length of one call"
)]
pub enum Update {
    /// The row of Setup.
    Summary(Summary),
    /// What stands around the rows.
    Frame(Frame),
    /// The tab in front as a whole, because rows have come or gone.
    Page(Page),
    /// Only these rows of the tab in front, each in the place of the one with its key.
    Rows(Vec<Line>),
    /// The page of a single tool. `None` if the computer doesn't list it any more.
    Tool(Option<ToolPage>),
    /// The line at the bottom.
    Bar(Bar),
    /// The sheet that lies over the page, or `None` when it's gone.
    Sheet(Option<SignSheet>),
}
