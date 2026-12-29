package io.cortexkit.alfonso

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

class CallPlaceTest {
    private val did = ArrayList<Any>()
    private var then: (End) -> Unit = {}

    /** What Android was told last: whether the app may stand before the lock. */
    private var mayStand: Boolean? = null
    private val place = CallPlace(
        { call, what, then -> did += call to what; this.then = then }, { did += "hangs up $it" }, { did += "asks for the camera" }, { did += "lock" },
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
        place.does(one, OnCall.Begin(juniper))
        val numbers = did.map { (it as Pair<*, *>).first }
        assertEquals(2, numbers.toSet().size)
        assertNotEquals(one, numbers[1])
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
        place.does(one, OnCall.Begin(juniper))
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
