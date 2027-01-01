// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/glance.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

import io.cortexkit.alfonso.bridge.signed.Decision
import io.cortexkit.alfonso.bridge.signed.Named
import io.cortexkit.alfonso.bridge.signed.TransferNames

/** What goes above the line in a list. */
sealed interface GlanceAsker {
    /** Who asks, from the card or, for a signed request, by a signed id resolved using names known to the app. */
    data class Person(
        /** The Fonso, its worker, or the program that asks. */
        val person: Who,
    ) : GlanceAsker

    /** The software that made the signed permission record. */
    data class Issuer(
        /** The issuer that signed the permission. */
        val module: String,
    ) : GlanceAsker

    /** The computer itself asks. */
    data object Computer : GlanceAsker

    /** “Approval needed.” The card doesn't reliably identify who asks. */
    data object ApprovalNeeded : GlanceAsker
}

/** The main line of a list row. Apart from requesters' own text, the caller chooses how to say these facts. */
sealed interface GlanceLine {
    /** The requester's own title or question, as plain text. */
    data class Question(val question: CardText) : GlanceLine

    /** “Run one command outside the sandbox?” */
    data object Sandbox : GlanceLine

    /** “Spending limit reached.” This request lacks a typed amount. */
    data object Spending : GlanceLine

    /**
     * A media spending request, described by the Spending Tracker's typed facts, not the card's text. Only a marked
     * media card that passes every strict rule has this line; one that doesn't fit has [GlanceLine.Unreadable].
     */
    data class Media(
        /** What it makes. */
        val kind: MediaKind,
        /** The typed output, such as “one 10-second video”. */
        val output: CardText,
        /** The estimate in US dollar billionths. */
        val estimateNanos: Long,
        /** The amount reserved if different from the estimate. This isn't a spending cap. */
        val reservationNanos: Long?,
    ) : GlanceLine

    /** The question for allowing, retaining or installing permissions, with the number for a batch. */
    data class Permission(
        /**
         * What a yes does. When `count` is above one all the permissions share it: `phone-signed` only builds
         * `Facts::Permissions` in `several` (`crates/phone-signed/src/grant.rs`), which refuses a batch whose
         * permissions don't all have the same `decision` with `OnlyNo::Contradiction("records")`.
         */
        val decision: Decision,
        /** The number of permissions it covers. */
        val count: Long,
    ) : GlanceLine

    /** What a Fonso wants to do with a saved secret. */
    data class Secret(val secret: SecretGlance) : GlanceLine

    /** “A change to CortexKit’s settings.” */
    data object Settings : GlanceLine

    /** “Install the flow ‹name›?” */
    data class Install(
        /** The name of the automation, taken from signed material when the card is signed. */
        val flow: String,
    ) : GlanceLine

    /** “Give the plugin ‹name› more access?” The signed identity may also name a module. */
    data class VaultAccess(
        /** Whose access would change. */
        val who: io.cortexkit.alfonso.bridge.signed.Who,
        /** Whether it would be admitted for the first time. */
        val newPlugin: Boolean,
    ) : GlanceLine

    /** Ask about giving the recovery key, with the two roles as signed. */
    data class RecoveryTransfer(val transferNames: TransferNames) : GlanceLine

    /** “Make a recovery passkey file.” */
    data object RecoveryFile : GlanceLine

    /** “This version of Alfonso can’t read this request.” */
    data object Unreadable : GlanceLine
}

/** The facts that give a signed secret request the same heading as its page. */
sealed interface SecretGlance {
    /** “Ada wants to use a secret.” A saved key or several separate requests. */
    data class Use(
        /** How many requests it files. */
        val count: Long,
    ) : SecretGlance

    /** “Sign in to example.com with the saved login ‹work›?” */
    data class Login(
        /** The name of the saved login. */
        val name: String,
        /** The sites where the login is allowed. */
        val origins: List<String>,
    ) : SecretGlance

    /** “Ada wants to run a command as the administrator.” */
    data class Sudo(
        /** Which user the command runs as. */
        val user: String,
    ) : SecretGlance

    /** “Ada wants to log in to ‹example.com›.” */
    data class Ssh(
        /** The host that the Fonso would log in to. */
        val host: String,
    ) : SecretGlance

    /** “Ada wants to run restic on studio.” The computer is the glance's place. */
    data class Program(
        /** The basename from the signed requested path. */
        val program: String,
        /** Whether the requester is a worker or asks on its own behalf. */
        val part: io.cortexkit.alfonso.bridge.signed.Part,
        /** The Fonso resolved from its signed id using only names the caller knows. */
        val fonso: Named?,
    ) : SecretGlance
}
