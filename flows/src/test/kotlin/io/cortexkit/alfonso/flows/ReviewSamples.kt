package io.cortexkit.alfonso.flows

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.Offer
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.HeldAutomation
import io.cortexkit.alfonso.bridge.features.ReviewAction
import io.cortexkit.alfonso.bridge.features.ReviewButton
import io.cortexkit.alfonso.bridge.features.ReviewCard
import io.cortexkit.alfonso.bridge.features.ReviewDetail
import io.cortexkit.alfonso.bridge.features.ReviewLink
import io.cortexkit.alfonso.bridge.features.ReviewNotice
import io.cortexkit.alfonso.bridge.features.ReviewNoticeKind
import io.cortexkit.alfonso.bridge.features.ReviewPage
import io.cortexkit.alfonso.bridge.features.ReviewReminder
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm

// A computer that was brought back, as the core tells it. The sentences are the English ones of `restore-words` in alfonso-rules.

internal fun line(vararg pieces: Piece) = Sentence(Language.English, pieces.asList())
internal fun line(words: String) = line(Piece.Words(words))
private val itsName = Piece.Name("studio", Of.Computer, null)

internal const val SEEN = 41L
internal val offSince = line(Piece.Words("Off since "), itsName, Piece.Words(" was brought back"))

internal fun buttons(count: Long) = if (count == 0L) listOf(ReviewButton(line("Done"), ReviewAction.KeepOff)) else listOf(
    ReviewButton(line(Piece.Words("Switch "), Piece.Count(count), Piece.Words(" back on")), ReviewAction.SwitchBackOn), ReviewButton(line("Keep all off"), ReviewAction.KeepOff),
)

internal fun waiting(count: Long = 5, missed: Long = 3, detail: ReviewDetail? = null) = ReviewCard(
    line(itsName, Piece.Words(" was brought back")),
    line(if (count == 0L) "There are no automations to switch back on." else "Its automations are off. Choose whether to switch them back on."),
    ReviewLink(line("Automations that can go on"), count), ReviewLink(line("Reminders to check"), missed), true, buttons(count), true, null,
    line("If you switch them back on, they resume from now. Missed runs aren’t repeated. You can also switch them on one at a time later.").takeIf { count > 0 }, detail,
)

internal fun attention(words: String, causes: List<Trouble> = emptyList(), checkAgain: Boolean = false) =
    ReviewNotice(ReviewNoticeKind.Attention, line(words), causes, if (checkAgain) line("Check again") else null)

internal val changed = attention("This has changed since you looked. Check it again.")
internal val underWay = ReviewNotice(ReviewNoticeKind.UnderWay, line("Checking your choice."), emptyList(), null)

internal fun cause(says: String, help: String? = null) = Trouble(
    says = line(says), short = null, help = help?.let { line(it) }, doubt = null, reason = null, command = null, link = null, quotes = emptyList(), step = null, canTryAgain = false, code = null,
    details = null, computer = "studio",
)

internal val stopped = Offer(pause = false, resume = false, uninstall = true)
private fun off(id: String, name: String, whom: String, does: String) = flow(id, named(name), Standing.Paused(null), whom, does = does, offer = stopped, on = studio)
internal val offIssues = off("github-watch_2", "The sign shop’s issues", "Moss", "Wakes Moss when an issue is opened in sign-shop.")
internal val canGoOn = listOf("Juniper", "Harbour", "Moss").mapIndexed { at, whom -> off("board_$at", "Tidy $whom’s board", whom, "Keeps forgotten work and dates in order.") } +
    off("github-watch_1", "harbour-walk #14", "Juniper", "Wakes Juniper when somebody comments on the pull request or its checks end.") + offIssues

internal fun canGoOn(rows: List<Card> = canGoOn) = ReviewDetail.CanGoOn(
    line("Can go on"), line(Piece.Words("Off since "), itsName, Piece.Words(" was brought back. They go on from now when you switch them back on.")), rows, incomplete = null,
)

private const val TODAY_AT_SIX = AT + 3 * HOUR + 54 * MINUTE
private fun due(whom: String, at: Long, text: String, outcome: String) = ReviewReminder(
    FonsoId(whom), line(Piece.Words("Reminder for "), Piece.Name(whom, Of.Fonso, whom), Piece.Words(" · "), Piece.Time(at, TimeForm.Moment)),
    line(Piece.Words("“"), Piece.Quote(text, null), Piece.Words("”")), line(outcome),
)
private const val NO_START = "The backup shows no start. The old computer may have sent it later."
internal val due = listOf(
    due("Juniper", TODAY_AT_SIX - DAY, "Ask the printer whether the handout is ready.", NO_START), due("Harbour", TODAY_AT_SIX - 10 * HOUR - 30 * MINUTE, "Check the wind before the walk.", NO_START),
    due("Tally", TODAY_AT_SIX - 9 * HOUR, "Close the books of December.", "It started, but the backup has no result. You may already have received it."),
)
internal val unreadable = ReviewReminder(null, null, null, line("The backup doesn’t tell us what happened to this reminder."))

internal fun toCheck(rows: List<ReviewReminder> = due, isReading: Boolean = false, canReadMore: Boolean = false, isWhole: Boolean = true) = ReviewDetail.Reminders(
    line("Reminders to check"), line(Piece.Words("They were due before "), itsName, Piece.Words(" was brought back. They don’t come again by themselves.")), rows, isReading, canReadMore,
    line("This list isn’t complete.").takeIf { !isWhole && !isReading },
)

internal fun held(card: Card, isOnCard: Boolean = true, causes: List<Trouble> = emptyList()) = HeldAutomation(card.key, offSince, causes, isOnCard)

/** The page after studio was brought back. The ones that wait are in no row, because the card speaks of them. */
internal fun broughtBack(card: ReviewCard? = waiting(), notice: ReviewNotice? = null, on: AutomationsPage = few) =
    on.copy(reviews = listOf(ReviewPage(studio, SEEN, notice, card)), held = canGoOn.map { held(it) })
