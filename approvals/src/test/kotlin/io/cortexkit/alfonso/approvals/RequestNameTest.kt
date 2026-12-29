package io.cortexkit.alfonso.approvals

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import io.cortexkit.alfonso.bridge.approval.At as CardAt
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class RequestNameTest : AllowingTest() {
    @Test fun `the request name stays below the signed facts`() {
        val original = secrets()
        val page = original.copy(requestCallsItself = CardText("Harbour", CardAt.Piece))
        val note = "The request calls itself “Harbour”."
        val content = @androidx.compose.runtime.Composable { ApprovalScreen(page, null, juniperFace, Means.Fingerprint, { null }, {}, {}, fixtureWords(page)) }
        looks("approval-request-name", Display.all + Display.LargeDark, before = {
            onNode(hasScrollToIndexAction()).performScrollToNode(hasText(note))
            onNodeWithText(note).assertIsDisplayed()
        }, content = content)
        screen(content, Display.Long) {
            val name = onNodeWithText(note).assertIsDisplayed().fetchSemanticsNode().boundsInRoot
            val secret = onNodeWithContentDescription("tide-table").assertIsDisplayed().fetchSemanticsNode().boundsInRoot
            assertTrue(name.top > secret.bottom)
        }
    }
}
