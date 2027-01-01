package io.cortexkit.alfonso.page

import android.app.Application
import android.content.Context
import android.content.Intent
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.os.Process
import androidx.webkit.WebViewCompat
import java.security.SecureRandom
import java.util.concurrent.CompletableFuture
import kotlin.concurrent.thread

/** Who has the files of the pages. */
interface PageFiles {
    /**
     * Wants file number [number] of the page that was opened as [opening]. [answer] takes the open file as soon as it's
     * there completely, or null when it won't come. It can be called from any thread, right away or later. What the
     * page asks for should come before the rest.
     */
    fun file(opening: Long, number: Long, answer: (ParcelFileDescriptor?) -> Unit)

    /** Nobody asks for a file of this opening any more. */
    fun closed(opening: Long)
}

/** Hears of a page while it's open. Everything arrives on the main thread. */
interface PageEvents {
    fun wish(wish: PageWish)
    fun closed()
}

/** One page on the screen. */
class PageOpening internal constructor(
    val number: Long, internal val events: PageEvents, private val isOfDemo: Boolean = false, private val start: (Class<out PageActivity>, nth: Int) -> Unit,
) {
    internal var state: PageState = PageState.Preparing
    internal var screen: IPageScreen? = null

    /** The screen for the process in which the page has to be shown, the one that was started, and how many there were before that one. */
    internal var wanted: Class<out PageActivity> = if (isOfDemo) PageWithoutNetworkActivity::class.java else PageActivity::class.java
    internal var started: Class<out PageActivity>? = null
    internal var nth = -1

    /** It lies below the newest one until that is there. */
    internal var before: IPageScreen? = null
    internal var visible = false

    /** A screen of it has been there. */
    internal var hasBegun = false
    internal var said: String? = null

    /** Main thread. Any state begins the page anew. */
    fun show(state: PageState) {
        // Nothing leaves the phone in the demo, so a page that would have network anywhere else has none here.
        val state = if (isOfDemo && state is PageState.Ready && state.network) state.withoutNetwork() else state
        this.state = state
        // Whether a page has network is known only when its list is there, and its first screen was opened before that.
        if (state is PageState.Ready) wanted = if (state.network) PageActivity::class.java else PageWithoutNetworkActivity::class.java
        // A screen that isn't there yet asks for all of this when it comes.
        screen?.let(::shows)
    }

    internal fun shows(screen: IPageScreen) {
        if (wanted == started) return screen.tell { show(state.written()) }
        // It has to be there first. Android makes no screen that another one has covered from the beginning, and it would come up when that one is closed.
        before = screen
        this.screen = null
        starts()
    }

    internal fun starts() {
        started = wanted
        nth += 1
        start(wanted, nth)
    }

    /** Main thread. A finished sentence below the page, for what has changed about it while it's open. The page itself stays as it is. */
    fun says(sentence: String?) {
        if (sentence == said) return
        said = sentence
        screen?.tell { says(sentence) }
    }

    /** Main thread. Takes the page away. [PageEvents.closed] comes when that has happened. */
    fun close() = Pages.close(this)
}

/**
 * The app's side of the pages. A page is shown by a process of its own (`:page`), because Android's web view keeps only
 * one half of itself apart. The other half, with the network and the graphics, runs in the process that shows the
 * page, and there it finds no core, no key and no chat.
 *
 * One page can be open at a time. All calls belong on the main thread.
 */
object Pages {
    /** Set once when the app starts, before a page is opened. */
    @Volatile
    var files: PageFiles? = null

    /** Hears whether a page is on the screen. The app itself isn't in front then, but has to go on working as if it were. */
    var onScreen: (Boolean) -> Unit = {}

    /**
     * Main thread. Whether the app's own screen can be seen, from its `onStart` to its `onStop`. A page lies over it, so it says that the page has gone.
     * When the process of a page dies while the page is on the screen, Android throws that screen away, and nobody else hears of it.
     */
    var appShows = false
        set(now) {
            field = now
            endsWithoutScreen()
        }

    private val main = Handler(Looper.getMainLooper())

    @Volatile
    private var current: PageOpening? = null

    /** The process that shows a page, or did a moment ago. */
    private var process: Living? = null
    private var waiting: (() -> Unit)? = null
    private var saidOnScreen = false

    /** Long enough for the screen to slide away. */
    private const val MILLISECONDS_TO_LEAVE = 1000L

    private class Living(val binder: IBinder, val number: Int)

    /**
     * Opens the screen of a page. It says "Preparing" until [PageOpening.show] says more. [detail] is the line below
     * the title, and [computer] the name of the computer that prepares it.
     * [isFromRight] is the direction of the app's own language. The process of the page has no other way to know it.
     * With [isOfDemo] the page has the demo's line above it, no way to another app and no network.
     */
    fun open(context: Context, title: String, detail: String, computer: String, isFromRight: Boolean, events: PageEvents, isOfDemo: Boolean = false): PageOpening {
        current?.let(::end)
        val number = SecureRandom().nextLong()
        val opening = PageOpening(number, events, isOfDemo) { screen, nth ->
            context.startActivity(
                Intent(context, screen)
                    // From the app itself it can only begin with this, and then it still lies over the page that was in front.
                    .apply { if (context is Application) addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) }
                    // A second one looks like the one that it takes the place of.
                    .apply { if (nth > 0) addFlags(Intent.FLAG_ACTIVITY_NO_ANIMATION) }
                    .putExtra(PageActivity.OPENING, number)
                    .putExtra(PageActivity.NTH, nth)
                    .putExtra(PageActivity.TITLE, title)
                    .putExtra(PageActivity.DETAIL, detail)
                    .putExtra(PageActivity.COMPUTER, computer)
                    .putExtra(PageActivity.FROM_RIGHT, isFromRight)
                    .putExtra(PageActivity.OF_DEMO, isOfDemo),
            )
        }
        current = opening
        val start = { if (current === opening) opening.starts() }
        val old = process
        if (old == null) {
            // Not at once: when the page is there already, the caller says so now, and then the right screen is the first one.
            main.post(start)
        } else {
            // A web view can delete what it has written only before it starts, so each page needs a new process. The old one may still be on its way out.
            waiting = start
            Process.killProcess(old.number)
        }
        return opening
    }

    /** Without a web view there is only the source. This doesn't load it. */
    fun canShow(context: Context): Boolean = WebViewCompat.getCurrentWebViewPackage(context) != null

    internal fun close(opening: PageOpening) {
        val screen = opening.screen
        end(opening)
        screen?.tell { close() }
    }

    /** From here on the number of the opening means nothing. */
    private fun end(opening: PageOpening) {
        if (current !== opening) return
        current = null
        waiting = null
        opening.screen = null
        opening.before?.tell { replaced() }
        opening.before = null
        tellOnScreen()
        files?.closed(opening.number)
        opening.events.closed()
        // The screen ends its process itself, but Android may tell it only many seconds later that it's gone. Until then the page would go on.
        val old = process ?: return
        main.postDelayed({ if (process === old) Process.killProcess(old.number) }, MILLISECONDS_TO_LEAVE)
    }

    /** The app's screen also shows for a moment under a page that is being dragged away. So the page's process has to be gone as well. */
    private fun endsWithoutScreen() {
        if (appShows && process == null && waiting == null) current?.takeIf { it.hasBegun && it.screen == null }?.let(::end)
    }

    /** The process of a screen that another one has taken the place of. */
    private fun endsSoon(old: Living) {
        main.postDelayed({ if (process?.number != old.number) Process.killProcess(old.number) }, MILLISECONDS_TO_LEAVE)
    }

    private fun tellOnScreen() {
        val now = current?.visible == true
        if (now == saidOnScreen) return
        saidOnScreen = now
        onScreen(now)
    }

    /** What arrives from the other process, on threads of Android's. */
    internal class Host(context: Context) : IPageHost.Stub() {
        private val app = context.applicationContext

        override fun attach(opening: Long, nth: Int, screen: IPageScreen): Boolean {
            val number = getCallingPid()
            main.post {
                if (process?.binder == screen.asBinder()) return@post
                val living = Living(screen.asBinder(), number)
                try {
                    living.binder.linkToDeath({ main.post { gone(living) } }, 0)
                } catch (_: android.os.RemoteException) {
                    return@post
                }
                // An earlier screen can say so late, when its process has only just begun.
                val its = of(opening, nth)
                if (its == null) of(opening)?.let { return@post screen.tell { replaced() } }
                process?.takeIf { it.number != number }?.let(::endsSoon)
                process = living
                its?.let {
                    it.screen = screen
                    it.hasBegun = true
                    it.before?.tell { replaced() }
                    it.before = null
                    screen.tell { says(it.said) }
                    it.shows(screen)
                }
            }
            return of(opening) != null
        }

        override fun visible(opening: Long, nth: Int, visible: Boolean) {
            main.post {
                // The word of a process that has died since can arrive after the news of its death, and nobody would take it back.
                of(opening, nth)?.let { it.visible = visible && it.screen != null }
                tellOnScreen()
            }
        }

        override fun wish(opening: Long, nth: Int, wish: Int) {
            main.post { PageWish.entries.getOrNull(wish)?.let { of(opening, nth)?.events?.wish(it) } }
        }

        override fun closed(opening: Long) {
            main.post { of(opening)?.let(::end) }
        }

        /** The process has ended: because the page was closed, or by itself, or because Android needed its memory. */
        private fun gone(living: Living) {
            if (process !== living) return
            // The opening stays. When the person comes back, Android makes the screen again, and it asks for its state.
            current?.let {
                it.screen = null
                it.visible = false
            }
            tellOnScreen()
            val stillOpen = current != null && waiting == null
            thread(name = "page-cleaner") {
                // A page that is still open belongs to a new process by now, which has cleaned up by itself before it began to write.
                if (!stillOpen) PageProcess.deleteWhatIsLeft(app)
                main.post {
                    if (process !== living) return@post
                    process = null
                    waiting?.also { waiting = null }?.invoke()
                    endsWithoutScreen()
                }
            }
        }
    }

    private fun of(number: Long): PageOpening? = current?.takeIf { it.number == number }
    private fun of(number: Long, nth: Int): PageOpening? = of(number)?.takeIf { it.nth == nth }

    /** The future ends with the open file, or with null. */
    internal fun file(opening: Long, number: Long): CompletableFuture<ParcelFileDescriptor?> {
        val answer = CompletableFuture<ParcelFileDescriptor?>()
        val source = files
        if (of(opening) == null || source == null) {
            answer.complete(null)
        } else {
            // When nobody waits any more, the file has to be closed here.
            source.file(opening, number) { file -> if (!answer.complete(file)) file?.close() }
        }
        return answer
    }
}

/** The other process can end at any moment. Then there's nobody left to tell, and its end is heard of in another way. */
internal inline fun <T : android.os.IInterface> T.tell(call: T.() -> Unit) {
    try {
        call()
    } catch (_: android.os.RemoteException) {
    }
}
