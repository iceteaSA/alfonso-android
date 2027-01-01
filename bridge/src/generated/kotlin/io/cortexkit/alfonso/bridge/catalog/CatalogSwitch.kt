// Made by rust/phone-mirror from alfonso-rules/crates/phone-catalog/src/switch.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.catalog

/**
 * Which offer of the switch a tap is about. It's another one as soon as the switch stands otherwise, or would be
 * changed at another computer, and after each tap. The number means nothing: a screen only gives it back.
 */
@JvmInline
value class SwitchId(val number: Long)

/** The switch for automatic updates, for all computers together. */
data class Switch(
    /** How it stands, as a computer says it. `null` if that isn't known. Then it's shown neither on nor off. */
    val on: Boolean?,
    /** The last change of it, if there ever was one. */
    val changed: LastChange?,
    /** What has to be said beside it. */
    val status: SwitchStatus?,
    /** What to give to `Event::TapSwitch`. `null` while it can't be tapped. */
    val tap: SwitchId?,
    /**
     * The computer that a tap goes to. It asks the person on this phone to verify that it's them, and the change counts
     * for all.
     */
    val goesTo: ComputerName?,
)

/** The last change of the switch. */
data class LastChange(
    /** When, by the clock of the computer. */
    val at: Long,
    /** On which computer. */
    val on: WhichComputer,
)

/** What is said beside the switch. */
enum class SwitchStatus {
    /** Nobody can say how it stands: no computer answers or says it, or they don't share one. */
    Unavailable,

    /** A change is on its way, or it's being looked at. */
    Checking,

    /** It wasn't changed, because it was changed somewhere else in the meantime. */
    ChangedElsewhere,

    /** Nobody knows whether the change has arrived. The switch stands where the computers say. */
    NotConfirmed,

    /** It wasn't changed. */
    NotChanged,

    /** It wasn't changed, because the computer doesn't know the latest of the others yet. */
    NotReady,

    /** It wasn't changed, because the person hasn't shown who they are. */
    NotVerified,
}
