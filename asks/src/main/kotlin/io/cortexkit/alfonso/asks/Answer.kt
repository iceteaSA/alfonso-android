package io.cortexkit.alfonso.asks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.CanAdd
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.question.Along
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Armed
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.FormField
import io.cortexkit.alfonso.bridge.question.FormRow
import io.cortexkit.alfonso.bridge.question.Leaves
import io.cortexkit.alfonso.bridge.question.OptionRow
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.Photos
import io.cortexkit.alfonso.bridge.question.PhotosOf
import io.cortexkit.alfonso.bridge.question.Problem
import io.cortexkit.alfonso.bridge.question.Round
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.bridge.question.What
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Option
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.PhotoTile
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Typed
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.WritingCard
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.QuestionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.ui.Field as FieldPart
import io.cortexkit.alfonso.ui.Photos as PhotosPart
import io.cortexkit.alfonso.ui.Row as RowPart

/** The way to answer. Only while the question is open, and also while an answer is on its way. */
internal fun PageScope.answers(on: OnQuestionPage) {
    when (val answering = on.page.answering) {
        null -> return
        is Answering.Plain -> plain(on, answering)
        is Answering.Form -> form(on, answering)
        // Its buttons stand below what is proposed.
        is Answering.Proposal -> return
        is Answering.Cannot -> item("cannot") { QuestionWords.cannot(answering)?.let { why -> Wash(null) { Paragraph(say(why), tone = Tone.Ink) } } }
    }
    comesOf(on, What.Answer)
}

/**
 * What another Fonso can choose from. The options stand where they stand for the person, so nothing moves when it's passed on to them, and there's
 * nothing to press or to write in.
 */
internal fun PageScope.toRead(on: OnQuestionPage) {
    val page = on.page
    when (val answering = page.answering) {
        is Answering.Plain -> if (answering.options.isNotEmpty()) {
            section(say(R.string.ask_answer))
            for ((at, option) in answering.options.withIndex()) item("option $at") { AnOption(option, isOn = false, onChoose = null) }
        }
        is Answering.Form -> {
            for (round in answering.earlier) item("round ${round.round}") { RowsCard { for (item in round.items) Recorded(item) } }
            section(say(R.string.ask_answer))
            for (row in answering.questions) item("form ${row.id}") { AsksAnother(row) }
        }
        // What is proposed stands above, and why the person couldn't answer it says nothing about the other Fonso.
        is Answering.Proposal, is Answering.Cannot, null -> return
    }
    // A question can go to another Fonso while the person's own answer to it is still on its way, and what came of that is said here.
    comesOf(on, What.Answer)
}

/** What another tap on "Send" does, or what it would send. An option that is armed says this itself, and the button beside the text sends only the text. */
private fun sendWords(page: Page, isForm: Boolean): Sentence {
    val isArmed = page.armed == Armed.Answer && (page.answering as? Answering.Plain)?.options.orEmpty().none { it.isChosen }
    return if (isArmed) QuestionWords.armed(Armed.Answer) else QuestionWords.send(page.document?.along, isForm)
}

private fun armedOption(page: Page): Leaves? =
    if (page.armed == Armed.Answer) (page.answering as? Answering.Plain)?.options?.firstNotNullOfOrNull { it.leaves } else null

@Composable
internal fun pressToSend(on: OnQuestionPage, what: What, of: PhotosOf): Press = whenReady(on, of, if (what == What.Answer) unlessSpoken(on, pressOf(what, on.page)) else pressOf(what, on.page))

/** For the button beside the text, which says nothing about an option that is chosen. */
@Composable
private fun pressToSendWords(on: OnQuestionPage): Press = whenReady(on, PhotosOf.Answer, pressOf(What.Answer, on.page, QuestionWords.cantSendWords(on.page)))

/** What was said for the answer and isn't text yet would never come into it once the answer is recorded. So the person decides about that first. */
@Composable
private fun unlessSpoken(on: OnQuestionPage, press: Press): Press = if (press == Press.Yes && on.waitsForSpoken()) Press.Not(say(R.string.voice_finish_last)) else press

private fun OnQuestionPage.waitsForSpoken(): Boolean {
    val speaks = speaks ?: return false
    return when (val answering = page.answering) {
        is Answering.Plain -> speaks.waits(Field.Words)
        is Answering.Form -> answering.questions.any { row ->
            when (val field = row.field) {
                is FormField.Text -> speaks.waits(Field.Question(row.id))
                // Words beside the options that aren't wanted any more don't go with the answer.
                is FormField.Options -> field.ownIsOn && speaks.waits(Field.Own(row.id))
                is FormField.Number, is FormField.Recommended -> false
            }
        }
        is Answering.Proposal, is Answering.Cannot, null -> false
    }
}

private fun whenReady(on: OnQuestionPage, of: PhotosOf, press: Press): Press {
    // A photo that is still being made ready would stay behind.
    return if (press == Press.Yes && on.coming.any { it.of == of && it.why == null }) Press.UnderWay else press
}

// ---- One answer ----

private fun PageScope.plain(on: OnQuestionPage, plain: Answering.Plain) {
    val page = on.page
    val hasOptions = plain.options.isNotEmpty()
    section(say(R.string.ask_your_answer))
    for ((at, option) in plain.options.withIndex()) item("option $at") { ChoosesOption(on, option) }
    if (hasOptions) section(say(R.string.ask_own_words))
    along(on, armedOption(page))
    item("own words") {
        val photos = page.answerPhotos
        WritingCard(
            say(if (hasOptions) R.string.ask_own_words else R.string.ask_your_answer), plain.words.shown(on.opening), { text, number -> on.does(OnQuestion.Typed(Field.Words, number, text)) },
            say(R.string.ask_type_answer), say(sendWords(page, isForm = false)), { on.does(OnQuestion.SendWords(page.number)) }, pressToSendWords(on), isLocked = plain.words.locked,
            start = photos?.takeIf { WaysOut.areOpen }?.let { { AddPhotos(on, PhotosOf.Answer, it) } }, over = beside(on, PhotosOf.Answer, photos), speaks = on.speaks?.into(Field.Words),
        )
    }
}

@Composable
private fun ChoosesOption(on: OnQuestionPage, option: OptionRow) {
    val page = on.page
    val isArmed = option.isChosen && page.armed == Armed.Answer
    AnOption(
        option, option.isChosen,
        // Choosing one is the first of the two taps that send it, and the second one is on the same place.
        { on.does(if (isArmed) OnQuestion.Send(page.number) else OnQuestion.Chose(null, option.label)) },
        if (page.sending != null || page.state == State.Unsure) Press.UnderWay else if (isArmed) unlessSpoken(on, Press.Yes) else Press.Yes,
        if (isArmed) say(QuestionWords.armed(option.leaves)) else null,
        // The field is below the options. The words change with its first letter, and it must not move away from whoever writes there.
        if (isArmed) say(QuestionWords.armed(Leaves(text = true, option.leaves?.notes ?: Count(0, 0, 0)))) else null,
    )
}

/** @param onChoose null for one that isn't the person's to choose. */
@Composable
private fun AnOption(option: OptionRow, isOn: Boolean, onChoose: (() -> Unit)?, press: Press = Press.Yes, next: Words? = null, longestNext: Words? = null) = Option(
    own(option.label), isOn, onChoose, option.description?.takeIf { it.isNotBlank() }?.let(::own), press, option.tradeoff?.takeIf { it.isNotBlank() }?.let(::own),
    if (option.isRecommended) say(R.string.ask_recommended) else null, next, longestNext,
)

/** What becomes of the notes on a document with this answer. It's said before anything is sent. */
private fun PageScope.along(on: OnQuestionPage, option: Leaves? = null) {
    val along = on.page.document?.along ?: Along.Nothing
    val usual = QuestionWords.along(along)
    val words = if (option != null && (along == Along.Nothing || along is Along.Go)) QuestionWords.along(Along.Go(option.notes)) else usual
    if (words == null && usual == null) return
    item("along") {
        when {
            along is Along.NotSent && words != null -> Wash(null) {
                Paragraph(say(words), tone = Tone.Ink)
                QuestionWords.alongProblem(along, on.page.computer)?.let { Paragraph(say(it), tone = Tone.Ink) }
                SmallButton(say(R.string.along_without), { on.does(OnQuestion.WithoutNotes) })
            }
            usual != null && usual != words -> NoteInRoomOf(words, usual)
            words != null -> Note(say(words))
        }
    }
}

/** Reserve the usual note's space so the field stays put, without drawing or reading that note aloud. */
@Composable
private fun NoteInRoomOf(words: Sentence?, usual: Sentence) = Layout({
    Box(Modifier.clearAndSetSemantics {}) { Note(say(usual)) }
    words?.let { Note(say(it)) }
}) { lines, constraints ->
    val room = lines[0].measure(constraints)
    val note = lines.getOrNull(1)?.measure(constraints)
    layout(maxOf(room.width, note?.width ?: 0), maxOf(room.height, note?.height ?: 0)) { note?.place(0, 0) }
}

// ---- A form ----

private fun PageScope.form(on: OnQuestionPage, form: Answering.Form) {
    val page = on.page
    QuestionWords.earlier(form)?.let { words -> item("earlier") { Earlier(words, form.earlier) } }
    section(say(if (form.questions.size == 1) R.string.ask_your_answer else R.string.ask_your_answers))
    for (row in form.questions) item("form ${row.id}") { Asks(on, row) }
    along(on)
    val photos = page.answerPhotos
    if (photos != null) item("photos") {
        Column(Modifier.padding(horizontal = 16.dp)) {
            beside(on, PhotosOf.Answer, photos)?.invoke()
            AddPhotos(on, PhotosOf.Answer, photos)
        }
    }
    item("send") {
        Box(Modifier.padding(top = 6.dp)) { MainButton(say(sendWords(page, isForm = true)), { on.does(OnQuestion.Send(page.number)) }, pressToSend(on, What.Answer, PhotosOf.Answer)) }
    }
}

/** The rounds that were answered before, folded until somebody wants to see them. */
@Composable
private fun Earlier(words: Sentence, rounds: List<Round>) {
    var isOpen by rememberSaveable { mutableStateOf(false) }
    RowsCard {
        RowPart(say(words), end = End.Down, onTap = { isOpen = !isOpen })
        if (isOpen) for (round in rounds) for (item in round.items) Recorded(item)
    }
}

@Composable
private fun Asks(on: OnQuestionPage, row: FormRow) {
    val press = if (on.page.sending?.what == What.Answer || on.page.state == State.Unsure) Press.UnderWay else Press.Yes
    val problem = row.problem?.takeIf { it.isSaid }?.let { say(QuestionWords.problem(it, on.page.computer)) }
    val title = own(row.title)
    val subtitle = row.subtitle?.takeIf { it.isNotBlank() }?.let(::own)
    Column {
        when (val field = row.field) {
            is FormField.Options -> {
                Above(title, subtitle)
                Options(on, row.id, field, press)
                if (field.ownIsOn) FieldPart(
                    say(R.string.ask_write_own), field.own.shown(on.opening), { text, number -> on.does(OnQuestion.Typed(Field.Own(row.id), number, text)) }, wrong = problem, isLong = true,
                    press = if (field.own.locked) Press.UnderWay else Press.Yes, speaks = on.speaks?.into(Field.Own(row.id)),
                )
                else if (problem != null) Wrong(problem)
            }
            is FormField.Text -> FieldPart(
                title, field.field.shown(on.opening), { text, number -> on.does(OnQuestion.Typed(Field.Question(row.id), number, text)) }, subtitle, problem,
                isLong = field.limit > ONE_LINE, press = if (field.field.locked) Press.UnderWay else Press.Yes, speaks = on.speaks?.into(Field.Question(row.id)),
            )
            is FormField.Number -> Row(Modifier.padding(end = 12.dp), Arrangement.spacedBy(0.dp), Alignment.CenterVertically) {
                Box(Modifier.weight(1f)) {
                    FieldPart(
                        title, field.field.shown(on.opening), { text, number -> on.does(OnQuestion.Typed(Field.Question(row.id), number, text)) },
                        field.unit?.takeIf { it.isNotBlank() }?.let(::own) ?: subtitle, problem, typed = Typed.Amount, press = if (field.field.locked) Press.UnderWay else Press.Yes,
                    )
                }
                Step(on, row, Sign.Minus, R.string.ask_number_down, up = false, field.canGoDown, press)
                Step(on, row, Sign.Plus, R.string.ask_number_up, up = true, field.canGoUp, press)
            }
            is FormField.Recommended -> {
                Above(title, subtitle)
                Card { Paragraph(own(field.text), tone = Tone.Ink) }
                QuestionWords.newer(field)?.let { Note(say(it)) }
            }
        }
    }
}

/** A question of a form that another Fonso answers: what it asks, and between what one can choose. */
@Composable
private fun AsksAnother(row: FormRow) = Column {
    val field = row.field
    val unit = (field as? FormField.Number)?.unit
    Above(own(row.title), (unit ?: row.subtitle)?.takeIf { it.isNotBlank() }?.let(::own))
    when (field) {
        is FormField.Options -> RowsCard { for (one in field.options) RowPart(own(one.label), one.detail?.takeIf { it.isNotBlank() }?.let(::own)) }
        is FormField.Recommended -> Card { Paragraph(own(field.text), tone = Tone.Ink) }
        is FormField.Text, is FormField.Number -> Unit
    }
}

/** The longest text for which one line is enough. */
private const val ONE_LINE = 200L

@Composable
private fun Step(on: OnQuestionPage, row: FormRow, sign: Sign, name: Int, up: Boolean, can: Boolean, press: Press) =
    RoundButton(sign, say(name), { on.does(OnQuestion.Stepped(row.id, up)) }, if (can) press.takeIf { it == Press.Yes } ?: Press.Not(say(R.string.cant_busy)) else Press.Not(say(R.string.problem_out_of_range)))

@Composable
private fun Above(title: Words, subtitle: Words?) = Column(Modifier.padding(start = 22.dp, end = 22.dp, top = 4.dp, bottom = 8.dp)) {
    Paragraph(title, Letters.Title)
    if (subtitle != null) Paragraph(subtitle)
}

@Composable
private fun Wrong(words: Words) = Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { Paragraph(words, Letters.Small, Tone.Brick) }

@Composable
private fun Options(on: OnQuestionPage, id: String, field: FormField.Options, press: Press) = RowsCard {
    fun mark(isOn: Boolean) = if (field.several) Start.ACheck(isOn) else Start.AChoice(isOn)
    for (one in field.options) RowPart(
        own(one.label), one.detail?.takeIf { it.isNotBlank() }?.let(::own), mark(one.isChosen),
        onTap = { on.does(if (field.several) OnQuestion.Ticked(id, one.id, !one.isChosen) else OnQuestion.Chose(id, one.id)) }, press = press,
    )
    RowPart(say(R.string.ask_write_own), start = mark(field.ownIsOn), onTap = { on.does(OnQuestion.OwnWords(id, !field.several || !field.ownIsOn)) }, press = press)
}

/** That nothing is chosen yet is seen, and the button says that something is missing. The other problems are about what was typed. */
private val Problem.isSaid get() = this != Problem.ChooseOne

// ---- Photos ----

@Composable
internal fun AddPhotos(on: OnQuestionPage, of: PhotosOf, photos: Photos) {
    // Android's picker shows them, and in the demo nothing of Android's opens.
    if (!WaysOut.areOpen) return
    val most = (photos.canAdd as? CanAdd.More)?.let { more -> more.count - on.coming.count { it.of == of && it.why == null } } ?: 0
    val press = when {
        most > 0 -> Press.Yes
        else -> Press.Not(say((photos.canAdd as? CanAdd.No)?.let { QuestionWords.photo(it.why) } ?: Sentence(R.string.photos_enough, null, emptyList())))
    }
    RoundButton(Sign.Picture, say(R.string.photos_add), { on.goes(ToQuestion.PickPhotos(of, most)) }, press)
}

/** The photos beside a field, and why one of them couldn't go. Null when there are none. */
internal fun beside(on: OnQuestionPage, of: PhotosOf, photos: Photos?): (@Composable () -> Unit)? {
    val coming = on.coming.filter { it.of == of }
    if (photos?.photos.isNullOrEmpty() && coming.isEmpty()) return null
    return {
        Column(Modifier.padding(vertical = 4.dp)) {
            PhotosPart {
                for (one in photos?.photos.orEmpty()) PhotoTile(
                    on.pictures.picture(one.storedAs), own(one.name), say(R.string.photo_remove),
                    if (photos?.canRemove == true) ({ on.goes(ToQuestion.RemovePhoto(of, one.id)) }) else null, isWrong = one.problem != null,
                )
                for (one in coming) if (one.why == null) PhotoTile(null, say(R.string.attachment_other), say(R.string.photo_remove), { on.goes(ToQuestion.ForgetPhoto(one.number)) })
            }
            for (one in photos?.photos.orEmpty()) one.problem?.let { Paragraph(say(QuestionWords.photo(it, on.page.computer)), Letters.Small, Tone.Brick) }
            for (one in coming) one.why?.let { why ->
                Paragraph(say(why), Letters.Small, Tone.Brick)
                SmallButton(say(R.string.done), { on.goes(ToQuestion.ForgetPhoto(one.number)) })
            }
        }
    }
}
