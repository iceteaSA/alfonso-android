package io.cortexkit.alfonso

import android.app.LocaleManager
import android.content.Context
import android.content.res.Resources
import android.os.Build
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.CallConsent
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.State
import io.cortexkit.alfonso.navigation.Where
import java.security.SecureRandom

internal fun callLanguage(app: () -> String?, phone: () -> String?): String? = app() ?: phone()

internal fun callLanguage(context: Context): String? {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        val manager = context.getSystemService(LocaleManager::class.java)
        if (manager != null) {
            return callLanguage({ manager.applicationLocales[0]?.toLanguageTag() }, { manager.systemLocales[0]?.toLanguageTag() })
        }
    }
    // The app's resources can fall back to a translation that isn't the phone's first language.
    return Resources.getSystem().configuration.locales[0]?.toLanguageTag()
}

/**
 * Whether the page of a call lies over the other pages, and what may be seen of the app while the phone is locked. There's one for the process,
 * because a call outlives the activity. Only the main thread uses it.
 *
 * **It tells Android and the pages in the same moment,** and never waits for a page to be drawn: in the back nothing is drawn, and a call that ended
 * there must not leave the app before the lock.
 *
 * @param command tells the core what the person does.
 * @param hangUp ends a call on this phone without waiting for the core, and tells the core.
 * @param startCamera asks for the permission first.
 * @param language reads the current locale for a new call.
 * @param onLock called whenever [isLocked] has changed.
 */
@Stable
internal class CallPlace(
    private val command: (CallNumber, OnCall, (End) -> Unit) -> Unit, private val hangUp: (CallNumber) -> Unit, private val startCamera: (CallNumber) -> Unit,
    private val language: () -> String?,
    private val onLock: () -> Unit,
) {
    /** The page of the call as the core has made it last. */
    var page by mutableStateOf<CallPage?>(null)
        private set
    private var isOpen by mutableStateOf(false)
    private var starting: CallNumber? = null

    /** The phone leaves its account or a computer. That goes before everything, and it ends the call. */
    private var isLeaving by mutableStateOf(false)

    /** The page of the call lies over all others. */
    val isShown get() = isOpen && page?.call?.let { it != consent?.call } == true && !isLeaving

    /** The person has pressed "End call" for this one. */
    private var hungUp by mutableStateOf<CallNumber?>(null)

    /** A call that didn't begin, for whom it was, and what became of it. The page says it and then [hasRead]. */
    var refused by mutableStateOf<Pair<FonsoId, End>?>(null)
        private set

    /** The tap on the phone beside a name, and "Try again". Each has a number that nobody can guess and that never comes again. */
    fun begins(fonso: FonsoId) {
        refused = null
        val number = CallNumber(random.nextLong(), random.nextLong())
        starting = number
        opens()
        command(number, OnCall.Begin(fonso, language())) { ends(number, fonso, it) }
    }

    // ---- The question before the first call with a provider ----

    /** The core's question whether the person agrees to where their voice goes. */
    private var asks by mutableStateOf<CallConsent?>(null)

    /**
     * The person has agreed to this one, so it goes at once and no second tap gets through. The core takes only one anyway. When the computer's
     * voice was changed meanwhile, the same call brings another one, about another provider.
     */
    private var answered by mutableStateOf<CallConsent?>(null)
    private var discarded by mutableStateOf<CallNumber?>(null)

    /** The route is known, but no media or chat preparation has begun. */
    val consent get() = asks?.takeIf { it != answered && it.call != discarded && it.call != hungUp && !isLeaving }

    /** "Agree and call". */
    fun agrees(its: CallConsent) {
        if (its != consent || isLocked) return
        answered = its
        command(its.call, OnCall.Agree(its.provider)) { ends(its.call, its.fonso, it) }
    }

    /** "Not now", and whatever else puts the question away. There's no call then. */
    fun declines(its: CallConsent) {
        if (its != consent) return
        discarded = its.call
        if (starting == its.call) starting = null
        command(its.call, OnCall.Decline(its.provider)) {}
        // After "Try again" the old failure may still be on screen if the new page has not arrived.
        if (page == null || page?.call == its.call) hides()
    }

    private fun ends(call: CallNumber, fonso: FonsoId, end: End) {
        if (end == End.Done) return
        if (starting == call) starting = null
        refused = fonso to end
        // "Try again" was tapped on the page of the last one, and that is still there.
        if (page == null) hides()
    }

    fun hasRead() {
        refused = null
    }

    fun does(call: CallNumber, what: OnCall) = when {
        what is OnCall.Begin -> begins(what.fonso)
        what == OnCall.HangUp -> {
            hungUp = call
            hangUp(call)
        }
        what is OnCall.Camera && what.on -> startCamera(call)
        else -> command(call, what) {}
    }

    /** With no call it opens as soon as there is one. */
    fun opens() {
        isOpen = true
        tellsAndroid()
    }

    /** An alert can open a page under the call; setting up the desk's home shouldn't take its place. */
    fun navigationChanged(where: Where) {
        if (where.isAll && where.above.isEmpty() && where.sheet == null) return
        closes()
    }

    fun closes() {
        val selecting = consent?.call ?: page?.takeIf { it.state == State.Connecting }?.call ?: starting
        starting = null
        // The core discards route checks by number, even before it could show a page. For a call that already started this does nothing.
        if (selecting != null && selecting != discarded && selecting != hungUp) {
            discarded = selecting
            command(selecting, OnCall.NotNow) {}
        }
        hides()
    }

    private fun hides() {
        isOpen = false
        tellsAndroid()
    }

    /** What the core says now. */
    fun stands(now: CallPage?, isLeaving: Boolean, asks: CallConsent? = null) {
        // Also when the core has taken its question back without an answer: no call comes any more that the page could open with.
        if (now == null && (page != null || this.asks != null && asks == null)) isOpen = false
        if (isLeaving || (now?.call == starting && now?.state != State.Connecting)) starting = null
        page = now
        this.asks = asks
        this.isLeaving = isLeaving
        tellsAndroid()
    }

    /** The core hasn't said yet that this call is over, but on this phone it is. */
    fun hasHungUp(page: CallPage) = hungUp == page.call && page.state !is State.Over

    // ---- The locked phone ----

    /** The phone is locked, and the app stands before its lock with the page of the call. Nothing else of the app may be made. */
    var isLocked by mutableStateOf(false)
        private set

    /** Android may show the app before its lock. */
    private var standsBeforeLock = false
    private var android: ((Boolean) -> Unit)? = null

    /**
     * There's an activity, and this tells Android whether it may stand before the lock. It's called at once: a new one may not, until it's said.
     */
    fun follows(tells: (Boolean) -> Unit) {
        android = tells
        tells(standsBeforeLock)
    }

    /** Only a call that runs may. What a page offers after one that couldn't begin or that wants something is for the owner of the phone. */
    private fun tellsAndroid() {
        val may = isShown && page?.let { it.state !is State.Over || it.closesByItself } == true
        if (may == standsBeforeLock) return
        standsBeforeLock = may
        android?.invoke(may)
    }

    /**
     * The activity has left the screen. When it comes back, the phone may be locked, and the first picture that is drawn then must already be the
     * one for strangers. So the phone counts as locked until Android has said that it isn't.
     */
    fun isLeft() {
        if (standsBeforeLock) locks(true)
    }

    /**
     * Android says whether the phone is locked. When the app didn't stand before the lock, nobody can see it then, so nothing has to be hidden. Once
     * something is hidden, it stays so until the phone is unlocked, also when the call has ended meanwhile.
     */
    fun looks(isPhoneLocked: Boolean) = locks(isPhoneLocked && (standsBeforeLock || isLocked))

    private fun locks(now: Boolean) {
        if (now == isLocked) return
        isLocked = now
        onLock()
    }

    private companion object {
        val random by lazy(LazyThreadSafetyMode.NONE) { SecureRandom() }
    }
}
