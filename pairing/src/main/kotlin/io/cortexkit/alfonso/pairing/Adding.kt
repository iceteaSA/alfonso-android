package io.cortexkit.alfonso.pairing

import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.clearText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AddingButton
import io.cortexkit.alfonso.bridge.AddingPage
import io.cortexkit.alfonso.bridge.OnAdding
import io.cortexkit.alfonso.bridge.addcomputerpage.Field
import io.cortexkit.alfonso.bridge.addcomputerpage.Ground
import io.cortexkit.alfonso.bridge.addcomputerpage.Look
import io.cortexkit.alfonso.bridge.addcomputerpage.PageWords
import io.cortexkit.alfonso.bridge.addcomputerpage.Press
import io.cortexkit.alfonso.bridge.addcomputerpage.RowKey
import io.cortexkit.alfonso.bridge.addcomputerpage.Says
import io.cortexkit.alfonso.bridge.addcomputerpage.Title
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.AskingCard
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.DigitsField
import io.cortexkit.alfonso.ui.FootButton
import io.cortexkit.alfonso.ui.Heights
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.NoScreenshots
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.StandingRow
import io.cortexkit.alfonso.ui.StaysAsHigh
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.TwoAtFoot
import io.cortexkit.alfonso.ui.Viewfinder
import io.cortexkit.alfonso.ui.rememberHeights
import io.cortexkit.alfonso.ui.rememberOneTap
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.roomAboveRows
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.ui.Press as Pressing

/**
 * Adding a computer with one code and one yes, over whatever is open: the scanner or the digits, the question, and what came of it. The core has written
 * each of its sentences and says what can be pressed. Here is only how it looks.
 *
 * **From the question to its end nothing moves.** A wrong yes gives a stranger's computer what belongs to the person, so nobody may press something else
 * than they meant because the page has changed under their finger.
 *
 * What goes back to the core names the page that was seen when the finger came down. A press that has begun on another page counts for that one, and the
 * core takes nothing of it.
 *
 * @param means how this phone checks the person. Null as long as Android hasn't said it.
 * @param camera draws what the scanner sees, see [SheetCamera].
 */
@Composable
fun AddingSheet(
    page: AddingPage, means: Means?, does: (OnAdding) -> Unit, camera: @Composable (reads: (Secret) -> Unit, isRefused: () -> Unit) -> Unit = { reads, refused -> SheetCamera(reads, refused) },
) = key(page.life) {
    OnlyThisWindow()
    if (page.field != null) NoScreenshots()
    val digits = rememberDigits(page)
    val tap = rememberOneTap(page)
    val now by rememberUpdatedState(page)
    val handsIn = {
        val button = now.main
        if (button?.press == Press.Continue && button.works && digits?.isWhole == true) tap.takes {
            digits.sentFor = button.number
            does(OnAdding.Typed(now.life, Secret(digits.field.text.toString())))
        }
    }
    val presses = { seen: AddingPage, button: AddingButton? ->
        when {
            button == null -> Unit
            // The core gets the digits and no number with them, so the page has to be compared here.
            button.press == Press.Continue -> if (button.number == now.main?.number) handsIn() else Unit
            // It belongs to a page that is gone, so it isn't the first of two taps on this one.
            seen != now -> does(OnAdding.Press(seen.life, button.number))
            else -> tap.takes { does(OnAdding.Press(seen.life, button.number)) }
        }
    }
    val words = page.words
    val later = page.later
    // The page looks as if it stood still, but it's another question as soon as the rows are others.
    val heights = rememberHeights(if (page.kind.isBesideQuestion) null else words.rows.map { it.key })
    val list = rememberPage(page.life)
    val room = list.roomAboveRows()
    ListSheet(
        { does(OnAdding.Close(page.life)) }, say(words.title), state = list, top = {}, isHeld = page.isChecking,
        foot = {
            Seen(page) { seen ->
                TwoAtFoot(
                    heights, words.note?.let { say(it) },
                    footButton(page.main, words.main, page, means, digits) { presses(seen(), seen().main) },
                    footButton(page.second, words.second, page, means, digits) { presses(seen(), seen().second) },
                    // Nothing is noted there, and with a keyboard on a small phone the field needs all of the room.
                    hasRoomForNote = page.field != Field.Digits,
                )
            }
        },
    ) {
        // The field isn't an item of its own. On a small phone the keyboard would push it out of the list's visible part, where a list makes no items, and the
        // field would be gone while somebody types.
        item("card") {
            Column {
                // Whoever says yes has to see with whom the new computer is connected. That matters more than a card that stays as it is afterwards.
                StaysAsHigh("card", heights, if (later == null) null else ({ Said(later, page) }), if (words.rows.isEmpty()) ({ Int.MAX_VALUE }) else room) { Said(words, page) }
                when (page.field) {
                    Field.Scanner -> Apart { camera({ does(OnAdding.Scanned(page.life, it)) }, { does(OnAdding.Camera(page.life, allowed = false)) }) }
                    Field.Digits -> if (digits != null) Apart {
                        DigitsField(say(words.texts.firstOrNull() ?: words.title), DIGITS, "", {}, onDone = handsIn, isFirst = true, field = digits.field, onLastTyped = handsIn, isWhole = true) { pasted ->
                            // The code of a computer that has Alfonso already. The core goes on with the pairing, which needs no look at it here.
                            val isOther = pasted.trim().startsWith(PAIRING)
                            if (isOther) tap.takes { does(OnAdding.Typed(now.life, Secret(pasted.trim()))) }
                            isOther
                        }
                    }
                    null -> Unit
                }
            }
        }
        words.heading?.let { heading -> item("heading") { Section(say(heading)) } }
        rowsCard(words.rows, { it.key.text }) { row ->
            StaysAsHigh(row.key.text, heights) {
                StandingRow(say(row.name), row.says?.let { say(it) }, if (page.statusOf(row.key) == Says.NotTaken) Tone.Brick else Tone.Soft)
            }
        }
        if (words.below.isNotEmpty()) item("below") { if (words.heading == null) Apart { Below(words.below, heights) } else Below(words.below, heights) }
    }
    if (page.main?.press == Press.OpenSettings) WaitsForCamera { does(OnAdding.Camera(page.life, allowed = true)) }
}

/** The card, both buttons and what is seen above the sheet, so that the whole picture of the camera stands between them. */
internal val ON_SHEET = 440.dp

/** The new computer shows three groups of four. */
private const val DIGITS = 12

@Composable
private fun Said(words: PageWords, page: AddingPage) = AskingCard(
    say(words.title), words.strong?.let { say(it) }, words.texts.map { say(it) }, page.ground == Ground.Warning,
    // While the computer is looked for, the page has no button but the one that leaves.
    isWorking = page.kind == Title.AddAComputer && page.main == null,
)

/** A little room below the card. A heading has it by itself. */
@Composable
private fun Apart(content: @Composable () -> Unit) = Box(Modifier.padding(top = 8.dp)) { content() }

@Composable
private fun Below(below: List<Sentence>, heights: Heights) = StaysAsHigh("below", heights) {
    Column { for ((at, one) in below.withIndex()) key(at) { Box(Modifier.semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }) { Note(say(one)) } } }
}

@Composable
private fun footButton(button: AddingButton?, words: Sentence?, page: AddingPage, means: Means?, digits: Digits?, onPress: () -> Unit): FootButton? {
    if (button == null || words == null) return null
    val press = when {
        !button.works -> Pressing.UnderWay
        // The card says what is missing, so it isn't repeated below the button.
        button.press == Press.Continue && digits?.isWhole != true -> Pressing.Not(page.words.texts.firstOrNull()?.let { say(it) }, isSaidElsewhere = true)
        else -> Pressing.Yes
    }
    val look = when (button.press) {
        Press.PressAgainToAdd, Press.PressAgainToConnect -> ButtonLook.Armed
        else -> when (button.look) {
            Look.Strong -> ButtonLook.Dark
            Look.Plain -> ButtonLook.Plain
            Look.Red -> ButtonLook.DangerPlain
        }
    }
    // The name of the computer stands above in whole, and here it could be so long that the button would push the other one up.
    return FootButton(say(words), look, press, means.takeIf { button.checks }, page.later?.main?.takeIf { button === page.main }?.let { say(it) }, isCut = button.press == Press.Open, onPress)
}

/** Before there's a question and after everything was taken back, the page has nothing in common with it. */
private val Title.isBesideQuestion get() = this == Title.AddAComputer || this == Title.Removed || this == Title.WasAdded

/** Android asks who is there. Closing the sheet would be a no, and the finger on the sensor a yes. */
private val AddingPage.isChecking get() = (kind == Title.Add || kind == Title.Connect) && main?.works == false

private fun AddingPage.statusOf(row: RowKey) = marks.firstOrNull { it.key == row }?.status

/** Android keeps the keys of a list, so it's the key that the core has given and never a name. */
private val RowKey.text get() = when (this) {
    is RowKey.Computer -> "computer $text"
    RowKey.ThisDevice -> "this device"
}

/** So begins the code that a computer shows after "Add a phone". */
private const val PAIRING = "ckpair:"

/** What is typed. It stands only here: Android saves nothing of it, and a sheet that is made anew begins with an empty field. */
@Stable
private class Digits {
    val field = TextFieldState()

    /** The button with which they were handed in, as long as the page hasn't changed since. */
    var sentFor by mutableStateOf<Long?>(null)
    val isWhole get() = field.text.length == DIGITS
}

/** Null without a field on the page. A code that was handed in and wasn't good is gone from the field when the core asks again. */
@Composable
private fun rememberDigits(page: AddingPage): Digits? {
    if (page.field != Field.Digits) return null
    val digits = remember { Digits() }
    val number = page.main?.number
    // The page with "Looking" can be so short that nobody has seen it, and then the field was never away.
    LaunchedEffect(number) {
        if (digits.sentFor != null && digits.sentFor != number) {
            digits.field.clearText()
            digits.sentFor = null
        }
    }
    return digits
}

/** The camera on the sheet. It asks for the permission as soon as the page with the scanner stands there, which says what it's for. */
@Composable
private fun SheetCamera(reads: (Secret) -> Unit, isRefused: () -> Unit) {
    val scanner = rememberCodeScanner(LocalActivity.current ?: return, reads)
    val refused by rememberUpdatedState(isRefused)
    val isNotAllowed = scanner.camera == CameraIs.NotAllowed && !scanner.isAsking
    if (isNotAllowed) LaunchedEffect(Unit) { refused() }
    Column {
        Viewfinder(ON_SHEET, scanner.picture)
        if (scanner.camera == CameraIs.NotFree) Note(say(R.string.scan_not_free))
    }
}
