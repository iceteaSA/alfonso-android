package io.cortexkit.alfonso.flows

import android.view.accessibility.AccessibilityManager
import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.doubleClick
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pinch
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.features.OnRun
import io.cortexkit.alfonso.bridge.features.RunPage
import io.cortexkit.alfonso.bridge.run.Over
import io.cortexkit.alfonso.bridge.run.Shown
import io.cortexkit.alfonso.bridge.run.Stands
import io.cortexkit.alfonso.bridge.run.State
import io.cortexkit.alfonso.ui.Moments
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Line
import kotlin.coroutines.EmptyCoroutineContext
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

/** How a run went: a consult, a campaign, everything at once, and what is said when it can't be read. */
class RunTest : ScreenTest() {
    private val counts = Counts()

    /** TalkBack is on, because only then are the steps there for it. */
    @Before
    fun somebodyListens() = listens(true)

    @After
    fun countsNothing() {
        Counts.now = null
    }

    private fun listens(on: Boolean) = shadowOf(RuntimeEnvironment.getApplication().getSystemService(AccessibilityManager::class.java)).setEnabled(on)

    @Composable
    private fun Run(page: RunPage?, does: (OnRun) -> Unit = {}, goes: (ToRun) -> Unit = {}) =
        CompositionLocalProvider(LocalMeasuring provides EmptyCoroutineContext) { RunScreen(page, does, goes) }

    private fun AndroidComposeUiTest<ComponentActivity>.stands() {
        waitForIdle()
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
    }

    /** Twice on a place without a step. */
    private fun AndroidComposeUiTest<ComponentActivity>.seesAll() {
        stands()
        onRoot().performTouchInput { doubleClick(Offset(350.dp.toPx(), 400.dp.toPx())) }
        stands()
    }

    // How it looks

    @Test
    fun `a consult`() {
        looks("consult", listOf(Display.Light, Display.Dark, Display.Small)) { Run(runPage(Runs["consult"])) }
        // The core arranges it with larger cards when it hears that the text is large.
        looks("consult-large", listOf(Display.Large)) { Run(runPage(Runs["consult-large"])) }
    }

    @Test
    fun `a campaign`() = looks("campaign", listOf(Display.Light, Display.Dark, Display.Small)) { Run(runPage(Runs["campaign"])) }

    @Test
    fun `everything at once`() = looks("campaign-all", listOf(Display.Light, Display.Dark), { seesAll() }) { Run(runPage(Runs["campaign"])) }

    @Test
    fun `sixty steps at once, without a word on them`() = looks("sixty-all", before = { seesAll() }) { Run(runPage(Runs["sixty"])) }

    @Test
    fun `every state`() = looks("states", listOf(Display.Light, Display.Dark)) { Run(runPage(Runs["states"])) }

    @Test
    fun `its computer is away`() = looks("run-away") { Run(runPage(Runs["consult"], Stands.NotRefreshed)) }

    private fun Shown.like(change: io.cortexkit.alfonso.bridge.run.Whole.() -> io.cortexkit.alfonso.bridge.run.Whole) = copy(whole = whole.change())

    @Test
    fun `what else can be said about it`() {
        val run = Runs["consult"]
        looks("run-cut") { Run(runPage(run.like { copy(isCut = true, ofAll = 1_240) })) }
        // Nothing runs any more in a run that has failed: its last step has failed, too.
        val steps = run.picture.cards.map { if (it.state == State.Running) it.copy(state = State.Failed, time = WorkTime.Took(3 * MINUTE, began = 2 * MINUTE, ended = 5 * MINUTE)) else it }
        val failed = run.like { copy(state = State.Failed, time = WorkTime.Took(5 * MINUTE, began = 0, ended = 5 * MINUTE)) }
        looks("run-failed") { Run(runPage(failed.copy(picture = run.picture.copy(cards = steps, whatsRunning = emptyList())))) }
        looks("run-not-paired") { Run(runPage(run, isPaired = false)) }
        looks("run-no-title") { Run(runPage(run.copy(title = OwnWords("")))) }
    }

    @Test
    fun `nothing to see`() {
        looks("run-before-anything") { Run(null) }
        looks("run-reading") { Run(runPage(null)) }
        looks("run-not-read") { Run(runPage(null, Stands.NotRefreshed)) }
        looks("run-over") { Run(runPage(null, Stands.Over(Over.NotOffered))) }
        looks("run-over-kept") { Run(runPage(Runs["consult"], Stands.Over(Over.NoRecord))) }
    }

    // What a finger does

    private fun moves(name: String, does: suspend AndroidComposeUiTest<ComponentActivity>.(heard: MutableList<Any>) -> Unit) {
        val heard = ArrayList<Any>()
        screen({ Run(runPage(Runs[name]), { heard += it }, { heard += it }) }) {
            stands()
            heard.clear()
            does(heard)
        }
    }

    /** The first one that is called so. Others can name it as the step that they needed. */
    private fun isStep(name: String) = SemanticsMatcher("is the step $name") { node ->
        node.config.getOrNull(SemanticsProperties.ContentDescription)?.any { it == name || it.startsWith("$name, ") } == true
    }

    private fun AndroidComposeUiTest<ComponentActivity>.step(name: String) = onAllNodes(isStep(name)).onFirst()

    private fun AndroidComposeUiTest<ComponentActivity>.leftOf(step: String) = step(step).fetchSemanticsNode().positionInRoot

    @Test
    fun `a tap on a step opens its chat, and one without a chat isn't pressed`() = moves("consult") { heard ->
        step("Seat 1").performTouchInput { click() }
        stands()
        assertEquals(listOf(OnRun.Finger(true), OnRun.Finger(false)), heard.filterIsInstance<OnRun>())
        val chat = heard.filterIsInstance<ToRun.Chat>().single()
        assertEquals("session-seat1" to Line.Own("Seat 1"), chat.transcript.session to chat.title)
        heard.clear()
        step("Synthesis").performTouchInput { click() }
        stands()
        assertEquals(emptyList<Any>(), heard.filterIsInstance<ToRun>())
    }

    @Test
    fun `TalkBack opens it, too`() = moves("consult") { heard ->
        val step = step("Seat 1").fetchSemanticsNode()
        val opens = step.config[SemanticsActions.OnClick]
        assertEquals("Opens its chat", opens.label)
        runOnUiThread { opens.action!!() }
        assertEquals("session-seat1", (heard.single() as ToRun.Chat).transcript.session)
        assertEquals(null, step("Synthesis").fetchSemanticsNode().config.getOrNull(SemanticsActions.OnClick))
    }

    @Test
    fun `where the steps are only signs, what's running is offered, and leads to the topmost one`() = moves("campaign") {
        onNodeWithText("What’s running").assertDoesNotExist()
        seesAll()
        onNodeWithText("What’s running").performTouchInput { click() }
        stands()
        onNodeWithText("What’s running").assertDoesNotExist()
        assertEquals(84 * Display.PIXELS.toFloat(), step("Slice 2 · Walking times").fetchSemanticsNode().boundsInRoot.height, 1.5f)
    }

    @Test
    fun `where the steps are small, a tap leads to that step`() = moves("campaign") { heard ->
        seesAll()
        val small = step("Slice plan").fetchSemanticsNode().boundsInRoot.height
        step("Slice plan").performTouchInput { click() }
        stands()
        assertTrue(heard.none { it is ToRun })
        assertTrue(step("Slice plan").fetchSemanticsNode().boundsInRoot.height > 2 * small)
    }

    @Test
    fun `it follows the finger, and two fingers enlarge it`() = moves("sixty") {
        val before = leftOf("Summary")
        onRoot().performTouchInput {
            down(Offset(300f, 1_500f))
            repeat(10) { moveBy(Offset(-20f, -30f)) }
            // It rests before it's lifted, so nothing flies on.
            advanceEventTime(500)
            up()
        }
        waitForIdle()
        val after = leftOf("Summary")
        assertTrue("$before $after", after.y < before.y - 200)
        fun apart() = leftOf("Summary").y - leftOf("Slice plan").y
        val small = apart()
        onRoot().performTouchInput { pinch(Offset(500f, 1_200f), Offset(300f, 1_200f), Offset(600f, 1_200f), Offset(900f, 1_200f)) }
        waitForIdle()
        // The fingers go much further apart, but twice the size is the largest.
        assertEquals(2f, apart() / small, 0.01f)
    }

    @Test
    fun `it flies on when the finger lets go of it, and stops under the next one`() = moves("sixty") {
        val before = leftOf("Summary").y
        onRoot().performTouchInput {
            down(Offset(500f, 1_500f))
            repeat(6) { moveBy(Offset(0f, -60f), delayMillis = 16) }
            up()
        }
        mainClock.autoAdvance = false
        mainClock.advanceTimeBy(100)
        onRoot().performTouchInput { down(Offset(500f, 1_500f)) }
        mainClock.advanceTimeBy(50)
        val stopped = leftOf("Summary").y
        assertTrue("$before $stopped", before - stopped > 360 + 30)
        mainClock.advanceTimeBy(1_000)
        assertEquals(stopped, leftOf("Summary").y, 0.5f)
        onRoot().performTouchInput { up() }
        mainClock.autoAdvance = true
    }

    @Test
    fun `what's running is offered when it's out of sight, and leads there`() = moves("sixty") {
        onNodeWithText("What’s running").assertDoesNotExist()
        onRoot().performTouchInput {
            down(Offset(500f, 800f))
            repeat(20) { moveBy(Offset(0f, 75f)) }
            advanceEventTime(500)
            up()
        }
        waitForIdle()
        onNodeWithText("What’s running").performTouchInput { click() }
        stands()
        onNodeWithText("What’s running").assertDoesNotExist()
    }

    // Work is counted, never timed

    @Test
    fun `sixty steps under a finger cost no more than none`() {
        listens(false)
        val picture = Runs["sixty"]
        assertTrue(picture.picture.cards.size >= 60)
        screen({ Run(runPage(picture)) }) {
            stands()
            draw()
            Counts.now = counts
            onRoot().performTouchInput {
                down(Offset(500f, 1_300f))
                repeat(8) { moveBy(Offset(0f, -40f)) }
            }
            waitForIdle()
            assertEquals("measured, drawn, and cards", listOf(0, 0, 0), listOf(counts.texts.get(), counts.pictures, counts.cards))
            // Far away the next part is drawn, and only what is near it.
            onRoot().performTouchInput { repeat(20) { moveBy(Offset(0f, -60f)) } }
            draw()
            assertEquals(0, counts.texts.get())
            assertTrue("${counts.pictures} times ${counts.cards}", counts.pictures in 1..3 && counts.cards < 3 * 45)
            onRoot().performTouchInput { up() }
        }
    }

    @Test
    fun `without TalkBack nothing is there for each step`() {
        listens(false)
        screen({ Run(runPage(Runs["sixty"])) }) {
            stands()
            onAllNodes(isStep("Slice plan")).assertCountEquals(0)
        }
    }

    @Test
    fun `a minute later only the steps that run are measured`() {
        var clock by mutableLongStateOf(now)
        val moments = Moments({ clock }, { steady })
        screen({ Run(runPage(Runs["sixty"])) }, moments = moments) {
            stands()
            Counts.now = counts
            clock += MINUTE
            mainClock.advanceTimeBy(MINUTE)
            waitForIdle()
            assertEquals(1, counts.texts.get())
            onNodeWithContentDescription("Running · 25m", substring = true).assertExists()
        }
    }

    @Test
    fun `a new answer measures only what is new, and the step in the middle stays`() {
        val before = Runs["campaign"]
        // Another name for one step, and everything a little further down and to the side.
        val cards = before.picture.cards.map {
            it.copy(place = it.place.copy(left = it.place.left + 178, top = it.place.top + 124), name = if (it.id == "v2") OwnWords("Second verifier") else it.name)
        }
        val after = before.copy(picture = before.picture.copy(cards = cards, width = before.picture.width + 178, height = before.picture.height + 124))
        var page by mutableStateOf(runPage(before))
        screen({ Run(page) }) {
            stands()
            val was = leftOf("Mason · attempt 2")
            Counts.now = counts
            page = runPage(after)
            stands()
            assertEquals(1, counts.texts.get())
            val its = leftOf("Mason · attempt 2")
            assertEquals(was.x, its.x, 1.5f)
            assertEquals(was.y, its.y, 1.5f)
            // The same answer once more does nothing.
            counts.reset()
            page = runPage(after.copy())
            stands()
            assertEquals(0, counts.texts.get())
        }
    }
}
