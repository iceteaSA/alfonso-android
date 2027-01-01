@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso

import android.app.Activity
import android.app.Instrumentation
import android.content.ClipData
import android.content.ClipboardManager
import android.content.ComponentName
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Insets
import android.os.Bundle
import android.os.Looper
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.v2.runAndroidComposeUiTest
import androidx.core.graphics.createBitmap
import androidx.core.graphics.scale
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.exchange.Followed
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.SettingsPage
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.navigation.Where
import io.cortexkit.alfonso.page.PageWithoutNetworkActivity
import io.cortexkit.alfonso.ui.WaysOut
import java.io.File
import java.util.concurrent.TimeUnit
import kotlin.time.Duration.Companion.minutes
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowApplication

/**
 * The demo as somebody goes through it who has no computer: the whole app with the real core and the code of Android, and nobody signed in.
 *
 * What is played is in the core, and its own tests say what each page gets. This is about the rest: that the way in is there and leads out again, that
 * every page has the line above it, that nothing that can be tapped ends in a failure, and that Android hears nothing of it.
 *
 * What was seen is written down for whoever wants to look at it: `walk.txt` has each page with everything that can be tapped there, and with
 * `-Palfonso.pictures=new` there are pictures of a few of them on each kind of display. They can't be compared with older ones, because the pages show how
 * long ago something was.
 */
@RunWith(RobolectricTestRunner::class)
@Config(application = EmptyApp::class, shadows = [WatchedContext::class])
class DemoTest {
    private val app get() = RuntimeEnvironment.getApplication() as AlfonsoApplication
    private val core get() = app.core
    private val navigator get() = app.screens.navigator
    private val seen = File(System.getProperty("alfonso.seen")!!)

    private val notice = "This is a demo. Nothing leaves this phone."

    @Before
    fun isInstalled() {
        WaysOut.opens()
        // What Android gives to every app that asks for it in its manifest, without a question to anybody.
        shadowOf(app).grantPermissions("android.permission.HIDE_OVERLAY_WINDOWS")
        // The page of the web has nobody to ask what to show, as in the moment before the app has answered.
        shadowOf(app).declareComponentUnbindable(ComponentName(app, "io.cortexkit.alfonso.page.PageService"))
    }

    // ---- What a person does ----

    @Test
    fun `everything that can be tapped in the demo leads somewhere, and Android hears nothing of it`() = onPhone(LONG) {
        begins()
        val own = ownFiles()
        val walk = Walk(this)
        val asked = AskedOfAndroid.during { walk.goesEverywhere() }
        File(seen, "walk.txt").apply { parentFile!!.mkdirs() }.writeText(walk.report())
        assertEquals("what failed", "", walk.wrong.joinToString("\n"))
        assertTrue("only ${walk.pages} pages were found", walk.pages > 25)
        assertEquals("what Android was asked", "", asked.entries.joinToString("\n") { "${it.key}: ${it.value}" })
        assertNull("another app was opened", shadowOf(app).nextStartedActivity)
        assertEquals("files of the real app", own, ownFiles())
        leaves()
    }

    @Test
    fun `a message, the question, the approval and a post get their answers, and nothing is left afterwards`() = onPhone(TALL) {
        val clipboard = app.getSystemService(ClipboardManager::class.java)
        clipboard.setPrimaryClip(ClipData.newPlainText(null, "from before"))
        val before = ownFiles()
        // The second time in another order and with the other answers. It's a new demo, so everything waits again.
        for (isSecond in listOf(false, true)) {
            begins()
            val asked = AskedOfAndroid.during {
                val all = listOf<AndroidComposeUiTest<MainActivity>.() -> Unit>({ writes() }, { answers(isSecond) }, { decides(isSecond) }, { posts() })
                (if (isSecond) all.reversed() else all).forEach { it() }
                // Every link of the app goes through this door, also one that the person has written themselves.
                showsChat("Cedar")
                runOnUiThread { assertEquals(Followed.StaysInside, app.exchange.follow(app, "https://example.com/bread")) }
                // Once in the line and once more below, where the person has tapped.
                eventually("a link says why it stays inside") { texts().count { notice in it } == 2 }
                passes(4_000)
            }
            assertEquals("", asked.entries.joinToString("\n") { "${it.key}: ${it.value}" })
            assertNull("another app was opened", shadowOf(app).nextStartedActivity)
            leaves()
            assertEquals("the files of the real app", before.keys, ownFiles().keys)
            assertEquals("what the app keeps in its small files", before.filterKeys { "shared_prefs" in it }, ownFiles().filterKeys { "shared_prefs" in it })
            assertFalse(File(app.cacheDir, "demo").exists())
        }
        assertEquals("from before", clipboard.primaryClip?.getItemAt(0)?.text)
        tap("Get started")
        eventually("the page for signing in") { sees("Sign in to CortexKit") }
        assertFalse("the demo is offered to somebody who has begun", sees("Look around first"))
    }

    /** Android ends an app in the back whenever it likes, and makes its page again from what the page has given it to keep. */
    @Test
    fun `nothing of the demo is in what Android keeps of the page`() = onPhone(TALL) {
        fun writesSomething() {
            begins()
            showsChat("Juniper")
            types("A sentence that nobody has sent")
        }
        writesSomething()
        val window = checkNotNull(activity).window
        assertEquals("other apps can fill in fields", View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS, window.decorView.importantForAutofill)
        leaves()
        assertEquals(View.IMPORTANT_FOR_AUTOFILL_AUTO, window.decorView.importantForAutofill)
        assertFalse(texts().any { "nobody has sent" in it })
        // Android asks for this when the app goes to the back, so nothing can be tapped after it.
        writesSomething()
        val kept = Bundle()
        runOnUiThread { Instrumentation().callActivityOnSaveInstanceState(checkNotNull(activity), kept) }
        assertTrue("$kept", kept.isEmpty)
        core.endDemo()
    }

    /** The look of the demo goes with it, and the app has the look that it had. */
    @Test
    fun `a look that was chosen in the demo stays in the demo`() {
        fun isDark(activity: MainActivity) = activity.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
        onPhone(TALL) {
            begins()
            runOnUiThread { navigator.open(Destination.Settings(SettingsPage.LookAndFeel)) }
            eventually("the choice") { sees("Dark") }
            assertFalse("the color of the icon is the phone's", sees("Butter"))
            tap("Dark")
            eventually("the dark page") { activity?.let(::isDark) == true }
            assertTrue("the line is still there", sees(notice))
            leaves()
            eventually("the light page") { activity?.let(::isDark) == false }
        }
        assertEquals(io.cortexkit.alfonso.settings.Appearance.System, app.nightMode.read())
    }

    // ---- How it looks ----

    @Test
    fun `pictures of the demo on each kind of display`() {
        assumeTrue("only for somebody who looks at them", System.getProperty("alfonso.draws") == "true")
        for (display in DISPLAYS) onPhone(display) {
            eventually("the first page") { sees(LOOK[display.language]!!) }
            shoots("${display.name}-1-first")
        }
        for (display in DISPLAYS) onPhone(display) {
            if (!core.isDemo.value) begins(LOOK[display.language]!!)
            for ((name, goes) in PAGES) {
                goesHome()
                goes()
                // Pictures of the Fonsos are made on another thread.
                settles(1_200)
                shoots("${display.name}-$name")
            }
            goesHome()
            keyboard(display, 280)
            showsChat("Juniper")
            settles(800)
            shoots("${display.name}-9-keyboard")
            keyboard(display, 0)
        }
        onPhone(TALL) { leaves() }
    }

    /** The page of the web is an activity in a process of its own, with a line of its own. */
    @Test
    fun `a page of the web in the demo has the line and no way to another app`() {
        ShadowApplication.setProcessName("${app.packageName}:page_alone")
        try {
            for (display in DISPLAYS) {
                looksLike(display)
                fun opened(isOfDemo: Boolean) = Robolectric.buildActivity(
                    PageWithoutNetworkActivity::class.java,
                    Intent(app, PageWithoutNetworkActivity::class.java).putExtra("title", "The new front page").putExtra("detail", "Studio").putExtra("computer", "Studio").putExtra("of-demo", isOfDemo),
                ).setup().get()
                fun words(view: View): List<String> = when {
                    view is android.widget.TextView -> listOf("${view.text}")
                    view is ViewGroup -> (0 until view.childCount).flatMap { words(view.getChildAt(it)) }
                    else -> listOfNotNull(view.contentDescription?.toString())
                }
                val demo = opened(isOfDemo = true)
                insets(demo, display, 0)
                shadowOf(Looper.getMainLooper()).idle()
                val its = words(demo.window.decorView)
                val real = words(opened(isOfDemo = false).window.decorView)
                if (display.language.isEmpty()) {
                    assertTrue("$its", notice in its && "Leave" in its && "More" !in its)
                    assertTrue("$real", notice !in real && "More" in real)
                }
                shoots(demo, "${display.name}-8-web-page")
            }
        } finally {
            ShadowApplication.setProcessName(app.packageName)
        }
    }

    // ---- The way in and out ----

    private fun AndroidComposeUiTest<MainActivity>.begins(look: String = "Look around first") {
        eventually("the way in") { sees(look) }
        tap(look)
        eventually("the three Fonsos") { core.isDemo.value && core.pages.home.value?.rows?.size == 3 && core.pages.bell.value?.rows?.size.let { it != null && it >= 2 } }
        settles()
    }

    private fun AndroidComposeUiTest<MainActivity>.leaves() {
        tap(LEAVE.first { sees(it) })
        eventually("the first page") { !core.isDemo.value && LOOK.values.any { sees(it) } }
        val shown = nodes(false).flatMap(::wordsOf)
        assertFalse("$shown", shown.any { word -> listOf("demo", "Juniper", "Cedar", "Maple").any { it in word } })
        assertEquals(emptyList<Any>(), core.pages.home.value?.rows.orEmpty())
        assertEquals(Where(), navigator.where.value)
        assertTrue(WaysOut.areOpen)
    }

    /** A menu or a sheet that belongs to a page alone goes away with Back and not with the page. */
    private fun AndroidComposeUiTest<MainActivity>.goesHome() {
        repeat(6) { if (canGoBack()) goesBack() }
        runOnUiThread { navigator.startsOver() }
        settles()
    }

    private fun AndroidComposeUiTest<MainActivity>.canGoBack() = checkNotNull(activity).onBackPressedDispatcher.hasEnabledCallbacks()

    private fun AndroidComposeUiTest<MainActivity>.goesBack() {
        runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() }
        settles()
    }

    private fun fonso(name: String) = core.pages.home.value!!.rows.first { it.name == name }.fonso

    private fun AndroidComposeUiTest<MainActivity>.showsChat(name: String) {
        // First to them on the home page and then to the chat, as with a finger.
        runOnUiThread { navigator.showFonso(fonso(name)) }
        eventually("$name on the home page") { core.pages.home.value?.facts?.chosen == fonso(name) }
        settles()
        runOnUiThread { navigator.showChat(fonso(name)) }
        eventually("the chat of $name") { fields().isNotEmpty() && (core.pages.chat.value?.rows?.size ?: 0) > 1 }
        settles()
    }

    private fun AndroidComposeUiTest<MainActivity>.writes() {
        showsChat("Juniper")
        sends("Find the west entrance, please.")
        eventually("the first answer") { sees("I'd love to, but this is a demo", isWhole = false) }
        eventually("nobody works any more", 60) { core.pages.chat.value?.batch?.facts?.works == false }
        settles()
        assertTrue(sees("every step in this chat.", isWhole = false))
    }

    private fun AndroidComposeUiTest<MainActivity>.answers(earlier: Boolean) {
        val question = core.pages.bell.value!!.rows.firstNotNullOf { (it.key as? NeedsKey.Question)?.question }
        runOnUiThread { navigator.open(Destination.Question(question, null)) }
        eventually("the question") { sees("Shall I keep the later train on Sunday?") }
        val option = if (earlier) "Take the earlier one" else "Keep the later train"
        tap(option)
        // The second tap sends it, but not one that comes at once: that would be a finger that slipped.
        passes(600)
        tap(option)
        eventually("it's answered") { core.pages.bell.value!!.facts.questions == 0L }
        goesHome()
        showsChat("Juniper")
        eventually("what follows from it") { sees(if (earlier) "The earlier train, then." else "The later train it is.", isWhole = false) }
    }

    private fun AndroidComposeUiTest<MainActivity>.decides(no: Boolean) {
        val approval = core.pages.bell.value!!.rows.firstNotNullOf { (it.key as? NeedsKey.Approval)?.approval }
        runOnUiThread { navigator.open(Destination.Approval(approval.computer, approval.id)) }
        eventually("the approval") { sees("Send this email?") }
        // A page that has just come takes no answer yet: the finger could have meant what was there before.
        passes(1_500)
        tap(if (no) "Don't send" else "Send")
        eventually("it's decided") { core.pages.bell.value!!.facts.approvals == 0L }
        goesHome()
        showsChat("Maple")
        eventually("what follows from it") { sees(if (no) "Not sent." else "It's on its way.", isWhole = false) }
    }

    private fun AndroidComposeUiTest<MainActivity>.posts() {
        runOnUiThread { navigator.open(Destination.Room(RoomId(ROOM))) }
        eventually("the room") { fields().isNotEmpty() && (core.pages.room.value?.rows?.size ?: 0) > 3 }
        sends("I'll bring a can.")
        eventually("the answer in the room") { sees("Noted. This is a demo", isWhole = false) }
        goesHome()
    }

    private fun AndroidComposeUiTest<MainActivity>.types(words: String) {
        val field = fields().last()
        runOnUiThread { field.config[SemanticsActions.SetText].action!!(androidx.compose.ui.text.AnnotatedString(words)) }
        settles()
    }

    private fun AndroidComposeUiTest<MainActivity>.sends(words: String) {
        types(words)
        tap("Send message")
        settles()
    }

    // ---- Everything that can be tapped ----

    /** One place in the app: how somebody gets there from the home page, by the names of what they tap. */
    private class Step(val name: String, val nth: Int)

    /**
     * Taps on everything, wherever a tap leads, and looks at each page. It doesn't answer the question and doesn't decide the approval, because
     * everything after that would be another demo; the test above does.
     */
    private inner class Walk(private val on: AndroidComposeUiTest<MainActivity>) {
        val wrong = ArrayList<String>()
        private val lines = ArrayList<String>()
        private val known = HashSet<String>()
        private val tapped = HashSet<String>()
        private val waits = ArrayList<Pair<Navigator.() -> Unit, List<Step>>>()
        val lost = ArrayList<String>()
        private val pagesSeen = HashSet<String>()
        val pages get() = pagesSeen.size
        private var taps = 0

        fun report() = "$pages pages, ${known.size} states, $taps taps\n\n" + lines.joinToString("\n") + lost.joinToString("\n", "\nNo way back there, because something has changed:\n")

        fun goesEverywhere() {
            val queue = ArrayDeque<List<Step>>()
            queue += emptyList<Step>()
            val fonsos = core.pages.home.value!!.rows.map { it.fonso }
            // Each of the three has a board, a chat and details, to which a finger slides. A tap doesn't lead to all of them.
            val starts = listOf<Navigator.() -> Unit>({}) + fonsos.flatMap { fonso -> listOf<Navigator.() -> Unit>({ showFonso(fonso) }, { showChat(fonso) }, { showDetails(fonso) }) }
            for ((at, start) in starts.withIndex()) {
                from = start
                fromAt = at
                queue += emptyList<Step>()
                while (queue.isNotEmpty() && known.size < MOST) {
                    val path = queue.removeFirst()
                    if (!goesTo(path)) {
                        lost += named(path)
                        continue
                    }
                    if (!known.add(key())) continue
                    looks(path)
                    for (step in choices()) {
                        // The same button on the same page leads to the same place, whatever else has changed there.
                        if (path.size >= DEEPEST || !leadsOn(step)) continue
                        val before = key()
                        if (!taps(step)) continue
                        if (key() !in known) queue += path + step
                        if (!comesBackTo(before) && !goesTo(path)) {
                            lost += "back to ${named(path)} after ${step.name}"
                            break
                        }
                    }
                }
            }
            // What was still coming has had its time by now.
            on.passes(4_500, 10)
            for ((start, path) in waits) {
                from = start
                // The path names what was tapped. Work that has ended meanwhile has other words, so there's nothing to tap any more, and nothing waits.
                if (!goesTo(path)) continue
                on.settles(2_500)
                waitsFor()?.let { wrong += "${named(path)}: still waits: $it" }
            }
        }

        private var from: Navigator.() -> Unit = {}
        private var fromAt = 0

        /** The page, however somebody has come there. Those of the three Fonsos are different ones, and the core numbers its open pages. */
        private fun place(): String {
            val where = navigator.where.value
            val page = where.above.lastOrNull()?.toString()?.replace(Regex("(chat|hasLooked)=[^,)]*"), "") ?: "$fromAt ${where.pane}"
            return "$page ${where.sheet}"
        }

        private fun leadsOn(step: Step): Boolean {
            // They are the same at each of the three.
            if (fromAt > 0 && navigator.where.value.above.isEmpty() && step.name in AT_EACH) return false
            return tapped.add("${place()} ${withoutTime(step.name)} ${step.nth}")
        }

        private fun named(path: List<Step>) = path.joinToString(" > ", "home > ") { it.name }

        private fun key() = "${place()} | ${choices().map { withoutTime(it.name) }}"

        /** What can be tapped now, without what stands in the line of the demo. */
        private fun choices(): List<Step> {
            val count = HashMap<String, Int>()
            return on.pressable().map { nameOf(it) }.filter { it !in LEFT_OUT && ARMED !in it }.map { name -> Step(name, count.merge(withoutTime(name), 1, Int::plus)!! - 1) }
        }

        private fun taps(step: Step): Boolean {
            val node = on.pressable().filter { withoutTime(nameOf(it)) == withoutTime(step.name) }.getOrNull(step.nth) ?: return false
            taps++
            on.runOnUiThread { node.config[SemanticsActions.OnClick].action?.invoke() }
            on.settles()
            says(step.name)
            return true
        }

        private fun goesTo(path: List<Step>): Boolean {
            on.goesHome()
            on.runOnUiThread { navigator.from() }
            on.settles()
            return path.all(::taps)
        }

        private fun comesBackTo(before: String): Boolean {
            if (key() == before) return true
            if (on.canGoBack()) on.goesBack()
            return key() == before
        }

        /** What the page says is still coming or under way. */
        private fun waitsFor(): String? =
            on.texts().find(UNDER_WAY::containsMatchIn)
                ?: "a wheel".takeIf { on.nodes(true).any { it.config.getOrNull(SemanticsProperties.ProgressBarRangeInfo) == ProgressBarRangeInfo.Indeterminate } }

        private fun looks(path: List<Step>) {
            pagesSeen += place()
            val texts = on.texts()
            lines += "== ${named(path)}\n   at ${navigator.where.value}\n   to tap: ${choices().map { it.name }}\n   says: ${texts.joinToString(" | ") { it.replace("\n", " / ") }}\n"
            if (waitsFor() != null) waits += from to path
            says(named(path))
        }

        private fun says(where: String) {
            val texts = on.texts()
            if (texts.none { it == notice }) wrong += "$where: the line is missing"
            for (text in texts.toSet()) if (FAILED.containsMatchIn(text) && FINE.none { it.containsMatchIn(text) }) wrong += "$where: $text"
        }
    }

    // ---- The page ----

    private fun AndroidComposeUiTest<MainActivity>.nodes(isWhole: Boolean): List<SemanticsNode> {
        fun all(node: SemanticsNode): List<SemanticsNode> = listOf(node) + node.children.flatMap(::all)
        return all(onRoot(useUnmergedTree = isWhole).fetchSemanticsNode())
    }

    private fun wordsOf(node: SemanticsNode): List<String> =
        node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() + node.config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text } +
            listOfNotNull(node.config.getOrNull(SemanticsProperties.EditableText)?.text?.takeIf { it.isNotEmpty() })

    private fun nameOf(node: SemanticsNode) = wordsOf(node).distinct().joinToString(" · ").replace("\n", " ").take(90)

    /** What a person can see. The page beside this one is made already, and it reads nothing before it's needed. */
    private fun AndroidComposeUiTest<MainActivity>.texts() = nodes(false).filter { !it.boundsInRoot.isEmpty }.flatMap(::wordsOf)

    /** What a finger can reach, without a field, whose tap only puts the cursor there. */
    private fun AndroidComposeUiTest<MainActivity>.pressable() =
        nodes(false).filter { !it.boundsInRoot.isEmpty && it.config.contains(SemanticsActions.OnClick) && !it.config.contains(SemanticsProperties.Disabled) && !it.config.contains(SemanticsProperties.EditableText) }

    private fun AndroidComposeUiTest<MainActivity>.fields() = nodes(false).filter { it.config.contains(SemanticsProperties.EditableText) }

    /** The sentences of the world have straight marks and those of the app have curly ones. */
    private fun plain(words: String) = words.replace('’', '\'')

    private fun AndroidComposeUiTest<MainActivity>.sees(words: String, isWhole: Boolean = true) =
        texts().any { if (isWhole) plain(it) == plain(words) else plain(words) in plain(it) }

    /** Taps on the first of these names that is there. */
    private fun AndroidComposeUiTest<MainActivity>.tap(vararg names: String) {
        val all = pressable()
        val node = names.firstNotNullOfOrNull { name -> all.find { node -> plain(nameOf(node)) == plain(name) } ?: all.find { node -> wordsOf(node).any { plain(it) == plain(name) } } }
        if (node == null) fail("nothing is called ${names.toList()}: ${all.map(::nameOf)}")
        runOnUiThread { node!!.config[SemanticsActions.OnClick].action!!() }
        settles()
    }

    // ---- Time ----

    /** The core has threads and clocks of its own, so real time goes by, and Android's clock and that of Compose go along. */
    private fun AndroidComposeUiTest<MainActivity>.passes(milliseconds: Long, times: Int = 1) = repeat(times) {
        Thread.sleep(milliseconds)
        runOnUiThread { shadowOf(Looper.getMainLooper()).idleFor(milliseconds, TimeUnit.MILLISECONDS) }
        mainClock.advanceTimeBy(milliseconds)
        waitForIdle()
    }

    /** Until nothing new has come for a moment. */
    private fun AndroidComposeUiTest<MainActivity>.settles(least: Long = 120) {
        var last = emptyList<String>()
        var quiet = 0L
        var all = 0L
        while (quiet < least && all < 3_000) {
            passes(40)
            all += 40
            val now = texts()
            quiet = if (now == last) quiet + 40 else 0
            last = now
        }
        // What slides or fades has arrived.
        mainClock.advanceTimeBy(600)
        waitForIdle()
    }

    private fun AndroidComposeUiTest<MainActivity>.eventually(what: String, seconds: Int = 30, isSo: () -> Boolean) {
        val until = System.nanoTime() + seconds * 1_000_000_000L
        while (!isSo()) {
            if (System.nanoTime() > until) fail("never: $what\n${texts()}\nto tap: ${pressable().map(::nameOf)}")
            passes(40)
        }
    }

    // ---- The phone ----

    /** @property cutout how wide the camera is at the left of a phone that lies on its side. */
    private class Display(
        val name: String, val width: Int, val height: Int, val isDark: Boolean = false, val letters: Float = 1f, val language: String = "", val cutout: Int = 0,
        val top: Int = 32, val bottom: Int = 24,
    )

    private fun looksLike(display: Display) {
        val side = if (display.width > display.height) "land" else "port"
        RuntimeEnvironment.setQualifiers("${display.language}w${display.width}dp-h${display.height}dp-$side-${if (display.isDark) "night" else "notnight"}-xhdpi")
        RuntimeEnvironment.setFontScale(display.letters)
        app.onConfigurationChanged(app.resources.configuration)
    }

    private fun onPhone(display: Display, does: suspend AndroidComposeUiTest<MainActivity>.() -> Unit) {
        looksLike(display)
        runAndroidComposeUiTest<MainActivity>(testTimeout = 60.minutes) {
            keyboard(display, 0)
            does()
        }
    }

    private fun AndroidComposeUiTest<MainActivity>.keyboard(display: Display, high: Int) {
        runOnUiThread { insets(checkNotNull(activity), display, high) }
        waitForIdle()
    }

    private fun insets(activity: Activity, display: Display, keyboard: Int) {
        fun pixels(dp: Int) = (dp * activity.resources.displayMetrics.density).toInt()
        val all = WindowInsets.Builder()
            .setInsets(WindowInsets.Type.statusBars(), Insets.of(0, pixels(display.top), 0, 0))
            // The page of the web is made of Android's own views and asks for the bars. Android counts a camera at the side among them there, and this builder doesn't.
            .setInsets(WindowInsets.Type.navigationBars(), Insets.of(if (activity is MainActivity) 0 else pixels(display.cutout), 0, 0, pixels(display.bottom)))
            .setInsets(WindowInsets.Type.displayCutout(), Insets.of(pixels(display.cutout), 0, 0, 0))
            .setInsets(WindowInsets.Type.ime(), Insets.of(0, 0, 0, pixels(keyboard)))
            .setVisible(WindowInsets.Type.ime(), keyboard > 0)
            .build()
        val content = activity.findViewById<ViewGroup>(android.R.id.content)
        content.setOnApplyWindowInsetsListener { view, _ ->
            (view as ViewGroup).getChildAt(0)?.dispatchApplyWindowInsets(all)
            all
        }
        content.requestApplyInsets()
    }

    private fun AndroidComposeUiTest<MainActivity>.shoots(name: String) = runOnUiThread { shoots(checkNotNull(activity), name) }

    private fun shoots(activity: Activity, name: String) {
        val view = activity.window.decorView
        val large = createBitmap(view.width, view.height)
        view.draw(Canvas(large))
        val file = File(seen, "pictures/$name.png").apply { parentFile!!.mkdirs() }
        file.outputStream().use { large.scale(view.width / 2, view.height / 2).compress(Bitmap.CompressFormat.PNG, 100, it) }
    }

    /**
     * Every file of the real app with what is in it, by a number. The record of what the app does is written a few seconds late, so what has happened before
     * the demo can come into it while the demo runs. It may have that, and nothing of the demo.
     */
    private fun ownFiles(): Map<String, Int> {
        val (demo, record) = listOf("demo", "record").map { File(app.cacheDir, it) }
        for (file in record.walk().filter { it.isFile }) assertFalse("$file", file.readText().let { words -> listOf("Studio", "Juniper", "demo").any { it in words } })
        return app.dataDir.walk().filter { it.isFile && !it.startsWith(demo) && !it.startsWith(record) }.associate { it.relativeTo(app.dataDir).path to it.readBytes().contentHashCode() }
    }

    /** What the person sees on each display, by the number that its picture has. */
    private val PAGES = listOf<Pair<String, AndroidComposeUiTest<MainActivity>.() -> Unit>>(
        "2-home" to {},
        "3-chat" to { showsChat("Juniper") },
        "4-question" to {
            val question = core.pages.bell.value!!.rows.firstNotNullOf { (it.key as? NeedsKey.Question)?.question }
            runOnUiThread { navigator.open(Destination.Question(question, null)) }
        },
        "5-approval" to {
            val approval = core.pages.bell.value!!.rows.firstNotNullOf { (it.key as? NeedsKey.Approval)?.approval }
            runOnUiThread { navigator.open(Destination.Approval(approval.computer, approval.id)) }
        },
        "6-room" to { runOnUiThread { navigator.open(Destination.Room(RoomId(ROOM))) } },
        "7-sheet" to { runOnUiThread { navigator.open(Sheet.Bell) } },
        "7-menu" to { tap("Menu", "Menü") },
        "7-settings" to { runOnUiThread { navigator.open(Destination.Settings(SettingsPage.All)) } },
        "7-computer" to { runOnUiThread { navigator.open(Destination.Computer(core.pages.app.value!!.facts.computers.first().key)) } },
    )

    private companion object {
        const val ROOM = "rm_1f1c5b2fad778434"

        /** Enough of a page for every word of it, so that nothing has to be scrolled into sight. */
        val LONG = Display("long", 360, 3000)
        val TALL = Display("tall", 360, 1600)

        val DISPLAYS = listOf(
            Display("light", 360, 780), Display("dark", 360, 780, isDark = true), Display("narrow", 320, 640, bottom = 48), Display("letters", 360, 780, letters = 2f),
            Display("side", 851, 393, cutout = 36, top = 24), Display("tablet", 1200, 800, top = 24), Display("turkish", 360, 780, language = "tr-"),
        )
        val LOOK = mapOf("" to "Look around first", "tr-" to "Önce göz at")
        val LEAVE = listOf("Leave", "Çık")

        /** What the walk doesn't tap: the end of the demo, and the ends of the question and the approval. */
        val LEFT_OUT = setOf("Leave", "Send", "Don't send", "Don’t send", "Send answer", "Send message", "")

        /**
         * The app's own sentences that something didn't work or isn't there. They're written with a curly mark and those of the world with a straight one, and
         * the Fonsos of the demo do say that they can't do something.
         */
        val FAILED = Regex("(?i)n’t\\b|not_in_the_demo|not (offered|available|answering)|try again|went wrong|no connection|needs a newer|out of date|\\bupdate\\b")

        /** The ones that say how something is, and not that it has failed. */
        val FINE = listOf(
            // Two buttons.
            Regex("^Don’t (send|allow)$"),
            Regex("^\\d+ more haven’t spent this month$"),
            // What a rule doesn't count, what comes if nobody decides, and what another model costs.
            Regex("Voice messages, dictation and calls don’t count|^If you don’t answer: |thoughts so far are lost, because"),
        )

        /** What leads everywhere to the same place. */
        val AT_EACH = setOf("Menu", "Needs you", "Filter")
        /** The second tap on an answer to the question, which sends it. */
        const val ARMED = "Tap again to send"
        val UNDER_WAY = Regex("^(Working|Thinking…|(Reading|Loading|Opening|Sending) .*…)$")
        fun withoutTime(words: String) = words.replace(Regex("\\b\\d+ ?(s|m|h|d|sec|min)\\b( ago)?|just now"), "")
        const val DEEPEST = 6
        const val MOST = 260
    }
}
