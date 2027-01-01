package io.cortexkit.alfonso.writing

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.context.PanelFills
import io.cortexkit.alfonso.bridge.features.PanelPage
import io.cortexkit.alfonso.bridge.panel.Below
import io.cortexkit.alfonso.bridge.panel.Line
import io.cortexkit.alfonso.bridge.panel.ListIs
import io.cortexkit.alfonso.bridge.panel.NotChanged
import io.cortexkit.alfonso.bridge.panel.OnPanel
import io.cortexkit.alfonso.bridge.panel.Row
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.setup.PlanRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.FootPanel
import io.cortexkit.alfonso.ui.FootPanelPage
import io.cortexkit.alfonso.ui.ModelRow
import io.cortexkit.alfonso.ui.PanelHead
import io.cortexkit.alfonso.ui.PanelNote
import io.cortexkit.alfonso.ui.PanelRow
import io.cortexkit.alfonso.ui.PanelTop
import io.cortexkit.alfonso.ui.PanelTotal
import io.cortexkit.alfonso.ui.PanelWords as WordsInPanel
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.SmallChoice
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.ProgramModelLine
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.ContextWords
import io.cortexkit.alfonso.words.PanelWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SetupWords
import io.cortexkit.alfonso.words.fonsoName

/**
 * What the panel of a Fonso shows beside the ways to add something. It's made of three pages of the core.
 *
 * @property model null until the core has made that page.
 * @property plan null when no plan waits, and while nobody knows it.
 * @property context null until the core has made that page.
 */
@Immutable
data class CreaturePage(val isOpen: Boolean, val model: PanelPage? = null, val plan: PlanRow? = null, val context: PanelFills? = null)

/** What the person does with it. */
sealed interface OnCreature {
    data object Opens : OnCreature
    data object Closes : OnCreature
    data class WithModel(val what: OnPanel) : OnCreature

    /** To the plan that waits, where it's decided when it begins. */
    data object GoesToPlan : OnCreature

    /** To everything that fills the context. */
    data object GoesToContext : OnCreature

    /** Opens the sheet about installing or setting up a program on one computer, over the panel. */
    data class OpensProgram(val computer: ComputerKey, val program: Program) : OnCreature
}

/** Its list of models is open. */
internal val CreaturePage.isList get() = model?.its?.list?.isOpen == true

/**
 * The panel that the creature's button opens over the bar: the model, a plan that waits, how full the context is, and the ways to add something.
 *
 * @param ways of these there's room in the message. None when it's full. Null where nothing can be added at all.
 * @param most so many files one message takes.
 */
@Composable
fun CreaturePanel(page: CreaturePage, ways: List<Way>?, most: Long, to: To.AFonso, adds: (Way) -> Unit, does: (OnCreature) -> Unit) {
    FootPanel(if (page.isList) say(R.string.model_label) else say(fonsoName(to.name))) {
        val model = page.model
        if (model != null && page.isList) Models(model.its.list, model.on, model.trouble, { does(OnCreature.WithModel(it)) }) { computer, program -> does(OnCreature.OpensProgram(computer, program)) }
        else FootPanelPage {
            Head(model, to, does)
            page.plan?.let { PanelRow(Sign.Timer, say(R.string.setup_new_plan), say(SetupWords.planRow(it))) { does(OnCreature.GoesToPlan) } }
            // The demo has no numbers for how full the context is, so this row would only lead to a page that says that there are none.
            if (WaysOut.areOpen) page.context?.let { Filled(it) { does(OnCreature.GoesToContext) } }
            if (ways != null) Ways(ways, most, adds)
        }
    }
    page.model?.its?.sheet?.let { ModelChangeSheet(it) { action -> does(OnCreature.WithModel(action)) } }
}

@Composable
private fun Head(page: PanelPage?, to: To.AFonso, does: (OnCreature) -> Unit) {
    val line = page?.its?.line
    val shown = when (line) {
        is Line.Chosen -> line.shown
        is Line.Fixed -> line.shown
        Line.NotKnown, null -> null
    }
    PanelHead(
        page?.face?.shown() ?: to.face, say(R.string.command_dismiss), { does(OnCreature.Closes) }, shown?.let { say(PanelWords.name(it.name)) },
        shown?.let(PanelWords::how)?.let { say(it) }, if (line is Line.Chosen) ({ does(OnCreature.WithModel(OnPanel.OpensList)) }) else null,
    ) {
        page?.its?.standsIn?.let { PanelNote(say(PanelWords.standsIn(it)), Tone.Amber) }
        val below = page?.its?.below ?: Below.Room
        val change = page?.its?.change
        if (change != null) PendingModelChange(change) { does(OnCreature.WithModel(it)) }
        else if (below != Below.Nothing) PanelNote(PanelWords.below(below, page?.name ?: to.name, page?.on ?: to.computer)?.let { say(it) }, below.tone)
    }
}

private val Below.tone get() = if (this is Below.NotChanged && why != NotChanged.NotKnown) Tone.Brick else Tone.Soft

@Composable
private fun Filled(fills: PanelFills, onTap: () -> Unit) {
    val bar = (fills as? PanelFills.Bar)?.bar
    val total = bar?.total
    if (bar != null && total != null) return PanelTotal(
        say(ContextWords.tokens(total)), say(ContextWords.total(bar)), bar.used?.let { say(ContextWords.share(it)) }, bar.stretches.map { it.shown() },
        ContextWords.past(bar.isPastTheWindow)?.let { say(it) }, onTap,
    )
    WordsInPanel(say(ContextWords.fills(fills) ?: return), onTap)
}

// ---- The list of models ----

@Composable
private fun ColumnScope.Models(list: io.cortexkit.alfonso.bridge.panel.List, computer: ComputerName?, trouble: io.cortexkit.alfonso.bridge.causes.Trouble?, does: (OnPanel) -> Unit, opensProgram: (ComputerKey, Program) -> Unit) {
    var search by rememberSaveable { mutableStateOf("") }
    Column(Modifier.heightIn(max = HIGHEST)) {
        PanelTop(say(R.string.model_label), say(R.string.hire_back)) { does(OnPanel.ClosesList) }
        // It opens where the current one is. While somebody searches, the first one fits best.
        val rows = list.rows
        val state = remember(rows.isEmpty()) { LazyListState(if (search.isBlank()) rows.indexOfFirst { it.isCurrent }.coerceAtLeast(0) else 0) }
        LaunchedEffect(search) { if (search.isNotBlank()) state.scrollToItem(0) }
        val programLine = ((list.`is` as? ListIs.NothingToChoose)?.empty?.why as? ModelsWhy.Program)?.line
        val words = if (programLine != null || trouble != null) null else PanelWords.list(list.`is`, computer)
        if (trouble != null) {
            io.cortexkit.alfonso.ui.things.TroubleLines(trouble, actions = null, retry = if (list.`is` == ListIs.Failed) ({ does(OnPanel.TriesAgain) }) else null)
        }
        if (programLine != null) {
            // Where the models would stand. The program's sheet opens over the panel, and once it is ready the list fills in here.
            ProgramModelLine(programLine, computer, opensProgram)
        } else if (trouble == null && words == null) LazyColumn(Modifier.weight(1f, fill = search.isNotEmpty()), state) {
            items(rows, { "${it.provider}/${it.model}" }) { Model(it, does) }
        } else if (words != null) Column(Modifier.weight(1f, fill = search.isNotEmpty()).padding(start = 16.dp, end = 16.dp, top = 6.dp, bottom = 16.dp)) {
            Paragraph(say(words))
            if (list.`is` == ListIs.Failed) SmallButton(say(R.string.try_again), { does(OnPanel.TriesAgain) }, look = ButtonLook.Plain)
        }
        // Without a list there's nothing to search in.
        if (programLine == null && trouble == null && (words == null || list.`is` is ListIs.NothingFound)) Box(Modifier.padding(top = 6.dp)) {
            SearchField(say(R.string.panel_search), search, {
                search = it
                does(OnPanel.Searches(it))
            })
        }
    }
}

/** So high the list becomes at most. Something of the chat is still seen above it. */
private val HIGHEST = 520.dp

@Composable
private fun Model(row: Row, does: (OnPanel) -> Unit) = ModelRow(
    row.provider, say(PanelWords.name(row.name)), row.apart?.let(PanelWords::apart)?.let { say(it) }, row.isCurrent, { does(OnPanel.TapsRow(row.provider, row.model)) },
    listOf(
        row.efforts.map {
            SmallChoice(own(it.effort), it.isChosen, if (it.isDefault) say(R.string.panel_default) else null, say(PanelWords.effort(it))) { does(OnPanel.TapsEffort(row.provider, row.model, it.effort)) }
        },
        row.speeds.map { SmallChoice(say(PanelWords.speed(it.speed)), it.isChosen) { does(OnPanel.TapsSpeed(row.provider, row.model, it.speed)) } },
    ),
)
