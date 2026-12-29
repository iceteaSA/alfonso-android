package io.cortexkit.alfonso.asks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.features.OpenAnswer
import io.cortexkit.alfonso.bridge.history.Detail
import io.cortexkit.alfonso.bridge.history.Who
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.Face
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.ValueLine
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HistoryWords
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.bridge.history.EntryWording
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.then
import io.cortexkit.alfonso.bridge.approval.Paragraph as CardParagraph
import io.cortexkit.alfonso.ui.Row as RowPart

/** One answer in full: what was asked and by whom, exactly what was allowed, and who allowed it from where. It's only to be read. */
@Composable
internal fun AnswerPage(open: OpenAnswer, onClose: () -> Unit, goes: (ToHistory) -> Unit) {
    val clock = clock()
    val words = remember(clock) { HistoryWords(clock) }
    val its = open.its
    val wording = its.wording
    val titlePath = if (its.title == null) "summary" else "title"
    val leadsToPermissions = rememberOffers().has(AppPart.Permissions, its.computer.key)
    Page(say(R.string.history_page), onClose, say(R.string.page_back), state = rememberPage(its.key.text)) {
        item("head") {
            Column(Modifier.padding(start = 20.dp, end = 20.dp, top = 6.dp, bottom = 14.dp), Arrangement.spacedBy(8.dp)) {
                val title = wording.read(titlePath) ?: when (val line = words.asked(its)) {
                    is Line.Own -> wording.written(titlePath, line.text)
                    is Line.Ours -> say(line)
                }
                Paragraph(title, Letters.Large)
                Row(horizontalArrangement = Arrangement.spacedBy(9.dp), verticalAlignment = Alignment.CenterVertically) {
                    open.face?.let { Face(it.shown(), FaceSize.Small) }
                    val asker = wording.read("subject/label")?.let(::text)
                    Paragraph(say(words.head(its, asker).then(words.forWhom(its))))
                }
                (its.who as? Who.Worker)?.title?.text?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it)) }
            }
        }
        if (its.prompt.isNotEmpty()) item("prompt") {
            Card {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    val read = wording.read("prompt")
                    if (read != null && !its.prompt.hasTechnicalText()) Paragraph(read, Letters.Body)
                    else for (one in its.prompt) Paragraph(one.shown(), Letters.Body)
                }
            }
        }
        val target = its.target
        // The title names it nearly always, and then once is enough.
        if (target != null && its.title?.text?.contains(target.label.text) != true) item("target") {
            RowsCard {
                RowPart(wording.read("target/label") ?: wording.written("target/label", target.label.text),
                    start = Start.ASign(if (target.kind == "site") Sign.Globe else Sign.Box, Tone.Soft))
            }
        }
        details("facts", its.facts, wording)
        details("details", its.details, wording)
        if (its.refused.isNotEmpty()) section(say(R.string.history_not_allowed))
        details("refused", its.refused, wording)
        section(say(words.heading(its)))
        item("given") {
            RowsCard {
                val answer = wording.read("choice/answer") ?: when (val line = words.answer(its.given)) {
                    is Line.Own -> wording.written("choice/answer", line.text)
                    is Line.Ours -> say(line)
                }
                ValueLine(say(R.string.history_answer), answer)
                for ((index, one) in its.picked.withIndex()) {
                    val path = "picked/$index"
                    RowPart(wording.read(path) ?: wording.written(path, one.text), start = Start.ASign(Sign.Tick, Tone.Soft))
                }
                ValueLine(say(R.string.history_when), say(words.exactly(its)))
                ValueLine(say(R.string.history_from), say(words.from(its)))
                words.verified(its)?.let { ValueLine(say(R.string.history_verify), say(it)) }
            }
        }
        for (line in words.notWhole(its)) note(say(line))
        if (leadsToPermissions) for (one in its.permissionsOf) item("permissions ${one.id.text}") {
            MainButton(say(words.permissions(one)), { goes(ToHistory.Permissions(one.id)) }, look = ButtonLook.Plain)
        }
    }
}

private fun PageScope.details(key: String, details: List<Detail>, wording: EntryWording?) {
    val (commands, facts) = details.withIndex().partition { it.value.isCommand }
    if (facts.isNotEmpty()) item(key) {
        RowsCard {
            for ((index, one) in facts) {
                val labelPath = "$key/$index/label"
                val valuePath = "$key/$index/value"
                val label = one.label?.text?.takeIf { it.isNotBlank() }
                val heading = label?.let { wording.read(labelPath) ?: wording.written(labelPath, it) }
                if (one.text.hasTechnicalText()) Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp)) {
                    if (heading != null) Paragraph(heading, Letters.Small)
                    for (line in one.text) Paragraph(line.shown(), Letters.Body)
                } else {
                    val value = wording.read(valuePath) ?: wording.written(valuePath, one.text.plain())
                    if (heading != null) ValueLine(heading, value) else RowPart(value)
                }
            }
        }
    }
    for ((at, one) in commands) item("$key command $at") {
        Card {
            one.label?.text?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it), Letters.Small) }
            CodeBox(one.text.plain(), isWhole = true)
        }
    }
}

private fun List<CardParagraph>.hasTechnicalText() = any { paragraph -> paragraph.parts.any { it is Part.Code || it is Part.Lookalike } }

/** A fact in one line. The code of a character that nobody could see stands among the words. */
private fun List<CardParagraph>.plain(): String = joinToString("\n") { one ->
    one.parts.joinToString("") { part ->
        when (part) {
            is Part.Words -> part.text
            is Part.Code -> part.text
            is Part.Lookalike -> part.text
        }
    }
}
