@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.home

import android.annotation.SuppressLint
import android.graphics.Bitmap
import android.graphics.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Mood
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.Speech
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.ui.Bar
import io.cortexkit.alfonso.ui.BarBox
import io.cortexkit.alfonso.ui.BarGroup
import io.cortexkit.alfonso.ui.DeskChatBar
import io.cortexkit.alfonso.ui.FaceButton
import io.cortexkit.alfonso.ui.GroupButton
import io.cortexkit.alfonso.ui.ListOfFonso
import io.cortexkit.alfonso.ui.LocalWindowLayout
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.StopButton
import io.cortexkit.alfonso.ui.TalkGround
import io.cortexkit.alfonso.ui.TalkPage
import io.cortexkit.alfonso.ui.TalkPiece
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.WithBar
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberTalk
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.windowLayout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.shadows.ShadowInstrumentation

// A test has no window around its screen, so the size is the one that the display was given.
@SuppressLint("ConfigurationScreenWidthHeight")
class DeskTest : ScreenTest() {
    private val harbour = all.first { it.name == "Harbour" }.copy(
        standing = Standing.Idle(AT - 10 * MINUTE), speech = Speech.Words(plain("Both drafts of the walk are ready. You choose which one goes to print.")),
    )
    private val tally = all.first { it.name == "Tally" }.copy(mood = Mood.Working, speech = Speech.Words(plain("Comparing the printer’s two prices with last year’s bill.")))
    private val ember = all.first { it.name == "Ember" }.copy(mood = Mood.Working, speech = Speech.Words(plain("Reading the tide tables of the last three summers.")))
    private val fern = fonso("Fern", standing = Standing.Idle(AT), says = Speech.Words(plain("Nothing to do at the moment.")))
    private val wren = all.first().copy(standing = Standing.Idle(AT), speech = Speech.Words(plain("The photos of the lighthouse are sorted. Fourteen are sharp enough for a poster.")))
    private val plum = all.last().copy(standing = Standing.Idle(AT), speech = Speech.Words(plain("The letter to the school is written.")))
    private val rows = listOf(harbour, tally, juniper.copy(mood = Mood.Working), ember, moss, wren, plum, fern)
    private val waiting = listOf(
        needs(NeedsKey.Approval(approval), Words.Text("Allow using the key for the printer’s website?")).copy(fonso = Asker(tally.fonso, tally.name, tally.face)),
        question("first-draft", "Which of the two drafts should be printed?").copy(fonso = Asker(harbour.fonso, harbour.name, harbour.face), stops = true),
        question("ramp", "May the ramp get its own picture?").copy(fonso = Asker(harbour.fonso, harbour.name, harbour.face)),
    )

    @Test fun `a Fonso that works or is idle can also need you and search preserves order`() {
        assertEquals(listOf(harbour, tally), rows.shownInGrid(GridFilter.NeedsYou, ""))
        assertEquals(listOf(tally.fonso, juniper.fonso, ember.fonso), rows.shownInGrid(GridFilter.Working, "").map { it.fonso })
        assertEquals(listOf(harbour, moss, wren, plum, fern), rows.shownInGrid(GridFilter.Idle, ""))
        assertEquals(listOf(harbour), rows.shownInGrid(GridFilter.NeedsYou, "  HARb "))
        assertEquals(waiting.drop(1), waiting.forGrid(setOf(harbour.fonso)))
    }

    @Test fun `each filter has the number of the cards that it leaves, also while somebody searches`() {
        for (query in listOf("", "  HARb ", "r")) assertEquals(query, GridFilter.entries.associateWith { rows.shownInGrid(it, query).size }, rows.countsInGrid(query))
        assertEquals(mapOf(GridFilter.All to 8, GridFilter.NeedsYou to 2, GridFilter.Working to 3, GridFilter.Idle to 5), rows.countsInGrid(""))
        assertEquals("the cards that say so", rows.count { it.standing is Standing.Idle }, rows.countsInGrid("")[GridFilter.Idle])
        assertEquals(mapOf(GridFilter.All to 1, GridFilter.NeedsYou to 1, GridFilter.Working to 0, GridFilter.Idle to 1), rows.countsInGrid("  HARb "))
        screen({ Overview() }, Display.Desk840) {
            onNodeWithContentDescription("Search Fonsos").performClick()
            onNode(hasSetTextAction()).performTextInput("harb")
            for (says in listOf("All 1", "Needs you 1", "Working 0", "Idle 1")) onNode(hasContentDescription(says, substring = true)).assertExists(says)
        }
    }

    @Test fun `paused turns do not count as working even in search results`() {
        val work = listOf(pausedJuniper, tally, ember)
        assertEquals(listOf(tally, ember), work.shownInGrid(GridFilter.Working, ""))
        assertEquals(2, work.countsInGrid("")[GridFilter.Working])
        assertEquals(0, work.countsInGrid("juniper")[GridFilter.Working])
        assertEquals(listOf(pausedJuniper), work.shownInGrid(GridFilter.All, "juniper"))
    }

    /** Whoever sees the number of a Fonso sees the Fonso, too. */
    @Test fun `the number leaves the rail with its face`() = looks("desk-rail-scrolled", listOf(Display.Desk840)) {
        val many = (0..3).flatMap { round -> rows.map { it.copy(fonso = FonsoId("${it.fonso.text} $round"), badge = harbour.badge) } }
        val desk = LocalConfiguration.current.let { windowLayout(it.screenWidthDp.dp, it.screenHeightDp.dp) } as WindowLayout.Desk
        CompositionLocalProvider(LocalWindowLayout provides desk) {
            // The rail stands so that only the upper edge of the last Fonso is in sight, where its number is.
            Box(Modifier.width(desk.railWidth).height(422.dp)) { DeskRail(homeOf(many, null), everything, true, 3L, {}, {}, {}, {}) }
        }
    }

    @Test fun `only the first question of a Fonso names its group`() {
        val cards = waiting.withQuestionHeadings()
        assertEquals(waiting, cards.map { it.row })
        assertEquals(listOf(0, 2, 0), cards.map { it.groupSize })
    }

    @Test fun `the rail and cards choose the same Fonso`() {
        val picks = mutableListOf<FonsoId>()
        var chosen by mutableStateOf<FonsoId?>(null)
        val choose: (FonsoId) -> Unit = { picks += it; chosen = it }
        screen({ Overview(chosen, choose) }, Display.Desk720) {
            onNodeWithText("Harbour").performClick()
            onNodeWithContentDescription("Harbour").assertIsSelected()
            onNodeWithContentDescription("Tally").performClick()
            assertEquals(listOf(harbour.fonso, tally.fonso), picks)
        }
    }

    @Test fun `the ring of the chosen Fonso leaves its number free`() {
        var ink = 0
        screen({ ink = colors.ink.toArgb(); Overview(harbour.fonso) }, Display.Desk720) {
            val place = onNodeWithContentDescription("Harbour").fetchSemanticsNode().boundsInRoot
            val drawn = runOnUiThread {
                val view = checkNotNull(activity).window.decorView
                Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888).also { view.draw(Canvas(it)) }
            }
            // The number is 16 dp high and wide, in the upper corner.
            val x = place.right.toInt() - 8 * Display.PIXELS
            val y = place.top.toInt() + 8 * Display.PIXELS
            val around = -3 * Display.PIXELS..3 * Display.PIXELS
            assertEquals("pixels of the ring on the number", 0, around.sumOf { down -> around.count { drawn.getPixel(x + it, y + down) == ink } })
        }
    }

    @Test fun `wide overview`() = looks("desk-overview", Display.desks) { Overview() }

    @Test fun `board beside the chat`() = looks("desk-board-and-chat", Display.desks) { BesideChat() }

    @Test fun `who goes through the rail with a keyboard sees at which Fonso they are`() {
        // Android knows a finger and keys, and a button only gets the focus with keys.
        ShadowInstrumentation.getInstrumentation().setInTouchMode(false)
        screen({ Overview(harbour.fonso) }, Display.Desk720) {
            for (name in listOf("Harbour", "Tally")) {
                val place = onNodeWithContentDescription(name).getUnclippedBoundsInRoot()
                // Between the ring of the chosen one and the picture.
                val colorBeside = { colorAt(place.left.value.toInt() + 4, ((place.top + place.bottom) / 2).value.toInt()) }
                val before = colorBeside()
                onNodeWithContentDescription(name).requestFocus()
                waitForIdle()
                assertNotEquals(name, before, colorBeside())
            }
        }
    }

    @Test fun `the keyboard lifts the composer but not the rail`() {
        val display = Display.Desk840Keyboard
        screen({ BesideChat() }, display) {
            val topOfKeyboard = (display.height - display.keyboard) * Display.PIXELS
            val settings = onNodeWithContentDescription("Settings").fetchSemanticsNode().boundsInRoot
            val draft = onNodeWithText("Message Juniper").fetchSemanticsNode().boundsInRoot
            assertTrue("the rail stays below the chat's keyboard", settings.top > topOfKeyboard)
            assertTrue("the composer stays above the keyboard", draft.bottom <= topOfKeyboard)
        }
    }

    @Test fun `the same filter in the middle of a desk`() = looks("desk-filter", listOf(Display.Desk840, Display.Desk840Dark)) {
        Overview()
        val size = LocalConfiguration.current
        CompositionLocalProvider(LocalWindowLayout provides windowLayout(size.screenWidthDp.dp, size.screenHeightDp.dp)) {
            FilterSheet(choices(4, "k"), rows, {}, {})
        }
    }

    @Test fun `opening needs on a narrow desk puts the matching rows above the cards`() = looks(
        "desk-needs", listOf(Display.Desk720, Display.Desk720Dark),
        before = { onNodeWithText("Needs you", substring = true).performClick() },
    ) { Overview() }

    @Test fun `the narrow waiting cards use the grid's edges and spacing`() {
        screen({ Overview() }, Display.Desk720) {
            onNodeWithText("Needs you", substring = true).performClick()
            onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading) and hasText("Harbour") and hasText("2")).assertExists()
            val first = onNodeWithText("Allow using the key for the printer’s website?").fetchSemanticsNode().boundsInRoot
            val question = onNodeWithText("Which of the two drafts should be printed?").fetchSemanticsNode().boundsInRoot
            val another = onNodeWithText("May the ramp get its own picture?").fetchSemanticsNode().boundsInRoot
            val tile = onNode(hasText("Harbour") and hasClickAction()).fetchSemanticsNode().boundsInRoot
            assertEquals(tile.left, first.left, 1f)
            assertEquals(first.left, question.left, 1f)
            assertEquals(12f * Display.PIXELS, another.top - question.bottom, 1f)
            assertEquals(12f * Display.PIXELS, tile.top - another.bottom, 1f)
        }
    }

    @Composable
    private fun Overview(chosen: FonsoId? = null, choose: (FonsoId) -> Unit = {}) {
        val size = LocalConfiguration.current
        val desk = windowLayout(size.screenWidthDp.dp, size.screenHeightDp.dp) as WindowLayout.Desk
        val home = homeOf(rows, rows.firstOrNull { it.fonso == chosen })
        val place = rememberAllFonsosPlace()
        CompositionLocalProvider(LocalWindowLayout provides desk) {
            Row(Modifier.fillMaxSize()) {
                Box(Modifier.width(desk.railWidth)) { DeskRail(home, everything, chosen == null, 3L, choose, {}, {}, {}) }
                Box(Modifier.weight(1f)) { AllFonsos(desk, home, waiting, place, choose, {}, {}) }
            }
        }
    }

    @Composable
    private fun BesideChat() {
        val size = LocalConfiguration.current
        val desk = windowLayout(size.screenWidthDp.dp, size.screenHeightDp.dp) as WindowLayout.Desk
        val home = homeOf(rows, juniper)
        val beside = Beside(true, { frame -> ListOfFonso(frame.room) { item("head") { frame.Head() } } }) { _, _ -> ChatSample() }
        CompositionLocalProvider(LocalWindowLayout provides desk) {
            Row(Modifier.fillMaxSize()) {
                Box(Modifier.width(desk.railWidth)) { DeskRail(home, everything, false, 3L, {}, {}, {}, {}) }
                Box(Modifier.weight(1f)) {
                    HomeScreen(home, board(juniper, handoutAsks, signs), everything, {}, {}, beside = beside, pane = Pane.Chat, artifacts = artifacts())
                }
            }
        }
    }

    @Composable
    private fun ChatSample() {
        val lines = listOf(
            "Which path should we recommend? Some visitors have a pram.",
            "The upper path. It’s level apart from one short ramp, and it stays dry at the tide.\n\nLength: 1.9 km, about 18 minutes with a pram.\nRamp: 8 m at the lookout, with a rail.\n\nI’ll mention the lower loop as an option for careful walkers.",
            "Good. Put it on the first page.",
        )
        WithBar(bar = {
            Bar(false, start = { FaceButton(juniper.face.shown(), own("Juniper"), {}) }) {
                BarBox {
                    Row(Modifier.padding(start = 16.dp), verticalAlignment = androidx.compose.ui.Alignment.CenterVertically) {
                        Box(Modifier.weight(1f)) { Paragraph(own("Message Juniper"), Letters.Body, Tone.Faint) }
                        StopButton(own("Stop"), {})
                    }
                }
            }
        }) { covered ->
            BoxWithConstraints(Modifier.fillMaxSize()) {
                val width = minOf(maxWidth, 720.dp) - 32.dp
                val density = LocalDensity.current
                TalkPage(own("Juniper"), {}, own("Back"), lines, { it }, { Unit }, covered, rememberTalk("juniper"), isLow = true, widest = 720.dp,
                    bar = { DeskChatBar(own("Juniper"), {}, {}, own("Call Juniper")) {
                        BarGroup { GroupButton(Sign.Search, own("Search"), {}); GroupButton(Sign.Sliders, own("Chat detail"), {}) }
                    } },
                ) { at, line ->
                    val reply = at == 1
                    val snug = minOf(width * if (reply) 0.94f else 0.84f, (line.length * 7.5f * density.fontScale + 28f).dp)
                    val pixels = with(density) { snug.roundToPx() }
                    TalkPiece(if (reply) TalkGround.Reply else TalkGround.Own, isFirst = true, isLast = true, width = pixels, above = 12.dp) {
                        Paragraph(own(line), Letters.Body)
                    }
                }
            }
        }
    }
}
