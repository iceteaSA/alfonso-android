package io.cortexkit.alfonso.bridge

internal enum class Verdict {
    Fine,

    /** The core can't be helped from inside. The process has to end and start again. */
    Restart,

    /** The same, but that was tried just before. Only the person starts again now. */
    GiveUp,
}

/**
 * Decides from what the core tells, and from what it doesn't tell, whether it still lives. It only counts; [Core] does
 * what it says.
 *
 * All of its moments are on the clock that stands still while the phone sleeps, except [restartedAt].
 *
 * @param restartedAt when the app last ended its own process, on [Phone.steady]. Null when it didn't since the phone was
 *   started.
 */
internal class CoreWatch(private val phone: Phone, private val restartedAt: Long?) {
    private var inFront = false

    /** The core owes nothing for the time before this. */
    private var countFrom = 0L
    private var stoppedAt: Long? = null

    /** While no core is open or being opened, none can hang. */
    private var isOpen = false

    fun opened() {
        isOpen = true
        stoppedAt = null
        countFrom = phone.awake()
    }

    fun closed() {
        isOpen = false
        stoppedAt = null
    }

    /** Android may have frozen the app until now, and the core with it. So everything counts from here again. */
    fun front() {
        inFront = true
        countFrom = phone.awake()
        if (stoppedAt != null) stoppedAt = countFrom
    }

    /** In the back nobody counts, because Android may stop the app at any moment. */
    fun back() {
        inFront = false
    }

    /** The core has said when its work loop last ran. */
    fun heard(loopRan: Long) {
        countFrom = maxOf(countFrom, loopRan)
    }

    /** The core has stopped, but some of its threads still run. */
    fun stopped() {
        if (stoppedAt == null) stoppedAt = phone.awake()
    }

    fun verdict(): Verdict {
        val due = due() ?: return Verdict.Fine
        if (phone.awake() < due) return Verdict.Fine
        val again = restartedAt != null && phone.steady() - restartedAt < NOT_AGAIN
        return if (again) Verdict.GiveUp else Verdict.Restart
    }

    /** When to ask for the verdict again if nothing is heard until then. Null when only something new can change it. */
    fun due(): Long? {
        if (!inFront || !isOpen) return null
        val stopped = stoppedAt ?: return countFrom + HANGS_AFTER + 1
        return stopped + GONE_WITHIN + 1
    }

    companion object {
        /** The core gives a sign of life every 20 seconds. After twice that time without one, it hangs. */
        const val HANGS_AFTER = 40_000L

        /** The threads of a core that has stopped are gone within this. */
        const val GONE_WITHIN = 2_000L

        /** The app doesn't end itself a second time within this. */
        const val NOT_AGAIN = 600_000L
    }
}
