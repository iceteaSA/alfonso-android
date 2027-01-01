package io.cortexkit.alfonso.ui

import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Test

/** A list of things that the person ticks off, and a row with a bar. */
class ToDoTest : ScreenTest() {
    private val link = own("Open sign-ins") to {}

    @Test
    fun toDo() = looks("to-do", listOf(Display.Light, Display.Dark, Display.Large)) {
        Page(own("studio"), {}, say(R.string.page_back)) {
            section(own("What’s left to do"), 4)
            item("rows") {
                RowsCard {
                    ToDoRow(own("Pair your phone"), true, {})
                    ToDoRow(own("Sign in to the plan again"), true, {}, isOnItsWay = true, link = link)
                    ToDoRow(own("Sign in again"), false, {}, link = link)
                    ToDoRow(own("Wake your Fonsos when you have looked at their chats"), false, {}, own("They sleep until then."), isOnItsWay = true, link = link)
                    ToDoRow(own("Print the handout"), false, null)
                }
            }
            item("bar") {
                RowsCard {
                    Row(own("Harbour maps"), own("1.2 GB of 4 GB"), Start.ASign(Sign.Reset), End.Arrow, {}, meter = 0.3f, isCard = true, more = listOf(Marked(own("It goes on by itself."), Tone.Soft)))
                    Row(own("Tide tables"), own("Nothing yet"), more = listOf(Marked(own("It goes on by itself."), Tone.Soft)), meter = 0f)
                }
            }
        }
    }
}
