// Made by rust/phone-mirror from rust/phone-core/src/adding/said.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.addcomputerpage.Ground
import io.cortexkit.alfonso.bridge.addcomputerpage.Look
import io.cortexkit.alfonso.bridge.addcomputerpage.PageWords
import io.cortexkit.alfonso.bridge.addcomputerpage.Press
import io.cortexkit.alfonso.bridge.addcomputerpage.RowKey
import io.cortexkit.alfonso.bridge.addcomputerpage.Says
import io.cortexkit.alfonso.bridge.addcomputerpage.Title
import io.cortexkit.alfonso.bridge.join.Secret

/** The service's offer and the sheet over the regular screen. */
data class AddingFacts(
    /** The phone can start adding with one code. Otherwise use the existing pairing actions. */
    val offered: Boolean,
    /** The sheet to show, if the person opened it and hasn't closed it. */
    val page: AddingPage?,
    /** A removal that continues while its sheet is closed. */
    val pendingRemoval: PendingAddRemoval?,
    /**
     * Additions that the person wants taken back and whose card is closed: rows of their own, one for each. They don't
     * keep anybody from adding another computer.
     */
    val wantedRemovals: List<PendingAddRemoval>,
    /** Paired computers that joined through this phone's addition but have not connected to it yet. */
    val pressContinue: List<ComputerKey>,
    /** The subtitle for a computer in `press_continue`, in this app's language. */
    val pressContinueWords: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** How a computer shows its code, for the page from which the sheet opens. Only while `offered` is true. */
    val before: BeforeAdding?,
)

/** What the setup page says above the button that opens the sheet. */
data class BeforeAdding(
    /** Where the code comes from. */
    val text: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** The page on the other computer, as `text` names it. */
    val computers: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** The button on that page, as `text` names it. */
    val addPhone: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** The button that opens the sheet. */
    val button: io.cortexkit.alfonso.bridge.sentences.Sentence,
)

/**
 * A separate entry from the paired computers, for reopening a removal in progress.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PendingAddRemoval(
    /** The addition to open on tap. */
    val life: Long,
    /** A pending removal replaces a paired row for the same key, if any. */
    val computer: ComputerKey,
    /** The name of the computer being taken back. */
    val name: String,
    /** What the removal sheet says right now. */
    val words: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** Ask for the person's decision when they enter the computers list. */
    val reopenOnEntry: Boolean,
) {
    override fun toString() = "PendingAddRemoval(..)"
}

/**
 * The complete sheet. A screen can redraw it without retaining input from the scanner or field.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AddingPage(
    /** The identifier for this addition. Give it back with each input for this sheet. */
    val life: Long,
    /** Which question or outcome stands on the card. */
    val kind: Title,
    /** Whether the card is a warning. */
    val ground: Ground,
    /** The scanner or the field for digits, when either should be drawn. */
    val field: io.cortexkit.alfonso.bridge.addcomputerpage.Field?,
    /** All the words, drawn in order from the card to the buttons. */
    val words: PageWords,
    /** Alternate words for measuring only, while the question is open. Never read aloud or log these words. */
    val later: PageWords?,
    /** The mark of each row, in the same order as the rows in `words`. */
    val marks: List<AddingMark>,
    /** The first button. */
    val main: AddingButton?,
    /** The second button. */
    val second: AddingButton?,
    /** The core opens the system's check over this sheet only after [OnAdding.Shown] has said that it was drawn. */
    val waitsToBeDrawn: Boolean,
) {
    override fun toString() = "AddingPage(..)"
}

/** The status of one row, for drawing it alongside its words. */
data class AddingMark(
    /** The matching row's key in the sheet's words. */
    val key: RowKey,
    /** The row's status, if any. */
    val status: Says?,
)

/** How a button looks and what to return when it's pressed. */
data class AddingButton(
    /** The control from the current page; an earlier control doesn't count. */
    val number: Long,
    /** Which control this is, including the Continue button that submits digits. */
    val press: Press,
    /** The button's treatment. */
    val look: Look,
    /** Whether it can be pressed. For Continue, the field also needs a complete code. */
    val works: Boolean,
    /** The system's person check follows the press. */
    val checks: Boolean,
)

/** Inputs for the sheet. No input is saved or given to another core. */
sealed interface OnAdding {
    /** Open the sheet, with or without a camera. */
    data class Open(
        /** Whether a camera that can read a code exists on the device. */
        val camera: Boolean,
        /** Localized Android names for ISO two-letter country codes. */
        val countries: List<Country>,
    ) : OnAdding

    /**
     * Open the card of a computer that was added on another device, from its row in the bell, or reopen a removal from
     * its entry in the computers list.
     */
    data class OpenPending(
        /** The addition that put the row there. */
        val life: Long,
    ) : OnAdding

    /** The removal sheet is on screen and can explain a system check. */
    data class Shown(
        /** The addition whose sheet has been drawn. */
        val life: Long,
        /** False when another surface prevented drawing the removal sheet. */
        val removalDrawn: Boolean,
    ) : OnAdding

    /** Give the core a scan or pasted scanner text. The core picks which kind of code it is. */
    data class Scanned(
        /** The addition that opened the scanner. */
        val life: Long,
        /** The text, which must not be stored or logged. */
        val text: Secret,
    ) : OnAdding

    /** Submit the typed digits, not individual edits. */
    data class Typed(
        /** The addition that opened the digits field. */
        val life: Long,
        /** The digits, which must not be stored or logged. */
        val text: Secret,
    ) : OnAdding

    /** The system has answered about permission to use the camera. */
    data class Camera(
        /** The addition that asked for the camera. */
        val life: Long,
        /** Whether the camera can be used. */
        val allowed: Boolean,
    ) : OnAdding

    /** Press a displayed button other than Continue. */
    data class Press(
        /** The addition that showed the button. */
        val life: Long,
        /** The button's number. */
        val button: Long,
    ) : OnAdding

    /** The person closed the sheet. */
    data class Close(
        /** The addition that showed the sheet. */
        val life: Long,
    ) : OnAdding
}

/** A localized country name from Android, held only while the sheet is shown. */
data class Country(
    /** Two uppercase ISO letters. */
    val code: String,
    /** The country as Android writes it in the app's language. */
    val name: String,
)

/**
 * The words for the addition's system prompt, with or without a signature. A name chosen at the other computer is
 * allowed only as a quoted name in this title. It must not be able to pose as an instruction from this app.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AddingPrompt(
    /** The question the person answered on the sheet, including the quoted name. */
    val title: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** The fixed sentence about another network, if needed. No city or country. */
    val line: io.cortexkit.alfonso.bridge.sentences.Sentence?,
) {
    override fun toString() = "AddingPrompt(..)"
}
