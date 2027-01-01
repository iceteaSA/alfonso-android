package io.cortexkit.alfonso.asks

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.changes.MuteScope
import io.cortexkit.alfonso.bridge.changes.MuteTime
import io.cortexkit.alfonso.bridge.features.NoticesPage
import io.cortexkit.alfonso.bridge.notices.Attachment
import io.cortexkit.alfonso.bridge.notices.Does
import io.cortexkit.alfonso.bridge.notices.Full
import io.cortexkit.alfonso.bridge.notices.LeadsTo
import io.cortexkit.alfonso.bridge.notices.Muted
import io.cortexkit.alfonso.bridge.notices.NoticeKey
import io.cortexkit.alfonso.bridge.notices.Opened
import io.cortexkit.alfonso.bridge.notices.Resolved
import io.cortexkit.alfonso.bridge.notices.Row
import io.cortexkit.alfonso.bridge.notices.Who
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Along
import io.cortexkit.alfonso.ui.BackLine
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.NoticeCard
import io.cortexkit.alfonso.ui.OtherList
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SentBy
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.WholeNotice
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.things.filed
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Ages
import io.cortexkit.alfonso.words.NoticeWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.ui.Row as RowPart

/**
 * What the pieces of the notices need.
 *
 * @property takesTap whether the row at this place may be pressed now. For what isn't a row of the list, 0.
 */
internal class OnNotices(
    val page: NoticesPage, val takesTap: (Int) -> Boolean, val does: (Does) -> Unit, val goes: (ToBell) -> Unit, val showsMuted: (Boolean) -> Unit, val mutes: () -> Unit,
) {
    val its = page.its
    fun taps(at: Int = 0, what: () -> Unit) {
        if (takesTap(at)) what()
    }
}

/** What stands on the tab "Notices": one that is open, or what is muted, or all of them. */
internal fun PageScope.notices(on: OnNotices, areMutedShown: Boolean) {
    val open = on.its.open
    if (open != null || areMutedShown) item("back to notices") {
        BackLine(say(R.string.notices_title)) { if (open != null) on.does(Does.Back) else on.showsMuted(false) }
    }
    // An open one that can't be read names its computer itself.
    if (open !is Opened.CantBeRead) notRead(on.its.unreadFrom.map { say(NoticeWords.unread(it)) })
    when {
        open != null -> opened(on, open)
        areMutedShown -> muted(on)
        else -> all(on)
    }
}

/** That the list of a computer couldn't be read. What it said before stands below. */
internal fun PageScope.notRead(sentences: List<Words>) {
    if (sentences.isEmpty()) return
    item("notices not read") { RowsCard { for (one in sentences) RowPart(one, start = Start.ASign(Sign.Computer, Tone.Soft)) } }
}

private fun PageScope.all(on: OnNotices) {
    val its = on.its
    // Only when there's something: the list wouldn't know that it's at its beginning with an empty piece above it.
    if (its.told != null) told(on)
    if (its.rows.isEmpty()) item("no notices") {
        if (its.loading) Waiting(say(R.string.standing_not_read))
        else if (its.empty) Empty(say(R.string.notices_none), Sign.Bell)
    }
    items(its.rows.size, { its.rows[it].key.text }, "notice") { at -> ANotice(on, its.rows[at]) { on.taps(at) { on.does(Does.Open(its.rows[at].key)) } } }
    if (its.more) item("more notices") {
        Box(Modifier.fillMaxWidth(), Alignment.Center) { SmallButton(say(R.string.notices_more), { on.taps { on.does(Does.More) } }, if (its.loading) Press.UnderWay else Press.Yes) }
    }
    if (its.muted.isNotEmpty()) item("muted") { OtherList(say(NoticeWords.mutedCount(its.muted.size))) { on.taps { on.showsMuted(true) } } }
}

/** What became of the last tap. */
private fun PageScope.told(on: OnNotices) = item("told") { Failure(on.its.told?.let { say(NoticeWords.told(it)) }) }

@Composable
private fun said(resolved: Resolved): Words? {
    val clock = clock()
    return timed { now -> NoticeWords.resolved(resolved, now, clock) }
}

/** A notice in a list. */
@Composable
internal fun ANotice(on: OnNotices, row: Row, opens: () -> Unit) = NoticeCard(
    sentBy(on.page, row, isWhole = false), noticeTitle(row), noticeBody(row, row.text, excerpt = true), opens, row.resolved?.let { said(it) }, along(on, row.attachments),
)

@Composable
private fun noticeTitle(row: Row) = filed(row.read?.title?.map { it.lines }, row.title, row.filedInEnglish)

@Composable
private fun noticeBody(row: Row, body: String?, excerpt: Boolean) = filed(row.read?.body?.map { it.lines }, body, row.filedInEnglish, excerpt)

@Composable
private fun sentBy(page: NoticesPage, row: Row, isWhole: Boolean) = SentBy(
    faceOf(page, row.who), say(NoticeWords.who(row.who)), timed { Ages.worded(row.updatedAt, it) }, if (row.isUrgent) say(R.string.notices_is_urgent) else null,
    if (row.isUnread && !isWhole) say(R.string.notices_is_unread) else null,
)

/** Null for a sender that has no creature. A Fonso whose picture isn't here has the place for it. */
private fun faceOf(page: NoticesPage, who: Who): FaceOf? {
    val fonso = when (who) {
        is Who.Fonso -> who.id
        is Who.Automation -> who.about
        is Who.Other, Who.App -> null
    } ?: return null
    return page.faces.find { it.fonso == fonso }?.face?.shown() ?: FaceOf(null)
}

private fun along(on: OnNotices, all: List<Attachment>): (@Composable () -> Unit)? = if (all.isEmpty()) null else ({
    for (one in all) {
        val sign = when (one.leads) {
            is LeadsTo.Web -> Sign.Out
            is LeadsTo.Artifact -> Sign.Text
            is LeadsTo.File -> if (one.mime?.startsWith("image/") == true) Sign.Picture else Sign.File
            LeadsTo.Nowhere -> Sign.Link
        }
        Along(say(NoticeWords.attachment(one)), sign, if (one.leads == LeadsTo.Nowhere) null else ({ on.taps { on.goes(ToBell.Attachment(one)) } }))
    }
})

// ---- One of them ----

private fun PageScope.opened(on: OnNotices, open: Opened) {
    when (open) {
        Opened.Looking -> item("looking") { Waiting(say(R.string.standing_not_read)) }
        is Opened.CantBeRead -> notRead(listOf(say(NoticeWords.unread(open.computer))))
        is Opened.Here -> item(open.full.row.key.text) { Whole(on, open.full) }
    }
    told(on)
}

@Composable
private fun Whole(on: OnNotices, full: Full) {
    val row = full.row
    WholeNotice(
        sentBy(on.page, row, isWhole = true), noticeTitle(row), noticeBody(row, full.body ?: row.text, excerpt = false), row.resolved?.let { said(it) },
        timed { NoticeWords.times(full, it) }, along(on, row.attachments),
    ) {
        MainButton(say(R.string.notices_dismiss), { on.taps { on.does(Does.Dismiss(row.key)) } }, look = ButtonLook.Plain)
        full.mute?.let { mute ->
            MainButton(say(R.string.notices_mute_like), { on.taps { on.mutes() } }, look = ButtonLook.Plain, sign = Sign.BellOff)
            Box(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, bottom = 10.dp), Alignment.Center) { Paragraph(say(NoticeWords.like(row.who, mute.kind)), Letters.Small, isCentered = true) }
        }
    }
}

/** Which notices, and for how long. Nothing is asked after it, because a mute can be taken back in the list of what is muted. */
@Composable
internal fun MuteSheet(full: Full, mutes: (Does.Mute) -> Unit, close: () -> Unit) {
    val can = full.mute ?: return
    val scopes = listOfNotNull(MuteScope.Kind.takeIf { can.kind != null }, MuteScope.Sender.takeIf { can.sender })
    var chosen by rememberSaveable { mutableStateOf(scopes.firstOrNull() ?: MuteScope.Sender) }
    var time by rememberSaveable { mutableStateOf(MuteTime.Day) }
    // The notice can change while the sheet is open.
    val scope = chosen.takeIf { it in scopes } ?: scopes.firstOrNull() ?: return
    Sheet(
        close, say(R.string.notices_mute_like),
        foot = {
            MainButton(say(R.string.notices_mute), { mutes(Does.Mute(full.row.key, scope, time)) })
            MainButton(say(R.string.cancel), close, look = ButtonLook.Plain)
        },
    ) {
        Column(Modifier.padding(horizontal = 6.dp)) {
            for (one in scopes) RowPart(say(NoticeWords.choice(full.row.who, can.kind, one)), start = Start.AChoice(one == scope), onTap = { chosen = one })
        }
        Box(Modifier.padding(top = 10.dp, bottom = 14.dp)) {
            Chips(MuteTime.entries.map { say(NoticeWords.time(it)) }, setOf(time.ordinal), { time = MuteTime.entries[it] })
        }
    }
}

// ---- What is muted ----

private fun PageScope.muted(on: OnNotices) {
    section(say(NoticeWords.mutedCount(on.its.muted.size)))
    rowsCard(on.its.muted, { "mute ${it.key.computer.text} ${it.key.id}" }) { one -> AMute(one) { on.taps { on.does(Does.Unmute(one.key)) } } }
    told(on)
}

@Composable
private fun AMute(one: Muted, ends: () -> Unit) {
    val clock = clock()
    ActionRow(
        say(NoticeWords.muted(one)), Action.Button(say(R.string.notices_unmute), if (one.isEnding) Press.UnderWay else Press.Yes, onPress = ends), timed { NoticeWords.until(one, it, clock) },
    )
}

/** Two computers can have the same number for two notices. */
internal val NoticeKey.text: String get() = "notice ${computer.text} $id"
