@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.HireOf
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.PickerPage
import io.cortexkit.alfonso.bridge.features.Picker
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.HirePage
import io.cortexkit.alfonso.bridge.hiring.Named
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.Offers
import io.cortexkit.alfonso.bridge.hiring.Said
import io.cortexkit.alfonso.bridge.hiring.Words
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

private val faces = listOf(FaceOf(juniper.fonso, juniper.face))
internal val pending = HirePage(
    "Harbour-letters", Named("broca", "Model Runner"), Named("opus", "Claude Opus 5.6"), null,
    null, Said.ClosingIsFine, null, false, Offers(false, false, null), false,
)

@Composable
internal fun Shown(page: HiringAt.Form, hires: List<HireOf> = emptyList(), closes: () -> Unit = {}, does: (OnHiring) -> Unit = {}) =
    HiringForm(page, 19, hires, faces, does, closes)

class HiringFormTest : ScreenTest() {
    @Test
    fun picturesOfForm() {
        looks("134-form", Display.all) { Shown(form) }
        looks("134-form-from-plus", Display.all) { Shown(form.withoutPlace) }
        looks("134-form-from-head", Display.all) { Shown(form.at(workspace)) }
        val nameless = form.at(withoutHead, listOf(attic, attic.copy(key = studio, name = studioName, isChosen = true)))
        looks("134-form-without-head") { Shown(nameless.copy(form = nameless.form.copy(name = form.form.name.copy(text = Words("Kestrel")), purpose = form.form.purpose.copy(text = Words(""))))) }
        val onlyWorkspace = form.withoutPlace.let { it.copy(form = it.form.copy(workspace = project.workspace), place = it.place.copy(workspace = project.workspace)) }
        looks("134-form-only-workspace") { Shown(onlyWorkspace) }
        looks("134-form-one-computer") { Shown(form.copy(place = form.place.copy(showsComputer = false))) }
        looks("134-form-hires", Display.all) { Shown(form, listOf(HireOf("1", studioName, pending), HireOf("2", studioName, pending.copy(name = "Tide-tables", rests = true)))) }
        looks("134-form-proposal") { Shown(form.copy(form = form.form.copy(isProposed = true, knownAs = "letters"), place = form.place.copy(canChange = false))) }
    }

    @Test
    fun picturesOfPickers() {
        val away = listOf(computer("studio", ReadNow.Yes), computer("attic", ReadNow.Away))
        val pages = listOf(
            "projects" to projects(), "projects-typed" to searched, "projects-nothing" to projects("lagoon", sections = emptyList()),
            "workspaces" to workspaces(), "workspaces-nothing" to workspaces("lagoon"),
        )
        for ((name, page) in pages) looks("133-$name", Display.all) { Over(page) }
        looks("133-projects-reading") { Over(projects(computers = listOf(computer("studio", ReadNow.NotYet)), sections = emptyList(), line = "Reading the projects…")) }
        looks("133-projects-one-reading") { Over(projects(computers = listOf(computer("studio", ReadNow.Yes), computer("attic", ReadNow.NotYet)))) }
        looks("133-projects-away") { Over(projects(computers = away)) }
        looks("133-projects-none") { Over(projects(sections = emptyList(), computers = away.takeLast(1))) }
        looks("133-projects-unread") { Over(projects(sections = emptyList(), computers = listOf(computer("studio", ReadNow.NotRead)), line = "The projects can’t be read right now.")) }
        looks("133-projects-not-allowed") { Over(projects(computers = listOf(computer("studio", ReadNow.Yes), computer("attic", ReadNow.NotOffered, cannotHire = true)))) }
        looks("133-computers", Display.all) {
            Shown(form)
            ComputerPicker(listOf(attic, attic.copy(key = studio, name = studioName, isChosen = true)), {}, {})
        }
    }

    @Composable
    private fun Over(page: PickerPage) = Shown(form.copy(picker = page))

    @Test
    fun `each row of the place opens its own list`() {
        val heard = ArrayList<OnHiring>()
        screen({ Shown(form) { heard += it } }) {
            onNodeWithText("Project").performTouchInput { click() }
            onNodeWithText("Workspace").performTouchInput { click() }
            assertEquals(listOf(OnHiring.Look(Picker.Project), OnHiring.Look(Picker.Workspace)), heard)
        }
    }

    @Test
    fun `in a proposal the place is a fact`() {
        val heard = ArrayList<OnHiring>()
        screen({ Shown(form.copy(place = form.place.copy(canChange = false))) { heard += it } }) {
            for (row in listOf("Project", "Workspace", "Computer")) onNodeWithText(row).performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(emptyList<OnHiring>(), heard)
        }
    }

    @Test
    fun `a repeat carries the same form number until the core updates the button`() {
        var current by mutableStateOf(form)
        val heard = ArrayList<OnHiring>()
        screen({ Shown(current) { heard += it } }) {
            val button = onNodeWithText("Hire Harbour-letters")
            repeat(2) { button.performTouchInput { click() } }
            assertEquals(listOf(OnHiring.Hire(71), OnHiring.Hire(71)), heard)
            current = form.copy(form = form.form.copy(number = 72, can = Allowed.No(NotYet.Hiring)))
            waitForIdle()
            button.performTouchInput { click() }
            assertEquals(listOf(OnHiring.Hire(71), OnHiring.Hire(71)), heard)
        }
    }
}
