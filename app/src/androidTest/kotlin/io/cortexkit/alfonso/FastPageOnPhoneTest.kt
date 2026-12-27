package io.cortexkit.alfonso

import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.lifecycle.Lifecycle
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.bridge.ChatPage
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.chat.Finding
import io.cortexkit.alfonso.bridge.chat.Level
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.navigation.Destination
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class FastPageOnPhoneTest {
    @get:Rule val phone = createAndroidComposeRule<MainActivity>()

    @Test
    fun typingReachesTheSearchThatOpenedBeforeTheScreenWasComposed() {
        val app = phone.activity.application as AlfonsoApplication
        val (fonso, chat) = openChat(app, "Juniper")

        phone.activityRule.scenario.moveToState(Lifecycle.State.CREATED)
        phone.runOnUiThread { app.screens.navigator.open(Destination.SearchInChat(fonso, chat.number)) }
        phone.waitUntil(30_000) { app.core.pages.search.value != null }
        val search = app.core.pages.search.value!!
        assertEquals(Finding.Nothing, search.news.state)
        phone.activityRule.scenario.moveToState(Lifecycle.State.RESUMED)

        phone.onNode(hasSetTextAction()).performTextInput("Porto")
        phone.waitUntil(10_000) {
            app.core.pages.search.value?.let { it.number == search.number && it.news.state != Finding.Nothing } == true
        }
    }

    @Test
    fun theSheetShowsAStepThatCameBeforeItWasComposed() {
        val app = phone.activity.application as AlfonsoApplication
        val (fonso, _) = openChat(app, "Cedar")
        val rows = app.core.pages.chat
        // While the window is laid out, the chat can be opened once more. What was said to the page before is lost then.
        var asked: Long? = null
        phone.waitUntil("the chat shows everything", 30_000) {
            val now = rows.value
            if (now != null && now.number != asked && now.batch.facts.level != Level.Everything) {
                asked = now.number
                app.core.command(Kind.OnPage(now.number, PageInput.Chat(OnChat.Shows(Level.Everything))))
            }
            now?.batch?.facts?.level == Level.Everything
        }
        phone.waitUntil("the chat has steps", 30_000) { rows.value?.rows?.any { it.says is Says.Stretch || it.says is Says.Call } == true }
        val chat = rows.value!!
        rows.value!!.rows.filter { it.says is Says.Stretch }.forEach {
            app.core.command(Kind.OnPage(chat.number, PageInput.Chat(OnChat.Folds(it.key, true))))
        }
        fun call() = rows.value?.rows?.firstNotNullOfOrNull { (it.says as? Says.Call)?.call?.call }
        phone.waitUntil("a step is unfolded", 30_000) { call() != null }
        val id = checkNotNull(call())

        phone.activityRule.scenario.moveToState(Lifecycle.State.CREATED)
        phone.runOnUiThread { app.screens.navigator.open(Destination.Step(fonso, chat.number, id)) }
        phone.waitUntil(30_000) { app.core.pages.step.value?.news?.step?.call == id }
        phone.activityRule.scenario.moveToState(Lifecycle.State.RESUMED)

        // The arrows are there only while the sheet shows its step.
        val arrow = phone.onNodeWithContentDescription("Next call")
        arrow.assertExists()
        assertTrue("the first call of this chat has others behind it", app.core.pages.step.value!!.news.step.hasNext)
        arrow.performClick()
        phone.waitUntil(30_000) { app.core.pages.step.value?.news?.step?.call != id }
        phone.waitForIdle()
        arrow.assertExists()
    }

    private fun openChat(app: AlfonsoApplication, name: String): Pair<FonsoId, ChatPage> {
        // Without a screen lock, or on Android 10 a fingerprint, the page that asks for one covers the app until it is put off.
        phone.runOnUiThread { app.screens.putOff.add(Question.Approvals) }
        // Only the demo has chats, and only an app without an account offers it.
        phone.waitUntil(30_000) { app.core.pages.app.value?.facts?.let { it.offersDemo || it.stage == Stage.Ready } == true }
        assumeTrue("needs a build with -Palfonso.world=none", app.core.isDemo.value || app.core.beginDemo())
        phone.waitUntil(30_000) { app.core.isDemo.value && app.core.pages.home.value?.rows?.any { it.name == name } == true }
        val fonso = app.core.pages.home.value!!.rows.first { it.name == name }.fonso
        phone.runOnIdle { app.screens.picksAtDesk(fonso) }
        phone.waitUntil(30_000) { app.core.pages.chat.value?.let { app.screens.chats.isOf(it, fonso) } == true }
        return fonso to app.core.pages.chat.value!!
    }
}
