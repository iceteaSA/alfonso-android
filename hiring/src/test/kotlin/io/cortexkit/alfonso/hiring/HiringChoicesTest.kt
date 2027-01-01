@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.hiring.ReportsTo
import io.cortexkit.alfonso.bridge.hiring.Runner
import io.cortexkit.alfonso.bridge.hiring.RunnerRow
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class HiringChoicesTest : ScreenTest() {
    private val choices = form.copy(
        form = form.form.copy(
            proposedPersona = "Sign writer", reportsTo = ReportsTo(null, listOf(juniper)),
            runners = form.form.runners + RunnerRow(Runner("opencode2", "OpenCode"), false),
        ),
        place = form.place.copy(computers = form.place.computers + attic),
    )
    private val faces = listOf(FaceOf(juniper.fonso, juniper.face))

    @Test
    fun picturesOfChoices() {
        for (choice in Choice.entries.filter { it != Choice.Computer }) looks("135-choose-${choice.name}", Display.all) {
            HiringChoices(choice, choices, faces, {}, {}, {})
        }
    }

    @Test
    fun `choices send identifiers rather than labels`() {
        val taps = listOf(
            Triple(Choice.Persona, "SWE head", OnHiring.Persona("swe-head")),
            Triple(Choice.Persona, "Sign writer", OnHiring.ProposedPersona),
            Triple(Choice.Head, "Juniper", OnHiring.ReportsTo(juniper.fonso)),
            Triple(Choice.Head, "You", OnHiring.ReportsTo(null)),
            Triple(Choice.Model, "OpenCode", OnHiring.Runner("opencode2")),
            Triple(Choice.Computer, "attic", OnHiring.Computer(attic.key)),
            Triple(Choice.Model, "Claude Opus 5.6", OnHiring.Model("anthropic", "opus")),
        )
        for ((choice, title, action) in taps) {
            val heard = ArrayList<OnHiring>()
            screen({ HiringChoices(choice, choices, faces, { heard += it }, { heard += it }, {}) }) {
                mainClock.advanceTimeBy(1_000)
                onNodeWithText(title).performTouchInput { click() }
                assertEquals(listOf(action), heard)
            }
        }
    }

    @Test
    fun `a runner keeps the sheet open, because its models come into it`() {
        val heard = ArrayList<OnHiring>()
        screen({ Shown(choices) { heard += it } }) {
            onNodeWithText("Model").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("OpenCode").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(listOf(OnHiring.Runner("opencode2")), heard)
            onNodeWithText("RUNNER").assertExists()
        }
    }

    @Test
    fun `another creature and the cross don't submit the form`() {
        val heard = ArrayList<Any>()
        screen({ Shown(form, closes = { heard += "close" }) { heard += it } }) {
            onNodeWithText("Another look").performTouchInput { click() }
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf(OnHiring.Another, "close"), heard)
        }
    }
}
