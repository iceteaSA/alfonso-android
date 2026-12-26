package io.cortexkit.alfonso.call

import android.Manifest
import android.app.NotificationManager
import android.content.Intent
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraManager
import android.media.AudioManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.os.SystemClock
import android.telecom.DisconnectCause
import androidx.core.telecom.CallAttributesCompat
import androidx.core.telecom.CallControlScope
import androidx.core.telecom.CallsManager
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.webrtc.CapturerObserver
import org.webrtc.VideoFrame

/** From here on, the made-up provider counts somebody as heard. Silence after its way through a codec isn't always zero. */
private const val HEARD = 0.05

private const val SILENCE = 0.005

/** Sound and pictures that left before the gate shut are on their way for so long. */
private const val ON_ITS_WAY = 1_000L

/** Whole calls with real WebRTC, a real microphone and a real camera, as far as a simulated phone has them. */
@RunWith(AndroidJUnit4::class)
class CallOnPhoneTest {
    private val core = MadeUpCore()
    private val providers = mutableListOf<MadeUpProvider>()

    /** What Android tells every app about the cameras. So it's true whatever this module believes. */
    private val camerasInUse = ConcurrentHashMap.newKeySet<String>()
    private val watcher = object : CameraManager.AvailabilityCallback() {
        override fun onCameraUnavailable(id: String) {
            camerasInUse += id
        }

        override fun onCameraAvailable(id: String) {
            camerasInUse -= id
        }
    }
    private val cameras = context.getSystemService(CameraManager::class.java)
    private val audio = context.getSystemService(AudioManager::class.java)
    private val notifications = context.getSystemService(NotificationManager::class.java)

    @Before
    fun start() {
        allow(Manifest.permission.RECORD_AUDIO)
        allow(Manifest.permission.CAMERA)
        openPage()
        cameras.registerAvailabilityCallback(watcher, Handler(Looper.getMainLooper()))
    }

    @After
    fun tidyUp() {
        core.hangUp()
        assertEverythingIsGone()
        providers.forEach { it.goAway() }
        cameras.unregisterAvailabilityCallback(watcher)
    }

    private fun provider(takesPictures: Boolean = true) = MadeUpProvider(takesPictures).also { providers += it }

    private fun google() = MadeUpProvider(kind = Kind.Google).also { providers += it }

    /** Google's messages, one of each sort, and those that the phone says to it. */
    private fun messages(file: String): List<String> {
        val rows = JSONArray(instrumentation.context.assets.open("$file.json").use { String(it.readBytes()) })
        return List(rows.length()) { rows.getJSONObject(it).getJSONObject("message").toString() }
    }

    private fun assertEverythingIsGone() {
        waitUntil("nobody records") { audio.activeRecordingConfigurations.isEmpty() }
        waitUntil("the camera is free") { camerasInUse.isEmpty() }
        waitUntil("the service is gone") { ServiceRun.present == null && notifications.activeNotifications.isEmpty() }
        waitUntil("Android knows of no call") { audio.mode == AudioManager.MODE_NORMAL }
        // One that the test's own provider still uses has another name.
        waitUntil("the thread of the camera is gone") { Thread.getAllStackTraces().keys.none { it.name == "call-camera" || it.name == "call-pictures" } }
    }

    private fun MadeUpProvider.assertHears(what: String) {
        waitUntil("the provider hears the person: $what") { listen(500) > HEARD }
    }

    private fun MadeUpProvider.assertSilence(what: String) {
        Thread.sleep(ON_ITS_WAY)
        val loudest = listen()
        assertTrue("$what: $loudest", loudest < SILENCE)
    }

    private fun MadeUpProvider.assertSees(what: String) = waitUntil("the provider sees something: $what") { look(500) > 0 }

    private fun MadeUpProvider.assertSeesNothing(what: String) {
        Thread.sleep(ON_ITS_WAY)
        assertEquals(what, 0, look())
    }

    // ---- What leaves the phone ----

    @Test
    fun theProviderHearsSomethingOnlyThroughAnOpenGate() {
        val provider = provider()
        core.begin(provider)
        waitUntil("the microphone is open") { audio.activeRecordingConfigurations.isNotEmpty() }
        provider.assertSilence("before the gate opens")
        core.gate(sound = true)
        provider.assertHears("it's open")
        core.shutGate()
        provider.assertSilence("muted")
        core.gate(sound = true)
        provider.assertHears("not muted any more")
        core.gate(sound = true, milliseconds = 2_000)
        Thread.sleep(2_000)
        provider.assertSilence("the time is over, and nobody has said a word")
        core.gate(sound = true)
        provider.assertHears("a new permission")
    }

    @Test
    fun theProviderSeesSomethingOnlyThroughAnOpenGate() {
        val provider = provider()
        core.begin(provider)
        assertEquals(Report.CameraOn(1), core.startCamera())
        provider.assertSeesNothing("before the gate opens")
        core.gate(picture = true)
        provider.assertSees("it's open")
        val (width, height) = provider.pictureSize
        assertTrue("a phone that stands upright sends a picture that does, too: $width × $height", width < height)
        assertTrue("one a second", provider.look(5_000) in 1..6)
        core.shutGate()
        provider.assertSeesNothing("shut")
        core.gate(picture = true, milliseconds = 2_000)
        Thread.sleep(2_000)
        provider.assertSeesNothing("the time is over")
        core.gate(picture = true)
        provider.assertSees("a new permission")

        core.reports.clear()
        assertEquals("the other camera", Report.CameraOn(2), core.startCamera(Lens.Front))
        provider.assertSees("the other camera")
        core.calls.give(Order.StopCamera(core.call))
        waitUntil("the camera is free") { camerasInUse.isEmpty() }
        provider.assertSeesNothing("stopped, although the gate is open")
    }

    @Test
    fun closingTheCallCameraCancelsAQueuedLensChange() {
        fun hasLens(facing: Int) = cameras.cameraIdList.any {
            cameras.getCameraCharacteristics(it).get(CameraCharacteristics.LENS_FACING) == facing
        }
        assumeTrue(hasLens(CameraCharacteristics.LENS_FACING_BACK) && hasLens(CameraCharacteristics.LENS_FACING_FRONT))
        WebRtcConnection.loadLibrary(context)
        val camera = CallCamera(context, CallNumber(0, 42), HeldGate(SystemClock::elapsedRealtime), OwnPicture())
        val observer = object : CapturerObserver {
            override fun onCapturerStarted(success: Boolean) = Unit
            override fun onCapturerStopped() = Unit
            override fun onFrameCaptured(frame: VideoFrame) = Unit
        }
        val first = CountDownLatch(1)
        val waiting = CountDownLatch(1)
        val release = CountDownLatch(1)
        val closed = CountDownLatch(1)
        val frontOpened = CountDownLatch(1)
        val frontWatcher = object : CameraManager.AvailabilityCallback() {
            override fun onCameraUnavailable(id: String) {
                if (cameras.getCameraCharacteristics(id).get(CameraCharacteristics.LENS_FACING) == CameraCharacteristics.LENS_FACING_FRONT) {
                    frontOpened.countDown()
                }
            }
        }
        cameras.registerAvailabilityCallback(frontWatcher, Handler(Looper.getMainLooper()))
        var closeRequested = false
        try {
            camera.start(Lens.Back, observer, { first.countDown() }, {})
            assertTrue("the first lens must be running", first.await(15, TimeUnit.SECONDS))

            val work = CallCamera::class.java.getDeclaredField("work").apply { isAccessible = true }.get(camera) as Handler
            work.post { waiting.countDown(); release.await(15, TimeUnit.SECONDS) }
            assertTrue("the camera worker must be waiting", waiting.await(5, TimeUnit.SECONDS))
            camera.start(Lens.Front, observer, {}, {})
            camera.close { closed.countDown() }
            closeRequested = true
            release.countDown()

            assertTrue("the camera must close", closed.await(15, TimeUnit.SECONDS))
            instrumentation.waitForIdleSync()
            assertEquals("the other lens must not open once the call camera has been told to close", 1L, frontOpened.count)
        } finally {
            if (!closeRequested) camera.close { closed.countDown() }
            release.countDown()
            closed.await(15, TimeUnit.SECONDS)
            cameras.unregisterAvailabilityCallback(frontWatcher)
        }
    }

    /**
     * Only from Android 14 on can one app make two calls that push each other aside. Below that it needs an ordinary phone
     * call: on a simulated phone `adb emu gsm call 5551234`, and then the answer on its screen.
     */
    @Test
    fun onHoldNothingLeavesAndTheMicrophoneIsFree() {
        assumeTrue(Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE)
        val provider = provider()
        core.begin(provider)
        core.gate(sound = true, picture = true)
        core.startCamera()
        provider.assertHears("before the other call")
        core.reports.clear()

        var other: CallControlScope? = null
        CoroutineScope(Dispatchers.Default).launch {
            val attributes = CallAttributesCompat("Another call", Uri.fromParts("sip", "invented", null), CallAttributesCompat.DIRECTION_OUTGOING)
            CallsManager(context).addCall(attributes, {}, {}, {}, {}) {
                other = this
                launch { setActive() }
            }
        }
        core.await<Report.OnHold>()
        waitUntil("the microphone is free") { audio.activeRecordingConfigurations.isEmpty() }
        provider.assertSilence("on hold, although the core hasn't shut the gate")
        provider.assertSeesNothing("on hold")

        val control = other!!
        CoroutineScope(Dispatchers.Default).launch { control.disconnect(DisconnectCause(DisconnectCause.LOCAL)) }
        core.reports.clear()
        core.calls.give(Order.Activate(core.call))
        core.await<Report.Active>()
        provider.assertHears("back from hold")
    }

    // ---- The end ----

    @Test
    fun whateverEndsACallLetsGoOfEverything() {
        val ends = mapOf<String, (MadeUpProvider) -> Unit>(
            "the core" to { core.hangUp() },
            "the core, twice" to { core.hangUp(); core.hangUp() },
            "the notification" to {
                val address = Uri.fromParts("call", "${core.call.high}/${core.call.low}", null)
                context.startService(Intent(context, CallService::class.java).setAction(CallNotice.HANG_UP).setData(address))
                core.await<Report.HangUp>()
            },
            "the provider" to {
                it.hangUp()
                core.await<Report.Lost>()
            },
        )
        for ((name, end) in ends) {
            val provider = provider()
            core.begin(provider)
            core.startCamera()
            core.gate(sound = true, picture = true)
            provider.assertHears(name)
            provider.assertSees(name)
            end(provider)
            assertEverythingIsGone()
            assertTrue("$name: told at most once", core.reports.count { it is Report.HangUp || it is Report.Lost || it is Report.SoundFailed } <= 1)
        }
    }

    @Test
    fun hangingUpAtAnyMomentOfTheBeginningLeavesNothingOpen() {
        for (wait in listOf(0L, 5, 20, 50, 100, 200, 400, 800)) {
            core.prepare()
            Thread.sleep(wait)
            core.hangUp()
            assertEverythingIsGone()
            core.prepare()
            core.await<Report.Ready>()
            core.calls.give(Order.MakeOffer(core.call, Kind.OpenAi))
            Thread.sleep(wait)
            core.hangUp()
            assertEverythingIsGone()
        }
        core.begin(provider())
    }

    @Test
    fun aCameraThatIsStoppedWhileItOpensIsFreeAgain() {
        core.begin(provider())
        for (wait in listOf(0L, 10, 50, 100, 200, 400)) {
            core.calls.give(Order.StartCamera(core.call, 100 + wait, Lens.Back))
            Thread.sleep(wait)
            core.calls.give(Order.StopCamera(core.call))
            waitUntil("the camera is free") { camerasInUse.isEmpty() }
            assertEquals("one answer", 1, core.reports.count { it == Report.CameraOn(100 + wait) || it is Report.CameraOff && it.camera == 100 + wait })
        }
        core.reports.clear()
        assertEquals(Report.CameraOn(1), core.startCamera())
    }

    // ---- Google's voices ----

    @Test
    fun onlyTheChannelThatGoogleOpensCounts() {
        val google = google()
        core.beginWithGoogle(google)
        google.saysElsewhere("not this")
        val says = messages("google-says")
        says.forEach(google::say)
        waitUntil("all of it has arrived") { core.messages().size > says.size }
        assertEquals("each one once, unchanged and in its order", says, core.messages().drop(1))
        val hears = messages("google-hears")
        hears.forEach(core::say)
        waitUntil("Google has heard it") { google.heard.size == hears.size }
        assertEquals(hears, google.heardOnlyThere())
    }

    @Test
    fun aNewConnectionTakesTheCallsSound() {
        val first = google()
        core.beginWithGoogle(first)
        core.gate(sound = true)
        first.assertHears("the first connection")
        first.hangUp()
        core.await<Report.Lost>()
        val second = google()
        core.connectWithGoogle(second)
        second.assertHears("the second connection, without another word to Android")
        first.assertSilence("the first one is over")
        assertEquals("the call is the same", 1, notifications.activeNotifications.size)
        assertEquals(1, core.reports.count { it is Report.Active })
        core.startCamera()
        core.gate(sound = true, picture = true)
        second.assertSees("the camera works again")
    }

    @Test
    fun theFarewellIsSilentAndGoogleStillSpeaks() {
        val google = google()
        core.beginWithGoogle(google)
        core.gate(sound = true)
        google.assertHears("the call runs")
        google.isTalking = true
        core.calls.give(Order.Farewell(core.call))
        // Without an order nobody hears anything any more, and Android knows of no call.
        assertEverythingIsGone()
        google.assertSilence("after the call")
        core.say("""{"event_type":"interaction.complete"}""")
        google.say("""{"event_type":"interaction.completed"}""")
        waitUntil("the last word") { core.messages().last().contains("completed") }
        core.hangUp()
        core.beginWithGoogle(google())
    }

    @Test
    fun theOfferForGoogleHasEverythingThatGoogleNeeds() {
        core.prepare()
        core.makeOffer()
        core.calls.give(Order.Close(core.call, 1))
        core.await<Report.Closed>()
        core.reports.clear()
        core.calls.give(Order.MakeOffer(core.call, Kind.Google))
        val offer = core.await<Report.Offer>().offer!!.text
        val (sound, picture, messages) = offer.split("\r\nm=").drop(1)
        assertTrue("a=sendrecv" in sound && "a=candidate:" in sound)
        assertTrue("a=sendonly" in picture)
        assertEquals("VP8", Regex("a=rtpmap:\\d+ (\\w+)/90000").find(picture)!!.groupValues[1])
        assertTrue(messages.startsWith("application"))
    }

    // ---- What is told ----

    @Test
    fun theOfferIsWholeAndNamesAllKindsOfPictures() {
        core.prepare()
        val offer = core.makeOffer().text
        assertTrue(offer.startsWith("v=0"))
        assertTrue("the core takes no larger one: ${offer.length}", offer.length <= 65_536)
        val (sound, picture, messages) = offer.split("\r\nm=").drop(1)
        assertTrue("a=sendrecv" in sound && "opus" in sound && "a=candidate:" in sound)
        assertTrue(picture.startsWith("video") && "a=sendonly" in picture)
        val kinds = Regex("a=rtpmap:\\d+ (\\w+)/90000").findAll(picture).map { it.groupValues[1] }.toList()
        assertEquals("the one that each provider knows comes first", "VP8", kinds.first())
        assertTrue(kinds.toString(), "VP9" in kinds)
        assertTrue(messages.startsWith("application"))
        assertTrue("the microphone stays closed", audio.activeRecordingConfigurations.isEmpty())
    }

    @Test
    fun anAnswerThatIsNoneLosesTheCall() {
        core.prepare()
        core.makeOffer()
        core.calls.give(Order.Connect(core.call, Sdp("v=0\r\nnonsense")))
        core.await<Report.Lost>()
        assertEverythingIsGone()
    }

    @Test
    fun withoutALineForAPictureNoCameraIsEverOn() {
        val provider = provider(takesPictures = false)
        core.begin(provider)
        assertEquals(Report.CameraOff(1, CameraTrouble.Failed), core.startCamera())
        assertTrue(camerasInUse.isEmpty())
    }

    @Test
    fun aRefusedMicrophoneAndARefusedCameraAreTold() {
        switch(Manifest.permission.RECORD_AUDIO, "ignore")
        core.prepare()
        assertEquals(Hindrance.Microphone, core.await<Report.NotReady>().hindrance)
        assertEquals("the page was asked", 1, core.asked)
        assertEverythingIsGone()

        allow(Manifest.permission.RECORD_AUDIO)
        core.begin(provider())
        switch(Manifest.permission.CAMERA, "ignore")
        assertEquals(Report.CameraOff(1, CameraTrouble.Denied), core.startCamera())
        allow(Manifest.permission.CAMERA)
    }

    @Test
    fun aMicrophoneThatDoesNotOpenIsToldByItsName() {
        val provider = provider()
        core.prepare()
        val answer = provider.answer(core.makeOffer())
        // It was allowed when the call began, and Android refuses it now, as the security app of a phone's maker can.
        switch(Manifest.permission.RECORD_AUDIO, "deny")
        core.calls.give(Order.Connect(core.call, answer))
        core.calls.give(Order.Activate(core.call))
        core.await<Report.SoundFailed>()
        assertEverythingIsGone()
        assertFalse("the connection isn't what failed", core.reports.any { it is Report.Lost })
        allow(Manifest.permission.RECORD_AUDIO)
    }

    @Test
    fun bothSidesAreHeard() {
        val provider = provider()
        core.begin(provider)
        SystemClock.sleep(3_000)
        assertNull("the gate is shut, and the voice is quiet", core.reports.find { it is Report.Heard })
        provider.isTalking = true
        waitUntil("the voice is heard") { Report.Heard(core.call, Side.Fonso) in core.reports }
        core.gate(sound = true)
        waitUntil("the person is heard") { Report.Heard(core.call, Side.Person) in core.reports }
    }

    @Test
    fun theSoundHasWays() {
        core.begin(provider())
        waitUntil("there are ways") { core.ways.present != null && core.ways.ways.isNotEmpty() }
        val other = core.ways.ways.find { it != core.ways.present } ?: return
        core.calls.choose(other)
        waitUntil("the sound takes the other way") { core.ways.present == other }
    }

    @Test
    fun theOwnPictureComesAndGoesWithTheCamera() {
        val page = CallPage.page!!
        instrumentation.runOnMainSync { page.place.addView(core.calls.ownPicture(page)) }
        core.begin(provider())
        repeat(5) {
            core.startCamera(if (it % 2 == 0) Lens.Back else Lens.Front)
            Thread.sleep(200)
        }
        // The page is built anew while the camera is on.
        instrumentation.runOnMainSync {
            page.place.removeAllViews()
            page.place.addView(core.calls.ownPicture(page))
        }
        Thread.sleep(500)
        core.hangUp()
        assertEverythingIsGone()
        instrumentation.runOnMainSync { page.place.removeAllViews() }
    }

    @Test
    fun noAddressAndNoWordGetsIntoTheLog() {
        shell("logcat -c")
        val provider = provider()
        core.prepare()
        val offer = core.makeOffer()
        val answer = provider.answer(offer)
        core.calls.give(Order.Connect(core.call, answer))
        provider.say("""{"type":"session.output_transcript.delta","delta":"the upper path"}""")
        core.await<Report.Provider>()
        core.hangUp()
        assertEverythingIsGone()
        val log = shell("logcat -d --pid=${Process.myPid()}")
        assertTrue("there is a log", log.isNotBlank())
        assertFalse("upper path" in log)
        val secrets = listOf(offer, answer).flatMap { sdp ->
            sdp.text.lines().filter { it.startsWith("a=candidate:") || it.startsWith("a=ice-pwd:") || it.startsWith("a=fingerprint:") }
        }
        assertTrue(secrets.size >= 6)
        for (secret in secrets) {
            val inside = secret.substringAfter(':')
            assertFalse("a line of the connection is in the log", inside in log)
            if (secret.startsWith("a=candidate:")) {
                val address = inside.split(' ')[4]
                assertFalse("an address is in the log", address.length > 7 && address != "127.0.0.1" && address in log)
            }
        }
    }
}
