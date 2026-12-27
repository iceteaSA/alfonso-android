package io.cortexkit.alfonso

import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.bridge.features.ShellsPage
import io.cortexkit.alfonso.bridge.features.Taken
import io.cortexkit.alfonso.bridge.features.Whole
import io.cortexkit.alfonso.bridge.shells.Copied
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class ClipboardOnPhoneTest {
    @get:Rule val phone = createAndroidComposeRule<MainActivity>()

    @Test
    fun recreatingDetailsDoesNotCopyTheSameCommandOutputAgain() {
        val app = phone.activity.application as AlfonsoApplication
        // Without a screen lock, or on Android 10 a fingerprint, the page that asks for one covers the app until it is put off.
        phone.runOnUiThread { app.screens.putOff.add(Question.Approvals) }
        phone.waitUntil(30_000) { app.core.pages.home.value?.rows?.isNotEmpty() == true }
        val fonso = app.core.pages.home.value!!.rows.first().fonso
        val shells = shellsOf(fonso)
        phone.runOnIdle { app.screens.navigator.showDetails(fonso) }
        phone.waitUntil(10_000) { phone.runOnUiThread { app.screens.open.openingOf(shells) != null && phone.activity.hasWindowFocus() } }

        phone.waitUntil(30_000) { phone.runOnUiThread { app.core.pages.shells.value?.let { it.opening == app.screens.open.openingOf(shells) } == true } }
        val copied = "Command output"
        val newer = "Copied after the command output"
        val taken = Taken(71, Whole.Copied(Copied.Text(copied, 0)))
        val opening = phone.runOnIdle {
            assumeTrue("needs a window as wide as a phone", phone.activity.deskKeys == null)
            val number = checkNotNull(app.screens.open.openingOf(shells))
            app.core.pages.shells.publishFeature(app.core.pages.app.value!!.core, number, ShellsPage(null, null, null, null, taken))
            number
        }
        phone.waitUntil(10_000) { phone.runOnUiThread { phone.activity.pasted() == copied } }
        phone.runOnIdle { phone.activity.copies(newer) }

        phone.activityRule.scenario.recreate()
        phone.waitUntil(10_000) { phone.runOnUiThread { phone.activity.hasWindowFocus() } }
        phone.runOnIdle {
            assertEquals("Details should still have the same opening", opening, app.screens.open.openingOf(shells))
            assertEquals("Reopening Details replaced the current clipboard", newer, phone.activity.pasted())
        }
    }
}
