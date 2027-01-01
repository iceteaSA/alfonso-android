// Made by rust/phone-mirror from rust/phone-makeup/src/page/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.makeup

/** The row of Setup that leads to the page. */
data class Summary(
    /** The tools of the persona. */
    val tools: Long,
    /** The flows of the persona. */
    val flows: Long,
    /** The skills. `null` if they can't be read, or not all of them. */
    val skills: Long?,
)

/** What stands around the rows, whichever tab is in front. */
data class Frame(
    /** The tabs that this Fonso has. */
    val tabs: List<Tab>,
    /** Where the Fonso is. If not here, nothing can be changed. */
    val place: Place,
    /** The computer doesn't answer. */
    val silent: Silent?,
    /** The computer has refused to say what the Fonso is made of. */
    val refused: String?,
    /** Whether a tap changes anything at the moment. Which rows can be changed at all stands at each row. */
    val isOpen: Boolean,
)

/** A computer that doesn't answer. */
data class Silent(
    /** When it has said what stands on the page. `null` if there's nothing yet. */
    val saidAt: Long?,
)

/** One tab. */
data class Page(
    /** Which one. */
    val tab: Tab,
    /** Its rows from top to bottom. */
    val lines: List<Line>,
)

/** One row of a tab. */
data class Line(
    /** What it's known by in its tab. */
    val key: Key,
    /** What stands on it. */
    val row: Row,
)

/** What a row is known by in its tab. */
sealed interface Key {
    /** A heading. */
    data class Group(val group: io.cortexkit.alfonso.bridge.makeup.Group) : Key

    /** A remark. */
    data class Remark(val number: Long) : Key

    /** A place without skills, by its number. */
    data class Source(val number: Long) : Key

    /** A tool, by its tag. */
    data class Tool(val tag: String) : Key

    /** A flow that runs, by its id. */
    data class Running(val id: String) : Key

    /** A flow of the settings, by its package. */
    data class Flow(val id: String) : Key

    /** A skill, by its id. */
    data class Skill(val id: String) : Key

    /** A job of the workers. */
    data class Role(val job: Job) : Key

    /** A plugin, by its package. */
    data class Plugin(val id: String) : Key

    /** Another row of a plugin that stands in the list more than once. */
    data class PluginAgain(val id: String, val nth: Long) : Key

    /** An ability, by its id. */
    data class Ability(val id: String) : Key

    /** A list of an ability. */
    data class Section(val ability: String, val list: String) : Key

    /** Something in a list of an ability. */
    data class Choice(val ability: String, val list: String, val choice: String) : Key

    /** The memory pack. */
    data object Memory : Key
}

/** A heading. */
sealed interface Group {
    /** Tools with this need. */
    data class Tools(val need: Need) : Group

    /** All other tools. */
    data object OtherTools : Group

    /** Flows that run. */
    data object Active : Group

    /** Flows that reach the Fonso and don't run. */
    data object NotActive : Group

    /** Flows that could be added. */
    data object ReadyToAdd : Group

    /** The other flows of the settings, by how they start. */
    data class Available(val starts: Starts) : Group

    /** The skills. */
    data object Skills : Group

    /** The workers. */
    data object Workers : Group

    /** The plugins. */
    data object Plugins : Group

    /** The abilities. */
    data object Abilities : Group

    /** The memory pack. */
    data object Memory : Group
}

/** What stands on a row. */
sealed interface Row {
    /** A heading with its numbers. */
    data class Group(
        /** How many rows belong to it. `null` if that isn't known for sure. */
        val count: Long?,
        /** How many of them are on, with what is changed and not saved. */
        val on: Long?,
    ) : Row

    /** Something about the tab as a whole. */
    data class Remark(val remark: io.cortexkit.alfonso.bridge.makeup.Remark) : Row

    /** A place from which skills couldn't be read. */
    data class Source(val silentSource: SilentSource) : Row

    /** A tool. */
    data class Tool(val toolRow: ToolRow) : Row

    /** A flow that reaches the Fonso. */
    data class Running(val runningFlow: RunningFlow) : Row

    /** A flow of the settings. */
    data class Flow(val flowRow: FlowRow) : Row

    /** A skill. */
    data class Skill(val skillRow: SkillRow) : Row

    /** Whose role a kind of worker has. */
    data class Role(val role: io.cortexkit.alfonso.bridge.makeup.Role) : Row

    /** A plugin. */
    data class Plugin(val pluginRow: PluginRow) : Row

    /** An ability. */
    data class Ability(val abilityRow: AbilityRow) : Row

    /** A list of an ability. */
    data class Section(val sectionRow: SectionRow) : Row

    /** Something in such a list. */
    data class Choice(val choiceRow: ChoiceRow) : Row

    /** The memory pack. */
    data class Memory(val memory: io.cortexkit.alfonso.bridge.makeup.Memory) : Row
}

/** Something about a tab as a whole. */
sealed interface Remark {
    /** It's being read for the first time. */
    data object Reading : Remark

    /** It couldn't be read. Rows that stand there are the last ones that are known. */
    data class NotRead(val trouble: Trouble) : Remark

    /** There's nothing. */
    data object Nothing : Remark

    /** So many rows can't be shown, because this app can't read them. */
    data class Unreadable(val number: Long) : Remark

    /** The skills can't be read at all. */
    data object NoSkillsNow : Remark

    /** The computer doesn't tell this phone which flows run. */
    data object FlowsNotShared : Remark

    /** The newest reading of the flows that run has failed. */
    data object FlowsAreOld : Remark

    /** Some flows of the Fonso's workspace may be missing. */
    data object FlowsIncomplete : Remark
}

/** A tool in its list. */
data class ToolRow(
    /** Its name. */
    val name: String,
    /** What it does. */
    val summary: String?,
    /** Its check box, with what is changed and not saved. `null` if this app doesn't understand how it stands. */
    val checked: Boolean?,
    /** There's a lock in the place of the check box. */
    val isLocked: Boolean,
    /** The check box can be changed. */
    val canChange: Boolean,
    /** Something about it is changed and not saved. */
    val isChanged: Boolean,
    /** How the Fonso gets it, if it has it and this app knows the word. */
    val way: Way?,
    /** The computer's word for that, if this app doesn't know it. */
    val otherWay: String?,
    /** How it stands. */
    val state: State,
    /** The service that has it, or that it would need. */
    val service: String?,
)

/** The page of a single tool. */
data class ToolPage(
    /** Its tag. */
    val tag: String,
    /** What its row says. */
    val row: ToolRow,
    /** What can be chosen for [ToolRow.way]. Empty if nothing can. */
    val ways: List<Way>,
    /** The way that is chosen, also for a tool that isn't checked. */
    val way: Way?,
    /** The services that could have it, if there are several, and which one is chosen. */
    val services: List<Pair<String, Boolean>>,
    /** The single tools with their check boxes. Empty if the computer doesn't list those of the chosen service. */
    val tools: List<Pair<String, Boolean>>,
    /** Whether everything below the check box can be changed. */
    val canChange: Boolean,
    /** Two tools have the same name, and this is one of them. */
    val clash: Clash?,
)

/** A flow of the settings. */
data class FlowRow(
    /** Its name. */
    val name: String,
    /** Its package, if the name says something else. */
    val `package`: String?,
    /** What it's for. */
    val purpose: String?,
    /** Its check box, with what is changed and not saved. */
    val checked: Boolean,
    /** There's a lock in the place of the check box. */
    val isLocked: Boolean,
    /** The check box can be changed. */
    val canChange: Boolean,
    /** It's changed and not saved. */
    val isChanged: Boolean,
    /** The need, if the row has to say it: one that this app doesn't know, or a mandatory one that is off. */
    val need: Need?,
    /** The persona doesn't say how important it is, because the flow isn't in it. */
    val isOutside: Boolean,
    /** How it stands. */
    val state: State,
    /** The service that it needs. */
    val module: String?,
    /** The ability that it comes with: its name, or its id if the abilities aren't read. */
    val comesWith: String?,
    /** How many copies of it run for the Fonso, if any. */
    val active: Long?,
    /** The computer has saved it and is still setting it up. "Save" asks how far that is. */
    val isBeingSetUp: Boolean,
    /** Why it wasn't saved. */
    val notSaved: NotSaved?,
)

/** A skill. */
data class SkillRow(
    /** Its name. */
    val title: String,
    /** Where it's from. */
    val source: Source,
    /** The button that is chosen, with what is changed and not saved. `null` if none is. */
    val chosen: Use?,
    /** The buttons that can be tapped. */
    val offered: List<Use>,
    /** It has a lock. */
    val isLocked: Boolean,
    /** The Fonso can't use it, and then it has no buttons. */
    val isUnavailable: Boolean,
    /** It's changed and not saved. */
    val isChanged: Boolean,
    /** The arrow back leads to this. `null` if there's no arrow. */
    val backTo: Use?,
    /** It goes back to this default with the next save, which can't be shown as a button. */
    val resetsTo: Use?,
    /** A button of its own saves what counts already. */
    val confirm: Confirm?,
    /** What the persona says of it, if it needs or recommends it. */
    val need: Need?,
    /** What was saved doesn't count, because too many skills are pinned. */
    val isOverTheLimit: Boolean,
    /**
     * Why it stands like that. The code also when there's a sentence, and `null` with [SkillRow.needsAReason] if the
     * computer has said nothing.
     */
    val reasonCode: String?,
    /** The computer's sentence about it. */
    val reason: String?,
    /** The row has to say why, also when the computer didn't: then in general words. */
    val needsAReason: Boolean,
    /** How far its shortcut is. */
    val shortcut: Shortcut,
    /** The version of the list that it stands in. A tap on it brings this along. */
    val list: String,
)

/** The button that saves what counts already. */
sealed interface Confirm {
    /** "Keep …": older choices disagree. */
    data class Keep(val use: io.cortexkit.alfonso.bridge.makeup.Use) : Confirm

    /** "Use …": more isn't possible, because too many skills are pinned. */
    data class Use(val use: io.cortexkit.alfonso.bridge.makeup.Use) : Confirm
}

/** A plugin. */
data class PluginRow(
    /** Its package. */
    val `package`: String,
    /** Its name. */
    val name: String,
    /** Its check box, with what is changed and not saved. `null` if this app doesn't understand how it stands. */
    val checked: Boolean?,
    /** The check box can be changed. */
    val canChange: Boolean,
    /** It's changed and not saved. */
    val isChanged: Boolean,
    /**
     * It's on for the Fonso on all computers that its permission names. **The question before turning it off has to say
     * so,** because that ends it on all of them.
     */
    val isShared: Boolean,
    /** While others of the same save can count on all computers, this one is only turned on for this computer. */
    val onlyHere: Boolean,
    /** Why it can't be switched, whatever it says. */
    val problem: PluginProblem?,
    /** What became of the last save. */
    val note: PluginNote?,
)

/** What became of switching a plugin. */
sealed interface PluginNote {
    /** It wasn't saved, and is still marked. */
    data class NotSaved(val notSaved: io.cortexkit.alfonso.bridge.makeup.NotSaved) : PluginNote

    /** It's being turned off, or the computer has done it and its list hasn't been read since. */
    data object TurningOff : PluginNote

    /** The computer has taken it back, and it isn't off yet, by the last list. */
    data class NotOffYet(
        /** The computer's sentence. */
        val message: String?,
    ) : PluginNote

    /**
     * The computer has said that it's off, or nobody could say it, and a newer list still has it. It's marked again.
     */
    data object StillOn : PluginNote

    /** Nobody knows whether it was saved. */
    data object NotKnown : PluginNote

    /** It has changed since the person looked at it, and so the change has fallen out. */
    data object HasChanged : PluginNote

    /**
     * "Notes would only count on studio now, so it stays off. Save again if you want that." The person has signed for
     * all computers, and meanwhile there's nothing left to sign for the others. The next save asks anew, and may turn
     * it on here alone.
     */
    data object OnlyHereNow : PluginNote

    /**
     * What the computer has prepared for all computers isn't clear to this app, so the person can't sign it here: "This
     * version of Alfonso can't confirm this. Do it on a computer." It's still marked.
     */
    data object CantConfirm : PluginNote

    /** The computer can't revoke this permission on all computers. The plugin stays on. */
    data object CannotRevokeAll : PluginNote

    /** The permission couldn't be identified, so nothing was revoked and the plugin stays on. */
    data object UnclearRevokeTarget : PluginNote
}

/** An ability. */
data class AbilityRow(
    /** Its id. The part before the slash names who has made it. */
    val id: String,
    /** Its name. */
    val title: String,
    /** Its version. */
    val version: String,
    /** It can also change something. */
    val acts: Boolean,
    /** Its check box, with what is changed and not saved. `null` if this app doesn't understand how it stands. */
    val checked: Boolean?,
    /** What is saved, even when the draft says otherwise. */
    val savedChanges: Boolean,
    /** The second check box, only while the ability is checked and the computer offers it. */
    val changes: Boolean?,
    /** The second check box can be changed once its choices are ready. */
    val canEditChanges: Boolean,
    /** The check box can be changed. */
    val canChange: Boolean,
    /** It's changed and not saved. */
    val isChanged: Boolean,
    /** The code why it can't be used. */
    val unavailable: String?,
    /** What it reads now, by name, as it's saved. `null` if it's off or that isn't known yet. */
    val reads: List<String>?,
    /** What it may reach is being read. */
    val isReading: Boolean,
    /** Its choice is open below it. */
    val isOpen: Boolean,
    /** Its choice can be opened. */
    val canOpen: Boolean,
    /** Something that the row has to say. */
    val note: AbilityNote?,
)

/** What an ability has to say. */
sealed interface AbilityNote {
    /** It's off, and what was begun before may still end. */
    data class MayStillFinish(
        /** The computer's sentence. */
        val message: String?,
    ) : AbilityNote

    /** It wasn't saved, and is still marked. */
    data class NotSaved(val notSaved: io.cortexkit.alfonso.bridge.makeup.NotSaved) : AbilityNote

    /** What it may reach couldn't be read, so it can't be turned on. */
    data class NotRead(val trouble: Trouble) : AbilityNote

    /** What it may reach has changed, and the choice has to be made again. */
    data object ChooseAgain : AbilityNote

    /** The access was saved, but permission to make changes wasn't. */
    data object ChangesStillOff : AbilityNote

    /** The computer couldn't confirm whether it saved the choice. */
    data object SaveUnconfirmed : AbilityNote

    /** Nobody knows whether it was saved. */
    data object NotKnown : AbilityNote
}

/** Why something wasn't saved. */
data class NotSaved(
    /** The computer's code. `null` if it was never reached. */
    val code: String?,
    /** The code of a closer reason. */
    val reason: String?,
    /** What the reason is about, for example `cap/calendar.read@1`. */
    val token: String?,
    /**
     * It was to be turned on, or to get another choice. So it stays as it was before: off, or on with the old choice.
     */
    val turningOn: Boolean,
)

/** A list of an ability. */
data class SectionRow(
    /** Its title. */
    val label: String,
    /** At least so many have to be chosen. */
    val min: Long,
    /** At most so many can be chosen. */
    val max: Long,
    /** There's a field to search in it. */
    val hasSearch: Boolean,
    /** The computer's words for a list without anything of its own. */
    val empty: String?,
)

/** Something in a list of an ability. */
data class ChoiceRow(
    /** Its name. */
    val label: String,
    /** A second line. */
    val detail: String?,
    /** It's chosen. */
    val isPicked: Boolean,
    /** Only one of the list can be chosen, so it's a round button. */
    val isRound: Boolean,
)

/** What stands at the bottom, and on the page of a single tool, too. */
data class Bar(
    /** "2 changes": how many rows differ from what the computer has. */
    val changes: Long,
    /** What holds the save back. It stands in the place of the number. */
    val hold: Hold?,
    /** What has to be said after a save or a fresh reading. */
    val said: List<Said>,
    /** "Save" can be tapped. If it can't although there are changes and no save is under way, [Bar.hold] says why. */
    val canSave: Boolean,
    /**
     * Which of the changes the computer wouldn't take, and why, in the order of the tabs. There are some exactly when
     * [Bar.hold] is [Hold.NotPossible]. All others could be saved once these are taken back.
     */
    val cantSave: List<CantSave>,
    /**
     * How many plugins a save would turn off on other computers because their permissions count there too. The question
     * before saving says it, whichever tab is open.
     */
    val endsElsewhere: Long,
    /** A save is under way, and nothing can be changed. */
    val isSaving: Boolean,
    /** The person has to verify that it's them, and the button says so before. */
    val needsCheck: Boolean,
    /**
     * "Cancel" and the way back can be used. They ask first if there are changes. Also while a save hasn't sent
     * anything yet.
     */
    val canLeave: Boolean,
)

/** Why nothing can be saved. */
sealed interface Hold {
    /** The computer doesn't answer. */
    data object Silent : Hold

    /** The Fonso is moving, or it's elsewhere. */
    data class Moved(val place: Place) : Hold

    /** What was changed before the app ended is being compared with what the computer has. */
    data object Compares : Hold

    /** The computer can't list the single tools of this tool, and some of them were changed. */
    data class WaitsForTools(
        /** Its name. */
        val tool: String,
    ) : Hold

    /** "Uncheck one grep first." */
    data class Clash(val clash: io.cortexkit.alfonso.bridge.makeup.Clash) : Hold

    /** What this ability may reach is being read. */
    data class ReadsChoices(
        /** Its name. */
        val ability: String,
    ) : Hold

    /** What this ability may reach couldn't be read. */
    data class ChoicesNotRead(
        /** Its name. */
        val ability: String,
    ) : Hold

    /** "Choose at least one calendar first." */
    data class Choose(
        /** The name of the ability. */
        val ability: String,
        /** What is missing. */
        val missing: Missing,
    ) : Hold

    /** One save can turn on or change at most so many abilities. */
    data class TooManyAbilities(val number: Long) : Hold

    /** Service Connections doesn't answer, and a plugin is changed. */
    data object NoPlugins : Hold

    /** Browser and Computer Use doesn't answer, and an ability is changed. */
    data object NoAbilities : Hold

    /** The computer wouldn't take some of the changes: those in [Bar.cantSave]. */
    data object NotPossible : Hold
}

/** A change that can't be saved. */
data class CantSave(
    /** The tab on which its row stands. */
    val tab: Tab,
    /** The row: [Key.Tool], [Key.Flow], [Key.Skill], [Key.Plugin] or [Key.Ability]. */
    val row: Key,
    /** Its name. */
    val name: String,
    /** Why it can't be saved. */
    val why: WhyNotSaved,
)

/** Why the computer wouldn't take a change. */
sealed interface WhyNotSaved {
    /**
     * The computer doesn't say how often the Fonso was changed, and every change has to name that. So nothing at all
     * can be saved there. Only an old version of CortexKit is like that.
     */
    data object NoRevision : WhyNotSaved

    /** The choice isn't offered any more, but the row can still be changed. */
    data object NotOffered : WhyNotSaved

    /** The provider of this choice isn't running now. The change waits for it. */
    data class ProviderDown(val name: String) : WhyNotSaved
}

/** Something that the person has to hear about their changes. */
sealed interface Said {
    /** Everything is saved. */
    data object Saved : Said

    /** Somebody else has changed the Fonso, and so the computer has refused the save. */
    data object Changed : Said

    /** The list of the skills is another one, and all changes to skills have fallen out. */
    data object SkillsChanged : Said

    /** A row was locked while its change was waiting, so the change had to be removed. */
    data object RowLocked : Said

    /** These changes weren't possible any more and have fallen out. */
    data class FellOut(val list: List<String>) : Said

    /** The computer has refused the change of tools, flows and skills. Nothing of it was saved. */
    data class Refused(
        /** Its code. */
        val code: String,
        /** The code of a closer reason. */
        val reason: String?,
    ) : Said

    /**
     * Nothing was sent, or nothing was saved, for a reason that stands at the rows or that is only a missing answer.
     */
    data object NotSaved : Said

    /** The person wasn't verified, so none of the abilities was saved. */
    data object NotVerified : Said

    /** The computer takes at most so many abilities at once, because it has to name them all. */
    data class AtMost(
        /** How many. */
        val most: Long,
    ) : Said

    /** A flow is saved, and the computer still sets it up. "Save" asks how far that is. */
    data object BeingSetUp : Said

    /** Nobody knows whether something was saved. What isn't by the next answer stays marked. */
    data object NotKnown : Said
}
