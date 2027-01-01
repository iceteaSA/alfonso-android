package io.cortexkit.alfonso.calls

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.call.CameraTrouble
import io.cortexkit.alfonso.bridge.call.Doing
import io.cortexkit.alfonso.bridge.call.Lens
import io.cortexkit.alfonso.bridge.call.Said
import io.cortexkit.alfonso.bridge.call.Side
import io.cortexkit.alfonso.bridge.call.Why
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class CallTest : ScreenTest() {
    private val did = ArrayList<OnCall>()
    private val went = ArrayList<ToCall>()
    private val card = ApprovalKey(ComputerKey("home-pc"), ApprovalId("el_1"))

    @Composable
    private fun Shown(page: CallPage, with: AroundCall = around) = CallScreen(page, with, { did += it }, { went += it }) { Scene() }

    private fun looksLike(name: String, page: CallPage, with: AroundCall = around, on: List<Display> = listOf(Display.Light)) = looks(name, on) { Shown(page, with) }

    private fun tapped(page: CallPage, vararg names: String, with: AroundCall = around, after: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {}) = screen({ Shown(page, with) }) {
        for (name in names) {
            val signs = onAllNodesWithContentDescription(name)
            val isSign = signs.fetchSemanticsNodes().isNotEmpty()
            (if (isSign) signs[0] else onNodeWithText(name)).performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
        }
        after()
    }

    // ---- How it looks ----

    @Test
    fun `it's being made`() = looksLike("159-connecting", connecting.copy(camera = CameraPage.NotOffered))

    @Test
    fun `the Fonso speaks`() = looksLike("160-speaks", speaks, on = Display.all + Display.Side)

    @Test
    fun `something is looked up`() = looksLike("161-looks-up", asks.copy(doing = Doing.LookingUp), around.copy(sound = aloud))

    @Test
    fun `something was passed on`() = looksLike("161b-passed-on", asks.copy(said = Said(Side.Person, "Please add the walking time with a pram."), doing = Doing.PassedOn))

    @Test
    fun `with the camera`() = looksLike(
        "162-camera",
        speaks.copy(state = running(3, 41), camera = CameraPage.On(Lens.Back), said = Said(Side.Fonso, "I see the sign at the fork. The upper path is the one to the right.")),
        around.copy(sound = aloud), Display.all + Display.Side,
    )

    @Test
    fun `with the camera, muted, on a phone on its side`() = looksLike(
        "162e-camera-muted",
        speaks.copy(state = running(3, 41), isMuted = true, camera = CameraPage.On(Lens.Back), doing = Doing.LookingUp, said = Said(Side.Fonso, "I see the sign at the fork. The upper path is the one to the right.")),
        around.copy(sound = aloud), listOf(Display.Side),
    )

    @Test
    fun `the camera starts`() = looksLike("162b-camera-starts", asks.copy(camera = CameraPage.Starting(Lens.Back)))

    @Test
    fun `the camera isn't allowed`() = looksLike("162c-camera-denied", speaks.copy(camera = CameraPage.Off(CameraTrouble.Denied)), on = listOf(Display.Light, Display.Large))

    @Test
    fun `the camera has failed`() = looksLike("162d-camera-failed", asks.copy(camera = CameraPage.Off(CameraTrouble.Failed)))

    @Test
    fun `the microphone is off`() = looksLike("160b-muted", speaks.copy(isMuted = true), on = listOf(Display.Light, Display.Dark))

    @Test
    fun `it's on hold`() = looksLike("160c-on-hold", speaks.copy(isOnHold = true, isMuted = true), on = Display.all)

    @Test
    fun `the line is gone and comes back`() = looksLike("160d-connecting-again", speaks.copy(isConnectingAgain = true))

    @Test
    fun `nobody has said a word`() = looksLike("160e-quiet", speaks.copy(said = null, camera = CameraPage.NotOffered))

    @Test
    fun `the phone is locked`() = looksLike("160f-locked", speaks.copy(doing = Doing.PassedOn, isMuted = true), around.copy(isLocked = true), listOf(Display.Light, Display.Dark))

    @Test
    fun `headphones are there`() = looks("160g-sound-ways", listOf(Display.Light, Display.Dark), before = {
        onNodeWithContentDescription("Speaker").performTouchInput { click() }
    }) { Shown(speaks, around.copy(sound = inBuds)) }

    @Test
    fun `it couldn't begin`() = looksLike("164-spend-limit", over(Why.SpendLimit(card = "el_1")).copy(card = card), on = Display.all)

    /** The computer has named no card, or it isn't paired any more. */
    @Test
    fun `it couldn't begin, and no card helps`() = looksLike("164-spend-limit-no-card", over(Why.SpendLimit(card = null)))

    /** Nobody knows whether a limit was reached, so there's no card, and trying again helps. */
    @Test
    fun `it couldn't begin, because the limits couldn't be checked`() =
        looksLike("164e-spend-not-checked", over(Why.SpendingNotChecked(unsettled = false)), on = listOf(Display.Light, Display.Large))

    @Test
    fun `it ended, because the limits couldn't be checked`() = looksLike("164f-spend-unsettled", over(Why.SpendingNotChecked(unsettled = true), wasRunning = true))

    @Test
    fun `the microphone isn't allowed`() = looksLike("164b-microphone-denied", over(Why.MicrophoneDenied, canTryAgain = false))

    @Test
    fun `trying again doesn't help`() = looksLike("164c-stays-home", over(Why.VoiceStaysHome, canTryAgain = false))

    @Test
    fun `the computer is away`() = looksLike("164d-no-connection", over(Why.NoConnection))

    @Test
    fun `it has ended`() = looksLike("164e-ended", over(Why.HungUp, wasRunning = true, canTryAgain = false, closesByItself = true))

    @Test
    fun `it has ended with a reason`() = looksLike("164f-ended-provider", over(Why.ProviderLost, wasRunning = true, closesByItself = true))

    // ---- What a tap does ----

    @Test
    fun `each button says what the person wants`() {
        tapped(speaks, "Mute", "Speaker", "Camera", "End call", "Back")
        assertEquals(listOf(OnCall.Mute(on = true), OnCall.Camera(on = true), OnCall.HangUp), did)
        assertEquals(listOf(ToCall.Sound(loud), ToCall.Below), went)
    }

    @Test
    fun `what is on is switched off`() {
        tapped(speaks.copy(isMuted = true, camera = CameraPage.On(Lens.Back)), "Unmute", "Speaker", "Camera", "Turn to the front camera", with = around.copy(sound = aloud))
        assertEquals(listOf(OnCall.Mute(on = false), OnCall.Camera(on = false), OnCall.TurnCamera), did)
        assertEquals(listOf<ToCall>(ToCall.Sound(ear)), went)
    }

    /** Whoever has tapped the camera by mistake doesn't wait for it. */
    @Test
    fun `a camera that starts can be switched off`() {
        tapped(speaks.copy(camera = CameraPage.Starting(Lens.Back)), "Camera")
        assertEquals(listOf<OnCall>(OnCall.Camera(on = false)), did)
    }

    @Test
    fun `with headphones the button opens the list`() {
        tapped(speaks, "Speaker", "Phone", with = around.copy(sound = inBuds))
        assertEquals(listOf(ToCall.NamesHeadphones, ToCall.Sound(ear)), went)
    }

    @Test
    fun `a call on hold can go on`() {
        tapped(speaks.copy(isOnHold = true), "Resume call")
        assertEquals(listOf<OnCall>(OnCall.Resume), did)
    }

    @Test
    fun `a call that couldn't begin is tried again or closed`() {
        tapped(over(Why.CouldNotStart), "Try again", "Close")
        assertEquals(listOf(OnCall.Begin(juniper, language = null), OnCall.Close), did)
    }

    @Test
    fun `what isn't allowed leads to the settings`() {
        tapped(over(Why.MicrophoneDenied, canTryAgain = false), "Open settings")
        tapped(speaks.copy(camera = CameraPage.Off(CameraTrouble.Denied)), "Open settings")
        assertEquals(listOf<ToCall>(ToCall.Settings, ToCall.Settings), went)
        assertEquals(emptyList<OnCall>(), did)
    }

    @Test
    fun `the card that lifts the limit is opened`() {
        for (page in listOf(over(Why.SpendLimit(card = "el_1")), over(Why.SpendLimit(card = "el_1"), wasRunning = true))) {
            went.clear()
            tapped(page.copy(card = card), "Open the card")
            assertEquals(listOf<ToCall>(ToCall.Card(card)), went)
        }
        assertEquals("the call's own page is put away by whoever opens the card", emptyList<OnCall>(), did)
        screen({ Shown(over(Why.SpendLimit(card = null))) }) { onAllNodesWithText("Open the card").assertCountEquals(0) }
    }

    // ---- Promises ----

    @Test
    fun `whatever state a call is in, it can be ended`() {
        val all = listOf(
            connecting, speaks, speaks.copy(isOnHold = true), speaks.copy(isConnectingAgain = true), speaks.copy(isMuted = true), speaks.copy(camera = CameraPage.On(Lens.Front)),
            connecting.copy(name = null, computer = null),
        )
        for (page in all) for (with in listOf(around, around.copy(isLocked = true), around.copy(sound = SoundWays.None))) {
            did.clear()
            tapped(page, "End call", with = with)
            assertEquals("$page $with", listOf<OnCall>(OnCall.HangUp), did)
        }
    }

    /** The camera's button comes when the call has begun, just when somebody may be about to end it. */
    @Test
    fun `End call stays where it is when the camera's button comes`() {
        val places = listOf(CameraPage.NotOffered, CameraPage.Off(null)).map { camera ->
            var place = 0f
            screen({ Shown(connecting.copy(camera = camera)) }) { place = onNodeWithContentDescription("End call").getUnclippedBoundsInRoot().left.value }
            place
        }
        assertEquals(places[0], places[1], 0.5f)
    }

    /** The core may hang, or its answer may take a moment. The call has ended all the same, and the page must not look as if it went on. */
    @Test
    fun `after End call the page says so without the core`() = screen({ Shown(speaks.copy(camera = CameraPage.On(Lens.Back)), around.copy(hasHungUp = true)) }) {
        onNodeWithText("Call ended").assertExists()
        onAllNodesWithContentDescription("End call").assertCountEquals(0)
        onAllNodesWithContentDescription("Turn to the front camera").assertCountEquals(0)
    }

    @Test
    fun `a locked phone shows nothing of the talk`() {
        val talk = speaks.copy(doing = Doing.LookingUp, camera = CameraPage.On(Lens.Back))
        screen({ Shown(talk, around.copy(isLocked = true)) }) {
            for (words in listOf("upper path", "Looking it up")) onAllNodesWithText(words, substring = true).assertCountEquals(0)
            for (name in listOf("Camera", "Turn to the front camera")) onAllNodesWithContentDescription(name).assertCountEquals(0)
        }
    }
}
