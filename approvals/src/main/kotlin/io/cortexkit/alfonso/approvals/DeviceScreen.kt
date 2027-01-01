package io.cortexkit.alfonso.approvals

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnCard
import io.cortexkit.alfonso.bridge.devices.About
import io.cortexkit.alfonso.bridge.devices.Arrival
import io.cortexkit.alfonso.bridge.devices.Button
import io.cortexkit.alfonso.bridge.devices.Check
import io.cortexkit.alfonso.bridge.devices.Ended
import io.cortexkit.alfonso.bridge.devices.Entry
import io.cortexkit.alfonso.bridge.devices.Key
import io.cortexkit.alfonso.bridge.devices.Page
import io.cortexkit.alfonso.bridge.devices.SignIn
import io.cortexkit.alfonso.bridge.devices.State
import io.cortexkit.alfonso.bridge.devices.Tap
import io.cortexkit.alfonso.bridge.devices.Typed
import io.cortexkit.alfonso.bridge.devices.Who
import io.cortexkit.alfonso.bridge.devices.Yes
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.ui.Asking
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.DigitsField
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.Failed
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NoScreenshots
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.DeviceWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R

/** What the person does on the page of a new device. A part of it is about the account and not about this card. */
sealed interface OnDevice {
    data class Card(val what: OnCard) : OnDevice
    data class Account(val what: OnAccount) : OnDevice

    /** Android's page on which a screen lock is set up. */
    data object LockSettings : OnDevice
    data object FingerSettings : OnDevice
    data object Close : OnDevice
}

/**
 * A device that wants to join the account or is being removed, or two accounts that are being linked.
 *
 * **Whoever does nothing here nearly always says yes,** so what happens without an answer is the line that stands out. A yes to a new device takes its
 * twelve digits from its own screen. This page never has them, and whether what was typed is right, only the core says.
 *
 * @param address the account's, so that whoever has two sees which one the device gets into. Null when the phone doesn't know it: only a sign-in by
 *   mail tells it.
 */
@Composable
fun DeviceScreen(page: Page, address: Address?, means: Means?, overSetup: Boolean = false, does: (OnDevice) -> Unit) {
    OnlyThisWindow()
    if (page.code != null || page.state is State.Typing) NoScreenshots()
    val content = @Composable {
        Seen(page) { seen ->
            Device(
                page, address, means, { button -> does(OnDevice.Card(OnCard.Tap(Tap(seen().version, button)))) },
                { does(OnDevice.Card(OnCard.Confirm(seen().version))) }, overSetup, does,
            )
        }
    }
    if (overSetup) {
        val title = text(say(DeviceWords.title(page)))
        Box(Modifier.semantics { paneTitle = title }) { content() }
    } else content()
}

@Composable
private fun Device(page: Page, address: Address?, means: Means?, taps: (Button) -> Unit, confirms: () -> Unit, overSetup: Boolean, does: (OnDevice) -> Unit) {
    val state = page.state
    val answering = state as? State.Answering
    // While the answer is on its way the field stays, because after a check that was cancelled the code is still there.
    val isTyping = state is State.Typing || answering?.isYes == true
    val field = if (isTyping) remember(page.id) { TextFieldState() } else null
    val entry = (state as? State.Typing)?.entry
    val typed = { text: String -> does(OnDevice.Card(OnCard.Typed(page.version, Typed(text)))) }
    val confirmsCode: () -> Unit = { if (field?.text?.isNotEmpty() == true) confirms() }
    // Android makes the field anew when the phone turns, and it's empty then. The core still has the digits from before.
    if (entry != null && field != null) LaunchedEffect(field, page.version, entry) {
        if (entry != Entry.Incomplete(12) && field.text.isEmpty()) typed("")
    }
    if (state is State.Typing && !overSetup) BackHandler { does(OnDevice.Card(OnCard.CloseField)) }
    io.cortexkit.alfonso.ui.Page(
        title = null, onBack = { does(OnDevice.Close) }, back = say(R.string.page_close), asks = yourAccount(address),
        state = rememberPage(page.id),
        foot = { Answers(page, does) },
        last = if (page.no || page.yes == Yes.Offered) ({ DeviceButtons(page, means, taps, confirmsCode) }) else null,
    ) {
        item("what") { What(page, isTyping) }
        if (field != null) item("code") {
            val wrong = entry?.takeIf { it == Entry.TooMany || it == Entry.Wrong }?.let { DeviceWords.entry(it, page) }
            DigitsField(
                say(DeviceWords.typing(page)), 12, "", typed, wrong?.let { say(it) },
                if (state is State.Typing) Press.Yes else Press.UnderWay, takesAll = true, onDone = { if (entry == Entry.Right) confirmsCode() }, isFirst = true, field = field,
            )
        }
        page.code?.let { code -> item("its code") { Card { Paragraph(own(code.text), Letters.Digits, isCentered = true) } } }
        if (!isTyping) item("facts") { Facts(page) }
        page.silence?.let { silence ->
            item("silence") {
                val clock = clock()
                val words = timed { DeviceWords.silence(silence, page.who, it, clock) }
                if (words != null) Wash(null, Sign.Clock) { Paragraph(words, Letters.Body) }
            }
        }
        if (!isTyping && state !is State.Ended) DeviceWords.meaning(page)?.let { note(say(it)) }
        DeviceWords.replaces(page)?.let { note(say(it)) }
    }
}

@Composable
private fun yourAccount(address: Address?) = Asking(say(R.string.device_your_account), address?.let { own(it.text) }, fromSign = null)

@Composable
private fun What(page: Page, isTyping: Boolean) = Wash(null) {
    val sign = when (page.who) {
        Who.ThisPhone -> Sign.Phone
        Who.Computer -> Sign.Laptop
        Who.Device -> Sign.Devices
        Who.Account -> Sign.People
    }
    Box(Modifier.fillMaxWidth().padding(vertical = 6.dp), Alignment.Center) { SignOf(sign, 30.dp, Tone.Amber) }
    Box(Modifier.semantics(mergeDescendants = true) { heading() }) {
        Paragraph(say(if (isTyping) DeviceWords.typing(page) else DeviceWords.title(page)), Letters.Large, isCentered = true)
    }
    if (!isTyping) DeviceWords.name(page.name)?.let { Paragraph(say(it), isCentered = true) }
}

@Composable
private fun Facts(page: Page) = Card {
    val clock = clock()
    if (page.about != About.Links) Fact(if (page.signIn == SignIn.Passkey) Sign.Key else Sign.People, say(DeviceWords.signedIn(page.signIn)))
    page.system?.let { Fact(Sign.Computer, say(DeviceWords.system(it))) }
    timed { DeviceWords.asked(page, it, clock) }?.let { Fact(Sign.Clock, it) }
}

/** What has happened, why there's no yes, and how it stands once an answer was given. */
@Composable
private fun Answers(page: Page, does: (OnDevice) -> Unit) {
    val state = page.state
    page.line?.let { line -> News { Noted(Sign.Warning, say(DeviceWords.line(line)), Tone.Amber) } }
    if (page.check == Check.Failed && state !is State.Ended) News {
        Card {
            Fact(Sign.Warning, say(R.string.account_check_failed), Tone.Ink)
            SmallButton(say(R.string.try_again), { does(OnDevice.Account(OnAccount.LookAgain)) })
        }
    }
    val words = DeviceWords.state(page)
    if (words != null) {
        val start = when (state) {
            is State.Answering -> Start.AWheel
            is State.Ended -> Start.ASign(if (state.ended is Ended.ByThisPhone) Sign.Good else Sign.Clock, if (state.ended is Ended.ByThisPhone) Tone.Moss else Tone.Soft)
            State.Waiting, is State.Typing, is State.Unsure, State.Unreadable -> Start.ASign(Sign.Warning, Tone.Amber)
        }
        News { RowsCard { Row(say(words), start = start) } }
        if (state is State.Unsure) MainButton(say(R.string.device_check_again), { does(OnDevice.Account(OnAccount.LookAgain)) })
        return
    }
    if (page.yes == Yes.NotSetUp) SetsUp(page, does)
    else DeviceWords.noYes(page)?.let { Because(say(it)) }
}

/** The account doesn't know this phone's key yet, so neither answer can be given from here. */
@Composable
private fun SetsUp(page: Page, does: (OnDevice) -> Unit) {
    val approvals = page.approvals
    val heading = DeviceWords.key(approvals) ?: return
    if (!approvals.isSettingUp) approvals.line?.let { News { Because(say(DeviceWords.setUp(it))) } }
    heading.text?.let { Because(say(it)) } ?: if (!approvals.isSettingUp) Because(say(heading.title)) else Unit
    when (approvals.key) {
        Key.ToSetUp -> MainButton(say(heading.title), { does(OnDevice.Account(OnAccount.SetUp)) }, if (approvals.isSettingUp) Press.UnderWay else Press.Yes)
        Key.NoScreenLock -> MainButton(say(R.string.open_settings), { does(OnDevice.LockSettings) })
        Key.NoFinger -> MainButton(say(R.string.open_settings), { does(OnDevice.FingerSettings) })
        Key.NoSensor, Key.NotLooked, Key.Ready, Key.Elsewhere -> Unit
    }
}

/** The no stands first and works with one press. A yes only opens the field, and the one behind the field asks Android who is there. */
@Composable
private fun DeviceButtons(page: Page, means: Means?, taps: (Button) -> Unit, confirms: () -> Unit) = Column {
    val state = page.state
    if (state !is State.Waiting && state !is State.Typing) return@Column
    if (page.no) MainButton(say(DeviceWords.button(Button.No, page.about)), { taps(Button.No) }, look = ButtonLook.Plain)
    if (page.yes != Yes.Offered) return@Column
    if (state !is State.Typing) MainButton(say(DeviceWords.button(Button.Yes, page.about)), { taps(Button.Yes) })
    else {
        val press = when (val entry = state.entry) {
            Entry.Right -> Press.Yes
            is Entry.Incomplete -> Press.Not(say(DeviceWords.entry(entry, page)!!))
            // What is wrong stands at the field.
            Entry.TooMany, Entry.Wrong -> Press.Not(say(DeviceWords.typing(page)))
        }
        MainButton(say(DeviceWords.button(Button.Yes, page.about)), confirms, press, check = means)
    }
}

/** After a tap on an alert of the account, as long as there's no page to go to. */
@Composable
fun ArrivalScreen(arrival: Arrival, address: Address?, tryAgain: () -> Unit, close: () -> Unit, overSetup: Boolean = false) = io.cortexkit.alfonso.ui.Page(
    title = null, onBack = close, back = say(R.string.page_close), asks = yourAccount(address),
) {
    item("arrival") {
        // The bell isn't available before pairing, so it isn't a way to try again from here.
        val words = if (overSetup && arrival == Arrival.Failed) say(R.string.account_check_failed) else say(DeviceWords.arrival(arrival))
        when (arrival) {
            Arrival.Checking -> Waiting(words)
            Arrival.NothingWaits -> Empty(words, Sign.Tick)
            Arrival.Failed -> Failed(words, null) { MainButton(say(R.string.try_again), tryAgain) }
        }
    }
}
