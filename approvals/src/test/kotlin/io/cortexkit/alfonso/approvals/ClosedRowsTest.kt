package io.cortexkit.alfonso.approvals

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import io.cortexkit.alfonso.bridge.pageOfRecordedCard
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import java.io.File
import org.json.JSONObject
import org.junit.Test

/** Hundreds of lines of an automation's program would push the answers out of sight, so a row opens it. */
@OptIn(ExperimentalTestApi::class)
class ClosedRowsTest : AllowingTest() {
    private val card by lazy {
        val roots = System.getProperty("alfonso.cards")!!.split(File.pathSeparator)
        val file = roots.map { File(it, "basal-flow-install-cards-served-v1.2/agent-update-v2-phone-get.json") }.first { it.isFile }
        JSONObject(file.readText()).getJSONObject("result")
    }

    private fun page(language: String = "en") = checkNotNull(
        pageOfRecordedCard(card.toString(), "fed-computer:${"1".repeat(32)}", card.getLong("createdAtMs") + 1_000, steady, language = language),
    )

    @Test
    fun theProgramAndWhatIsSaidAboveOpenFromClosedRows() {
        val page = page()
        val hash = card.getJSONArray("facts").getJSONObject(0).getString("value")
        val program = card.getJSONObject("source").getString("text")
        screen({ ApprovalScreen(page.page, page.text, page.face, Means.Fingerprint, { null }, {}, {}, page.words) }, Display.Long) {
            draw()
            onNodeWithText("What changed", ignoreCase = true).assertExists()
            for (closed in listOf(hash, program)) onNodeWithText(closed, substring = true).assertDoesNotExist()
            for (row in listOf("Details", "Source (JavaScript)")) onNodeWithText(row).performClick()
            waitForIdle()
            for (open in listOf(hash, program)) onNodeWithText(open, substring = true).assertExists()
            onNodeWithText("Source (JavaScript)").performClick()
            waitForIdle()
            onNodeWithText(program, substring = true).assertDoesNotExist()
            onNodeWithText(hash, substring = true).assertExists()
        }
    }

    @Test
    fun picturesOfClosedRows() {
        looks("automation-update", before = { draw() }) {
            val page = pictureCard(::page)
            ApprovalScreen(page.page, page.text, page.face, Means.Fingerprint, { null }, {}, {}, page.words)
        }
    }
}
