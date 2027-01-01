package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.features.OnVerify
import io.cortexkit.alfonso.bridge.features.VerifyPage
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.verify.Approve
import io.cortexkit.alfonso.bridge.verify.Asks
import io.cortexkit.alfonso.bridge.verify.Decline
import io.cortexkit.alfonso.bridge.verify.Failure
import io.cortexkit.alfonso.bridge.verify.Review
import io.cortexkit.alfonso.bridge.verify.Scope
import io.cortexkit.alfonso.bridge.verify.Sheet
import io.cortexkit.alfonso.bridge.verify.Stage
import io.cortexkit.alfonso.bridge.verify.Touch
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NoScreenshots
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.SheetState
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.filed
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.VerifyWords
import kotlinx.coroutines.launch

/**
 * "Verify it's you", when a computer wants to know that it's really the person. It lies over whatever is open and leaves it as it is.
 *
 * What it asks stands there word for word, because exactly that is signed, or as a translation of which the core has checked that its English is
 * that text. The page below knows nothing of it, and what going back or a tap beside
 * the sheet means, the core says: for a request that only this phone has got, going back declines it.
 *
 * @param lockSettings opens Android's page on which a screen lock is set up.
 * @param wasSaid the last word was on the screen for its moment and is gone.
 */
@Composable
fun VerifySheet(page: VerifyPage, means: Means?, does: (OnVerify) -> Unit, lockSettings: () -> Unit, wasSaid: () -> Unit) {
    val sheet = page.sheet
    if (sheet != null) {
        OnlyThisWindow()
        NoScreenshots()
        // Another request is another sheet: nothing of the one before may stay, not even how far it was scrolled.
        key(sheet.id) { Asked(sheet, page.computer, means, { does(OnVerify.Touch(sheet.id, it)) }, { does(OnVerify.WasRead(sheet.id)) }, lockSettings) }
    }
    val said = page.said ?: return
    // Each is said once, also when the page comes anew or the phone is turned.
    var heard by rememberSaveable { mutableLongStateOf(-1) }
    if (sheet == null && said.nth != heard) Said(say(VerifyWords.said(said.what, said.computer))) {
        heard = said.nth
        wasSaid()
    }
}

@Composable
private fun Asked(sheet: Sheet, computer: ComputerName?, means: Means?, touches: (Touch) -> Unit, wasRead: () -> Unit, lockSettings: () -> Unit) {
    val state = rememberSheet()
    // Beside a request that only this phone can answer, a tap does nothing until there's a way out without an answer.
    val isHeld = sheet.scope == Scope.ThisDevice && sheet.close == null
    io.cortexkit.alfonso.ui.Sheet(
        { touches(Touch.Beside) }, say(R.string.prompt_its_you), say(VerifyWords.asks(sheet, computer)), isHeld, foot = { Buttons(sheet, computer, means, state, touches, lockSettings) },
        state = state, onBack = { touches(Touch.Back) }, onEnd = if (sheet.asks is Asks.Review) wasRead else null,
    ) {
        VerifyWords.cannotShow(sheet, computer)?.let { Card { Fact(Sign.Warning, say(it), Tone.Ink) } }
        when (val asks = sheet.asks) {
            is Asks.Text -> Card { for (line in asks.list) Paragraph(line.shown(), Letters.Body) }
            is Asks.Words -> filed(asks.list.map { it.lines }, written = null)?.let { Card { Paragraph(it, Letters.Body) } }
            is Asks.Review -> Reviewed(asks.review)
            Asks.CannotBeShown -> Unit
        }
    }
}

@Composable
private fun Reviewed(review: Review) {
    if (review.title.isNotBlank()) Box(Modifier.padding(horizontal = 22.dp).padding(bottom = 10.dp)) { Paragraph(own(review.title), Letters.Title) }
    for (section in review.sections) {
        io.cortexkit.alfonso.ui.Section(own(section.heading))
        if (section.entries.isNotEmpty()) RowsCard {
            for (entry in section.entries) io.cortexkit.alfonso.ui.Row(own(entry.label), entry.detail?.let(::own))
        }
    }
}

@Composable
private fun Buttons(sheet: Sheet, computer: ComputerName?, means: Means?, state: SheetState, touches: (Touch) -> Unit, lockSettings: () -> Unit) {
    val scope = rememberCoroutineScope()
    val code = VerifyWords.checkCode(sheet)
    val time = timed(isSteady = true) { VerifyWords.expires(sheet, it) }
    if (code != null || time != null) Row(Modifier.fillMaxWidth().padding(start = 22.dp, end = 22.dp, bottom = 10.dp), Arrangement.SpaceBetween) {
        if (code != null) Paragraph(say(code), Letters.Small)
        if (time != null) Paragraph(time, Letters.Small)
    }
    sheet.keyNote?.let { note ->
        ApprovalKeyNote(note)
        return MainButton(say(R.string.verify_close), { touches(Touch.Close) }, look = ButtonLook.Plain)
    }
    sheet.failure?.let { Failed(it, computer) }
    VerifyWords.cannotApprove(sheet, computer)?.let { Because(say(it)) }
    if ((sheet.approve as? Approve.NotHere)?.why == NotHere.NoScreenLock) MainButton(say(R.string.open_settings), lockSettings, look = ButtonLook.Plain)
    // The computer has to say something first, and that's one reason for both buttons.
    val waits = VerifyWords.waits(sheet, computer)
    if (waits != null) News { Inset { Paragraph(say(waits), Letters.Small) } }
    VerifyWords.approve(sheet)?.let { words ->
        // Another button than the yes, so a finger that went down on it can't be lifted on the yes.
        if (sheet.approve == Approve.ReadFirst) key("goes on") { MainButton(say(words), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet) }
        else key("yes") {
            val press = if (sheet.approve == Approve.Works) Press.Yes else if (sheet.approve == Approve.GettingReady) Press.UnderWay else pressOf(sheet, isYes = true)
            MainButton(say(words), { touches(Touch.Approve) }, press, check = means)
        }
    }
    VerifyWords.decline(sheet)?.let {
        val press = if (sheet.decline == Decline.Works) Press.Yes else pressOf(sheet, isYes = false)
        MainButton(say(it), { touches(Touch.Decline) }, press, ButtonLook.Plain)
    }
    VerifyWords.close(sheet)?.let { way ->
        way.text?.let { Inset { Paragraph(say(it), Letters.Small, isCentered = true) } }
        MainButton(say(way.title), { touches(Touch.Close) }, look = ButtonLook.Plain)
    }
    VerifyWords.scope(sheet)?.let { Inset { Paragraph(say(it), Letters.Small, isCentered = true) } }
}

/** How it stands with a button that can't be pressed now: its own answer is under way, or something else is, and that stands below it. */
@Composable
private fun pressOf(sheet: Sheet, isYes: Boolean): Press = when (sheet.stage) {
    Stage.Connecting, Stage.Over -> Press.UnderWay
    Stage.Approving, Stage.Checking -> if (isYes) Press.UnderWay else VerifyWords.approve(sheet)?.let { Press.Not(say(it)) } ?: Press.UnderWay
    Stage.Declining -> if (isYes) VerifyWords.decline(sheet)?.let { Press.Not(say(it)) } ?: Press.UnderWay else Press.UnderWay
    // Android's check is open for something else.
    Stage.Open -> Press.Not(say(R.string.approval_verifying))
}

/** What has gone wrong last. The computer's own code for it is one press away, for whoever has to tell somebody. */
@Composable
private fun Failed(failure: Failure, computer: ComputerName?) {
    var isOpen by remember(failure) { mutableStateOf(false) }
    News {
        Inset {
            Fact(Sign.Warning, say(VerifyWords.failure(failure, computer)), Tone.Brick)
            if (failure is Failure.Refused) {
                if (isOpen) Paragraph(own(failure.text), Letters.Code, Tone.Soft)
                else TextLink(say(R.string.verify_details), { isOpen = true })
            }
        }
    }
}

@Composable
private fun Inset(content: @Composable () -> Unit) = androidx.compose.foundation.layout.Column(Modifier.padding(horizontal = 22.dp).padding(bottom = 10.dp)) { content() }
