// Made by rust/phone-mirror from rust/phone-causes/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.causes

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** A cause as it is shown now. A page keeps the reasons, not this rendered value. */
data class Trouble(
    /** What went wrong. */
    val says: Sentence,
    /** The same for a small place, where there are shorter words. */
    val short: Sentence?,
    /** What the person can do about it. */
    val help: Sentence?,
    /** Whether it might have happened despite the refusal. */
    val doubt: Sentence?,
    /** The second cause, when the shared words know it. */
    val reason: Sentence?,
    /** A command to copy, never one for this app to run. */
    val command: Command?,
    /** A trusted HTTPS help page from the shared words. */
    val link: Link?,
    /** What somebody else said that isn't part of a sentence. */
    val quotes: List<Quoted>,
    /** A place the phone can open directly. */
    val step: Leads?,
    /** Whether the same operation can be tried without harm. */
    val canTryAgain: Boolean,
    /** The refusal code, only when there's no exact sentence for it. */
    val code: String?,
    /**
     * The technical details to copy when there's no exact sentence or the cause replaces the computer's own failure
     * text.
     */
    val details: String?,
    /** The answering computer, even when its cause appears on a page about several computers. */
    val computer: String?,
)

/** A command and the words above its copy box. */
data class Command(
    /** Where to enter the command. */
    val title: Sentence,
    /** The literal command to copy. */
    val text: String,
)

/** A help page from the shared words, and what to call it. */
data class Link(
    /** What stands on the link. */
    val title: Sentence,
    /** The HTTPS address from the shared words. */
    val address: String,
)

/** A quote that stands apart from the app's own words. */
data class Quoted(
    /** The words. */
    val text: String,
    /** Who said them, if known. */
    val from: String?,
)

/** What a cause can open on this phone. */
sealed interface Leads {
    /** The sign-ins and saved keys. */
    data class SignIns(
        /** Jump to this provider when the cause named one. */
        val provider: String?,
    ) : Leads

    /** The vault's unlock page for the computer that answered. */
    data object UnlockVault : Leads

    /** Permissions. */
    data object Permissions : Leads

    /** The person's automations. */
    data object Automations : Leads

    /** The provider's own page, on which the person sees their account and pays. It opens in the browser. */
    data class Provider(
        /** The provider's name from the shared rules, for the button. */
        val company: String,
        /** Its address, with `https://`. It stands in the shared rules and never comes from the computer. */
        val page: String,
    ) : Leads

    /** Start installing a program on the computer that answered. */
    data class InstallProgram(
        /** Which program. */
        val program: String,
    ) : Leads

    /** The model chooser for a Fonso. */
    data class ChooseModel(
        /** Which Fonso. */
        val fonso: String,
    ) : Leads

    /** The list, never the computer that sent the checklist. */
    data object Computers : Leads
}
