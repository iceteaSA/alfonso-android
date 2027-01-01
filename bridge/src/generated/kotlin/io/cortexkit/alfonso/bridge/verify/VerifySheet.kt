// Made by rust/phone-mirror from rust/phone-verify/src/sheet.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.verify

import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.approval.Paragraph
import io.cortexkit.alfonso.bridge.approvalwords.Heading

/**
 * One sheet. The original question never changes: another question is another sheet, with another number. A screen only
 * gives it back, and never makes one up.
 */
@JvmInline
value class SheetId internal constructor(val number: Long)

/** "Verify it's you", as it stands now. */
data class Sheet(
    /** Its number. Each touch names it. */
    val id: SheetId,
    /**
     * The computer that asks, by its public key. The name beside it is this phone's own, never one from the request.
     */
    val computer: String,
    /** The part of the computer that asks, on one line. `null` if that can't be read. */
    val askedBy: String?,
    /** What it asks. */
    val asks: Asks,
    /** Who can answer, for the line at the foot. */
    val scope: Scope,
    /**
     * When it ends, on the steady clock. `null` if a clock is wrong: then no time is shown, and the computer decides.
     */
    val endsAt: Long?,
    /** How far it is. */
    val stage: Stage,
    /** Why an approval from this phone wouldn't count on this computer. */
    val keyNote: Heading?,
    /** "Approve". */
    val approve: Approve,
    /** "Decline". */
    val decline: Decline,
    /** The button that leads out without an answer. `null`: there's no button. */
    val close: Close?,
    /** What going back does now. */
    val back: Back,
    /** What has gone wrong last. */
    val failure: Failure?,
    /** No touch counts before this moment on the steady clock, going back included. */
    val worksFrom: Long,
)

/**
 * What a request asks.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Asks {
    /** A text, word for word. It's to be shown whole, however long it is. */
    data class Text(val list: List<Paragraph>) : Asks {
        override fun toString() = "Text(..)"
    }

    /** The same question reworded for the person, with the language and pieces for display only. */
    data class Words(val list: List<io.cortexkit.alfonso.bridge.cardwords.Paragraph>) : Asks {
        override fun toString() = "Words(..)"
    }

    /** A review. */
    data class Review(val review: io.cortexkit.alfonso.bridge.verify.Review) : Asks {
        override fun toString() = "Review(..)"
    }

    /** "This phone can't show this request. Approve it on studio." */
    data object CannotBeShown : Asks
}

/**
 * A full review of what would change.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Review(
    /** Who has opened it. */
    val openedBy: String,
    /** The title. */
    val title: String,
    /** Its parts, in their order. */
    val sections: List<Section>,
    /** "3FA-91C". The computer shows the same. */
    val checkCode: String,
) {
    override fun toString() = "Review(..)"
}

/**
 * One part of a review.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Section(
    /** Its heading. */
    val heading: String,
    /** What stands below it. It can be nothing. */
    val entries: List<Entry>,
) {
    override fun toString() = "Section(..)"
}

/**
 * One entry of a review.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Entry(
    /** What it's about. */
    val label: String,
    /** More about it. */
    val detail: String?,
) {
    override fun toString() = "Entry(..)"
}

/** Who can answer. */
enum class Scope {
    /** "Only this phone can answer this request." */
    ThisDevice,

    /** "Declining ends the request on all devices. Closing it here leaves it open on the others." */
    AllDevices,
}

/** How far a sheet is. */
enum class Stage {
    /** The person can answer. */
    Open,

    /** "Connecting…". It isn't certain that the computer still asks. */
    Connecting,

    /** Android's check is open. */
    Checking,

    /** "Approving…" */
    Approving,

    /** "Declining…" */
    Declining,

    /** Its time is over, and the computer's last word is waited for. */
    Over,
}

/** The button "Approve". */
sealed interface Approve {
    /** It works. */
    data object Works : Approve

    /** It stands there and doesn't work now. The stage says why, or Android's check is open for something else. */
    data object Waits : Approve

    /** "Getting this phone ready…" */
    data object GettingReady : Approve

    /** "Scroll to the end to approve." */
    data object ReadFirst : Approve

    /**
     * This phone can't sign, for this reason. The words are those of the approvals that are answered with a signature.
     */
    data class NotHere(val why: io.cortexkit.alfonso.bridge.approval.NotHere) : Approve

    /** There's no such button. */
    data object Not : Approve
}

/** The button "Decline". It works without a key and without a check. */
enum class Decline {
    /** It works. */
    Works,

    /** It stands there and doesn't work now. */
    Waits,

    /** There's no such button. */
    Not,
}

/** The button that leads out. It sends nothing, and it stops an answer from being sent again. */
enum class Close {
    /** "Close without answering". */
    WithoutAnswering,

    /** "Close", with "Your answer may have arrived. Closing won't cancel it." */
    AnswerMayHaveArrived,
}

/** What going back does. */
enum class Back {
    /** The same as "Decline". */
    Declines,

    /** It closes the sheet and sends nothing. */
    Closes,

    /** It belongs to Android's check. */
    IsTheChecks,
}

/** What has gone wrong. */
sealed interface Failure {
    /** "Verifying it's you didn't complete." */
    data object NotVerified : Failure

    /** Android can't check the person, for this reason. */
    data class CheckNotPossible(val why: NoCheck) : Failure

    /** "This phone couldn't check this request, so it sent nothing." */
    data object CouldNotCheckRequest : Failure

    /** The signature isn't one of these bytes, or the key has changed meanwhile. Nothing was sent. */
    data object NothingSent : Failure

    /** The answer hasn't got through yet, and goes on trying. */
    data object NotThroughYet : Failure

    /** "studio couldn't check this phone's answer." */
    data object BadStatement : Failure

    /** The computer has refused the answer, with this code. */
    data class Refused(val text: String) : Failure
}
