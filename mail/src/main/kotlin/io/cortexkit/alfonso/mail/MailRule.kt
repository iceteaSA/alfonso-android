package io.cortexkit.alfonso.mail

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approvalwords.Heading
import io.cortexkit.alfonso.bridge.mail.Button
import io.cortexkit.alfonso.bridge.mail.Content
import io.cortexkit.alfonso.bridge.mail.OnMail
import io.cortexkit.alfonso.bridge.mail.Rule
import io.cortexkit.alfonso.bridge.mail.Unassign
import io.cortexkit.alfonso.bridge.mailrules.Field
import io.cortexkit.alfonso.bridge.mailrules.Note
import io.cortexkit.alfonso.bridge.mailrules.Private
import io.cortexkit.alfonso.bridge.mailrules.RuleWords
import io.cortexkit.alfonso.bridge.mailrules.UnassignWords
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.Beside
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Chip
import io.cortexkit.alfonso.ui.ChipsInCard
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.LiveText
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TextInCard
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tile
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Watched
import io.cortexkit.alfonso.ui.Way
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.rememberLiveText
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

/** One address, before the Fonso has it or afterwards: whose mail counts, what that means, and what else changes with it. */
@Composable
internal fun RulePage(rule: Rule, words: RuleWords, means: Means?, presses: Presses, does: (OnMail) -> Unit, back: () -> Unit) = key(rule.mailbox) {
    val from = rule.from?.let { its ->
        rememberLiveText(its.typed.text, its.addresses, { does(OnMail.TypedFrom(Private(it))) }) { does(OnMail.EndedFrom) }
    }
    val subject = rule.subject?.let { rememberLiveText(it.typed.text, null, { text -> does(OnMail.TypedSubject(Private(text))) }) }
    // What was typed and not finished belongs to the rule that the button is about.
    fun on(which: (Rule) -> Button?) = presses.on({ from?.finishes() }) { page -> (page as? Content.Rule)?.rule?.let(which) }
    val state = rememberPage(rule.mailbox)
    val boxes = rememberBoxes(rule.boxes)
    // Typing a sender can bring new boxes, and those come above the field. They stand behind the address and what may follow it.
    val watched = rule.boxes?.let { number -> Watched(boxes, needsRest = true, place = if (words.notCounted == null) 1 else 2) { does(OnMail.SawEnd(number)) } }
    val scope = rememberCoroutineScope()
    val meaning = say(words.means)
    val below = words.below.map { say(it) }
    val foot: @Composable ColumnScope.() -> Unit = {
        Noted(words.note, rule.note)
        val (again, asks) = words.checkAgain to rule.checkAgain
        if (again != null && asks != null) MainButton(say(again), { on { it.checkAgain } }, asks.asPress, ButtonLook.Plain)
        val (main, its) = words.main to rule.main
        if (main != null && its != null) {
            val way = watched?.let { state.wayTo(it.key) }
            // While a part of the boxes that nobody has seen lies below the edge, the button says so, and a press only leads there. When it lies above, the
            // button keeps its own words and leads up.
            if (watched != null && way != null) key("goes on") {
                MainButton(say(words.scroll?.takeIf { way == Way.Down } ?: main), { scope.launch { state.goesTo(watched) } }, look = ButtonLook.Quiet)
            }
            else key("does") {
                MainButton(say(main), { on { it.main } }, its.asPress, check = means.takeIf { its.checks })
            }
        }
    }
    Page(
        say(words.title), back, say(R.string.page_back), state = state,
        foot = if (rule.main == null && rule.checkAgain == null && words.note == null) null else foot,
        watches = listOfNotNull(watched),
        // On a phone on its side the keyboard leaves room for one line, and that's the one that somebody writes.
        editorAtEnd = true,
    ) {
        item("address") { Address(rule, words, ::on) }
        words.notCounted?.let { item("not counted") { NotCounted(it) } }
        if (words.movesFrom != null || words.limit != null) item(boxes) { Boxes(words) }
        item("receiving") {
            Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 5.dp)) {
                Beside({ TextLink(say(words.whatCounts), { on { it.whatCounts } }, rule.whatCounts.asPress) }) {
                    Box(Modifier.semantics { heading() }) { Paragraph(say(words.receiving), Letters.Title) }
                }
            }
        }
        item("rule") { Fields(rule, words, from, subject, does) }
        note(meaning)
        for (one in below) note(one)
        val (name, asks) = words.unassign to rule.unassign
        if (name != null && asks != null) item("unassign") {
            Box(Modifier.fillMaxWidth().padding(start = 22.dp, end = 22.dp, top = 8.dp), Alignment.Center) { TextLink(say(name), { on { it.unassign } }, asks.asPress, tone = Tone.Brick, isCentered = true) }
        }
    }
}

/**
 * How the piece with the boxes is called. Other boxes have another name, because nobody has seen the end of those yet. Once their end was seen, the core
 * doesn't number them any more, and they keep their name.
 */
@Composable
private fun rememberBoxes(number: Long?): String {
    val last = remember { LongArray(1) }
    if (number != null) last[0] = number
    return "boxes ${last[0]}"
}

@Composable
private fun Address(rule: Rule, words: RuleWords, on: ((Rule) -> Button?) -> Unit) = Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 10.dp), Arrangement.spacedBy(8.dp)) {
    Row(Modifier.semantics(mergeDescendants = true) { heading() }, Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Tile(rule.mailbox.source.onTile)
        Paragraph(address(words.address), Letters.Large)
    }
    for (line in words.status) Paragraph(say(line.text), Letters.Small, line.tone.asTone, isCentered = true)
    if (rule.actions.isNotEmpty()) Box(Modifier.fillMaxWidth(), Alignment.Center) {
        InLine {
            for ((action, name) in rule.actions.zip(words.actions)) SmallButton(say(name), { on { page -> page.actions.find { it.press == action.press } } }, action.asPress)
        }
    }
}

/** What the person has to know before the address changes hands. */
@Composable
private fun Boxes(words: RuleWords) = Column {
    words.movesFrom?.let { Wash(null) { Paragraph(say(it), tone = Tone.Ink) } }
    words.limit?.let { (strong, more) ->
        Wash(null) {
            Paragraph(say(strong), Letters.Title)
            Paragraph(say(more), Letters.Small)
        }
    }
}

@Composable
private fun NotCounted(heading: Heading) {
    val title = say(heading.title)
    Wash(heading.spoken?.let { title.saidAs(say(it)) } ?: title) { heading.line?.let { Paragraph(say(it), tone = Tone.Ink) } }
}

@Composable
private fun Fields(rule: Rule, words: RuleWords, from: LiveText?, subject: LiveText?, does: (OnMail) -> Unit) {
    val press = if (rule.edits) Press.Yes else Press.Not()
    RowsCard {
        val (senders, its) = words.from to rule.from
        if (from != null && senders != null && its != null) {
            val chips = its.addresses.zip(words.removeAddresses).map { (address, remove) ->
                Chip(io.cortexkit.alfonso.ui.address(io.cortexkit.alfonso.ui.own(address.text)), say(remove)) { does(OnMail.RemoveFrom(address)) }
            }
            ChipsInCard(say(senders.label), chips, from, say(words.addAddress), say(senders.remove), { does(OnMail.RemoveRule(Field.From)) }, senders.issue?.let { say(it) }, press)
        }
        val about = words.subject
        if (subject != null && about != null) {
            TextInCard(say(about.label), subject, say(about.remove), { does(OnMail.RemoveRule(Field.Subject)) }, about.issue?.let { say(it) }, press)
        }
        val add = words.addRule
        if (add != null && rule.missing.isNotEmpty()) Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 4.dp)) {
            val heading = say(add)
            Paragraph(heading, Letters.Small)
            InLine { for ((field, name) in rule.missing.zip(words.missing)) SmallButton(say(name), { does(OnMail.AddRule(field)) }, press, sign = Sign.Plus, about = heading) }
        }
    }
}

/** One line above a button: what has become of the last press, or what is in the way of the next one. */
@Composable
private fun Noted(words: Sentence?, note: Note?) = Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }.padding(horizontal = 24.dp)) {
    if (words != null) Column(Modifier.padding(bottom = 6.dp)) {
        val isQuiet = note.isUnderWay || note is Note.NotCheckedSince
        Fact(if (isQuiet) Sign.Clock else Sign.Warning, say(words), if (isQuiet) Tone.Soft else Tone.Amber)
    }
}

/** The question before the Fonso loses an address. */
@Composable
internal fun UnassignSheet(page: Unassign, words: UnassignWords, means: Means?, presses: Presses, back: () -> Unit) {
    fun on(which: (Unassign) -> Button?) = presses.on { (it as? Content.Unassign)?.unassign?.let(which) }
    val texts: List<Words> = words.texts.map { say(it) }
    Sheet(
        back, say(words.title),
        foot = {
            Noted(words.note, page.note)
            val (again, asks) = words.checkAgain to page.checkAgain
            if (again != null && asks != null) MainButton(say(again), { on { it.checkAgain } }, asks.asPress, ButtonLook.Plain)
            val (name, its) = words.unassign to page.unassign
            if (name != null && its != null) MainButton(say(name), { on { it.unassign } }, its.asPress, ButtonLook.Danger, check = means.takeIf { its.checks })
            MainButton(say(words.cancel), { on { it.cancel } }, page.cancel.asPress, ButtonLook.Plain)
        },
    ) {
        for (text in texts) Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { Paragraph(text, Letters.Quote, Tone.Soft) }
        words.notCounted?.let { NotCounted(it) }
    }
}
