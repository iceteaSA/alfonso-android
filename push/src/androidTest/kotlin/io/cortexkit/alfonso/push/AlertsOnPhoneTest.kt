package io.cortexkit.alfonso.push

import android.app.Notification
import android.app.NotificationManager
import android.os.Build
import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.bridge.alerts.Show
import io.cortexkit.alfonso.bridge.alerts.Target
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/**
 * What only a real Android can say about alerts: what it makes of a notification, of a tap and of many at once. The alerts are
 * really sealed, and opened with keys from alerts.db. How a message gets in while the app is dead, only `scripts/alerts-on-phone.py` can try.
 *
 * It needs a build with `-Palfonso.hooks=true`.
 */
@RunWith(AndroidJUnit4::class)
class AlertsOnPhoneTest {
    private val tapPhase get() = InstrumentationRegistry.getArguments().getString("alfonsoTapPhase")

    @Before
    fun begin() {
        allow()
        seeEverything()
        if (tapPhase == "after") return
        warmUp
        clearAll()
        prepareAlerts()
        StartPage.opened.clear()
        app.alerts.isSeen = { false }
    }

    @After
    fun end() = clearAll()

    /** The first core after an installation deletes alerts.db. So one has to have run before a test puts keys into it. */
    private val warmUp by lazy {
        openPage()
        waitUntil("the core") { app.core.pages.home.value != null }
        leavePage()
    }

    private fun show(tag: String, text: String = "Which one?", face: String? = null, endsAt: Long? = null, quiet: Boolean = false) =
        app.alerts.show(Show(tag, Group.Asks, "Mila", text, "A decision needs you", face, null, Target.Chat(FonsoId("m")), endsAt, quiet), 0)

    @Test
    fun theThreeGroups() {
        app.alerts.arrived(question("a"))
        val manager = app.getSystemService(NotificationManager::class.java)
        val groups = manager.notificationChannels.associate { it.id to (it.importance to it.canShowBadge()) }
        val expected = mapOf(
            "asks" to (NotificationManager.IMPORTANCE_HIGH to false),
            "approvals" to (NotificationManager.IMPORTANCE_HIGH to false),
            "notices" to (NotificationManager.IMPORTANCE_DEFAULT to false),
        )
        assertEquals(expected, groups.filterKeys { it in expected })
        assertEquals("asks", one("a").notification.channelId)
    }

    @Test
    fun whatANotificationSaysAndCarries() {
        app.alerts.arrived(question("a"))
        val shown = one("a").notification
        val extras = shown.extras
        assertEquals("Mila", extras.getString(Notification.EXTRA_TITLE))
        assertEquals("Which one?", extras.getCharSequence(Notification.EXTRA_BIG_TEXT).toString())
        assertEquals(Notification.VISIBILITY_PRIVATE, shown.visibility)
        val public = shown.publicVersion.extras
        assertEquals("Alfonso", public.getString(Notification.EXTRA_TITLE))
        assertEquals("A decision needs you", public.getCharSequence(Notification.EXTRA_TEXT).toString())
        assertTrue("nothing is answered from it", shown.actions.isNullOrEmpty())
        assertNotNull(shown.contentIntent)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) assertTrue("no other app can change it", shown.contentIntent.isImmutable)
        assertEquals(32, showing().single().notification.extras.getString("io.cortexkit.alfonso.ticket")?.length)
    }

    @Test
    fun aQuietOneIsThereWithoutASound() {
        show("a", quiet = true)
        assertEquals(Notification.GROUP_ALERT_SUMMARY, one("a").notification.groupAlertBehavior)
        show("b")
        assertEquals(Notification.GROUP_ALERT_ALL, one("b").notification.groupAlertBehavior)
        assertEquals("the same group for both", 1, showing().map { it.notification.channelId }.distinct().size)
    }

    @Test
    fun aFace() {
        val edge = 48
        val folder = File(app.cacheDir, "pictures").apply { mkdirs() }
        val head = ByteBuffer.allocate(8).order(ByteOrder.LITTLE_ENDIAN).put("FACE".toByteArray()).putInt(edge).array()
        File(folder, "good").writeBytes(head + ByteArray(4 * edge * edge) { -1 })
        File(folder, "cut").writeBytes(head + ByteArray(40))
        show("a", face = "good")
        assertNotNull(one("a").notification.getLargeIcon())
        for (bad in listOf("cut", "none", "../pictures/good")) {
            show(bad, face = bad)
            assertNull(bad, one(bad).notification.getLargeIcon())
        }
    }

    @Test
    fun anEndByTime() {
        val began = SystemClock.elapsedRealtime()
        show("ends", endsAt = System.currentTimeMillis() + 3_000)
        show("stays")
        one("ends")
        waitUntil("it goes by itself") { showing().map { it.tag } == listOf("stays") }
        assertTrue(SystemClock.elapsedRealtime() - began >= 2_500)
    }

    @Test
    fun aTapOpensItsPageOnce() {
        app.alerts.arrived(question("a"))
        tapNotification("Which one?")
        waitUntil("the page of the question") { StartPage.opened.isNotEmpty() }
        val target = StartPage.opened.single() as Target.Question
        assertEquals("a", target.id.text)
        waitUntil("the notification is gone") { showing().isEmpty() }
        // Android gives the same intent once more when it makes the page anew.
        instrumentation.runOnMainSync { app.alerts.tapped(StartPage.last) }
        nothingMoreOpens()
        leavePage()
    }

    @Test
    fun aTapSurvivesTheEndOfTheProcessBeforeItsPageOpens() {
        val saved = File(app.cacheDir, "unfinished-alert-tap")
        when (tapPhase) {
            "before" -> {
                // At once: the core soon names the computer's own keys, and from then on nothing opens that this one has sealed.
                app.alerts.arrived(question("unfinished", at = System.currentTimeMillis()))
                val alert = one("unfinished").notification
                openPage()
                instrumentation.runOnMainSync { app.alerts.open = null }
                val ticket = checkNotNull(alert.extras.getString(TICKET))
                openPage("--es $TICKET $ticket")
                val idle = CountDownLatch(1)
                app.alerts.standing { _, _ -> idle.countDown() }
                assertTrue("the alert worker finished looking up the tap", idle.await(10, TimeUnit.SECONDS))
                assertTrue("navigation has not opened yet", StartPage.opened.isEmpty())
                saved.writeText(ticket)
            }
            "after" -> {
                val ticket = saved.readText()
                saved.delete()
                openPage("--es $TICKET $ticket")
                waitUntil("the page of the tap that did not open before restart") {
                    StartPage.opened.any { (it as? Target.Question)?.id?.text == "unfinished" }
                }
                leavePage()
            }
            else -> assumeTrue("run the before and after phases separately", false)
        }
    }

    @Test
    fun anOldTicketOpensNothing() {
        app.alerts.arrived(question("a"))
        val old = one("a").notification.extras.getString(TICKET)
        app.alerts.arrived(question("a", "Which one now?", at = 6))
        waitUntil("the second has taken its place") { one("a").notification.extras.getString(TICKET) != old }
        openPage("--es $TICKET $old")
        nothingMoreOpens()
        tapNotification("Which one now?")
        waitUntil("the page of the question") { StartPage.opened.isNotEmpty() }
        leavePage()
    }

    /** Any app can start the start page. */
    @Test
    fun whatAnotherAppPutsIntoAnIntentOpensNothing() {
        val invented = "0123456789abcdef".repeat(2)
        openPage("--es $TICKET $invented --es target question --es io.cortexkit.alfonso.target a -d alfonso://question/a")
        openPage("--ei $TICKET 7 --es askId a")
        openPage("--es $TICKET ${"9".repeat(5_000)}")
        nothingMoreOpens()
        leavePage()
    }

    /** Tickets are looked up one after the other. So once a later one has opened its page, the ones before it have been looked up, too. */
    private fun nothingMoreOpens() {
        val before = StartPage.opened.size
        app.alerts.arrived(question("mark", "Is this the mark?"))
        val mark = one("mark").notification.extras.getString(TICKET)
        openPage("--es $TICKET $mark")
        waitUntil("the mark opens") { StartPage.opened.any { (it as? Target.Question)?.id?.text == "mark" } }
        assertEquals("only the mark has opened: ${StartPage.opened.map { it.javaClass.simpleName }}", before + 1, StartPage.opened.size)
        StartPage.opened.removeAt(StartPage.opened.lastIndex)
        leavePage()
    }

    @Test
    fun whatThePersonHasInFrontOfThemDoesntShow() {
        openPage()
        app.alerts.isSeen = { (it as? Target.Question)?.id?.text == "a" }
        app.alerts.arrived(question("a"))
        app.alerts.arrived(question("b"))
        one("b")
        assertFalse(showing().any { it.tag == "a" })
        leavePage()
        app.alerts.arrived(question("a", at = 6))
        one("a")
    }

    @Test
    fun aHundredAtOnce() {
        repeat(100) { app.alerts.arrived(question("question-$it", "Number $it?")) }
        one("question-99")
        val there = showing().map { it.tag }
        assertTrue("${there.size}", there.size in 15..MOST_SHOWING)
        assertEquals("the newest ones are there", (100 - there.size..99).map { "question-$it" }.toSet(), there.toSet())
    }

    /** Newer versions of Android can show only the app's sign on a locked screen. There, the test can only see that the words are missing. */
    @Test
    fun aLockedScreenThatHidesContent() {
        val before = shell("settings get secure $ALLOWS_WORDS").trim()
        shell("locksettings set-pin 1234")
        try {
            shell("settings put secure $ALLOWS_WORDS 0")
            shell("settings put secure lock_screen_show_notifications 1")
            shell("input keyevent KEYCODE_SLEEP")
            SystemClock.sleep(2_000)
            app.alerts.arrived(question("a", "Which secret one?"))
            one("a")
            shell("input keyevent KEYCODE_WAKEUP")
            if (Build.VERSION.SDK_INT < 36) waitUntil("the fixed text") { isOnScreen("A decision needs you") } else SystemClock.sleep(3_000)
            assertFalse(isOnScreen("Which secret one?"))
            assertFalse(isOnScreen("Mila"))
        } finally {
            shell("locksettings clear --old 1234")
            if (before == "null") shell("settings delete secure $ALLOWS_WORDS") else shell("settings put secure $ALLOWS_WORDS $before")
            shell("input keyevent KEYCODE_WAKEUP")
            shell("wm dismiss-keyguard")
        }
    }

    private companion object {
        const val TICKET = "io.cortexkit.alfonso.ticket"
        const val ALLOWS_WORDS = "lock_screen_allow_private_notifications"
    }
}
