package io.cortexkit.alfonso.sheets

import android.text.SpannableString
import android.text.Spanned
import android.text.style.LocaleSpan
import java.util.Locale

import android.app.Activity
import android.app.Application
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.Log
import io.cortexkit.alfonso.bridge.AskAndroid
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.PromptSheet
import io.cortexkit.alfonso.bridge.Prompt
import io.cortexkit.alfonso.bridge.devices.PromptFor
import io.cortexkit.alfonso.bridge.Sheet
import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.join.Ask
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.exchange.FilesInMemory
import io.cortexkit.alfonso.words.PromptWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.textsOf
import java.security.SecureRandom
import java.security.Signature
import java.util.concurrent.Executor
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.launch

/**
 * Opens what Android shows over the app for the core: the page for a finger, passkeys, Google's list of accounts, the browser, the dialogs
 * for files. It follows [Core.sheets] and answers each of them. A screen only has to hand on what comes back to it, see [result].
 *
 * Make one in `Application.onCreate`, on the main thread, before the first activity. It stays as long as the process.
 *
 * @param googleClient the Google client ID of the account service's web page. The service takes only a token that was made for that client.
 * @param opensOver whether a page may open over this screen of ours. Over the others it waits, as if the app weren't in front. When the answer for
 *   a screen changes while that one is in front, say [looksAgain].
 */
class AndroidPages(application: Application, private val core: Core, googleClient: String, opensOver: (Activity) -> Boolean) {
    private val main = application.mainExecutor

    /** One thread for looks that read files. It ends when nobody has signed in for ten seconds. */
    private val worker: Executor =
        ThreadPoolExecutor(1, 1, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { work -> Thread(work, "sheets") }
            .apply { allowCoreThreadTimeOut(true) }

    private val finger = AndroidFinger()
    private val accounts = AndroidAccounts(worker, googleClient)
    private val passkeys = AndroidPasskeys(worker)
    private val random = SecureRandom()
    private val files = AndroidFiles(FilesInMemory(application), application.contentResolver)
    private val browsers = AndroidBrowsers(application.packageManager, worker, main)
    private val desk = Desk<Activity>(MainThreadLater(Handler(Looper.getMainLooper()))) { Log.i("alfonso-sheets", it) }

    private val follower = Follower(desk, ::errand)

    private val screens = Screens(desk, opensOver)

    /** Partial recovery copies that Android couldn't delete. The core doesn't need to know about them. */
    val leftBehind get() = files.leftBehind

    fun unfinishedCopiesAreKnown() = files.areKnown()

    init {
        application.registerActivityLifecycleCallbacks(screens)
        CoroutineScope(main.asCoroutineDispatcher()).apply {
            launch { core.sheets.collect(follower::sheetsAre) }
            launch { core.featureSheets.collect { follower.wasAsked(it, core.sheets.value) } }
        }
    }

    /** `opensOver` says something else now for the screen that is in front. */
    fun looksAgain() = screens.looks()

    /** The browser has come back with this address. It can be from any app and hold anything, and the core decides what it's worth. */
    fun returned(address: String?) {
        if (address == null) return
        desk.addressCame()
        core.command(Kind.Joining(OnJoining.Returned(Secret(address))))
    }

    /**
     * What comes back from a dialog for a file. **Every screen over which a page may open calls this in its `onActivityResult`,** with
     * exactly what it got. Without it, the core would hear that the file wasn't saved, and an empty one would stay behind.
     *
     * @return false when it's for somebody else.
     */
    fun result(request: Int, result: Int, data: Intent?): Boolean = files.result(request, result, data)

    /** The form owns this choice. Without that form, a late result must not open the file. */
    fun chooseKeyFile(
        screen: Activity, most: Long, isOpen: () -> Boolean, accepts: (ByteArray) -> Boolean,
        reading: () -> Unit, closed: () -> Unit, finished: (String?, ByteArray?) -> Unit,
    ) {
        files.open(screen, FileAsk.Existing) { said ->
            if (!isOpen() || said == DialogSays.Closed) closed()
            else if (said is DialogSays.Chosen) {
                reading()
                said.file.read(most) { bytes ->
                    if (bytes == null || !isOpen()) {
                        bytes?.fill(0)
                        finished(null, null)
                    } else worker.execute {
                        val name = try {
                            if (accepts(bytes)) said.file.displayName()?.takeIf { it.isNotBlank() } else null
                        } catch (_: Exception) {
                            null
                        }
                        main.execute {
                            if (name != null && isOpen()) finished(name, bytes)
                            else {
                                bytes.fill(0)
                                finished(null, null)
                            }
                        }
                    }
                }
            } else finished(null, null)
        }
    }

    private fun errand(sheet: Sheet): Errand<Activity> = when (sheet) {
        is PromptSheet -> {
            // A removal can only ask again from its own page, not from an Android retry of the old check.
            val retry = (sheet as? Sheet.SignApproval)?.what != Prompt.Account(PromptFor.RemoveComputer)
            FingerErrand(sheet.number, kindOf(sheet), sheet.forFinger(), finger, retryInterruptions = retry) { wordsOf(sheet, it) }
        }
        is Sheet.SignIn -> when (val ask = sheet.ask) {
            is Ask.Passkey -> AccountErrand(sheet.number, AccountAsk.Passkey(ask.options), accounts, sheet::answer)
            is Ask.Google -> AccountErrand(sheet.number, AccountAsk.Google(ask.nonce), accounts, sheet::answer)
            is Ask.OpenBrowser -> BrowserErrand(sheet.number, ask.url, browsers, sheet::answer)
        }
        is Sheet.ForAFeature -> when (val what = sheet.what) {
            is AskAndroid.Passkey -> PasskeyErrand(sheet.number, what.ask, passkeys, random::nextBytes, sheet::answer)
            is AskAndroid.SaveFile -> SaveErrand(sheet.number, what.name, what.bytes.bytes.array, files, sheet::answer)
            is AskAndroid.OpenFile -> OpenErrand(sheet.number, what.most, files, sheet::answer)
        }
    }
}

private fun kindOf(sheet: PromptSheet) = when (sheet) {
    is Sheet.CheckPerson -> "check"
    is Sheet.CheckAdding -> "check for a new computer"
    is Sheet.CheckFor -> "check for a page"
    is Sheet.CheckToRun -> "check to run"
    is Sheet.SignApproval -> "signature"
}

/** Written when the page opens, in the language that the screen has then. */
private fun wordsOf(sheet: PromptSheet, screen: Activity): FingerWords {
    val texts = textsOf(screen.resources)
    val page = PromptWords.page(sheet)
    val title = texts.write(page.title)
    val language = page.titleLanguage?.takeUnless { it == screen.getString(R.string.app_language) }
    val spoken = if (language == null || title.isEmpty()) title else SpannableString(title).apply {
        setSpan(LocaleSpan(Locale.forLanguageTag(language)), 0, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
    }
    return FingerWords(spoken, page.second?.let(texts::write), page.text?.let(texts::write), screen.getString(R.string.cancel))
}

private fun PromptSheet.forFinger() = object : FingerSheet {
    override fun begin(then: (Signature?) -> Unit) = open(then)
    override fun confirmed(signature: Signature) = this@forFinger.confirmed(signature)
    override fun cancelled() = this@forFinger.cancelled()
    override fun failed() = this@forFinger.failed()
    override fun noScreenLock() = this@forFinger.notPossible(NoCheck.NoScreenLock)
    override fun notNow() = this@forFinger.notPossible(NoCheck.Other)
}

/**
 * Tells the desk of our own screens. Google's libraries bring some of their own, which run in our process and lie over ours, and those
 * must not count.
 */
private class Screens(private val desk: Desk<Activity>, private val opensOver: (Activity) -> Boolean) : Application.ActivityLifecycleCallbacks {
    /** Our own one in front, and the one of which the desk knows. They differ while no page may open over it. */
    private var inFront: Activity? = null
    private var known: Activity? = null

    private fun isOurs(activity: Activity) = activity.javaClass.name.startsWith("io.cortexkit.alfonso.")

    fun looks() {
        val now = inFront?.takeIf(opensOver)
        if (now === known) return
        known?.let(desk::paused)
        known = now
        now?.let(desk::resumed)
    }

    override fun onActivityResumed(activity: Activity) {
        if (!isOurs(activity)) return
        inFront = activity
        looks()
    }

    override fun onActivityPaused(activity: Activity) {
        if (inFront !== activity) return
        inFront = null
        looks()
    }

    override fun onActivityDestroyed(activity: Activity) {
        if (isOurs(activity)) desk.destroyed(activity)
    }

    override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) = Unit
    override fun onActivityStarted(activity: Activity) = Unit
    override fun onActivityStopped(activity: Activity) = Unit
    override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
}

private class MainThreadLater(private val handler: Handler) : Later {
    override fun after(milliseconds: Long, action: Runnable) {
        handler.postDelayed(action, milliseconds)
    }

    override fun cancel(action: Runnable) = handler.removeCallbacks(action)
}
