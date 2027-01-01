package io.cortexkit.alfonso.approvals

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onNodeWithContentDescription
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class RequestNameTest : AllowingTest() {
    @Test fun `a saved key request shows the signed facts without a second name`() {
        val page = secrets()
        val content = @androidx.compose.runtime.Composable { ApprovalScreen(page, null, juniperFace, Means.Fingerprint, { null }, {}, {}, fixtureWords(page)) }
        looks("approval-request-name", Display.all + Display.LargeDark, before = { draw() }, content = content)
        screen(content, Display.Long) {
            draw()
            onNodeWithContentDescription("tide-table").assertIsDisplayed()
            onAllNodesWithText("The request calls itself", substring = true).assertCountEquals(0)
        }
    }
}
