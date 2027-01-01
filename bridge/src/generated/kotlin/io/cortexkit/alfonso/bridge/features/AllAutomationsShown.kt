// Made by rust/phone-mirror from rust/phone-all/src/automations/shown.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.AutomationKey
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The review of one computer after its restore. */
data class ReviewPage(
    /** The computer that was brought back. */
    val computer: ComputerKey,
    /**
     * Goes back with every press. `null` while the computer hasn't answered on this page, and then nothing can be
     * pressed.
     */
    val seen: Long?,
    /** What became of a choice, or that the review has changed. It can stand without a card. */
    val notice: ReviewNotice?,
    /** The review that waits for a choice. */
    val card: ReviewCard?,
)

/** What a [ReviewNotice] is about. */
enum class ReviewNoticeKind {
    /** Nobody knows yet what the computer has recorded. */
    UnderWay,

    /** The computer has recorded a choice. It can be another one than the person made here. */
    Recorded,

    /** The person has to look again. */
    Attention,
}

/** One sentence about a review or a choice. */
data class ReviewNotice(
    /** What it's about. */
    val kind: ReviewNoticeKind,
    /** The sentence. */
    val text: Sentence,
    /** Why the computer refused the choice. */
    val causes: List<Trouble>,
    /** The words of the button for [ReviewAction.Check], where that can help. */
    val checkAgain: Sentence?,
)

/** The card above the list. */
data class ReviewCard(
    /** Which computer was brought back. */
    val heading: Sentence,
    /** How its automations stand. */
    val intro: Sentence?,
    /** Leads to the automations that can go on, with [ReviewAction.CanGoOn]. */
    val canGoOn: ReviewLink,
    /** Leads to the reminders, with [ReviewAction.Reminders]. */
    val reminders: ReviewLink,
    /** Whether the two links lead anywhere now. */
    val canOpen: Boolean,
    /**
     * The choices in their order, the first one the more likely. They stay where they are also while none can be
     * pressed.
     */
    val buttons: List<ReviewButton>,
    /** Whether any of the buttons can be pressed. */
    val canPress: Boolean,
    /** The button whose choice is on its way. */
    val sending: ReviewAction?,
    /** What the choices mean. */
    val advice: Sentence?,
    /** The page that the person has opened from here last. A replaced review has none. */
    val detail: ReviewDetail?,
)

/** A row that leads to a page of the review. */
data class ReviewLink(
    /** Its words. */
    val label: Sentence,
    /** The count reported by the computer, even when the phone has fewer rows. */
    val count: Long,
)

/** A choice for the whole review. */
data class ReviewButton(
    /** Its words. */
    val label: Sentence,
    /** What a press on it means. */
    val action: ReviewAction,
)

/** A page behind the card. */
sealed interface ReviewDetail {
    /** The automations that go on if the person switches them back on. */
    data class CanGoOn(
        /** The title of the page. */
        val title: Sentence,
        /** Why they are off. */
        val intro: Sentence,
        /** Those that this phone has in its list of the computer. */
        val rows: List<Card>,
        /** What the choice covers beyond the rows this phone can show. */
        val incomplete: Sentence?,
    ) : ReviewDetail

    /** Reminders that were due before the restore. */
    data class Reminders(
        /** The title of the page. */
        val title: Sentence,
        /** Why they are listed. */
        val intro: Sentence,
        /** In the order of the computer. Two that are the same are still two reminders. */
        val rows: List<ReviewReminder>,
        /** A part of them is being read. */
        val isReading: Boolean,
        /** There are more, and [ReviewAction.MoreReminders] reads them. After a failed reading, too. */
        val canReadMore: Boolean,
        /** Nothing is being read, and some are missing. */
        val incomplete: Sentence?,
    ) : ReviewDetail
}

/** One reminder, by what the backup says about it. */
data class ReviewReminder(
    /** Whom it was for, when that is known. */
    val fonso: FonsoId?,
    /** Whom and when. `null` for one that can't be read, which keeps its place. */
    val heading: Sentence?,
    /** Its text. */
    val text: Sentence?,
    /** What the backup says about its run. It never says whether the person got it. */
    val outcome: Sentence,
)

/** An automation that stays off until the review is over. An ordinary Resume isn't offered for it. */
data class HeldAutomation(
    /** Which one. */
    val key: AutomationKey,
    /** Why it's off. */
    val label: Sentence,
    /** Why it would stay off even if the others were switched back on. */
    val causes: List<Trouble>,
    /** The card of its computer is about the same review. Otherwise the review has to be read first. */
    val isOnCard: Boolean,
)
