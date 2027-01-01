package io.cortexkit.alfonso

import java.util.concurrent.Executor
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference
import kotlin.math.abs

/**
 * What calls for the one job: messages with their times and, separately, a departure that can go now.
 *
 * @property computers each under a name that says nothing to a reader, with the time of day in milliseconds. It's in the past when something
 *   could go at once.
 */
internal data class Content(val computers: Map<String, Long>, val departure: Boolean = false) {
    val earliest get() = if (departure) 0 else computers.values.minOrNull() ?: 0

    /** Whether the existing job can do the same work, without resetting its retry delay. */
    fun isTheSameAs(other: Content, now: Long) =
        departure == other.departure && computers.keys == other.computers.keys && computers.all { (computer, time) ->
            val its = other.computers.getValue(computer)
            time <= now && its <= now || abs(time - its) <= SAME
        }

    private companion object {
        /** Android begins a job later than asked for anyway, so a smaller difference isn't worth a new one. */
        const val SAME = 60_000L
    }
}

/** What the core says about it. */
internal sealed interface Says {
    /** The core isn't open yet or can't be opened. **That isn't "nothing":** whoever cancels the job then ends the one that has just begun. */
    data object NotYet : Says

    /** Nothing waits, or nothing may leave: the app is in front, shows a demo, or is signed out. */
    data object Nothing : Says

    data class Something(val content: Content) : Says
}

/**
 * One look at the core.
 *
 * @property core its number, which is another one after each new beginning. Null before the first page.
 */
internal data class Look(val core: Int?, val says: Says)

/** The part of the core that [WhatWaits] needs. All of it can be called on any thread. */
internal interface WaitingCore {
    fun look(): Look

    /**
     * Android has given time: the core connects and sends what waits. [then] is called when it has done that or can't, and by then [look]
     * says what is left. It's also called when the core has ended meanwhile, but not when the phone has left its account.
     */
    fun sendWhatWaits(then: () -> Unit)

    /** Android takes that time back. */
    fun workEnds()

    /** Something has to leave while nobody looks, so the core has to hear of the present network. Each `true` needs its `false`. */
    fun isWorking(works: Boolean)
}

/** The part of Android's `JobScheduler` that [WhatWaits] needs: one job, always the same one. */
internal interface Jobs {
    /** What the job that waits or runs was made for. Null when there's none. */
    fun present(): Content?

    /**
     * Makes the job, in the place of the one that is there. **Android's growing pauses begin anew with that, and a running one is stopped.**
     *
     * @param after not before so many milliseconds have passed. An expedited one can't wait.
     * @param isExpedited Android begins it as soon as there is a network, also while the phone sleeps.
     * @return false when Android doesn't take it. Then the one that was there is still there.
     */
    fun make(content: Content, after: Long, isExpedited: Boolean): Boolean

    fun cancel()
}

internal interface Clock {
    fun timeOfDay(): Long

    /** Calls it once, on any thread. The function that it gives takes that back. */
    fun later(after: Long, what: () -> Unit): () -> Unit
}

/**
 * What a person has sent leaves the phone although the app is closed: as long as something waits, Android has a job for it. It begins the job
 * when there's a network, also after a restart of the phone, and starts the app for it.
 *
 * What may leave, and how long it takes, the core decides. Here is decided when there is a job at all, and when Android tries again:
 *
 * - **A new job is made only for another content.** With each new one Android's pauses begin anew, and a computer that is off for a week would
 *   start the app every half minute. The same content is brought up again after each start of the app.
 * - **While a job runs, nothing is made or cancelled,** because both would stop it. At its end it's looked at what is left.
 *
 * Everything is done by [work], one after the other and never on the main thread, because each question to Android can take a moment. Only
 * [Run.stops] has to answer at once.
 */
internal class WhatWaits(
    private val core: WaitingCore,
    private val jobs: Jobs,
    private val clock: Clock,
    private val work: Executor,
    private val record: (String) -> Unit,
) {
    /**
     * The run that Android has begun and whose end wasn't dealt with yet. It's there from the first moment on, before [work] comes to it: a
     * look in between would cancel the job or make another one, and then take the end of this run for that of the new job.
     */
    private val run = AtomicReference<Run?>()

    /** The job was cancelled or has said that it's done. Android may still name it for a moment, so it's no longer asked. */
    private var isGone = false

    /** The core says something new. */
    fun looks() = work.execute(::look)

    /** Android has begun the job. [finish] is called once, unless Android stops it before: whether the job has to run again. */
    fun begins(finish: (again: Boolean) -> Unit): Run = Run(finish).also { its ->
        run.set(its)
        work.execute { begin(its) }
    }

    /** One run of the job. */
    inner class Run(val finish: (again: Boolean) -> Unit) {
        /** Whoever sets it has the last word: [finish] or [stops]. */
        val isOver = AtomicBoolean()
        var core: Int? = null
        var forgetTheTime = {}

        /** The core was told to send. Before that an end would find nothing to end, and what is sent afterwards would go on. */
        var hasSent = false

        /** The core was told that this run works, and not yet that it's over. */
        var isWorking = false

        /**
         * Android takes its time back. Gives whether the job has to run again.
         *
         * It's false for one that is over already. Android asks that one, too, when another job has taken its place.
         */
        fun stops(): Boolean {
            if (!isOver.compareAndSet(false, true)) return false
            val again = this@WhatWaits.core.look().says != Says.Nothing
            work.execute { wasStopped(this, again) }
            return again
        }
    }

    private fun begin(run: Run) {
        if (run.isOver.get()) return
        val look = core.look()
        if (look.says == Says.Nothing) return end(run)
        run.core = look.core
        run.forgetTheTime = clock.later(LONGEST) { work.execute { takesTooLong(run) } }
        // Before the command: what the core knows of the network can be hours old.
        run.isWorking = true
        core.isWorking(true)
        // Android can have stopped it since the first look.
        if (run.isOver.get()) return
        run.hasSent = true
        core.sendWhatWaits { work.execute { end(run) } }
    }

    private fun look() {
        val look = core.look()
        val run = run.get()
        if (run != null) {
            val its = run.core
            if (its == null) run.core = look.core
            // The core that had the job is gone. The next one doesn't know that Android has given time.
            if (its != null && look.core != null && look.core != its) end(run)
            return
        }
        when (val says = look.says) {
            Says.NotYet -> {}
            Says.Nothing -> if (!isGone) {
                jobs.cancel()
                isGone = true
            }
            is Says.Something -> if (isGone || !isThere(says.content)) make(says.content, 0)
        }
    }

    private fun takesTooLong(run: Run) {
        if (this.run.get() !== run) return
        record("the core has not come to an end with what waits")
        core.workEnds()
        end(run)
    }

    /** Each end of a run comes by here, and some runs have two. */
    private fun rests(run: Run) {
        if (!run.isWorking) return
        run.isWorking = false
        core.isWorking(false)
    }

    private fun wasStopped(run: Run, again: Boolean) {
        if (run.hasSent) core.workEnds()
        rests(run)
        this.run.compareAndSet(run, null)
        run.forgetTheTime()
        isGone = !again
        look()
    }

    private fun end(run: Run) {
        rests(run)
        // Otherwise Android has stopped it a moment ago and has its answer, and `wasStopped` comes next.
        if (this.run.get() !== run || !run.isOver.compareAndSet(false, true)) return
        this.run.compareAndSet(run, null)
        run.forgetTheTime()
        when (val says = core.look().says) {
            Says.NotYet -> run.finish(true)
            Says.Nothing -> {
                isGone = true
                run.finish(false)
            }
            is Says.Something ->
                // Whatever could go was tried a moment ago. The new job comes first, so that there's one if the app ends in between.
                if (isThere(says.content) || !make(says.content, PAUSE)) run.finish(true) else run.finish(false)
        }
    }

    private fun isThere(content: Content) = jobs.present()?.isTheSameAs(content, clock.timeOfDay()) == true

    private fun make(content: Content, least: Long): Boolean {
        val after = maxOf(content.earliest - clock.timeOfDay(), least)
        // Android takes only a certain number of expedited ones in a day.
        val isMade = after <= 0 && jobs.make(content, 0, isExpedited = true) || jobs.make(content, maxOf(after, 0), isExpedited = false)
        if (isMade) isGone = false else record("Android takes no job for what waits")
        return isMade
    }

    private companion object {
        /** As long as Android's own first pause. */
        const val PAUSE = 30_000L

        /** The core ends each job after four minutes at most, whatever still waits. So one that has said nothing by now hangs or is gone. */
        const val LONGEST = 300_000L
    }
}
