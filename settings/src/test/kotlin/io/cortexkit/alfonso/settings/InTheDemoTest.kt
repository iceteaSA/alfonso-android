@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onAllNodesWithText
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test

/** The demo has no account, no pairing and no way to Android or to a website, so nothing on these pages offers one. */
class InTheDemoTest : ScreenTest() {
    private val facts = SettingsFacts(AccountCard("mila@harbour.example", "Pixel 8", null, null), Appearance.Light, true, 1_000, canDelete = true, version = "1.0 (12)")

    @After
    fun opens() = WaysOut.opens()

    /** Which of these words are on the page, in the real app and in the demo. */
    private fun shows(words: List<String>, page: @Composable () -> Unit): Pair<List<String>, List<String>> {
        fun now(): List<String> {
            var found = emptyList<String>()
            screen(page, Display.Long) { found = words.filter { onAllNodesWithText(it).fetchSemanticsNodes().isNotEmpty() } }
            return found
        }
        val real = now()
        WaysOut.closes()
        return real to now().also { WaysOut.opens() }
    }

    @Test
    fun `the settings have what the app can show by itself`() {
        val all = listOf(
            "Look & Feel", "Notifications", "App permissions", "Storage", "Vault recovery", "Diagnostics", "Licenses", "Privacy", "Terms",
            "Remove this phone", "Delete account",
        )
        val (real, demo) = shows(all) { SettingsScreen(facts, {}, {}) }
        assertEquals(listOf("Look & Feel", "Licenses"), demo.filter { it in real })
        assertEquals("a name has changed: ${all - real.toSet()}", 0, (all - real.toSet()).size)
    }

    @Test
    fun `nothing is paired, installed or removed`() {
        val (adds, inDemo) = shows(listOf("Add a computer")) { ComputersScreen(listOf(studio)) {} }
        assertEquals(1 to 0, adds.size to inDemo.size)
        val rows = listOf("PROGRAMS", "What this phone may use", "Remove from this phone")
        val (real, demo) = shows(rows) { ComputerScreen(studio, BesideComputer(emptyList(), null, null), {}, {}) }
        assertEquals(rows, real)
        assertEquals(listOf("What this phone may use"), demo)
    }
}
