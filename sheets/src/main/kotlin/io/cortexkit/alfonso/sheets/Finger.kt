package io.cortexkit.alfonso.sheets

import java.security.Signature

/** Android's page for a finger, a face or the screen lock. Tests play it. */
internal interface FingerPage<in S> {
    /**
     * Opens it. [says] hears how it has ended.
     *
     * @return closes it. Android then says [FingerSays.Ended], too.
     */
    fun open(screen: S, words: FingerWords, signature: Signature, says: (FingerSays) -> Unit): () -> Unit
}

/** Finished texts. */
internal class FingerWords(val title: CharSequence, val second: String?, val text: String?, val cancel: String)

internal sealed interface FingerSays {
    /** It's the person, as Android's page says. The [signature] has to show it. */
    class Passed(val signature: Signature?) : FingerSays

    /** Android's number for the end. */
    class Ended(val number: Int) : FingerSays
}

/** What the end of Android's page means. */
internal enum class FingerEnd { Cancelled, NobodyDecided, Failed, NoScreenLock, NotNow }

/**
 * Android's numbers for the end, from `BiometricPrompt`. They are written down here because Android keeps the one for the button to itself,
 * and because older versions don't know all of the names.
 */
internal object FingerNumber {
    const val HARDWARE_UNAVAILABLE = 1
    const val TIMEOUT = 3
    const val CANCELED = 5
    const val LOCKOUT = 7
    const val LOCKOUT_PERMANENT = 9
    const val USER_CANCELED = 10
    const val NO_BIOMETRICS = 11
    const val NO_HARDWARE = 12
    const val NEGATIVE_BUTTON = 13
    const val NO_DEVICE_CREDENTIAL = 14
}

internal fun fingerEnd(number: Int): FingerEnd = when (number) {
    FingerNumber.USER_CANCELED, FingerNumber.NEGATIVE_BUTTON, FingerNumber.TIMEOUT -> FingerEnd.Cancelled
    // The phone was turned, somebody has called, or another app has come to the front.
    FingerNumber.CANCELED -> FingerEnd.NobodyDecided
    // The screen lock counts, too, so without a finger or a sensor this only comes when there's no lock either.
    FingerNumber.NO_BIOMETRICS, FingerNumber.NO_DEVICE_CREDENTIAL, FingerNumber.NO_HARDWARE -> FingerEnd.NoScreenLock
    FingerNumber.HARDWARE_UNAVAILABLE -> FingerEnd.NotNow
    // After too many wrong fingers, Android has said so itself. The others are faults of the sensor.
    FingerNumber.LOCKOUT, FingerNumber.LOCKOUT_PERMANENT -> FingerEnd.Failed
    else -> FingerEnd.Failed
}

/** The core's side of such a sheet, see `PromptSheet` in `bridge/`. */
internal interface FingerSheet {
    /** A new signature for each page. Null when there's none, and then the core has its answer already. */
    fun begin(then: (Signature?) -> Unit)

    fun confirmed(signature: Signature)
    fun cancelled()
    fun failed()
    fun noScreenLock()
    fun notNow()
}

/** A page for a finger opens again so often when nobody has decided, and then it has failed. */
private const val MOST_AGAIN = 2

/** Android checks the person. */
internal class FingerErrand<S>(
    override val number: Long,
    override val kind: String,
    private val sheet: FingerSheet,
    private val android: FingerPage<S>,
    private val retryInterruptions: Boolean = true,
    private val words: (S) -> FingerWords,
) : Errand<S> {
    override fun open(screen: S, opening: Opening) = sheet.begin { signature ->
        when {
            signature == null -> opening.ended(End.Decided("no signature to begin with") {})
            !opening.mayShow() -> opening.ended(if (retryInterruptions) End.NotShown else gaveUp("not in front"))
            else -> try {
                val close = android.open(screen, words(screen), signature) { opening.ended(end(it)) }
                opening.shown(Shown.WithScreen, close)
            } catch (e: RuntimeException) {
                opening.ended(gaveUp(nameOf(e)))
            }
        }
    }

    private fun end(says: FingerSays): End = when (says) {
        // Whether it was the person, the signature says and not Android's page.
        is FingerSays.Passed ->
            if (says.signature == null) gaveUp("passed without a signature") else End.Decided("passed") { sheet.confirmed(says.signature) }
        is FingerSays.Ended -> when (fingerEnd(says.number)) {
            // Nobody has pressed anything when the time is over, and a removal goes on then.
            FingerEnd.Cancelled -> if (says.number == FingerNumber.TIMEOUT && !retryInterruptions) undecided(says.number) else End.Decided("cancelled", says.number, tell = sheet::cancelled)
            FingerEnd.Failed -> End.Decided("failed", says.number, tell = sheet::failed)
            FingerEnd.NoScreenLock -> End.Decided("no screen lock", says.number, tell = sheet::noScreenLock)
            FingerEnd.NotNow -> if (!retryInterruptions) End.Decided("not now", says.number, tell = sheet::notNow) else End.Undecided(
                "not now", says.number, most = 1, waitsForReturn = false, End.Decided("not now", says.number, tell = sheet::notNow),
            )
            FingerEnd.NobodyDecided -> undecided(says.number)
        }
    }

    private fun undecided(said: Int?): End {
        val interrupted = End.Decided("nobody has decided", said, tell = sheet::failed)
        if (!retryInterruptions) return interrupted
        return End.Undecided("nobody has decided", said, MOST_AGAIN, waitsForReturn = true, End.Decided("nobody has decided, and that's enough", said, tell = sheet::failed))
    }

    override fun lost() = undecided(null)
    override fun gaveUp(name: String) = End.Decided(name, null, tell = sheet::failed)
}
