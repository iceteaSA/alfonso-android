package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.style.ResolvedTextDirection
import io.cortexkit.alfonso.bridge.ApprovalPage
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.Tap
import io.cortexkit.alfonso.bridge.approval.Version
import io.cortexkit.alfonso.bridge.approvalwords.LeftOut
import io.cortexkit.alfonso.bridge.approvalwords.Shown
import io.cortexkit.alfonso.bridge.pageOfRecordedCard
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class FolderChoiceTest : AllowingTest() {
    private val cards by lazy {
        val roots = System.getProperty("alfonso.cards")!!.split(File.pathSeparator)
        val file = roots.map { File(it, "folder-choice-v1/cards.json") }.first { it.isFile }
        JSONObject(file.readText())
    }

    private fun recorded(name: String) = cards.getJSONObject(name).getJSONObject("get").getJSONObject("reply").getJSONObject("result")

    private fun open(card: JSONObject, folder: String? = null, language: String = "en") = checkNotNull(pageOfRecordedCard(
        card.toString(), "fed-computer:${"1".repeat(32)}", card.getLong("createdAtMs") + 1_000, steady, folderChoice = true, folder = folder,
        language = language,
    ))

    private fun isFolder(path: String) = SemanticsMatcher("folder $path") { node ->
        SemanticsProperties.ContentDescription in node.config && node.config[SemanticsProperties.ContentDescription].any { it == path || it.startsWith("$path, ") }
    }

    @Composable
    private fun Show(card: ApprovalPage, page: Page = card.page, words: Shown = card.words, send: (OnApproval) -> Unit = {}) =
        ApprovalScreen(page, card.text, card.face, Means.Fingerprint, { null }, send, {}, words)

    @Composable
    private fun Picture(card: JSONObject, folder: String? = null) = Show(pictureCard { open(card, folder, it) })

    @Test
    fun everyRecordedFolderHasItsOwnSelectionAndConfirmation() {
        for ((filename, size) in listOf("phone-with" to 6, "windows-drive" to 2, "windows-share" to 2, "rtl-folder" to 2)) {
            checkFolderAnswers(recorded(filename), size)
        }
    }

    private fun checkFolderAnswers(card: JSONObject, size: Int) {
        val options = card.getJSONArray("options")
        val offered = (0 until options.length()).map(options::getJSONObject).filter { it.has("folder") }
        assertEquals(size, offered.size)
        assertEquals("allow_scope", open(card).words.folderChoice?.option)
        for (one in offered) {
            val id = one.getString("id")
            val folder = one.getString("folder")
            var showing by mutableStateOf(open(card))
            val heard = mutableListOf<OnApproval>()
            screen({ Show(showing) { heard += it } }, Display.Long) {
                draw()
                val part = onNode(isFolder(folder))
                val before = showing.page.version
                assertEquals(Role.RadioButton, part.fetchSemanticsNode().config[SemanticsProperties.Role])
                assertEquals(id == "allow_scope", part.fetchSemanticsNode().config[SemanticsProperties.Selected])
                part.performClick()
                assertEquals(listOf<OnApproval>(OnApproval.ChooseFolder(before, id)), heard)
                showing = open(card, id)
                waitForIdle()
                assertTrue(part.fetchSemanticsNode().config[SemanticsProperties.Selected])
                onNodeWithText("Always allow in", substring = true).performClick()
                onNodeWithText("Allow once").performClick()
                onNode(hasText("Don't allow") or hasText("Don’t allow")).performClick()
                assertEquals(listOf(id, "allow_once", "deny").map { OnApproval.Tap(Tap(showing.page.version, showing.page.choices, it)) }, heard.drop(1))
            }
        }
    }

    @Test
    fun anApprovalWithoutAChoiceKeepsTheOrdinaryButton() {
        val card = open(recorded("phone-without"))
        assertEquals(null, card.words.folderChoice)
        screen({ Show(card) }, Display.Long) {
            draw()
            onNodeWithText("Always allow changes in").assertDoesNotExist()
            onNodeWithText("Always allow changes to everything in", substring = true).assertIsDisplayed()
        }
    }

    @Test
    fun aFingerAlreadyOnTheFolderNamesOnlyTheOldCard() {
        val card = open(recorded("phone-with"))
        var showing by mutableStateOf(card.page)
        val before = showing.version
        val heard = mutableListOf<OnApproval>()
        val path = "/Users/alice/Work/orchard/plans"
        screen({ Show(card, page = showing) { heard += it } }, Display.Long) {
            draw()
            val chip = onNodeWithContentDescription(path)
            chip.performTouchInput { down(center) }
            showing = showing.copy(version = Version(before.number + 1))
            waitForIdle()
            chip.performTouchInput { up() }
            assertEquals(listOf<OnApproval>(OnApproval.ChooseFolder(before, "allow_scope_4")), heard)
        }
    }

    @Test
    fun thePathStaysInOrderAndTheHebrewNameReadsRightToLeft() {
        val card = open(recorded("rtl-folder"))
        screen({ Show(card) }, Display.Long, language = "iw-ldrtl-") {
            draw()
            val path = "/Users/alice/Work/מסמכים"
            val hebrew = onNodeWithContentDescription(path).fetchSemanticsNode()
            val notes = onNodeWithContentDescription("$path/notes,", substring = true).fetchSemanticsNode()
            assertTrue("the folder before notes is at its left", hebrew.boundsInRoot.left < notes.boundsInRoot.left)
            assertEquals(listOf(path), hebrew.config[SemanticsProperties.ContentDescription])
            val name = onNode(hasText("מסמכים") and SemanticsMatcher.keyIsDefined(SemanticsActions.GetTextLayoutResult), useUnmergedTree = true)
            val results = ArrayList<TextLayoutResult>()
            val layout = name.fetchSemanticsNode().config[SemanticsActions.GetTextLayoutResult]
            runOnUiThread { layout.action!!(results) }
            assertEquals("מסמכים", results.single().layoutInput.text.text)
            assertEquals(ResolvedTextDirection.Rtl, results.single().getParagraphDirection(0))
        }
    }

    @Test
    fun allOfTheLongConfirmationNameWraps() {
        val card = open(recorded("phone-with"), "allow_scope_1")
        val label = "Always allow in week-two-inventory-archive"
        screen({ Show(card) }, Display.Large) {
            draw()
            if (onAllNodesWithText("Scroll down to allow").fetchSemanticsNodes().isNotEmpty()) scrollsToAllow()
            val result = ArrayList<TextLayoutResult>()
            val layout = onNode(hasText(label) and SemanticsMatcher.keyIsDefined(SemanticsActions.GetTextLayoutResult), useUnmergedTree = true)
                .fetchSemanticsNode().config[SemanticsActions.GetTextLayoutResult]
            runOnUiThread { layout.action!!(result) }
            val drawn = result.single()
            assertTrue(drawn.lineCount > 1)
            assertEquals(label.length, drawn.getLineEnd(drawn.lineCount - 1))
            assertTrue((0 until drawn.lineCount).none(drawn::isLineEllipsized))
        }
    }

    @Test
    fun unnamedValuesAreDrawnWholeAndInvisibleSignsAreVisible() {
        val card = open(recorded("phone-without"))
        val command = "printf 'sound\u202Efile'\n  printf done"
        val path = "/home/example/one\u200Btwo/file.txt"
        val pattern = "/home/example/orchard/**\u0007"
        val words = card.words.copy(leftOut = LeftOut(heading = null, command, listOf(path), pattern))
        screen({ Show(card, words = words) }, Display.Long) {
            draw()
            onNodeWithContentDescription("printf 'sound�file'\n  printf done").assertExists()
            onNodeWithContentDescription("/home/example/one�two/file.txt").assertExists()
            onNodeWithContentDescription("/home/example/orchard/**�").assertExists()
        }
    }

    /** The question has only the short name of the file, and what stands beside that is missing on this one. */
    private val namedTooBriefly get() = JSONObject(recorded("phone-without").toString()).put("facts", JSONArray())

    /** No text of the card says anything of the second folder. */
    private val notNamed get() = JSONObject(recorded("phone-without").toString()).also { it.getJSONArray("paths").put("/Users/alice/Music/week-two-inventory-archive/orchard.txt") }

    /** Without words, a lone path below the question explained nothing. The heading comes right before the paths, and it's one also for a screen reader. */
    @Test
    fun whatNoTextOfTheCardNamesHasAHeading() {
        for ((card, heading, path) in listOf(
            Triple(namedTooBriefly, "This request covers", "/Users/alice/Work/orchard/plans/2027/may/week-two-inventory-archive/inventory.txt"),
            Triple(notNamed, "This request also covers", "/Users/alice/Music/week-two-inventory-archive/orchard.txt"),
        )) {
            val says = lookAt(listOf(open(card)), { "left out" }) { Show(it) }.single().says.lines().filterNot { it.startsWith("    ") }
            val at = says.indexOfFirst { it.startsWith("heading “$heading, ") }
            assertTrue(says.joinToString("\n"), at > 0)
            assertTrue(says.joinToString("\n"), says[at - 1].startsWith("text “If you don’t answer"))
            assertTrue(says.joinToString("\n"), says[at + 1].startsWith("text “$path”"))
        }
        val says = lookAt(listOf(open(recorded("phone-without"))), { "nothing left out" }) { Show(it) }.single().says
        assertTrue(says, "This request" !in says)
    }

    @Test
    fun picturesOfWhatIsLeftOut() {
        val sizes = listOf(Display.Light, Display.Small, Display.Large)
        looks("left-out-covers", sizes, before = { draw() }) { Picture(namedTooBriefly) }
        looks("left-out-also-covers", sizes, before = { draw() }) { Picture(notNamed) }
    }

    @Test
    fun picturesOfFolderChoice() {
        val card = recorded("phone-with")
        looks("folder-suggested", listOf(Display.Light, Display.Small), before = { draw() }) { Picture(card) }
        looksAfterScroll("folder-suggested-end", Display.Small, scroll = { draw(); scrollsToAllow() }) { Picture(card) }
        looks("folder-narrower", before = { draw() }) { Picture(card, "allow_scope_4") }
        looks("folder-narrowest", before = { draw() }) { Picture(card, "allow_scope_1") }
        looksAfterScroll("folder-narrowest", Display.Large, scroll = {
            draw()
            val label = checkNotNull(activity).getString(io.cortexkit.alfonso.words.R.string.text_scroll)
            if (onAllNodesWithText(label).fetchSemanticsNodes().isNotEmpty()) scrollsToAllow()
        }) { Picture(card, "allow_scope_1") }
        looks("folder-windows", before = { draw() }) { Picture(recorded("windows-drive")) }
        looks("folder-hebrew", before = { draw() }) { Picture(recorded("rtl-folder"), "allow_scope_2") }
    }
}
