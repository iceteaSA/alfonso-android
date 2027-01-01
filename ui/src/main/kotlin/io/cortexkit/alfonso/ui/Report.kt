package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.saveable.LocalSaveableStateRegistry
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.R

/** What is wrong with something that a Fonso wrote, in the order in which the form has them. */
enum class ReportReason(internal val words: Int) {
    Sexual(R.string.report_sexual),
    Hate(R.string.report_hate),
    Violence(R.string.report_violence),
    Illegal(R.string.report_illegal),
    Deceptive(R.string.report_deceptive),
    Other(R.string.report_other),
}

/** How it stands with a report. Everything but [Sent] leaves the form as it was filled in. */
enum class ReportStands(internal val words: Int?) {
    ToFillIn(null),
    UnderWay(null),
    Sent(R.string.report_sent),
    Failed(R.string.report_failed),

    /** The service is busy. */
    Later(R.string.report_later),

    /** This person has sent as many as one can on one day. */
    Limited(R.string.report_limited),

    /** The app shows invented Fonsos, and nothing of it goes anywhere. */
    InDemo(R.string.report_in_demo),
}

/** A note has no more letters than this, counted in code points as the service does. */
const val LONGEST_REPORT_NOTE = 1_000

private fun Int.allowedInReport() = this == 9 || this == 10 || this == 13 ||
    (!Character.isISOControl(this) && this !in 0xD800..0xDFFF)

/** Remove characters the service refuses before counting or displaying the selection, never just when sending. */
fun String.reportText(limit: Int): String = buildString(minOf(length, limit)) {
    var left = limit
    var index = 0
    while (index < this@reportText.length && left > 0) {
        val point = this@reportText.codePointAt(index)
        if (point.allowedInReport()) {
            appendCodePoint(point)
            left--
        }
        index += Character.charCount(point)
    }
}

private val reportNote = InputTransformation {
    // Work backwards so deletions leave earlier offsets intact and the cursor stays with the edit.
    var end = length
    while (end > 0) {
        val point = Character.codePointBefore(asCharSequence(), end)
        val start = end - Character.charCount(point)
        if (!point.allowedInReport()) replace(start, end, "")
        end = start
    }
    keepsTo(LONGEST_REPORT_NOTE)
}

/**
 * The form in which a person tells CortexKit about something that a Fonso wrote, and the thanks once it's there.
 *
 * It keeps nothing itself, and Android's saved state gets nothing of it, because that can end in a file. Whoever has [reason] and [note] has to hold them
 * in memory for as long as the form is open.
 *
 * @param reported all that is sent of the Fonso's words, letter for letter.
 * @param onSend can't be pressed without a [reason], nor while the report is [ReportStands.UnderWay].
 * @param onClose hears only of a close that is meant: the form asks first when something was chosen or written, and stays while the report is under way.
 */
@Composable
fun ReportSheet(
    reported: String, reason: ReportReason?, note: String, stands: ReportStands, onReason: (ReportReason) -> Unit, onNote: (String) -> Unit, onSend: () -> Unit, onClose: () -> Unit,
) {
    val isSent = stands == ReportStands.Sent
    val isUnderWay = stands == ReportStands.UnderWay
    val title = say(if (isSent) R.string.report_thanks else R.string.report_title)
    val question = say(R.string.report_question)
    val still = if (isUnderWay) Press.UnderWay else Press.Yes
    Sheet(
        onClose, title, isHeld = isUnderWay, isFull = !isSent, state = rememberSheet(isSent), isUnkept = { !isSent && (reason != null || note.isNotEmpty()) },
        top = { close ->
            SheetTop(
                title, { Button44(say(if (isSent) R.string.page_close else R.string.cancel), close, if (isUnderWay) Press.Not() else Press.Yes) },
                if (isSent) null else ({ Button44(say(R.string.report_send), onSend, if (reason == null) Press.Not(question, isSaidElsewhere = true) else still, ButtonLook.Dark) }),
            )
        },
        foot = if (isSent) null else ({ HowItWent(stands) }),
    ) {
        if (isSent) Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 24.dp).semantics { liveRegion = LiveRegionMode.Polite }) {
            Text(say(R.string.report_sent), TextLook.body, colors.ink)
        } else {
            Reported(own(reported))
            Text(question, TextLook.cardTitle, colors.ink, Modifier.padding(start = 22.dp, end = 22.dp, top = 18.dp, bottom = 9.dp).semantics { heading() })
            RowsCard {
                for (one in ReportReason.entries) Row(
                    say(one.words), start = Start.AChoice(one == reason, tone = Tone.Ink), onTap = { onReason(one) }, press = if (isUnderWay) Press.Not() else Press.Yes, titleLetters = Letters.Body,
                )
            }
            CompositionLocalProvider(LocalSaveableStateRegistry provides null) {
                val more = say(R.string.report_more)
                Field(more, note, onNote, hint = more, isLong = true, press = still, isKept = true, showsLabel = false, input = reportNote)
            }
            Text(say(R.string.report_leaves), TextLook.toolDetail, colors.soft, Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp))
        }
    }
}

/** All of the words, however many they are. */
@Composable
private fun Reported(words: Words) {
    val soft = colors.soft
    Box(
        Modifier.padding(horizontal = 16.dp).fillMaxWidth().drawBehind {
            val wide = 2.dp.toPx()
            drawRoundRect(soft, Offset(if (layoutDirection == LayoutDirection.Rtl) size.width - wide else 0f, 0f), Size(wide, size.height), CornerRadius(wide / 2))
        }.padding(start = 14.dp),
    ) { Text(words, TextLook.sheetWords, soft, Modifier.across(words)) }
}

/** Why the report wasn't sent. It stands below what scrolls, so that nobody has to look for it. */
@Composable
private fun HowItWent(stands: ReportStands) {
    val words = stands.words ?: return
    Text(
        say(words), TextLook.sheetWords, if (stands == ReportStands.InDemo) colors.ink else colors.brick,
        Modifier.padding(start = 22.dp, end = 22.dp, top = 10.dp, bottom = 10.dp).semantics { liveRegion = LiveRegionMode.Polite },
    )
}
