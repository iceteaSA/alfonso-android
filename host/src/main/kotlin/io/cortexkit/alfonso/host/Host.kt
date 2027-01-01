package io.cortexkit.alfonso.host

import android.app.Application
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings

/**
 * What only Android can do for the app's core: keys that never leave the phone, the
 * networks, and the life of the app. It answers and reports, and decides nothing.
 *
 * Make one in `Application.onCreate`, on the main thread, before the first activity
 * starts. It stays as long as the process.
 *
 * @param onSignal gets the signals, from the first answer to [Question.OpeningState]
 *   on. It is called on the main thread and must return at once. A signal can arrive
 *   a moment before that first answer does, and is newer all the same.
 */
class Host internal constructor(
    private val application: Application,
    onSignal: (Signal) -> Unit,
    storage: KeyStorage,
    pause: (Long) -> Unit,
) {
    constructor(application: Application, onSignal: (Signal) -> Unit) :
        this(application, onSignal, AndroidKeyStorage(application), Thread::sleep)

    private val main = Handler(Looper.getMainLooper())
    private val signals = PhoneSignals(MainThreadLater(main), onSignal)
    private val networks = AndroidNetworks(application, main, signals::networkIs)
    private val keys = Keys(storage, pause)
    private val questions = QuestionThread(::answer)
    private val life = AndroidLife(application, signals, onScreenStarted = { if (!isResting) questions.run(networks::listen) })

    private val guards = AndroidGuards(application, signals)

    private val isResting get() = guards.isResting

    init {
        life.listen()
        guards.listen()
    }

    /** Calls [then] exactly once, on the thread that answers all questions. As long as [then] runs, the next one waits. */
    fun ask(question: Question, then: (Answer) -> Unit) = questions.ask(question, then)

    /**
     * Another process of the app shows a screen now, or doesn't any more. Android tells this process nothing of it, and without a word the
     * app would count as in the back. Main thread. Whoever says it has to say `false` also when that process has died.
     */
    fun isShownElsewhere(isShown: Boolean) = signals.isShownElsewhere(isShown)

    /**
     * Something has to reach a computer from now on although nobody may look at the app: a job of Android for what waits, or a call that goes on
     * in the back. As long as that lasts, the networks are told as in front, because what the core knows of them can be hours old, and nothing
     * gets out over a proxy that isn't there any more.
     *
     * To be said before the work begins and once more, with `false`, at its end. **It's counted:** when two overlap, the end of the first one
     * silences nothing. When the core knows another network than the present one, that is told before this returns.
     */
    fun isWorking(works: Boolean) {
        if (works) questions.run(networks::listen)
        signals.isWorking(works)
    }

    /**
     * The app shows its demo from now on, or doesn't any more. As long as it does, nobody needs to know anything about this phone, so Android isn't
     * asked for the networks, for a permission or for the lock. Only the way to the front and to the back is told as always. Afterwards the next
     * [Question.OpeningState] says how everything is by then. From any thread.
     */
    fun rests(rests: Boolean) {
        guards.isResting = rests
    }

    /** For tests, which make more than one host in one process. */
    internal fun stop() {
        life.stop()
        guards.stop()
        questions.run(networks::stop)
    }

    private fun answer(question: Question): Answer = when (question) {
        Question.OpeningState -> openingState()
        is Question.WrapKey -> keys.wrap(question.key)
        is Question.UnwrapKey -> keys.unwrap(question.wrapped)
        is Question.MakeReleaseKey -> keys.makeRelease(question.name, question.challenge)
        is Question.SignReleaseProof -> keys.signRelease(question.name, question.challenge)
        Question.ListReleaseKeys -> keys.listRelease()
        is Question.DeleteKey -> keys.delete(question.name)
        is Question.LookAtApprovalKey -> keys.lookAtApproval(question.name)
        is Question.MakeApprovalKey -> keys.makeApproval(question.name, question.challenge)
        is Question.BeginApproval -> keys.beginApproval(question.name)
        is Question.FinishApproval -> keys.finishApproval(question.begun, question.message)
        Question.BeginCheck -> keys.beginCheck()
        is Question.FinishCheck -> keys.finishCheck(question.begun)
        is Question.MakeTapKey -> keys.makeTap(question.name, question.challenge)
        is Question.SignByTap -> keys.signByTap(question.name, question.message)
    }

    private fun openingState(): Answer = try {
        networks.listen()
        val given = Settings.Global.getString(application.contentResolver, Settings.Global.DEVICE_NAME)
        val names = GivenNames(given, Build.MANUFACTURER, Build.MODEL)
        signals.openingState(names, guards.isLocalNetworkAllowed(), networks::read)
    } catch (e: Throwable) {
        signals.openingFailed()
        throw e
    }
}

private class MainThreadLater(private val handler: Handler) : Later {
    override fun after(milliseconds: Long, action: Runnable) {
        handler.postDelayed(action, milliseconds)
    }

    override fun cancel(action: Runnable) = handler.removeCallbacks(action)
}
