// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/card.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** Why nothing but the no is offered. */
sealed interface OnlyNo {
    /** This part can't be read. What the person would have to know may be in it. */
    data class Unreadable(val part: String) : OnlyNo

    /** Two parts of the card say different things about this. */
    data class Contradiction(val about: String) : OnlyNo

    /** It holds characters that can't be seen. In the facts each one is written out, such as `⟨U+202E⟩`. */
    data object HiddenCharacters : OnlyNo

    /** The computer hides a value, and nobody can tell whether it changes. */
    data object HiddenValue : OnlyNo

    /** A word that this version doesn't know, in this member. */
    data class UnknownWord(val member: String) : OnlyNo

    /** What would be signed is written in a version that came after this app. Another device may know it. */
    data object NewerVersion : OnlyNo

    /** The computer itself says that this app isn't shown everything. */
    data object MoreThanShown : OnlyNo

    /** The card's own choices don't fit what would be signed. */
    data object Choices : OnlyNo

    /** A yes needs something besides a signature, for example choosing from a list. */
    data object NeedsMore : OnlyNo

    /** So many things need a signature, more than one can be over, which is `MAX_THINGS`. */
    data class TooManyThings(val number: Long) : OnlyNo

    /** The automation runs on another computer than the one that asks. */
    data object OtherComputer : OnlyNo

    /**
     * The vault that a yes would be for isn't the one of the computer that has sent the card, and that computer isn't
     * the one that has asked it either. Or the caller doesn't know that computer's vault. See `Place::this_vault`.
     */
    data object OtherVault : OnlyNo

    /**
     * A new computer always knows which Fonso asks, and this request names none. So nobody can say who would be
     * allowed.
     */
    data object NoFonso : OnlyNo
}

/** Why there's no length to choose although the card can be allowed. See `SignedCard::switched`. */
enum class NothingOn {
    /** No request is switched on. */
    NoneOn,

    /** Those that are on share no length. With another set of them there may be one. */
    NoLengthInCommon,

    /**
     * The caller has named a request that isn't on this card or can't be allowed. Its page is about another reading.
     */
    NotUsable,
}

/** What a card says. */
sealed interface Facts {
    /** A permission. */
    data class Permission(val permission: io.cortexkit.alfonso.bridge.signed.Permission) : Facts

    /**
     * Several permissions, 2 to `MAX_THINGS`, that one yes allows together. All have the same [Permission.issuer] and
     * the same [Permission.decision], each has its own computers, and none may be left out on the page.
     */
    data class Permissions(val permissions: List<io.cortexkit.alfonso.bridge.signed.Permission>) : Facts

    /** A change of the computer's settings. */
    data class Settings(val settings: io.cortexkit.alfonso.bridge.signed.Settings) : Facts

    /** An automation with what it may use. */
    data class Install(val install: io.cortexkit.alfonso.bridge.signed.Install) : Facts

    /** What a Fonso wants to use: saved secrets, `sudo` or SSH. */
    data class SecretUse(val secretUse: io.cortexkit.alfonso.bridge.signed.SecretUse) : Facts

    /** A program that wants into the vault itself. */
    data class VaultAccess(val vaultAccess: io.cortexkit.alfonso.bridge.signed.VaultAccess) : Facts

    /** A card reserved for giving a recovery key to another computer. */
    data class RecoveryTransfer(val recoveryTransfer: io.cortexkit.alfonso.bridge.signed.RecoveryTransfer) : Facts
}

/** One way to say yes. */
data class Choice(
    /**
     * What `SignedCard::prepare` takes. It's the id on the card, except for a Fonso's requests: they have one yes on
     * the card, and this is the length.
     */
    val id: String,
    /**
     * How long. `null` where nothing of that is signed for the whole: for settings, for access to the vault, for an
     * installation with permissions, and for several permissions that don't all last equally long. There each part says
     * it for itself.
     */
    val lasts: Lasts?,
    /**
     * On a card with a choice of how long: whether the Fonso's workers may, too. With several requests it's `true` as
     * soon as one of those that are on covers them.
     */
    val workers: Boolean?,
    /** Where it counts. */
    val reach: Reach,
    /**
     * It reaches further than what the person sees in front of them, because it lasts until somebody revokes it or
     * covers the Fonso's workers, too. The page asks for a second tap. An installation never does: what it allows ends
     * with the version that is installed.
     */
    val reachesFar: Boolean,
    /** The permission that it signs, on a card with a choice of how long. */
    val grantId: String?,
)

/** How long a yes lasts. */
sealed interface Lasts {
    /** For one use. If it isn't used, it ends ten minutes after the signature. */
    data object Once : Lasts

    /** A day from the signature on. */
    data object Day : Lasts

    /** An hour from the request on, until this moment. */
    data class Hour(
        /** In Unix milliseconds. */
        val endsAtMs: Long,
    ) : Lasts

    /** Until this moment. */
    data class Until(
        /** In Unix milliseconds. */
        val endsAtMs: Long,
    ) : Lasts

    /** Until somebody revokes it. */
    data object UntilRevoked : Lasts

    /** An hour from the signature on. */
    data object HourFromNow : Lasts

    /** As long as this version of the automation is installed. */
    data object WhileInstalled : Lasts
}

/** Where a yes counts. */
sealed interface Reach {
    /** On every computer of [Permission.computers], each of several permissions on its own. */
    data object ListedComputers : Reach

    /**
     * Only at the vault that has filed the card. The list of computers says nothing about this choice, and must not
     * stand next to it.
     */
    data class OnlyVault(
        /** `fed-computer:` and 32 digits. This isn't a machine id. */
        val vault: String,
    ) : Reach

    /** On the computer that has sent the card. */
    data object ThisComputer : Reach

    /** An automation with both: its permissions on their computers, its requests only at [Install.vault]. */
    data object EachPart : Reach
}
