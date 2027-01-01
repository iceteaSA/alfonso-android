@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.home

import android.animation.ValueAnimator
import android.graphics.Bitmap
import android.graphics.Canvas
import androidx.activity.ComponentActivity
import androidx.compose.runtime.BroadcastFrameClock
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasStateDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import androidx.core.graphics.createBitmap
import io.cortexkit.alfonso.bridge.DockFilter
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Quiet
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.ui.ListOfFonso
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import java.io.File
import java.text.Collator
import java.util.Locale
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

private typealias Phone = AndroidComposeUiTest<ComponentActivity>

/** The list of all Fonsos that the dock turns into when it's pulled up. */
class FonsoListTest : ScreenTest() {
    private val told = ArrayList<OnHome>()
    private val gone = ArrayList<ToHome>()
    private val tells: (OnHome) -> Unit = { if (it !is OnHome.NearsChat) told += it }
    private val many = List(24) { fonso("Fonso ${'A' + it}", 0x4f9c8a + it * 40, waiting = if (it % 5 == 0) it / 5 + 1L else 0, id = "many$it") }
    private val byCount = listOf("Harbour", "Tally", "Ember", "Juniper", "Moss", "Plum", "Wren")

    private fun Phone.dock() = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo))

    /** The finger goes so many dp up on the dock, and stays a moment before it leaves. */
    private fun Phone.pulls(up: Float = 130f, leaves: Boolean = true) {
        dock().performTouchInput {
            down(center)
            repeat(10) { moveBy(Offset(0f, -up.dp.toPx() / 10)) }
            if (leaves) {
                advanceEventTime(200)
                up()
            }
        }
        waitForIdle()
    }

    /** The finger goes so many dp down on the page. */
    private fun Phone.drags(down: Float, waits: Long = 200) {
        onRoot().performTouchInput {
            down(Offset(180.dp.toPx(), 250.dp.toPx()))
            repeat(10) { moveBy(Offset(0f, down.dp.toPx() / 10)) }
            if (waits > 0) advanceEventTime(waits)
            up()
        }
        waitForIdle()
    }

    private val Phone.isOpen get() = onAllNodesWithContentDescription("Close the list").fetchSemanticsNodes().isNotEmpty()

    /** The names of these rows from top to bottom, as they stand on the screen. */
    private fun Phone.names(rows: List<HomeRow> = all): List<String> = rows.mapNotNull { row ->
        onAllNodesWithText(row.name!!).fetchSemanticsNodes().firstOrNull { it.config.contains(SemanticsActions.OnClick) }?.let { row.name!! to it.positionInRoot.y }
    }.sortedBy { it.second }.map { it.first }

    private fun Phone.picture(): Bitmap = runOnUiThread {
        val view = activity!!.window.decorView
        createBitmap(view.width, view.height).also { view.draw(Canvas(it)) }
    }

    /** What "Remove animations" does. Android has no public way to it. */
    private fun animations(scale: Float) {
        ValueAnimator::class.java.getMethod("setDurationScale", Float::class.javaPrimitiveType).invoke(null, scale)
    }

    @After
    fun moves() = animations(1f)

    // ---- How it looks ----

    @Test
    fun `paused row wraps and says the reason`() = looks("paused-row", listOf(Display.Light, Display.Large, Display.Small), before = {
        pulls()
        onNodeWithContentDescription(pausedWords.sentence).assertExists()
    }) {
        HomeScreen(homeOf(all.map { if (it == juniper) pausedJuniper else it }, pausedJuniper), board(pausedJuniper), everything, {}, {})
    }

    @Test
    fun `pulled up`() {
        looks("fonso-list", Display.all, { pulls() }) { HomeScreen(homeOf(), board(juniper, handout, signs), everything, {}, {}) }
        val asleep = many.mapIndexed { at, row -> if (at == 5) row.copy(quiet = Quiet.Asleep, badge = row.badge.copy(waiting = 120, stopping = 1)) else row }
        looks("fonso-list-many", listOf(Display.Light, Display.Large), {
            pulls()
            drags(-150f)
        }) { HomeScreen(homeOf(asleep, asleep[12], filter = DockFilter.On), null, everything, {}, {}) }
        looks("dock-pulled", listOf(Display.Light, Display.Dark), { pulls(115f, leaves = false) }) { HomeScreen(homeOf(), board(juniper, handout, signs), everything, {}, {}) }
    }

    @Test
    fun `the filter leaves nobody while it's open`() {
        var home by mutableStateOf(homeOf())
        looks("fonso-list-nobody", before = {
            pulls()
            home = homeOf(emptyList(), null, filter = DockFilter.FitsNobody)
            waitForIdle()
        }) { HomeScreen(home, null, everything, {}, {}) }
    }

    /** Written beside the pictures of the run, for somebody who looks at them. What can be counted about the way is tested below. */
    @Test
    fun `on its way there and back`() = screen({ HomeScreen(homeOf(many, many[12]), null, everything, {}, {}) }) {
        val folder = File(System.getProperty("alfonso.written")!!, "looked-at").apply { mkdirs() }
        fun looks(name: String) = File(folder, "$name.png").outputStream().use { picture().compress(Bitmap.CompressFormat.PNG, 100, it) }
        mainClock.autoAdvance = false
        fun frames(name: String) = repeat(6) {
            mainClock.advanceTimeBy(64)
            looks("fonso-list-$name-$it")
        }
        dock().performTouchInput {
            down(center)
            repeat(13) { moveBy(Offset(0f, -10.dp.toPx())) }
        }
        frames("opens")
        mainClock.advanceTimeBy(1_000)
        assertTrue(isOpen)
        onRoot().performTouchInput { up() }
        onNodeWithContentDescription("Close the list").performTouchInput { click() }
        frames("closes")
    }

    // ---- The finger ----

    @Test
    fun `it opens under the finger, and the page, the dock and its hand are gone`() = screen({ HomeScreen(homeOf(), null, everything, tells, { gone += it }) }) {
        val straight = picture()
        pulls(100f)
        assertFalse("too early", isOpen)
        assertTrue("it's straight again", straight.sameAs(picture()))
        pulls(leaves = false)
        assertTrue(isOpen)
        assertEquals(byCount, names())
        assertEquals("nobody is chosen by that", emptyList<OnHome>(), told.filterIsInstance<OnHome.Chooses>())
        assertEquals(OnHome.Touches(false), told.last())
        onAllNodesWithText("Working").assertCountEquals(0)
        onAllNodesWithText("Fonsos").assertCountEquals(1)
        onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo)).assertCountEquals(0)
        onRoot().performTouchInput {
            moveBy(Offset(-90.dp.toPx(), -200.dp.toPx()))
            up()
        }
        waitForIdle()
        assertEquals("the finger that has opened it chooses nobody", OnHome.Touches(false), told.last())
        assertTrue(isOpen)
        onNodeWithContentDescription("Filter").performTouchInput { click() }
        assertEquals(listOf<ToHome>(ToHome.Filter), gone)
        onNodeWithContentDescription("Menu").assertExists()
        onNodeWithContentDescription("Close the list").performTouchInput { click() }
        waitForIdle()
        assertFalse(isOpen)
        assertTrue("everything is as it was", straight.sameAs(picture()))
    }

    @Test
    fun `after a throw it's straight again, too`() = screen({ HomeScreen(homeOf(), null, everything, tells, {}) }) {
        val straight = picture()
        dock().performTouchInput {
            down(center)
            repeat(4) { moveBy(Offset(0f, -15.dp.toPx())) }
            up()
        }
        waitForIdle()
        assertTrue(isOpen)
        runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
        waitForIdle()
        assertFalse("the phone's way back closes it", isOpen)
        assertTrue(straight.sameAs(picture()))
    }

    @Test
    fun `the dock still turns, and a tap still chooses`() = screen({ HomeScreen(homeOf(), null, everything, tells, {}) }) {
        dock().performTouchInput {
            down(center)
            repeat(6) { moveBy(Offset(-10.dp.toPx(), -4.dp.toPx())) }
            repeat(20) { moveBy(Offset(0f, -10.dp.toPx())) }
            advanceEventTime(200)
            up()
        }
        waitForIdle()
        assertFalse(isOpen)
        onNodeWithText("Moss").assertExists()
        dock().performTouchInput { click(center.copy(x = center.x + 58.dp.toPx())) }
        waitForIdle()
        assertEquals(OnHome.Chooses(FonsoId("Tally")), told.last())
        assertFalse(isOpen)
    }

    @Test
    fun `it's pulled down past its top to close it, and only from there`() = screen({ HomeScreen(homeOf(many, many[3]), null, everything, tells, {}) }) {
        pulls()
        val open = picture()
        drags(90f)
        assertTrue("too early", isOpen)
        assertTrue("it came back to its place", open.sameAs(picture()))
        drags(-100f)
        val scrolled = picture()
        assertFalse(open.sameAs(scrolled))
        drags(170f, waits = 0)
        assertTrue("the throw has begun further down, and only leads to the top", isOpen)
        drags(150f)
        assertFalse(isOpen)
        pulls()
        drags(70f, waits = 0)
        assertFalse("a throw at the top", isOpen)
        assertEquals("nobody was chosen", emptyList<OnHome>(), told.filterIsInstance<OnHome.Chooses>())
    }

    // ---- Who stands where ----

    @Test
    fun `most questions first, then by name, then by id`() {
        val letters = Collator.getInstance(Locale.GERMAN)
        fun List<HomeRow>.ids() = map { it.fonso.text }
        val rows = listOf(
            fonso("Zora", id = "1"), fonso("Öl", id = "2"), fonso("Otter", id = "3"), fonso("Panda", id = "4"), fonso("Panda", id = "0"),
            fonso(null, id = "5"), fonso("Yak", id = "6", waiting = 3), fonso("Xenia", id = "7", waiting = 12),
        )
        val order = ListOrder()
        assertEquals(listOf("7", "6", "5", "2", "3", "0", "4", "1"), order.of(rows, "Fonso", letters).ids())
        val counted = rows.map { if (it.fonso.text == "1") it.copy(badge = it.badge.copy(waiting = 40)) else it.copy(badge = it.badge.copy(waiting = 0)) }.reversed()
        val after = order.of(counted, "Fonso", letters)
        assertEquals("a number alone moves nobody", listOf("7", "6", "5", "2", "3", "0", "4", "1"), after.ids())
        assertEquals("but it's the new one", 40, after.last().badge.waiting)
        assertEquals("with one less it's sorted anew", listOf("1", "5", "2", "3", "0", "4", "6"), order.of(counted.filter { it.fonso.text != "7" }, "Fonso", letters).ids())
    }

    @Test
    fun `numbers change where they stand, the filter's Fonsos are those of the list, and without any it says so`() {
        var home by mutableStateOf(homeOf())
        screen({ HomeScreen(home, null, everything, tells, {}) }) {
            pulls()
            assertEquals(byCount, names())
            home = homeOf(all.map { if (it == moss) it.copy(badge = it.badge.copy(waiting = 9)) else it })
            waitForIdle()
            assertEquals(byCount, names())
            onNode(hasText("Moss") and hasStateDescription("9 waiting for you")).assertExists()
            home = homeOf(home.rows.filter { it.name != "Harbour" }, filter = DockFilter.On)
            waitForIdle()
            assertEquals(listOf("Moss", "Tally", "Ember", "Juniper", "Plum", "Wren"), names())
            home = homeOf(emptyList(), null, filter = DockFilter.FitsNobody)
            waitForIdle()
            assertTrue(isOpen)
            onNodeWithText("Clear all").performTouchInput { click() }
            assertEquals(OnHome.ClearsFilter, told.last())
            home = homeOf()
            waitForIdle()
            assertEquals("it's the same list again", byCount, names())
        }
    }

    // ---- Choosing ----

    @Test
    fun `a row leads to the board of its Fonso, by the id that it has now`() {
        var home by mutableStateOf(homeOf())
        screen({ HomeScreen(home, null, everything, tells, { gone += it }) }) {
            pulls()
            home = homeOf(all.map { if (it.name == "Plum") it.copy(fonso = FonsoId("new")) else it })
            waitForIdle()
            told.clear()
            onNodeWithText("Plum").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(OnHome.Passes(FonsoId("new")), OnHome.Chooses(FonsoId("new"))), told)
            assertFalse(isOpen)
            onNodeWithText("Plum").assertExists()
            assertEquals("the dock has it in its middle", 6f, dock().fetchSemanticsNode().config[SemanticsProperties.ProgressBarRangeInfo].current, 0f)
            pulls()
            told.clear()
            onNodeWithText("Plum").performTouchInput { click() }
            waitForIdle()
            assertEquals("also whoever is there already", listOf<OnHome>(OnHome.Chooses(FonsoId("new"))), told)
            assertEquals("the board was there", emptyList<ToHome>(), gone)
        }
    }

    @Test
    fun `from the details it leads to the board, too`() {
        var pane by mutableStateOf(Pane.Details)
        val beside = Beside(false, { frame -> ListOfFonso(frame.room) { note(own("Details of ${frame.fonso.text}")) } }, { _, _ -> })
        screen({ HomeScreen(homeOf(), null, everything, tells, { if (it is ToHome.Beside) pane = it.pane }, beside = beside, pane = pane) }) {
            onNodeWithText("Details of Juniper").assertExists()
            pulls()
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            waitForIdle()
            assertFalse(isOpen)
            assertEquals("the way back has closed only the list", Pane.Details, pane)
            pulls()
            onNodeWithText("Wren").performTouchInput { click() }
            waitForIdle()
            assertEquals(Pane.Board, pane)
            assertEquals(OnHome.Chooses(FonsoId("Wren")), told.last())
            onNodeWithText("Wren").assertExists()
        }
    }

    @Test
    fun `an alert that leads to somebody else closes it`() {
        var home by mutableStateOf(homeOf())
        screen({ HomeScreen(home, null, everything, tells, {}) }) {
            pulls()
            home = homeOf(chosen = moss)
            waitForIdle()
            assertFalse(isOpen)
            onNodeWithText("Moss").assertExists()
        }
    }

    @Test
    fun `it stays open when the page is made anew, and not over the page of somebody else`() {
        var home by mutableStateOf(homeOf())
        restoringScreen({ HomeScreen(home, null, everything, tells, {}) }, Display.Light) { restore ->
            pulls()
            restore()
            waitForIdle()
            assertTrue(isOpen)
            assertEquals(byCount, names())
            home = homeOf(chosen = moss)
            restore()
            waitForIdle()
            assertFalse(isOpen)
            onNodeWithText("Moss").assertExists()
        }
    }

    // ---- The way there ----

    /** Frames of 10 milliseconds until nobody asks for one more. */
    private fun FonsoList.goes(most: Int = 1_000, each: (Int) -> Unit = {}): Int = runBlocking {
        val clock = BroadcastFrameClock()
        val way = launch(clock, CoroutineStart.UNDISPATCHED) { moves() }
        var frames = 0
        while (clock.hasAwaiters && frames < most) {
            clock.sendFrame(frames++ * 10_000_000L)
            yield()
            each(frames)
        }
        way.cancel()
        frames
    }

    @Test
    fun `it turns round on its way, and asks for no frame once it's there`() {
        val list = FonsoList()
        assertEquals("nothing moves at rest", 0, list.goes())
        list.opens(null)
        list.goes(most = 10)
        val part = list.part
        assertTrue("$part", part > 0f && part < 1f && list.flies && !list.isWhole)
        list.closes()
        val parts = ArrayList<Float>()
        list.goes { parts += list.part }
        assertTrue("without a jump, and never up again: $parts", part - parts[1] < 0.15f && parts.zipWithNext().all { (one, next) -> next <= one })
        assertEquals(0f, list.part, 0f)
        assertFalse(list.isThere)
        list.opens(null)
        val frames = list.goes()
        assertTrue("$frames", list.isWhole && frames in 46..49)
        assertEquals(0, list.goes())
    }

    @Test
    fun `without animations nothing flies, and it only fades`() {
        animations(0f)
        val list = FonsoList()
        list.opens(null)
        list.goes(most = 10)
        assertFalse(list.flies)
        assertEquals("each is there as much as the other one isn't", 1f, list.pageStrength + list.rowStrength, 0.001f)
        assertTrue("${list.part}", list.part in 0.3f..0.7f)
        assertEquals(0f, list.pageRises, 0f)
        assertEquals("the dock fades as the page does", list.pageStrength, list.dockStrength, 0f)
        screen({ HomeScreen(homeOf(), null, everything, tells, {}) }) {
            val before = picture()
            pulls()
            assertTrue(isOpen)
            onNodeWithContentDescription("Close the list").performTouchInput { click() }
            waitForIdle()
            assertFalse(isOpen)
            assertTrue(before.sameAs(picture()))
        }
    }

    @Test
    fun `on the way back the dock can be pulled up again`() = screen({ HomeScreen(homeOf(), null, everything, tells, {}) }) {
        pulls()
        mainClock.autoAdvance = false
        onNodeWithContentDescription("Close the list").performTouchInput { click() }
        mainClock.advanceTimeBy(150)
        assertFalse(isOpen)
        dock().performTouchInput {
            down(center)
            repeat(13) { moveBy(Offset(0f, -10.dp.toPx())) }
        }
        mainClock.advanceTimeBy(64)
        assertTrue(isOpen)
        mainClock.autoAdvance = true
        waitForIdle()
        assertEquals(byCount, names())
    }

    // ---- TalkBack ----

    @Test
    fun `TalkBack opens it with an action, hears a name for each thing, and nothing of the page below`() = screen({ HomeScreen(homeOf(), null, everything, tells, {}) }) {
        val action = dock().fetchSemanticsNode().config[SemanticsActions.CustomActions].single()
        assertEquals("Show all Fonsos", action.label)
        runOnUiThread { action.action() }
        waitForIdle()
        assertTrue(isOpen)
        onNode(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, "Fonsos")).assertExists()
        fun waits(name: String) = onNodeWithText(name).fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription)
        assertEquals("2 waiting for you", waits("Harbour"))
        assertEquals(null, waits("Wren"))
        onNodeWithText("Tally").performSemanticsAction(SemanticsActions.OnClick)
        waitForIdle()
        assertEquals(OnHome.Chooses(FonsoId("Tally")), told.last())
        dock().assertExists()
    }
}
