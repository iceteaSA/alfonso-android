package io.cortexkit.alfonso.approvals

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ApprovalPage
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Before
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

/** The app has the permission to hide the windows of others over its own in its manifest, and the app of these tests doesn't. */
abstract class AllowingTest : ScreenTest() {
    @Before
    fun mayHideOtherWindows() = shadowOf(RuntimeEnvironment.getApplication()).grantPermissions("android.permission.HIDE_OVERLAY_WINDOWS")

    protected val pictureLanguage = System.getProperty("alfonso.language").orEmpty()

    /** A translated picture first draws English to compare the layout, so the card must follow the phone's locale. */
    @Composable
    protected fun pictureCard(open: (String) -> ApprovalPage): ApprovalPage {
        val language = if (pictureLanguage.isEmpty()) "" else LocalConfiguration.current.locales[0].toLanguageTag()
        return remember(language) { open(language) }
    }

    /** Presses the button that stands in the place of the yes until everything that it allows was seen. */
    @OptIn(ExperimentalTestApi::class)
    protected fun AndroidComposeUiTest<ComponentActivity>.scrollsToAllow() {
        val label = checkNotNull(activity).getString(R.string.text_scroll)
        var presses = 0
        while (onAllNodesWithText(label).fetchSemanticsNodes().isNotEmpty() && presses < 40) {
            onNodeWithText(label).performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            draw()
            waitForIdle()
            presses++
        }
        assertEquals("it needs scrolling", true, presses in 1..39)
    }
}
