package io.cortexkit.alfonso.page

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.content.res.Configuration
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.Process
import android.view.View
import android.view.WindowManager
import android.widget.PopupMenu
import kotlin.concurrent.thread

/**
 * Shows one page of a Fonso, in the process `:page`. The process begins with it and ends with it.
 *
 * It knows its opening only by a number, and hears from the app what to show (PageState).
 */
open class PageActivity : Activity() {
    private val main = Handler(Looper.getMainLooper())
    private val opening by lazy { intent.getLongExtra(OPENING, 0) }
    private val nth by lazy { intent.getIntExtra(NTH, 0) }
    private val isOfDemo by lazy { intent.getBooleanExtra(OF_DEMO, false) }
    private lateinit var screen: PageScreen

    private var host: IPageHost? = null
    private var isReplaced = false
    private var ready = false
    private var seen = false
    private var state: PageState = PageState.Preparing
    private var said: String? = null

    private var browser: PageBrowser? = null
    private var rules: PageRules? = null
    private var stopped = false
    private var answers = true
    private val noAnswer = Runnable {
        answers = false
        showNotes()
    }
    private var sheet: PageSheet? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        alive++
        if (isOfDemo) leavesNoPicture()
        makeScreen()
        bindService(Intent(this, PageService::class.java), connection, Context.BIND_AUTO_CREATE or Context.BIND_IMPORTANT)
        thread(name = "page-start") {
            PageProcess.prepare(this)
            main.post {
                ready = true
                // Only a page waits for this. Everything else is shown already, and a button that was made anew forgets the finger on it.
                if (state is PageState.Ready) show()
            }
        }
    }

    override fun onStart() {
        super.onStart()
        seen = true
        browser?.view?.onResume()
        host?.tell { visible(opening, nth, true) }
    }

    override fun onStop() {
        super.onStop()
        seen = false
        // A page that nobody sees plays nothing and moves nothing.
        browser?.view?.onPause()
        host?.tell { visible(opening, nth, false) }
    }

    override fun onDestroy() {
        super.onDestroy()
        sheet?.dismiss()
        closeBrowser()
        main.removeCallbacks(noAnswer)
        unbindService(connection)
        alive--
        // The next page needs a process that has never shown one. And the memory of a web view comes back in no other way.
        if (alive == 0) Process.killProcess(Process.myPid())
    }

    override fun finish() {
        super.finish()
        // Said now and not when Android takes the screen away, because that can be many seconds later.
        browser?.view?.onPause()
        if (!isReplaced) host?.tell { closed(opening) }
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        // The colors and sizes of our own parts can be others now. The page moves over as it is.
        makeScreen()
        show()
    }

    private val connection = object : ServiceConnection {
        override fun onServiceConnected(name: ComponentName, binder: IBinder) {
            val app = IPageHost.Stub.asInterface(binder)
            host = app
            var known = false
            app.tell { known = attach(opening, nth, fromTheApp) }
            // The app has started anew since, or the page was closed there.
            if (!known) return finish()
            app.tell { visible(opening, nth, seen) }
        }

        override fun onServiceDisconnected(name: ComponentName) {
            host = null
        }
    }

    private val fromTheApp = object : IPageScreen.Stub() {
        override fun show(state: Bundle) {
            state.classLoader = PageActivity::class.java.classLoader
            main.post {
                closeBrowser()
                this@PageActivity.state = state.readPageState()
                show()
            }
        }

        override fun says(sentence: String?) {
            main.post {
                said = sentence
                showNotes()
                // It comes while somebody reads the page. Android's newer way for this speaks only when a text changes in its place, and this one is new.
                @Suppress("DEPRECATION")
                if (sentence != null && browser != null) window.decorView.announceForAccessibility(sentence)
            }
        }

        override fun replaced() {
            main.post {
                isReplaced = true
                finish()
                @Suppress("DEPRECATION") // The newer one needs Android 14. The other screen lies over this one already and looks the same.
                overridePendingTransition(0, 0)
            }
        }

        override fun close() {
            main.post { finish() }
        }
    }

    private val actions = object : PageScreen.Actions {
        override fun source() {
            host?.tell { wish(opening, nth, PageWish.SOURCE.ordinal) }
            finish()
        }

        override fun more(anchor: View) {
            PopupMenu(this@PageActivity, anchor).run {
                menu.add(R.string.page_share).setOnMenuItemClickListener { wish(PageWish.SHARE) }
                menu.add(R.string.page_save).setOnMenuItemClickListener { wish(PageWish.SAVE) }
                show()
            }
        }

        private fun wish(wish: PageWish): Boolean {
            host?.tell { wish(opening, nth, wish.ordinal) }
            return true
        }

        override fun close() = finish()

        override fun fully() = ask {
            PageSheet.fully(this@PageActivity) {
                val now = state as? PageState.Ready ?: return@fully
                host?.tell { wish(opening, nth, PageWish.FULLY.ordinal) }
                closeBrowser()
                state = PageState.Ready(now.files, now.entry, now.network, fully = true, now.leftOut, now.detail)
                show()
            }
        }

        override fun stop() {
            browser?.stop()
        }

        override fun leavesDemo() {
            host?.tell { wish(opening, nth, PageWish.LEAVE_DEMO.ordinal) }
            finish()
        }
    }

    /** The demo is gone without a trace once somebody leaves it, and this page may be the last one that Android's list of apps has seen of it. */
    private fun leavesNoPicture() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) setRecentsScreenshotEnabled(false)
        else window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
    }

    private fun ask(make: () -> PageSheet) {
        // One question at a time. A page could ask again and again, and move the address away under the person's finger.
        if (sheet?.isShowing == true || isFinishing) return
        sheet = make().also {
            it.window?.decorView?.goesOurWay()
            it.show()
        }
    }

    /** Every window would take the direction of the phone's language. The small menu takes that of the button at which it opens. */
    private fun View.goesOurWay() {
        layoutDirection = if (intent.getBooleanExtra(FROM_RIGHT, false)) View.LAYOUT_DIRECTION_RTL else View.LAYOUT_DIRECTION_LTR
    }

    private fun makeScreen() {
        window.decorView.goesOurWay()
        screen = PageScreen(this, intent.getStringExtra(TITLE).orEmpty(), intent.getStringExtra(DETAIL).orEmpty(), isOfDemo, actions)
        setContentView(screen)
    }

    private fun show() {
        if (isFinishing) return
        when (val now = state) {
            PageState.Preparing -> screen.showPreparing(intent.getStringExtra(COMPUTER).orEmpty())
            is PageState.Refused -> screen.showMessage(R.string.page_cannot_show, now.reason, null)
            is PageState.Failed -> screen.showMessage(R.string.page_not_prepared, now.reason) {
                host?.tell { wish(opening, nth, PageWish.TRY_AGAIN.ordinal) }
            }
            is PageState.Ready -> when {
                stopped -> screen.showMessage(R.string.page_stopped, getString(R.string.page_stopped_do)) {
                    stopped = false
                    show()
                }
                !ready -> screen.showPreparing(intent.getStringExtra(COMPUTER).orEmpty())
                else -> showPage(now)
            }
        }
    }

    private fun showPage(page: PageState.Ready) {
        val open = browser ?: try {
            val kind = PageBrowser.kind(this) ?: return actions.source()
            val wanted = PageRules(page.files, page.entry, page.network, page.fully, kind)
            val rules = PageWatcher.current?.rules(wanted) ?: wanted
            this.rules = rules
            PageBrowser(this, rules, { PageFileStream.of(applicationContext, opening, it) }, fromThePage).also {
                browser = it
                it.load()
            }
        } catch (e: RuntimeException) {
            // Android throws different ones when its web view is missing, being updated just now, or broken. Then there is only the source.
            PageWatcher.saw("no web view") { e.toString() }
            return actions.source()
        }
        page.detail?.let(screen::showDetail)
        screen.showPage(open.view)
        showNotes()
    }

    private fun showNotes() {
        val page = state as? PageState.Ready ?: return
        if (browser == null) return
        screen.showNotes(PageNote.below(rules ?: return, page.leftOut, answers, said))
    }

    private val fromThePage = object : PageBrowser.Events {
        override fun wantsToLeave(target: PageTarget) = if (isOfDemo) staysInDemo() else ask {
            PageSheet.leave(this@PageActivity, target) {
                try {
                    startActivity(inTheBrowser(target))
                } catch (_: ActivityNotFoundException) {
                    // A phone without a browser can't open it, and says so by doing nothing.
                }
            }
        }

        override fun answers(answers: Boolean) {
            if (answers) {
                main.removeCallbacks(noAnswer)
                this@PageActivity.answers = true
                showNotes()
            } else if (this@PageActivity.answers && !main.hasCallbacks(noAnswer)) {
                // Android calls it after a few seconds, and many a page that computes something is back a moment later.
                main.postDelayed(noAnswer, MILLISECONDS_WITHOUT_ANSWER)
            }
        }

        override fun stopped() {
            // Android wants the web view gone, but not while it is still telling about it.
            main.post {
                closeBrowser()
                stopped = true
                show()
            }
        }
    }

    /** Says below the page why a link of it leads nowhere. */
    private fun staysInDemo() {
        said = getString(R.string.page_demo)
        showNotes()
        @Suppress("DEPRECATION") // Android's newer way speaks only when a text changes in its place, and this one is new.
        window.decorView.announceForAccessibility(said)
    }

    /** The sheet says "in your browser". Without the selector, another app that has claimed the host would get it. */
    private fun inTheBrowser(target: PageTarget) = Intent(Intent.ACTION_VIEW, Uri.parse(target.address)).apply {
        addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        selector = Intent(Intent.ACTION_VIEW, Uri.fromParts("https", "", null)).addCategory(Intent.CATEGORY_BROWSABLE)
    }

    private fun closeBrowser() {
        main.removeCallbacks(noAnswer)
        answers = true
        stopped = false
        rules = null
        val old = browser ?: return
        browser = null
        (old.view.parent as? android.view.ViewGroup)?.removeView(old.view)
        old.destroy()
    }

    internal companion object {
        const val OPENING = "opening"
        const val NTH = "nth"
        const val TITLE = "title"
        const val DETAIL = "detail"
        const val COMPUTER = "computer"
        const val FROM_RIGHT = "from-right"
        const val OF_DEMO = "of-demo"
        private const val MILLISECONDS_WITHOUT_ANSWER = 10_000L

        /** How many of them this process has. A second one can be there for a moment when a person opens two pages quickly. */
        private var alive = 0
    }
}

/** The same in the process that Android keeps away from the network. For the page of a Fonso that has none. */
class PageWithoutNetworkActivity : PageActivity()
