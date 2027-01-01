package io.cortexkit.alfonso

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.PersistableBundle
import android.util.Log
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.DepartureWork
import io.cortexkit.alfonso.bridge.Stage
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.dropWhile
import kotlinx.coroutines.launch
import java.security.MessageDigest
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/** Android begins and stops the job here, on the main thread. [WhatWaits] has the rules. */
class WaitsService : JobService() {
    private var run: WhatWaits.Run? = null

    override fun onStartJob(params: JobParameters): Boolean {
        val waits = (application as AlfonsoApplication).whatWaits ?: return false
        run = waits.begins { again -> jobFinished(params, again) }
        return true
    }

    override fun onStopJob(params: JobParameters): Boolean = run?.stops() == true
}

/**
 * From now on there is a job as long as something waits. To be called once, before the first screen. In a process that shows nothing and has no
 * core yet, nothing is done.
 *
 * @param send gives the core `Kind.SendWhatWaits`, and calls the function at its end, whatever that is.
 * @param end gives it `Signal.WorkEnds`.
 */
internal fun jobsForWhatWaits(context: Context, core: Core, send: (then: () -> Unit) -> Unit, end: () -> Unit): WhatWaits {
    // It's there only while there's something to do.
    val worker = ThreadPoolExecutor(1, 1, 5, TimeUnit.SECONDS, LinkedBlockingQueue()) { Thread(it, "what-waits") }
        .apply { allowCoreThreadTimeOut(true) }
    val its = CoreWithWaits(core, send, end)
    val waits = WhatWaits(its, AndroidJobs(context), PhoneClock(), worker, ::note)
    // On the thread that brings the page. Only a look at what is there is done on it.
    CoroutineScope(Dispatchers.Unconfined).launch {
        combine(core.pages.app, core.isDemo) { _, _ -> its.look() }.distinctUntilChanged().dropWhile { it.core == null }.collect { waits.looks() }
    }
    return waits
}

/** For the question why something has never left. It never says what or to whom. */
private fun note(line: String) {
    Log.i("alfonso-jobs", line)
}

private class CoreWithWaits(private val core: Core, private val send: (then: () -> Unit) -> Unit, private val end: () -> Unit) : WaitingCore {
    override fun look(): Look {
        val page = core.pages.app.value
        return Look(page?.core, whatWaitsOn(page?.facts, core.isDemo.value))
    }

    override fun sendWhatWaits(then: () -> Unit) = send(then)
    override fun workEnds() = end()
    override fun isWorking(works: Boolean) = core.isWorking(works)
}

internal fun whatWaitsOn(facts: AppFacts?, isDemo: Boolean): Says {
    val waits = facts?.waits
    val departure = facts?.departureWork
    return when {
        isDemo -> Says.Nothing
        facts == null || departure == DepartureWork.Reading -> Says.NotYet
        waits != null || departure == DepartureWork.Ready -> {
            val computers = waits?.computers.orEmpty().associate { (computer, time) -> unreadable(computer) to time }
            Says.Something(Content(computers, departure == DepartureWork.Ready))
        }
        // The store wasn't read, so nobody knows what is in it.
        facts.stage is Stage.Starting || facts.stage is Stage.CantOpen -> Says.NotYet
        else -> Says.Nothing
    }
}

/** Android keeps it with the job and writes it into every bug report, where the key of a computer has no business. */
private fun unreadable(computer: ComputerKey) =
    MessageDigest.getInstance("SHA-256").digest(computer.text.toByteArray()).take(8).joinToString("") { "%02x".format(it) }

private class AndroidJobs(private val context: Context) : Jobs {
    private val scheduler = context.getSystemService(JobScheduler::class.java)

    override fun present(): Content? {
        val extras = scheduler.getPendingJob(NUMBER)?.extras ?: return null
        return Content(extras.keySet().filter { it != DEPARTURE }.associateWith { extras.getLong(it) }, extras.getBoolean(DEPARTURE))
    }

    override fun make(content: Content, after: Long, isExpedited: Boolean): Boolean {
        val job = waitsJob(context, content)
        if (isExpedited) {
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return false
            job.setExpedited(true)
        } else if (after > 0) {
            job.setMinimumLatency(after)
        }
        return try {
            // It's no success when the expedited ones of the day are used up, and when the person has restricted the app.
            scheduler.schedule(job.build()) == JobScheduler.RESULT_SUCCESS
        } catch (e: RuntimeException) {
            note("a job can't be made: ${e.javaClass.name}")
            false
        }
    }

    override fun cancel() = scheduler.cancel(NUMBER)

}

/** Android knows this number across app updates. Keep it out of the range used by the app's libraries. */
private const val NUMBER = 7_301_225

/** Unlike computer keys, this extras entry is not a hex digest. */
private const val DEPARTURE = "departure"

internal fun waitsJob(context: Context, content: Content): JobInfo.Builder =
    JobInfo.Builder(NUMBER, ComponentName(context, WaitsService::class.java))
        .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
        // Android doubles this pause each time, up to five hours.
        .setBackoffCriteria(30_000L, JobInfo.BACKOFF_POLICY_EXPONENTIAL)
        // Also after a restart of the phone. Without RECEIVE_BOOT_COMPLETED in the manifest, Android throws.
        .setPersisted(true)
        .setExtras(PersistableBundle().apply {
            content.computers.forEach(::putLong)
            if (content.departure) putBoolean(DEPARTURE, true)
        })

private class PhoneClock : Clock {
    private val main = Handler(Looper.getMainLooper())

    override fun timeOfDay() = System.currentTimeMillis()

    // Android keeps the phone awake as long as the job runs, so this clock doesn't stand still.
    override fun later(after: Long, what: () -> Unit): () -> Unit {
        val then = Runnable(what)
        main.postDelayed(then, after)
        return { main.removeCallbacks(then) }
    }
}
