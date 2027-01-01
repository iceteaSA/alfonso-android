@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.chat

import android.view.ActionMode
import android.view.Menu
import android.view.Window
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Whose
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.ui.checks.ScreenTest
import kotlin.coroutines.EmptyCoroutineContext
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Test

/** Which marked words can be reported, and what is taken of them. */
class ReportTest : ScreenTest() {
    @Before
    fun beginsAnew() = LastChat.forget()

    private val mayReport = offered.copy(reports = true)
    private val usual = listOf("Copy", "Quote", "Share", "Select all")

    /** Marks the first word of this text as TalkBack does, and gives the bar that Android shows over it. */
    private fun AndroidComposeUiTest<ComponentActivity>.barOver(text: String): ActionMode {
        var bar: ActionMode? = null
        runOnUiThread {
            val window = checkNotNull(activity).window
            val before = checkNotNull(window.callback)
            window.callback = object : Window.Callback by before {
                override fun onActionModeStarted(mode: ActionMode?) {
                    bar = mode
                }
            }
        }
        val marks = onNodeWithText(text, substring = true).fetchSemanticsNode().config[SemanticsActions.CustomActions].single { it.label == "Mark words" }
        runOnUiThread { marks.action() }
        waitForIdle()
        return checkNotNull(bar)
    }

    private fun Menu.titles() = List(size()) { getItem(it).title.toString() }
    private fun Menu.press(title: String) = performIdentifierAction(List(size(), ::getItem).single { it.title.toString() == title }.itemId, 0)

    private val stopped = said("s1", written("The gate opens at noon"), isStopped = true)
    private val quoting = said("q1", written(Block.Quote(listOf(paragraph("Nobody needs a rail"))), paragraph("So says the sign.")), quote = "What does the sign say?")
    private val aside = row("a1", Says.Aside(written("Now both times go below the map"), still))
    private val thinking = row("t1", Says.Thinking(written("One map has room there"), dropped = false, still))

    @Test
    fun `a reply can be reported, last on the bar and with exactly the marked words`() {
        for ((row, text, word) in listOf(
            Triple(said("r1", "Dry until five"), "Dry until five", "Dry"), Triple(said("r2", "Closed all winter", bubble = false), "Closed all winter", "Closed"),
            Triple(stopped, "The gate opens", "The"), Triple(quoting, "Nobody needs", "Nobody"),
        )) {
            val heard = ArrayList<ToChat>()
            screen({ Chat(Shown(listOf(which, row)), offered = mayReport, goes = { heard += it }) }) {
                val bar = barOver(text)
                // Words that the person has stopped have no "Share", whatever else can be done with them.
                assertEquals((if (row.isStopped) usual - "Share" else usual) + "Report…", bar.menu.titles())
                runOnUiThread { bar.menu.press("Report…") }
                assertEquals(listOf<ToChat>(ToChat.Report(word)), heard)
            }
        }
    }

    /** The person's words above the reply are no part of what is marked in it. */
    @Test
    fun `all of a reply is only the reply`() {
        val heard = ArrayList<ToChat>()
        screen({ Chat(Shown(listOf(quoting)), offered = mayReport, goes = { heard += it }) }) {
            val bar = barOver("Nobody needs")
            runOnUiThread { bar.menu.press("Select all") }
            waitForIdle()
            runOnUiThread { bar.menu.press("Report…") }
            assertEquals(listOf<ToChat>(ToChat.Report("Nobody needs a rail\n\nSo says the sign.")), heard)
        }
        assertFalse(ToChat.Report("secret").toString(), "secret" in ToChat.Report("secret").toString())
    }

    private fun isNowhere(rows: List<Row>, text: String, content: OfferedInChat = mayReport, whose: Whose = Whose.Fonso) =
        screen({ Chat(Shown(rows, facts.copy(whose = whose)), offered = content) }) { assertEquals(usual, barOver(text).menu.titles()) }

    @Test
    fun `what isn't a reply can't be reported`() {
        isNowhere(listOf(said("m1", "Dry until five"), aside), "Now both times")
        isNowhere(listOf(said("m1", "Dry until five"), thinking), "One map")
        // A chat that isn't with a Fonso, and an app without the way to report.
        isNowhere(listOf(said("m1", "Dry until five")), "Dry until five", whose = Whose.Work("Check the harbour trail"))
        isNowhere(listOf(said("m1", "Dry until five")), "Dry until five", offered)
        // A message of the person has a menu of its own instead of the bar.
        screen({ Chat(Shown(listOf(which)), offered = mayReport) }) {
            val offers = onNodeWithText("Which path", substring = true).fetchSemanticsNode().config.getOrNull(SemanticsActions.CustomActions).orEmpty().map { it.label }
            assertEquals(listOf("Copy", "Quote"), offers)
        }
    }

    @Test
    fun `a transcript offers no report`() = screen({
        CompositionLocalProvider(LocalMeasuring provides EmptyCoroutineContext) {
            TranscriptScreen(Shown(listOf(done), facts.copy(whose = Whose.Work("Check the harbour trail"))), "Check the harbour trail", around, SamplePictures, {}, {}, {})
        }
    }) { assertEquals(usual - "Quote", barOver("Done.").menu.titles()) }
}
