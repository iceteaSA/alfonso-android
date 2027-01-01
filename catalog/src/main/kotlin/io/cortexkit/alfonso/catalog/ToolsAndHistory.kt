package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.connections.ConnectionPage
import io.cortexkit.alfonso.bridge.connections.HistoryItem
import io.cortexkit.alfonso.bridge.connections.MoreState
import io.cortexkit.alfonso.bridge.connections.PartOfTools
import io.cortexkit.alfonso.bridge.connections.ToolRow
import io.cortexkit.alfonso.bridge.connections.ToolStanding
import io.cortexkit.alfonso.bridge.connections.ToolSwitch
import io.cortexkit.alfonso.bridge.connections.Tools
import io.cortexkit.alfonso.bridge.connections.ToolsPage
import io.cortexkit.alfonso.bridge.connections.UseRow
import io.cortexkit.alfonso.bridge.connections.WaitsBecause
import io.cortexkit.alfonso.bridge.features.ConnectionsPage
import io.cortexkit.alfonso.bridge.features.OnConnections
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.InSight
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timedAll
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.words.ConnectionWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

// ---- The tools of a server ----

/** What a server offers. New tools stand on top, and no Fonso gets them before the person has said yes. */
@Composable
fun ToolsScreen(page: ConnectionsPage?, means: Means?, does: (OnConnections) -> Unit, onBack: () -> Unit, actions: TroubleActions? = null) {
    OnlyThisWindow()
    val one = page?.one
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    val tools = page?.tools
    Page(page?.titleOf(one)?.let { nameOf(it) }, onBack, say(R.string.page_back), hasCome = one != null && tools != null) {
        if (page == null || one == null || tools == null) return@Page
        overOf(one)?.let { return@Page item("over") { Empty(say(it), Sign.Link) } }
        whose(page, one)
        ConnectionWords.standing(one.standing, one.computer)?.let { item("standing") { Unread(it) { does(OnConnections.Pull) } } }
        change(one.copy(change = tools.change), page.changeExplanation, actions)
        when (val part = tools.tools) {
            PartOfTools.Reading -> item("tools") { RowsCard { Row(say(R.string.conn_tools_reading), start = Start.AWheel) } }
            PartOfTools.CantRead -> item("tools") { Unread(ConnectionWords.toolsPart(part)!!) { does(OnConnections.Pull) } }
            is PartOfTools.Is -> tools(part.value, tools, one, means, does) { open = it }
        }
    }
    val all = (tools?.tools as? PartOfTools.Is)?.value?.let { it.waiting + it.others }
    all?.find { keyOf(it) == open }?.let { ToolSheet(it, tools?.canChange == true, does) { open = null } }
}

private fun keyOf(row: ToolRow) = row.key?.let { "tool ${it.name} ${it.revision}" } ?: "tool ${row.title.text}"

@Composable
private fun Unread(words: Sentence, onAgain: () -> Unit) = Wash(null) {
    Paragraph(say(words), tone = Tone.Ink)
    SmallButton(say(ConnectionWords.tryAgain()), onAgain)
}

private fun PageScope.tools(tools: Tools, page: ToolsPage, one: ConnectionPage, means: Means?, does: (OnConnections) -> Unit, onOpen: (String) -> Unit) {
    ConnectionWords.toolsListingNote(tools)?.let { note(say(it)) }
    if (tools.waiting.isNotEmpty()) {
        ConnectionWords.toolsIntro(tools)?.let { note(say(it)) }
        rowsCard(tools.waiting, ::keyOf) { row -> AWaitingTool(row, page.canChange, does) }
        // Only a server that the person has added has an address of its own here.
        if (one.facts?.site != null) note(say(R.string.conn_own_server))
        ConnectionWords.approveBlock(tools.approve)?.let { note(say(it)) }
        ConnectionWords.approveButton(tools.approve)?.let { words ->
            item("approve") { Seen(tools.approve.stamp) { seen -> MainButton(say(words), { does(OnConnections.Approve(seen())) }, if (page.canChange) Press.Yes else Press.UnderWay, check = means) } }
        }
    }
    if (tools.others.isNotEmpty()) {
        section(say(ConnectionWords.inUseLabel()))
        rowsCard(tools.others, ::keyOf) { row ->
            val note = ConnectionWords.toolNote(row).takeIf { row.standing != ToolStanding.SwitchedOff }
            val end = End.Value(say(if (row.standing == ToolStanding.SwitchedOff) ConnectionWords.toolStanding(row.standing)!! else ConnectionWords.toolLabel(row.label)))
            Row(say(ConnectionWords.toolName(row)), note?.let { say(it) }, if (row.changing) Start.AWheel else null, end + End.Arrow, { onOpen(keyOf(row)) })
        }
    }
    ConnectionWords.toolsUnreadable(tools.unreadable)?.let { note(say(it)) }
}

/** The description is the server's own, so it's between quotation marks and never the app's word for the tool. */
@Composable
private fun AWaitingTool(row: ToolRow, canChange: Boolean, does: (OnConnections) -> Unit) {
    val standing = row.standing as? ToolStanding.Waits
    val key = row.key
    val canChoose = key != null && standing?.canBeApproved == true && canChange
    Row(
        say(ConnectionWords.toolName(row)), row.description?.let { own(it.text) }, if (standing?.canBeApproved == true) Start.ACheck(standing.chosen) else Start.ASign(Sign.Lock, Tone.Soft),
        End.Value(say(ConnectionWords.toolLabel(row.label))), if (canChoose) ({ does(OnConnections.Choose(key!!, !standing!!.chosen)) }) else null,
        // That it's new says the sentence above all of them.
        note = ConnectionWords.toolNote(row).takeIf { standing?.canBeApproved != true || standing.because != WaitsBecause.New }?.let { say(it) },
    )
}

@Composable
private fun ToolSheet(row: ToolRow, canChange: Boolean, does: (OnConnections) -> Unit, onClose: () -> Unit) =
    Sheet(onClose, say(ConnectionWords.toolName(row)), row.description?.let { own(it.text) }, foot = {
        val key = row.key
        val switch = row.switch
        if (key != null && switch != null) MainButton(
            say(ConnectionWords.toolSwitch(switch)!!), {
                does(OnConnections.SwitchTool(key, switch == ToolSwitch.On))
                onClose()
            },
            if (canChange) Press.Yes else Press.UnderWay, below = listOfNotNull(ConnectionWords.toolSwitchNote(row)?.let { say(it) }),
        )
        MainButton(say(R.string.page_close), onClose, look = ButtonLook.Plain)
    }) {
        RowsCard { Row(say(ConnectionWords.toolLabel(row.label)), ConnectionWords.toolNote(row)?.let { say(it) }) }
    }

// ---- Everything that was done ----

private sealed interface Entry {
    data class Day(val at: Long) : Entry
    data class Uses(val uses: List<UseRow>) : Entry
    data class More(val more: HistoryItem.More) : Entry
}

/** All uses, the newest first, by their days. The older ones come when the person gets near them. */
@Composable
fun ConnectionHistoryScreen(page: ConnectionsPage?, does: (OnConnections) -> Unit, onBack: () -> Unit) {
    val one = page?.one
    val history = page?.history
    val clock = clock()
    val state = rememberPage()
    val items = history?.items.orEmpty()
    // The names of the days, because with midnight today becomes yesterday.
    val uses = remember(items) { items.filterIsInstance<HistoryItem.Use>().map { it.useRow } }
    val days = timedAll { now -> uses.map { clock.dayName(it.at, now) } }
    val entries = remember(items, days) { entriesOf(items, days.map { it.words }) }
    val waiting = items.filterIsInstance<HistoryItem.More>().filter { it.state == MoreState.Waiting }
    var near by remember { mutableStateOf<List<Any>>(emptyList()) }
    InSight(state) { near = it }
    for (more in waiting) if (keyOf(more) in near) LaunchedEffect(more) { does(OnConnections.MoreUses(more.after)) }
    Page(
        say(ConnectionWords.doneHeading()), onBack, say(R.string.page_back), state = state, hasCome = one != null && history != null,
        pull = Pull(say(R.string.quotas_refresh), history?.state?.reading == true && uses.isNotEmpty()) { does(OnConnections.Pull) },
    ) {
        if (page == null || one == null || history == null) return@Page
        whose(page, one, withName = true)
        for ((heading, entry) in entries) when (entry) {
            is Entry.Day -> section(say(heading!!))
            is Entry.Uses -> rowsCard(entry.uses, { "use ${it.id.number}" }) { AUse(it, withDay = false) { does(OnConnections.OpenUse(it.id)) } }
            is Entry.More -> item(keyOf(entry.more)) { MoreOf(entry.more, does) }
        }
        for (words in ConnectionWords.usesNotes(history.state.copy(reading = history.state.reading && uses.isEmpty()))) note(say(words))
        if (uses.isNotEmpty()) note(say(ConnectionWords.usesFooter()))
    }
    page?.oneUse?.let { UseSheet(it, page.faces) { does(OnConnections.CloseUse) } }
}

private fun keyOf(more: HistoryItem.More): Any = "more ${more.after?.number}"

private fun entriesOf(items: List<HistoryItem>, days: List<Sentence>): List<Pair<Sentence?, Entry>> = buildList {
    var day: Sentence? = null
    var together = ArrayList<UseRow>()
    var at = 0
    fun ends() {
        if (together.isNotEmpty()) add(null to Entry.Uses(together))
        together = ArrayList()
    }
    for (item in items) when (item) {
        is HistoryItem.Use -> {
            if (days[at] != day) {
                ends()
                day = days[at]
                add(day to Entry.Day(item.useRow.at))
            }
            together += item.useRow
            at++
        }
        is HistoryItem.More -> {
            ends()
            add(null to Entry.More(item))
        }
    }
    ends()
}

@Composable
private fun MoreOf(more: HistoryItem.More, does: (OnConnections) -> Unit) {
    val words = ConnectionWords.moreNote(more.state)
    when (more.state) {
        MoreState.Waiting, MoreState.Reading -> RowsCard { Row(say(words ?: ConnectionWords.moreNote(MoreState.Reading)!!), start = Start.AWheel) }
        MoreState.CantRead -> Box(Modifier.padding(bottom = 4.dp)) { Unread(words!!) { does(OnConnections.MoreUses(more.after)) } }
        MoreState.Circles -> Box(Modifier.padding(bottom = 4.dp)) { Unread(words!!) { does(OnConnections.HistoryAnew) } }
    }
}
