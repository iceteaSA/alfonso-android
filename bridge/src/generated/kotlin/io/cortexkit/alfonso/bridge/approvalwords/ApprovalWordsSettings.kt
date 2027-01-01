// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/settings.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** Words around the changes and their effects, in the order of the page and the settings facts. */
data class SettingsWords(
    /**
     * Two small labels, above the value before and above the one afterwards. The two values are what the page is about.
     * `null` only in an empty value of this type.
     */
    val beforeAndAfter: Pair<Sentence, Sentence>?,
    /** What to say beside the exact values, in the same order as `Signed::changes`. */
    val changes: List<ChangeWords>,
    /** The button to see the exact values, if the computer has also explained them. */
    val exact: Sentence?,
    /** The safety heading and the change in safety level. */
    val safety: Pair<Sentence, Sentence>?,
    /** A warning about replacing unreadable settings. */
    val replaces: Sentence?,
    /** The changes that stand beside the settings themselves. */
    val policies: List<PolicyWords>,
    /** The heading above the programs that will run. */
    val programsTitle: Sentence?,
    /** What to say about each module and the programs it starts with. */
    val starts: List<StartWords>,
    /** The heading above the settings files. */
    val filesTitle: Sentence?,
    /** What happens to each file, with its scope. */
    val files: List<Pair<Sentence, Sentence>>,
    /** The heading above the projects this affects. */
    val projectsTitle: Sentence?,
    /** The heading above when the change takes effect. */
    val effectsTitle: Sentence?,
    /** What happens when the whole change takes effect. */
    val effects: List<Sentence>,
    /** The title and effects on each part, in order. */
    val modules: List<Pair<Sentence, List<Sentence>>>,
    /** The programs that will run after rolling back. */
    val rollback: List<RollbackWords>,
    /** The heading above the things that aren't shown. */
    val notShown: Sentence?,
    /** What the no means where it doesn't put the approved settings back. It stands right above the buttons. */
    val noNote: Sentence?,
)

/** The app's words for a single change. */
data class ChangeWords(
    /** The app's name for the module when the computer hasn't provided one. */
    val module: Sentence?,
    /**
     * What the setting is called, in the person's language. It stands in the place of
     * [ChangeWords.title][io.cortexkit.alfonso.bridge.approval.ChangeWords.title]. `null` if the computer's title isn't
     * exactly the one that the module publishes for this setting: then the computer's words stand there, as English.
     */
    val title: Sentence?,
    /**
     * The value before in the person's language, where the computer's word for it is the label of one of this setting's
     * choices, such as "Ask me first", or one that every setting can have, such as "On". It stands in the place of
     * [ChangeWords.from][io.cortexkit.alfonso.bridge.approval.ChangeWords.from]. `null` for every other value, so also
     * for all that a person wrote: then the computer's words stand there.
     */
    val from: Sentence?,
    /**
     * The same for the value afterwards, in the place of
     * [ChangeWords.to][io.cortexkit.alfonso.bridge.approval.ChangeWords.to].
     */
    val to: Sentence?,
    /** The signed values, when shown in their exact form. */
    val values: Pair<SettingValue, SettingValue>?,
    /** Where the before and after values come from. */
    val sources: Pair<Sentence, Sentence>?,
    /** When the change takes effect. */
    val applies: Sentence?,
    /** The warning that a protection is loosened. */
    val loosens: Sentence?,
    /** Who changed it, below the values. Nobody signed it. `null` if the computer says nothing about it. */
    val changedBy: ChangedByWords?,
)

/** Who changed a setting: `changed_by` makes it. */
data class ChangedByWords(
    /**
     * One for each of [ChangedBy.authors][io.cortexkit.alfonso.bridge.approval.ChangedBy.authors], in the same order,
     * so a face can stand beside it.
     */
    val authors: List<AuthorWords>,
    /**
     * That somebody else had a part in it, or that nobody knows who it was. It has to stand there: the names alone say
     * too much.
     */
    val others: Sentence?,
)

/** One of those who changed a setting. */
data class AuthorWords(
    /** What they did. */
    val line: Sentence,
    /** What they wrote about their command, as a quotation below it. */
    val wrote: Sentence?,
)

/** A setting written by the app or by its author. */
sealed interface SettingValue {
    /** The app's words for a value, for example when it is hidden. */
    data class App(val sentence: Sentence) : SettingValue

    /** The value in the computer's words, to draw separately from app sentences. */
    data class Own(val text: String) : SettingValue
}

/** Words around a declaration or file beside the settings. */
data class PolicyWords(
    /** What kind of policy changes. */
    val title: Sentence,
    /** What to say when its changes aren't listed as entries. */
    val note: Sentence?,
    /** What to say about its entries, in order. */
    val entries: List<EntryWords>,
    /** The reviewed program before and after, on a policy that reviews one. */
    val programs: Pair<SettingValue, SettingValue>?,
)

/** Words and values beside one entry in a policy. */
data class EntryWords(
    /** Whether it was added or removed, when there is no pair to show. */
    val title: Sentence?,
    /** What was there before, if any. */
    val before: SettingValue?,
    /** What is there afterwards, if any. */
    val after: SettingValue?,
)

/** A module and the programs it will start with. */
data class StartWords(
    /** The module's app name. */
    val title: Sentence,
    /** Why the module starts with a different program, when the plan says so. */
    val note: Sentence?,
    /** The programs before and after, each with its arguments in separate parts. */
    val programs: List<Pair<List<SettingValue>, List<SettingValue>>>,
)

/** What program the plan will return to. */
data class RollbackWords(
    /** The name of its module. */
    val title: Sentence,
    /** The program approved then. */
    val approvedThen: SettingValue,
    /** The program now on disk. */
    val onDiskNow: SettingValue,
)
