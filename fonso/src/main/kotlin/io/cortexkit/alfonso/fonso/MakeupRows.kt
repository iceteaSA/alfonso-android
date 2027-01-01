package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row as Beside
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.features.MakeupPage
import io.cortexkit.alfonso.bridge.features.OnMakeup
import io.cortexkit.alfonso.bridge.makeup.AbilityNote
import io.cortexkit.alfonso.bridge.makeup.AbilityRow
import io.cortexkit.alfonso.bridge.makeup.CantSave
import io.cortexkit.alfonso.bridge.makeup.ChoiceRow
import io.cortexkit.alfonso.bridge.makeup.FlowRow
import io.cortexkit.alfonso.bridge.makeup.Group
import io.cortexkit.alfonso.bridge.makeup.Key
import io.cortexkit.alfonso.bridge.makeup.Line
import io.cortexkit.alfonso.bridge.makeup.PluginNote
import io.cortexkit.alfonso.bridge.makeup.PluginRow
import io.cortexkit.alfonso.bridge.makeup.Remark
import io.cortexkit.alfonso.bridge.makeup.Row as MadeRow
import io.cortexkit.alfonso.bridge.makeup.RunningFlow
import io.cortexkit.alfonso.bridge.makeup.SectionRow
import io.cortexkit.alfonso.bridge.makeup.SkillRow
import io.cortexkit.alfonso.bridge.makeup.SkillWish
import io.cortexkit.alfonso.bridge.makeup.Starts
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.makeup.Tap
import io.cortexkit.alfonso.bridge.makeup.ToolRow
import io.cortexkit.alfonso.bridge.makeup.Use
import io.cortexkit.alfonso.bridge.makeup.Way
import io.cortexkit.alfonso.bridge.makeup.WhyNotSaved
import io.cortexkit.alfonso.ui.CheckRow
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Hairline
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Mark
import io.cortexkit.alfonso.ui.Marked
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.SectionAction
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Steps3
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.FlowWords
import io.cortexkit.alfonso.words.MakeupWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

/** A part of a tab, as it's drawn: a heading, a card with rows, or a remark. The core only says which rows follow each other. */
@Immutable
internal sealed interface Block {
    data class Heading(val key: String, val group: Group, val row: MadeRow.Group) : Block

    /** The flows that could run, in one card. Each of [parts] unfolds. */
    data class Available(val parts: List<Part>) : Block
    data class Rows(val rows: List<Shown>) : Block
    data class Says(val key: String, val remark: Remark) : Block
}

/** One way in which flows start, with those that do. */
@Immutable
internal data class Part(val key: String, val group: Group.Available, val row: MadeRow.Group, val rows: List<Shown>)

/**
 * @property key the row's key as Android can save it, for the place at which the page is scrolled.
 * @property edge for a choice that belongs to an ability: those stand together on a ground of their own, and the first and the last have its round corners.
 */
@Immutable
internal data class Shown(val key: String, val line: Line, val edge: Edge = Edge.None)

internal enum class Edge { None, First, Middle, Last, Only }

internal fun blocksOf(lines: List<Line>): List<Block> {
    val all = ArrayList<Block>()
    var rows = ArrayList<Shown>()
    val parts = ArrayList<Part>()
    /** The rows below the heading of a part belong to that part already. */
    fun ends() {
        if (rows.isNotEmpty() && parts.isEmpty()) all += Block.Rows(rows)
        rows = ArrayList()
    }
    lines.forEachIndexed { at, line ->
        val key = line.key.toString()
        when (val row = line.row) {
            is MadeRow.Group -> {
                ends()
                val group = (line.key as? Key.Group)?.group ?: return@forEachIndexed
                if (group is Group.Available) parts += Part(key, group, row, rows) else all += Block.Heading(key, group, row)
            }
            is MadeRow.Remark -> {
                if (parts.isEmpty()) ends()
                all += Block.Says(key, row.remark)
            }
            else -> {
                val isInset = row.isInset
                val edge = if (!isInset) Edge.None else {
                    val isFirst = lines.getOrNull(at - 1)?.row?.isInset != true
                    val isLast = lines.getOrNull(at + 1)?.row?.isInset != true
                    if (isFirst && isLast) Edge.Only else if (isFirst) Edge.First else if (isLast) Edge.Last else Edge.Middle
                }
                val shown = Shown(key, line, edge)
                rows += shown
            }
        }
    }
    if (parts.isEmpty()) ends() else all += Block.Available(parts)
    return all
}

private val MadeRow.isInset get() = this is MadeRow.Section || this is MadeRow.Choice

/**
 * The rows of the tab in front.
 *
 * @param page null for a persona that no Fonso has yet: its rows are only read, and none of them leads anywhere.
 */
internal fun PageScope.tab(blocks: List<Block>, page: MakeupPage?, tab: Tab, words: MakeupWords, hand: Turned, does: (OnMakeup) -> Unit, goes: (ToMakeup) -> Unit) {
    val canChange = page?.frame?.isOpen == true
    for (block in blocks) when (block) {
        is Block.Heading -> {
            // "How tools work" stands once, at the first heading.
            val explains = tab == Tab.Tools && block === blocks.firstOrNull { it is Block.Heading }
            item(block.key) { Heading(block, words, if (explains) hand else null) }
            if (block.group == Group.Skills) item("${block.key} hints") { OfSkills(words) }
            else if (block.group is Group.Plugins || block.group is Group.Abilities) for (hint in words.hints(block.group)) note(say(hint))
        }
        is Block.Says -> item(block.key) { Remarked(block.remark, tab, words) }
        is Block.Rows -> rowsCard(block.rows, { it.key }) { OneOf(it, page, words, canChange, does, goes) }
        is Block.Available -> {
            section(say(words.available()))
            rowsCard(
                block.parts.flatMap { part -> listOf(part) + if (hand.isOpen(part.key, part.opensAtFirst)) part.rows else emptyList() },
                { if (it is Part) it.key else (it as Shown).key },
            ) { if (it is Part) Folded(it, words, hand) else if (it is Shown) OneOf(it, page, words, canChange, does, goes) }
        }
    }
}

/** The flows that CortexKit sets up are what most people come for. */
private val Part.opensAtFirst get() = group.starts == Starts.Automatic

@Composable
private fun Folded(part: Part, words: MakeupWords, hand: Turned) {
    val isOpen = hand.isOpen(part.key, part.opensAtFirst)
    val number = words.number(part.group, part.row)
    // What is changed in it can't be seen while it's folded.
    val hides = !isOpen && part.rows.any { (it.line.row as? MadeRow.Flow)?.flowRow?.isChanged == true }
    val name = say(words.heading(part.group))
    Row(
        if (number == null) name else name + say(number), words.hints(part.group).firstOrNull()?.let { say(it) }, end = End.Unfolds(isOpen), onTap = { hand.turns(part.key) },
        more = if (hides) listOf(notSaved()) else emptyList(),
    )
}

@Composable
private fun Heading(block: Block.Heading, words: MakeupWords, hand: Turned?) {
    val number = words.number(block.group, block.row)
    val action = hand?.let { SectionAction(say(R.string.makeup_help)) { it.turns(HELP) } }
    Column {
        Section(say(words.heading(block.group)), action = action, figure = number?.let { say(it) })
        if (hand?.isOpen(HELP, atFirst = false) == true) RowsCard {
            for (way in Way.entries) Row(say(words.way(way)), say(words.meaning(way)))
            Row(say(R.string.makeup_help_note), tone = Tone.Soft)
        }
    }
}

private const val HELP = "help"

/** What the three buttons of a skill mean, each with its word in stronger letters. */
@Composable
private fun OfSkills(words: MakeupWords) = Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 9.dp)) {
    val uses = Use.entries
    words.hints(Group.Skills).forEachIndexed { at, hint -> Paragraph(say(hint), Letters.Small, marks = uses.getOrNull(at)?.let { listOf(Mark(say(words.use(it)))) }.orEmpty()) }
}

@Composable
private fun Remarked(remark: Remark, tab: Tab, words: MakeupWords) {
    val said = say(words.remark(remark, tab))
    if (remark == Remark.Reading) RowsCard { Row(said, start = Start.AWheel) } else Note(said)
}

@Composable
internal fun notSaved() = Marked(say(R.string.makeup_not_saved_yet), Tone.Amber)

/**
 * What stands at the end of a row that is changed and not saved: that alone, or why it can't be.
 *
 * @param cantSave why this row's change can't be saved. Null for all others.
 */
@Composable
private fun unsaved(cantSave: CantSave?, words: MakeupWords): List<Marked> {
    if (cantSave == null) return listOf(notSaved())
    return when (cantSave.why) {
        // An old computer takes none of the changes. That's no news about a single row, and it stands once beside "Save" for all of them.
        WhyNotSaved.NoRevision -> listOf(notSaved())
        WhyNotSaved.NotOffered -> listOf(Marked(say(words.cantSave(cantSave)), Tone.Brick))
        // It can be saved as soon as its service runs again, so it's still a change that waits.
        is WhyNotSaved.ProviderDown -> listOf(Marked(say(words.cantSave(cantSave)), Tone.Amber), notSaved())
    }
}

/** The rest that a row says, without what [unsaved] says as well: a tool whose service is down says so whether it's changed or not. */
private fun List<Sentence>.besides(cantSave: CantSave?, words: MakeupWords) = if (cantSave == null) this else words.cantSave(cantSave).let { said -> filter { it != said } }

@Composable
private fun OneOf(shown: Shown, page: MakeupPage?, words: MakeupWords, canChange: Boolean, does: (OnMakeup) -> Unit, goes: (ToMakeup) -> Unit) {
    val changes = { tap: Tap -> does(OnMakeup.Changes(tap)) }
    val key = shown.line.key
    val cantSave = page?.bar?.cantSave?.find { it.row == key }
    when (val row = shown.line.row) {
        is MadeRow.Tool -> (key as? Key.Tool)?.let { its -> OfTool(row.toolRow, its.tag, cantSave, words, canChange, if (page == null) null else does) }
        is MadeRow.Running -> if (page != null) Running(row.runningFlow, page, goes)
        is MadeRow.Flow -> (key as? Key.Flow)?.let { its -> OfFlow(row.flowRow, its.id, cantSave, words, canChange, changes) }
        is MadeRow.Skill -> (key as? Key.Skill)?.let { its -> OfSkill(row.skillRow, its.id, cantSave, page?.persona?.title, words, canChange, changes) }
        is MadeRow.Role -> Row(say(words.job(row.role.job)), more = words.role(row.role).map { Marked(say(it), Tone.Soft) })
        is MadeRow.Plugin -> OfPlugin(row.pluginRow, cantSave, words, canChange, changes)
        is MadeRow.Ability -> OfAbility(row.abilityRow, words, canChange, does)
        is MadeRow.Section -> (key as? Key.Section)?.let { its -> Inset(shown.edge) { OfSection(row.sectionRow, its, words, does) } }
        is MadeRow.Choice -> (key as? Key.Choice)?.let { its -> Inset(shown.edge) { OfChoice(row.choiceRow, its, canChange, changes) } }
        is MadeRow.Memory -> words.memory(row.memory).let { (name, means) -> Row(say(name), means?.let { say(it) }) }
        is MadeRow.Source -> Row(say(words.source(row.silentSource)), start = Start.ASign(Sign.Warning, Tone.Amber))
        is MadeRow.Group, is MadeRow.Remark -> Unit
    }
}

@Composable
private fun OfTool(row: ToolRow, tag: String, cantSave: CantSave?, words: MakeupWords, canChange: Boolean, does: ((OnMakeup) -> Unit)?) {
    val way = row.way?.takeIf { row.checked == true && !row.isLocked }?.let { End.Value(say(words.way(it))) }
    val more = words.tool(row).besides(cantSave, words).map { Marked(say(it), Tone.Soft) } + if (row.isChanged) unsaved(cantSave, words) else emptyList()
    val checked = row.checked
    if (does == null) {
        val start = if (row.isLocked) Start.ASign(Sign.Lock, Tone.Faint) else if (checked == null) Start.ASign(Sign.Warning, Tone.Faint) else Start.ACheck(checked)
        return Row(own(row.name), row.summary?.let(::own), start, way, more = more)
    }
    val opens = { does(OnMakeup.OpensTool(tag)) }
    val end = if (way == null) End.Arrow else way + End.Arrow
    if (row.isLocked || checked == null) {
        Row(own(row.name), row.summary?.let(::own), Start.ASign(if (row.isLocked) Sign.Lock else Sign.Warning, Tone.Faint), end, opens, more = more)
    } else {
        CheckRow(own(row.name), checked, if (row.canChange && canChange) ({ does(OnMakeup.Changes(Tap.Tool(tag, it))) }) else null, opens, row.summary?.let(::own), end, more)
    }
}

/** A flow that runs. Its name can have a time of day in it, as in "Wake at 07:30", and only its card has that in a form that fits the phone's clock. */
@Composable
private fun Running(flow: RunningFlow, page: MakeupPage, goes: (ToMakeup) -> Unit) {
    val card = page.running.find { it.key.id == flow.id }
    val start = Start.ADot(if (flow.isActive) Stands.Well else Stands.Off)
    if (card == null) return Row(own(flow.name), start = start)
    val clock = clock()
    val leads = rememberOffers().has(AppPart.Flows, card.key.computer)
    val flows = remember(page.owners, page.computer, clock) {
        FlowWords({ fonso -> page.owners.find { it.id == fonso }?.name }, { null }, clock)
    }
    Row(
        timed { now -> flows.name(card.name, now) } ?: own(flow.name), timed { now -> flows.line(card, now) }, start, if (leads) End.Arrow else null, if (leads) ({ goes(ToMakeup.Flow(card.key)) }) else null,
    )
}

@Composable
private fun OfFlow(row: FlowRow, id: String, cantSave: CantSave?, words: MakeupWords, canChange: Boolean, changes: (Tap) -> Unit) {
    val said = words.flow(row).besides(cantSave, words)
    val more = listOfNotNull(row.`package`?.let { Marked(exact(it), Tone.Soft) }) +
        // Why it wasn't saved is always the last of them.
        said.mapIndexed { at, line -> Marked(say(line), if (row.notSaved != null && at == said.lastIndex) Tone.Brick else Tone.Soft) } +
        if (row.isChanged && row.notSaved == null) unsaved(cantSave, words) else emptyList()
    val end = words.active(row)?.let { End.Value(say(it)) }
    val start = if (row.isLocked) Start.ASign(Sign.Lock, Tone.Faint) else Start.ACheck(row.checked)
    Row(own(row.name), row.purpose?.let(::own), start, end, if (row.canChange && canChange) ({ changes(Tap.Flow(id, !row.checked)) }) else null, more = more)
}

@Composable
private fun OfSkill(row: SkillRow, id: String, cantSave: CantSave?, persona: String?, words: MakeupWords, canChange: Boolean, changes: (Tap) -> Unit) = Column(
    Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 11.dp, bottom = 10.dp),
) {
    fun wishes(wish: SkillWish) = changes(Tap.Skill(id, wish, row.list))
    Paragraph(own(row.title), Letters.Title)
    for (line in words.skill(row, persona)) Paragraph(say(line), Letters.Small)
    if (row.isChanged) for (one in unsaved(cantSave, words)) Paragraph(one.words, Letters.Small, one.tone)
    if (!row.isUnavailable) Beside(Modifier.padding(top = 2.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
        Box(Modifier.weight(1f)) {
            Steps3(
                Use.entries.map { say(words.use(it)) }, row.chosen?.ordinal ?: -1, { wishes(SkillWish.To(Use.entries[it])) },
                can = if (canChange) row.offered.mapTo(HashSet()) { it.ordinal } else emptySet(),
            )
        }
        val resets = words.reset(row)
        when {
            row.isLocked -> Box(Modifier.width(30.dp), Alignment.Center) { SignOf(Sign.Lock, 18.dp, Tone.Faint) }
            resets != null && canChange -> RoundButton(Sign.Reset, say(resets), { wishes(SkillWish.Default) })
        }
    }
    row.confirm?.let { confirm ->
        val use = when (confirm) {
            is io.cortexkit.alfonso.bridge.makeup.Confirm.Keep -> confirm.use
            is io.cortexkit.alfonso.bridge.makeup.Confirm.Use -> confirm.use
        }
        if (canChange) SmallButton(say(words.confirm(confirm)), { wishes(SkillWish.To(use)) }, about = own(row.title))
    }
}

@Composable
private fun OfPlugin(row: PluginRow, cantSave: CantSave?, words: MakeupWords, canChange: Boolean, changes: (Tap) -> Unit) {
    val tone = when (row.note) {
        is PluginNote.NotSaved, PluginNote.StillOn, PluginNote.CantConfirm,
        PluginNote.CannotRevokeAll, PluginNote.UnclearRevokeTarget,
        -> Tone.Brick
        PluginNote.TurningOff -> Tone.Soft
        is PluginNote.NotOffYet, PluginNote.NotKnown, PluginNote.HasChanged, PluginNote.OnlyHereNow, null -> Tone.Amber
    }
    val said = words.plugin(row)
    // "Verify it's you before studio can use it" says already that it isn't on yet. Why it can't be saved is said in any case.
    val more = said.map { Marked(say(it), tone) } + if (row.isChanged && (said.isEmpty() || cantSave?.why == WhyNotSaved.NotOffered)) unsaved(cantSave, words) else emptyList()
    val on = row.checked
    Row(
        own(row.name), start = if (on == null) Start.ASign(Sign.Warning, Tone.Faint) else Start.ACheck(on),
        onTap = if (row.canChange && canChange && on != null) ({ changes(Tap.Plugin(row.`package`, !on)) }) else null, more = more,
    )
}

@Composable
private fun OfAbility(row: AbilityRow, words: MakeupWords, canChange: Boolean, does: (OnMakeup) -> Unit) = Column {
    val plain = words.ability(row.copy(note = null)).size
    val tone = when (row.note) {
        is AbilityNote.NotSaved -> Tone.Brick
        is AbilityNote.MayStillFinish -> Tone.Soft
        is AbilityNote.NotRead, AbilityNote.ChooseAgain, AbilityNote.ChangesStillOff,
        AbilityNote.SaveUnconfirmed, AbilityNote.NotKnown, null,
        -> Tone.Amber
    }
    val more = words.ability(row).mapIndexed { at, line -> Marked(say(line), if (at < plain) Tone.Soft else tone) } +
        if (row.isChanged && row.note == null) listOf(notSaved()) else emptyList()
    val on = row.checked
    val changes = { to: Boolean -> does(OnMakeup.Changes(Tap.Ability(row.id, to))) }
    val isFree = row.canChange && canChange
    if (row.canOpen && on != null) CheckRow(
        own(row.title), on, if (isFree) changes else null, { does(OnMakeup.OpensAbility(row.id, !row.isOpen)) }, say(words.about(row)), End.Unfolds(row.isOpen), more,
    ) else Row(
        own(row.title), say(words.about(row)), if (on == null) Start.ASign(Sign.Warning, Tone.Faint) else Start.ACheck(on),
        onTap = if (isFree && on != null) ({ changes(!on) }) else null, more = more,
    )
    row.changes?.let { checked ->
        Box(Modifier.padding(horizontal = 16.dp)) { Hairline() }
        Row(
            say(words.changesLabel()), words.changesHelp(row.id)?.let { say(it) }, Start.ACheck(checked),
            onTap = if (canChange && row.canEditChanges) ({ does(OnMakeup.Changes(Tap.AbilityChanges(row.id, !checked))) }) else null,
            isFromTop = true,
        )
    }
}

/** What an ability may reach stands below it in the color of the paper, so that nobody takes one of its choices for an ability. */
@Composable
private fun Inset(edge: Edge, content: @Composable () -> Unit) {
    val upper = if (edge == Edge.First || edge == Edge.Only) 14.dp else 0.dp
    val lower = if (edge == Edge.Last || edge == Edge.Only) 14.dp else 0.dp
    val shape = remember(edge) { RoundedCornerShape(upper, upper, lower, lower) }
    Box(Modifier.padding(start = 12.dp, end = 12.dp, bottom = if (lower > 0.dp) 12.dp else 0.dp).fillMaxWidth().background(colors.paper, shape)) { content() }
}

@Composable
private fun OfSection(row: SectionRow, key: Key.Section, words: MakeupWords, does: (OnMakeup) -> Unit) = Column {
    Row(own(row.label), end = End.Value(say(words.limit(row))), more = row.empty?.let { listOf(Marked(own(it), Tone.Soft)) }.orEmpty())
    if (row.hasSearch) {
        var typed by rememberSaveable { mutableStateOf("") }
        SearchField(
            say(R.string.makeup_reach_search), typed,
            onType = {
                typed = it
                does(OnMakeup.Searches(key.ability, key.list, it))
            },
        )
    }
}

@Composable
private fun OfChoice(row: ChoiceRow, key: Key.Choice, canChange: Boolean, changes: (Tap) -> Unit) = Row(
    own(row.label), row.detail?.let(::own), if (row.isRound) Start.AChoice(row.isPicked) else Start.ACheck(row.isPicked),
    onTap = if (canChange) ({ changes(Tap.Pick(key.ability, key.list, key.choice)) }) else null,
)
