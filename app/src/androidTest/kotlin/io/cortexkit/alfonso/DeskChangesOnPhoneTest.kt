package io.cortexkit.alfonso

import android.view.KeyEvent
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.features.MakeupPage
import io.cortexkit.alfonso.bridge.features.Whom
import io.cortexkit.alfonso.bridge.makeup.Bar
import io.cortexkit.alfonso.bridge.makeup.Frame
import io.cortexkit.alfonso.bridge.makeup.Place
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.navigation.Destination
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import io.cortexkit.alfonso.bridge.makeup.Page as MakeupRows

@RunWith(AndroidJUnit4::class)
class DeskChangesOnPhoneTest {
    // The older rule of the same name composes on whichever thread has just changed something, and here the core has one of its own.
    @get:Rule val phone = createAndroidComposeRule<MainActivity>()

    @Test
    fun allFonsosShortcutAsksBeforeDiscardingAConfigurationEdit() {
        val app = phone.activity.application as AlfonsoApplication
        // Without a screen lock, or on Android 10 a fingerprint, the page that asks for one covers the app until it is put off.
        phone.runOnUiThread { app.screens.putOff.add(Question.Approvals) }
        phone.waitUntil(30_000) { app.core.pages.home.value?.rows?.isNotEmpty() == true }
        val row = app.core.pages.home.value!!.rows.first()
        val place = Destination.MadeOf(row.fonso, Tab.Tools)
        phone.runOnIdle { app.screens.navigator.open(place) }
        phone.waitUntil(10_000) { phone.runOnUiThread { app.screens.open.openingOf(madeOf(place)) != null } }
        phone.waitUntil(30_000) { phone.runOnUiThread { app.core.pages.makeup.value?.let { it.opening == app.screens.open.openingOf(madeOf(place)) && it.page?.frame != null } == true } }
        phone.runOnIdle {
            assumeTrue("needs a window of 720 x 480 dp", phone.activity.deskKeys != null)
            val page = MakeupPage(
                fonso = Whom(row.fonso, row.name, Face(null, null)), persona = null, personaChange = null,
                computer = null, summary = null, frame = Frame(listOf(Tab.Tools), Place.Here, null, null, true),
                rows = MakeupRows(Tab.Tools, emptyList()), tool = null,
                bar = Bar(1, null, emptyList(), true, emptyList(), 0, false, false, true),
                sheet = null, cannotSign = null, running = emptyList(), owners = emptyList(), refused = emptyList(), draft = null,
            )
            val opening = checkNotNull(app.screens.open.openingOf(madeOf(place)))
            app.core.pages.makeup.publishFeature(app.core.pages.app.value!!.core, opening, page)
        }
        phone.onNodeWithText("Save").assertExists()

        phone.runOnIdle {
            phone.activity.dispatchKeyEvent(KeyEvent(0L, 0L, KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_0, 0, KeyEvent.META_CTRL_ON))
        }

        assertEquals("the page with the changes stays open", place, app.screens.navigator.where.value.above.lastOrNull())
        phone.onNodeWithText("Keep editing").assertExists()
    }
}
