package io.cortexkit.alfonso.fonso

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.AutomationKey
import io.cortexkit.alfonso.bridge.features.MakeupPage
import io.cortexkit.alfonso.bridge.features.OnMakeup
import io.cortexkit.alfonso.bridge.features.OpenTool
import io.cortexkit.alfonso.bridge.makeup.Bar
import io.cortexkit.alfonso.bridge.makeup.CantSave
import io.cortexkit.alfonso.bridge.makeup.Hold
import io.cortexkit.alfonso.bridge.makeup.Key
import io.cortexkit.alfonso.bridge.makeup.Place
import io.cortexkit.alfonso.bridge.makeup.Said
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.SaveButtons
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.MakeupWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R

/** Where the page about what a Fonso is made of leads. */
sealed interface ToMakeup {
    data object Back : ToMakeup

    /** The same page once more, on the computer that the Fonso is on now. */
    data class OpenThere(val fonso: FonsoId) : ToMakeup

    /** The page of a flow that runs for this Fonso. */
    data class Flow(val flow: AutomationKey) : ToMakeup
}

/** What the question before everything is given up leads to. */
private enum class GivesUp { ToStay, ToLeave }

/**
 * What a Fonso is made of: seven tabs, the page of a single tool over them, and what isn't saved yet at the foot.
 *
 * **Nobody leaves with something unsaved without being asked,** neither with the button nor with Android's gesture. While a save is under way, only
 * the core can end it, and nothing leads away.
 *
 * @param means how Android checks the person on this phone.
 */
@Composable
fun MakeupScreen(page: MakeupPage?, means: Means?, does: (OnMakeup) -> Unit, goes: (ToMakeup) -> Unit) {
    val words = remember(page?.fonso?.name, page?.computer?.name) { MakeupWords(page?.fonso?.name, page?.computer?.name) }
    // Each tab keeps its place while another one is in front, or the page of a tool.
    val states = Tab.entries.map { key(it) { rememberPage() } }
    val hand = rememberTurned()
    var asks by rememberSaveable { mutableStateOf<GivesUp?>(null) }
    val bar = page?.bar
    val isUnsaved = bar != null && bar.changes > 0
    val isHeld = bar?.canLeave == false
    val back = { if (!isHeld) if (isUnsaved) asks = GivesUp.ToLeave else goes(ToMakeup.Back) }
    // Only then, because Android shows a preview of the page below as long as nobody else wants the gesture.
    BackHandler(isUnsaved || isHeld, back)
    val foot: (@Composable ColumnScope.() -> Unit)? = if (bar == null || !bar.hasSomethingToSay) null else ({
        Unsaved(bar, bar.cantSaveHere(page.tool, page.rows?.tab), words, { does(OnMakeup.Save) }) { if (isUnsaved) asks = GivesUp.ToStay }
    })
    val tool = page?.tool
    if (page != null && tool != null) {
        ToolScreen(tool, page.frame?.isOpen == true, words, foot, does)
        BackHandler { does(OnMakeup.OpensTool(null)) }
    } else {
        val frame = page?.frame
        val tab = page?.rows?.tab
        val blocks = remember(page?.rows) { page?.rows?.let { blocksOf(it.lines) }.orEmpty() }
        Page(
            say(words.title()), back, say(R.string.page_back), state = states[(tab ?: Tab.Tools).ordinal], hasCome = frame != null, foot = foot,
            above = {
                if (page != null && frame != null) {
                    words.persona(page.persona)?.let { Persona(say(it)) }
                    words.personaChange(page.personaChange)?.let { Persona(say(it)) }
                    Tabs(frame.tabs.map { say(words.tab(it)) }, frame.tabs.indexOf(tab), { does(OnMakeup.Shows(frame.tabs[it])) }, quietly(page.fonso.face))
                }
            },
        ) {
            if (page == null || frame == null) return@Page
            item("above") {
                val clock = clock()
                timed { now -> words.above(frame, now, clock) }?.let { Note(it) }
            }
            if (frame.place == Place.Elsewhere) item("there") {
                MainButton(say(R.string.makeup_open_there), { goes(ToMakeup.OpenThere(page.fonso.id)) }, look = ButtonLook.Plain)
            }
            tab(blocks, page, tab ?: Tab.Tools, words, hand, does, goes)
        }
    }
    page?.sheet?.let { PluginSheet(it, page.cannotSign, page.computer?.name, words, means, does) }
    val gives = asks
    if (bar != null && isUnsaved && gives != null) {
        val stays = { asks = null }
        DiscardMakeup(bar, words, stays) {
            stays()
            does(OnMakeup.Discard)
            if (gives == GivesUp.ToLeave) goes(ToMakeup.Back)
        }
    }
}

/** The question before everything is given up. The page asks it, and at the desk also whatever leads away beside the page. */
@Composable
fun DiscardMakeup(bar: Bar, words: MakeupWords, stays: () -> Unit, discards: () -> Unit) {
    val heading = words.discard(bar)
    Sheet(stays, say(heading.title), heading.text?.let { say(it) }) {
        MainButton(say(R.string.makeup_keep_editing), stays)
        MainButton(say(R.string.makeup_discard_yes), discards, look = ButtonLook.DangerPlain)
    }
}

/** The small line between the title of the page and its tabs. */
@Composable
internal fun Persona(line: Words) = Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 10.dp)) { Paragraph(line, isCentered = true) }

private val Bar.hasSomethingToSay get() = changes > 0 || isSaving || said.isNotEmpty() || hold != null

/** The change that keeps the others from being saved. When there are several, the one that the person is looking at. The rows name them all. */
private fun Bar.cantSaveHere(tool: OpenTool?, tab: Tab?): CantSave? =
    cantSave.find { tool != null && it.row == Key.Tool(tool.tag) } ?: cantSave.find { it.tab == tab } ?: cantSave.firstOrNull()

/**
 * What isn't saved yet, what became of the last save, and the two buttons.
 *
 * @param cantSave the change that has to be taken back or to wait before anything can be saved.
 */
@Composable
private fun Unsaved(bar: Bar, cantSave: CantSave?, words: MakeupWords, saves: () -> Unit, cancels: () -> Unit) {
    // Two reasons can have the same sentence, and a person has to read it only once.
    val said = bar.said.distinctBy { words.said(it) }.map { say(words.said(it)) to if (it == Said.Saved) Tone.Moss else Tone.Amber } +
        listOfNotNull(words.endsElsewhere(bar)?.let { say(it) to Tone.Amber })
    if (said.isNotEmpty()) Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 6.dp), Arrangement.spacedBy(4.dp)) {
        for ((line, tone) in said) Paragraph(line, Letters.Small, tone)
    }
    if (bar.changes == 0L && !bar.isSaving) return
    val hold = bar.hold
    val press = when {
        bar.isSaving -> Press.UnderWay
        hold == Hold.NotPossible && cantSave != null -> Press.Not(say(words.cantSave(cantSave)))
        hold != null -> Press.Not(say(words.hold(hold)))
        bar.canSave -> Press.Yes
        else -> Press.Not(say(R.string.makeup_not_possible))
    }
    SaveButtons(
        words.changes(bar)?.let { say(it) } ?: own(""), say(R.string.cancel), cancels, say(words.save(bar)), saves, press,
        // Why it can't be saved stands at "Save".
        if (bar.canLeave) Press.Yes else Press.Not(say(R.string.makeup_saving)),
    )
}

/** Which of the parts that fold were turned by the person, and so stand the other way than at first. */
@Composable
internal fun rememberTurned(): Turned = rememberSaveable(saver = androidx.compose.runtime.saveable.listSaver({ it.all }, { Turned(it) })) { Turned(emptyList()) }

@androidx.compose.runtime.Stable
internal class Turned(turned: List<String>) {
    var all by mutableStateOf(turned)
        private set

    fun isOpen(what: String, atFirst: Boolean) = (what in all) != atFirst
    fun turns(what: String) {
        all = if (what in all) all - what else all + what
    }
}
