@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.home

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasProgressBarRangeInfo
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.Bead
import io.cortexkit.alfonso.bridge.BoardFacts
import io.cortexkit.alfonso.bridge.BoardState
import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.ChainEnd
import io.cortexkit.alfonso.bridge.ChainTarget
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.DockFilter
import io.cortexkit.alfonso.bridge.FilterFacts
import io.cortexkit.alfonso.bridge.FilterValue
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HeldBack
import io.cortexkit.alfonso.bridge.Lanes
import io.cortexkit.alfonso.bridge.Meta
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Quiet
import io.cortexkit.alfonso.bridge.RowPart
import io.cortexkit.alfonso.bridge.Running
import io.cortexkit.alfonso.bridge.Speech
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.Target
import io.cortexkit.alfonso.bridge.Unsent
import io.cortexkit.alfonso.bridge.WhichFonso
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.WorkKind
import io.cortexkit.alfonso.bridge.artifacts.Phase
import io.cortexkit.alfonso.bridge.features.OnArtifacts
import io.cortexkit.alfonso.bridge.join.ProxyTrouble
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.words.Target as LinkTarget
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.ui.AlfonsoLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Faces
import io.cortexkit.alfonso.ui.ListOfFonso
import io.cortexkit.alfonso.ui.Moments
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.faces
import io.cortexkit.alfonso.ui.own
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Each state of the home page with its picture, and what comes out of each thing that can be pressed. */
class HomeTest : ScreenTest() {
    private val heard = ArrayList<Any>()
    private val goes: (ToHome) -> Unit = { heard += it }

    @Composable
    private fun Shown(home: Home?, board: Board? = null, around: Around = everything, beside: Beside? = null, pane: Pane = Pane.Board, onHold: (() -> Unit)? = null, artifacts: Artifacts? = null, trouble: AccountTrouble? = null) =
        HomeScreen(home, board, around, { if (it !is OnHome.Passes && it !is OnHome.NearsChat) heard += it }, goes, ComputerName("home-pc", null), beside, pane, onHold = onHold, artifacts = artifacts, trouble = trouble)

    // ---- How it looks ----

    @Test
    fun home() = looks("01-home", Display.all) { Shown(homeOf(), board(juniper, handout, signs)) }

    @Test
    fun `paused page says why`() = looks("paused-page", listOf(Display.Light, Display.Large, Display.Small)) {
        Shown(homeOf(all.map { if (it == juniper) pausedJuniper else it }, pausedJuniper), board(pausedJuniper))
    }

    @Test
    fun `a thread opened`() = looks("02-thread", Display.all) { Shown(homeOf(), board(juniper, handoutAsks, signs)) }

    @Test
    fun `one computer is away`() {
        val away = moss.copy(standing = Standing.NotAnswering(now - 2 * HOUR))
        val lane = lane(
            "signs", "Signs at the east entrance", "The Arabic line needs a wider sign.", now - 2 * HOUR,
            listOf(step("1", "Ask the printer for a price", Bead.Done), step("2", "Decide about the wider sign", Bead.WaitsForYou, yours("q", 3 * HOUR))), startsOpen = true,
        )
        looks("03-away") { Shown(homeOf(all.map { if (it == moss) away else it }, away), board(away, lane, facts = nothingNew.copy(asOf = now - 2 * HOUR))) }
    }

    @Test
    fun `while the dock moves the core gives the board at once`() = looks("15-at-once") { Shown(homeOf(chosen = moss), board(moss, signs)) }

    @Test
    fun `the page before the core has given the board`() = looks("before-board") { Shown(homeOf(chosen = moss)) }

    @Test
    fun `a computer without artifacts leaves the board alone, and links stand among its words`() {
        val lane = lane("signs", "Signs at the east entrance", null, now - 2 * HOUR, listOf(step("1", "x", Bead.Active)), startsOpen = true).let { row ->
            val step = row.lane.items.single().copy(text = linked("Compare the offer with the price list", "the price list" to file), followUp = linked("Then the harbour office", "the harbour office" to web))
            row.copy(lane = row.lane.copy(status = linked("The printer has sent an offer.", "an offer" to file), items = listOf(step)))
        }
        val says = juniper.copy(speech = Speech.Words(linked("The tide table is new. I’m checking the times.", "tide table" to web)))
        looks("links", listOf(Display.Light, Display.Dark), { onNodeWithText("Compare the offer", substring = true).performTouchInput { click(topLeft + androidx.compose.ui.geometry.Offset(60f, 20f)) } }) { Shown(homeOf(listOf(says), says), board(juniper, lane), artifacts = artifacts(isThere = false)) }
    }

    private val web = LinkTarget.Web("https://harbour.example/tides", null)
    private val file = LinkTarget.File("/walk/offer.pdf", null)
    private val toArtifacts: androidx.compose.ui.test.AndroidComposeUiTest<androidx.activity.ComponentActivity>.() -> Unit = { onNodeWithText("Artifacts", substring = true).performTouchInput { click() } }

    @Test
    fun `what the Fonso has made`() {
        looks("251-artifacts", Display.all, toArtifacts) { Shown(homeOf(), board(juniper, handout, signs), artifacts = artifacts(listOf(newReply), made, hasMore = false)) }
        looks("artifacts-others", listOf(Display.Light, Display.Large), toArtifacts) { Shown(homeOf(), board(juniper), artifacts = artifacts(recent = others, hasMore = true)) }
        looks("artifacts-older", before = toArtifacts) { Shown(homeOf(), board(juniper), artifacts = artifacts(recent = made, hasMore = true, isLoading = true, hasFailed = true)) }
        looks("artifacts-none", before = toArtifacts) { Shown(homeOf(), board(juniper, signs), artifacts = artifacts()) }
        looks("artifacts-reading", before = toArtifacts) { Shown(homeOf(), board(juniper, signs), artifacts = artifacts(phase = Phase.Reading)) }
        looks("artifacts-failed", before = toArtifacts) { Shown(homeOf(), board(juniper, signs), artifacts = artifacts(phase = Phase.Reading, hasFailed = true)) }
        looks("artifacts-not-yet", before = toArtifacts) { Shown(homeOf(), board(juniper, signs)) }
    }

    @Test
    fun `the filter of the dock`() {
        looks("264-filter", Display.all) {
            Shown(homeOf(filter = DockFilter.On), board(juniper, handout, signs))
            FilterSheet(choices(5, "Kitchen"), all.take(5), {}) {}
        }
        looks("265-filter-none") {
            Shown(homeOf(emptyList(), null, filter = DockFilter.FitsNobody))
            FilterSheet(choices(0, "Home", "Pi"), emptyList(), {}) {}
        }
        looks("filter-many", listOf(Display.Light, Display.Large)) {
            val projects = List(17) { value(FilterValue.Project("p$it"), if (it == 3) null else "Harbour project ${it + 1}", 1, isChosen = it == 15, mark = if (it in 1..2) "a4c$it" else null) }
            Shown(homeOf(filter = DockFilter.On), board(juniper, handout, signs))
            FilterSheet(Choices(listOf(value(FilterValue.Program("something-new"), null, 2, program = Program.Other("something-new"))) + projects, FilterFacts(14, 14)), all + all.map { it.copy(fonso = FonsoId(it.fonso.text + "2")) }, {}) {}
        }
        looks("filter-off") {
            Shown(homeOf(), board(juniper, handout, signs))
            FilterSheet(choices(14), all, {}) {}
        }
        looks("filtered") { Shown(homeOf(all.take(4), filter = DockFilter.On), board(juniper, handout, signs)) }
        looks("fits-nobody", listOf(Display.Light, Display.Dark)) { Shown(homeOf(emptyList(), null, filter = DockFilter.FitsNobody)) }
    }

    @Test
    fun `what waits`() = looks("needs", listOf(Display.Light, Display.Large)) {
        val needs = listOf(
            needs(NeedsKey.Approval(approval), Words.Text("Allow using the key for the printer’s website?"), endsAt = now + 9 * MINUTE),
            question("q1", "What should the first page of the handout show?"), question("q2", "May the ramp get its own picture?"),
            needs(NeedsKey.Question(QuestionId("q3")), Words.Missing, readable = false),
        )
        val waits = juniper.copy(badge = juniper.badge.copy(waiting = 4))
        Shown(homeOf(all.map { if (it == juniper) waits else it }, waits), board(waits, signs, needs = needs))
    }

    @Test
    fun `every sort of step`() = looks("steps", listOf(Display.Light, Display.Dark, Display.Large)) {
        val lane = lane(
            "all", "Everything that can stand here", null, null,
            listOf(
                step("1", "Late by an hour", Bead.Overdue, Meta.Due(now - HOUR, true)),
                step("2", "Due this evening", Bead.Active, Meta.Due(now + 3 * HOUR + 30 * MINUTE, false), followUp = "Then I’ll tell the harbour office."),
                step("3", "Waits for Moss", Bead.WaitsForOther, Meta.Waits(Target.Fonso(WhichFonso(moss.fonso, "Moss")), now - 2 * HOUR), ChainEnd(ChainTarget.Question(QuestionId("far"), null), now - HOUR)),
                step("4", "Waits for the printer", Bead.WaitsForOther, Meta.Waits(Target.Described(io.cortexkit.alfonso.bridge.OwnWords("the printer’s price")), now - 26 * HOUR)),
                step("5", "Its answer has come", Bead.Pending, Meta.WaitEnded(Target.YourAnswer(QuestionId("old"), null), now - 5 * MINUTE, false)),
                step("6", "Nobody knows how this one stands", Bead.Unknown, Meta.ChangedAt(now - 40 * MINUTE)),
            ),
            startsOpen = true, overdue = 1,
        )
        Shown(homeOf(), board(juniper, lane.copy(lane = lane.lane.copy(unreadableItems = 1, running = listOf(Running(WorkKind.Worker, 2))))))
    }

    @Test
    fun `lanes that have time, and what stands below them`() = looks("later") {
        val folded = lane("many", "A long one", "Folded it shows two lines of what the Fonso says about it, however much that is, and whoever wants to read the rest of it unfolds it.", now - 3 * MINUTE,
            List(20) { step("$it", "Step $it", Bead.Done) } + step("a", "Late", Bead.Overdue) + step("b", "Yours", Bead.WaitsForYou), overdue = 1)
        Shown(
            homeOf(),
            board(
                juniper, folded, lane("l1", "Print the summer edition", null, null, emptyList(), later = now + 5 * 24 * HOUR), lane("l2", "Renew the harbour permit", null, null, emptyList(), later = now + 40 * 24 * HOUR),
                facts = BoardFacts(BoardState.Board, now - HOUR, BoardTrouble.Fails, 1, listOf(Running(WorkKind.Worker, 3), Running(WorkKind.Consult, 1))),
            ),
        )
    }

    @Test
    fun `how it stands otherwise`() {
        fun one(name: String, on: List<Display> = listOf(Display.Light), row: io.cortexkit.alfonso.bridge.HomeRow, board: Board? = null) = looks(name, on) { Shown(homeOf(listOf(row), row), board) }
        one("admission-wait", Display.all, juniper.copy(standing = Standing.Admission(true)))
        one("admission-ended", row = juniper.copy(standing = Standing.Admission(false)))
        one("held", row = juniper.copy(standing = Standing.Held(HeldBack.NeedsPermission, "Juniper needs the module “Tide tables”, and you haven’t allowed it yet.", approval), lanes = Lanes.NotReadYet))
        one("asleep", row = juniper.copy(quiet = Quiet.Asleep, standing = Standing.Idle(now - 26 * HOUR), unsent = Unsent.Waits), board = board(juniper, signs))
        one("disturbed", row = juniper.copy(quiet = Quiet.DoNotDisturb, unsent = Unsent.Stopped, unreadableParts = listOf(RowPart.Board, RowPart.Work)), board = board(juniper))
        one("no-board", row = juniper.copy(speech = Speech.NothingPosted, lanes = Lanes.NoBoard, standing = Standing.Updating), board = board(juniper, facts = BoardFacts(BoardState.NoBoard, null, null, 0, emptyList())))
        one("cant-be-read", row = fonso(null, file = null, says = Speech.CouldntBeRead, standing = Standing.Unreadable, lanes = Lanes.CouldntBeRead))
        val long = "The map is drawn, and I’m checking the walking times against the tide table. The lower loop is only dry for four hours, so I’d recommend the upper path to everybody who has a pram, and I’ve put the lower one on the back of the page."
        one("long-words", listOf(Display.Light, Display.Large, Display.Small), juniper.copy(speech = Speech.Words(plain(long))), board(juniper, signs))
    }

    /** Beside Juniper in the dock: one with an error alone, and one with an error and a message that couldn't be sent. */
    @Test
    fun `an error that nobody has seen yet`() {
        val failed = Standing.Failed(now - 5 * HOUR)
        val stopped = juniper.copy(standing = failed, badge = juniper.badge.copy(waiting = 1), project = "Harbour walk", computer = ComputerName("studio", null))
        val rows = all.map { row ->
            when (row.name) {
                "Juniper" -> stopped
                "Moss" -> row.copy(standing = failed)
                "Ember" -> row.copy(standing = failed, unsent = Unsent.Stopped)
                "Plum" -> row.copy(unsent = Unsent.Stopped)
                else -> row
            }
        }
        val asks = board(stopped, signs, needs = listOf(question("q1", "What should the first page of the handout show?")))
        looks("failed", Display.all) { Shown(homeOf(rows, stopped), asks) }
        looks("failed-details", Display.all) { Shown(homeOf(rows, stopped), asks, beside = besides, pane = Pane.Details) }
    }

    @Test
    fun `the dock says that somebody was stopped by an error, and no longer once the core says otherwise`() {
        var standing by mutableStateOf<Standing>(Standing.Failed(now - 5 * HOUR))
        val dock = SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo)
        screen({ (juniper.copy(standing = standing, badge = juniper.badge.copy(waiting = 1))).let { Shown(homeOf(listOf(it), it)) } }) {
            fun says() = onNode(dock).fetchSemanticsNode().config[SemanticsProperties.StateDescription]
            assertEquals("Stopped by an error · 5h · 1 waiting for you", says())
            standing = Standing.Idle(null)
            waitForIdle()
            assertEquals(false, "error" in says())
        }
    }

    @Test
    fun `nobody is there`() {
        looks("nobody", Display.all) { Shown(homeOf(emptyList(), null)) }
        looks("reading") { Shown(homeOf(emptyList(), null, namesRead = false)) }
        looks("offline") { Shown(homeOf(emptyList(), null, namesRead = false, offline = true)) }
        looks("before-core", listOf(Display.Light, Display.Dark)) { Shown(null) }
        looks("offline-with-fonsos") { Shown(homeOf(offline = true, chosen = moss), board(moss, signs)) }
        val proxy = AccountTrouble.Proxy(ProxyTrouble.Refuses)
        looks("reading-proxy") { Shown(homeOf(emptyList(), null, namesRead = false), trouble = proxy) }
        looks("proxy-with-fonsos", Display.all) { Shown(homeOf(chosen = moss), board(moss, signs), trouble = proxy) }
    }

    @Test
    fun `a creature in the dock that is still being read has the same circle as a Fonso without a picture`() {
        fun inTheMiddle(file: String?): Int {
            val row = fonso("Juniper", file = file)
            var color = 0
            screen({
                val its = faces
                val reading = remember(its) { object : Faces by its { override fun picture(file: String) = mutableStateOf<ImageBitmap?>(null) } }
                AlfonsoLook(Moments({ now }, { steady }), reading) { Shown(homeOf(listOf(row), row)) }
            }) { color = colorAt(180, 766) }
            return color
        }
        assertEquals(inTheMiddle(file = null), inTheMiddle(file = "juniper.png"))
    }

    @Test
    fun menu() = looks("menu", Display.all, before = { onNodeWithContentDescription("Menu").performTouchInput { click() } }) {
        Shown(homeOf(rooms = true), board(juniper, handout, signs))
    }

    @Test
    fun `on a tablet`() = looks("wide", listOf(Display.Tablet)) { Shown(homeOf(), board(juniper, handoutAsks, signs)) }

    @Test
    fun `the dock with one, two, five and forty, and while it moves`() = looks("dock", listOf(Display.Light, Display.Dark, Display.Large)) {
        Page(own("Dock"), null, own("Back")) {
            fun sample(name: String, count: Int, at: Float, width: Int = 360) = item(name) { ADock(count, at, width) }
            sample("one", 1, 0f)
            sample("two", 2, 1f)
            sample("five", 5, 2f)
            sample("forty", 40, 20f)
            sample("moving", 40, 20.7f)
            sample("beyond", 5, -0.8f)
            sample("small", 40, 20f, 320)
        }
    }

    /** A dock whose finger has moved it so far that this place is in the middle. */
    @Composable
    private fun ADock(count: Int, at: Float, width: Int) {
        val density = LocalDensity.current
        val look = DockLook(density.density, colors.dock.toArgb(), colors.amber.toArgb(), colors.brick.toArgb(), colors.onBadge.toArgb(), true, null, 10 * density.density * minOf(density.fontScale, 1.3f))
        val picture = faces.picture("any").value!!.asAndroidBitmap()
        Column(Modifier.fillMaxWidth(), Arrangement.Center, Alignment.CenterHorizontally) {
            Spacer(
                Modifier.width(width.dp).height(96.dp).drawBehind {
                    val dock = Dock(look, Silent)
                    dock.resize(size.width.toInt())
                    dock.show(
                        Array(count) {
                            DockCreature(it, if (it % 7 == 6) null else picture, 0x404f9c8a, listOf(null, "2", null, "14", "99+", null, null)[it % 7], it % 7 == 3, DockDot.Decide.takeIf { _ -> it % 7 == 5 }, it % 7 == 2)
                        },
                        first = at.toInt(),
                    )
                    val step = 48 * maxOf(1f, width / 360f) * density.density
                    val far = (at - at.toInt()) * step / if (at < 0) 0.33f else 1f
                    if (far != 0f) {
                        dock.down(500f, 0)
                        dock.move(500f - far - 6 * density.density * (if (far < 0) -1 else 1), 10)
                    }
                    drawIntoCanvas { dock.draw(it.nativeCanvas) }
                },
            )
        }
    }

    /** Grey places where the details will be. */
    @Composable
    private fun Details(frame: InFrame) = ListOfFonso(frame.room) {
        item("head") { frame.Head() }
        note(own("Details of ${frame.fonso.text}"))
        for (at in 1..8) item(at) { Spacer(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth().height(90.dp).background(colors.chosen)) }
    }

    /** The same for the chat, which has the whole screen. */
    private val besides = Beside(false, { Details(it) }, { fonso, _ -> Page(own("Chat of ${fonso.text}"), null, own("Back")) { for (at in 1..6) item(at) { Card { Paragraph(own("…")) } } } })
    private val together = all.map { it.copy(project = "Harbour walk", computer = ComputerName("studio", null)) }

    @Test
    fun `the details in the frame of the board`() = looks("details", Display.all) { Shown(homeOf(together), board(juniper, handout, signs), beside = besides, pane = Pane.Details) }

    /** @param by how far the finger has gone, in dp. It's still on the screen. */
    private fun androidx.compose.ui.test.AndroidComposeUiTest<*>.drags(by: Float) = onRoot().performTouchInput {
        val y = 400.dp.toPx()
        val from = if (by > 0) 60f else 300f
        down(androidx.compose.ui.geometry.Offset(from.dp.toPx(), y))
        repeat(10) { moveBy(androidx.compose.ui.geometry.Offset(by.dp.toPx() / 10, 0f)) }
    }

    @Test
    fun `in the middle of a drag only the pages move, and with the chat the frame goes`() {
        looks("drag-to-details", before = { drags(160f) }) { Shown(homeOf(together), board(juniper, handout, signs), beside = besides) }
        looks("drag-to-chat", before = { drags(-160f) }) { Shown(homeOf(together), board(juniper, handout, signs), beside = besides) }
    }

    @Test
    fun `the dock turns the details, and none are made while it does`() {
        val made = ArrayList<String>()
        val beside = Beside(false, { frame ->
            SideEffect { if (frame.fonso.text !in made) made += frame.fonso.text }
            Details(frame)
        }, { _, _ -> })
        val told = ArrayList<OnHome>()
        screen({ HomeScreen(homeOf(together), null, everything, { if (it !is OnHome.NearsChat) told += it }, goes, beside = beside, pane = Pane.Details) }) {
            onNodeWithText("Details of Juniper").assertExists()
            val dock = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo))
            dock.performTouchInput {
                down(center)
                moveBy(androidx.compose.ui.geometry.Offset(-54.dp.toPx(), 0f))
            }
            waitForIdle()
            onNodeWithText("Moss").assertExists()
            onAllNodesWithText("Details of Juniper").assertCountEquals(0)
            dock.performTouchInput {
                moveBy(androidx.compose.ui.geometry.Offset(-48.dp.toPx(), 0f))
                advanceEventTime(200)
                up()
            }
            waitForIdle()
            onNodeWithText("Details of Tally").assertExists()
            assertEquals(listOf("Juniper", "Tally"), made)
            assertEquals("the core hears only of the one that stays", listOf(OnHome.Touches(true), OnHome.Touches(false), OnHome.Chooses(all[5].fonso)), told)
        }
    }

    // ---- What a tap does ----

    /** The finger on the letters of these words. */
    private fun androidx.compose.ui.test.AndroidComposeUiTest<*>.tapsOn(link: String, within: String) {
        val node = onNodeWithText(within, useUnmergedTree = true)
        val laid = ArrayList<TextLayoutResult>()
        node.performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(laid) }
        node.performTouchInput { click(laid.single().getBoundingBox(within.indexOf(link) + link.length / 2).center) }
    }

    @Test
    fun `a link among the words leads somewhere, and the words around it still fold the card`() {
        val status = "The printer has sent an offer."
        val lane = lane("signs", "Signs at the east entrance", null, now, listOf(step("1", "x", Bead.WaitsForYou, yours("q1", MINUTE)))).let { row ->
            val step = row.lane.items.single().copy(text = linked("Compare it with the price list", "price list" to file), followUp = plain("Nobody sees this note"))
            val noted = step("2", "x", Bead.Active).copy(text = linked("Write to the printer", "the printer" to file), followUp = linked("Then the harbour office", "harbour office" to web))
            row.copy(lane = row.lane.copy(status = linked(status, "an offer" to file), items = listOf(step, noted)))
        }
        val says = juniper.copy(speech = Speech.Words(linked("The tide table is new.", "tide table" to web)))
        screen({ Shown(homeOf(listOf(says), says), board(juniper, lane)) }) {
            tapsOn("tide table", "The tide table is new.")
            tapsOn("an offer", status)
            assertEquals(listOf<Any>(ToHome.Linked(juniper.fonso, web), ToHome.Linked(juniper.fonso, file)), heard)
            onAllNodesWithText("Compare it with the price list").assertCountEquals(0)
            tapsOn("The printer", status)
            heard.clear()
            tapsOn("price list", "Compare it with the price list")
            tapsOn("Compare", "Compare it with the price list")
            assertEquals(listOf<Any>(ToHome.Linked(juniper.fonso, file), ToHome.Question(QuestionId("q1"))), heard)
            onAllNodesWithText("Nobody sees this note", substring = true).assertCountEquals(0)
            // The note of a step is there after a tap on its words, and gone after the next one.
            heard.clear()
            fun offers() = onNodeWithText("Write to the printer").fetchSemanticsNode().config[SemanticsActions.CustomActions].map { it.label }
            assertEquals(listOf("Open “the printer”"), offers())
            onAllNodesWithText("Then the harbour office").assertCountEquals(0)
            tapsOn("Write", "Write to the printer")
            tapsOn("harbour office", "Then the harbour office")
            assertEquals(listOf<Any>(ToHome.Linked(juniper.fonso, web)), heard)
            assertEquals(listOf("Open “the printer”", "Open “harbour office”"), offers())
            tapsOn("Write", "Write to the printer")
            onAllNodesWithText("Then the harbour office").assertCountEquals(0)
        }
    }

    @Test
    fun `the second tab is told to the core, stays for the next Fonso, and its rows lead somewhere`() {
        val seen = ArrayList<Boolean>()
        var listed by mutableStateOf<Artifacts?>(artifacts(listOf(newReply), others.take(2), hasMore = true))
        screen({ HomeScreen(homeOf(), board(juniper, handout), everything, { if (it is OnHome.WithArtifacts) heard += it }, goes, artifacts = listed, opensArtifacts = { seen += it }) }) {
            onNodeWithText("Artifacts", substring = true).performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(false, true), seen)
            onAllNodesWithText("Handout for the harbour walk").assertCountEquals(0)
            onNodeWithText("handout.md").performTouchInput { click() }
            onNodeWithText("tide-table").performTouchInput { click() }
            assertEquals("a change of code can't be opened", listOf<Any>(ToHome.Artifact(handoutNotes)), heard)
            onNodeWithText("Show older artifacts").performTouchInput { click() }
            assertEquals(OnHome.WithArtifacts(OnArtifacts.Older), heard.last())
            listed = artifacts(phase = Phase.Reading, hasFailed = true)
            waitForIdle()
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(OnHome.WithArtifacts(OnArtifacts.TryAgain), heard.last())
            onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo)).performSemanticsAction(SemanticsActions.SetProgress) { it(4f) }
            waitForIdle()
            onNodeWithText("Moss").assertExists()
            onAllNodesWithText("Signs at the east entrance").assertCountEquals(0)
            listed = artifacts(isThere = false).copy(of = moss.fonso)
            waitForIdle()
            onNodeWithText("Signs at the east entrance").assertExists()
            assertEquals(listOf(false, true, false), seen)
        }
    }

    @Test
    fun `the filter's values are chosen and taken back, one kind at a time or all of them`() {
        val told = ArrayList<DockCommand>()
        screen({ FilterSheet(choices(8, "Kitchen", "Garden"), all, { told += it }) {} }) {
            onNodeWithContentDescription("Garden, 6 Fonsos").performTouchInput { click() }
            onNodeWithContentDescription("Home, 3 Fonsos").performTouchInput { click() }
            assertEquals(listOf<DockCommand>(DockCommand.Filter(FilterValue.Workspace("g"), false), DockCommand.Filter(FilterValue.Workspace("h"), true)), told)
            told.clear()
            onNodeWithContentDescription("Clear workspace").performTouchInput { click() }
            onNodeWithText("Clear all").performTouchInput { click() }
            assertEquals(listOf(DockCommand.Filter(FilterValue.Workspace("g"), false), DockCommand.Filter(FilterValue.Workspace("k"), false), DockCommand.ClearFilter), told)
        }
        val cleared = ArrayList<OnHome>()
        screen({ HomeScreen(homeOf(emptyList(), null, filter = DockFilter.FitsNobody), null, everything, { cleared += it }, goes) }) {
            onNodeWithText("Clear all").performTouchInput { click() }
            assertEquals(listOf<OnHome>(OnHome.ClearsFilter), cleared)
        }
    }

    @Test
    fun `many values of a kind are folded, and what is chosen among them is always there`() {
        val projects = List(17) { value(FilterValue.Project("p$it"), "Project $it", 1, isChosen = it == 15) }
        screen({ FilterSheet(Choices(projects, FilterFacts(1, 17)), all, {}) {} }) {
            onNodeWithText("Project 15").assertExists()
            onAllNodesWithText("Project 14").assertCountEquals(0)
            onNodeWithText("Show all 17").performTouchInput { click() }
            onNodeWithText("Project 14").assertExists()
            onNodeWithText("Show fewer").assertExists()
        }
    }

    @Test
    fun `what waits and a step lead to their pages, and what can't be read leads nowhere`() {
        val needs = listOf(needs(NeedsKey.Approval(approval), Words.Text("Allow the key?")), question("q1", "What should it show?"), question("q2", "And the ramp?"), needs(NeedsKey.Question(QuestionId("q3")), Words.Missing, readable = false))
        screen({ Shown(homeOf(), board(juniper, handoutAsks, needs = needs)) }) {
            onNodeWithText("Allow the key?").performTouchInput { click() }
            onNodeWithText("What should it show?").performTouchInput { click() }
            assertEquals(listOf(ToHome.Approval(approval), ToHome.Question(QuestionId("q1"))), heard)
            onAllNodesWithText("An ask this app can’t read").assertCountEquals(0)
            onNodeWithText("1 more").performTouchInput { click() }
            onNodeWithText("Show fewer").assertExists()
        }
        heard.clear()
        screen({ Shown(homeOf(), board(juniper, handoutAsks)) }) {
            onNodeWithText("Choose what the first page shows").performTouchInput { click() }
            assertEquals(listOf(ToHome.Question(QuestionId("q1"))), heard)
        }
    }

    @Test
    fun `a lane folds and unfolds, and so do its finished steps`() = screen({ Shown(homeOf(), board(juniper, handoutAsks, signs)) }) {
        onAllNodesWithText("Draw the harbour").assertCountEquals(0)
        onNodeWithText("2 finished").performTouchInput { click() }
        onNodeWithText("Draw the harbour").assertExists()
        onNodeWithText("Hide finished").performTouchInput { click() }
        onAllNodesWithText("Draw the harbour").assertCountEquals(0)
        onNodeWithText("Handout for the harbour walk").performTouchInput { click() }
        onAllNodesWithText("Choose what the first page shows").assertCountEquals(0)
        onNodeWithText("Signs at the east entrance").performTouchInput { click() }
        onNodeWithText("Ask the printer for a price").assertExists()
        assertEquals(emptyList<Any>(), heard)
    }

    @Test
    fun `a lane that was opened before its steps were there opens when they come`() {
        var board by mutableStateOf<Board?>(null)
        screen({ Shown(homeOf(), board) }) {
            onNodeWithText("Signs at the east entrance").performTouchInput { click() }
            onAllNodesWithText("Ask the printer for a price").assertCountEquals(0)
            board = board(juniper, handout, signs)
            waitForIdle()
            onNodeWithText("Ask the printer for a price").assertExists()
        }
    }

    @Test
    fun `lanes for later unfold`() = screen({ Shown(homeOf(), board(juniper, lane("l", "Print the summer edition", null, null, listOf(step("1", "Ask for paper", Bead.Pending)), later = now + 5 * 24 * HOUR))) }) {
        onAllNodesWithText("Ask for paper").assertCountEquals(0)
        onNodeWithText("Later").performTouchInput { click() }
        onNodeWithText("Ask for paper").assertExists()
    }

    @Test
    fun `the sentence of a Fonso that waits for a permission opens its card`() {
        val held = juniper.copy(standing = Standing.Held(HeldBack.NeedsPermission, "Juniper needs a module.", approval))
        screen({ Shown(homeOf(listOf(held), held)) }) {
            onNodeWithText("Juniper needs a module.").performTouchInput { click() }
            assertEquals(listOf<Any>(ToHome.Approval(approval)), heard)
        }
    }

    @Test
    fun `long words are whole after a tap`() {
        val long = "The lower loop is only dry for four hours. ".repeat(8).trim()
        screen({ Shown(homeOf(listOf(juniper.copy(speech = Speech.Words(plain(long)))), juniper)) }) {
            fun height() = onNodeWithText(long).fetchSemanticsNode().size.height
            val cut = height()
            onNodeWithText(long).performTouchInput { click() }
            waitForIdle()
            assertTrue("$cut, then ${height()}", height() > cut)
        }
    }

    @Test
    fun `the buttons of the bar`() {
        var held = 0
        screen({ Shown(homeOf(), around = Around(setOf(Way.Fonsos, Way.Rooms)), onHold = { held++ }) }) {
            onNodeWithContentDescription("Filter").performTouchInput { click() }
            onNodeWithContentDescription("Menu").performTouchInput { longClick() }
            assertEquals(1, held)
            onNodeWithContentDescription("Menu").performTouchInput { click() }
            onAllNodesWithText("Automations").assertCountEquals(0)
            onNodeWithText("Rooms").performTouchInput { click() }
            assertEquals(listOf<Any>(ToHome.Filter, ToHome.Menu(Way.Rooms)), heard)
        }
    }

    @Test
    fun `a drag from inside the page leads to the chat and to the details, and one on the dock doesn't`() {
        var pane by mutableStateOf(Pane.Board)
        val beside = Beside(false, { Details(it) }, { fonso, _ -> Page(own("Chat of ${fonso.text}"), null, own("Back")) {} })
        val go: (ToHome) -> Unit = { if (it is ToHome.Beside) pane = it.pane }
        screen({ HomeScreen(homeOf(), board(juniper, handout), everything, {}, go, beside = beside, pane = pane) }) {
            fun drag(from: Float, to: Float, y: Float) = onRoot().performTouchInput {
                down(androidx.compose.ui.geometry.Offset(from.dp.toPx(), y.dp.toPx()))
                repeat(10) { moveBy(androidx.compose.ui.geometry.Offset((to - from).dp.toPx() / 10, 0f)) }
                up()
            }
            drag(300f, 60f, 760f)
            waitForIdle()
            assertEquals(Pane.Board, pane)
            drag(300f, 60f, 400f)
            waitForIdle()
            assertEquals(Pane.Chat, pane)
            onNodeWithText("Chat of", substring = true).assertExists()
            pane = Pane.Details
            waitForIdle()
            onNodeWithText("Details of", substring = true).assertExists()
        }
    }

    // ---- While the dock moves ----

    @Test
    fun `the page follows the finger at once, and never shows the board of another one`() {
        val passed = ArrayList<OnHome>()
        screen({ HomeScreen(homeOf(), board(juniper, handout, signs), everything, { passed += it }, goes) }) {
            assertEquals(listOf<OnHome>(OnHome.Passes(juniper.fonso)), passed)
            onNodeWithText("The Arabic line needs a wider sign. I asked the printer for a price.").assertExists()
            val dock = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo))
            dock.performTouchInput {
                down(center)
                moveBy(androidx.compose.ui.geometry.Offset(-60.dp.toPx(), 0f))
            }
            waitForIdle()
            onNodeWithText("I’m waiting for the printer’s answer.").assertExists()
            onNodeWithText("Signs at the east entrance").assertExists()
            onAllNodesWithText("Handout for the harbour walk").assertCountEquals(0)
            onAllNodesWithText("The Arabic line needs a wider sign. I asked the printer for a price.").assertCountEquals(0)
            dock.performTouchInput {
                // Held still for a moment, so it isn't a throw.
                advanceEventTime(200)
                up()
            }
            waitForIdle()
            assertEquals(listOf(OnHome.Passes(juniper.fonso), OnHome.Touches(true), OnHome.Passes(moss.fonso), OnHome.Touches(false)), passed)
        }
    }

    @Test
    fun `a tap on a creature chooses it, and TalkBack goes one further`() {
        val passed = ArrayList<OnHome>()
        screen({ HomeScreen(homeOf(), null, everything, { passed += it }, goes) }) {
            val dock = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo))
            dock.performTouchInput { click(center.copy(x = center.x + 100.dp.toPx())) }
            waitForIdle()
            onNodeWithText("Tally").assertExists()
            assertEquals(OnHome.Chooses(all[5].fonso), passed.last())
            dock.performSemanticsAction(SemanticsActions.SetProgress) { it(6f) }
            waitForIdle()
            onNodeWithText("Plum").assertExists()
        }
    }

    @Test
    fun `an alert leads to another one, and a late answer about one that has passed doesn't`() {
        var home by mutableStateOf(homeOf())
        screen({ HomeScreen(home, null, everything, {}, goes) }) {
            onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo)).performSemanticsAction(SemanticsActions.SetProgress) { it(4f) }
            onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo)).performSemanticsAction(SemanticsActions.SetProgress) { it(6f) }
            waitForIdle()
            home = homeOf(chosen = moss)
            waitForIdle()
            onNodeWithText("Plum").assertExists()
            home = homeOf(chosen = all[6])
            waitForIdle()
            home = homeOf(chosen = all[0])
            waitForIdle()
            onNodeWithText("Wren").assertExists()
        }
    }

    /**
     * What a frame costs is decided by how much is made anew, and that can be counted on any computer. Every page of a Fonso asks what time it is
     * when it's composed, so that's what is counted here.
     */
    @Test
    fun `the page is made anew only when somebody else comes into the middle`() {
        var asked = 0
        var home by mutableStateOf(homeOf())
        val board = board(juniper, handout, signs)
        val moments = Moments({ asked++; now }, { steady })
        screen({ HomeScreen(home, board, everything, {}, goes) }, moments = moments) {
            val dock = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo))
            fun drags(by: Int) {
                asked = 0
                dock.performTouchInput { repeat(by) { moveBy(androidx.compose.ui.geometry.Offset(-2.dp.toPx(), 0f)) } }
                waitForIdle()
            }
            home = homeOf()
            asked = 0
            waitForIdle()
            assertEquals("the same page again", 0, asked)
            dock.performTouchInput { down(center) }
            drags(10)
            assertEquals("between two of them", 0, asked)
            drags(10)
            onNodeWithText("Moss").assertExists()
            assertTrue("the counting itself works", asked > 0)
        }
    }
}

internal object Silent : DockHears {
    override fun inMiddle(at: Int, isByHand: Boolean) = Unit
    override fun rests(at: Int) = Unit
    override fun touched(isOn: Boolean) = Unit
    override fun looksDifferent() = Unit
    override fun moves() = Unit
    override fun opens() = Unit
}
