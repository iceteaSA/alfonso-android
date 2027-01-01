package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.host.Answer
import io.cortexkit.alfonso.host.Question

/** What [Core] needs from Android and from the clock. Tests bring a phone of their own. */
internal interface Phone {
    /** Stands still while the phone sleeps. The core counts its own life on the same one. */
    fun awake(): Long

    /** Goes on while the phone sleeps, and begins anew when the phone is started. */
    fun steady(): Long

    /** Unix milliseconds, as the phone shows them. */
    fun timeOfDay(): Long

    /** How often the phone was started. It says whether two readings of [steady] belong together. */
    fun starts(): Int

    /** Waits until somebody notifies [lock], which the caller holds, or until this moment on [awake]. `null` is no moment. */
    fun wait(lock: Any, until: Long?)

    /** Calls [then] exactly once, on a thread of its own. */
    fun ask(question: Question, then: (Answer) -> Unit)

    /** See [Core.isShownElsewhere]. */
    fun isShownElsewhere(isShown: Boolean)

    /** See [Core.isWorking]. */
    fun isWorking(works: Boolean)

    /** A demo is shown from now on, or not any more. As long as it is, Android is asked for nothing. */
    fun rests(rests: Boolean) = Unit

    /** The phone belongs to no account any more: deletes these keys, and drops the pictures in memory. Returns when it's done. */
    fun deleteTheOld(keys: List<String>)

    /** Ends this process at once. Android makes the screen again if it was in front. */
    fun end()
}

/** Takes lines for whoever looks for a mistake. No words of the person, no names and no keys. */
internal fun interface Record {
    fun line(text: String)
}
