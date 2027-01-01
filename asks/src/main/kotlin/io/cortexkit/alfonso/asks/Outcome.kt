package io.cortexkit.alfonso.asks

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.question.Entry
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.PhotosOf
import io.cortexkit.alfonso.bridge.question.QuestionText
import io.cortexkit.alfonso.bridge.question.RecordedItem
import io.cortexkit.alfonso.bridge.question.RecordedWhole
import io.cortexkit.alfonso.bridge.question.Says
import io.cortexkit.alfonso.bridge.question.Settled
import io.cortexkit.alfonso.bridge.question.Speaker
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.bridge.question.Way
import io.cortexkit.alfonso.bridge.question.What
import io.cortexkit.alfonso.ui.Bubble
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Reached
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.WritingCard
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.QuestionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.written.WordsLook

/** How the question has ended, and with which answer. */
internal fun PageScope.ended(on: OnQuestionPage) {
    val page = on.page
    val settled = (page.state as? State.Settled)?.settled ?: return
    // How a proposal has ended stands with what was proposed. Only who has decided it isn't said there.
    val isDecided = page.proposal?.ended != null
    if (isDecided && page.recipient == null) return
    val heading = QuestionWords.state(page) ?: return
    section(say(R.string.ask_outcome))
    item("outcome") {
        Card {
            Paragraph(say(heading.title), Letters.Title)
            heading.text?.let { Paragraph(say(it)) }
            if (settled is Settled.Dismissed) settled.note?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it), tone = Tone.Ink) }
            if (settled is Settled.WentAhead && settled.answer == null) page.about?.defaultDecision?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it), tone = Tone.Ink) }
        }
    }
    if (isDecided) return
    val answer = when (settled) {
        is Settled.Answered -> settled.answer
        is Settled.WentAhead -> settled.answer
        is Settled.Dismissed, is Settled.Canceled -> null
    }
    if (answer != null) {
        section(say(R.string.ask_answer))
        when (answer) {
            is RecordedWhole.Words -> item("answer") { Card { Paragraph(own(answer.text), Letters.Second, Tone.Ink) } }
            is RecordedWhole.Rounds -> for (round in answer.rounds) item("round ${round.round}") { RowsCard { for (item in round.items) Recorded(item) } }
        }
    }
    // The question can turn up again, and until then its photos can only be taken out.
    page.answerPhotos?.let { photos -> beside(on, PhotosOf.Answer, photos)?.let { item("left photos") { Card { it() } } } }
}

/** A question of a form with its recorded answer. */
@Composable
internal fun Recorded(item: RecordedItem) {
    // An option that was chosen, and below it the person's own words.
    val lines = QuestionWords.answer(item.answer)
    Row(say(lines.first()), lines.getOrNull(1)?.let { say(it) }, over = own(item.title), note = item.by?.let(QuestionWords::chosenBy)?.let { say(it) }, noteTone = Tone.Soft)
}

/** Words of the person that were never sent and for which the page has no field any more. Somebody may have written on them for ten minutes. */
internal fun PageScope.unsent(on: OnQuestionPage) {
    val page = on.page
    if (page.ownWords.isEmpty()) return
    section(say(R.string.own_words_kept))
    for ((at, words) in page.ownWords.withIndex()) item("unsent $at") {
        Card {
            Paragraph(say(QuestionWords.ownWords(words.what)), Letters.Small)
            Paragraph(own(words.text), Letters.Second, Tone.Ink)
            InLine {
                SmallButton(say(R.string.copy), { on.goes(ToQuestion.Copy(words.text)) }, sign = Sign.Copy)
                // It deletes all of them, so it stands only below the last one.
                if (at == page.ownWords.lastIndex) SmallButton(say(R.string.delete), { on.does(OnQuestion.DeleteWords(page.number)) }, look = ButtonLook.DangerPlain, sign = Sign.Bin)
            }
        }
    }
}

// ---- The talk ----

internal fun PageScope.talks(on: OnQuestionPage) {
    val page = on.page
    if (page.thread.isNotEmpty()) {
        section(say(R.string.talk_title))
        for ((at, entry) in page.thread.withIndex()) item("entry $at") { Said(on, entry, at) }
    }
    val back = page.back ?: return
    section(say(QuestionWords.askBackTitle(page)))
    item("back") {
        WritingCard(
            say(QuestionWords.askBackTitle(page)), back.shown(on.opening), { text, number -> on.does(OnQuestion.Typed(Field.Back, number, text)) }, say(R.string.talk_field), say(R.string.talk_send),
            { on.does(OnQuestion.AskBack(page.number)) }, pressToSend(on, What.AskBack, PhotosOf.Back), say(R.string.talk_explained), back.locked,
            start = page.backPhotos?.takeIf { WaysOut.areOpen }?.let { { AddPhotos(on, PhotosOf.Back, it) } }, over = beside(on, PhotosOf.Back, page.backPhotos), speaks = on.speaks?.into(Field.Back),
        )
    }
    comesOf(on, What.AskBack)
}

@Composable
private fun Said(on: OnQuestionPage, entry: Entry, at: Int) {
    val page = on.page
    val fonso = page.who?.fonso?.name
    val clock = clock()
    val way = entry.way
    val says = way?.let { timed { now -> Timed(QuestionWords.way(it, fonso, now, clock), null) } }
    val isOwn = entry.who == Speaker.Person
    Bubble(
        isOwn, say(QuestionWords.speaker(entry.who, fonso)), QuestionWords.time(entry, clock)?.let(::own),
        when (way) {
            null -> null
            Way.OnItsWay -> Reached.OnItsWay
            Way.Sent -> Reached.Sent
            is Way.Reached -> Reached.There
        },
        says,
    ) {
        when (val words = entry.says) {
            is Says.Typed -> Paragraph(own(words.text), Letters.Body)
            is Says.Written -> Spoken(words.written, WordsLook.Body, on, QuestionText.Thread(at.toLong()))
        }
        for (one in entry.attachments) {
            val title = say(QuestionWords.attachment(one))
            if (one.opens != null) TextLink(title, { on.goes(ToQuestion.Opens(page.question, one)) })
            else Paragraph(title, Letters.Small)
        }
    }
}
