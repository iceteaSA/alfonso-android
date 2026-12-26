@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.drawing

import android.content.Context
import android.content.ContextWrapper
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Insets
import android.graphics.Paint
import android.os.Parcel
import android.view.InputDevice
import android.view.MotionEvent
import android.view.ViewGroup
import android.view.WindowInsets
import androidx.activity.ComponentActivity
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.SaverScope
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.asAndroidPath
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import java.io.File
import java.util.Random
import kotlin.math.abs
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.robolectric.RuntimeEnvironment

/** The two pages: how they look, and what the fingers do on them. */
class DrawingTest : ScreenTest() {
    @get:Rule
    val folder = TemporaryFolder()
    private val context: Context get() = RuntimeEnvironment.getApplication()

    /** The pictures aren't on the heap, so a Java program doesn't notice by itself that it's time to free some. */
    @After
    fun frees() = System.gc()

    // ---- How they look ----

    @Test
    fun photo() {
        looks("258-photo", Display.all) { PhotoPage(remember { harbour() }, isBroken = false, canDraw = true, {}, {}, {}) }
        looks("258-photo-preparing") { PhotoPage(remember { harbour() }, isBroken = false, canDraw = false, {}, {}, {}) }
        looks("258-photo-broken") { PhotoPage(null, isBroken = true, canDraw = false, {}, {}, {}) }
    }

    @Test
    fun board() = looks("259-drawing", Display.all) { Board { drawn() } }

    @Test
    fun tools() {
        for (tool in Tool.entries) looks("259-tool-${tool.name.lowercase()}") { Board { drawn().apply { takes(chosen.copy(tool = tool)) } } }
        looks("259-tool-cover") { Board { drawn().apply { takes(chosen.copy(tool = Tool.Box, isCover = true)) } } }
    }

    @Test
    fun panels() {
        looks("259-widths", Display.all) { Board { drawn().apply { taps(Tool.Pen) } } }
        looks("259-widths-box", Display.all) { Board { drawn().apply { taps(Tool.Box) } } }
        looks("259-widths-cover") {
            Board {
                drawn().apply {
                    taps(Tool.Box)
                    covers(true)
                }
            }
        }
        looks("259-colors", Display.all) { Board { drawn().apply { tapsInk() } } }
    }

    @Test
    fun writing() = looks("259-writing", Display.all) { Board { desk(Saved(null, Drawing(), Unfinished(null, Spot(19_000, 38_000), 12_500, "this one?"))) } }

    @Test
    fun question() {
        for (display in Display.all) screen({ Board { drawn() } }, display) {
            onNodeWithContentDescription("Close").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Discard your drawing?").assertExists()
        }
        looks("259-question", Display.all) { BoardPage(remember { drawn() }, {}, {}, asksAtFirst = true) }
    }

    @Test
    fun troubles() {
        looks("259-not-saved") { Board { notSaved(drawn()) } }
        looks("260-sheet-not-saved") { Board { notSaved(sheet()) } }
        looks("259-broken") { Board { Desk(isSheet = false, Keeper(context), null).also { runBlocking { it.opens(File(folder.root, "none.jpg"), folder.root) } } } }
    }

    @Test
    fun sheets() = looks("260-sheet", Display.all) { Board { sheet() } }

    // ---- What a finger does ----

    @Test
    fun `each tool leaves its mark, and TalkBack hears of it`() {
        val desk = desk()
        screen({ Board(desk) }) {
            drags(Offset(300f, 900f), Offset(700f, 1_000f))
            says("Line added")
            tool("Marker")
            drags(Offset(300f, 1_100f), Offset(700f, 1_100f))
            says("Marker added")
            tool("Arrow")
            drags(Offset(300f, 1_300f), Offset(700f, 1_200f))
            says("Arrow added")
            tool("Box")
            drags(Offset(300f, 1_400f), Offset(700f, 1_500f))
            says("Box added")
            tool("Box")
            onNodeWithText("Cover").performTouchInput { click() }
            waitForIdle()
            drags(Offset(300f, 1_600f), Offset(700f, 1_700f))
            says("Cover added")
            tool("Text")
            taps(Offset(300f, 800f))
            onNode(hasSetTextAction()).performTextInput("here")
            taps(Offset(300f, 1_500f))
            says("Text added")
            assertNull("the tap beside it only ends the writing", desk.writes)
        }
        val marks = desk.drawing.marks
        assertEquals(listOf("Line", "Line", "Arrow", "Box", "Box", "Writing"), marks.map { it.javaClass.simpleName })
        assertEquals(listOf(false, true), marks.filterIsInstance<Mark.Line>().map { it.isMarker })
        assertEquals(listOf(false, true), marks.filterIsInstance<Mark.Box>().map { it.isCover })
        assertEquals("here", (marks.last() as Mark.Writing).text)
    }

    @Test
    fun `a pinch makes the photo larger and leaves no line`() {
        val desk = desk()
        screen({ Board(desk) }) {
            val before = desk.view!!
            onNodeWithContentDescription("Your photo").performTouchInput {
                down(0, Offset(500f, 1_000f))
                advanceEventTime(30)
                moveTo(0, Offset(480f, 1_000f))
                down(1, Offset(600f, 1_000f))
                for (step in 1..10) {
                    updatePointerTo(0, Offset(480f - 20 * step, 1_000f))
                    updatePointerTo(1, Offset(600f + 20 * step, 1_000f))
                    move()
                }
                up(1)
                up(0)
            }
            waitForIdle()
            assertTrue(desk.drawing.marks.isEmpty())
            assertNull(desk.liveRoom)
            assertTrue("${desk.view!!.scale / before.scale}", desk.view!!.scale > 3 * before.scale)
            assertEquals("the finished marks are there in the size in which they are seen", desk.view, desk.finished(desk.view!!)!!.view)
        }
    }

    @Test
    fun `a new point draws nothing but its own line, and no point is left out`() {
        val desk = drawn()
        screen({ Board(desk) }) {
            val finished = desk.finished(desk.view!!)!!
            val before = finished.drawn
            val painted = desk.painted
            onNodeWithContentDescription("Your photo").performTouchInput {
                down(Offset(400f, 1_000f))
                for (step in 0 until 10) moveWithHistory(
                    listOf(-12L, -8L, -4L), (1..3).map { Offset(400f + 16 * step + 4 * it, 1_000f + it) }, 16,
                )
            }
            waitForIdle()
            assertEquals("no finished mark was drawn again", before, finished.drawn)
            assertEquals(painted, desk.painted)
            val room = desk.liveRoom!!
            assertTrue("$room", room.width <= 160 + 4 * 64 && room.height <= 3 * 64)
            onNodeWithContentDescription("Your photo").performTouchInput { up() }
            waitForIdle()
            assertEquals("the finished line was drawn once", before + 1, finished.drawn)
        }
        val line = desk.drawing.marks.last() as Mark.Line
        assertTrue("${line.points.size} points", line.points.size >= 31)
    }

    @Test
    fun `once a pen was there a finger moves the photo and draws nothing`() {
        val desk = desk()
        screen({ Board(desk) }) {
            fun sends(tool: Int, places: List<Offset>) = runOnUiThread {
                val view = activity!!.window.decorView
                for ((at, place) in places.withIndex()) {
                    val action = if (at == 0) MotionEvent.ACTION_DOWN else if (at == places.lastIndex) MotionEvent.ACTION_UP else MotionEvent.ACTION_MOVE
                    val who = arrayOf(MotionEvent.PointerProperties().apply { id = 0; toolType = tool })
                    val where = arrayOf(MotionEvent.PointerCoords().apply { x = place.x; y = place.y; pressure = 1f; size = 1f })
                    val source = if (tool == MotionEvent.TOOL_TYPE_STYLUS) InputDevice.SOURCE_STYLUS else InputDevice.SOURCE_TOUCHSCREEN
                    view.dispatchTouchEvent(MotionEvent.obtain(1_000, 1_000L + 20 * at, action, 1, who, where, 0, 0, 1f, 1f, 0, 0, source, 0))
                }
            }
            sends(MotionEvent.TOOL_TYPE_STYLUS, listOf(Offset(300f, 900f), Offset(500f, 900f), Offset(700f, 1_000f), Offset(700f, 1_000f)))
            waitForIdle()
            assertEquals(1, desk.drawing.marks.size)
            sends(MotionEvent.TOOL_TYPE_FINGER, listOf(Offset(300f, 1_100f), Offset(500f, 1_100f), Offset(700f, 1_100f), Offset(700f, 1_100f)))
            waitForIdle()
            assertEquals(1, desk.drawing.marks.size)
        }
    }

    @Test
    fun `undo and redo over every tool give the same picture as drawing it anew`() {
        val random = Random(33)
        val desk = desk()
        screen({ Board(desk) }) {
            runOnUiThread {
                desk.moves(0f, 0f, 2f, 500f, 1_000f)
                desk.rests()
                repeat(120) {
                    when (random.nextInt(4)) {
                        0 -> desk.undo()
                        1 -> desk.redo()
                        else -> {
                            desk.takes(Chosen(Tool.entries[random.nextInt(4)], Ink.entries[random.nextInt(6)], Width.entries[random.nextInt(3)], random.nextBoolean()))
                            fun x() = 100f + random.nextInt(880)
                            fun y() = 600f + random.nextInt(1_200)
                            desk.begins(x(), y())
                            repeat(1 + random.nextInt(8)) { desk.goesOn(x(), y()) }
                            desk.ends()
                        }
                    }
                }
                assertTrue(desk.drawing.marks.size > 10)
                for (view in listOf(desk.view!!, desk.frame!!.fit)) {
                    val now = desk.finished(view)!!
                    val anew = Finished(now.view, now.room, Painter()).also { for (mark in desk.drawing.marks) it.add(mark) }
                    assertNear(anew.bitmap, now.bitmap)
                }
            }
        }
    }

    @Test
    fun `a text is moved, opened again and emptied, and each is a step`() {
        val desk = desk(Saved(null, Drawing().add(Mark.Writing(Ink.Blue, Width.Medium, Spot(8_000, 10_000), ONE / 2, "over here")), null))
        screen({ Board(desk) }) {
            fun text() = desk.drawing.marks.single() as Mark.Writing
            fun place() = desk.view!!.let { Offset(it.x(text().at.x + 2_000f), it.y(text().at.y + 1_000f)) }
            drags(place(), place() + Offset(0f, 200f))
            assertEquals("the pen draws across it", 2, desk.drawing.marks.size)
            runOnUiThread { desk.undo() }
            tool("Text")
            val before = text().at
            drags(place(), place() + Offset(200f, 300f))
            assertEquals(200f, (text().at.x - before.x) * desk.view!!.scale, 3f)
            assertEquals(300f, (text().at.y - before.y) * desk.view!!.scale, 3f)
            taps(place())
            assertEquals("over here", desk.writes!!.field.text.toString())
            assertEquals("the color of the text is the chosen one now", Ink.Blue, desk.chosen.ink)
            runOnUiThread { desk.writes!!.field.setTextAndPlaceCursorAtEnd("  ") }
            onNodeWithText("Done").performTouchInput { click() }
            waitForIdle()
            assertTrue(desk.drawing.marks.isEmpty())
            repeat(2) { onNodeWithContentDescription("Undo").performTouchInput { click() } }
            waitForIdle()
            assertEquals(before, text().at)
        }
    }

    @Test
    fun `the text that is being written stays above the keyboard`() {
        val desk = desk(Saved(null, Drawing(), Unfinished(null, Spot(8_000, 40_000), ONE / 2, "low")))
        screen({ Board(desk) }) {
            runOnUiThread {
                val content = activity!!.findViewById<ViewGroup>(android.R.id.content)
                val insets = WindowInsets.Builder().setInsets(WindowInsets.Type.statusBars(), Insets.of(0, 96, 0, 0)).setInsets(WindowInsets.Type.ime(), Insets.of(0, 0, 0, 900))
                    .setVisible(WindowInsets.Type.ime(), true).build()
                content.setOnApplyWindowInsetsListener { _, _ -> insets }
                content.requestApplyInsets()
            }
            waitForIdle()
            val field = onNode(hasSetTextAction()).fetchSemanticsNode().boundsInRoot
            val bar = onNodeWithContentDescription("Pen").fetchSemanticsNode().boundsInRoot
            assertTrue("$field and $bar", field.bottom < bar.top && bar.bottom < 820 * Display.PIXELS - 900)
        }
    }

    // ---- The way out, and back ----

    @Test
    fun `close asks only when something was drawn, and done gives a new file`() {
        val old = file()
        val before = old.readBytes()
        val into = File(folder.root, "new")
        val heard = ArrayList<Any>()
        screen({ DrawingScreen(old, into, { heard += "closed" }, { heard += it }) }) {
            waitUntil(timeoutMillis = 20_000) { runCatching { onNodeWithContentDescription("Your photo").fetchSemanticsNode() }.isSuccess && isThere() }
            onNodeWithContentDescription("Undo").assertIsNotEnabled()
            onNodeWithText("Done").performTouchInput { click() }
            waitForIdle()
            assertEquals("nothing was drawn", listOf<Any>("closed"), heard)
            heard.clear()
            drags(Offset(300f, 900f), Offset(700f, 1_000f))
            onNodeWithContentDescription("Close").performTouchInput { click() }
            waitForIdle()
            mainClock.advanceTimeBy(500)
            assertEquals(emptyList<Any>(), heard)
            onNodeWithText("Keep drawing").performTouchInput { click() }
            waitForIdle()
            mainClock.advanceTimeBy(500)
            onNodeWithText("Done").performTouchInput { click() }
            waitUntil(timeoutMillis = 20_000) { heard.isNotEmpty() }
        }
        val made = heard.single() as DrawnPicture
        assertEquals("image/jpeg", made.type)
        assertEquals(listOf(made.file.name), into.list()!!.toList())
        assertArrayEquals(before, old.readBytes())
        val bitmap = photoOf(made.file, Int.MAX_VALUE, isChanged = false)
        assertEquals(780 to 1_040, bitmap.width to bitmap.height)
        var red = 0
        for (y in 0 until 1_040 step 2) for (x in 0 until 780 step 2) if (bitmap.getPixel(x, y).let { abs((it shr 16 and 255) - 0xb3) < 12 && (it shr 8 and 255) < 0x50 }) red++
        assertTrue("$red red pixels", red > 300)
    }

    @Test
    fun `when it can't be saved the drawing stays and the page says so`() {
        val blocked = File(folder.root, "no-folder").apply { writeText("") }
        val heard = ArrayList<Any>()
        screen({ DrawingScreen(file(), blocked, { heard += "closed" }, { heard += it }) }) {
            waitUntil(timeoutMillis = 20_000) { isThere() }
            drags(Offset(300f, 900f), Offset(700f, 1_000f))
            onNodeWithText("Done").performTouchInput { click() }
            waitUntil(timeoutMillis = 20_000) { onAllNodesWithText("Couldn’t save the drawing. Your photo hasn’t changed. Try again.").fetchSemanticsNodes().isNotEmpty() }
            onNodeWithContentDescription("Close").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Discard").performTouchInput { click() }
            waitForIdle()
        }
        assertEquals("it was still there, so it was asked", listOf<Any>("closed"), heard)
    }

    @Test
    fun `an empty sheet closes with done, and one with a line gives a white picture`() {
        val heard = ArrayList<Any>()
        val into = File(folder.root, "new")
        screen({ DrawingScreen(null, into, { heard += "closed" }, { heard += it }) }) {
            waitUntil(timeoutMillis = 20_000) {
                onNodeWithText("Done").performTouchInput { click() }
                waitForIdle()
                heard.isNotEmpty()
            }
            assertEquals("closed", heard.first())
            heard.clear()
            mainClock.advanceTimeBy(500)
            onNodeWithContentDescription("Empty sheet").performTouchInput {
                down(Offset(300f, 900f))
                moveTo(Offset(700f, 1_000f))
                up()
            }
            waitForIdle()
            onNodeWithText("Done").performTouchInput { click() }
            waitUntil(timeoutMillis = 20_000) { heard.isNotEmpty() }
        }
        val made = heard.single() as DrawnPicture
        assertEquals("image/png", made.type)
        val bitmap = photoOf(made.file, Int.MAX_VALUE, isChanged = false)
        assertEquals("as wide as the room", 1_080, bitmap.width)
        assertEquals(-1, bitmap.getPixel(5, 5))
    }

    @Test
    fun `a board comes back as it was, a small one from the state and a large one from its file`() {
        val small = Drawing().add(Random(1).mark()).add(Random(2).mark())
        var large = Drawing()
        val random = Random(5)
        while (Saved.size(large) <= 64 * 1024) large = large.add(random.mark())
        for (drawing in listOf(small, large)) {
            val desk = desk(Saved(null, drawing, Unfinished(null, Spot(1_000, 2_000), ONE / 2, "half a wo")))
            // So that a large one is written down.
            desk.undo()
            desk.redo()
            val saver = saverOf(isSheet = false, context)
            val state = with(saver) { SaverScope { true }.save(desk) }
            val bytes = Parcel.obtain().run {
                writeValue(state)
                marshall().also { recycle() }
            }
            assertTrue("${bytes.size} bytes for Android", bytes.size < 70 * 1024)
            val again = Parcel.obtain().run {
                unmarshall(bytes, 0, bytes.size)
                setDataPosition(0)
                @Suppress("UNCHECKED_CAST")
                (readValue(javaClass.classLoader) as List<Any>).also { recycle() }
            }
            val back = saver.restore(again)!!
            assertNotNull("asked again before it was read", back.keeps())
            runBlocking { back.opens(file(), File(folder.root, "new")) }
            assertEquals(desk.drawing.marks, back.drawing.marks)
            assertEquals(desk.drawing.done, back.drawing.done)
        }
    }

    @Test
    fun `a failed first checkpoint does not bring back a blank board without a warning`() {
        val isolated = object : ContextWrapper(context) {
            override fun getCacheDir() = folder.root
        }
        val drawings = File(isolated.cacheDir, "drawings")
        assertTrue("the checkpoint path must be unused", drawings.createNewFile())
        try {
            var large = Drawing()
            val random = Random(5)
            while (Saved.size(large) <= 64 * 1024) large = large.add(random.mark())
            val desk = Desk(isSheet = false, Keeper(isolated), null).apply {
                begins(harbour(), Saved(null, large, null), null)
            }
            desk.undo()
            desk.redo()

            val saver = saverOf(isSheet = false, isolated)
            val state = with(saver) { SaverScope { true }.save(desk) }!!
            val back = saver.restore(state)!!
            runBlocking { back.opens(file(), File(folder.root, "new")) }

            assertTrue("restoring a drawing must not silently lose its marks", back.trouble != null || back.drawing.marks == desk.drawing.marks)
        } finally {
            drawings.delete()
        }
    }

    // ---- Help ----

    @Composable
    private fun Board(desk: Desk) = BoardPage(desk, {}, {})

    /** Made once. To make one changes it, and a page that changes what it reads would be composed again and again. */
    @Composable
    private fun Board(desk: () -> Desk) = Board(remember { desk() })

    /** An empty board with the harbour on it. */
    private fun desk(saved: Saved? = null) = Desk(isSheet = false, Keeper(context), null).apply { begins(harbour(), saved, null) }

    /** The drawing of the approved picture. */
    private fun drawn(): Desk {
        fun at(x: Int, y: Int) = Spot(x * ONE / 390, y * ONE / 390)
        val circle = GrowingPoints().apply {
            for ((x, y) in listOf(184 to 352, 190 to 341, 208 to 334, 236 to 331, 264 to 335, 283 to 344, 288 to 356, 284 to 369, 266 to 379, 238 to 383, 208 to 380, 189 to 371, 184 to 362, 183 to 350, 188 to 342)) add(at(x, y))
        }.finished()
        return desk(
            Saved(
                null,
                Drawing().add(Mark.Line(Ink.Red, Width.Medium, isMarker = false, circle)).add(Mark.Arrow(Ink.Red, Width.Medium, at(330, 452), at(287, 398)))
                    .add(Mark.Writing(Ink.Red, Width.Medium, at(268, 459), ONE / 3, "this one?")),
                null,
            ),
        )
    }

    private fun sheet() = Desk(isSheet = true, Keeper(context), null).apply {
        val line = GrowingPoints().apply { for (step in 0..40) add(Spot(6_000 + step * 500, 16_000 + (step % 10) * 700)) }.finished()
        begins(null, Saved(Paper(1_080, 1_815), Drawing().add(Mark.Line(Ink.Black, Width.Medium, isMarker = false, line)), null), null)
    }

    private fun notSaved(desk: Desk) = desk.also { runBlocking { it.makes(null, File(folder.root, "a-file").apply { writeText("") }, 1L shl 30) } }

    private fun file() = File(folder.root, "harbour.jpg").also { file -> file.outputStream().use { harbour().bitmap.compress(Bitmap.CompressFormat.JPEG, 95, it) } }

    private fun AndroidComposeUiTest<ComponentActivity>.isThere(): Boolean {
        waitForIdle()
        // Before the photo is read nothing can be drawn, so a line that goes away again shows that it's there.
        drags(Offset(300f, 900f), Offset(400f, 900f))
        val undo = onNodeWithContentDescription("Undo")
        if (runCatching { undo.assertIsNotEnabled() }.isSuccess) return false
        undo.performTouchInput { click() }
        waitForIdle()
        return true
    }

    private fun AndroidComposeUiTest<ComponentActivity>.drags(from: Offset, to: Offset) {
        onNodeWithContentDescription("Your photo").performTouchInput {
            down(from)
            for (step in 1..5) moveTo(from + (to - from) * (step / 5f))
            up()
        }
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.taps(at: Offset) {
        onNodeWithContentDescription("Your photo").performTouchInput { click(at) }
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.tool(name: String) {
        onNodeWithContentDescription(name).performTouchInput { click() }
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.says(words: String) {
        val said = onNodeWithContentDescription("Your photo").fetchSemanticsNode().config[androidx.compose.ui.semantics.SemanticsProperties.StateDescription]
        assertEquals(words, said.trim('\u00A0'))
    }

    private fun assertNear(one: Bitmap, other: Bitmap) {
        assertEquals(one.width to one.height, other.width to other.height)
        // On white: where a soft edge has nearly no color left, the numbers of that color say nothing.
        val (a, b) = listOf(one, other).map { bitmap ->
            val white = Bitmap.createBitmap(bitmap.width, bitmap.height, Bitmap.Config.ARGB_8888).apply { eraseColor(-1) }
            Canvas(white).drawBitmap(bitmap, 0f, 0f, null)
            IntArray(bitmap.width * bitmap.height).also { white.getPixels(it, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height) }
        }
        fun off(at: Int) = (0..16 step 8).maxOf { abs((a[at] ushr it and 255) - (b[at] ushr it and 255)) }
        // Android computes a soft edge a little differently when only a part of the line is drawn. A mark that is missing or too much, or one of its
        // edges at another place, is far more than that.
        val most = a.indices.maxOf(::off)
        val soft = a.indices.count { off(it) > 8 }
        assertTrue("$soft pixels differ, by at most $most", most <= 64 && soft <= a.size / 1_000)
    }

    /** The photo of the approved picture, made of its own lines. */
    private fun harbour(): Shown {
        val bitmap = Bitmap.createBitmap(780, 1_040, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap).apply { scale(2f, 2f) }
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        fun fill(color: Long, lines: String) = canvas.drawPath(PathParser().parsePathString(lines).toPath().asAndroidPath(), paint.apply { this.color = color.toInt(); style = Paint.Style.FILL })
        fun line(color: Long, width: Float, lines: String) =
            canvas.drawPath(PathParser().parsePathString(lines).toPath().asAndroidPath(), paint.apply { this.color = color.toInt(); style = Paint.Style.STROKE; strokeWidth = width })
        fill(0xffc9d8dc, "M0 0h390v520H0z")
        fill(0xff7f9fa8, "M0 210h390v310H0z")
        fill(0xffa9a48f, "M0 330q90-60 190-40t200-30v260H0z")
        line(0xffe6dfcb, 26f, "M0 420q120-40 210-90t180-60")
        fill(0xffb8614a, "M260 210v-90l22-18 22 18v90z")
        fill(0xfff3e9d2, "M274 140h16v20h-16z")
        fill(0xfff4f1e8, "M60 215l50-6 44 6-14 16H72z")
        fill(0xffffffff, "M108 209v-66l34 60z")
        fill(0xfff1ead6, "M196 345h78v30h-78z")
        line(0xff6b6250, 6f, "M234 375v34")
        line(0xff6b6250, 3f, "M206 356h56M206 365h38")
        return Shown(bitmap, Paper(780, 1_040))
    }
}
