package io.cortexkit.alfonso.page

import android.app.ActivityManager
import android.content.ComponentName
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Color
import android.os.Build
import android.os.Process
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.io.FileNotFoundException
import java.util.concurrent.CopyOnWriteArrayList
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Assert.fail
import org.junit.Test
import org.junit.runner.RunWith

/** The page's screen and its process, with the pages of the debug build. */
@RunWith(AndroidJUnit4::class)
class PageOnPhoneTest {
    private var open: Opened? = null
    private fun open(name: String, network: Boolean = true, fully: Boolean = false, leftOut: String? = null, state: PageState? = null, pages: SamplePages = SamplePages(context)) =
        Opened(name, network, fully, leftOut = leftOut, state = state, pages = pages).also { open = it }

    @After
    fun closeWhatIsOpen() {
        open?.takeIf { !it.closed }?.close()
        shell("cmd uimode night no")
    }

    private fun pid(process: String) = shell("pidof ${context.packageName}:$process").trim()
    private fun seesWords(words: String) = waitUntil("\"$words\" is on the screen", 40) { place(words) != null }

    @Test
    fun whatANormalPageNeedsWorks() {
        val page = open("harmless")
        page.waitForEnd()
        for (way in listOf("chart", "localStorage", "picture", "font")) assertEquals(way, "works", said().last { it.way == way }.result)
        // 50 of 317 real pages have a table of contents. Android must neither refuse these links nor ask the app about them.
        tap("Where the counts come from")
        waitUntil("the link has moved the page") { said().any { it.way == "link within the page" } }
        assertEquals("works", said().last { it.way == "link within the page" }.result)
        assertTrue(seen().none { it.what == "leaving" })
    }

    @Test
    fun aPageForADeskShrinksAndStaysWhiteInTheDark() {
        assumeTrue("this phone turns dark only after \"adb root\"", turnsDark())
        val page = open("desk")
        page.waitForEnd()
        val width = said().last { it.way == "width" }.detail
        assertTrue("wider than the phone: $width", width.substringBefore(" of ").toInt() > 900)
        fun middle(of: Bitmap) = of.getPixel(of.width / 2, of.height * 2 / 3)
        fun bar(of: Bitmap) = of.getPixel(4, of.height / 12)
        val found = { screenshot().let { "${it.width} by ${it.height}, page ${Integer.toHexString(middle(it))}, bar ${Integer.toHexString(bar(it))}" } }
        waitUntil("the page is white between a dark bar and a dark edge", found = found) {
            val picture = screenshot()
            middle(picture) == Color.WHITE && Color.luminance(bar(picture)) < 0.1f
        }
    }

    @Test
    fun aPageWithoutNetworkIsShownByAProcessThatHasNone() {
        val page = open("harmless", network = false)
        page.waitForLoad()
        waitUntil("only that one is left") { "page_alone" in processes() && "page" !in processes() }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val may = context.checkPermission(android.Manifest.permission.INTERNET, pid("page_alone").toInt(), Process.myUid())
            assertEquals(android.content.pm.PackageManager.PERMISSION_DENIED, may)
        }
        assertFalse("the first screen went without closing the page", page.closed)
        tap("Close")
        waitUntil("the app knows") { page.closed }
        waitUntil("the process has ended") { "page_alone" !in processes() }
        waitUntil("nothing is left") { leftByPages().isEmpty() }
        // The next one has network again.
        open("harmless").waitForEnd()
        assertTrue("page" in processes())
    }

    @Test
    fun aPageThatIsThereAtOnceBeginsInTheRightProcess() {
        openTestPage()
        val pages = SamplePages(context)
        val opening = onMain {
            Pages.files = pages
            Pages.open(TestPage.page!!, "harmless.html", "home-pc", "home-pc", isFromRight = false, object : PageEvents {
                override fun wish(wish: PageWish) = Unit
                override fun closed() = Unit
            }).also { pages.ready(it, "harmless", network = false, fully = false) }
        }
        waitUntil("it's there") { "page_alone" in processes() }
        assertFalse("the other one never begins", "page" in processes())
        onMain(opening::close)
        waitUntil("the process has ended") { "page_alone" !in processes() }
    }

    @Test
    fun aSentenceAboutThePageComesWithoutBeginningItAnew() {
        val page = open("harmless")
        page.waitForEnd()
        // The page can say everything before the browser says that it has finished loading.
        page.waitForLoad()
        onMain { page.opening.says("The file isn’t there anymore.") }
        seesWords("The file isn’t there anymore.")
        assertEquals("the page was loaded once", 1, seen().count { it.what == "finished" })
        onMain { page.opening.says(null) }
        waitUntil("it's gone again") { place("The file isn’t there anymore.") == null }
    }

    @Test
    fun aPageOpensBeforeAllItsFilesAreThere() {
        val pages = SamplePages(context).apply { hold("harbour.png") }
        val page = open("harmless", pages = pages)
        waitUntil("the chart is drawn although the picture is missing") { said().any { it.way == "chart" } }
        assertTrue(said().none { it.way == "picture" })
        assertEquals("what the page asks for comes first", "index.html", pages.asked.first())
        pages.release("harbour.png")
        page.waitForEnd()
        assertEquals("works", said().last { it.way == "picture" }.result)
    }

    @Test
    fun afterClosingNothingIsLeft() {
        val page = open("harmless")
        page.waitForEnd()
        assertTrue("the page has written something", leftByPages().isNotEmpty())
        val address = PageFileProvider.address(context, page.opening.number, SamplePages.FIRST_NUMBER)
        context.contentResolver.openFileDescriptor(address, "r")!!.close()

        tap("Close")
        waitUntil("the process has ended") { "page" !in processes() }
        waitUntil("the folder is gone") { leftByPages().isEmpty() }
        waitUntil("the app knows") { page.closed }
        assertEquals(listOf(page.opening.number), page.pages.over.toList())
        try {
            context.contentResolver.openFileDescriptor(address, "r")
            fail("the number of a closed page still leads to a file")
        } catch (_: FileNotFoundException) {
        }

        // The next one starts with nothing.
        open("harmless").waitForEnd()
        assertEquals("1", said().last { it.way == "localStorage" }.detail)
    }

    @Test
    fun aNewPageTakesThePlaceOfTheOld() {
        val first = open("harmless")
        first.waitForEnd()
        val before = pid("page")
        val second = open("desk")
        second.waitForEnd()
        assertTrue(first.closed)
        assertNotEquals("a process of its own", before, pid("page"))
        assertEquals("1", seen().count { it.what == "rules" }.toString())
    }

    @Test
    fun filesAreHandedOutOnlyByNumber() {
        val page = open("harmless")
        page.waitForEnd()
        val number = page.opening.number
        for (address in listOf("page/$number/99", "page/$number/0", "page/$number/-1", "page/$number/index.html", "page/${number + 1}/${SamplePages.FIRST_NUMBER}", "page/$number", "$number/0", "page/$number/0/0", "")) {
            try {
                context.contentResolver.openFileDescriptor(android.net.Uri.parse("content://${context.packageName}.page/$address"), "r")
                fail(address)
            } catch (_: FileNotFoundException) {
            }
        }
        try {
            context.contentResolver.openFileDescriptor(PageFileProvider.address(context, number, SamplePages.FIRST_NUMBER), "rw")
            fail("a page's file can be written to")
        } catch (_: FileNotFoundException) {
        }
        val packages = context.packageManager
        assertFalse(packages.resolveContentProvider("${context.packageName}.page", 0)!!.exported)
        assertFalse(packages.getActivityInfo(ComponentName(context, PageActivity::class.java), 0).exported)
        assertFalse(packages.getServiceInfo(ComponentName(context, PageService::class.java), 0).exported)
    }

    @Test
    fun theAppGoesOnWhileAPageIsOnTheScreen() {
        val heard = CopyOnWriteArrayList<Boolean>()
        Pages.onScreen = { heard += it }
        try {
            val page = open("harmless")
            page.waitForLoad()
            waitUntil("it's told that a page is there") { heard.lastOrNull() == true }
            shell("input keyevent KEYCODE_HOME")
            waitUntil("and that nobody sees it") { heard.lastOrNull() == false }
            page.close()
            assertEquals(listOf(true, false), heard.toList())
        } finally {
            Pages.onScreen = {}
        }
    }

    @Test
    fun aPageThatBreaksTakesOnlyItselfDown() {
        val page = open("crash")
        seesWords("The page stopped.")
        assertTrue(seen().any { it.what == "gone" && it.detail == "crashed=true" })
        assertFalse("the app knows of no end", page.closed)
        assertNotNull(TestPage.page)
        // Never by itself, but when the person wants it.
        assertEquals(1, seen().count { it.what == "started" })
        tap("Try again")
        waitUntil("it's there again") { seen().count { it.what == "started" } == 2 }
    }

    @Test
    fun aPageThatTakesAllMemoryTakesOnlyItselfDown() {
        val page = open("memory")
        waitUntil("the page's half has ended", 240) { seen().any { it.what == "gone" } }
        seesWords("The page stopped.")
        assertFalse(page.closed)
        assertTrue("page" in processes())
        assertEquals("the app is the same as before", Process.myPid(), shell("pidof ${context.packageName}").trim().toInt())
    }

    @Test
    fun aPageThatNeverEndsCanBeStopped() {
        val page = open("endless")
        page.waitForLoad()
        tap("Begin to count")
        waitUntil("it counts") { said().any { it.way == "endless" } }
        // Android notices only when somebody wants something of the page.
        val screen = screenshot()
        tap(screen.width / 2, screen.height * 2 / 3)
        seesWords("The page doesn’t answer.")
        tap("Stop")
        seesWords("The page stopped.")
        assertFalse(page.closed)
    }

    @Test
    fun aPageThatAnswersAgainIsLeftAlone() {
        open("endless").waitForLoad()
        tap("Count for a while")
        waitUntil("it counts") { said().any { it.way == "a while" } }
        val screen = screenshot()
        tap(screen.width / 2, screen.height * 2 / 3)
        seesWords("The page doesn’t answer.")
        waitUntil("the line goes by itself", 60) { place("The page doesn’t answer.") == null }
        assertTrue(seen().none { it.what == "gone" })
    }

    @Test
    fun theStatesBeforeThePage() {
        val page = open("harmless", state = PageState.Preparing)
        seesWords("Preparing the page on home-pc")
        onMain { page.opening.show(PageState.Failed("home-pc is busy.")) }
        seesWords("Couldn’t prepare this page.")
        seesWords("home-pc is busy.")
        tap("Try again")
        waitUntil("the app hears it") { PageWish.TRY_AGAIN in page.wishes }
        onMain { page.opening.show(PageState.Refused("The page is too large for this phone.")) }
        seesWords("This page can’t be shown.")
        assertTrue("asking again can't help", place("Try again") == null)
        assertTrue("no web view was made", seen().none { it.what == "rules" })
        onMain { page.pages.ready(page.opening, "harmless", network = true, fully = false) }
        page.waitForEnd()
    }

    @Test
    fun runningFullyIsAskedAboutOnce() {
        val page = open("harmless", leftOut = "styles.css was left out: the Fonso isn’t allowed to read it.")
        page.waitForEnd()
        seesWords("styles.css was left out: the Fonso isn’t allowed to read it.")
        tap("Run fully")
        seesWords("Run this page fully?")
        tap("Cancel")
        waitUntil("the sheet is gone") { place("Run this page fully?") == null }
        assertTrue(page.wishes.isEmpty())
        tap("Run fully")
        seesWords("Run this page fully?")
        // A tap that comes too quickly after the question doesn't count.
        Thread.sleep(700)
        val answers = place("Cancel")!!
        tap(screenshot().width - answers.centerX(), answers.centerY())
        waitUntil("the app remembers it") { page.wishes.toList() == listOf(PageWish.FULLY) }
        waitUntil("the page runs fully") { seen().any { it.what == "rules" && "fully=true" in it.detail } }
        waitUntil("nothing more to turn on") { place("3D and WebAssembly off") == null }
        seesWords("styles.css was left out: the Fonso isn’t allowed to read it.")
    }

    @Test
    fun whatTheAppDoesForThePage() {
        val page = open("harmless")
        page.waitForEnd()
        tap("More")
        tap("Share")
        waitUntil("share") { page.wishes.lastOrNull() == PageWish.SHARE }
        tap("More")
        tap("Save")
        waitUntil("save") { page.wishes.lastOrNull() == PageWish.SAVE }
        assertFalse(page.closed)
        tap("Source")
        waitUntil("the page is gone") { page.closed }
        assertEquals(PageWish.SOURCE, page.wishes.last())
    }

    @Test
    fun backClosesThePageAndNeverGoesBackInsideIt() {
        val page = open("harmless")
        page.waitForEnd()
        tap("Where the counts come from")
        waitUntil("the page has moved") { said().any { it.way == "link within the page" } }
        shell("input keyevent KEYCODE_BACK")
        waitUntil("the page is gone") { page.closed }
    }

    @Test
    fun aTurnedPhoneKeepsThePage() {
        val page = open("harmless")
        page.waitForEnd()
        try {
            shell("settings put system accelerometer_rotation 0")
            shell("settings put system user_rotation 1")
            waitUntil("the screen is wide") { screenshot().let { it.width > it.height } }
            seesWords("harmless.html")
            assertEquals("it wasn't loaded again", 1, seen().count { it.what == "started" })
            assertFalse(page.closed)
        } finally {
            shell("settings put system user_rotation 0")
            waitUntil("the screen is high again") { screenshot().let { it.width < it.height } }
        }
    }

    /** The half that shows the page can break, too. Android throws its screen away then, and the app's own one is there again. */
    @Test
    fun aPageWhoseProcessDiesInFrontIsClosed() {
        val page = open("harmless")
        page.waitForEnd()
        Process.killProcess(pid("page").toInt())
        waitUntil("the app knows that it's closed") { page.closed }
        assertNotNull(TestPage.page)
        // And another one can be opened.
        open("harmless").waitForEnd()
    }

    /** Android needs the memory while the person is in another app. */
    private fun leavesAndEnds(page: Opened) {
        page.waitForEnd()
        val before = pid("page")
        shell("input keyevent KEYCODE_HOME")
        // Before that, Android would throw the screen away with its process.
        waitUntil("Android has kept what the screen needs") { isKept("PageActivity") }
        waitUntil("Android has ended it") { Process.killProcess(before.toInt()); pid("page") != before }
        assertFalse(page.closed)
        TrialWatcher.log(context).delete()
    }

    @Test
    fun aPageThatAndroidHasEndedComesBackWithThePerson() {
        val page = open("harmless")
        leavesAndEnds(page)
        // As from the list of open apps: to the screen that lay on top.
        val task = context.getSystemService(ActivityManager::class.java).appTasks.first()
        // For five seconds after the home button, Android 10 lets no app do that.
        waitUntil("the page begins again") { task.moveToFront(); "page" in processes() }
        page.waitForEnd()
        assertEquals("nothing of the time before", "1", said().last { it.way == "localStorage" }.detail)
    }

    /** The icon leads to the app's own screen, and Android closes what lay over it. Without its process, the page can't say so. */
    @Test
    fun aPageThatAndroidHasEndedIsClosedWhenThePersonComesByTheIcon() {
        val page = open("harmless")
        leavesAndEnds(page)
        context.startActivity(
            Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER).setComponent(ComponentName(context, TestPage::class.java))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED),
        )
        waitUntil("the app knows that it's closed") { page.closed }
    }
}
