package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

// The cards of what waits for the person, and of what they have answered. The bell has them, the page of a Fonso and its history. The
// functions `AskCard(row)` and the like in `ui/things` fill them from the core's rows.

/** A word at the foot of such a card: "Blocking". */
@Immutable
data class CardMark(val words: Words, val tone: Tone = Tone.Soft)

/**
 * An open ask of a Fonso, on amber paper. The whole card is one touch and one sentence.
 *
 * @param age how long it has waited: "12m".
 * @param by who asks, when it isn't the Fonso whose name stands above the card.
 * @param end what time does to it: "Goes ahead in 3h".
 * @param why it can't be opened. Then the card leads nowhere.
 * @param reviewNews a reply to the person's notes, a new document version, or both.
 */
@Composable
fun AskCard(
    question: Words, onTap: (() -> Unit)?, age: Words? = null, marks: List<CardMark> = emptyList(), by: Words? = null, end: Words? = null, why: Words? = null,
    margin: PaddingValues = WAIT_CARD_MARGIN, reviewNews: Words? = null,
) {
    val look = LocalLook.current
    Column(
        Modifier.padding(margin).fillMaxWidth()
            .cardBack(look, fill = look.colors.wash, line = look.colors.washLine).opens(onTap).padding(start = 14.dp, end = 14.dp, top = 13.dp, bottom = 12.dp),
        Arrangement.spacedBy(5.dp),
    ) {
        if (by != null) Text(by, TextLook.meta, look.colors.soft)
        Text(question, TextLook.questionInList, look.colors.ink, Modifier.across(question))
        if (reviewNews != null) Text(reviewNews, TextLook.toolDetail, look.colors.amber, Modifier.across(reviewNews))
        if (why != null) Text(why, TextLook.toolDetail, look.colors.soft)
        Foot(marks, end, age, onTap != null)
    }
}

/**
 * An approval, on white paper with a stripe. It always names its computer, because whoever allows something has to see where.
 *
 * @param by who asks, and on which computer: "Tally · home-pc".
 * @param end when it ends: "Expires in 9 min".
 * @param sign another one than the shield, for something that isn't an approval of a Fonso.
 * @param shortWhy stands in the place of [why] where that is too long for one line.
 */
@Composable
fun ApprovalCard(
    by: Words?, question: Words, onTap: (() -> Unit)?, end: Words? = null, age: Words? = null, marks: List<CardMark> = emptyList(), why: Words? = null, sign: Sign = Sign.Shield,
    margin: PaddingValues = WAIT_CARD_MARGIN, shortWhy: Words? = null,
) {
    val look = LocalLook.current
    Row(
        Modifier.padding(margin).fillMaxWidth()
            .cardBack(look, line = look.colors.washLine).stripe(look).opens(onTap).padding(start = 18.dp, end = 14.dp, top = 13.dp, bottom = 12.dp),
    ) {
        Drawn(sign, 21.dp, look.colors.amber, Modifier.padding(top = 1.dp))
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f), Arrangement.spacedBy(5.dp)) {
            if (by != null) Text(by, TextLook.meta, look.colors.soft)
            Text(question, TextLook.questionInList, look.colors.ink, Modifier.across(question))
            if (why != null && shortWhy != null) InOneLine(why, shortWhy) else if (why != null) Text(why, TextLook.toolDetail, look.colors.soft)
            Foot(marks, end, age, onTap != null)
        }
    }
}

@Composable
private fun InOneLine(words: Words, short: Words) = BoxWithConstraints {
    val look = LocalLook.current
    val style = look.style(TextLook.toolDetail)
    val measurer = rememberTextMeasurer(cacheSize = 0)
    val room = constraints.maxWidth
    val fits = remember(words, style, room, measurer) { measurer.measure(words.shown, style, maxLines = 1, softWrap = false).size.width <= room }
    Text(if (fits) words else short, TextLook.toolDetail, look.colors.soft)
}

val WAIT_CARD_MARGIN = PaddingValues(start = 16.dp, end = 16.dp, bottom = 12.dp)

/**
 * An ask that is closed: what was asked, and the answer in a bubble at the side of the person.
 *
 * @param isAnswered a full green dot in place of an empty one. [outcome] says the same in words.
 * @param outcome "You answered · Yesterday 17:20". Null when the words above the question or the answer say it already.
 * @param by who was asked, when it isn't clear: "Asked Ada".
 * @param quiet in chat history, where the outcome already has words and only a waiting question uses a status color.
 */
@Composable
fun ClosedAskCard(question: Words, answer: Words?, outcome: Words?, isAnswered: Boolean, onTap: (() -> Unit)?, by: Words? = null, quiet: Boolean = false) {
    val look = LocalLook.current
    Column(
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp).fillMaxWidth().cardBack(look).opens(onTap)
            .padding(start = 15.dp, end = 15.dp, top = 14.dp, bottom = 12.dp),
    ) {
        if (by != null) Text(by, TextLook.meta, look.colors.soft, Modifier.padding(bottom = 5.dp))
        if (quiet && outcome == null && onTap != null) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(question, TextLook.questionInList, look.colors.ink, Modifier.weight(1f))
                Drawn(Sign.Arrow, 16.dp, look.colors.faint)
            }
        } else Text(question, TextLook.questionInList, look.colors.ink, Modifier.across(question))
        if (answer != null) {
            Box(Modifier.align(Alignment.End).padding(start = 36.dp, top = 10.dp, bottom = 2.dp).box(if (quiet) look.colors.paper else look.colors.chosen, 16.dp).padding(horizontal = 13.dp, vertical = 8.dp)) {
                Text(answer, TextLook.second, look.colors.ink)
            }
        }
        if (outcome != null || onTap != null && !quiet) Row(Modifier.padding(top = 9.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            if (outcome != null && !quiet) Dot(if (isAnswered) Stands.Well else Stands.Off)
            if (outcome != null) Text(outcome, TextLook.toolDetail, look.colors.soft, Modifier.weight(1f)) else Spacer(Modifier.weight(1f))
            if (onTap != null) Drawn(Sign.Arrow, 16.dp, look.colors.faint)
        }
    }
}

@Composable
private fun Modifier.opens(onTap: (() -> Unit)?) = if (onTap == null) semantics(mergeDescendants = true) {} else pressed(Press.Yes, 18.dp, onPress = onTap)

/** The marks at the left, and at the right the age with the arrow. With large letters the marks go on in further lines, and the age stays at its end. */
@Composable
private fun Foot(marks: List<CardMark>, end: Words?, age: Words?, leads: Boolean) {
    if (marks.isEmpty() && end == null && age == null && !leads) return
    val amber = colors.amber
    Row(Modifier.fillMaxWidth().heightIn(min = 18.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        FlowRow(Modifier.weight(1f), Arrangement.spacedBy(6.dp), Arrangement.spacedBy(5.dp), Alignment.CenterVertically) {
            for (mark in marks) Badge(mark.words, mark.tone)
            if (end != null) Text(end, TextLook.meta, amber)
        }
        if (age != null) Text(age, TextLook.meta, amber)
        if (leads) Drawn(Sign.Go, 15.dp, amber)
    }
}

/** A straight stripe at the edge where a line begins, cut off by the round corners of the card. */
private fun Modifier.stripe(look: Look) = drawWithCache {
    val wide = 4.dp.toPx()
    val card = Path().apply { addRoundRect(RoundRect(0f, 0f, size.width, size.height, CornerRadius(18.dp.toPx()))) }
    val from = if (layoutDirection == LayoutDirection.Rtl) size.width - wide else 0f
    onDrawBehind { clipPath(card) { drawRect(look.colors.amber, Offset(from, 0f), Size(wide, size.height)) } }
}
