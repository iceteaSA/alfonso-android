// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/** A tap on an option. */
data class Tap(
    /** The version of the page that was on the screen. */
    val version: Version,
    /** The version of the choices that was on the screen. */
    val choices: ChoicesVersion,
    /** The option's id. */
    val option: String,
)

/** The end of a check. */
internal sealed interface Checked {
    /** It's the person. */
    data object Verified : Checked

    /** The person has cancelled it, or it was closed. */
    data object Cancelled : Checked

    /** It can't be done on this device. */
    data class NotPossible(val why: NoCheck) : Checked
}

/** What the device’s check is for, with the words that stand on it. */
data class Check(
    /**
     * The card's question. Empty on a readable media card: the app writes the check's own words from `Media` facts
     * then.
     */
    val question: CardText,
    /** Who asks. */
    val who: Who,
    /** Where it counts. */
    val place: Place,
    /** What stands on the option that was tapped. Empty on a readable media card, like its [Offer.label]. */
    val option: CardText,
    /** What the yes is about, for the title. */
    val about: CheckAbout,
)

/** What a yes behind a check is about. */
sealed interface CheckAbout {
    /** The card's [Check.question]. */
    data object TheCard : CheckAbout

    /**
     * Programs that may always run from now on. "Always let these programs run outside the sandbox in this project?"
     * The card's question is about one command, and would say too little here.
     */
    data class Programs(
        /** "Always let these programs run outside the sandbox in this project and its other worktrees?" */
        val withWorktrees: Boolean,
    ) : CheckAbout
}
