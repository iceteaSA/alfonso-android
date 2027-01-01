@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui.checks

import android.app.Application
import android.content.pm.ActivityInfo
import android.content.pm.ApplicationInfo
import android.content.res.Configuration
import android.graphics.Canvas
import android.graphics.Insets
import android.os.Build
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.InfiniteAnimationPolicy
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.StateRestorationTester
import androidx.compose.ui.test.v2.runAndroidComposeUiTest
import androidx.compose.ui.test.onRoot
import androidx.core.graphics.createBitmap
import io.cortexkit.alfonso.ui.AlfonsoLook
import io.cortexkit.alfonso.ui.Moments
import java.io.File
import java.util.Locale
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.time.Duration.Companion.minutes
import org.junit.Assert.assertEquals
import org.junit.Assert.fail
import org.junit.Assume.assumeTrue
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

/**
 * Draws screens in an ordinary Java test, with the real code of Android and without a phone.
 *
 * [looks] compares a screen with its picture in `src/test/pictures`, and what TalkBack says about it with the text beside it.
 * [screen] opens one to press something on it.
 *
 * `scripts/pictures.sh` makes the pictures anew. Whoever does that looks at each of them.
 *
 * `scripts/pictures.sh --language de` draws them in another language and compares each with the English one, see [Misfits]. Then [looks] never
 * fails, and everything else is done in English as always.
 */
@RunWith(RobolectricTestRunner::class)
abstract class ScreenTest {
    /**
     * Compares a screen with its picture, once for each of the displays.
     *
     * @param before what is done on it first, such as scrolling down or opening a menu.
     */
    protected fun looks(
        name: String, on: List<Display> = listOf(Display.Light), before: AndroidComposeUiTest<ComponentActivity>.() -> Unit = NOTHING, content: @Composable () -> Unit,
    ) {
        Kept.language?.let { language -> return on.forEach { display -> looksIn(language, name + display.suffix, display, before, content) } }
        val wrong = on.mapNotNull { display -> look(name + display.suffix, display, before, content) }
        if (wrong.isNotEmpty()) fail(wrong.joinToString("\n\n"))
    }

    /** Compares a screen in another language than English with a picture of its own, for a page on which the length of the words matters. */
    protected fun looksInLanguage(name: String, language: String, on: List<Display> = listOf(Display.Light), content: @Composable () -> Unit) {
        if (Kept.language != null) return
        val wrong = on.mapNotNull { display -> look("$name-$language${display.suffix}", display, NOTHING, content, "$language-") }
        if (wrong.isNotEmpty()) fail(wrong.joinToString("\n\n"))
    }

    /**
     * Compares the steps of one screen with a single picture that has them beside each other. The screen stays open from one to the next, so the picture also
     * shows what it keeps.
     *
     * @param steps changes the screen, once before each part of the picture.
     */
    protected fun looksBesideEachOther(name: String, steps: List<() -> Unit>, display: Display = Display.Light, content: @Composable () -> Unit) {
        if (Kept.language != null) return
        var wrong: String? = null
        screen(content, display) {
            val all = steps.map { step ->
                runOnUiThread(step)
                waitForIdle()
                mainClock.advanceTimeBy(1_000)
                waitForIdle()
                val owner = checkNotNull(onRoot().fetchSemanticsNode().root).semanticsOwner
                runOnUiThread { drawn(checkNotNull(activity)) to Says(owner) }
            }
            val differs = Kept.compare(name, Picture.beside(all.map { it.first }), all.joinToString("\n") { it.second.text })
            wrong = (all.flatMap { it.second.wrong }.map { "$name: $it" } + listOfNotNull(differs)).joinToString("\n").ifEmpty { null }
        }
        wrong?.let(::fail)
    }

    /** Reveals a place that may be farther down in another language, so each picture scrolls in the language it is drawn in. */
    protected fun looksAfterScroll(
        name: String, display: Display, scroll: AndroidComposeUiTest<ComponentActivity>.() -> Unit, content: @Composable () -> Unit,
    ) {
        val language = Kept.language
        if (language == null) looks(name, listOf(display), scroll, content)
        else looksIn(language, name + display.suffix, display, NOTHING, content, scroll)
    }

    /**
     * Draws a screen on a phone in English and on one in Hebrew. Both have to look the same and say the same, letter by letter: the app speaks its own
     * language, and only that one has a direction.
     */
    protected fun looksTheSameInHebrew(name: String, display: Display = Display.Light, before: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {}, content: @Composable () -> Unit) {
        val (english, hebrew) = listOf("", HEBREW).map { language ->
            lateinit var drawn: Pair<Picture, String>
            opensScreen(content, display, Moments({ NOW }, { STEADY }), isMoving = false, restores = false, language) {
                val isFromRight = checkNotNull(activity).window.decorView.layoutDirection == View.LAYOUT_DIRECTION_RTL
                assertEquals("the direction of the phone", language == HEBREW, isFromRight)
                before()
                mainClock.advanceTimeBy(1_000)
                waitForIdle()
                val owner = checkNotNull(onRoot().fetchSemanticsNode().root).semanticsOwner
                drawn = runOnUiThread { drawn(checkNotNull(activity)).smaller(Display.PIXELS) to Says(owner).text }
            }
            drawn
        }
        assertEquals(name, english.second, hebrew.second)
        val differs = english.first.besides(hebrew.first) ?: return
        val beside = Kept.lookedAt("$name-in-hebrew")
        differs.write(beside)
        fail("$name looks different on a phone in Hebrew. In English, in Hebrew, and where: $beside")
    }

    /**
     * Opens a screen, for a test that does something with it.
     *
     * @param isMoving things that move without an end do so. Otherwise they rest, because a test waits until nothing moves any more: with this,
     * it has to say itself how much time goes by.
     */
    protected fun screen(
        content: @Composable () -> Unit,
        display: Display = Display.Light,
        moments: Moments = Moments({ NOW }, { STEADY }),
        isMoving: Boolean = false,
        language: String = "",
        does: suspend AndroidComposeUiTest<ComponentActivity>.() -> Unit,
    ) = opensScreen(content, display, moments, isMoving, restores = false, language = language) { does() }

    /** Saves and recreates the composition at each call to the supplied function, without changing its test window. */
    protected fun restoringScreen(
        content: @Composable () -> Unit, display: Display,
        does: suspend AndroidComposeUiTest<ComponentActivity>.(restore: () -> Unit) -> Unit,
    ) = opensScreen(content, display, Moments({ NOW }, { STEADY }), isMoving = false, restores = true) { restore -> does(checkNotNull(restore)) }

    private fun opensScreen(
        content: @Composable () -> Unit, display: Display, moments: Moments, isMoving: Boolean, restores: Boolean, language: String = "",
        does: suspend AndroidComposeUiTest<ComponentActivity>.(restore: (() -> Unit)?) -> Unit,
    ) {
        val application = RuntimeEnvironment.getApplication()
        RuntimeEnvironment.setQualifiers(language + display.qualifiers)
        RuntimeEnvironment.setFontScale(display.fontScale)
        knowsActivity(application)
        // Hundreds of pages in one test take some minutes on a busy server.
        runAndroidComposeUiTest<ComponentActivity>(if (isMoving) Goes else EmptyCoroutineContext, testTimeout = 20.minutes) {
            mainClock.autoAdvance = !isMoving
            runOnUiThread { bars(checkNotNull(activity), display) }
            val drawing: @Composable () -> Unit = { AlfonsoLook(moments, SampleFaces, content = content) }
            val restoration = if (restores) StateRestorationTester(this) else null
            if (restoration == null) setContent(drawing) else restoration.setContent(drawing)
            if (!isMoving) waitForIdle()
            does(restoration?.let { it::emulateSaveAndRestore })
        }
    }

    /**
     * Draws a page in English and in another language, and writes the second one and what doesn't fit there into the folder of the run.
     *
     * [before] looks for English words. So where a page needs it, the page is opened in English, and the phone then changes its language.
     */
    private fun looksIn(
        language: String, name: String, display: Display, before: AndroidComposeUiTest<ComponentActivity>.() -> Unit, content: @Composable () -> Unit,
        scroll: AndroidComposeUiTest<ComponentActivity>.() -> Unit = NOTHING,
    ) {
        val moments = Moments({ NOW }, { STEADY })
        val qualifier = Locale.forLanguageTag(language).let { if (it.script == "Hans") "zh-rCN" else it.language }
        lateinit var english: Says
        fun AndroidComposeUiTest<ComponentActivity>.says(): Pair<Picture, Says> {
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            val owner = checkNotNull(onRoot().fetchSemanticsNode().root).semanticsOwner
            return runOnUiThread { drawn(checkNotNull(activity)) to Says(owner) }
        }
        fun AndroidComposeUiTest<ComponentActivity>.keep() {
            scroll()
            val (picture, its) = says()
            Kept.inLanguage(name, picture, its.text, Misfits(english, its))
        }
        opensScreen(content, display, moments, isMoving = false, restores = false) {
            before()
            scroll()
            english = says().second
            if (before !== NOTHING) {
                runOnUiThread { changesLanguage(checkNotNull(activity), qualifier) }
                waitForIdle()
                keep()
            }
        }
        if (before === NOTHING) opensScreen(content, display, moments, isMoving = false, restores = false, "$qualifier-") { keep() }
    }

    @Suppress("DEPRECATION")
    private fun changesLanguage(activity: ComponentActivity, qualifier: String) {
        RuntimeEnvironment.setQualifiers("+$qualifier")
        val now = Configuration(activity.application.resources.configuration)
        activity.resources.updateConfiguration(now, activity.resources.displayMetrics)
        activity.window.decorView.dispatchConfigurationChanged(now)
    }

    private object Goes : InfiniteAnimationPolicy {
        override suspend fun <R> onInfiniteOperation(block: suspend () -> R): R = block()
    }

    /** What was found on a screen that has no picture of its own in the repository. */
    class Found(val says: String, val wrong: List<String>)

    /**
     * Looks at one screen after the other without comparing any with a picture. Each is written into the folder `looked-at` beside the pictures of
     * the run, so that somebody can go through them. It's much quicker than [looks] for hundreds of them.
     *
     * @param name what the picture of one is called.
     * @param last stands at the end of every screen. Another thread measures long words, so a screen can still grow after it was scrolled to its end.
     */
    protected fun <T> lookAt(all: List<T>, name: (T) -> String, display: Display = Display.Long, last: String? = null, content: @Composable (T) -> Unit): List<Found> {
        assumeTrue("whoever asks compares these with the English words", Kept.language == null)
        val found = ArrayList<Found>()
        if (all.isEmpty()) return found
        var at by mutableIntStateOf(0)
        screen({ key(at) { content(all[at]) } }, display) {
            for (one in all.indices) {
                at = one
                waitForIdle()
                mainClock.advanceTimeBy(1_000)
                waitForIdle()
                val owner = checkNotNull(onRoot().fetchSemanticsNode().root).semanticsOwner
                val (large, says) = runOnUiThread { drawn(checkNotNull(activity)) to Says(owner) }
                large.smaller(Display.PIXELS).write(Kept.lookedAt(name(all[one])))
                var words = says.text
                val wrong = says.wrong.toMutableList()
                // What is longer than even this display is scrolled, so that nothing of it goes unseen.
                var further = 0
                fun reads() {
                    waitForIdle()
                    mainClock.advanceTimeBy(1_000)
                    waitForIdle()
                    val more = runOnUiThread { Says(checkNotNull(onRoot().fetchSemanticsNode().root).semanticsOwner) }
                    words += more.text
                    wrong += more.wrong
                }
                fun goesToTheEnd() {
                    while (further++ < 20 && runOnUiThread { goesOn(checkNotNull(onRoot().fetchSemanticsNode().root).semanticsOwner.unmergedRootSemanticsNode) }) reads()
                }
                goesToTheEnd()
                val deadline = System.nanoTime() + 30_000_000_000
                while (last != null && last !in words && System.nanoTime() < deadline) {
                    Thread.sleep(20)
                    reads()
                    goesToTheEnd()
                }
                found += Found(words, wrong)
            }
        }
        return found
    }

    /** Scrolls the list of a page by most of a screen. False when it's at its end. */
    private fun goesOn(node: SemanticsNode): Boolean {
        val along = node.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
        val scrolls = node.config.getOrNull(SemanticsActions.ScrollBy)?.action
        if (along != null && scrolls != null && along.value() < along.maxValue()) return scrolls(0f, node.size.height * 0.8f)
        return node.children.any(::goesOn)
    }

    /** Compares a text with the one in `src/test/pictures`. Null when both are the same. `scripts/pictures.sh` writes it anew. */
    protected fun differs(name: String, text: String): String? = Kept.compare(name, text)

    /** The moment at which every picture is taken: 23 December 2026, 14:06 in Coordinated Universal Time. */
    protected val now get() = NOW

    /** The same moment on the clock that runs since the phone was started. */
    protected val steady get() = STEADY

    private fun look(name: String, display: Display, before: AndroidComposeUiTest<ComponentActivity>.() -> Unit, content: @Composable () -> Unit, language: String = ""): String? {
        var wrong: String? = null
        screen(content, display, language = language) {
            before()
            // A sheet has come up and stands.
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            val owner = checkNotNull(onRoot().fetchSemanticsNode().root).semanticsOwner
            val (large, says) = runOnUiThread { drawn(checkNotNull(activity)) to Says(owner) }
            val differs = Kept.compare(name, large, says.text)
            wrong = (says.wrong.map { "$name: $it" } + listOfNotNull(differs)).joinToString("\n").ifEmpty { null }
        }
        return wrong
    }

    /** The activity isn't in the manifest of the module, because no app may have it. */
    private fun knowsActivity(application: Application) {
        // As in the manifest of the app. Without it every view would begin at the left, also on a phone in Hebrew.
        application.applicationInfo.flags = application.applicationInfo.flags or ApplicationInfo.FLAG_SUPPORTS_RTL
        val activity = ActivityInfo().apply {
            applicationInfo = application.applicationInfo
            packageName = application.packageName
            name = ComponentActivity::class.java.name
            theme = android.R.style.Theme_Material_Light_NoActionBar
            // The page then changes its language where it stands. Otherwise Android would open it anew, without what was done on it.
            if (Kept.language != null) configChanges = -1
        }
        shadowOf(application.packageManager).addOrUpdateActivity(activity)
        // The app has this one in its manifest, for OnlyThisWindow.
        shadowOf(application).grantPermissions("android.permission.HIDE_OVERLAY_WINDOWS")
    }

    /** Opens or closes the keyboard while a screen is there, so that it covers [high] dp of this display. */
    protected fun AndroidComposeUiTest<ComponentActivity>.keyboard(display: Display, high: Int) {
        runOnUiThread { bars(checkNotNull(activity), display, high) }
        waitForIdle()
    }

    private fun bars(activity: ComponentActivity, display: Display, keyboard: Int = display.keyboard) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) throw IllegalStateException("the tests draw with the newest Android")
        fun pixels(dp: Int) = dp * Display.PIXELS
        val insets = WindowInsets.Builder()
            .setInsets(WindowInsets.Type.statusBars(), Insets.of(0, pixels(display.top), 0, 0))
            .setInsets(WindowInsets.Type.navigationBars(), Insets.of(0, 0, 0, pixels(display.bottom)))
            .setInsets(WindowInsets.Type.ime(), Insets.of(0, 0, 0, pixels(keyboard)))
            .setVisible(WindowInsets.Type.ime(), keyboard > 0)
            // Android's three buttons keep what is below them for themselves, and the line for gestures doesn't.
            .setInsets(WindowInsets.Type.tappableElement(), Insets.of(0, 0, 0, if (display.hasButtons) pixels(display.bottom) else 0))
            .build()
        val content = activity.findViewById<ViewGroup>(android.R.id.content)
        content.setOnApplyWindowInsetsListener { _, _ -> insets }
        content.requestApplyInsets()
    }

    /** Android draws nothing by itself in such a test. For what only happens while something is drawn. */
    protected fun AndroidComposeUiTest<ComponentActivity>.draw() {
        runOnUiThread { drawn(checkNotNull(activity)) }
        waitForIdle()
    }

    /** What is drawn so many dp from the left and from the top. */
    protected fun AndroidComposeUiTest<ComponentActivity>.colorAt(x: Int, y: Int): Int {
        val picture = runOnUiThread { drawn(checkNotNull(activity)) }
        return picture.pixels[y * Display.PIXELS * picture.width + x * Display.PIXELS]
    }

    private fun drawn(activity: ComponentActivity): Picture {
        val view = activity.window.decorView
        val bitmap = createBitmap(view.width, view.height)
        view.draw(Canvas(bitmap))
        val pixels = IntArray(bitmap.width * bitmap.height)
        bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height)
        return Picture(bitmap.width, bitmap.height, pixels)
    }
}

/** Hebrew in the form in which Android names resources for a language, with the direction from the right. */
private const val HEBREW = "iw-ldrtl-"

/** For a page that is looked at as it opens. */
private val NOTHING: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {}

private const val NOW = 1_798_034_760_000L
private const val STEADY = 86_400_000L

/** The pictures and texts in the repository, and what a run writes. */
internal object Kept {
    private val kept = File(System.getProperty("alfonso.pictures")!!)
    private val written = File(System.getProperty("alfonso.written")!!)

    /** In which language the pages are drawn, such as "de" or "zh-Hans". Null in English, and only then they are compared with the pictures. */
    val language = System.getProperty("alfonso.language").orEmpty().ifEmpty { null }
    private val makesNew = System.getProperty("alfonso.pictures.new") == "true"

    fun lookedAt(name: String) = File(written, "looked-at/$name.png")

    fun inLanguage(name: String, large: Picture, says: String, misfits: Misfits) {
        large.write(File(written, "large/$name.png"))
        large.smaller(Display.PIXELS).write(File(written, "new/$name.png"))
        File(written, "new/$name.txt").writeText(says)
        for ((kind, lines) in listOf("misfits" to misfits.lines, "stayed" to misfits.stayed)) {
            File(written, kind).mkdirs()
            File(written, "$kind/$name.txt").writeText(lines.joinToString("") { "$it\n" })
        }
    }

    /** Null when both are the same. */
    fun compare(name: String, text: String): String? {
        File(written, "new").mkdirs()
        File(written, "new/$name.txt").writeText(text)
        if (makesNew) return null
        val before = File(kept, "$name.txt")
        if (!before.isFile) return "$name has no text yet: scripts/pictures.sh"
        return if (before.readText() == text) null else "$name says something else.\n${firstDifference(before.readText(), text)}"
    }

    /** Null when both are as they were. */
    fun compare(name: String, large: Picture, says: String): String? {
        val small = large.smaller(Display.PIXELS)
        large.write(File(written, "large/$name.png"))
        small.write(File(written, "new/$name.png"))
        File(written, "new/$name.txt").writeText(says)
        if (makesNew) return null
        val picture = File(kept, "$name.png")
        val text = File(kept, "$name.txt")
        if (!picture.isFile || !text.isFile) return "$name has no picture yet: scripts/pictures.sh"
        val differs = Picture.read(picture).besides(small)
        val beside = File(written, "differs/$name.png")
        differs?.write(beside)
        val before = text.readText()
        return listOfNotNull(
            differs?.let { "$name looks different. Before, now, and where: $beside" },
            if (before == says) null else "$name says something else.\n${firstDifference(before, says)}",
        ).joinToString("\n").ifEmpty { null }
    }

    private fun firstDifference(before: String, now: String): String {
        val old = before.lines()
        val new = now.lines()
        val at = old.indices.firstOrNull { old[it] != new.getOrNull(it) } ?: old.size
        return "Line ${at + 1}, before: ${old.getOrNull(at)}\nnow: ${new.getOrNull(at)}"
    }
}
