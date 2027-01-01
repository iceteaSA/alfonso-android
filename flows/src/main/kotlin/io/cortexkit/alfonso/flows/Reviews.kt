package io.cortexkit.alfonso.flows

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.saveable.Saver
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.More
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.HeldAutomation
import io.cortexkit.alfonso.bridge.features.OnAutomations
import io.cortexkit.alfonso.bridge.features.ReviewAction
import io.cortexkit.alfonso.bridge.features.ReviewCard
import io.cortexkit.alfonso.bridge.features.ReviewDetail
import io.cortexkit.alfonso.bridge.features.ReviewLink
import io.cortexkit.alfonso.bridge.features.ReviewNotice
import io.cortexkit.alfonso.bridge.features.ReviewNoticeKind
import io.cortexkit.alfonso.bridge.features.ReviewPage
import io.cortexkit.alfonso.bridge.features.ReviewReminder
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.ComesLater
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Found
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignedNote
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Standing
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.ThingCard
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence as OurSentence
import io.cortexkit.alfonso.words.then

// After a computer was brought back, its automations are off until the person has looked at them: the card above the list, and the two pages behind it.

/** Close the detail when the computer’s current review page no longer contains it. */
@Immutable
internal data class OpenReview(val computer: ComputerKey, val place: ReviewAction) {
    /** A different computer's detail must not fill this page while the requested one loads. */
    fun on(page: AutomationsPage?): ReviewDetail? = page?.reviews?.find { it.computer == computer }?.card?.detail?.takeIf {
        when (it) {
            is ReviewDetail.CanGoOn -> place == ReviewAction.CanGoOn
            is ReviewDetail.Reminders -> place == ReviewAction.Reminders
        }
    }
}

internal val OpenReviewSaver = Saver<OpenReview?, List<String>>(
    save = { open -> open?.let { listOf(it.computer.text, it.place.name) } },
    restore = { OpenReview(ComputerKey(it[0]), ReviewAction.valueOf(it[1])) },
)

/** A press on the review that this page shows. A review that no computer has answered about yet takes none. */
internal fun ReviewPage.presses(action: ReviewAction, does: (OnAutomations) -> Unit) {
    seen?.let { does(OnAutomations.Review(computer, it, action)) }
}

private val ReviewPage.isDrawn get() = card != null || notice != null

/** The place of a computer's card in the list, below the search. Null when it has none. */
internal fun AutomationsPage.placeOfReview(of: ComputerKey): Int? = reviews.filter { it.isDrawn }.indexOfFirst { it.computer == of }.takeIf { it >= 0 }

/** One card for each computer. It stands there whatever is searched for. */
internal fun PageScope.reviews(page: AutomationsPage, actions: TroubleActions?, does: (OnAutomations) -> Unit, opens: (OpenReview) -> Unit) {
    for (review in page.reviews) if (review.isDrawn) item("review ${review.computer.text}", "review") {
        val presses = { action: ReviewAction -> review.presses(action, does) }
        val card = review.card
        if (card != null) WaitingReview(card, review.notice, actions, presses) {
            opens(OpenReview(review.computer, it))
            presses(it)
        } else review.notice?.let { NoticeAlone(it, actions, presses) }
    }
}

@Composable
private fun WaitingReview(card: ReviewCard, notice: ReviewNotice?, actions: TroubleActions?, presses: (ReviewAction) -> Unit, opens: (ReviewAction) -> Unit) = RowsCard {
    Column(Modifier.fillMaxWidth().padding(top = 14.dp)) {
        Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp), Arrangement.spacedBy(3.dp)) {
            Column(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(say(card.heading), Letters.Large) }
            card.intro?.let { Paragraph(say(it)) }
        }
        // Keep the live region present so TalkBack announces each new notice.
        Column(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) { if (notice != null && notice.kind != ReviewNoticeKind.UnderWay) Attention(notice, null, actions, presses) }
    }
    Leads(card.canGoOn, card.canOpen) { opens(ReviewAction.CanGoOn) }
    Leads(card.reminders, card.canOpen) { opens(ReviewAction.Reminders) }
    if (card.buttons.isNotEmpty()) Column(Modifier.fillMaxWidth().padding(top = 16.dp)) {
        card.buttons.forEachIndexed { at, button ->
            val press = if (card.sending == button.action) Press.UnderWay else if (card.canPress) Press.Yes else Press.Not()
            MainButton(say(button.label), { presses(button.action) }, press, if (at == 0) ButtonLook.Dark else ButtonLook.Plain)
        }
        // Below the buttons, because nothing may move them while the choice is on its way.
        Column(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) { if (notice?.kind == ReviewNoticeKind.UnderWay) Below(say(notice.text)) }
        card.advice?.let { Below(say(it)) }
    }
}

@Composable
private fun Below(words: Words) = Column(Modifier.padding(start = 24.dp, end = 24.dp, bottom = 14.dp)) { Paragraph(words, Letters.Small, isCentered = true) }

@Composable
private fun Leads(link: ReviewLink, canOpen: Boolean, opens: () -> Unit) {
    // With none of them there's nothing to look at.
    if (link.count > 0) Row(say(link.label), end = End.Value(own(link.count.toString())) + End.Arrow, onTap = opens, press = if (canOpen) Press.Yes else Press.Not())
}

@Composable
private fun NoticeAlone(notice: ReviewNotice, actions: TroubleActions?, presses: (ReviewAction) -> Unit) = Column(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) {
    when (notice.kind) {
        ReviewNoticeKind.UnderWay -> SignedNote(Sign.Clock, say(notice.text))
        ReviewNoticeKind.Recorded -> SignedNote(Sign.Good, say(notice.text))
        ReviewNoticeKind.Attention -> Attention(notice, Sign.Warning, actions, presses)
    }
}

@Composable
private fun Attention(notice: ReviewNotice, sign: Sign?, actions: TroubleActions?, presses: (ReviewAction) -> Unit) = Wash(null, sign) {
    Paragraph(say(notice.text), Letters.RowName)
    for (cause in notice.causes) TroubleLines(cause, actions, inCard = true)
    notice.checkAgain?.let { SmallButton(say(it), { presses(ReviewAction.Check) }) }
}

/** A page behind the card. It lies over the list, which keeps its search and its place. */
@Composable
internal fun ReviewDetailScreen(open: OpenReview, detail: ReviewDetail, names: Names, does: (OnAutomations) -> Unit, presses: (ReviewAction) -> Unit, onBack: () -> Unit) {
    BackHandler(onBack = onBack)
    val state = rememberPage(open)
    when (detail) {
        is ReviewDetail.CanGoOn -> Page(say(detail.title), onBack, say(R.string.page_back), state = state) {
            intro(detail.intro)
            for (card in detail.rows) item("flow ${card.key.id}", "flow") {
                OneFlow(card, names, off(card, names)) { does(OnAutomations.OpenSheet(card.key)) }
            }
            detail.incomplete?.let { item("incomplete") { Note(say(it)) } }
        }
        is ReviewDetail.Reminders -> Page(say(detail.title), onBack, say(R.string.page_back), state = state) {
            intro(detail.intro)
            // Two that are the same are two reminders, so a place is all that tells them apart.
            items(detail.rows.size, { "reminder $it" }, "reminder") { OneReminder(detail.rows[it], names) }
            detail.incomplete?.let { item("incomplete") { Note(say(it)) } }
            val more = { presses(ReviewAction.MoreReminders) }
            if (detail.isReading) item("more") { if (detail.rows.isEmpty()) ComesLater() else names.words.more(More.OnItsWay)?.let { MainButton(say(it), {}, Press.UnderWay, ButtonLook.Plain) } }
            else if (detail.canReadMore) item("more") {
                val words = if (detail.rows.isEmpty()) say(R.string.try_again) else names.words.more(More.Yes)?.let { say(it) }
                if (words != null) MainButton(words, more, look = ButtonLook.Plain)
            }
        }
    }
}

private fun PageScope.intro(words: Sentence) = item("intro") { Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) { Paragraph(say(words)) } }

@Composable
private fun OneReminder(reminder: ReviewReminder, names: Names) {
    val outcome = say(reminder.outcome)
    val heading = reminder.heading?.let { say(it) }
    val fonso = reminder.fonso
    ThingCard(
        // One that can't be read has nothing else to say.
        Found(heading ?: outcome), null, if (fonso == null) Start.AnIcon("alarm-clock") else Start.AFace(names.face(fonso), FaceSize.Small), words = reminder.text?.let { Found(say(it)) },
        standing = if (heading == null) null else Standing(Stands.Waits, outcome),
    )
}

/** The introduction explains why these automations are off, so each row only names who it reaches. */
@Composable
private fun off(card: Card, names: Names): Words = say(off.then(names.words.reachesLine(card.reaches)))

internal val off = OurSentence(R.string.set_off, null, emptyList())

/** Link to the review instead of Resume. A separate reason can keep this automation off even after the review. */
@Composable
internal fun HeldHere(held: HeldAutomation, actions: TroubleActions?, leads: () -> Unit) {
    if (held.causes.isNotEmpty()) Wash(null, Sign.Warning) { for (cause in held.causes) TroubleLines(cause, actions, inCard = true) }
    RowsCard { Row(say(held.label), end = End.Arrow, onTap = leads) }
}
