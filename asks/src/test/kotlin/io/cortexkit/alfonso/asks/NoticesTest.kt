@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

import androidx.activity.compose.LocalOnBackPressedDispatcherOwner
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasStateDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.SilentComputer
import io.cortexkit.alfonso.bridge.changes.MuteScope
import io.cortexkit.alfonso.bridge.changes.MuteTime
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.NoticesPage
import io.cortexkit.alfonso.bridge.notices.Attachment
import io.cortexkit.alfonso.bridge.notices.CanMute
import io.cortexkit.alfonso.bridge.notices.Does
import io.cortexkit.alfonso.bridge.notices.Full
import io.cortexkit.alfonso.bridge.notices.LeadsTo
import io.cortexkit.alfonso.bridge.notices.MuteKey
import io.cortexkit.alfonso.bridge.notices.Muted
import io.cortexkit.alfonso.bridge.notices.NoticeKey
import io.cortexkit.alfonso.bridge.notices.NoticeKind
import io.cortexkit.alfonso.bridge.notices.Opened
import io.cortexkit.alfonso.bridge.notices.Page
import io.cortexkit.alfonso.bridge.notices.ReadUpTo
import io.cortexkit.alfonso.bridge.notices.Resolved
import io.cortexkit.alfonso.bridge.notices.Row
import io.cortexkit.alfonso.bridge.notices.Told
import io.cortexkit.alfonso.bridge.notices.Who
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import org.junit.Assert.assertEquals
import org.junit.Test
import io.cortexkit.alfonso.ui.Page as PagePart

/** The tab "Notices" of the bell, and what of it stands on the tab "All". */
class NoticesTest : ScreenTest() {
    private fun fonso(name: String) = Who.Fonso(FonsoId(name.lowercase()), name)
    private fun notice(id: Long, who: Who, title: String?, text: String?, ago: Long) = Row(
        NoticeKey(homePc, id), who, title, text, read = null, filedInEnglish = false, isSaid = title == null, isUrgent = false, isUnread = false,
        resolved = null, attachments = emptyList(), updatedAt = NOW - ago,
    )

    private val offer = Attachment("Offer from the printer", LeadsTo.File(homePc, FonsoId("moss"), "offer.pdf"), "application/pdf")
    private val site = Attachment("harbour-print.example", LeadsTo.Web("https://harbour-print.example"), null)
    private val price = notice(1, fonso("Moss"), "The price for the wider sign has arrived.", "148 euros for one, 270 for two. The offer ends on Friday.", 2 * HOUR).copy(isUnread = true, attachments = listOf(offer))
    private val stuck = notice(2, Who.App, "Juniper’s work on the tide table has stopped moving.", "Nothing has changed for 40 minutes.", 3 * HOUR).copy(isUnread = true, isUrgent = true)
    private val said = notice(3, fonso("Juniper"), null, "The handout is with the printer. You can pick it up on Thursday from ten.", 5 * HOUR)
    private val done = notice(4, fonso("Tally"), "The counting page couldn’t be reached.", null, 25 * HOUR).copy(resolved = Resolved("It answers again since 09:12", read = null))
    private val forADay = Muted(MuteKey(homePc, 1), Who.Automation("Morning round", FonsoId("wren")), null, NOW + 20 * HOUR, isEnding = false)

    private val whole = Full(
        price.copy(isUnread = false, attachments = listOf(offer, site)),
        "148 euros for one, 270 for two. The offer ends on Friday.\n\nThe printer needs the sizes by four o’clock today, or the sign comes after the holidays.", NOW - 2 * HOUR,
        CanMute(NoticeKind(null), sender = true),
    )
    private val all = Page(listOf(price, stuck, said, done), listOf(price, stuck), listOf(ReadUpTo(homePc, NOW - 2 * HOUR)), more = false, loading = false, listOf(forADay), emptyList(), empty = false, open = null, told = null)

    private fun bell(page: Page?, unread: Long = 2) = Bell(
        waiting, facts(waiting).copy(notices = unread), null,
        notices = page?.let { NoticesPage(it, listOf("Moss", "Juniper", "Tally", "Wren").map { name -> FaceOf(FonsoId(name.lowercase()), Face("${name.lowercase()}.png", null)) }) },
    )

    @Composable
    private fun Shown(bell: Bell, isAlerted: Boolean = true, does: (OnBell) -> Unit = {}, goes: (ToBell) -> Unit = {}) {
        PagePart(own("Juniper"), {}, own("Back")) {}
        val place = rememberBellPlace()
        if (isAlerted) SideEffect { place.leadsToNotices(1) }
        BellSheet(bell, place, does, goes)
    }

    private fun AndroidComposeUiTest<*>.press(words: String) {
        onNodeWithText(words).performTouchInput { click() }
        waitForIdle()
    }

    /** Whatever has just come takes no tap for half a second. */
    private fun AndroidComposeUiTest<*>.rests() {
        waitForIdle()
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
    }

    private fun AndroidComposeUiTest<*>.to(words: String) {
        onNode(hasScrollToNodeAction() and !hasText("All 6") and !hasText("All 4")).performScrollToNode(hasText(words))
        waitForIdle()
    }

    // ---- Pictures ----

    @Test
    fun notices() = looks("notices", Display.all) { Shown(bell(all)) }

    @Test
    fun `one notice`() = looks("notice", Display.all) { Shown(bell(all.copy(open = Opened.Here(whole)))) }

    @Test
    fun `muting those like it`() = looks("notice-mute", Display.all, before = { rests(); to("Mute notices like this"); press("Mute notices like this") }) { Shown(bell(all.copy(open = Opened.Here(whole)))) }

    @Test
    fun `a sentence, settled and about something that can be named`() = looks("notice-said") {
        val full = Full(said.copy(resolved = Resolved(null, read = null)), said.text, null, CanMute(NoticeKind("the handout"), sender = false))
        Shown(bell(all.copy(open = Opened.Here(full), told = Told.NotMuted)))
    }

    @Test
    fun `what is muted`() = looks("notices-muted", before = { rests(); to("Muted (3)"); press("Muted (3)") }) {
        val muted = listOf(
            forADay, Muted(MuteKey(studio, 1), fonso("Moss"), NoticeKind("stuck work"), null, isEnding = true),
            Muted(MuteKey(studio, 2), fonso("Juniper"), NoticeKind(null), NOW + 9 * 24 * HOUR, isEnding = false),
        )
        Shown(bell(all.copy(muted = muted, told = Told.NotSent(ComputerName("studio", null)))))
    }

    @Test
    fun `a computer whose notices can't be read, and older ones on their way`() = looks("notices-unread") {
        Shown(bell(all.copy(rows = listOf(done), firstUnread = emptyList(), more = true, loading = true, unreadFrom = listOf(ComputerName("studio", null)), told = Told.NotThere)))
    }

    @Test
    fun `no notices`() = looks("notices-none") { Shown(bell(all.copy(rows = emptyList(), firstUnread = emptyList(), muted = emptyList(), empty = true), unread = 0)) }

    @Test
    fun `read for the first time`() = looks("notices-reading") { Shown(bell(all.copy(rows = emptyList(), firstUnread = emptyList(), muted = emptyList(), loading = true))) }

    @Test
    fun `an old one that is looked for`() = looks("notice-looking") { Shown(bell(all.copy(open = Opened.Looking))) }

    @Test
    fun `its computer can't be read`() = looks("notice-away") { Shown(bell(all.copy(open = Opened.CantBeRead(ComputerName("studio", null)), unreadFrom = listOf(ComputerName("studio", null))))) }

    @Test
    fun `the unread ones below everything that waits`() = looks("bell-unread", listOf(Display.Light, Display.Dark), before = { to("All notices") }) { Shown(bell(all), isAlerted = false) }

    private val readsAll = hasContentDescription("Mark all notices read")
    private val read = all.copy(rows = all.rows.map { it.copy(isUnread = false) }, firstUnread = emptyList(), readAll = emptyList())

    /** With the least room for the heading and the link beside it. */
    @Test
    fun `reading all of them stands beside the heading`() = looks("bell-read-all", listOf(Display.Large, Display.Small), before = {
        onNode(hasScrollToNodeAction() and !hasText("All 6")).performScrollToNode(readsAll)
        waitForIdle()
    }) { Shown(bell(all), isAlerted = false) }

    @Test
    fun `all of them were read`() = looks("bell-all-read", Display.all, before = { to("All notices") }) { Shown(bell(read, unread = 0), isAlerted = false) }

    // ---- Taps ----

    /** One tap without a question. What stands there afterwards is what the core says, and TalkBack says that it's done. */
    @Test
    fun `one tap reads all notices, and it's said when that's done`() {
        var now by mutableStateOf(bell(all))
        val heard = ArrayList<OnBell>()
        val isDone = hasStateDescription("Done")
        screen({ Shown(now, isAlerted = false, { heard += it }) }) {
            rests()
            onNodeWithText("All 6").assertExists()
            to("All notices")
            onNode(readsAll).assertHeightIsAtLeast(48.dp).performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf<OnBell>(OnBell.Notices(Does.ReadAll(all.readAll))), heard)
            onNode(isDone).assertDoesNotExist()
            mainClock.autoAdvance = false
            now = bell(read, unread = 0)
            for (frame in 1..3) {
                waitForIdle()
                mainClock.advanceTimeBy(100)
            }
            waitForIdle()
            onNode(isDone).assertExists()
            onNodeWithText("All 4").assertExists()
            onNodeWithText("Notices").assertExists()
            onNode(readsAll).assertDoesNotExist()
            onNodeWithText("All notices").assertExists()
            mainClock.advanceTimeBy(4_000)
            waitForIdle()
            onNode(isDone).assertDoesNotExist()
        }
    }

    /** The finger is down when a third notice comes. The tap says what was seen, so the core leaves that one unread. */
    @Test
    fun `a tap on all reads what was drawn when the finger went down`() {
        var now by mutableStateOf(bell(all))
        val heard = ArrayList<OnBell>()
        screen({ Shown(now, isAlerted = false, { heard += it }) }) {
            rests()
            to("All notices")
            onNode(readsAll).performTouchInput { down(center) }
            val new = notice(5, fonso("Wren"), "The tide table is ready.", null, 0).copy(isUnread = true)
            now = bell(all.copy(rows = listOf(new) + all.rows, firstUnread = listOf(new, price, stuck), readAll = listOf(ReadUpTo(homePc, NOW))), unread = 3)
            waitForIdle()
            onNode(readsAll).performTouchInput { up() }
            waitForIdle()
            assertEquals(listOf<OnBell>(OnBell.Notices(Does.ReadAll(listOf(ReadUpTo(homePc, NOW - 2 * HOUR))))), heard)
        }
    }

    /** The number alone can be from older notices that the page hasn't read. A tap would read none of them. */
    @Test
    fun `without an unread notice in sight there's nothing to mark`() {
        screen({ Shown(bell(read, unread = 2), isAlerted = false) }) {
            rests()
            onNode(readsAll).assertDoesNotExist()
        }
    }

    @Test
    fun `an unread one is opened from all, and its tab comes with it`() {
        var now by mutableStateOf(bell(all))
        val heard = ArrayList<OnBell>()
        screen({ Shown(now, isAlerted = false, { heard += it }) }) {
            rests()
            to("The price for the wider sign has arrived.")
            press("The price for the wider sign has arrived.")
            assertEquals(listOf<OnBell>(OnBell.Notices(Does.Open(price.key))), heard)
            onNodeWithText("Dismiss").assertDoesNotExist()
            now = bell(all.copy(open = Opened.Looking))
            waitForIdle()
            now = bell(all.copy(open = Opened.Here(whole)))
            rests()
            onNodeWithText("Dismiss").assertExists()
        }
    }

    @Test
    fun `everything that can be pressed at a notice gives its order`() {
        val heard = ArrayList<Any>()
        screen({ Shown(bell(all.copy(open = Opened.Here(whole))), does = { heard += it }, goes = { heard += it }) }) {
            rests()
            press("Offer from the printer")
            to("Mute notices like this")
            press("Mute notices like this")
            press("All notices from Moss")
            press("For a week")
            press("Mute")
            to("Dismiss")
            press("Dismiss")
            assertEquals(
                listOf(ToBell.Attachment(offer), OnBell.Notices(Does.Mute(price.key, MuteScope.Sender, MuteTime.Week)), OnBell.Notices(Does.Dismiss(price.key))), heard,
            )
        }
    }

    @Test
    fun `back leads from a notice to the list, and only then out of the bell`() {
        val heard = ArrayList<Any>()
        var now by mutableStateOf(bell(all.copy(open = Opened.Here(whole))))
        var back: () -> Unit = {}
        screen({
            val owner = LocalOnBackPressedDispatcherOwner.current
            SideEffect { back = { owner!!.onBackPressedDispatcher.onBackPressed() } }
            Shown(now, does = { heard += it }, goes = { heard += it })
        }) {
            rests()
            runOnUiThread { back() }
            assertEquals(listOf<Any>(OnBell.Notices(Does.Back)), heard)
            now = bell(all)
            rests()
            runOnUiThread { back() }
            assertEquals(ToBell.Close, heard.last())
        }
    }

    @Test
    fun `the list, older ones and taking a mute back`() {
        val heard = ArrayList<Any>()
        screen({ Shown(bell(all.copy(more = true)), does = { heard += it }, goes = { heard += it }) }) {
            rests()
            press("Offer from the printer")
            press("Juniper’s work on the tide table has stopped moving.")
            to("More notices")
            press("More notices")
            to("Muted (1)")
            press("Muted (1)")
            onNode(hasContentDescription("Unmute", substring = true) and hasClickAction()).performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(ToBell.Attachment(offer), OnBell.Notices(Does.Open(stuck.key)), OnBell.Notices(Does.More), OnBell.Notices(Does.Unmute(forADay.key))), heard)
            onNode(hasText("Notices") and hasClickAction()).performTouchInput { click() }
            waitForIdle()
            onNodeWithText("The price for the wider sign has arrived.").assertExists()
        }
    }

    @Test
    fun `a notice that has just moved takes no tap for half a second`() {
        var now by mutableStateOf(bell(all.copy(rows = listOf(stuck, said))))
        val heard = ArrayList<OnBell>()
        screen({ Shown(now, does = { heard += it }) }) {
            rests()
            mainClock.autoAdvance = false
            now = bell(all.copy(rows = listOf(price, stuck, said)))
            waitForIdle()
            mainClock.advanceTimeBy(100)
            waitForIdle()
            onNodeWithText("The price for the wider sign has arrived.").performTouchInput { click() }
            assertEquals("the other one stood there a moment ago", emptyList<OnBell>(), heard)
            mainClock.advanceTimeBy(700)
            onNodeWithText("The price for the wider sign has arrived.").performTouchInput { click() }
            assertEquals(listOf<OnBell>(OnBell.Notices(Does.Open(price.key))), heard)
        }
    }

    @Test
    fun `a silent computer is named once`() {
        val studioName = ComputerName("studio", null)
        val its = bell(all.copy(unreadFrom = listOf(studioName)))
        screen({ Shown(its.copy(facts = its.facts.copy(silent = listOf(SilentComputer(studio, studioName, NOW - HOUR, refused = false, tooOld = null)))), isAlerted = false) }) {
            to("All notices")
            onNodeWithText("Couldn’t read notices from studio. Trying again.").assertDoesNotExist()
        }
    }
}
