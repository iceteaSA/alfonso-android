@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.writing

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.context.Bar
import io.cortexkit.alfonso.bridge.context.PanelFills
import io.cortexkit.alfonso.bridge.context.Part
import io.cortexkit.alfonso.bridge.context.Share
import io.cortexkit.alfonso.bridge.context.Stretch
import io.cortexkit.alfonso.bridge.context.Tokens
import io.cortexkit.alfonso.bridge.features.PanelPage
import io.cortexkit.alfonso.bridge.panel.Apart
import io.cortexkit.alfonso.bridge.panel.Below
import io.cortexkit.alfonso.bridge.panel.EffortChip
import io.cortexkit.alfonso.bridge.panel.Empty
import io.cortexkit.alfonso.bridge.panel.Line
import io.cortexkit.alfonso.bridge.panel.ListIs
import io.cortexkit.alfonso.bridge.panel.NotChanged
import io.cortexkit.alfonso.bridge.panel.OnPanel
import io.cortexkit.alfonso.bridge.panel.Page
import io.cortexkit.alfonso.bridge.panel.Provider
import io.cortexkit.alfonso.bridge.panel.Row
import io.cortexkit.alfonso.bridge.panel.Shown
import io.cortexkit.alfonso.bridge.panel.Speed
import io.cortexkit.alfonso.bridge.panel.SpeedChip
import io.cortexkit.alfonso.bridge.panel.StandsIn
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line as ProgramLine
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.setup.PlanRow
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** The panel that the creature's button opens: the model and its list, a plan, the context, and the ways to add something. */
class CreaturePanelTest : ScreenTest() {
    private val opus = Shown("anthropic", "claude-opus-5-6", "Claude Opus 5.6", "high", null)

    private fun row(provider: String, name: String, efforts: List<String>, chosen: String? = null, speeds: List<Speed> = emptyList(), apart: Apart? = null) = Row(
        provider, name.lowercase().replace(' ', '-').replace('.', '-'), name, apart, isCurrent = chosen != null, efforts.map { EffortChip(it, isDefault = it == "medium", isChosen = it == chosen) },
        speeds.map { SpeedChip(it, isChosen = chosen != null && it == Speed.Standard) },
    )

    private val fast = listOf(Speed.Standard, Speed.Fast)
    private val rows = listOf(
        row("anthropic", "Claude Opus 5.6", listOf("low", "medium", "high", "max"), "high", fast),
        row("anthropic", "Claude Sonnet 5", listOf("low", "medium", "high")),
        row("openai", "GPT-5.6", listOf("low", "medium", "high", "xhigh"), speeds = fast, apart = Apart(Provider("openai", "OpenAI", true), perToken = false)),
        row("openrouter", "GPT-5.6", listOf("low", "medium", "high"), apart = Apart(Provider("openrouter", "OpenRouter", true), perToken = true)),
        row("nobody-knows", "Harbour 2", emptyList(), speeds = listOf(Speed.Standard, Speed.Ultrafast, Speed.Other("turbo", "Turbo")), apart = Apart(null, perToken = true)),
    )
    private val list = io.cortexkit.alfonso.bridge.panel.List(isOpen = false, ListIs.Here, rows)
    private val its = Page(Line.Chosen(opus), null, Below.Nothing, list, isCurrent = true)
    private val stretches = listOf(
        Part.SystemPrompt to 0.05, Part.ToolDefinitions to 0.09, Part.Memory to 0.04, Part.ProjectDocs to 0.02, Part.Summaries to 0.15, Part.RecentMessages to 0.12, Part.ToolCalls to 0.15,
    ).map { (part, share) -> Stretch(part, share) }
    private val bar = Bar(Tokens(124_000, false), 200_000, Share(0.62, false), false, now, stretches)
    private val all = CreaturePage(isOpen = true, page(its), PlanRow.Waits, PanelFills.Bar(bar))

    private fun page(its: Page) = PanelPage(FonsoId("juniper"), "Juniper", Face("juniper.png", Rgb(0x6a9a5b)), home, its, trouble = null)
    private fun with(its: Page) = all.copy(model = page(its), plan = null)
    private fun listed(what: ListIs, some: List<Row> = emptyList()) = with(its.copy(list = io.cortexkit.alfonso.bridge.panel.List(isOpen = true, what, some)))

    @Composable
    private fun Shows(page: CreaturePage, ways: List<Way> = Way.entries, adds: (Way) -> Unit = {}, does: (OnCreature) -> Unit = {}) =
        Stand(BarPage(toJuniper, hasButton = true), panel = { CreaturePanel(page, ways, 8, toJuniper, adds, does) })

    @Test
    fun panel() {
        looks("panel", Display.all) { Shows(all) }
        looks("panel-before-the-core") { Shows(CreaturePage(isOpen = true)) }
        looks("panel-without-a-model") { Shows(with(its.copy(line = Line.Fixed(null)))) }
        looks("panel-fixed") { Shows(with(its.copy(line = Line.Fixed(opus.copy(effort = null))))) }
        looks("panel-fast") { Shows(with(its.copy(line = Line.Chosen(opus.copy(speed = Speed.Fast)), below = Below.FromTheNextMessage))) }
        looks("panel-stands-in", listOf(Display.Light, Display.Large)) {
            Shows(with(its.copy(standsIn = StandsIn("Claude Opus 5.6", "GPT-5.6"), below = Below.Apart(Apart(Provider("anthropic", "Anthropic", true), true)))))
        }
        looks("panel-changing") { Shows(with(its.copy(below = Below.Changing))) }
        looks("panel-checking") { Shows(with(its.copy(below = Below.Checking))) }
        looks("panel-room-kept") { Shows(with(its.copy(below = Below.Room))) }
        looks("panel-internal-plan") { Shows(all.copy(plan = PlanRow.Internal)) }
        looks("panel-files-only") { Shows(all, listOf(Way.File)) }
        looks("panel-full") { Shows(all, emptyList()) }
    }

    @Test
    fun `why the model wasn't changed`() {
        val whys = listOf(
            NotChanged.NotFromThePhone, NotChanged.NotYet, NotChanged.HasANewChat, NotChanged.NoSuchSpeed, NotChanged.NoSuchModel, NotChanged.Moves, NotChanged.HasMoved, NotChanged.Refused,
            NotChanged.NotSent, NotChanged.Storage(isFull = true), NotChanged.Storage(isFull = false), NotChanged.NotKnown,
        )
        for ((at, why) in whys.withIndex()) looks("panel-not-changed-${'a' + at}") { Shows(with(its.copy(below = Below.NotChanged(why)))) }
    }

    @Test
    fun `the context without its parts`() {
        looks("panel-context-past") { Shows(all.copy(context = PanelFills.Bar(bar.copy(total = Tokens(212_000, true), used = Share(1.06, true), isPastTheWindow = true)))) }
        looks("panel-context-reading") { Shows(all.copy(context = PanelFills.Reading)) }
        looks("panel-context-not-managed") { Shows(all.copy(context = PanelFills.NotManaged(Tokens(80_000, false)))) }
        looks("panel-context-starts") { Shows(all.copy(context = PanelFills.StartsWithNextMessage)) }
        looks("panel-context-cannot") { Shows(all.copy(context = PanelFills.CannotBreakDown)) }
        looks("panel-context-not-read") { Shows(all.copy(context = PanelFills.NotRead)) }
    }

    @Test
    fun models() {
        looks("models", Display.all) { Shows(listed(ListIs.Here, rows)) }
        // The list opens where the current one is.
        val far = List(12) { row("openai", "Model $it", listOf("low", "high")) } + rows
        looks("models-far-down") { Shows(listed(ListIs.Here, far)) }
        looks("models-reading") { Shows(listed(ListIs.Reading)) }
        looks("models-failed") { Shows(listed(ListIs.Failed)) }
        looks("models-none") { Shows(listed(ListIs.NothingToChoose(null))) }
        looks("models-pending") { Shows(listed(ListIs.NothingToChoose(Empty(ModelsWhy.Pending, "OpenCode 2")))) }
        looks("models-no-login") { Shows(listed(ListIs.NothingToChoose(Empty(ModelsWhy.NoLoginFits, "OpenCode 2")))) }
        looks("models-switched-off") { Shows(listed(ListIs.NothingToChoose(Empty(ModelsWhy.SwitchedOff, "OpenCode 2")))) }
        val needs = ProgramLine(io.cortexkit.alfonso.bridge.ComputerKey("studio"), Program.OpenCode, Says.Missing, InstallKind.Install, OpenWith.Install, null)
        looks("models-program", Display.all) { Shows(listed(ListIs.NothingToChoose(Empty(ModelsWhy.Program(needs), "OpenCode 2")))) }
        looks("models-nothing-found", before = { onNode(hasSetTextAction() and hasText("Search models")).performTextReplacement("opuss") }) { Shows(listed(ListIs.NothingFound("opuss"))) }
    }

    @Test
    fun `each thing to press`() {
        val heard = ArrayList<Any>()
        fun taps(page: CreaturePage, words: String, expected: Any, isSaid: Boolean = false) = screen({ Shows(page, adds = { heard += it }) { heard += it } }) {
            heard.clear()
            (if (isSaid) onNodeWithContentDescription(words) else onNodeWithText(words, substring = words == "Claude Opus 5.6")).performTouchInput { click() }
            waitForIdle()
            assertEquals(words, listOf(expected), heard)
        }
        taps(all, "Claude Opus 5.6", OnCreature.WithModel(OnPanel.OpensList))
        taps(all, "Dismiss", OnCreature.Closes, isSaid = true)
        taps(all, "New plan", OnCreature.GoesToPlan)
        taps(all, "124k", OnCreature.GoesToContext)
        taps(all, "Photo", Way.Photo)
        taps(all, "Camera", Way.Camera)
        taps(all, "File", Way.File)
        taps(all, "Draw", Way.Draw)
        val open = listed(ListIs.Here, rows)
        taps(open, "Back", OnCreature.WithModel(OnPanel.ClosesList), isSaid = true)
        taps(open, "Claude Sonnet 5", OnCreature.WithModel(OnPanel.TapsRow("anthropic", "claude-sonnet-5")))
        taps(open, "max", OnCreature.WithModel(OnPanel.TapsEffort("anthropic", "claude-opus-5-6", "max")), isSaid = true)
        taps(listed(ListIs.Here, rows.take(1)), "Fast", OnCreature.WithModel(OnPanel.TapsSpeed("anthropic", "claude-opus-5-6", Speed.Fast)), isSaid = true)
        taps(listed(ListIs.Failed), "Try again", OnCreature.WithModel(OnPanel.TriesAgain))
        screen({ Shows(open) { heard += it } }) {
            heard.clear()
            onNode(hasSetTextAction() and hasText("Search models")).performTextReplacement("gpt")
            waitForIdle()
            assertEquals(listOf(OnCreature.WithModel(OnPanel.Searches("gpt"))), heard)
        }
    }

    @Test
    fun `a program that isn't ready stands in the panel and opens its sheet over it`() {
        val studio = io.cortexkit.alfonso.bridge.ComputerKey("studio")
        val needs = ProgramLine(studio, Program.OpenCode, Says.Missing, InstallKind.Install, OpenWith.Install, null)
        val heard = ArrayList<Any>()
        var panelList by mutableStateOf(io.cortexkit.alfonso.bridge.panel.List(isOpen = true, ListIs.NothingToChoose(Empty(ModelsWhy.Program(needs), "OpenCode 2")), emptyList()))
        screen({
            Shows(with(its.copy(list = panelList)), ways = emptyList()) { heard += it }
        }) {
            onNodeWithText("Needs OpenCode 2, which isn’t on ", substring = true).assertExists()
            onAllNodesWithText("Search models", substring = true).assertCountEquals(0)
            onNodeWithText("Install…").performTouchInput { click() }
            assertEquals(listOf(OnCreature.OpensProgram(studio, Program.OpenCode)), heard)
            // Once the program is ready, the ordinary model rows and the search field are back in the panel.
            panelList = panelList.copy(`is` = ListIs.Here, rows = rows)
            mainClock.advanceTimeBy(1_000)
            onAllNodesWithText("Install…").assertCountEquals(0)
            onNodeWithText("Search models", substring = true).assertExists()
        }
    }

    @Test
    fun `a computer's model cause doesn't replace the way to install the program`() {
        val studio = io.cortexkit.alfonso.bridge.ComputerKey("studio")
        val needs = ProgramLine(studio, Program.OpenCode, Says.Missing, InstallKind.Install, OpenWith.Install, null)
        val empty = listed(ListIs.NothingToChoose(Empty(ModelsWhy.Program(needs), "OpenCode 2")))
        val why = "OpenCode hasn't been installed on this computer."
        val trouble = Trouble(
            says = Sentence(Language.English, listOf(Piece.Words(why))), short = null, help = null,
            doubt = null, reason = null, command = null, link = null, quotes = emptyList(),
            step = null, canTryAgain = false, code = null, details = null, computer = null,
        )
        val heard = ArrayList<OnCreature>()
        screen({ Shows(empty.copy(model = checkNotNull(empty.model).copy(trouble = trouble)), ways = emptyList()) { heard += it } }) {
            onAllNodesWithContentDescription(why).assertCountEquals(1)
            onNodeWithText("Install…").performTouchInput { click() }
            assertEquals(listOf(OnCreature.OpensProgram(studio, Program.OpenCode)), heard)
        }
    }
}
