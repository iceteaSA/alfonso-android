package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The parts for things that can do something by themselves, and for a page that is one picture. */
class ThingsTest : ScreenTest() {
    private val displays = listOf(Display.Light, Display.Dark, Display.Large)

    @Test
    fun things() = looks("things", displays) {
        Page(own("Automations"), {}, say(R.string.page_back)) {
            item("search") {
                val place = rememberMenuPlace()
                SearchField(own("Search"), "", {}, 200) { Picker(own("All automations"), {}, place, sign = Sign.Filter, isHigh = true) }
            }
            item("group") {
                ThingCard(
                    Found(own("GitHub watches")), {}, Start.AnIcon("git-pull-request"), leads = true, words = Found(own("Each wakes one Fonso when a pull request, an issue or a run changes.")),
                    marks = listOf(CardMark(own("Template")), CardMark(own("1 failed"), Tone.Brick)), beside = own("5"),
                )
            }
            item("template") {
                ThingCard(
                    Found(own("Reminders")), {}, Start.AnIcon("a-sign-of-tomorrow"), end = own("12 made"), words = Found(own("Wakes one Fonso once, at a time it picks.")),
                    lines = listOf(CardLine(own("Every Fonso with the Alfonso persona may make one"))),
                )
            }
            item("found") {
                val name = together(listOf(Found(own("Remind Juniper at ")), Found(own("18:00"))))
                ThingCard(
                    name, {}, Start.AFace(FaceOf("juniper.png"), FaceSize.Small), words = Found(own("Ask the printer whether the printer is ready."), listOf(28..34)),
                    standing = Standing(Stands.Waits, own("Waiting · Reaches Juniper")),
                )
            }
            item("failed") {
                ThingCard(
                    Found(own("The printer’s list"), listOf(4..10)), {}, Start.AFace(FaceOf("moss.png"), FaceSize.Small),
                    standing = Standing(Stands.Wrong, own("Last run failed · Reaches Moss · last run failed 2h ago")), lines = listOf(CardLine(own("Version 3 is waiting for approval."), Tone.Amber)),
                )
            }
        }
    }

    @Test
    fun facts() = looks("facts", displays) {
        Page(own("harbour-walk #14"), {}, say(R.string.page_back)) {
            item("facts") {
                Facts(
                    listOf(
                        NamedFact(own("Came from"), own("Made from GitHub watches by Juniper")), NamedFact(own("Reaches"), own("Juniper")),
                        NamedFact(own("Runs on"), own("A pull request gets feedback")), NamedFact(own("Current version"), own("3")),
                    ),
                )
            }
            item("signs") {
                Facts(
                    listOf(
                        NamedFact(own("Computer"), own("home-pc and studio"), Sign.Computer), NamedFact(own("By"), own("Tally"), Sign.Person),
                        NamedFact(own("Id"), exact("@cortexkit/flow-board-tidy-with-a-long-name"), Sign.Box),
                    ),
                )
            }
        }
    }

    @Test
    fun `a choice among the Fonsos`() = looks("menu-faces", listOf(Display.Light, Display.Large)) {
        val place = rememberMenuPlace()
        Page(own("Automations"), {}, say(R.string.page_back)) { item("search") { SearchField(own("Search"), "", {}, 200) { Picker(own("Failed"), {}, place, sign = Sign.Filter, isHigh = true) } } }
        Menu(
            listOf(MenuItem(own("All")) {}, MenuItem(own("Failed"), isOn = true) {}, MenuItem(own("Every Fonso"), isOn = true, isApart = true) {}, MenuItem(own("Juniper"), face = FaceOf("juniper.png")) {}),
            place, {},
        )
    }

    @Test
    fun `a sheet about one thing`() = looks("sheet-one", displays) {
        Page(own("Automations"), {}, say(R.string.page_back)) {}
        ListSheet({}, own("Remind Harbour tomorrow at 07:30"), { RoundButton(Sign.Close, say(R.string.page_close), {}) }, isAboutOne = true) {
            item("id") { Box(Modifier.padding(horizontal = 22.dp)) { StandingLine(Standing(Stands.Idle, own("Paused"))) } }
        }
    }

    @Test
    fun `a page with room`() = looks("room", displays) {
        RoomPage(own("The harbour handout"), {}, say(R.string.page_back), above = { Paragraph(own("8 of 13 done"), Letters.Meta, isCentered = true) }) {
            Box(Modifier.fillMaxWidth().height(2_000.dp).box(colors.chosen, 0.dp)) {}
            FloatingButton(own("What’s running"), {}, isUnderWay = true)
        }
    }

    @Test
    fun `a search takes only so many signs`() {
        var typed by mutableStateOf("")
        screen({ SearchField(own("Search"), typed, { typed = it }, longest = 5) }) {
            onNode(hasSetTextAction()).performTextInput("🌊🌊 harbour")
            waitForIdle()
            assertEquals("🌊🌊 ha", typed)
        }
    }

    @Test
    fun `everybody's color can be read as words`() {
        for (display in listOf(Display.Light, Display.Dark)) screen({
            for (color in listOf(0xff4f9c8a, 0xfff2e64b, 0xff101040, 0xffffffff, 0xff000000)) {
                val words = colors.forWords(Color(color))
                val shades = listOf(words.luminance(), colors.card.luminance()).sorted()
                assertTrue("$color in $display", (shades[1] + 0.05f) / (shades[0] + 0.05f) >= 4.5f)
            }
            assertEquals(colors.ink, colors.forWords(colors.ink))
        }, display) {}
    }

    @Test
    fun `what floats can be pressed`() {
        var presses = 0
        screen({ RoomPage(own("A run"), {}, say(R.string.page_back)) { FloatingButton(own("What’s running"), { presses++ }) } }) {
            onNodeWithText("What’s running").performClick()
            assertEquals(1, presses)
        }
    }
}
