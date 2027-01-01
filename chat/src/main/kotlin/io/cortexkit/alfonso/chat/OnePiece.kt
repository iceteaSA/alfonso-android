package io.cortexkit.alfonso.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row as InRow
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.chat.Above
import io.cortexkit.alfonso.bridge.chat.AllOf
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.ui.AboutLine
import io.cortexkit.alfonso.ui.ChatNote
import io.cortexkit.alfonso.ui.DayLine
import io.cortexkit.alfonso.ui.HeldRow
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.MissingRows
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.NowLine
import io.cortexkit.alfonso.ui.QuotedAbove
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.SlidingRow
import io.cortexkit.alfonso.ui.StretchLine
import io.cortexkit.alfonso.ui.TalkGround
import io.cortexkit.alfonso.ui.TalkPiece
import io.cortexkit.alfonso.ui.TalkSlide
import io.cortexkit.alfonso.ui.TalkStands
import io.cortexkit.alfonso.ui.TalkStopped
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ChatWords
import io.cortexkit.alfonso.ui.things.OutboxActions
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.fonsoName
import io.cortexkit.alfonso.written.OnWords
import io.cortexkit.alfonso.written.WordsInList
import io.cortexkit.alfonso.written.WordsPiece
import kotlinx.coroutines.delay

/** What all pieces have to know. The same object for as long as nothing in it is new, because each of them is drawn anew for another one. */
@Immutable
internal class InPieces(
    val around: AroundChat, val offered: OfferedInChat, val pictures: ChatPicturesFrom, val faces: FacesOf, val texts: WordsInList, val slide: TalkSlide, val keeps: (String) -> Unit,
    val does: (OnChatPage) -> Unit, val goes: (ToChat) -> Unit, val programs: ChatPrograms? = null,
    val approvals: Map<String, io.cortexkit.alfonso.bridge.approvalwords.GlanceWords> = emptyMap(),
    val troubleActions: TroubleActions? = null,
    val outboxActions: OutboxActions? = null,
)

@Composable
internal fun OnePiece(piece: Piece, known: InPieces, isLit: Boolean, onLit: () -> Unit) {
    SideEffect { Counts.now?.let { it.composed++ } }
    if (isLit) LaunchedEffect(Unit) {
        delay(LIT.toLong())
        onLit()
    }
    val time = timeOf(piece.row)
    SlidingRow(known.slide, time.takeIf { piece.hasTime }) {
        when (val what = piece.what) {
            is What.Text -> Text(piece.row, what, time, known, isLit)
            is What.Quote -> OnIts(piece.row, what.on, known, isLit, isEnd = piece.hasTime) { QuotedAbove(own(what.text)) }
            is What.About -> AboutLine(own(what.text), Sign.HangUp)
            is What.Files -> FilesOf(piece.row, what, known)
            What.Standing -> Standing(piece.row, known)
            What.Stopped -> TalkStopped(say(R.string.chat_stopped))
            What.Earlier -> MissingRows(say(R.string.chat_earlier), isComing = true) {}
            What.NotBackedUp -> Note(say(ChatWords.notBackedUp(known.around.computer)))
            is What.Day -> Day(what.at)
            is What.Whole -> Whole(piece, what, known)
        }
    }
}

@Composable
private fun Day(at: Long) {
    val clock = clock()
    timed { now -> clock.dayName(at, now) }?.let { DayLine(it) }
}

/** When it was said, as the core writes it. Null for something without a time, and while it's still being written. */
@Composable
private fun timeOf(row: Row): Words? {
    val time = when (val says = row.says) {
        is Says.Person -> says.person.time
        is Says.Own -> says.own.time
        is Says.Words -> says.words.time
        is Says.Note -> says.note.time
        else -> ""
    }
    return if (time.isEmpty()) null else own(time)
}

/** One piece of a bubble, of a box, or of the page. */
@Composable
private fun OnIts(row: Row, on: OnGround, known: InPieces, isLit: Boolean, isEnd: Boolean, content: @Composable () -> Unit) {
    val density = LocalDensity.current
    val isOwn = on.ground == TalkGround.Own
    TalkPiece(
        on.ground, on.isFirst, on.isLast, on.width, with(density) { on.above.toDp() }, held = if (isOwn) heldBy(row, known) else emptyList(), whose = row.key, isLit = isLit,
        start = if (isOwn && isEnd && hasProblem(row.says)) ({ ProblemOf(row, known) }) else null, content = content,
    )
}

@Composable
private fun Text(row: Row, what: What.Text, time: Words?, known: InPieces, isLit: Boolean) {
    val density = LocalDensity.current
    val isOwn = what.on.ground == TalkGround.Own
    val who = if (isOwn) say(R.string.talk_you) else say(fonsoName(known.around.name))
    val isWork = what.on.ground == TalkGround.Work
    val dropped = (row.says as? Says.Thinking)?.dropped == true
    OnIts(row, what.on, known, isLit, what.ends) {
        val words = @Composable {
            Column(if (what.gap > 0) Modifier.padding(top = with(density) { what.gap.toDp() }) else Modifier) {
                WordsPiece(known.texts, what.part, if (!what.begins || isWork) null else if (time == null) who else dotted(listOf(who, time))) { on -> known.hears(row, on) }
            }
        }
        if (!isWork) return@OnIts words()
        InRow(
            Modifier.padding(top = if (what.begins) IN_WORK.dp else 0.dp, bottom = if (what.ends) IN_WORK.dp else 0.dp).then(if (dropped) Modifier.alpha(0.55f) else Modifier),
            Arrangement.spacedBy(8.dp),
        ) {
            Box(Modifier.width((BESIDE_SIGN - 8).dp).padding(top = 2.dp)) { if (what.begins) SignOf(Sign.Bubble, 15.dp, Tone.Soft) }
            words()
        }
    }
}

private fun InPieces.hears(row: Row, on: OnWords) = when (on) {
    // The words of a stopped answer are only words.
    is OnWords.Opens -> if (row.isStopped) Unit else goes(ToChat.Link(on.target))
    is OnWords.Fonso -> goes(ToChat.Fonso(FonsoId(on.id)))
    is OnWords.ShowsAll -> goes(ToChat.Whole(row.key, AllOf.Block(on.block, on.within)))
    is OnWords.Diagram -> goes(ToChat.Whole(row.key, AllOf.Block(on.block, on.within)))
}

/** What a long press on a message of the person offers. What can't be done isn't there. */
@Composable
private fun heldBy(row: Row, known: InPieces): List<MenuItem> {
    val text = when (val says = row.says) {
        is Says.Person -> says.person.text
        is Says.Own -> says.own.text
        else -> return emptyList()
    }
    val copy = say(R.string.copy)
    val quote = say(R.string.written_quote)
    val further = furtherOffers(row, known)
    return remember(text, known, copy, quote, further) {
        listOfNotNull(
            MenuItem(copy, Sign.Copy) { known.goes(ToChat.Copy(text)) }.takeIf { text.isNotBlank() },
            MenuItem(quote, Sign.Reply) { known.goes(ToChat.Quote(text)) }.takeIf { text.isNotBlank() && known.offered.quotes },
        ) + further
    }
}

/** How a message stands, below it. */
@Composable
private fun Standing(row: Row, known: InPieces) = when (val says = row.says) {
    is Says.Own -> {
        val message = says.own
        val back = message.takingBack
        val accountWait = message.accountWait
        when {
            back != null -> TalkStands(say(ChatWords.takingBack(back)), isUnderWay = true)
            accountWait != null && message.showsState -> TalkStands(own(accountWait))
            message.showsWaitStrip -> ProblemOf(row, known, inStrip = true)
            message.showsWaitSummary -> message.standing.says?.let { TalkStands(say(it.text ?: it.title)) } ?: Unit
            else -> message.standing.says?.title?.let { TalkStands(say(it), isUnderWay = message.standing.stands == MessageLook.OnItsWay) } ?: Unit
        }
    }
    is Says.Person -> {
        val person = says.person
        val back = ChatWords.takenBack(person)
        if (back != null) TalkStands(say(back), isUnderWay = person.isTakenBack, tone = if (person.stays == null) Tone.Soft else Tone.Brick)
        else TalkStands(person.says?.takeIf { it.isNotBlank() }?.let(::own) ?: say(ChatWords.stands(person.stands)))
    }
    else -> Unit
}

@Composable
private fun Whole(piece: Piece, what: What.Whole, known: InPieces) {
    val copy = say(R.string.copy)
    val words = remember(piece.row) { wordsOf(piece.row.says) }
    HeldRow(remember(words, known, copy) { if (words == null) emptyList() else listOf(MenuItem(copy, Sign.Copy) { known.goes(ToChat.Copy(words)) }) }) { Whole(piece, piece.row, what, known) }
}

@Composable
private fun Whole(piece: Piece, row: Row, what: What.Whole, known: InPieces) {
    when (val says = row.says) {
        is Says.Now -> NowLine(say(ChatWords.now(says)))
        is Says.Stretch -> says.stretch.let { stretch ->
            val took = listOfNotNull(stretch.took.takeIf { it.isNotEmpty() }?.let(::own), ChatWords.tokens(stretch)?.let { say(it) })
            StretchLine(own(stretch.done.joinToString(", ")), ChatWords.failed(stretch)?.let { say(it) }, took.takeIf { it.isNotEmpty() }?.let(::dotted), stretch.open) {
                known.keeps(piece.key)
                known.does(OnChatPage.Chat(OnChat.Folds(row.key, !stretch.open)))
            }
        }
        is Says.Call -> InWork(row, what) { CallOf(says.call, what.isFirst, known) }
        is Says.Note -> if (says.note.from != null) InWork(row, what) { ModuleSays(says.note) } else says.note.let { note ->
            ChatNote(own(note.text), note.tone.shown(), note.more?.let(::own), note.said?.let { (who, words) -> own(who) to own(words) }, say(R.string.details))
        }
        is Says.Arrivals -> Letters(says.delivery, says.rows, known)
        is Says.Notice -> NoticeOf(says.notice, known)
        is Says.BetweenFonsos -> Letters(null, listOf(says.letter), known)
        is Says.VoiceCall -> VoiceCallOf(says.voiceCall, known)
        is Says.Question -> QuestionOf(says.question, known)
        is Says.Answer -> AnswerOf(says.answer, known)
        is Says.Changes -> ChangesOf(says.changes, known)
        // All of these are made of pieces, and never come as a whole. A message can be without any words, and then there's nothing to draw.
        is Says.Person, is Says.Own, is Says.Words, is Says.Aside, is Says.Thinking, is Says.Pictures -> Unit
    }
}

@Composable
private fun InWork(row: Row, what: What.Whole, content: @Composable () -> Unit) =
    TalkPiece(TalkGround.Work, what.isFirst, what.isLast, above = if (row.above == Above.UnderLine) 4.dp else 12.dp, content = content)
