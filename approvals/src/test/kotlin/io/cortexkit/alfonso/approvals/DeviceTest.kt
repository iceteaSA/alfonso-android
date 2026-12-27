package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnCard
import io.cortexkit.alfonso.bridge.devices.About
import io.cortexkit.alfonso.bridge.devices.Approvals
import io.cortexkit.alfonso.bridge.devices.Arrival
import io.cortexkit.alfonso.bridge.devices.Button
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Check
import io.cortexkit.alfonso.bridge.devices.Digits
import io.cortexkit.alfonso.bridge.devices.Doubt
import io.cortexkit.alfonso.bridge.devices.Ended
import io.cortexkit.alfonso.bridge.devices.Entry
import io.cortexkit.alfonso.bridge.devices.How
import io.cortexkit.alfonso.bridge.devices.Key
import io.cortexkit.alfonso.bridge.devices.Kind
import io.cortexkit.alfonso.bridge.devices.Line
import io.cortexkit.alfonso.bridge.devices.Page
import io.cortexkit.alfonso.bridge.devices.SignIn
import io.cortexkit.alfonso.bridge.devices.Silence
import io.cortexkit.alfonso.bridge.devices.State
import io.cortexkit.alfonso.bridge.devices.Step
import io.cortexkit.alfonso.bridge.devices.System
import io.cortexkit.alfonso.bridge.devices.Tap
import io.cortexkit.alfonso.bridge.devices.Then
import io.cortexkit.alfonso.bridge.devices.Typed
import io.cortexkit.alfonso.bridge.devices.Version
import io.cortexkit.alfonso.bridge.devices.Who
import io.cortexkit.alfonso.bridge.devices.Yes
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class DeviceTest : AllowingTest() {
    private val mila = Address("mila@example.com")
    private val joins = Page(
        CardId(Kind.Device, "d1"), Version(4), About.Joins, Who.Computer, "Mila’s laptop", SignIn.GitHub, System.Linux, now - 4 * MINUTE, joinsAsWholeComputer = true, replaces = null,
        silence = Silence(Then.Joins, now + 2 * 24 * 60 * MINUTE, isEarliest = false, isDue = false), code = null, state = State.Waiting, no = true, yes = Yes.Offered, line = null, check = Check.Checked,
        approvals = Approvals(Key.Ready, isSettingUp = false, line = null),
    )
    private val removal = joins.copy(
        id = CardId(Kind.Removal, "x1"), about = About.IsRemoved, silence = Silence(Then.IsRemoved, now + 24 * 60 * MINUTE, isEarliest = true, isDue = false), joinsAsWholeComputer = false, code = Digits("4071 9385 2110"),
    )

    private fun looks(name: String, page: Page, on: List<Display> = listOf(Display.Light)) = looks(name, on) { DeviceScreen(page, mila, Means.Fingerprint) {} }

    /** The field shows what was typed into it and not what the page says, so somebody has to type. */
    private fun typed(name: String, code: String, entry: Entry, on: List<Display> = listOf(Display.Light)) =
        looks(name, on, before = { onNode(hasSetTextAction()).performTextInput(code) }) { DeviceScreen(joins.copy(state = State.Typing(entry)), mila, Means.Fingerprint) {} }

    @Test fun `a new computer`() = looks("29-device", joins, Display.all)
    @Test fun `typing the code`() = typed("30-device-typing", "407193852", Entry.Incomplete(3), listOf(Display.Light, Display.Large))
    @Test fun `the wrong code`() = typed("device-wrong", "407193852111", Entry.Wrong)
    @Test fun `too many digits`() = typed("device-too-many", "4071 9385 21107", Entry.TooMany)
    @Test fun `a removal`() = looks("device-removal", removal.copy(state = State.Typing(Entry.Right)))
    @Test fun `linking two accounts`() =
        looks("device-link", joins.copy(about = About.Links, who = Who.Account, name = null, system = null, yes = Yes.Never, joinsAsWholeComputer = false, silence = Silence(Then.Links, now + 24 * 60 * MINUTE, false, false)))
    @Test fun `an answer on its way`() = looks("device-answering", joins.copy(state = State.Answering(isYes = false, Step.Sending), no = false, yes = Yes.Over))
    @Test fun `nobody knows`() = looks("device-unsure", joins.copy(state = State.Unsure(Doubt.MayHaveArrived), no = false, yes = Yes.Over))
    @Test fun `ended elsewhere`() = looks("device-elsewhere", joins.copy(state = State.Ended(Ended.Elsewhere(How.Joined)), silence = null, no = false, yes = Yes.Over))
    @Test fun `approvals to set up`() = looks("device-set-up", joins.copy(no = false, yes = Yes.NotSetUp, line = Line.SetUpFirst, approvals = Approvals(Key.ToSetUp, false, null)))
    @Test fun `an account whose address nobody knows`() = looks("device-no-address") { DeviceScreen(joins, null, Means.Fingerprint) {} }
    @Test fun `a long address is there to its end`() =
        looks("device-long-address", listOf(Display.Small)) { DeviceScreen(joins, Address("mila.harbour-print.workshop@post.harbour-and-garden.example"), Means.Fingerprint) {} }
    @Test fun `after an alert`() = looks("arrival") { ArrivalScreen(Arrival.NothingWaits, mila, {}, {}) }
    @Test fun `after an alert, still asking`() = looks("arrival-checking") { ArrivalScreen(Arrival.Checking, mila, {}, {}) }
    @Test fun `after an alert, without an answer`() = looks("arrival-failed") { ArrivalScreen(Arrival.Failed, mila, {}, {}) }

    @Test
    fun `each answer names the page, and the yes only opens the field`() {
        val heard = ArrayList<OnDevice>()
        screen({ DeviceScreen(joins, mila, Means.Fingerprint) { heard += it } }) {
            onNodeWithText("Cancel request").performTouchInput { click() }
            onNodeWithText("Approve").performTouchInput { click() }
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf(OnDevice.Card(OnCard.Tap(Tap(Version(4), Button.No))), OnDevice.Card(OnCard.Tap(Tap(Version(4), Button.Yes))), OnDevice.Close), heard)
        }
    }

    @Test
    fun `the code goes to the core as it's typed, and only the core lets it be sent`() {
        val heard = ArrayList<OnDevice>()
        var page by mutableStateOf(joins.copy(state = State.Typing(Entry.Incomplete(12))))
        screen({ DeviceScreen(page, mila, Means.Fingerprint) { heard += it } }) {
            onNode(hasSetTextAction()).performTextInput("4071 9385 21107")
            waitForIdle()
            assertEquals("one digit too many isn't cut into a right code", OnDevice.Card(OnCard.Typed(Version(4), Typed("4071 9385 21107"))), heard.last())
            page = joins.copy(state = State.Typing(Entry.TooMany))
            waitForIdle()
            heard.clear()
            onNodeWithText("Approve with your fingerprint").assertIsNotEnabled().performTouchInput { click() }
            assertEquals(emptyList<OnDevice>(), heard)
            page = joins.copy(state = State.Typing(Entry.Right))
            waitForIdle()
            onNodeWithText("Approve with your fingerprint").performTouchInput { click() }
            assertEquals(listOf<OnDevice>(OnDevice.Card(OnCard.Confirm(Version(4)))), heard)
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            assertEquals("back closes the field and not the page", OnDevice.Card(OnCard.CloseField), heard.last())
        }
    }

    @Test
    fun `a code field that is made anew tells the core that it's empty`() {
        val heard = ArrayList<OnDevice>()
        var page by mutableStateOf(joins.copy(state = State.Typing(Entry.Incomplete(12))))
        restoringScreen({ DeviceScreen(page, mila, Means.Fingerprint) { heard += it } }, Display.Light) { restore ->
            onNode(hasSetTextAction()).performTextInput("407193852")
            waitForIdle()
            assertEquals(OnDevice.Card(OnCard.Typed(Version(4), Typed("407193852"))), heard.last())
            page = page.copy(state = State.Typing(Entry.Incomplete(3)))
            waitForIdle()
            heard.clear()

            restore()
            waitForIdle()
            assertEquals(
                "the new code field is blank but still shows the old digit count",
                OnDevice.Card(OnCard.Typed(Version(4), Typed(""))),
                heard.lastOrNull(),
            )
        }
    }

    @Test
    fun `a doubt and a key that is missing have their way on`() {
        val heard = ArrayList<OnDevice>()
        screen({ DeviceScreen(joins.copy(state = State.Unsure(Doubt.TookTooLong), no = false, yes = Yes.Over), mila, Means.Face) { heard += it } }) {
            onNodeWithText("Check again").performTouchInput { click() }
        }
        screen({ DeviceScreen(joins.copy(no = false, yes = Yes.NotSetUp, approvals = Approvals(Key.ToSetUp, false, null)), mila, Means.Face) { heard += it } }) {
            onNodeWithText("Set up approvals").performTouchInput { click() }
        }
        screen({ DeviceScreen(joins.copy(no = false, yes = Yes.NotSetUp, approvals = Approvals(Key.NoScreenLock, false, null)), mila, Means.Face) { heard += it } }) {
            onNodeWithText("Open settings").performTouchInput { click() }
        }
        assertEquals(listOf(OnDevice.Account(OnAccount.LookAgain), OnDevice.Account(OnAccount.SetUp), OnDevice.LockSettings), heard)
    }
}
