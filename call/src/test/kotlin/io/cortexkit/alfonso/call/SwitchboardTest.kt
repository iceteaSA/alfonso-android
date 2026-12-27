package io.cortexkit.alfonso.call

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SwitchboardTest {
    private var now = 0L
    private val gate = HeldGate { now }
    private val parts = FakeParts()
    private val reports = mutableListOf<Report>()
    private val ways = mutableListOf<SoundWays>()
    private val switchboard = Switchboard(parts, gate, reports::add, ways::add)

    private fun give(vararg orders: Order) = orders.forEach(switchboard::handle)

    /** What was told since the last look. */
    private fun told() = reports.toList().also { reports.clear() }

    private fun getReady(call: CallNumber = ONE) {
        give(Order.Prepare(call, JUNIPER))
        parts.answer(true)
        parts.service.events.began()
        parts.system.events.began()
        assertEquals(listOf(Report.Ready(call)), told())
    }

    private fun begin(call: CallNumber = ONE) {
        getReady(call)
        give(Order.MakeOffer(call, Kind.OpenAi))
        parts.connection.events.offer(Sdp("v=0"))
        give(Order.Connect(call, Sdp("v=0 answer")), Order.Activate(call))
        parts.system.events.active()
        give(Order.Gate(call, sound = true, picture = true, until = 100_000))
        now += OLD_SOUND
        told()
        assertTrue(gate.letsSound(call))
    }

    private fun startCamera(camera: Long = 7, lens: Lens = Lens.Back) {
        give(Order.StartCamera(ONE, camera, lens))
    }

    private fun assertEverythingIsGone(call: CallNumber = ONE) {
        assertTrue("each part once: ${parts.ends(call)}", parts.ends(call).all { it == 1 })
        assertFalse(gate.letsSound(call) || gate.letsPicture(call))
        assertFalse(parts.connections.any { it.call == call && (it.isSoundOn || it.lens != null) })
        assertEquals(SoundWays.None, ways.last())
        assertFalse(parts.isDarkAtEar)
    }

    // ---- Getting ready ----

    @Test
    fun aCallBeginsStepByStep() {
        give(Order.Prepare(ONE, JUNIPER))
        assertTrue("the service waits for the microphone", parts.services.isEmpty())
        parts.answer(true)
        assertTrue("the call waits for the service", parts.systems.isEmpty())
        parts.service.events.began()
        assertEquals(emptyList<Report>(), told())
        parts.system.events.began()
        assertEquals(listOf(Report.Ready(ONE)), told())
    }

    @Test
    fun aRefusedMicrophoneIsTold() {
        give(Order.Prepare(ONE, JUNIPER))
        parts.answer(false)
        assertEquals(listOf(Report.NotReady(ONE, Hindrance.Microphone)), told())
        assertTrue(parts.services.isEmpty())
    }

    @Test
    fun aServiceThatMayNotBeginIsTold() {
        give(Order.Prepare(ONE, JUNIPER))
        parts.answer(true)
        parts.service.events.refused()
        assertEquals(listOf(Report.NotReady(ONE, Hindrance.System)), told())
        assertEverythingIsGone()
    }

    @Test
    fun aCallThatMayNotBeginIsTold() {
        give(Order.Prepare(ONE, JUNIPER))
        parts.answer(true)
        parts.service.events.began()
        parts.system.events.refused()
        assertEquals(listOf(Report.NotReady(ONE, Hindrance.System)), told())
        assertEverythingIsGone()
    }

    @Test
    fun aPageThatAnswersTwiceBeginsOneCall() {
        give(Order.Prepare(ONE, JUNIPER))
        val answer = parts.questions.single()
        answer(true)
        answer(true)
        answer(false)
        assertEquals(1, parts.services.size)
        assertEquals(emptyList<Report>(), told())
    }

    @Test
    fun hangingUpAtAnyMomentOfTheBeginningEndsWhatIsThere() {
        for (steps in 0..7) SwitchboardTest().endsAfter(steps)
    }

    /** The core doesn't answer in this test, and nothing waits for it. */
    @Test
    fun endCallOnThePageEndsEverythingByItselfAndTellsTheCoreOnce() {
        for (steps in 0..7) SwitchboardTest().run {
            goesTo(steps)
            switchboard.hangUp(TWO)
            assertEquals("another call", emptyList<Report>(), told())
            switchboard.hangUp(ONE)
            switchboard.hangUp(ONE)
            assertEquals("after $steps steps", listOf(Report.HangUp(ONE)), told())
            assertEverythingIsGone()
        }
    }

    private fun goesTo(steps: Int) {
        val moments = listOf<() -> Unit>(
            { parts.answer(true) },
            { parts.service.events.began() },
            { parts.system.events.began() },
            { give(Order.MakeOffer(ONE, Kind.OpenAi)) },
            { parts.connection.events.offer(Sdp("v=0")) },
            { give(Order.Activate(ONE)) },
            { parts.system.events.active() },
        )
        give(Order.Prepare(ONE, JUNIPER))
        moments.take(steps).forEach { it() }
        told()
    }

    private fun endsAfter(steps: Int) {
        goesTo(steps)
        give(Order.HangUp(ONE), Order.HangUp(ONE))
        assertEverythingIsGone()
        // What was on its way when it ended.
        parts.questions.toList().forEach { it(true) }
        parts.services.forEach { it.events.began() }
        parts.systems.forEach { it.events.began(); it.events.active() }
        parts.connections.forEach { it.events.offer(Sdp("v=0")); it.events.lost(); it.events.soundFailed(); it.events.heard(Side.Fonso) }
        give(Order.MakeOffer(ONE, Kind.OpenAi), Order.Activate(ONE), Order.StartCamera(ONE, 7, Lens.Back))
        assertEquals("after $steps steps", emptyList<Report>(), told())
        assertEverythingIsGone()
    }

    // ---- The connection ----

    @Test
    fun anOfferThatCannotBeMadeEndsTheCall() {
        getReady()
        give(Order.MakeOffer(ONE, Kind.OpenAi))
        parts.connection.events.offer(null)
        assertEquals(listOf(Report.Offer(ONE, null)), told())
        assertEverythingIsGone()
    }

    @Test
    fun anErrorBeforeTheOfferIsItsAnswer() {
        getReady()
        give(Order.MakeOffer(ONE, Kind.OpenAi))
        parts.connection.events.lost()
        assertEquals(listOf(Report.Offer(ONE, null)), told())
        assertEverythingIsGone()
    }

    @Test
    fun aLostConnectionEndsTheCallAndIsToldOnce() {
        begin()
        parts.connection.events.lost()
        parts.connection.events.lost()
        assertEquals(listOf(Report.Lost(ONE)), told())
        assertEverythingIsGone()
        give(Order.HangUp(ONE))
        assertEverythingIsGone()
    }

    @Test
    fun whatTheProviderSaysIsPassedOnInItsOrder() {
        begin()
        val words = listOf("a", "b", "c").map(String::toByteArray)
        words.forEach(parts.connection.events::message)
        assertEquals(words, told().map { (it as Report.Provider).message })
        parts.connection.events.heard(Side.Person)
        assertEquals(listOf(Report.Heard(ONE, Side.Person)), told())
    }

    // ---- The sound ----

    @Test
    fun theMicrophoneOpensOnlyWithAndroidsSound() {
        getReady()
        give(Order.MakeOffer(ONE, Kind.OpenAi))
        parts.connection.events.offer(Sdp("v=0"))
        give(Order.Connect(ONE, Sdp("v=0 answer")))
        assertFalse(parts.connection.isSoundOn)
        assertEquals(0, parts.service.runs)
        give(Order.Activate(ONE))
        assertFalse(parts.connection.isSoundOn)
        told()
        parts.system.events.active()
        assertTrue(parts.connection.isSoundOn)
        assertEquals(listOf(Report.Active(ONE)), told())
        assertEquals("the notification counts from now on", 1, parts.service.runs)
        parts.system.events.active()
        assertEquals("the same news is told once", emptyList<Report>(), told())
    }

    @Test
    fun onHoldTheMicrophoneIsLetGoOf() {
        begin()
        parts.system.events.onHold()
        assertFalse(parts.connection.isSoundOn)
        assertFalse(gate.letsSound(ONE) || gate.letsPicture(ONE))
        parts.system.events.onHold()
        assertEquals(listOf(Report.OnHold(ONE)), told())
        // A button in the car brings it back without an order.
        parts.system.events.active()
        assertTrue(parts.connection.isSoundOn)
        assertEquals(listOf(Report.Active(ONE)), told())
        assertEquals("it's still the same call", 1, parts.service.runs)
    }

    @Test
    fun aSystemResumeStartsTheNotificationWhenAndroidFirstRefusedTheSound() {
        getReady()
        give(Order.MakeOffer(ONE, Kind.OpenAi))
        parts.connection.events.offer(Sdp("v=0"))
        give(Order.Connect(ONE, Sdp("v=0 answer")))
        give(Order.Activate(ONE))
        parts.system.events.onHold()
        told()

        parts.system.events.active()

        assertEquals(listOf(Report.Active(ONE)), told())
        assertEquals("the notification still says Connecting after Android resumes the call", 1, parts.service.runs)
    }

    @Test
    fun aVoiceThatConnectsOnHoldDoesNotAskForSound() {
        getReady()
        takeWay(SoundWay.Kind.Earpiece)
        parts.system.events.onHold()
        give(Order.VoiceReady(ONE))
        assertEquals(0, parts.system.activations)
        assertEquals(0, parts.service.runs)
        assertFalse(parts.isDarkAtEar)

        parts.system.events.active()
        assertEquals(1, parts.service.runs)
        assertTrue(parts.isDarkAtEar)
        give(Order.VoiceReady(ONE))

        assertEquals(listOf(Report.OnHold(ONE), Report.Active(ONE)), told())
        assertEquals(1, parts.service.runs)
    }

    @Test
    fun systemSoundCanArriveBeforeTheRunningPage() {
        getReady()
        parts.system.events.active()
        assertEquals(0, parts.service.runs)

        give(Order.VoiceReady(TWO))
        assertEquals(0, parts.service.runs)
        give(Order.VoiceReady(ONE))

        assertEquals(listOf(Report.Active(ONE)), told())
        assertEquals(0, parts.system.activations)
        assertEquals(1, parts.service.runs)
    }

    @Test
    fun eachWishForTheSoundIsAnswered() {
        begin()
        parts.system.events.onHold()
        told()
        give(Order.Activate(ONE))
        assertEquals(2, parts.system.activations)
        parts.system.events.onHold()
        assertEquals("the other call keeps it", listOf(Report.OnHold(ONE)), told())
        give(Order.Activate(ONE))
        parts.system.events.active()
        assertEquals(listOf(Report.Active(ONE)), told())
        give(Order.Activate(ONE))
        parts.system.events.active()
        assertEquals("also when it's there already", listOf(Report.Active(ONE)), told())
    }

    @Test
    fun aCarThatIsFasterThanTheConnectionFindsTheSoundLater() {
        getReady()
        parts.system.events.active()
        assertEquals(listOf(Report.Active(ONE)), told())
        assertEquals("nothing runs yet", 0, parts.service.runs)
        give(Order.MakeOffer(ONE, Kind.OpenAi))
        assertTrue(parts.connection.isSoundOn)
    }

    // ---- The camera ----

    @Test
    fun aCameraIsOnOnlyWithItsFirstPicture() {
        begin()
        startCamera()
        assertEquals(Lens.Back, parts.connection.lens)
        assertEquals(emptyList<Report>(), told())
        parts.connection.on!!()
        parts.connection.on!!()
        assertEquals(listOf(Report.CameraOn(7)), told())
        give(Order.StopCamera(ONE), Order.StopCamera(ONE))
        assertNull(parts.connection.lens)
        assertEquals(emptyList<Report>(), told())
    }

    @Test
    fun aCameraThatMayNotOrCannotStartIsTold() {
        begin()
        parts.mayUseCamera = false
        give(Order.StartCamera(ONE, 7, Lens.Back))
        assertEquals(listOf(Report.CameraOff(7, CameraTrouble.Denied)), told())

        parts.mayUseCamera = true
        startCamera(9)
        parts.connection.off!!()
        parts.connection.off!!()
        assertEquals(listOf(Report.CameraOff(9, CameraTrouble.Failed)), told())
        assertNull(parts.connection.lens)
    }

    @Test
    fun aCameraThatStopsByItselfIsTold() {
        begin()
        startCamera()
        parts.connection.on!!()
        told()
        parts.connection.off!!()
        assertEquals(listOf(Report.CameraOff(7, CameraTrouble.Failed)), told())
        assertNull(parts.connection.lens)
    }

    @Test
    fun turningTakesThePlaceOfTheFirstCamera() {
        begin()
        startCamera(7)
        val firstOn = parts.connection.on!!
        val firstOff = parts.connection.off!!
        startCamera(8, Lens.Front)
        assertEquals("the first order gets its answer, too", listOf(Report.CameraOff(7, CameraTrouble.Failed)), told())
        firstOn()
        firstOff()
        assertEquals(emptyList<Report>(), told())
        assertEquals(Lens.Front, parts.connection.lens)
        parts.connection.on!!()
        assertEquals(listOf(Report.CameraOn(8)), told())
    }

    @Test
    fun aCameraThatIsStoppedWhileItStartsGetsItsAnswer() {
        begin()
        startCamera()
        val lateOn = parts.connection.on!!
        give(Order.StopCamera(ONE))
        assertEquals(listOf(Report.CameraOff(7, CameraTrouble.Failed)), told())
        assertNull(parts.connection.lens)
        lateOn()
        assertEquals("its first picture comes too late", emptyList<Report>(), told())
    }

    // ---- The ear ----

    private fun takeWay(kind: SoundWay.Kind) = SoundWay("1", kind, "").let { parts.system.events.ways(SoundWays(listOf(it), it)) }

    @Test
    fun theScreenGoesDarkOnlyForWhoeverListensAtTheEar() {
        val earpiece = SoundWay("1", SoundWay.Kind.Earpiece, "")
        assertTrue(isAtEar(hasSound = true, earpiece, isCameraUsed = false))
        assertFalse("before it runs, or on hold", isAtEar(hasSound = false, earpiece, isCameraUsed = false))
        assertFalse("whoever shows something looks at the screen", isAtEar(hasSound = true, earpiece, isCameraUsed = true))
        assertFalse("nobody knows yet", isAtEar(hasSound = true, null, isCameraUsed = false))
        for (kind in SoundWay.Kind.entries - SoundWay.Kind.Earpiece) {
            assertFalse(kind.name, isAtEar(hasSound = true, SoundWay("1", kind, ""), isCameraUsed = false))
        }
    }

    @Test
    fun theScreenComesBackWithEachChange() {
        getReady()
        takeWay(SoundWay.Kind.Earpiece)
        assertEquals("it doesn't run yet", emptyList<Boolean>(), parts.darkAtEar)
        give(Order.MakeOffer(ONE, Kind.OpenAi), Order.Activate(ONE))
        parts.system.events.active()
        assertTrue(parts.isDarkAtEar)

        takeWay(SoundWay.Kind.Speaker)
        assertFalse(parts.isDarkAtEar)
        takeWay(SoundWay.Kind.Earpiece)
        assertTrue(parts.isDarkAtEar)

        give(Order.StartCamera(ONE, 7, Lens.Back))
        assertFalse("from the tap on", parts.isDarkAtEar)
        give(Order.StopCamera(ONE))
        assertTrue(parts.isDarkAtEar)

        parts.system.events.onHold()
        assertFalse(parts.isDarkAtEar)
        parts.system.events.active()
        assertTrue(parts.isDarkAtEar)

        parts.connection.events.lost()
        assertFalse("without a word from the core", parts.isDarkAtEar)
        assertEquals("each change is one", parts.darkAtEar, List(parts.darkAtEar.size) { it % 2 == 0 })
        takeWay(SoundWay.Kind.Earpiece)
        assertFalse(parts.isDarkAtEar)
    }

    // ---- The end ----

    @Test
    fun whateverEndsACallEndsAllOfIt() {
        val ends = mapOf<String, Pair<SwitchboardTest.() -> Unit, Report?>>(
            "the core" to Pair({ give(Order.HangUp(ONE)) }, null),
            "the notification" to Pair({ parts.service.events.hangUp() }, Report.HangUp(ONE)),
            "Android" to Pair({ parts.system.events.ended() }, Report.HangUp(ONE)),
            "the service" to Pair({ parts.service.events.gone() }, Report.HangUp(ONE)),
            "the provider" to Pair({ parts.connection.events.lost() }, Report.Lost(ONE)),
            "a dead microphone" to Pair({ parts.connection.events.soundFailed() }, Report.SoundFailed(ONE)),
        )
        for ((name, end) in ends) {
            val test = SwitchboardTest()
            test.begin()
            test.startCamera()
            test.parts.connection.on!!()
            test.told()
            end.first(test)
            assertEquals(name, listOfNotNull(end.second), test.told())
            test.assertEverythingIsGone()
            for (second in ends.values) second.first(test)
            assertEquals("a second end after $name", emptyList<Report>(), test.told())
            test.assertEverythingIsGone()
        }
    }

    @Test
    fun whateverEndsACallGivesTheScreenBack() {
        val ends = listOf<SwitchboardTest.() -> Unit>(
            { give(Order.HangUp(ONE)) },
            { parts.service.events.hangUp() },
            { parts.service.events.gone() },
            { parts.system.events.ended() },
            { parts.connection.events.lost() },
            { parts.connection.events.soundFailed() },
        )
        for (end in ends) {
            val test = SwitchboardTest()
            test.begin()
            test.takeWay(SoundWay.Kind.Earpiece)
            assertTrue(test.parts.isDarkAtEar)
            test.parts.connection.failsToClose = true
            test.end()
            test.assertEverythingIsGone()
        }
    }

    @Test
    fun oneThatFailsToCloseLeavesNothingElseOpen() {
        begin()
        parts.connection.failsToClose = true
        give(Order.HangUp(ONE))
        assertEverythingIsGone()
    }

    @Test
    fun hangingUpForAnUnknownCallChangesNothing() {
        give(Order.HangUp(TWO))
        begin()
        give(Order.HangUp(TWO))
        assertEquals(listOf(0, 0, 0), parts.ends(ONE))
        assertTrue(gate.letsSound(ONE))
    }

    @Test
    fun aCallThatADeadCoreHasLeftBehindMakesPlace() {
        begin(ONE)
        give(Order.Prepare(TWO, JUNIPER))
        assertEverythingIsGone(ONE)
        parts.connections.first().events.lost()
        parts.answer(true)
        parts.service.events.began()
        parts.system.events.began()
        assertEquals(listOf(Report.Ready(TWO)), told())
    }

    @Test
    fun whatIsSaidOutsideOfTheAppIsPassedOn() {
        begin()
        parts.system.events.muted(true)
        assertEquals(listOf(Report.Mute(ONE, true)), told())
        val speaker = SoundWay("1", SoundWay.Kind.Speaker, "Speaker")
        parts.system.events.ways(SoundWays(listOf(speaker), speaker))
        assertEquals(SoundWays(listOf(speaker), speaker), ways.last())
        switchboard.choose(speaker)
        assertEquals(speaker, parts.system.chosen)
    }
}
