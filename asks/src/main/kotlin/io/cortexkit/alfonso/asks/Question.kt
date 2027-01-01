package io.cortexkit.alfonso.asks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.question.About
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Armed
import io.cortexkit.alfonso.bridge.question.Attachment
import io.cortexkit.alfonso.bridge.question.AttachmentKind
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.Kept
import io.cortexkit.alfonso.bridge.question.Notice
import io.cortexkit.alfonso.bridge.question.Opens
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.PhotosOf
import io.cortexkit.alfonso.bridge.question.QuestionText
import io.cortexkit.alfonso.bridge.question.Silence
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.bridge.question.TextField
import io.cortexkit.alfonso.bridge.question.What
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Age
import io.cortexkit.alfonso.ui.AgeForm
import io.cortexkit.alfonso.ui.Badge
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FromCore
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.LittlePictures
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say as reviewWords
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.NoteWords
import io.cortexkit.alfonso.words.QuestionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.written.OnWords
import io.cortexkit.alfonso.written.WordsLook
import io.cortexkit.alfonso.written.WrittenWords
import io.cortexkit.alfonso.ui.Field as FieldPart

/** Where the page of a question leads, and what it needs from Android. */
sealed interface ToQuestion {
    data object Back : ToQuestion

    /** @property most so many more can be picked. */
    data class PickPhotos(val of: PhotosOf, val most: Long) : ToQuestion

    /** Take a photo out that the core has. */
    data class RemovePhoto(val of: PhotosOf, val id: String) : ToQuestion

    /** Forget one that isn't there, or stop making it ready. */
    data class ForgetPhoto(val number: Long) : ToQuestion

    /** Open what hangs on the question, or on an entry of the talk. */
    data class Opens(val question: QuestionId, val attachment: Attachment) : ToQuestion

    /** Open the document of an earlier version, on which notes are left. */
    data class Artifact(val id: String) : ToQuestion

    /** A reply to a review whose document is no longer attached to this question. */
    data class Review(val id: ReviewId) : ToQuestion

    /** Where a link in somebody's words leads. */
    data class Link(val target: Target) : ToQuestion

    /**
     * All of a long table or a long piece of code, or a diagram by itself.
     *
     * @property version the [Page.number] of the page that the person has tapped. In another version the same block can be something else.
     * @property within the way to a block inside of [block].
     */
    data class Whole(val version: Long, val text: QuestionText, val block: Long, val within: List<Long>) : ToQuestion

    /** The page of a Fonso that is named. */
    data class Fonso(val id: String) : ToQuestion
    data class Copy(val text: String) : ToQuestion

    /** The form for a hire, filled in with what is proposed. */
    data class ChangeFirst(val question: QuestionId) : ToQuestion
}

/**
 * A photo that the person has picked and that isn't beside the field yet. The core doesn't know of it, because Android is still copying it, or
 * because it couldn't be taken.
 *
 * @property why it isn't there. Null while it's on its way.
 */
data class Coming(val number: Long, val of: PhotosOf, val why: Sentence?)

/**
 * The page of one question: what a Fonso wants to know, the answer, and the talk about it.
 *
 * @param page null while the core has said nothing yet.
 * @param opening the number of the opening of this page. The fields know by it whether the core has begun anew.
 * @param speaks the way to speak into the answer and into the question back. Null where nobody can.
 */
@Composable
fun QuestionScreen(
    page: Page?, opening: Long, coming: List<Coming>, pictures: LittlePictures, does: (OnQuestion) -> Unit, goes: (ToQuestion) -> Unit, speaks: SpokenFields<Field>? = null,
) {
    val list = rememberPage()
    val isNewText = page?.notice.let { it is Notice.AnswerSent || it is Notice.AlreadyAnswered || it is Notice.Updated || it is Notice.FormChanged }
    // What has changed stands at the top, and whoever has just sent an answer is at the other end of the page.
    LaunchedEffect(page?.notice?.takeIf { isNewText }) { if (isNewText) list.goTo(0) }
    LaunchedEffect(page?.previous) { if (page?.previous != null) list.goTo(0) }
    var sheet by rememberSaveable { mutableStateOf(OnTop.Nothing) }
    val isForAnother = page?.recipient != null
    // Once the person has read it as a question to another Fonso, it stays laid out like that, also when it's passed on to them.
    val wasForAnother = rememberSaveable { booleanArrayOf(false) }
    if (isForAnother) wasForAnother[0] = true
    val isPassedOn = wasForAnother[0]
    val foot: (@Composable ColumnScope.() -> Unit)? =
        if (page != null && isForAnother && page.answering != null) ({ Wash(null) { Paragraph(say(QuestionWords.forAnother(page)), tone = Tone.Ink) } }) else null
    Asked(page, list, { goes(ToQuestion.Back) }, foot) {
        if (page == null) return@Asked
        val scope = OnQuestionPage(page, opening, coming, pictures, does, goes, speaks) { sheet = it }
        says(scope)
        if (page.proposal != null) proposes(scope) else asks(scope)
        // What happens without an answer is only said to the person. Above the options it would push them down when the question is passed on.
        if (!isPassedOn) silence(page)
        ended(scope)
        previousOutcome(page)
        if (isForAnother) toRead(scope) else if (page.answering != null) answers(scope)
        if (isPassedOn) silence(page)
        unsent(scope)
        talks(scope)
        puts(scope)
        closedActions(scope)
    }
    if (page != null) when (sheet) {
        OnTop.Nothing -> Unit
        OnTop.Note -> if (page.note == null || page.kept != null) sheet = OnTop.Nothing else ParkSheet(page, opening, does) { sheet = OnTop.Nothing }
        OnTop.No -> if (page.answering !is Answering.Proposal || isForAnother) sheet = OnTop.Nothing else NoSheet(page, opening, does) { sheet = OnTop.Nothing }
    }
}

/** What lies over the page. */
internal enum class OnTop {
    Nothing,

    /** The note with which the question is put off. */
    Note,

    /** The no to a proposal, with a reason. */
    No,
}

/** What each piece of the page needs. */
internal class OnQuestionPage(
    val page: Page, val opening: Long, val coming: List<Coming>, val pictures: LittlePictures, val does: (OnQuestion) -> Unit, val goes: (ToQuestion) -> Unit,
    val speaks: SpokenFields<Field>?, val opens: (OnTop) -> Unit,
)

/** What a Fonso has written. @param of which text of the page it is. */
@Composable
internal fun Spoken(words: Written, look: WordsLook, on: OnQuestionPage, of: QuestionText) =
    WrittenWords(words, look) { wish ->
        when (wish) {
            is OnWords.Opens -> on.goes(ToQuestion.Link(wish.target))
            is OnWords.Fonso -> on.goes(ToQuestion.Fonso(wish.id))
            is OnWords.ShowsAll -> on.goes(ToQuestion.Whole(on.page.number, of, wish.block, wish.within))
            is OnWords.Diagram -> on.goes(ToQuestion.Whole(on.page.number, of, wish.block, wish.within))
        }
    }

// ---- What has happened, and how it stands ----

private fun PageScope.says(on: OnQuestionPage) {
    val page = on.page
    val fonso = page.who?.fonso?.name
    val isForm = page.answering is Answering.Form
    val notice = page.notice
    // What went wrong with a tap stands where it was tapped.
    if (notice != null && placeOf(notice) == null) item("notice") {
        val words = say(QuestionWords.notice(notice, isForm, page.computer, fonso))
        if (notice is Notice.AnswerSent) RowsCard { Row(words, start = Start.ASign(Sign.Good, Tone.Moss)) }
        else Wash(null) { Paragraph(words, tone = Tone.Ink) }
    }
    when (page.state) {
        State.Open, State.Sending, is State.Settled -> Unit
        // The bar says it, with the wheel below it.
        State.Looking -> Unit
        is State.Away, is State.Gone, State.Unsure -> item("state") {
            val heading = QuestionWords.state(page) ?: return@item
            val looks = @Composable { SmallButton(say(R.string.try_now), { on.does(OnQuestion.TryNow) }) }
            if (page.about == null) Empty(say(heading.title), if (page.state is State.Away) Sign.Away else Sign.Bubble, heading.text?.let { say(it) }, looks)
            else Wash(if (heading.text == null) null else say(heading.title)) {
                Paragraph(say(heading.text ?: heading.title), tone = Tone.Ink)
                looks()
            }
        }
    }
    if (page.moving) item("moving") { Wash(null) { Paragraph(say(QuestionWords.moving(page)), tone = Tone.Ink) } }
    // Nobody can take back what they have put off while another Fonso has the question.
    if (page.recipient == null) page.kept?.let { item("kept") { Parked(it, page, on.does) } }
}

/** The piece of the page that a notice belongs to. Null for one about the whole question. */
internal fun placeOf(notice: Notice?): What? = when (notice) {
    null, Notice.AnswerSent, Notice.AlreadyAnswered, Notice.Updated, Notice.FormChanged -> null
    is Notice.Settling -> notice.what
    is Notice.NotDone -> notice.what
}

/** Below a button: what is on its way because of it, with "Stop" as long as it can be taken back, and what came of it. */
internal fun PageScope.comesOf(on: OnQuestionPage, vararg taps: What) {
    val page = on.page
    val fonso = page.who?.fonso?.name
    val sending = page.sending?.takeIf { it.what in taps }
    if (sending != null) item("sending ${taps.first()}") {
        val words = say(QuestionWords.sending(sending, fonso))
        RowsCard {
            if (sending.canBeTakenBack) ActionRow(words, Action.Button(say(R.string.stop)) { on.does(OnQuestion.Recall) }, start = Start.AWheel)
            else Row(words, start = Start.AWheel)
        }
    }
    val notice = page.notice?.takeIf { placeOf(it) in taps } ?: return
    item("came of ${taps.first()}") {
        Wash(null) { Paragraph(say(QuestionWords.notice(notice, page.answering is Answering.Form, page.computer, fonso)), tone = Tone.Ink) }
    }
}

// ---- What is asked ----

private fun PageScope.asks(on: OnQuestionPage) {
    val page = on.page
    val about = page.about ?: return
    item("question") {
        Wash(null) {
            val question = about.question
            if (question != null) Spoken(question, WordsLook.Voice, on, QuestionText.Question)
            else QuestionWords.question(about)?.let { Paragraph(say(it), Letters.Voice) }
            Marks(page, about)
        }
    }
    words(R.string.ask_context, about.context, on, QuestionText.Context)
    words(R.string.ask_why, about.why, on, QuestionText.Why)
    words(R.string.ask_scope, about.scope, on, QuestionText.Scope)
    attachments(on, about)
}

@Composable
internal fun Marks(page: Page, about: About) {
    // After the answer the Fonso goes on.
    val stops = if (page.state is State.Settled) null else QuestionWords.stops(page)
    val marks = QuestionWords.marks(about)
    val asked = about.askedAt
    if (stops == null && marks.isEmpty() && asked == null) return
    Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(6.dp)) {
        if (stops != null || marks.isNotEmpty()) InLine {
            stops?.let { Badge(say(it), Tone.Brick) }
            for (mark in marks) Badge(say(mark), if (mark.resource == R.string.ask_damage) Tone.Brick else Tone.Amber)
        }
        if (asked != null) Box(Modifier.align(Alignment.End)) { Age(asked, AgeForm.Short, Tone.Amber) }
    }
}

private fun PageScope.words(heading: Int, words: Written?, on: OnQuestionPage, of: QuestionText) {
    if (words == null || words.blocks.isEmpty()) return
    section(say(heading))
    item("words $heading") { Card { Spoken(words, WordsLook.Small, on, of) } }
}

/** @param without the places of those that stand elsewhere on the page. */
internal fun PageScope.attachments(on: OnQuestionPage, about: About, without: Set<Int> = emptySet()) {
    val page = on.page
    val shown = about.attachments.filterIndexed { at, _ -> at !in without }
    if (shown.isEmpty() && page.document == null && page.reviewNews == null) return
    section(say(R.string.ask_attachments))
    if (shown.isNotEmpty()) item("attachments") {
        RowsCard {
            for (one in shown) {
                val notes = page.waiting.documents.find { (one.opens as? Opens.Artifact)?.text == it.artifact }
                Hangs(one, notes?.here?.let(NoteWords::notSent)) { on.goes(ToQuestion.Opens(page.question, one)) }
                ReviewLine(one, on)
                notes?.earlier?.let { earlier ->
                    NoteWords.notSent(earlier.count)?.let { Row(say(R.string.version_earlier), say(it), Start.ASign(Sign.Quote, Tone.Soft), End.Arrow, { on.goes(ToQuestion.Artifact(earlier.opens)) }) }
                }
            }
        }
    }
    page.reviewNews?.let { news ->
        item("review news") {
            val review = news.review
            if (review == null) Note(reviewWords(news.sentence))
            else RowsCard {
                Row(reviewWords(news.sentence), start = Start.ASign(Sign.Quote, Tone.Amber), end = End.Arrow, onTap = { on.goes(ToQuestion.Review(review)) })
            }
        }
    }
    // What the notes on the document of a review still need, before the answer takes them along.
    page.document?.let { document ->
        for ((at, line) in QuestionWords.document(document).withIndex()) item("document $at") { Note(say(line)) }
    }
}

@Composable
internal fun ReviewLine(attachment: Attachment, on: OnQuestionPage) {
    val news = attachment.reviewNews ?: return
    // The title opens the current version. The answer can be on the one it replaced.
    Row(reviewWords(news.sentence), start = Start.ASign(Sign.Quote, Tone.Amber), end = End.Arrow, onTap = { on.goes(ToQuestion.Artifact(news.opens)) })
}

internal fun signOf(attachment: Attachment): Sign = when (attachment.kind) {
    AttachmentKind.Link -> Sign.Globe
    AttachmentKind.Artifact -> Sign.Text
    AttachmentKind.File, is AttachmentKind.Other -> if (attachment.mime?.startsWith("image/") == true) Sign.Picture else Sign.File
}

/** Something that hangs on the question or on an entry of the talk, as a row. */
@Composable
internal fun Hangs(attachment: Attachment, note: Sentence?, opens: () -> Unit) {
    val title = say(QuestionWords.attachment(attachment))
    val why = QuestionWords.cantOpen(attachment)
    val isLink = attachment.kind == AttachmentKind.Link
    Row(
        title, if (attachment.title.isNullOrBlank()) null else say(QuestionWords.kind(attachment.kind)), Start.ASign(signOf(attachment), Tone.Soft),
        if (why != null) null else if (isLink) End.Out else End.Arrow, if (why == null) opens else null,
        note = (why ?: note)?.let { say(it) }, noteTone = if (why == null) Tone.Amber else Tone.Soft,
    )
}

private fun PageScope.silence(page: Page) {
    val about = page.about ?: return
    val silence = page.silence ?: return
    val isForm = page.answering is Answering.Form
    if (silence == Silence.Waits) return
    section(say(R.string.ask_silence))
    item("silence") {
        Card {
            Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                if (isForm) QuestionWords.silenceOfAForm(silence)?.let { Paragraph(say(it), tone = Tone.Ink) }
                else if (silence != Silence.NeverAhead) about.defaultDecision?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it), tone = Tone.Ink) }
                timed { now -> QuestionWords.silence(silence, now) }?.let { Paragraph(it, Letters.Small, if (silence == Silence.NeverAhead) Tone.Soft else Tone.Amber) }
            }
        }
    }
}

// ---- Putting it off, and dismissing it ----

@Composable
private fun Parked(kept: Kept, page: Page, does: (OnQuestion) -> Unit) = Card {
    Paragraph(timed { now -> QuestionWords.kept(kept, now) } ?: say(R.string.item_parked), Letters.Title)
    kept.note?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it)) }
    SmallButton(say(R.string.park_back), { does(OnQuestion.TakeBack) }, pressOf(What.TakeBack, page))
}

/** Whether something can be done now: it's under way, it can, or why not. */
@Composable
internal fun pressOf(what: What, page: Page): Press = pressOf(what, page, QuestionWords.cant(what, page))

@Composable
internal fun pressOf(what: What, page: Page, why: Sentence?): Press = when {
    page.sending?.what == what -> Press.UnderWay
    why == null -> Press.Yes
    else -> Press.Not(say(why))
}

private fun PageScope.puts(on: OnQuestionPage) {
    val page = on.page
    // On a question that is over there's nothing to put off or to dismiss, and one for another Fonso isn't the person's to put off.
    if (page.answering == null || page.recipient != null) return
    val canPark = page.kept == null && page.note != null
    item("ways out") {
        // They stand on the paper and not on a card, because nobody should take them for an answer.
        Column(Modifier.padding(top = 6.dp)) {
            if (canPark) Row(
                say(R.string.park), say(QuestionWords.parking(page, isFormOpen = false)), Start.ASign(Sign.Clock, Tone.Soft), onTap = { on.opens(OnTop.Note) }, press = pressOf(What.Keep, page),
            )
            Row(
                say(R.string.dismiss), start = Start.ASign(Sign.Bad, Tone.Brick), onTap = { on.does(OnQuestion.Dismiss(page.number)) }, press = pressOf(What.Dismiss, page),
                tone = Tone.Brick, note = if (page.armed == Armed.Dismiss) say(QuestionWords.armed(Armed.Dismiss)) else null,
            )
        }
    }
    comesOf(on, What.Keep, What.TakeBack, What.Dismiss)
}

@Composable
private fun ParkSheet(page: Page, opening: Long, does: (OnQuestion) -> Unit, close: () -> Unit) {
    val note = page.note ?: return
    Sheet(
        close, say(R.string.park), say(QuestionWords.parking(page, isFormOpen = true)),
        foot = {
            MainButton(say(R.string.park), { does(OnQuestion.Keep); close() }, pressOf(What.Keep, page))
            MainButton(say(R.string.cancel), close, look = ButtonLook.Plain)
        },
    ) { FieldPart(say(R.string.park_note), note.shown(opening), { text, number -> does(OnQuestion.Typed(Field.Note, number, text)) }, isLong = true) }
}

internal fun TextField.shown(opening: Long) = FromCore(opening, number, text)

/**
 * The same tap as it counts for the page that the person saw. A new page can come between the finger's going down and its coming up, and the
 * number of that one would send an answer to something that nobody has read.
 */
fun OnQuestion.seenOn(page: Long): OnQuestion = when (this) {
    is OnQuestion.Send -> OnQuestion.Send(page)
    is OnQuestion.SendWords -> OnQuestion.SendWords(page)
    is OnQuestion.Approve -> OnQuestion.Approve(page)
    is OnQuestion.Decline -> OnQuestion.Decline(page)
    is OnQuestion.AskBack -> OnQuestion.AskBack(page)
    is OnQuestion.Dismiss -> OnQuestion.Dismiss(page)
    is OnQuestion.Again -> OnQuestion.Again(page, action, confirm)
    is OnQuestion.CancelAgain -> OnQuestion.CancelAgain(page)
    is OnQuestion.DeleteWords -> OnQuestion.DeleteWords(page)
    is OnQuestion.Typed, is OnQuestion.Chose, is OnQuestion.Ticked, is OnQuestion.OwnWords, is OnQuestion.Stepped, OnQuestion.Keep, OnQuestion.TakeBack,
    OnQuestion.Recall, OnQuestion.WithoutNotes, OnQuestion.TryNow,
    -> this
}
