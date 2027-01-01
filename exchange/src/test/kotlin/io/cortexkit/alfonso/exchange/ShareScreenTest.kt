@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.exchange

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.SaverScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Became
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.SentShare
import io.cortexkit.alfonso.bridge.ShareFacts
import io.cortexkit.alfonso.bridge.ShareFonso
import io.cortexkit.alfonso.bridge.ShareRoom
import io.cortexkit.alfonso.bridge.ShareTo
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.files.Trouble
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

private const val NUMBER = 7L

/** The sheet over another app, in every state that its types know. */
class ShareScreenTest : ScreenTest() {
    private val home = ComputerName("home-pc", null)
    private val studio = ComputerName("studio", null)

    private fun fonso(name: String, computer: ComputerName?) = ShareFonso(FonsoId(name.lowercase()), name, null, Face("$name.png", null), computer)
    private val juniper = fonso("Juniper", home)
    private val moss = fonso("Moss", studio)
    private val wren = fonso("Wren", home)
    private val walk = ShareRoom(RoomId("walk"), ComputerKey("home-key"), "Harbour walk", home)
    private val everybody = ShareFacts(listOf(juniper, moss, wren), listOf(walk), null)
    private val toJuniper = ShareTo.Fonso(juniper.fonso)
    private val toMoss = ShareTo.Fonso(moss.fonso)
    private val toWren = ShareTo.Fonso(wren.fonso)
    private val refusedChat = Became.Refused(Sentence(Language.English, listOf(Piece.Words("Wren isn’t running any more."))), roomHasEnded = false)
    private val endedRoom = Became.Refused(Sentence(Language.English, listOf(Piece.Words("Harbour walk has closed."))), roomHasEnded = true)
    private val toWalk = ShareTo.Room(walk.room, walk.on)

    private fun file(name: String, mime: String, size: Long) = File(FileId(name), name, name, mime, size, "", null)
    private val aPhoto = SharedFile(true, SharedFile.State.There(file("Shared photo.jpg", "image/jpeg", 812_000), onlyFirstPicture = false))
    private val aPdf = SharedFile(false, SharedFile.State.There(file("harbour-walk_printed-handout.pdf", "application/pdf", 4_200_000), onlyFirstPicture = false))
    private fun not(isPhoto: Boolean, why: NotThere) = SharedFile(isPhoto, SharedFile.State.Not(why))

    private fun open(vararg files: SharedFile, words: SharedWords = SharedWords(null, emptyList()), stands: Stands = Stands.Open, target: FonsoId? = null, refused: End? = null) =
        ShareState(NUMBER, stands, words, files.asList(), target, refused)

    private val photo = open(aPhoto)
    private val link = open(words = SharedWords("Tide table for December", listOf("https://harbour.example/tides/2026-12")))
    private val sent = open(aPhoto, stands = Stands.Sent)
    private fun became(vararg to: Pair<ShareTo, Became>) = everybody.copy(sent = SentShare(NUMBER, to.asList()))

    /** Something dark with a light picture in it, for the app from which it's shared. */
    @Composable
    private fun Behind(content: @Composable () -> Unit) {
        Box(Modifier.fillMaxSize().background(Color(0xff10100f))) {
            Box(Modifier.padding(top = 150.dp).fillMaxWidth().height(240.dp).drawBehind {
                drawRect(Color(0xffdbe7ee))
                drawRect(Color(0xff8fb3c4), Offset(0f, size.height * 0.6f), Size(size.width, size.height * 0.4f))
                drawCircle(Color(0xfff7e3a6), size.height * 0.1f, Offset(size.width * 0.78f, size.height * 0.2f))
            })
        }
        content()
    }

    private fun sheet(share: ShareState, page: ShareFacts?, heard: MutableList<OnShare> = ArrayList()): @Composable () -> Unit = {
        Behind { ShareScreen(share, page) { heard += it } }
    }

    private fun AndroidComposeUiTest<*>.stands() {
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
    }

    private fun AndroidComposeUiTest<*>.taps(words: String) {
        onNode(hasText(words)).performTouchInput { click() }
        waitForIdle()
    }

    @Test
    fun `sending a photo`() = looks("56-photo", Display.all, {
        stands()
        taps("Juniper")
        onNodeWithContentDescription("Add a note").performTextInput("Is the rail on the right side?")
    }, sheet(photo, everybody))

    @Test
    fun `sending a link`() = looks("57-link", Display.all, {
        stands()
        taps("Juniper")
        if (onAllNodes(hasText("Harbour walk")).fetchSemanticsNodes().isNotEmpty()) taps("Harbour walk")
    }, sheet(link, everybody))

    @Test
    fun `what comes along`() {
        val text = SharedWords(null, listOf("The walk begins at the old crane at ten.\nWhoever comes by train takes the exit to the harbour and goes along the water until the second bridge, where the first sign stands."))
        looks("56-text", content = sheet(open(words = text), everybody))
        looks("56-files", content = sheet(open(aPhoto, aPhoto, aPdf, SharedFile(false, SharedFile.State.Coming)), everybody))
        looks("56-coming", content = sheet(open(SharedFile(true, SharedFile.State.Coming), stands = Stands.WaitsForFiles), everybody))
        looks("56-photo-and-link", content = sheet(open(aPhoto, words = SharedWords(null, listOf("Look at this!", "https://harbour.example/tides"))), everybody))
        val moving = SharedFile(true, SharedFile.State.There(file("wave.gif", "image/gif", 900_000), onlyFirstPicture = true))
        looks("56-first-picture", content = sheet(open(moving), everybody))
    }

    @Test
    fun `what can't come along`() {
        looks("56-too-large", content = sheet(open(aPhoto, not(false, NotThere.Phone(Trouble.TooLarge))), everybody))
        looks("56-unreadable", Display.all, content = sheet(open(aPhoto, not(true, NotThere.TooSlow), not(false, NotThere.Phone(Trouble.Gone))), everybody))
        looks("56-says-place", content = sheet(open(not(true, NotThere.Phone(Trouble.SaysPlace))), everybody))
        looks("56-full", content = sheet(open(not(true, NotThere.Phone(Trouble.NoSpace))), everybody))
        looks("56-too-long", content = sheet(open(words = SharedWords(null, listOf("The tide comes in. ".repeat(6_000)))), everybody))
    }

    @Test
    fun `before there is something to choose`() {
        looks("56-reading", content = sheet(ShareState(NUMBER, Stands.Reading, null, emptyList(), null, null), null))
        looks("56-no-list-yet", content = sheet(photo, null))
    }

    @Test
    fun `to nobody`() {
        looks("56-nobody", content = sheet(photo, ShareFacts(emptyList(), emptyList(), null)))
        looks("56-one-computer", content = sheet(link, ShareFacts(listOf(juniper.copy(computer = null)), listOf(walk.copy(computer = null, title = null)), null)))
        looks("56-no-match", before = {
            stands()
            onNode(hasSetTextAction() and hasText("Search")).performTextInput("Tally")
        }, content = sheet(photo, ShareFacts(emptyList(), emptyList(), null)))
        looks("56-refused", content = sheet(open(aPhoto, refused = End.Refused(Refused.StorageFull)), everybody))
        looks("56-storing", content = sheet(open(aPhoto, stands = Stands.Storing, target = juniper.fonso), everybody))
    }

    private val crew = everybody.copy(fonsos = List(10) { fonso("Fonso ${it + 1}", studio) })

    @Test
    fun `at most eight`() = looks("56-eight", before = {
        stands()
        for (one in 1..8) {
            onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Fonso $one"))
            taps("Fonso $one")
        }
    }, content = sheet(link, crew))

    @Test
    fun `there can't be a share`() {
        looks("56-set-up", Display.all, content = sheet(open(stands = Stands.NotSetUp), null))
        looks("56-empty", content = sheet(open(stands = Stands.Empty), everybody))
        looks("56-too-many-photos", content = sheet(open(stands = Stands.TooMany(arePhotos = true)), everybody))
        looks("56-too-many", content = sheet(open(stands = Stands.TooMany(arePhotos = false)), everybody))
    }

    private fun after(vararg to: Pair<ShareTo, Became>): @Composable () -> Unit = afterwards(became(*to))

    /** The same sheet from the choice to its end, because the names come from what was chosen. */
    private fun afterwards(page: ShareFacts): @Composable () -> Unit = {
        var isSent by remember { mutableStateOf(false) }
        Behind { ShareScreen(if (isSent) sent.copy(words = photo.words) else link, if (isSent) page else everybody) { if (it is OnShare.Sends) isSent = true } }
    }

    private fun AndroidComposeUiTest<*>.sendsTo(vararg names: String) {
        stands()
        for (name in names) {
            onNode(hasScrollToNodeAction()).performScrollToNode(hasText(name))
            taps(name)
        }
        taps("Send")
        waitForIdle()
    }

    @Test
    fun `sent to one`() {
        looks("58-sent", Display.all, { sendsTo("Juniper") }, after(toJuniper to Became.Sent))
        looks("59-later", Display.all, { sendsTo("Moss") }, after(toMoss to Became.Later(studio)))
        looks("58-sending", before = { sendsTo("Juniper") }, content = after(toJuniper to Became.Sending))
        looks("58-room", before = { sendsTo("Harbour walk") }, content = after(toWalk to Became.Sent))
        looks("59-somewhere", before = { sendsTo("Moss") }, content = after(toMoss to Became.Later(null)))
        looks("59-refused", Display.all, { sendsTo("Wren") }, after(toWren to refusedChat))
        looks("59-refused-room", before = { sendsTo("Harbour walk") }, content = after(toWalk to endedRoom))
        looks("59-maybe", before = { sendsTo("Wren") }, content = after(toWren to Became.MayHaveArrived))
        looks("59-gone", before = { sendsTo("Wren") }, content = after(toWren to Became.Gone))
        looks("58-not-known-yet", before = { sendsTo("Juniper") }, content = afterwards(everybody))
        looks("58-by-another-version", content = sheet(sent, became()))
        looks("58-nobody-knows-whom", content = sheet(sent, became(toJuniper to Became.Sent)))
    }

    @Test
    fun `sent to several`() {
        looks("60-several", Display.all, { sendsTo("Juniper", "Moss", "Wren") }, after(toJuniper to Became.Sent, toMoss to Became.Later(studio), toWren to refusedChat))
        looks("60-several-under-way", before = { sendsTo("Juniper", "Moss", "Wren", "Harbour walk") }, content = after(
            toJuniper to Became.Sending, toMoss to Became.Later(null), toWren to Became.MayHaveArrived, toWalk to endedRoom,
        ))
    }

    @Test
    fun `nobody is told to send it again in a room that has closed`() = screen(after(toWalk to endedRoom)) {
        sendsTo("Harbour walk")
        onNodeWithText("What wasn’t sent is in the room.", substring = true).assertExists()
        onNodeWithText("send it again there", substring = true).assertDoesNotExist()
    }

    @Test
    fun `it says once where a refused message is, and only then`() {
        val no = refusedChat
        fun said(vararg to: Pair<ShareTo, Became>): List<String> {
            val found = ArrayList<String>()
            screen(sheet(sent, became(*to))) {
                stands()
                for (place in listOf("chat", "room")) repeat(onAllNodes(hasText("What wasn’t sent is in the $place.", substring = true)).fetchSemanticsNodes().size) { found += place }
            }
            return found
        }
        assertEquals(listOf("chat"), said(toWren to no))
        assertEquals(listOf("room"), said(toWalk to endedRoom))
        assertEquals(listOf("chat"), said(toJuniper to no, toWren to no, toWalk to endedRoom))
        assertEquals(listOf("room"), said(toJuniper to Became.Sent, toWalk to endedRoom))
        for (other in listOf(Became.MayHaveArrived, Became.Gone, Became.Sent, Became.Sending, Became.Later(null))) {
            assertEquals("$other", emptyList<String>(), said(toWren to other))
            assertEquals("$other", emptyList<String>(), said(toWren to other, toMoss to Became.Sent))
        }
    }

    @Test
    fun `each thing to press`() {
        val heard = ArrayList<OnShare>()
        screen(sheet(open(words = SharedWords(null, listOf("Hello")), target = moss.fonso), everybody, heard)) {
            stands()
            onNodeWithContentDescription("Add a note").performTextInput("Look")
            onNode(hasText("Harbour walk")).performTouchInput { click() }
            taps("Send")
            assertEquals("the one of Android's sheet comes first", listOf(OnShare.Sends("Look", listOf(toMoss, toWalk))), heard)
            taps("Moss")
            taps("Juniper")
            taps("Send")
            assertEquals(OnShare.Sends("Look", listOf(toWalk, toJuniper)), heard.last())
            onNode(hasSetTextAction() and hasText("Search")).performTextInput("wr")
            waitForIdle()
            assertEquals(OnShare.Searches("wr"), heard.last())
        }
        heard.clear()
        screen(sheet(open(not(true, NotThere.TooSlow)), everybody, heard)) {
            stands()
            taps("Try again")
            onNodeWithContentDescription("Cancel").performTouchInput { click() }
            assertEquals(listOf(OnShare.TriesAgain, OnShare.Closes), heard)
        }
        heard.clear()
        screen(sheet(open(stands = Stands.NotSetUp), null, heard)) {
            stands()
            taps("Open Alfonso")
            assertEquals(listOf<OnShare>(OnShare.OpensApp), heard)
        }
        heard.clear()
        screen(sheet(sent, became(toWren to refusedChat), heard)) {
            stands()
            taps("Done")
            assertEquals(listOf<OnShare>(OnShare.Closes), heard)
        }
    }

    @Test
    fun `a room can't be chosen for a photo, and nothing goes without somebody`() {
        val heard = ArrayList<OnShare>()
        screen(sheet(photo, everybody, heard)) {
            stands()
            onNode(hasText("Harbour walk")).assertIsNotEnabled()
            onNode(hasText("Send")).assertIsNotEnabled()
            taps("Harbour walk")
            taps("Send")
            assertEquals(emptyList<OnShare>(), heard)
        }
    }

    @Test
    fun `whoever was chosen stays in sight while somebody else is searched for`() {
        var page by mutableStateOf(everybody)
        val heard = ArrayList<OnShare>()
        screen({ ShareScreen(link, page) { heard += it } }) {
            stands()
            taps("Moss")
            page = ShareFacts(listOf(wren), emptyList(), null)
            waitForIdle()
            onNode(hasText("Moss")).assertExists()
            onNode(hasText("Juniper")).assertDoesNotExist()
            taps("Send")
            assertEquals(listOf<OnShare>(OnShare.Sends("", listOf(toMoss))), heard)
        }
    }

    @Test
    fun `a note isn't thrown away without a question, also when it's out of sight`() {
        val heard = ArrayList<OnShare>()
        screen(sheet(link, crew, heard)) {
            stands()
            onNodeWithContentDescription("Add a note").performTextInput("Look")
            onNode(hasScrollToNodeAction()).performTouchInput { swipeUp() }
            stands()
            onNodeWithContentDescription("Cancel").performTouchInput { click() }
            stands()
            assertEquals(emptyList<OnShare>(), heard)
            taps("Keep editing")
            onNodeWithContentDescription("Cancel").performTouchInput { click() }
            stands()
            taps("Discard")
            assertEquals(listOf<OnShare>(OnShare.Closes), heard)
        }
    }

    @Test
    fun `leaving share with only a recipient chosen does not ask`() {
        val heard = ArrayList<OnShare>()
        screen(sheet(link, crew, heard)) {
            stands()
            taps("Fonso 1")
            onNodeWithContentDescription("Cancel").performTouchInput { click() }
            stands()
            onNodeWithText("Discard your changes?").assertDoesNotExist()
            assertEquals(listOf<OnShare>(OnShare.Closes), heard)
        }
    }

    @Test
    fun `it closes by itself only when nothing has gone wrong`() {
        fun closes(vararg to: Pair<ShareTo, Became>): Boolean {
            val heard = ArrayList<OnShare>()
            var share by mutableStateOf(open(aPhoto, stands = Stands.Storing))
            screen({ ShareScreen(share, became(*to)) { heard += it } }) {
                // Otherwise the test lets the time run by itself until nothing is left to wait for.
                mainClock.autoAdvance = false
                share = sent
                waitForIdle()
                mainClock.advanceTimeBy(3_400)
                waitForIdle()
                assertEquals("there's time to read it", emptyList<OnShare>(), heard)
                mainClock.advanceTimeBy(200)
                waitForIdle()
            }
            return heard.isNotEmpty()
        }
        assertEquals(true, closes(toJuniper to Became.Sent, toMoss to Became.Later(studio)))
        for (one in listOf(refusedChat, Became.MayHaveArrived, Became.Gone, Became.Sending)) assertEquals("$one", false, closes(toJuniper to Became.Sent, toWren to one))
    }

    @Test
    fun `nothing closes it while it's being written down`() {
        val heard = ArrayList<OnShare>()
        screen(sheet(open(aPhoto, stands = Stands.Storing), everybody, heard)) {
            stands()
            onNodeWithContentDescription("Cancel").performTouchInput { click() }
            onAllNodes(isRoot())[0].performTouchInput { click(Offset(center.x, 20f)) }
            stands()
            assertEquals(emptyList<OnShare>(), heard)
        }
    }

    @Test
    fun `it comes back as it was after Android has ended the app`() {
        val before = Choosing("Look", "wr", emptyList())
        listOf(juniper.target(), moss.target().copy(computer = ComputerName("studio", "4f1a")), walk.target(), Target(toWren, null, Face(null, Rgb(0x336699)), null)).forEach(before::turns)
        val written = with(Choosing.Saver) { SaverScope { true }.save(before) }
        val after = Choosing.Saver.restore(checkNotNull(written))!!
        assertEquals(listOf(before.note, before.query, before.chosen, before.hasBegun), listOf(after.note, after.query, after.chosen, after.hasBegun))
    }
}
