package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State as Shown
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.ImageBitmap
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.chat.Answer
import io.cortexkit.alfonso.bridge.chat.ArrivalOpens
import io.cortexkit.alfonso.bridge.chat.Call
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.Changes
import io.cortexkit.alfonso.bridge.chat.File
import io.cortexkit.alfonso.bridge.chat.Letter
import io.cortexkit.alfonso.bridge.chat.Note
import io.cortexkit.alfonso.bridge.chat.Notice
import io.cortexkit.alfonso.bridge.chat.OnRefused
import io.cortexkit.alfonso.bridge.chat.Person
import io.cortexkit.alfonso.bridge.chat.Picture
import io.cortexkit.alfonso.bridge.chat.Question
import io.cortexkit.alfonso.bridge.chat.Remark
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Stands
import io.cortexkit.alfonso.bridge.chat.VoiceCall
import io.cortexkit.alfonso.bridge.chat.Who
import io.cortexkit.alfonso.bridge.display.Below
import io.cortexkit.alfonso.bridge.display.Form
import io.cortexkit.alfonso.bridge.display.RowCard
import io.cortexkit.alfonso.bridge.documents.Shape
import io.cortexkit.alfonso.bridge.documents.Shows
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.outbox.Command
import io.cortexkit.alfonso.bridge.outboxwords.Help
import io.cortexkit.alfonso.bridge.programs.ExplanationPlace
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.AskCard
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.CallCard
import io.cortexkit.alfonso.ui.CardMark
import io.cortexkit.alfonso.ui.ChangedLine
import io.cortexkit.alfonso.ui.ChangesCard
import io.cortexkit.alfonso.ui.ChatFile
import io.cortexkit.alfonso.ui.ChatPictures
import io.cortexkit.alfonso.ui.ClosedAskCard
import io.cortexkit.alfonso.ui.EarlierLine
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.InGrid
import io.cortexkit.alfonso.ui.InLetter
import io.cortexkit.alfonso.ui.InTalk
import io.cortexkit.alfonso.ui.LetterCard
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.ProblemButton
import io.cortexkit.alfonso.ui.ProblemCard
import io.cortexkit.alfonso.ui.ProblemContent
import io.cortexkit.alfonso.ui.ProblemMark
import io.cortexkit.alfonso.ui.Sender
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.TalkWait
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.WorkBelow
import io.cortexkit.alfonso.ui.WorkEnd
import io.cortexkit.alfonso.ui.WorkLine
import io.cortexkit.alfonso.ui.WorkWords
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.things.OutboxDetails
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.things.onMessage
import io.cortexkit.alfonso.ui.things.outboxLink
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberMenuPlace
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.approvalHeadline
import io.cortexkit.alfonso.words.ChatWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.StepWords
import io.cortexkit.alfonso.words.size

// The rows that aren't words of a message: the work, the cards, the files, and a message that hasn't gone out.

/** Where the small pictures of a chat come from. */
@Stable
interface ChatPicturesFrom {
    /**
     * The picture, or null until it's there. It never waits for the storage.
     *
     * @param stored where the core has put it.
     */
    fun picture(stored: Stored): Shown<ImageBitmap?>

    /** One of the person's own photos while it's still on this phone. @param id the name that the message has for it. */
    fun own(id: io.cortexkit.alfonso.bridge.outbox.FileId): Shown<ImageBitmap?>
}

/** How a Fonso looks that a row names. Null for one that nobody knows. */
fun interface FacesOf {
    fun face(id: String): FaceOf?
}

internal fun io.cortexkit.alfonso.bridge.chat.Tone.shown(): Tone = when (this) {
    io.cortexkit.alfonso.bridge.chat.Tone.Quiet -> Tone.Soft
    io.cortexkit.alfonso.bridge.chat.Tone.Plain -> Tone.Ink
    io.cortexkit.alfonso.bridge.chat.Tone.Good -> Tone.Moss
    io.cortexkit.alfonso.bridge.chat.Tone.Careful -> Tone.Amber
    io.cortexkit.alfonso.bridge.chat.Tone.Bad -> Tone.Brick
    io.cortexkit.alfonso.bridge.chat.Tone.Model -> Tone.Link
}

// ---- Work ----

@Composable
internal fun CallOf(call: Call, isFirst: Boolean, known: InPieces) {
    val opens = call.call?.let { name -> { known.goes(ToChat.Step(name)) } }
    val dropped = if (call.dropped) say(R.string.chat_dropped) else null
    val card = call.card
    if (card != null) return CardOf(card, call.form, isFirst, plainEnd(call), call.body, dropped, opens, call.unanswered)
    WorkLine(
        call.sign.shown(), if (call.code) exact(call.title) else own(call.title), call.detail.takeIf { it.isNotEmpty() }?.let(::own), plainEnd(call), hasLine = false, call.failed && !call.unanswered, call.code, call.cutMiddle, dropped,
        belowOf(call.form, call.body?.plain()?.let(::own)), opens,
    )
}

/** What the end of the line says when the tool's maker leaves it to the app. */
@Composable
private fun plainEnd(call: Call): WorkEnd? {
    StepWords.unanswered(call)?.let { return WorkEnd.Said(say(it), Tone.Soft) }
    return when (val state = call.state) {
        CallState.Over -> call.took.takeIf { it.isNotEmpty() }?.let { WorkEnd.Said(own(it)) }
        CallState.Runs, CallState.RunsBehind -> WorkEnd.Runs(say(StepWords.state(state) ?: return null), call.began)
        is CallState.Changed -> WorkEnd.Lines(say(ChatWords.added(state.added)), say(ChatWords.removed(state.removed)))
        is CallState.Ended -> WorkEnd.Said(own(state.remark.text), state.remark.tone.shown())
    }
}

private fun belowOf(form: Form, words: Words?, isCode: Boolean = false): WorkBelow? = when (val below = form.below) {
    Below.Nothing -> null
    is Below.Lines -> WorkBelow(below.count.toInt(), isCode, hasGround = false, words)
    is Below.Code -> WorkBelow(below.lines.toInt(), isCode = true, hasGround = true, words)
}

/** The row as the maker of the tool draws it, in the height that it has already. */
@Composable
private fun CardOf(card: RowCard, form: Form, isFirst: Boolean, plain: WorkEnd?, body: Written?, dropped: Words?, opens: (() -> Unit)?, unanswered: Boolean) = WorkLine(
    card.sign.shown(), own(card.title), card.detail.takeIf { it.isNotEmpty() }?.let(::own), card.end?.takeUnless { unanswered }?.let { endOf(it.parts) } ?: plain,
    hasLine = !isFirst, card.failed && !unanswered, cutsMiddle = card.cutMiddle, dropped = dropped,
    below = belowOf(form, card.below?.let { parts -> linesOf(parts).takeIf { it.isNotEmpty() }?.joinToString("\n")?.let(::own) } ?: body?.plain()?.let(::own), card.below?.any(::isCode) == true), onTap = opens,
)

/** What a module has told the Fonso, in the middle of its work. */
@Composable
internal fun ModuleSays(note: Note) = WorkWords(Sign.Bell, note.from?.let(::own), own(note.text))

// ---- What reached the Fonso ----

@Composable
internal fun Letters(delivery: Pair<String, String>?, letters: List<Letter>, known: InPieces) {
    val how = delivery?.let { (how, time) -> dotted(listOf(how, time).filter { it.isNotEmpty() }.map(::own)) }
    LetterCard(letters.map { inLetter(it, known, null) }, how.takeUnless { letters.all { it.from == Who.Mail } })
}

/** The message of a module that has a view of its own. A tap opens its page. */
@Composable
internal fun NoticeOf(notice: Notice, known: InPieces) {
    val opens = { known.goes(ToChat.Step(notice.call)) }
    val how = notice.delivery?.let { (how, time) -> dotted(listOf(how, time).filter { it.isNotEmpty() }.map(::own)) }
    val card = notice.card ?: return LetterCard(listOf(inLetter(notice.letter, known, opens)), how)
    val letter = inLetter(notice.letter, known, opens)
    val marks = card.end?.let { endOf(it.parts) }?.let { end ->
        when (end) {
            is WorkEnd.Boxes -> end.marks
            is WorkEnd.Said -> listOf(CardMark(end.words, end.tone))
            is WorkEnd.Lines, is WorkEnd.Runs -> emptyList()
        }
    }
    val words = card.below?.let(::linesOf)?.takeIf { it.isNotEmpty() }?.joinToString("\n")?.let(::own)
    LetterCard(
        listOf(InLetter(letter.from, letter.to, letter.time, marks ?: letter.marks, own(listOf(card.title, card.detail).filter { it.isNotEmpty() }.joinToString("  ")), null, words ?: letter.words, opens)), how,
    )
}

@Composable
private fun inLetter(letter: Letter, known: InPieces, instead: (() -> Unit)?): InLetter {
    val time = letter.time.takeIf { it.isNotEmpty() }?.let(::own)
    val from = sender(letter.from, known, letter)
    if (letter.from == Who.Mail) return InLetter(from, null, time, emptyList(), null, null, null, null)
    val urgent = say(R.string.room_urgent)
    val marks = listOfNotNull(CardMark(urgent, Tone.Amber).takeIf { letter.urgent }, letter.ended?.mark(), letter.status?.mark())
    val opens = instead ?: leads(letter)?.let { place -> { known.goes(place) } }
    val approval = (letter.opens as? ArrivalOpens.Approval)?.id?.let { known.approvals[it] }
    return InLetter(
        from, letter.to?.let { sender(it, known, letter) }, time, marks, letter.subject?.takeIf { it.isNotBlank() }?.let(::own),
        letter.lead?.takeIf { it.isNotBlank() }?.let(::own), approval?.approvalHeadline() ?: letter.words.plain()?.let(::own), opens,
    )
}

/** Where a tap on it leads. Null when there's nothing but its own words. */
private fun leads(letter: Letter): ToChat? {
    letter.peer?.let { return ToChat.Thread(it) }
    return when (val opens = letter.opens) {
        ArrivalOpens.Words -> null
        is ArrivalOpens.Ask -> ToChat.Question(QuestionId(opens.id))
        is ArrivalOpens.Approval -> ToChat.Approval(ApprovalId(opens.id))
        is ArrivalOpens.Conversation, is ArrivalOpens.Sent, is ArrivalOpens.Room, is ArrivalOpens.Work, is ArrivalOpens.Sidekick, is ArrivalOpens.Command -> ToChat.Arrival(opens)
    }
}

private fun Remark.mark() = CardMark(own(text), if (tone == io.cortexkit.alfonso.bridge.chat.Tone.Plain) Tone.Soft else tone.shown())

private fun sender(who: Who, known: InPieces, letter: Letter): Sender = when (who) {
    is Who.Fonso -> Sender(own(who.name), who.id?.let(known.faces::face) ?: FaceOf(null))
    is Who.Worker -> Sender(own(who.kind), null, Sign.Tool)
    is Who.Other -> Sender(own(who.name ?: who.what), null, Sign.Bell)
    Who.Mail -> Sender(own(letter.words.plain().orEmpty()), null, Sign.Mail)
}

@Composable
internal fun VoiceCallOf(call: VoiceCall, known: InPieces) = CallCard(own(call.title), own(call.under), call.call?.let { name -> { known.goes(ToChat.Step(name)) } })

// ---- Questions, changes ----

@Composable
internal fun QuestionOf(question: Question, known: InPieces) {
    val opens = question.id?.let { id -> { known.goes(ToChat.Question(QuestionId(id))) } }
    val words = own(question.question)
    // Of one that stands further down once more, the heading is the whole line, with the question.
    if (question.isEarlier) return EarlierLine(Sign.Question, own(question.heading), opens, oneLine = true)
    val heading = question.heading.takeIf { it.isNotBlank() }?.let(::own)
    val marks = listOfNotNull(question.count?.let { CardMark(own(it)) })
    val stands = question.stands.takeIf { it.isNotBlank() }?.let(::own)
    if (question.waits == true) return InTalk { AskCard(words, opens, marks = marks, by = heading, end = stands) }
    val answers = question.answers.joinToString("\n") { (of, answer) -> if (of == null) answer else "$of\n$answer" }.takeIf { it.isNotBlank() }
    InTalk { ClosedAskCard(words, answers?.let(::own), stands, isAnswered = answers != null, opens, heading, quiet = true) }
}

@Composable
internal fun AnswerOf(answer: Answer, known: InPieces) {
    val opens = answer.question?.let { id -> { known.goes(ToChat.Question(QuestionId(id))) } }
    val words = answer.words?.plain()
    val name = say(io.cortexkit.alfonso.words.fonsoName(known.around.name))
    LetterCard(listOf(InLetter(Sender(name, known.around.face), null, null, emptyList(), answer.earlier?.takeIf { it.isNotBlank() }?.let(::own), null, words?.let(::own), opens)))
}

@Composable
internal fun ChangesOf(changes: Changes, known: InPieces) = ChangesCard(
    dotted(listOf(changes.repo, changes.change).filter { it.isNotBlank() }.map(::own)), say(ChatWords.added(changes.added)), say(ChatWords.removed(changes.removed)),
    changes.files.map { ChangedLine(own(it.what), exact(it.path), say(ChatWords.added(it.added)), say(ChatWords.removed(it.removed))) }, changes.more?.takeIf { it.isNotBlank() }?.let(::own),
    changes.artifact?.let { artifact -> { known.goes(ToChat.Changes(artifact)) } },
)

// ---- Files ----

/** The files of a message, or what the Fonso has sent: pictures and videos together, and below them each other file by itself. */
@Composable
internal fun FilesOf(row: Row, what: What.Files, known: InPieces) {
    val isOwn = row.says !is Says.Pictures
    val all: List<OneFile> = when (val says = row.says) {
        is Says.Person -> says.person.files.map(::OneFile)
        is Says.Own -> says.own.files.map(::OneFile)
        is Says.Pictures -> says.pictures.map(::OneFile)
        else -> return
    }
    val seen = all.filter { it.isSeen }
    androidx.compose.foundation.layout.Column {
        if (seen.isNotEmpty()) ChatPictures(seen.mapIndexed { at, file -> inGrid(file, what.looks?.getOrNull(at), known) }, isOwn, if (what.isFirst) above(isOwn) else HALF)
        all.filterNot { it.isSeen }.forEachIndexed { at, file ->
            val about = listOfNotNull(file.address?.let(::hostOf)?.let(::own), file.bytes?.let { say(size(it)) }, file.note?.let(::own))
            ChatFile(
                if (file.address != null) Sign.Link else Sign.File, file.name?.let(::own) ?: file.address?.let(::exact) ?: say(if (file.address != null) R.string.attachment_link else R.string.attachment_file),
                about.takeIf { it.isNotEmpty() }?.let(::dotted), isOwn, file.leads(known), file.sent, if (at == 0 && seen.isEmpty() && what.isFirst) above(isOwn) else HALF,
            )
        }
    }
}

private fun above(isOwn: Boolean) = if (isOwn) androidx.compose.ui.unit.Dp(14f) else androidx.compose.ui.unit.Dp(12f)
private val HALF = androidx.compose.ui.unit.Dp(6f)

private fun hostOf(address: String) = address.substringAfter("://", "").substringBefore('/').takeIf { it.isNotEmpty() }

/** What the files of the person and those of a Fonso have in common. */
private class OneFile(
    val name: String?, val mime: String?, val bytes: Long?, val size: Pair<Long, Long>?, val isSeen: Boolean, val isVideo: Boolean, val length: Long?, val address: String?, val note: String?,
    val own: io.cortexkit.alfonso.bridge.outbox.FileId?, val sent: Float?, val opens: io.cortexkit.alfonso.bridge.chat.FileOpens?,
) {
    constructor(file: File) : this(
        file.name.takeIf { it.isNotBlank() }, file.mime, file.bytes, file.size, isSeen = file.mime?.let { it.startsWith("image/") || it.startsWith("video/") } == true, isVideo = file.mime?.startsWith("video/") == true,
        length = null, address = null, note = null, own = file.own, sent = file.sent?.let { sent -> file.bytes?.takeIf { it > 0 }?.let { sent.toFloat() / it } }, opens = file.opens,
    )

    constructor(picture: Picture) : this(
        picture.name?.takeIf { it.isNotBlank() }, picture.mime, picture.bytes, picture.size, isSeen = picture.kind == "image" || picture.kind == "video", isVideo = picture.kind == "video", picture.length,
        picture.url.takeIf { picture.kind == "link" }, picture.note, own = null, sent = null, opens = picture.opens,
    )

    fun leads(known: InPieces): (() -> Unit)? = when {
        address != null -> ({ known.goes(ToChat.Web(address)) })
        opens != null -> ({ known.goes(ToChat.File(opens)) })
        else -> null
    }
}

@Composable
private fun inGrid(file: OneFile, looks: PictureShows?, known: InPieces): InGrid {
    val small = looks?.small
    val shows = small?.shows
    val stored = (shows as? Shows.Picture)?.stored
    // The phone's own copy stands there until the one from the computer is there, so nothing blinks.
    val picture = remember(stored, file.own, known.pictures) { stored?.let(known.pictures::picture) ?: file.own?.let(known.pictures::own) }
    val form = (small?.shape as? Shape.Of)?.let { it.width to it.height } ?: small?.video?.let { it.width to it.height } ?: file.size
    val name = file.name?.let(::own) ?: say(if (file.isVideo) R.string.doc_video else R.string.doc_picture)
    val length = (small?.video?.length ?: file.length)?.let { say(ChatWords.took(0, it)) }
    return InGrid(
        picture, form?.takeIf { (width, height) -> width > 0 && height > 0 }?.let { (width, height) -> width.toFloat() / height } ?: 1f, name,
        words = when (shows) {
            is Shows.Large -> say(size(shows.bytes))
            Shows.NotThere -> name
            is Shows.Picture, Shows.Nothing, null -> null
        },
        file.isVideo, length, isComing = file.sent != null && file.sent < 1f, file.leads(known),
    )
}

// ---- A message that hasn't gone out ----

/** It waits for something and has done so for a while, or it has stopped. */
internal fun hasProblem(says: Says): Boolean = when (says) {
    is Says.Own -> says.own.let { own -> own.takingBack == null && !own.showsWaitStrip &&
        (own.standing.stands == MessageLook.Waiting || own.standing.stands == MessageLook.Stopped) }
    is Says.Person -> !says.person.isTakenBack && (says.person.stands == Stands.Failed || says.person.stands == Stands.Unknown)
    else -> false
}

@Composable
internal fun ProblemOf(row: Row, known: InPieces, inStrip: Boolean = false) {
    val place = rememberMenuPlace()
    var isOpen by remember { mutableStateOf(false) }
    when (val says = row.says) {
        is Says.Own -> {
            val own = says.own
            val standing = own.standing
            val reason = standing.says ?: return
            val cardId = io.cortexkit.alfonso.bridge.programs.CardId(own.id.text)
            val missing = own.programCard != null
            val programs = known.programs?.takeIf { missing }
            val title = say(reason.title)
            val words = if (inStrip || isOpen) reason.text?.let { say(it) } else null
            if (inStrip) TalkWait(words ?: title, place) { isOpen = true } else ProblemMark(title, place) { isOpen = true }
            if (!isOpen) return
            val card = programs?.cards?.get(cardId)
            val program = if (card != null && programs != null) programs.problem(card) else null
            fun does(what: OnMessage) = { known.does(OnChatPage.Message(own.id, what)) }
            val needsModel = own.offersModels
            val chooseModel = if (needsModel) ProblemButton(say(R.string.offer_choose_model), ButtonLook.Dark) { known.goes(ToChat.Models) } else null
            val commands = standing.buttons.mapNotNull { (command, label) ->
                val action = command.onMessage() ?: return@mapNotNull null
                if (command == Command.SendAgain && missing && program?.sendAgain != true) return@mapNotNull null
                if (own.takeBackFirst && !known.offered.takesBackWaiting && command in listOf(Command.Edit, Command.Delete)) return@mapNotNull null
                val look = when {
                    command == Command.Delete -> ButtonLook.DangerPlain
                    command == Command.TryNow || command == Command.Edit && own.editFirst -> ButtonLook.Dark
                    command == Command.SendAgain && !needsModel && program?.button == null && !own.editFirst && standing.buttons.none { it.first == Command.TryNow } -> ButtonLook.Dark
                    else -> ButtonLook.Plain
                }
                command to ProblemButton(say(label), look, does(action))
            }
            val (tries, rest) = commands.partition { it.first == Command.TryNow }
            // Correcting an oversized message is more useful than trying the same words again.
            val (primaryEdit, others) = rest.partition { own.editFirst && it.first == Command.Edit }
            val buttons = listOfNotNull(program?.button) + tries.map { it.second } + listOfNotNull(chooseModel) +
                primaryEdit.map { it.second } + others.map { it.second }
            val hasProgramButton = card != null && !card.couldNotBeRead && card.line.button != null
            val help = reason.helps.takeUnless { it is Help.InstallProgram && hasProgramButton }
            val models = if (chooseModel == null) ({ known.goes(ToChat.Models) }) else null
            val link = outboxLink(help, own.helpOn, known.outboxActions, models)
            val hasDetails = standing.stands == MessageLook.Stopped && (!standing.code.isNullOrBlank() || !reason.details.isNullOrBlank())
            val explanation = program?.explanation
            ProblemCard(
                program?.title ?: title, if (program == null) words else program.words, buttons, place, { isOpen = false },
                note = program?.note ?: if (own.warnTwoCopies) say(ChatWords.twoCopies(known.around.name)) else null,
                help = link,
                details = if (hasDetails) say(R.string.details) else null,
                diagnostics = if (hasDetails) ProblemContent {
                    OutboxDetails(standing.code, reason.details, known.outboxActions, showDetails = true)
                } else null,
                onSight = programs?.let { { seen -> it.inSight(cardId, seen) } }, progress = program?.progress,
                explanation = explanation?.let { cause ->
                    ProblemContent {
                        val trouble = cause.trouble.takeUnless { program?.button != null && it.step is Leads.InstallProgram }
                            ?: cause.trouble.copy(step = null)
                        TroubleLines(trouble.copy(details = null), known.troubleActions, inCard = true, showSays = cause.place == ExplanationPlace.Reason)
                    }
                },
            )
        }
        is Says.Person -> {
            val person = says.person
            val title = person.says?.takeIf { it.isNotBlank() }?.let(::own) ?: say(ChatWords.stands(person.stands))
            ProblemMark(title, place) { isOpen = true }
            if (isOpen) ProblemCard(
                title, person.why?.takeIf { it.isNotBlank() }?.let(::own),
                person.canDo().map { what -> ProblemButton(wordsFor(what), if (what == OnRefused.SendAgain) ButtonLook.Dark else if (what == OnRefused.Delete) ButtonLook.DangerPlain else ButtonLook.Plain, known.about(row, person, what)) },
                place, { isOpen = false },
            )
        }
        else -> Unit
    }
}

/**
 * What can be done about a message of another device that couldn't be sent, in the order of the buttons. The core has nothing to offer for a few of them,
 * and those can still be taken away.
 */
private fun Person.canDo(): List<OnRefused> = if (isTakenBack || stands != Stands.Failed && stands != Stands.Unknown) emptyList() else offers.ifEmpty { listOf(OnRefused.Delete) }

@Composable
private fun wordsFor(what: OnRefused): Words = say(
    when (what) {
        OnRefused.SendAgain -> R.string.offer_send_again
        OnRefused.ChooseModel -> R.string.offer_choose_model
        OnRefused.Edit -> R.string.offer_edit
        OnRefused.Delete -> R.string.delete
    },
)

/** "Send again" and "Edit" are for the message itself, as for one of this phone. "Delete" is for its row, and the list of models changes nothing about it. */
private fun InPieces.about(row: Row, person: Person, what: OnRefused): () -> Unit = {
    when (what) {
        OnRefused.SendAgain -> person.id?.let { does(OnChatPage.Message(it, OnMessage.SendAgain)) }
        OnRefused.Edit -> person.id?.let { does(OnChatPage.Message(it, OnMessage.Edit)) }
        OnRefused.ChooseModel -> goes(ToChat.Models)
        OnRefused.Delete -> does(OnChatPage.Chat(OnChat.TakesBack(row.key)))
    }
}

/** What the menu of a message offers besides, apart from "Copy" and "Quote". */
@Composable
internal fun furtherOffers(row: Row, known: InPieces): List<MenuItem> {
    val again = say(R.string.offer_send_again)
    val edit = say(R.string.offer_edit)
    val delete = say(R.string.delete)
    val models = say(R.string.offer_choose_model)
    val ownLabels = (row.says as? Says.Own)?.own?.standing?.buttons.orEmpty().associate { it.first to say(it.second) }
    return remember(row, known, again, edit, delete, models, ownLabels) {
        when (val says = row.says) {
            is Says.Own -> {
                val own = says.own
                val labels = ownLabels.takeIf { !own.takeBackFirst || known.offered.takesBackWaiting }.orEmpty()
                fun item(words: Words, sign: Sign, what: OnMessage, tone: Tone = Tone.Ink) = { isApart: Boolean -> MenuItem(words, sign, tone = tone, isApart = isApart) { known.does(OnChatPage.Message(own.id, what)) } }
                listOfNotNull(
                    labels[Command.SendAgain]?.let { item(it, Sign.Again, OnMessage.SendAgain) },
                    if (own.offersModels) ({ isApart: Boolean -> MenuItem(models, Sign.Spark, isApart = isApart) { known.goes(ToChat.Models) } }) else null,
                    labels[Command.Edit]?.let { item(it, Sign.Pen, OnMessage.Edit) },
                    labels[Command.Delete]?.let { item(it, Sign.Bin, OnMessage.Delete, Tone.Brick) },
                ).mapIndexed { at, make -> make(at == 0) }
            }
            is Says.Person -> {
                val person = says.person
                val waits = person.offersDelete && !person.isTakenBack && known.offered.takesBackWaiting
                person.canDo().ifEmpty { if (waits) listOf(OnRefused.Delete) else emptyList() }.mapIndexed { at, what ->
                    val does = known.about(row, person, what)
                    when (what) {
                        OnRefused.SendAgain -> MenuItem(again, Sign.Again, isApart = at == 0, onPress = does)
                        OnRefused.ChooseModel -> MenuItem(models, Sign.Spark, isApart = at == 0, onPress = does)
                        OnRefused.Edit -> MenuItem(edit, Sign.Pen, isApart = at == 0, onPress = does)
                        OnRefused.Delete -> MenuItem(delete, Sign.Bin, tone = Tone.Brick, isApart = at == 0, onPress = does)
                    }
                }
            }
            else -> emptyList()
        }
    }
}
