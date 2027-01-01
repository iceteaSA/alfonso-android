@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.Words
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class HiringFormStatesTest : ScreenTest() {
    @Test
    fun furtherDownTheForm() = looks("135-form-bottom", listOf(Display.Small), before = { onNode(hasScrollToIndexAction()).performScrollToIndex(4) }) {
        Shown(form)
    }

    @Test
    fun picturesOfUnavailableFields() {
        for (why in NotYet.entries) {
            val blocked = form.form.copy(can = Allowed.No(why)).let {
                when (why) {
                    NotYet.PlaceMissing -> form.withoutPlace.form
                    NotYet.NameMissing -> it.copy(name = it.name.copy(text = Words("")))
                    NotYet.NameTooLong -> it.copy(name = it.name.copy(text = Words("Letters from every harbour")))
                    NotYet.PurposeMissing -> it.copy(purpose = it.purpose.copy(text = Words("")))
                    NotYet.PurposeTooLong -> it.copy(purpose = it.purpose.copy(text = Words("Find the signs. ".repeat(34))))
                    NotYet.ModelMissing -> it.copy(model = null, models = emptyList())
                    NotYet.PictureMissing -> it.copy(hasPicture = false)
                    else -> it
                }
            }
            val page = form.copy(form = blocked, creature = if (blocked.hasPicture) form.creature else Face(null, null))
            // The form from the plus is that picture already.
            if (why != NotYet.PlaceMissing) looks("134-form-${why.name}") { Shown(page) }
        }
        for (read in ReadNow.entries.filter { it != ReadNow.Yes }) {
            val blocked = form.form.copy(can = Allowed.No(NotYet.ModelMissing), model = null, models = emptyList())
            looks("135-models-${read.name}", before = { onNode(hasScrollToIndexAction()).performScrollToIndex(5) }) {
                Shown(form.copy(form = blocked, models = read))
            }
        }
    }

    @Test
    fun `a program that isn't there is why there's no model`() {
        val needs = ModelsWhy.Program(Line(studio, Program.OpenCode, Says.Missing, InstallKind.Install, OpenWith.Install, null, null))
        val blocked = form.form.copy(can = Allowed.No(NotYet.ModelMissing), model = null, models = emptyList(), modelsEmpty = needs)
        looks("135-models-program", Display.all, before = { onNode(hasScrollToIndexAction()).performScrollToIndex(4) }) { Shown(form.copy(form = blocked)) }
        val found = Line(studio, Program.OpenCode, Says.Found, InstallKind.SetUp("1.2"), OpenWith.SetUp, null, null)
        val setup = form.form.copy(can = Allowed.No(NotYet.ModelMissing), model = null, models = emptyList(), modelsEmpty = ModelsWhy.Program(found))
        looks("135-models-program-setup", Display.all, before = { onNode(hasScrollToIndexAction()).performScrollToIndex(4) }) { Shown(form.copy(form = setup)) }
    }

    @Test
    fun `a program line stands in the model's place, opens its sheet, and leaves the form as it was`() {
        val line = Line(studio, Program.OpenCode, Says.Missing, InstallKind.Install, OpenWith.Install, null, null)
        var why by mutableStateOf<ModelsWhy?>(ModelsWhy.Program(line))
        val opened = ArrayList<Pair<io.cortexkit.alfonso.bridge.ComputerKey, Program>>()
        screen({
            val formNow = form.copy(
                form = form.form.copy(
                    model = if (why == null) form.form.model else null,
                    models = if (why == null) form.form.models else emptyList(),
                    modelsEmpty = why, can = Allowed.No(NotYet.ModelMissing),
                ),
            )
            HiringForm(formNow, 19, emptyList(), emptyList(), {}, {}, opensProgram = { c, p -> opened += c to p })
        }) {
            onNodeWithText("Install…").performScrollTo()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Needs OpenCode 2, which isn’t on studio.").assertExists()
            onAllNodesWithText("Needs OpenCode 2, which isn’t on studio.").assertCountEquals(1)
            onNodeWithText("Install…").assertIsDisplayed().performTouchInput { click() }
            assertEquals(listOf(studio to Program.OpenCode), opened)

            // While the sheet was open the person kept typing; once the program is there the ordinary model row is back.
            onNode(hasSetTextAction() and hasText("Harbour-letters")).performTextReplacement("Mila's maps")
            mainClock.advanceTimeBy(1_000)
            why = null
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Install…").assertDoesNotExist()
            onNode(hasSetTextAction() and hasText("Mila's maps")).assertExists()
            onNodeWithText("Claude Opus 5.6").performScrollTo()
        }
    }

    @Test
    fun `a model reason that is only starting has its sentence and no button`() {
        val formNow = form.copy(form = form.form.copy(model = null, models = emptyList(), modelsEmpty = ModelsWhy.Pending))
        screen({ Shown(formNow) }) {
            onNodeWithText("Model Runner is still starting. Its models show in a few minutes.").performScrollTo()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Model Runner is still starting. Its models show in a few minutes.").assertExists()
            onNodeWithText("Install…").assertDoesNotExist()
        }
    }

    @Test
    fun `typing returns the revision of the field the person edited`() {
        val heard = ArrayList<OnHiring>()
        screen({ Shown(form) { heard += it } }) {
            onNode(hasSetTextAction() and hasText("Harbour-letters")).performTextReplacement("Wren")
            waitForIdle()
            assertEquals(listOf(OnHiring.Typed(Field.Name, 5, Words("Wren"))), heard)
        }
    }
}
