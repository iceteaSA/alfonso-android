package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.connections.ConnectionPage
import io.cortexkit.alfonso.bridge.connections.ListRow
import io.cortexkit.alfonso.bridge.connections.Note
import io.cortexkit.alfonso.bridge.connections.Reach
import io.cortexkit.alfonso.bridge.connections.Standing
import io.cortexkit.alfonso.bridge.connections.State
import io.cortexkit.alfonso.bridge.connections.Title
import io.cortexkit.alfonso.bridge.connections.UseRow
import io.cortexkit.alfonso.bridge.connections.Verdict
import io.cortexkit.alfonso.bridge.connections.Who
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.ConnectionsPage
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.OnConnections
import io.cortexkit.alfonso.bridge.features.OpenConnection
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ConnectionWords
import io.cortexkit.alfonso.words.R

/** The connections of all computers. A connection belongs to one computer, so the same service can stand here twice. */
@Composable
fun ConnectionsScreen(page: ConnectionsPage?, does: (OnConnections) -> Unit, goes: (ToConnections) -> Unit) {
    val list = page?.list
    Page(
        say(R.string.conn_title_all), { goes(ToConnections.Back) }, say(R.string.page_back), hasCome = list != null,
        pull = Pull(say(R.string.quotas_refresh), list?.reading == true && list.rows.isNotEmpty()) { does(OnConnections.Pull) },
    ) {
        list ?: return@Page
        rowsCard(list.rows, ::keyOf) { row -> AConnection(row) { goes(ToConnections.Deeper(ConnectionsAt.One(OpenConnection(row.key, row.seen)))) } }
        ConnectionWords.empty(list)?.let { item("nothing") { Empty(say(it), Sign.Link) } }
        if (list.rows.isEmpty() && list.reading) item("reading") { Waiting(say(R.string.conn_reading)) }
        for (note in list.notes) note(say(ConnectionWords.note(note)))
        if (list.notes.any { it !is Note.GithubEnded }) item("again") { Box(Modifier.padding(horizontal = 24.dp)) { TextLink(say(ConnectionWords.tryAgain()), { does(OnConnections.Pull) }) } }
    }
}

private fun keyOf(row: ListRow) = "${row.key.computer.text} ${row.key.id}"

@Composable
private fun AConnection(row: ListRow, onTap: () -> Unit) {
    val parts = ConnectionWords.titleParts(row.title)
    val under = listOfNotNull(parts.drop(1).ifEmpty { null }?.let { exact(it.joinToString(" · ")) }, row.computer?.let { own(listOfNotNull(it.name, it.mark).joinToString(" · ")) })
    val wrong = listOfNotNull(
        ConnectionWords.state(row.state, row.computer), ConnectionWords.startError(row.startError), ConnectionWords.waitingTools(row.waitingTools), ConnectionWords.needsAccessLine(row.needsAccess),
    ).map { say(it) }
    Row(nameOf(row.title), lines(under), Start.ATile(tileOf(row.app, row.site, row.title)), End.Arrow, onTap, note = lines(wrong), noteTone = if (row.state.isOnlyOff && wrong.size == 1) Tone.Soft else Tone.Amber)
}

/** Nothing that the person has to do anything about. */
private val State.isOnlyOff get() = this == State.SwitchedOff || this == State.BeingSetUp || this == State.Unknown

/** What a connection is called, without whose it is. */
@Composable
internal fun nameOf(title: Title): Words = ConnectionWords.titleParts(title).firstOrNull()?.let(::own) ?: say(R.string.conn_untitled)

/** The rest of its name: what it's for, and whose sign-in it is. */
internal fun restOf(title: Title): List<String> = ConnectionWords.titleParts(title).drop(1)

/** The few services for which the app has a sign. Every other one has its first letter, and a server that the person has added has a plug. */
private fun tileOf(app: String, site: String?, title: Title): OnTile = when (app.substringAfterLast("__")) {
    "mail", "gmail", "gmail_rest", "google_gmail" -> OnTile.ASign(Sign.Mail)
    "google_calendar" -> OnTile.ASign(Sign.Day)
    "notion" -> OnTile.ASign(Sign.Text)
    "brave_rest", "exa_rest" -> OnTile.ASign(Sign.Search)
    "browserbase", "browserbase_rest" -> OnTile.ASign(Sign.Globe)
    else -> if (site != null) OnTile.ASign(Sign.Plug) else ConnectionWords.titleParts(title).firstOrNull()?.let { OnTile.ALetter(own(it)) } ?: OnTile.ASign(Sign.Link)
}

// ---- What the pages of one connection have in common ----

internal fun ConnectionsPage.titleOf(one: ConnectionPage?): Title? = one?.facts?.title ?: list.rows.find { it.key == one?.key }?.title

/** Whose connection it is and on which computer, in the middle below the bar. */
internal fun PageScope.whose(page: ConnectionsPage, one: ConnectionPage, withName: Boolean = false) {
    val title = page.titleOf(one)
    val rest = title?.let { if (withName) ConnectionWords.titleParts(it) else restOf(it) }.orEmpty()
    val computer = ConnectionWords.onComputerLabel(one.computer, one.namesComputer)
    if (rest.isEmpty() && computer == null) return
    item("whose") {
        Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 6.dp)) {
            if (rest.isNotEmpty()) Paragraph(exact(rest.joinToString(" · ")), Letters.Second, isCentered = true)
            if (computer != null) Paragraph(say(computer), Letters.Second, isCentered = true)
        }
    }
}

/** That the connection isn't there any more, or that its computer isn't. Null as long as the page has something to show. */
internal fun overOf(one: ConnectionPage) = if (one.standing == Standing.Gone || one.standing == Standing.Unpaired) ConnectionWords.standing(one.standing, one.computer) else null

@Composable
internal fun startOf(who: Who, faces: List<FaceOf>): Start = when (who) {
    is Who.Fonso -> Start.AFace((faces.find { it.fonso == who.id }?.face ?: Face(null, null)).shown())
    Who.AnyFonso -> Start.ASign(Sign.People, isAsWideAsFace = true)
    Who.Module -> Start.ASign(Sign.Box, isAsWideAsFace = true)
    is Who.OtherComputer -> Start.ASign(Sign.Computer, isAsWideAsFace = true)
    Who.Unknown -> Start.ASign(Sign.Ring, Tone.Soft, isAsWideAsFace = true)
}

/** One thing that was done in the person's name, or wasn't. */
@Composable
internal fun AUse(use: UseRow, withDay: Boolean, onTap: () -> Unit) {
    val clock = clock()
    val sign = when (use.verdict) {
        Verdict.Allowed -> Start.ASign(Sign.Good, Tone.Moss)
        Verdict.Waits -> Start.ASign(Sign.Clock, Tone.Amber)
        Verdict.Refused -> Start.ASign(Sign.Bad, Tone.Brick)
        Verdict.Unknown -> Start.ASign(Sign.Ring, Tone.Soft)
    }
    val time = if (withDay) timed { ConnectionWords.usedAt(use, it, clock) } else say(ConnectionWords.usedAtTime(use, clock))
    Row(dotted(ConnectionWords.useTitleLines(use).map { say(it) }), dotted(ConnectionWords.useSubtitleLines(use).map { say(it) }), sign, time?.let { End.Value(it) }, onTap)
}

/** How far a rule reaches: "Anyone at …". Null when it's for every use, because then there's nothing to add. */
@Composable
internal fun reachOf(reach: Reach): Words = say(ConnectionWords.reachLine(reach))
