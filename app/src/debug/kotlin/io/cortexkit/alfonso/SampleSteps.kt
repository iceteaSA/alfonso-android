package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.RowsFrom
import io.cortexkit.alfonso.bridge.StepNews
import io.cortexkit.alfonso.bridge.chat.Call
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.DetailState
import io.cortexkit.alfonso.bridge.chat.FileChange
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chat.NamedFonso
import io.cortexkit.alfonso.bridge.chat.Origin
import io.cortexkit.alfonso.bridge.chat.Printing
import io.cortexkit.alfonso.bridge.chat.Sign
import io.cortexkit.alfonso.bridge.chat.Step
import io.cortexkit.alfonso.bridge.chat.StepPage
import io.cortexkit.alfonso.bridge.chat.Whole
import io.cortexkit.alfonso.bridge.display.Below
import io.cortexkit.alfonso.bridge.display.Form
import io.cortexkit.alfonso.bridge.display.MatchGroup
import io.cortexkit.alfonso.bridge.display.Matches
import io.cortexkit.alfonso.bridge.display.NumberedLine
import io.cortexkit.alfonso.bridge.display.PageCard
import io.cortexkit.alfonso.bridge.display.Part
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Width
import io.cortexkit.alfonso.bridge.shells.Changed
import io.cortexkit.alfonso.bridge.shells.Head
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.Text
import io.cortexkit.alfonso.bridge.shells.TextId
import io.cortexkit.alfonso.bridge.shells.What
import io.cortexkit.alfonso.step.AroundStep
import io.cortexkit.alfonso.step.ShownStep
import io.cortexkit.alfonso.step.StepScreen
import io.cortexkit.alfonso.step.ToStep
import kotlinx.coroutines.delay

// Steps with made-up content, because the demo has no chats. The lines come as they are asked for, and the command that runs prints as long as it's open.

private const val RUNS = "A command that runs"
private const val LONG = "A command with 90,000 lines"
private const val CHANGE = "A changed file"
private const val SEARCH = "A search, drawn by its tool"
internal val sampleSteps = listOf(RUNS, LONG, CHANGE, SEARCH)

private const val LINES = 90_000L

/** So many lines a running command keeps in the core, more or less. */
private const val HELD = 5_000L
private val command = Text(TextId.Command, 1, 1, 1, 24, "tides count --each-day")

private fun line(number: Long) = StepLine(number, "day $number: high water at ${number % 24}:${(number * 7 % 60).toString().padStart(2, '0')}, station old-harbour", 0, What.Plain)

private fun step(title: String, state: CallState, first: First, output: Printing?, page: StepPage = StepPage.Plain, sign: Sign = Sign.Terminal, detail: String = "") = Step(
    title, 12L to 14L, true, true, "bash", Call(sign, title, detail, false, false, state, false, unanswered = false, false, null, if (state == CallState.Runs) "" else "0.2 s", System.currentTimeMillis() - 12_000, Form(Below.Nothing), null, title),
    if (output?.from == Origin.Running) Whole.NotStored else Whole.Here, first, false, output, null, null, emptyList(), emptyList(), page, DetailState.None, emptyList<NamedFonso>(),
)

private fun shown(step: Step, lines: (Text) -> List<StepLine>) = ShownStep("sample", StepNews(1, true, step, emptyList(), emptyList<Pair<FonsoId, io.cortexkit.alfonso.bridge.Face>>(), emptyList(), null, CopyIs.None), lines)

@Composable
internal fun SampleStep(which: String, onClose: () -> Unit) {
    var last by remember { mutableStateOf(if (which == LONG) LINES else 40L) }
    var lines by remember { mutableStateOf((1L..minOf(200L, last)).map(::line)) }
    if (which == RUNS) LaunchedEffect(Unit) {
        while (true) {
            delay(250)
            val new = last + 1..last + 25
            last = new.last
            lines = lines.filter { it.number > last - HELD } + new.map(::line)
        }
    }
    val shown = remember(which, lines, last) {
        when (which) {
            CHANGE -> change()
            SEARCH -> search()
            else -> {
                val first = maxOf(1L, last - HELD + 1).takeIf { which == RUNS } ?: 1L
                val output = Printing(Text(TextId.Output, 2, first, last - first + 1, last * 50, null), if (which == RUNS) Origin.Running else Origin.Stored, (first - 1) * 50, false, 0)
                shown(step("Count the tides", if (which == RUNS) CallState.Runs else CallState.Over, First.Command(command, "harbour-walk", null), output)) { if (it.id == TextId.Output) lines else emptyList() }
            }
        }
    }
    StepScreen(
        shown, AroundStep(),
        { what ->
            val from = ((what as? OnStep.Lines)?.from as? RowsFrom.At)?.row
            if (from != null) lines = (lines + (from..minOf(last, from + 199)).map(::line)).distinctBy { it.number }.sortedBy { it.number }
        },
        { if (it == ToStep.Close) onClose() },
    )
}

private fun change(): ShownStep {
    fun head(nth: Long, line: Long, added: Long, removed: Long) = What.Head(Head(nth to 2, "harbour-walk/print/handout.md", null, Changed.Changed, line, null, true, added, removed))
    val lines = listOf(
        "" to head(1, 8, 1, 1), "# Harbour walk" to What.Same(7, 7), "The walk takes an hour." to What.Gone(8), "The upper path takes 35 minutes." to What.New(8), "" to What.Same(9, 9),
        "" to head(2, 21, 2, 0), "## The ramp" to What.Same(20, 20), "8 m long, with a rail on" to What.New(21), "the side of the water." to What.New(22),
    ).mapIndexed { at, (text, what) -> StepLine(at + 1L, text, 0, what) }
    val text = Text(TextId.Change, 3, 1, lines.size.toLong(), 200, null)
    return shown(step("handout.md", CallState.Changed(3, 1), First.Change(FileChange("harbour-walk/print/handout.md", 1, 2, 3, 1, text)), null, sign = Sign.Pencil, detail = "harbour-walk/print")) { lines }
}

private fun search(): ShownStep {
    fun part(shows: Shows) = Part(null, Width.Whole, shows)
    val found = Matches(
        listOf(
            MatchGroup("handout.css", "", null, null, listOf(NumberedLine(4, "@page {", listOf(0L to 5L), null), NumberedLine(31, "@page :first {", listOf(0L to 5L), null))),
            MatchGroup("poster.css", "", null, null, listOf(NumberedLine(2, "@page { size: A2; }", listOf(0L to 5L), null))),
        ),
        3, 3, 0,
    )
    val page = StepPage.Card(PageCard(listOf(part(Shows.Hint("In harbour-walk/print · 3 matches in 2 files")), part(Shows.Matches(found)))))
    return shown(step("“@page”", CallState.Over, First.Nothing, null, page, Sign.Search)) { emptyList() }
}
