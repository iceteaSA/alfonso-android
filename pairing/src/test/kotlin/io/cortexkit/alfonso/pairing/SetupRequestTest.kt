package io.cortexkit.alfonso.pairing

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.approvals.DeviceScreen
import io.cortexkit.alfonso.approvals.OnDevice
import io.cortexkit.alfonso.bridge.AccountComputers
import io.cortexkit.alfonso.bridge.devices.About
import io.cortexkit.alfonso.bridge.devices.Approvals
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Check
import io.cortexkit.alfonso.bridge.devices.Key
import io.cortexkit.alfonso.bridge.devices.Kind
import io.cortexkit.alfonso.bridge.devices.Page
import io.cortexkit.alfonso.bridge.devices.SignIn
import io.cortexkit.alfonso.bridge.devices.Silence
import io.cortexkit.alfonso.bridge.devices.State
import io.cortexkit.alfonso.bridge.devices.System
import io.cortexkit.alfonso.bridge.devices.Then
import io.cortexkit.alfonso.bridge.devices.Version
import io.cortexkit.alfonso.bridge.devices.Who
import io.cortexkit.alfonso.bridge.devices.Yes
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.ui.PageStack
import io.cortexkit.alfonso.ui.UnderSheets
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test
import io.cortexkit.alfonso.bridge.join.Page as JoiningPage

@OptIn(ExperimentalTestApi::class)
class SetupRequestTest : ScreenTest() {
    private val request = Page(
        CardId(Kind.Device, "first"), Version(4), About.Joins, Who.Computer, "Juniper laptop", SignIn.GitHub, System.Linux, now - 4 * 60_000,
        joinsAsWholeComputer = true, replaces = null, silence = Silence(Then.Joins, now + 48 * 60 * 60_000L, isEarliest = true, isDue = false),
        code = null, state = State.Waiting, no = true, yes = Yes.Offered, line = null, check = Check.Checked,
        approvals = Approvals(Key.Ready, isSettingUp = false, line = null),
    )

    @Composable
    private fun OverSetup(isOpen: Boolean, close: () -> Unit, heard: (Any) -> Unit = {}) {
        val pages = if (isOpen) listOf("setup", "request") else listOf("setup")
        PageStack(pages, { it }, close) { page ->
            if (page == "request") DeviceScreen(request, Address("reader@example.com"), Means.Fingerprint, overSetup = true) {
                if (it == OnDevice.Close) close() else heard(it)
            } else UnderSheets(isCovered = isOpen) {
                JoiningScreen(
                    JoiningPage.NoComputer(false), ThisPhone(NetworkRight.Given), AccountComputers(emptyList(), canConfirm = false),
                    emptyList(), null, null, { if (!isOpen) heard(it) }, { if (!isOpen) heard(it) }, noComputer = NoComputerActions({}, null) {},
                ) {}
            }
        }
    }

    @Test
    fun `request over setup looks like the account page`() = looks(
        "04-setup-request", Display.all + listOf(Display.LargeDark, Display.Side, Display.Tablet),
    ) { OverSetup(isOpen = true, close = {}) }

    @Test
    fun `a held setup touch cannot answer the new page which announces itself`() {
        var isOpen by mutableStateOf(false)
        val heard = ArrayList<Any>()
        screen({ OverSetup(isOpen, { isOpen = false }, heard::add) }) {
            val signOut = onNodeWithText("Sign out")
            signOut.performTouchInput { down(center) }
            runOnUiThread { isOpen = true }
            onNode(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, "A computer wants to join your account")).assertExists()
            onRoot().performTouchInput { up() }
            assertEquals(emptyList<Any>(), heard)
            onNodeWithContentDescription("Close").performTouchInput { click() }
            onNodeWithText("Waiting for your computer").assertExists()
            signOut.performTouchInput { click() }
            assertEquals(listOf(ToJoining.SignOut), heard)
        }
    }
}
