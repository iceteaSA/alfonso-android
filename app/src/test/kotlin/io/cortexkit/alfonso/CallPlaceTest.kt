package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.CallConsent
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.call.State
import io.cortexkit.alfonso.bridge.call.Why
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

private const val HARBOUR = "Harbour Voices"

class CallPlaceTest {
    private val did = ArrayList<Any>()
    private var then: (End) -> Unit = {}
    private var appLanguage: String? = null
    private var phoneLanguage: String? = null

    /** What Android was told last: whether the app may stand before the lock. */
    private var mayStand: Boolean? = null
    private val place = CallPlace(
        { call, what, then -> did += call to what; this.then = then }, { did += "hangs up $it" }, { did += "asks for the camera" },
        language = { callLanguage({ appLanguage }, { phoneLanguage }) }, onLock = { did += "lock" },
    ).apply { follows { mayStand = it } }

    private val juniper = FonsoId("juniper")
    private val one = CallNumber(1, 2)
    private val runs = CallPage(one, juniper, "Juniper", null, card = null, trouble = null, State.Running(0), Face(null, null), false, false, CameraPage.NotOffered, null, null, false, false, false)
    private val failed = runs.copy(state = State.Over(Why.SoundFailed, wasRunning = true))
    private val ended = runs.copy(state = State.Over(Why.HungUp, wasRunning = true), closesByItself = true)

    private fun stands(page: CallPage?) = place.stands(page, isLeaving = false)

    @Test
    fun `the page opens with the tap, and goes with its call`() {
        stands(null)
        place.begins(juniper)
        then(End.Done)
        assertFalse("there's no call yet", place.isShown)
        stands(runs)
        assertTrue(place.isShown)
        stands(null)
        assertFalse(place.isShown)
        stands(runs)
        assertFalse("the page of one call doesn't open another", place.isShown)
    }

    @Test
    fun `no number comes twice`() {
        place.begins(juniper)
        place.does(one, OnCall.Begin(juniper, language = null))
        val numbers = did.map { (it as Pair<*, *>).first }
        assertEquals(2, numbers.toSet().size)
        assertNotEquals(one, numbers[1])
    }

    @Test
    fun `a new call reads the app language first and a retry reads it again`() {
        appLanguage = "tr-TR"
        phoneLanguage = "nl-NL"
        place.begins(juniper)
        assertEquals(OnCall.Begin(juniper, "tr-TR"), (did.single() as Pair<*, *>).second)
        then(End.Done)
        stands(failed)

        appLanguage = null
        place.does(one, OnCall.Begin(juniper, "tr-TR"))
        assertEquals(OnCall.Begin(juniper, "nl-NL"), (did.last() as Pair<*, *>).second)
    }

    @Test
    fun `a call that is refused says so and leaves no page behind`() {
        place.begins(juniper)
        then(End.Refused(Refused.Moving))
        assertEquals(juniper to End.Refused(Refused.Moving), place.refused)
        stands(runs)
        assertFalse(place.isShown)
        // On the page of a call that is over, "Try again" leaves that page where it was.
        place.opens()
        stands(failed)
        place.does(one, OnCall.Begin(juniper, language = null))
        then(End.Refused(Refused.NotNow))
        assertTrue(place.isShown)
    }

    @Test
    fun `End call doesn't wait for the core, and the core's own word goes before`() {
        place.does(one, OnCall.HangUp)
        assertEquals(listOf<Any>("hangs up $one"), did)
        assertTrue(place.hasHungUp(runs))
        assertFalse("the core knows more: the microphone couldn't be used", place.hasHungUp(failed))
        assertFalse("the next call", place.hasHungUp(runs.copy(call = CallNumber(3, 4))))
    }

    // ---- The question before the first call ----

    private fun notice(call: CallNumber, provider: String = HARBOUR) = CallConsent(call, juniper, provider, getsUpdates = true)

    private val question = notice(one)

    @Test
    fun `the route uses the connecting page until the notice is ready`() {
        place.begins(juniper)
        val number = (did.single() as Pair<*, *>).first as CallNumber
        then(End.Done)
        val connecting = runs.copy(call = number, state = State.Connecting)
        stands(connecting)
        assertTrue(place.isShown)
        val notice = notice(number)
        place.stands(connecting, isLeaving = false, notice)
        assertEquals(notice, place.consent)
        assertFalse(place.isShown)
        place.agrees(notice)
        assertTrue(place.isShown)
        assertEquals(number to OnCall.Agree(HARBOUR), did.last())
    }

    @Test
    fun `navigation cancels the route even before the connecting page arrives`() {
        place.begins(juniper)
        val number = (did.single() as Pair<*, *>).first as CallNumber
        val navigator = Navigator {}
        navigator.open(Destination.Computers)
        place.navigationChanged(navigator.where.value)
        assertEquals(number to OnCall.NotNow, did.last())
        val notice = notice(number)
        place.stands(runs.copy(call = number, state = State.Connecting), isLeaving = false, notice)
        assertFalse(place.isShown)
        assertEquals(null, place.consent)
        place.agrees(notice)
        assertEquals(2, did.size)
    }

    @Test
    fun `the call page follows the actual number in the first question`() {
        place.begins(juniper)
        val begin = did.single() as Pair<*, *>
        val number = begin.first as CallNumber
        assertEquals(OnCall.Begin(juniper, language = null), begin.second)
        then(End.Done)
        val drawn = notice(number)
        place.stands(null, isLeaving = false, drawn)
        assertFalse(place.isShown)
        place.agrees(drawn)
        assertEquals(number to OnCall.Agree(HARBOUR), did.last())
        then(End.Done)
        stands(runs.copy(call = number))
        assertTrue(place.isShown)
    }

    private fun asks(page: CallPage? = null) = place.stands(page, isLeaving = false, question)

    @Test
    fun `neither button on an old question can answer a later call`() {
        for (yes in listOf(true, false)) {
            asks()
            val drawn = checkNotNull(place.consent)
            val tap = { if (yes) place.agrees(drawn) else place.declines(drawn) }
            stands(null)
            val next = notice(CallNumber(10, 11))
            place.stands(null, isLeaving = false, next)
            did.clear()
            tap()
            assertTrue("The earlier button answered a new call: $did", did.isEmpty())
            assertEquals(next, place.consent)
            stands(null)
        }
    }

    @Test
    fun `the page opens after the yes, and a second tap says nothing more`() {
        place.begins(juniper)
        then(End.Done)
        asks()
        assertEquals(question, place.consent)
        assertFalse(place.isShown)
        did.clear()
        place.agrees(question)
        assertEquals("it goes before the core has said anything", null, place.consent)
        place.agrees(question)
        place.declines(question)
        assertEquals(listOf<Any>(one to OnCall.Agree(HARBOUR)), did)
        // What the core has said before it heard of the yes.
        asks()
        assertEquals(null, place.consent)
        then(End.Done)
        stands(runs)
        assertTrue(place.isShown)
    }

    @Test
    fun `the notice about another provider comes for the same call, and no button of the first one answers it`() {
        place.begins(juniper)
        then(End.Done)
        asks()
        place.agrees(question)
        did.clear()
        val second = notice(one, "Meadow Speech")
        place.stands(runs.copy(state = State.Connecting), isLeaving = false, second)
        assertEquals(second, place.consent)
        assertFalse("it stands over the chat", place.isShown)
        place.agrees(question)
        place.declines(question)
        assertTrue("The first notice answered the second one: $did", did.isEmpty())
        assertEquals(second, place.consent)
        place.agrees(second)
        assertEquals(listOf<Any>(one to OnCall.Agree("Meadow Speech")), did)
        assertEquals(null, place.consent)
        assertTrue(place.isShown)
    }

    @Test
    fun `after Not now nothing opens, and Try again leaves its page where it was`() {
        place.begins(juniper)
        asks()
        did.clear()
        place.declines(question)
        place.agrees(question)
        assertEquals(listOf<Any>(one to OnCall.Decline(HARBOUR)), did)
        stands(null)
        stands(runs)
        assertFalse(place.isShown)

        place.opens()
        stands(failed)
        place.does(one, OnCall.Begin(juniper, language = null))
        val second = notice(CallNumber(5, 6))
        place.stands(failed, isLeaving = false, second)
        assertEquals("each attempt asks for itself", second, place.consent)
        place.declines(second)
        assertTrue(place.isShown)
    }

    @Test
    fun `the question goes with the page below it, with the account and when the core takes it back`() {
        val navigator = Navigator {}
        navigator.open(Destination.Computers)
        val ends = listOf({ place.navigationChanged(navigator.where.value) }, { place.stands(null, isLeaving = true, question) }, { stands(null) })
        for (end in ends) {
            place.begins(juniper)
            place.stands(null, isLeaving = false, notice(CallNumber(did.size.toLong(), 1)))
            assertNotEquals(null, place.consent)
            end()
            assertEquals(null, place.consent)
            stands(null)
            stands(runs)
            assertFalse("no old tap opens the page of a later call", place.isShown)
            stands(null)
        }
        assertFalse(did.any { it is Pair<*, *> && it.second is OnCall.Agree })
    }

    @Test
    fun `a yes that comes too late says why there's no call`() {
        place.begins(juniper)
        asks()
        place.agrees(question)
        then(End.Refused(Refused.Moving))
        assertEquals(juniper to End.Refused(Refused.Moving), place.refused)
        stands(runs)
        assertFalse(place.isShown)
    }

    // ---- The border before the lock. Android has heard it when each call returns, so nothing can be drawn in between. ----

    @Test
    fun `only the page of a call that runs may stand before the lock`() {
        assertEquals("an activity begins with it", false, mayStand)
        stands(runs)
        assertEquals("its page isn't open", false, mayStand)
        place.opens()
        assertEquals(true, mayStand)
        stands(ended)
        assertEquals("“Call ended” for two seconds", true, mayStand)
        stands(null)
        assertEquals(false, mayStand)
    }

    @Test
    fun `it doesn't stand there any more as soon as the call fails, its page is left, or the phone leaves its account`() {
        val ends = listOf({ stands(failed) }, { stands(null) }, { place.closes() }, { place.stands(runs, isLeaving = true) })
        for (end in ends) {
            stands(runs)
            place.opens()
            assertEquals(true, mayStand)
            end()
            assertEquals(false, mayStand)
        }
    }

    @Test
    fun `an activity that Android has made anew hears it, too`() {
        stands(runs)
        place.opens()
        var newOne: Boolean? = null
        place.follows { newOne = it }
        assertEquals(true, newOne)
    }

    @Test
    fun `a call keeps the window across desk setup and repeated activity changes`() {
        stands(runs)
        place.opens()
        val navigator = Navigator {}
        navigator.laysOut(true)
        place.navigationChanged(navigator.where.value)
        repeat(4) { step ->
            navigator.laysOut(step % 2 != 0)
            var mayStand: Boolean? = null
            place.follows { mayStand = it }
            assertTrue(place.isShown)
            assertEquals(true, mayStand)
        }
        navigator.open(Destination.Computers)
        place.navigationChanged(navigator.where.value)
        assertFalse(place.isShown)
    }

    @Test
    fun `everything is hidden from the moment in which the app leaves the screen until the phone is unlocked`() {
        stands(runs)
        place.opens()
        place.isLeft()
        assertTrue("before Android has said anything", place.isLocked)
        place.looks(isPhoneLocked = true)
        assertTrue(place.isLocked)
        // The call ends while the phone is still locked, or an alert is tapped.
        stands(null)
        assertEquals(false, mayStand)
        place.looks(isPhoneLocked = true)
        assertTrue(place.isLocked)
        place.isLeft()
        place.looks(isPhoneLocked = true)
        assertTrue("once more to the lock and back", place.isLocked)
        place.looks(isPhoneLocked = false)
        assertFalse(place.isLocked)
        assertEquals("Android's own pages for the core hear of both", listOf<Any>("lock", "lock"), did)
    }

    /** Hiding it would only show an empty page for a moment after unlocking. */
    @Test
    fun `without the page of a call nothing is hidden`() {
        stands(runs)
        place.isLeft()
        place.looks(isPhoneLocked = true)
        assertFalse(place.isLocked)
    }
}
