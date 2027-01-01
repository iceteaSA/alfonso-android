package io.cortexkit.alfonso.keys

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.features.NeedsOfSignIn
import io.cortexkit.alfonso.bridge.features.ProgramsPage
import io.cortexkit.alfonso.bridge.programs.Bar
import io.cortexkit.alfonso.bridge.programs.FailedWhy
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line
import io.cortexkit.alfonso.bridge.programs.Needs
import io.cortexkit.alfonso.bridge.programs.NoInstall
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.bridge.programs.Shown
import io.cortexkit.alfonso.bridge.programs.TheirWords
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class SignInProgramsTest : ScreenTest() {
    @Test fun `the sign-in list names all visible rows and none under a sheet`() {
        val samples = SignIns(now)
        val more = (1..30).map { at -> row("Tides $at", null, line(home, "tides-$at", account)) }
        val list = samples.list.copy(groups = listOf(samples.groups.first().copy(rows = listOf(samples.claude) + more)))
        var isCovered by mutableStateOf(false)
        val heard = mutableListOf<List<Shown>>()
        screen({
            SignInsScreen(signIns(list), {}, {}, hasSecrets = false, programs = SignInPrograms(null, { heard += it }, { _, _ -> }))
            if (isCovered) Sheet({ isCovered = false }, own("Other page")) {}
        }, Display.Small) {
            waitForIdle()
            val claude = listOf(Shown.SignIn(home.key, "claude"), Shown.SignIn(studio.key, "claude"))
            val last = Shown.SignIn(home.key, "tides-30")
            assertTrue(heard.last().containsAll(claude))
            assertTrue(last !in heard.last())
            onNode(hasScrollToIndexAction()).performScrollToIndex(32)
            waitForIdle()
            val scrolled = heard.last()
            assertTrue(last in scrolled)
            assertTrue(claude.none { it in scrolled })
            runOnIdle { isCovered = true }
            waitForIdle()
            assertEquals(emptyList<Shown>(), heard.last())
            runOnIdle { isCovered = false }
            waitForIdle()
            assertEquals(scrolled, heard.last())
        }
    }

    @Test fun `install opens the named computer and a running install has no install button`() {
        val samples = SignIns(now)
        val signIns = signIns(samples.list.copy(groups = listOf(samples.groups.first().copy(rows = listOf(samples.claude)))))
        val line = Line(studio.key, Program.ClaudeCode, Says.Missing, InstallKind.Install, OpenWith.Install, null, null)
        fun programs(line: Line) = ProgramsPage(emptyList(), listOf(NeedsOfSignIn(studio.key, "claude", Needs(listOf(line), true))), null,
            listOf(studio.key to ComputerName("studio", null)))
        val pressed = mutableListOf<Pair<ComputerKey, Program>>()
        val content: @Composable (Line) -> Unit = {
            SignInsScreen(signIns, {}, {}, programs = SignInPrograms(programs(it), {}, { computer, program -> pressed += computer to program }))
        }
        looks("sign-in-needs-program", Display.all + Display.LargeDark) { content(line) }
        screen({ content(line) }) {
            onNodeWithText("Needs Claude Code, which isn’t on studio.").assertIsDisplayed()
            onNodeWithText("Install…").performTouchInput { click() }
            assertEquals(listOf(studio.key to Program.ClaudeCode), pressed)
        }
        val installing = line.copy(says = Says.Installing(Bar.Loading(84_000_000, 231_000_000)), button = null)
        looks("sign-in-installing-program", Display.all + Display.LargeDark) { content(installing) }
        screen({ content(installing) }) {
            onNodeWithText("Installing Claude Code", substring = true).assertIsDisplayed()
            onNodeWithText("Install…").assertDoesNotExist()
        }
        screen({ content(line.copy(button = null, noInstall = NoInstall.NoList)) }) {
            onNodeWithText("Needs Claude Code, which isn’t on studio.").assertIsDisplayed()
            onNodeWithText("Install…").assertDoesNotExist()
        }
    }

    @Test fun `identical install failures name the computer on each retry`() {
        val samples = SignIns(now)
        val signIns = signIns(samples.list.copy(groups = listOf(samples.groups.first().copy(rows = listOf(samples.claude)))))
        val names = listOf(home.key to ComputerName("home", null), studio.key to ComputerName("studio", null))
        val needs = names.map { (computer, _) ->
            val line = Line(computer, Program.ClaudeCode, Says.Failed(FailedWhy.Message(TheirWords("Install failed"))), InstallKind.Install, OpenWith.TryAgain, null, null)
            NeedsOfSignIn(computer, "claude", Needs(listOf(line), true))
        }
        val pressed = mutableListOf<Pair<ComputerKey, Program>>()
        screen({
            val programs = SignInPrograms(ProgramsPage(emptyList(), needs, null, names), {}, { computer, program -> pressed += computer to program })
            SignInsScreen(signIns, {}, {}, programs = programs)
        }, Display.Long) {
            onNodeWithText("Try again… · home").performTouchInput { click() }
            onNodeWithText("Try again… · studio").performTouchInput { click() }
            assertEquals(listOf(home.key to Program.ClaudeCode, studio.key to Program.ClaudeCode), pressed)
        }
    }
}
