package io.cortexkit.alfonso.rooms

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.OwnAgreement
import io.cortexkit.alfonso.bridge.PostLinks
import io.cortexkit.alfonso.bridge.RoomPageRow
import io.cortexkit.alfonso.bridge.RoomPost
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.rooms.Answered
import io.cortexkit.alfonso.bridge.rooms.Answers
import io.cortexkit.alfonso.bridge.rooms.Author
import io.cortexkit.alfonso.bridge.rooms.Happened
import io.cortexkit.alfonso.bridge.rooms.PostRow
import io.cortexkit.alfonso.bridge.rooms.Quote
import io.cortexkit.alfonso.bridge.rooms.RowKey
import io.cortexkit.alfonso.bridge.rooms.Shown
import io.cortexkit.alfonso.bridge.rooms.Who
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.Agreed
import io.cortexkit.alfonso.ui.Answered
import io.cortexkit.alfonso.ui.Badge
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.DayLine
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.MissingRows
import io.cortexkit.alfonso.ui.NewLine
import io.cortexkit.alfonso.ui.OwnWords
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.PostBy
import io.cortexkit.alfonso.ui.PostCard
import io.cortexkit.alfonso.ui.PostPlace
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.QuietLine
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.Words as Text
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.things.OutboxActions
import io.cortexkit.alfonso.ui.things.OutboxDetails
import io.cortexkit.alfonso.ui.things.onMessage
import io.cortexkit.alfonso.ui.things.outboxLink
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.RoomWords
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.written.OnWords
import io.cortexkit.alfonso.written.OpensWhat
import io.cortexkit.alfonso.written.PeopleOf
import io.cortexkit.alfonso.written.WrittenWords

/**
 * One row, with the line of its day above it when it begins one.
 *
 * @param begins the moment whose day begins with this row.
 * @param isBelowOwn the row above is the person's own, so that this one of theirs stands close below it.
 * @param canPost the room takes posts and agreements from the person.
 * @param links what the links in this post open. Null as long as the core has said nothing about them.
 */
@Composable
internal fun OneRow(
    row: RoomPageRow, begins: Long?, isBelowOwn: Boolean, canPost: Boolean, offered: Offered, links: PostLinks?, known: Known, actions: OutboxActions?, does: (OnRoomPage) -> Unit,
    goes: (ToRoom) -> Unit,
) {
    Counts.now?.let { it.rows++ }
    Column {
        if (begins != null) {
            val clock = clock()
            timed { now -> clock.dayName(begins, now) }?.let { DayLine(it) }
        }
        when (row) {
            is RoomPageRow.Waits -> Waits(row, isBelowOwn, actions, does, goes)
            is RoomPageRow.There -> when (val what = row.row.what) {
                is Shown.Post -> OnePost(what.post, row.row.at, row.agreement, canPost, offered, links, known, does, goes)
                is Shown.Happened -> QuietLine(say(RoomWords.row(what)!!), (what.happened as? Happened.Agreed)?.agreement?.note?.takeIf { it.isNotBlank() }?.let(::own))
                is Shown.Unreadable -> Unreadable(what, row.row.at, known)
                is Shown.Gap -> MissingRows(say(RoomWords.row(what)!!), what.isComing) { does(OnRoomPage.Older((row.row.key as RowKey.Gap).after)) }
                Shown.New -> NewLine(say(RoomWords.row(what)!!))
            }
        }
    }
}

/** It's one of the person's own posts, whether the room has it or not. */
internal fun RoomPageRow?.isOwn(): Boolean = when (this) {
    null -> false
    is RoomPageRow.Waits -> true
    is RoomPageRow.There -> (row.what as? Shown.Post)?.post?.author?.who == Who.You
}

@Composable
private fun OnePost(
    post: PostRow, at: Long?, agreement: OwnAgreement, canPost: Boolean, offered: Offered, links: PostLinks?, known: Known, does: (OnRoomPage) -> Unit, goes: (ToRoom) -> Unit,
) {
    val isOwn = post.author.who == Who.You
    val time = clock().let { clock -> remember(at, clock) { at?.let { own(clock.time(it)) } } }
    val items = held(post, agreement, canPost, offered, does, goes)
    PostPlace(
        if (isOwn || !post.begins) null else byOf(post.author, time, known), isOwn, isFirst = post.begins,
        below = if (!isOwn || !post.ends || time == null) null else ({ OwnTime(time) }),
    ) {
        PostCard(isOwn, items, over = {
            post.answers?.let { WhatItAnswers(it, known, does) }
            for (quote in post.quotes) Quoted(quote, goes)
        }) {
            if (post.isUrgent) Box(Modifier.padding(bottom = 6.dp)) { Badge(say(R.string.room_urgent), Tone.Amber) }
            Words(post.seq, post.written, links, known, goes)
            stays(RoomWords.notPaired(links), isSaid = links != null)?.let { Aside(say(it)) }
            RoomWords.cut(post)?.let { Aside(say(it)) }
            RoomWords.unreadableQuotes(post)?.let { Aside(say(it)) }
            RoomWords.agreed(post)?.let { Agreed(say(it)) }
            if (agreement == OwnAgreement.UnderWay) Agreed(say(RoomWords.agreement(agreement)), isUnderWay = true)
            for (one in post.agreed) {
                val note = one.note?.takeIf { it.isNotBlank() } ?: continue
                Box(Modifier.padding(top = 6.dp)) { Paragraph(own(note), Letters.Small) }
            }
        }
    }
}

/** What a long press offers. What can't be done isn't there: agreeing twice, or anything in a room that takes nothing from the person. */
@Composable
private fun held(post: PostRow, agreement: OwnAgreement, canPost: Boolean, offered: Offered, does: (OnRoomPage) -> Unit, goes: (ToRoom) -> Unit): List<MenuItem> {
    val reply = say(R.string.room_reply)
    val agree = say(RoomWords.agreement(agreement))
    val copy = say(R.string.copy)
    val report = say(R.string.report_open)
    return remember(post, agreement, canPost, offered, reply, agree, copy, report, does, goes) {
        listOfNotNull(
            if (canPost && offered.answers) MenuItem(reply, Sign.Reply) { goes(ToRoom.Answer(post.seq, post.author.name, beginning(post.words.text))) } else null,
            if (canPost && agreement != OwnAgreement.Stands) MenuItem(agree, Sign.Agree, press = if (agreement == OwnAgreement.UnderWay) Press.UnderWay else Press.Yes) { does(OnRoomPage.Agrees(post.seq)) } else null,
            if (post.words.text.isNotBlank()) MenuItem(copy, Sign.Copy) { goes(ToRoom.Copy(post.words.text)) } else null,
            if (offered.reports && post.author.who is Who.Member && post.words.text.isNotBlank()) MenuItem(report, Sign.Flag) { goes(ToRoom.Report(post.words.text)) } else null,
        )
    }
}

/** The first words of a post on one line, as long as the core gives them for a post that is answered. */
internal fun beginning(text: String): String {
    val line = text.trim().replace(BLANKS, " ")
    if (line.codePointCount(0, line.length) <= BEGINNING) return line
    return line.substring(0, line.offsetByCodePoints(0, BEGINNING)).trimEnd() + "…"
}

private val BLANKS = Regex("\\s+")
private const val BEGINNING = 90

@Composable
private fun byOf(author: Author, time: Text?, known: Known) = PostBy(say(RoomWords.author(author)), faceOf(author, known), time)

private fun faceOf(author: Author, known: Known): FaceOf = (author.who as? Who.Member)?.fonso?.let(known.face) ?: FaceOf(null)

/** The time below the person's own posts. On the screen they stand at the end of the line, and TalkBack says "You" instead. */
@Composable
private fun OwnTime(time: Text) =
    Box(Modifier.padding(top = 3.dp, end = 2.dp).semantics(mergeDescendants = true) {}.saidAs(say(R.string.talk_you), null)) { Paragraph(time, Letters.Meta, Tone.Faint) }

/** Small words of the app below somebody's own. */
@Composable
private fun Aside(words: Text) = Box(Modifier.padding(top = 6.dp)) { Paragraph(words, Letters.Small) }

/**
 * A sentence below a post that stays while the core says anew what it knows, for example after another page was shown. Otherwise the line would go and come
 * back a moment later, and everything above it would move twice.
 *
 * @param isSaid the core has said something about this post. Without it, null means that nobody knows yet.
 */
@Composable
private fun stays(now: Sentence?, isSaid: Boolean): Sentence? {
    val last = remember { arrayOfNulls<Sentence>(1) }
    if (isSaid) last[0] = now
    return last[0]
}

/** @param links a link that isn't among them is only words, but for one to the web, which always opens. */
@Composable
private fun Words(seq: Long, written: Written, links: PostLinks?, known: Known, goes: (ToRoom) -> Unit) {
    if (written.blocks.isEmpty()) return
    val people = remember(known) { PeopleOf { known.face(FonsoId(it)) } }
    val opened = remember(links) { links?.links.orEmpty().filter { (_, opens) -> opens != Opens.Not }.toMap() }
    val opens = remember(opened) { OpensWhat { it is Target.Web || it in opened } }
    WrittenWords(written, opens = opens, people = people, isNarrow = true) { what ->
        when (what) {
            is OnWords.Opens -> linkOf(what.target, opened[what.target], links)?.let(goes)
            is OnWords.Fonso -> goes(ToRoom.Fonso(FonsoId(what.id)))
            is OnWords.ShowsAll -> goes(ToRoom.Whole(seq, what.block, what.within))
            is OnWords.Diagram -> goes(ToRoom.Whole(seq, what.block, what.within))
        }
    }
}

private fun linkOf(target: Target, opens: Opens?, links: PostLinks?): ToRoom? = when {
    target is Target.Web -> ToRoom.Web(target)
    opens != null -> ToRoom.Link(opens, links?.from ?: LinkIn.Elsewhere)
    else -> null
}

@Composable
private fun WhatItAnswers(answers: Answers, known: Known, does: (OnRoomPage) -> Unit) {
    val leads = { does(OnRoomPage.LooksFor(answers.seq)) }
    when (val post = answers.post) {
        is Answered.Here -> Answered(say(RoomWords.author(post.author)), faceOf(post.author, known), own(post.beginning), leads)
        Answered.NotHere, Answered.Gone -> Answered(null, null, say(RoomWords.answered(post)!!), leads.takeIf { post == Answered.NotHere })
    }
}

/** The person's own words, which the computer has checked against its records. */
@Composable
private fun Quoted(quote: Quote, goes: (ToRoom) -> Unit) {
    val by = say(RoomWords.quote(quote))
    val question = when (quote) {
        is Quote.Answer -> quote.questionId
        is Quote.Clarification -> quote.questionId
        is Quote.Message -> null
    }
    OwnWords(by, question?.let { { goes(ToRoom.Question(it)) } }) {
        when (quote) {
            is Quote.Answer -> if (quote.form.isEmpty()) Paragraph(own(quote.answer), Letters.Body) else Form(quote)
            is Quote.Clarification -> Paragraph(own(quote.words), Letters.Body)
            is Quote.Message -> Paragraph(own(quote.words), Letters.Body)
        }
    }
}

/** The answers to a form, each below its question. What the person has written themselves stands only in the common answer. */
@Composable
private fun Form(quote: Quote.Answer) {
    for (one in quote.form) Column(Modifier.padding(top = 2.dp)) {
        Paragraph(own(one.title), Letters.Small)
        val ours = RoomWords.own(one)
        if (ours != null) Paragraph(say(ours), Letters.Second) else for (choice in one.chosen.orEmpty()) Paragraph(own(choice), Letters.Body)
    }
    if (quote.form.any { it.chosen == null }) Paragraph(own(quote.answer), Letters.Body)
}

/** Something stands here that this version can't read. Its place and its author stay, so that nobody thinks that nothing was said. */
@Composable
private fun Unreadable(what: Shown.Unreadable, at: Long?, known: Known) {
    val clock = clock()
    val isOwn = what.author.who == Who.You
    PostPlace(if (isOwn) null else byOf(what.author, at?.let { own(clock.time(it)) }, known), isOwn, isFirst = true) {
        PostCard(isOwn, emptyList()) { Paragraph(say(RoomWords.row(what)!!)) }
    }
}

/** A post of the person that the room doesn't have yet. */
@Composable
private fun Waits(row: RoomPageRow.Waits, isBelowOwn: Boolean, actions: OutboxActions?, does: (OnRoomPage) -> Unit, goes: (ToRoom) -> Unit) {
    val copy = say(R.string.copy)
    val items = remember(row.post.text, copy, goes) { listOf(MenuItem(copy, Sign.Copy) { goes(ToRoom.Copy(row.post.text)) }) }
    PostPlace(null, isOwn = true, isFirst = !isBelowOwn, below = { HowItStands(row.post, actions) { does(OnRoomPage.WithPost(OnPost(row.post.id, it))) } }) {
        PostCard(isOwn = true, items) {
            WrittenWords(row.written, opens = OpensWhat.WebOnly, isNarrow = true) { what ->
                when (what) {
                    is OnWords.Opens -> linkOf(what.target, null, null)?.let(goes)
                    is OnWords.ShowsAll -> goes(ToRoom.SentWhole(row.post.id, what.block, what.within))
                    is OnWords.Diagram -> goes(ToRoom.SentWhole(row.post.id, what.block, what.within))
                    is OnWords.Fonso -> Unit
                }
            }
        }
    }
}

/** Why a post hasn't arrived, and what the person can do about it. */
@Composable
internal fun HowItStands(post: RoomPost, actions: OutboxActions?, does: (OnMessage) -> Unit) {
    val state = post.standing
    val reason = state.says
    if (reason == null) {
        val clock = clock()
        // The computer has it. The room shows it in a moment.
        OwnTime(own(clock.time(post.written)))
        return
    }
    val help = outboxLink(reason.helps, post.helpOn, actions)
    Column(Modifier.padding(top = 3.dp, end = 2.dp), Arrangement.spacedBy(2.dp), Alignment.End) {
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
            if (state.stands == MessageLook.OnItsWay) Wheel(12.dp)
            Paragraph(say(reason.title), Letters.Meta, if (state.stands == MessageLook.Stopped) Tone.Brick else Tone.Soft)
        }
        reason.text?.let { Paragraph(say(it), Letters.Small) }
        help?.let { (label, open) -> TextLink(label, open) }
        val buttons = state.buttons.mapNotNull { (command, label) -> command.onMessage()?.let { it to label } }
        if (buttons.isNotEmpty()) InLine {
            for ((action, label) in buttons) {
                SmallButton(say(label), { does(action) }, look = if (action == OnMessage.Delete) ButtonLook.DangerPlain else ButtonLook.Plain)
            }
        }
        if (state.stands == MessageLook.Stopped && !reason.details.isNullOrBlank()) OutboxDetails(state.code, reason.details, actions, showDetails = false)
    }
}
