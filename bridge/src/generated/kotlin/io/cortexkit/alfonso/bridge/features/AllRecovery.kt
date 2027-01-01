// Made by rust/phone-mirror from rust/phone-all/src/recovery.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.recovery.OpeningPage
import io.cortexkit.alfonso.bridge.recovery.PageId

/** What the page is opened for. */
sealed interface OpenRecovery {
    /** A computer asks for a recovery file, or has asked, and the file isn't saved yet. */
    data class Card(
        /** The computer. */
        val computer: ComputerKey,
        /** Its card there. */
        val card: String,
    ) : OpenRecovery

    /** "Vault recovery" in Settings: what isn't saved yet, and opening a file. */
    data object File : OpenRecovery
}

/** What the person does on the page. */
sealed interface OnRecovery {
    /**
     * A touch on the page of a card, which has this number. **Also the cross and going back are such a touch:** the
     * page may have to ask first, and it ends by itself when it's over.
     */
    data class Touch(val page: PageId, val touch: io.cortexkit.alfonso.bridge.recovery.Touch) : OnRecovery

    /** "Open a recovery file", or "Open another file". */
    data object Choose : OnRecovery

    /** "Done", or going back from the words. The page before them is there again. */
    data object Back : OnRecovery
}

/** All that the page shows. */
sealed interface RecoveryPage {
    /** The page of a card. */
    data class Card(val cardPage: CardPage) : RecoveryPage

    /** "Vault recovery", or the words. */
    data class File(val filePage: FilePage) : RecoveryPage
}

/** The page of a card. */
data class CardPage(
    /** The computer that asks. */
    val computer: ComputerKey,
    /** What the person calls it. `null` when it isn't paired any more. */
    val name: ComputerName?,
    /** Its card there. */
    val card: String,
    /** How it stands. */
    val now: CardNow,
)

/** How a card stands. */
sealed interface CardNow {
    /** It's being read. */
    data object Reading : CardNow

    /** It couldn't be read, or its computer isn't there. It's tried again by itself. */
    data object NotRead : CardNow

    /** The computer doesn't have it any more, or isn't paired any more. */
    data object NoLongerOpen : CardNow

    /** It's here. */
    data class Is(val making: MakingNow) : CardNow
}

/** Making the file, with what the screen would otherwise have to work out. */
data class MakingNow(
    /** How far it is. */
    val page: io.cortexkit.alfonso.bridge.recovery.Page,
    /** "3f9c a1d2", the recovery key as the computer shows it. `null` when the card can't be read. */
    val shortKey: String?,
    /** "CortexKit recovery 3f9ca1d2", what the password manager calls a passkey for this key. */
    val passkey: String?,
    /** The vault has refused and named another computer that can do something about it, and that one is paired. */
    val remedy: ComputerName?,
    /** Why the file couldn't be made, when the vault sent a known cause in place of a general refusal. */
    val explanation: Trouble?,
)

/** "Vault recovery". */
data class FilePage(
    /** Opening a file, up to the words. **The screen lets go of the words with the next page.** */
    val opening: OpeningPage,
    /** What isn't saved yet. Each one leads to its card's page. */
    val unfinished: List<UnfinishedFile>,
)

/** A file that isn't saved yet. */
data class UnfinishedFile(
    /** The computer that has asked for it. */
    val computer: ComputerKey,
    /** What the person calls it. `null` when it isn't paired any more. */
    val name: ComputerName?,
    /** Its card there. */
    val card: String,
    /** When it was asked, as the time of day by that computer's clock. */
    val since: Long,
    /** The file is on this phone, and only has to be saved. Otherwise the vault hasn't given it yet. */
    val hasFile: Boolean,
    /** "3f9c a1d2". */
    val shortKey: String?,
)
