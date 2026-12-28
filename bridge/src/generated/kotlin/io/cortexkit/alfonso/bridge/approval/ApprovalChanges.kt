// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/changes.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/** One change of settings, at its place on the page. */
data class ChangeRow(
    /**
     * Which of [Settings.changes][io.cortexkit.alfonso.bridge.signed.Settings.changes] it is. There are its path and
     * its raw values, for "Details".
     */
    val change: Long,
    /** "Loosens a protection". These stand first, and so do their modules. */
    val loosens: Boolean,
    /**
     * The change in words. `null` if the computer hasn't said them, or if they don't fit the plan. Then path and raw
     * values stand here. Either all changes of a card have words or none has.
     */
    val words: ChangeWords?,
    /** Who changed the file that it stands in. `null` if the computer says nothing about it. */
    val changedBy: ChangedBy?,
)

/** A change in words, each on one line. A character that nobody can see is a code. */
data class ChangeWords(
    /** The name of the module. */
    val module: List<Part>,
    /** What the setting is called. */
    val title: List<Part>,
    /** The value before. */
    val from: List<Part>,
    /** The value afterwards. */
    val to: List<Part>,
)
