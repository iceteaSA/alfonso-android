package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.AddingFacts
import io.cortexkit.alfonso.bridge.AllTold
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.DepartureWork
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.Waits
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class WhatWaitsTest {
    private class Phone {
        var now = 1_000_000_000L
        val worker = Worker()
        val jobs = MadeUpJobs { now }
        val lines = mutableListOf<String>()
        var look = Look(null, Says.NotYet)

        /** What each command waits for. */
        val sent = mutableListOf<() -> Unit>()
        var workEnds = 0
        var sendInProgress = false
        var trackingNetwork = {}

        /** How many runs the core takes for working. */
        var works = 0
        var alarm: (() -> Unit)? = null
        var alarmAfter = 0L
        val ends = mutableListOf<Boolean>()
        private lateinit var run: WhatWaits.Run

        var waits = newProcess()

        fun newProcess() = WhatWaits(
            object : WaitingCore {
                override fun look() = this@Phone.look
                override fun sendWhatWaits(then: () -> Unit) {
                    assertEquals("it knows the network by then", 1, works)
                    sent += then
                    sendInProgress = true
                }

                override fun workEnds() {
                    this@Phone.workEnds++
                    sendInProgress = false
                }

                override fun isWorking(works: Boolean) {
                    this@Phone.works += if (works) 1 else -1
                    assertTrue("an end without a beginning", this@Phone.works >= 0)
                    if (works) trackingNetwork()
                }
            },
            jobs,
            object : Clock {
                override fun timeOfDay() = now
                override fun later(after: Long, what: () -> Unit): () -> Unit {
                    alarmAfter = after
                    alarm = what
                    return { alarm = null }
                }
            },
            worker,
            lines::add,
        )

        fun appStartsAnew() {
            works = 0
            jobs.appIsGone()
            look = Look(null, Says.NotYet)
            waits = newProcess()
        }

        fun says(says: Says, core: Int = 1) {
            look = Look(core, says)
            waits.looks()
            worker.all()
        }

        /** Something waits for these computers, each for so long from now on. */
        fun waitFor(vararg computers: Pair<String, Long>, core: Int = 1) =
            says(Says.Something(Content(computers.associate { (name, after) -> name to now + after })), core)

        fun jobBegins() {
            androidBeginsTheJob()
            worker.all()
        }

        fun androidBeginsTheJob() {
            val job = checkNotNull(jobs.job)
            job.isRunning = true
            jobs.stop = { run.stops() }
            run = waits.begins { again ->
                ends += again
                jobs.finished(job, again)
            }
        }

        /** The core replies. */
        fun replies() {
            sent.removeFirst()()
            worker.all()
            while (jobs.answers()) worker.all()
        }

        fun androidStops() {
            jobs.stops()
            worker.all()
            while (jobs.answers()) worker.all()
        }
    }

    private val phone = Phone()

    private val noWork = AppFacts(
        stage = Stage.NoComputer, computers = emptyList(), lacks = emptyList(), hasVaultHold = false, storageFull = false, lost = null, joining = null,
        ownDevice = null, ownName = null, accountAddress = null, accountComputers = null, unfinished = emptyList(), offer = null,
        offersDemo = false, leaving = null, removal = noRemoval, adding = AddingFacts(false, null, null, emptyList(), emptyList(), null, before = null), accountTrouble = null, signedOut = null, alertsCantReach = false, untold = emptyList(),
        waits = null, departureWork = null, settled = emptyList(), done = emptyList(), told = AllTold(null, emptyList(), emptyList()),
    )

    private fun tells(facts: AppFacts, core: Int = 1) = phone.says(whatWaitsOn(facts, isDemo = false), core)

    @Test
    fun `a departure alone runs a job across an app restart but names no computer`() {
        val ready = noWork.copy(departureWork = DepartureWork.Ready)
        tells(ready)
        assertEquals(Content(emptyMap(), departure = true), phone.jobs.job?.content)
        assertEquals(phone.now, phone.jobs.job?.notBefore)

        phone.appStartsAnew()
        phone.jobBegins()
        assertEquals(1, phone.sent.size)
        tells(noWork.copy(departureWork = DepartureWork.Reading))
        tells(ready)
        tells(noWork)
        phone.replies()
        assertEquals(listOf(false), phone.ends)
        assertNull(phone.jobs.job)
        assertEquals(1, phone.jobs.made)
    }

    @Test
    fun `a departure and a waiting message use the same job`() {
        val both = noWork.copy(stage = Stage.Ready, departureWork = DepartureWork.Ready,
            waits = Waits(listOf(ComputerKey("studio") to (phone.now + MINUTE))))
        tells(both)
        assertEquals(1, phone.jobs.made)
        assertEquals(phone.now, phone.jobs.job?.notBefore)
        val content = checkNotNull(phone.jobs.job).content
        assertTrue(content.departure)
        assertEquals(listOf(phone.now + MINUTE), content.computers.values.toList())
        phone.jobBegins()
        tells(both.copy(waits = null))
        assertEquals("no replacement while it runs", 1, phone.jobs.made)
        assertEquals(1, phone.sent.size)
        phone.replies()
        assertEquals(Content(emptyMap(), departure = true), phone.jobs.job?.content)
        assertEquals(phone.now + 30 * SECOND, phone.jobs.job?.notBefore)
    }

    @Test
    fun `an unchanged departure keeps the growing pause across app starts`() {
        val ready = noWork.copy(departureWork = DepartureWork.Ready)
        tells(ready)
        val job = checkNotNull(phone.jobs.job)
        var pause = 30 * SECOND
        repeat(13) {
            phone.appStartsAnew()
            tells(noWork.copy(departureWork = DepartureWork.Reading))
            assertTrue("opening the store must not cancel the old job", phone.jobs.job === job)
            tells(ready)
            phone.now = job.notBefore
            phone.jobBegins()
            phone.replies()
            assertEquals(phone.now + pause, phone.jobs.job?.notBefore)
            pause = minOf(pause * 2, 5 * HOUR)
        }
        assertEquals(1, phone.jobs.made)
        assertTrue(phone.ends.all { it })
    }

    @Test
    fun `the absent departure fact never makes a job`() {
        tells(noWork)
        assertEquals(0, phone.jobs.made)
        assertNull(phone.jobs.job)
    }

    @Test
    fun `demo mode never schedules a departure`() {
        val ready = noWork.copy(departureWork = DepartureWork.Ready)
        phone.says(whatWaitsOn(ready, isDemo = true))
        assertEquals(0, phone.jobs.made)
        assertTrue(phone.sent.isEmpty())
    }

    @Test
    fun `a signed out core leaves no departure job behind`() {
        val ready = noWork.copy(departureWork = DepartureWork.Ready)
        val signedOut = noWork.copy(stage = Stage.SignedOut)
        tells(ready)
        tells(signedOut)
        assertNull(phone.jobs.job)
        tells(ready)
        phone.jobBegins()
        tells(signedOut, core = 2)
        phone.replies()
        assertEquals(listOf(false), phone.ends)
        assertNull(phone.jobs.job)
    }

    @Test
    fun `whoever puts the phone away with something under way has a job for it`() {
        phone.says(Says.Nothing)
        phone.waitFor("studio" to 30 * SECOND)
        val job = checkNotNull(phone.jobs.job)
        assertEquals(phone.now + 30 * SECOND, job.notBefore)
        assertFalse("it can't wait then", job.isExpedited)
        // It has left within the half minute, or the person is back.
        phone.says(Says.Nothing)
        assertNull(phone.jobs.job)
    }

    @Test
    fun `an app that isn't open yet doesn't cancel the job that has started it`() {
        phone.waitFor("studio" to 0)
        phone.appStartsAnew()
        phone.jobBegins()
        phone.says(Says.NotYet)
        assertNotNull(phone.jobs.job)
        phone.says(Says.Something(Content(mapOf("studio" to phone.now + 5))))
        assertEquals("the same content", 1, phone.jobs.made)
        phone.look = Look(1, Says.Nothing)
        phone.replies()
        assertEquals(listOf(false), phone.ends)
        assertNull(phone.jobs.job)
    }

    @Test
    fun `a store that can't be opened leaves the job, and it comes again`() {
        phone.waitFor("studio" to 0)
        phone.appStartsAnew()
        phone.jobBegins()
        phone.says(Says.NotYet)
        phone.replies()
        assertEquals(listOf(true), phone.ends)
        assertEquals(phone.now + 30 * SECOND, phone.jobs.job!!.notBefore)
    }

    /** A new job for each try would begin with 30 seconds each time: 20,000 starts of the app in this week. */
    @Test
    fun `a computer that is off for a week is tried more and more seldom`() {
        val end = phone.now + 7 * 24 * HOUR
        phone.waitFor("studio" to 30 * SECOND)
        var tries = 0
        while (phone.now < end) {
            // Mostly the app is started for it, and tells the same with a newer "now".
            if (tries % 3 != 0) phone.appStartsAnew()
            phone.now = maxOf(phone.now, phone.jobs.job!!.notBefore)
            phone.jobBegins()
            phone.waitFor("studio" to 0)
            phone.now += 40 * SECOND
            phone.replies()
            tries++
        }
        assertEquals(1, phone.jobs.made)
        assertTrue("$tries tries", tries in 35..50)
        assertTrue(phone.ends.all { it })
    }

    @Test
    fun `another content at the end of a job makes another one, half a minute later`() {
        phone.waitFor("studio" to 0, "attic" to 0)
        assertTrue(phone.jobs.job!!.isExpedited)
        phone.jobBegins()
        phone.waitFor("attic" to 0)
        assertEquals("not while one runs", 1, phone.jobs.made)
        phone.replies()
        assertEquals(listOf(false), phone.ends)
        val job = checkNotNull(phone.jobs.job)
        assertEquals(setOf("attic"), job.content.computers.keys)
        assertEquals(phone.now + 30 * SECOND, job.notBefore)
        assertFalse(job.isRunning)

        // The computer has said when it wants to be asked again.
        phone.now += MINUTE
        phone.jobBegins()
        phone.waitFor("attic" to 10 * MINUTE)
        phone.replies()
        assertEquals(phone.now + 10 * MINUTE, phone.jobs.job!!.notBefore)
        assertEquals(3, phone.jobs.made)
    }

    @Test
    fun `when Android takes no expedited job, it's an ordinary one`() {
        phone.jobs.expeditedLeft = 0
        phone.waitFor("studio" to 0)
        assertFalse(phone.jobs.job!!.isExpedited)
        assertEquals(emptyList<String>(), phone.lines)
    }

    @Test
    fun `when Android takes none at all, the record says so and the next news tries again`() {
        phone.jobs.takesNone = true
        phone.waitFor("studio" to 0)
        assertNull(phone.jobs.job)
        assertEquals(listOf("Android takes no job for what waits"), phone.lines)
        phone.says(Says.Nothing)
        phone.jobs.takesNone = false
        phone.waitFor("studio" to 0)
        assertNotNull(phone.jobs.job)
    }

    /** The old one is all there is then. */
    @Test
    fun `when Android takes no new one at the end of a job, the old one comes again`() {
        phone.waitFor("studio" to 0, "attic" to 0)
        phone.jobBegins()
        phone.waitFor("attic" to 0)
        phone.jobs.takesNone = true
        phone.replies()
        assertEquals(listOf(true), phone.ends)
        assertNotNull(phone.jobs.job)
    }

    @Test
    fun `Android can take its time back`() {
        phone.waitFor("studio" to 0)
        phone.jobBegins()
        phone.androidStops()
        assertEquals(1, phone.workEnds)
        assertEquals("Android doesn't want to hear it", emptyList<Boolean>(), phone.ends)
        assertFalse(phone.jobs.job!!.isRunning)
        assertEquals(1, phone.jobs.job!!.failures)
        assertNull(phone.alarm)
        // The reply still comes.
        phone.replies()
        assertEquals(emptyList<Boolean>(), phone.ends)

        // It was just done.
        phone.now += HOUR
        phone.jobBegins()
        phone.look = Look(1, Says.Nothing)
        phone.androidStops()
        assertNull(phone.jobs.job)
    }

    @Test
    fun `nothing keeps sending when Android stops the job during startup`() {
        phone.waitFor("studio" to 0)
        phone.trackingNetwork = { phone.jobs.stops() }
        phone.jobBegins()

        assertFalse("nothing is sent after Android has stopped the job", phone.sendInProgress)
        assertEquals(emptyList<Boolean>(), phone.ends)
    }

    @Test
    fun `a core that ends in the middle ends the job, and it comes again`() {
        phone.waitFor("studio" to 0)
        phone.jobBegins()
        phone.waitFor("studio" to 0, core = 2)
        assertEquals(listOf(true), phone.ends)
        // The next core replies to the command, too.
        phone.replies()
        assertEquals(listOf(true), phone.ends)
        assertEquals(1, phone.jobs.made)
    }

    @Test
    fun `a core that never replies has five minutes`() {
        phone.waitFor("studio" to 0)
        phone.jobBegins()
        assertEquals(5 * MINUTE, phone.alarmAfter)
        phone.alarm!!()
        phone.worker.all()
        assertEquals(listOf(true), phone.ends)
        assertEquals(1, phone.workEnds)
        assertEquals(1, phone.lines.size)
    }

    /** The phone hears of its networks as in front as long as the core takes it for working, and that has to end with the job. */
    @Test
    fun `whichever way a job ends, the core works no longer`() {
        val ends = mapOf<String, () -> Unit>(
            "the core has replied" to { phone.replies() },
            "Android takes its time back" to { phone.androidStops() },
            "the core says nothing" to { phone.alarm!!().also { phone.worker.all() } },
            "the core is gone" to { phone.waitFor("studio" to 0, core = phone.look.core!! + 1) },
            // Then the command never has an end.
            "the phone has left its account" to { phone.says(Says.Nothing, core = phone.look.core!! + 1) },
        )
        for ((name, end) in ends) {
            phone.waitFor("studio" to 0, core = phone.look.core ?: 1)
            phone.now = maxOf(phone.now, phone.jobs.job!!.notBefore)
            phone.jobBegins()
            assertEquals(name, 1, phone.works)
            end()
            assertEquals(name, 0, phone.works)
            // A reply that comes late ends nothing for a second time.
            while (phone.sent.isNotEmpty()) phone.replies()
            assertEquals(name, 0, phone.works)
        }
    }

    /** Android still names the old one until it has heard its end. */
    @Test
    fun `what waits right behind the end of a job has its own`() {
        phone.waitFor("studio" to 0)
        phone.jobBegins()
        phone.look = Look(1, Says.Nothing)
        phone.sent.removeFirst()()
        phone.worker.all()
        assertEquals(listOf(false), phone.ends)
        phone.waitFor("studio" to 0)
        while (phone.jobs.answers()) phone.worker.all()
        assertEquals(2, phone.jobs.made)
        assertNotNull(phone.jobs.job)
    }

    /** The look at the front must not cancel the job that has just begun: its late end would count as that of the next one. */
    @Test
    fun `a person who comes and goes in the moment in which a job begins leaves one job behind`() {
        phone.waitFor("studio" to 0)
        phone.look = Look(1, Says.Nothing)
        phone.waits.looks()
        phone.androidBeginsTheJob()
        phone.worker.one()
        assertNotNull("it has begun", phone.jobs.job)
        phone.look = Look(1, Says.Something(Content(mapOf("studio" to phone.now + 30 * SECOND))))
        phone.waits.looks()
        phone.androidStops()
        assertEquals(1, phone.jobs.made)
        assertNotNull(phone.jobs.job)
    }

    @Test
    fun `where nothing may leave, the job is over without the core`() {
        phone.waitFor("studio" to 0)
        phone.look = Look(1, Says.Nothing)
        phone.jobBegins()
        assertEquals(listOf(false), phone.ends)
        assertEquals(0, phone.sent.size)
        assertEquals(0, phone.works)
    }

    @Test
    fun `the same content is the same computers and the same times to come`() {
        val now = 10 * HOUR
        val one = Content(mapOf("studio" to 0, "attic" to now + HOUR))
        fun isTheSame(vararg other: Pair<String, Long>) = one.isTheSameAs(Content(mapOf(*other)), now)
        assertTrue("both have come", isTheSame("attic" to now + HOUR, "studio" to now))
        assertTrue("worked out twice", isTheSame("attic" to now + HOUR + SECOND, "studio" to now))
        assertFalse(isTheSame("studio" to 0))
        assertFalse(isTheSame("studio" to 0, "attic" to now + HOUR, "shed" to 0))
        assertFalse("it can go already", isTheSame("studio" to 0, "attic" to now))
        assertFalse("later than before", isTheSame("studio" to 0, "attic" to now + 3 * HOUR))
        assertFalse(isTheSame("studio" to now + HOUR, "attic" to now + HOUR))
    }
}
