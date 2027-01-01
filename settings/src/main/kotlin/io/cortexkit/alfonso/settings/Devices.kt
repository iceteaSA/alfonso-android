package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.features.ComputerDevicesPage
import io.cortexkit.alfonso.bridge.features.DevicesAction
import io.cortexkit.alfonso.bridge.features.DevicesButton
import io.cortexkit.alfonso.bridge.features.DevicesConfirmation
import io.cortexkit.alfonso.bridge.features.DevicesIcon
import io.cortexkit.alfonso.bridge.features.DevicesOutcome
import io.cortexkit.alfonso.bridge.features.DevicesRename
import io.cortexkit.alfonso.bridge.features.DevicesResult
import io.cortexkit.alfonso.bridge.features.DevicesSection
import io.cortexkit.alfonso.bridge.features.DevicesStatus
import io.cortexkit.alfonso.bridge.features.OnComputerDevices
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Typed
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.words.applicationSentence
import java.text.Normalizer
import io.cortexkit.alfonso.ui.things.say as sayShared

// The devices that are paired with a computer, on its page. The core has read them and says what can be done, in finished sentences. A button gives back
// its own handle and nothing else, and one without a handle can't be pressed.

/**
 * The Devices section of one open computer page.
 *
 * @property computer whose page is open.
 * @property page what the core shows of it. Null while it has said nothing.
 * @property number the number of the core's page. A new core counts its handles from the beginning, so a handle only means something with this.
 * @property editor the new name that the person is writing.
 */
data class DevicesOnPage(val computer: ComputerKey, val page: ComputerDevicesPage?, val number: Long, val editor: NameEditor)

/**
 * The editor for the name that a computer has in the account. Whoever opens the page keeps it for as long as that page is open with the core, so it's
 * still there when Android makes the screen anew, and gone with the page.
 */
@Stable
class NameEditor {
    /** Null while nobody edits the name. */
    internal var draft by mutableStateOf<NameDraft?>(null)
}

/**
 * @property number of the core's page on which "Rename" was pressed, and [handle] that button's. Only together they still mean the same button.
 * @property words those of the editor as it was opened. The list can go away while somebody types, and the editor stays.
 */
internal data class NameDraft(val number: Long, val handle: Long, val words: DevicesRename, val text: String) {
    val isChanged get() = text != words.name.orEmpty()
}

/**
 * Whether a computer can have this name. The core decides that once more when it's saved, and this only keeps the button gray before. As the computer
 * does, it counts bytes, after letters with marks were put together. Nothing is cut off: a space at the end is a part of the name.
 */
internal fun canBeName(typed: String): Boolean {
    val name = Normalizer.normalize(typed, Normalizer.Form.NFC)
    return name.encodeToByteArray().size in 1..64 && name.none { it == '|' || it.isISOControl() }
}

/** What stands there from an earlier reading is only to look at, and so is everything while a change is on its way. */
private val ComputerDevicesPage.takesActions get() = status == DevicesStatus.Current && !busy

internal fun PageScope.devices(section: DevicesSection, here: DevicesOnPage, page: ComputerDevicesPage, does: (OnComputerDevices) -> Unit) {
    val canAct = page.takesActions
    section(say(section.title.applicationSentence()))
    section.rename?.let { rename ->
        item("name of the computer") {
            RowsCard {
                val name = rename.name?.let(::own) ?: sayShared(rename.noName)
                val display = rename.main?.let { dotted(listOf(name, sayShared(it))) } ?: name
                RowWithButton(
                    here, sayShared(rename.label), display, null, rename.button, rename.why, canAct, ButtonLook.Plain,
                ) { here.editor.draft = NameDraft(here.number, it, rename, rename.name.orEmpty()) }
            }
        }
    }
    item("came of a new name") { CameOf(page.outcome?.takeIf { it.action is DevicesAction.Rename }) }
    rowsCard(section.rows, { "device ${it.fingerprint}" }) { row ->
        RowWithButton(
            here, sayShared(row.name), row.details.map { sayShared(it) }.takeIf { it.isNotEmpty() }?.let(::dotted), Start.ASign(row.icon.sign), row.button, row.why, canAct,
            ButtonLook.DangerPlain,
        ) { does(OnComputerDevices.Unpair(it)) }
    }
    item("came of an unpairing") { CameOf(page.outcome?.takeIf { it.action is DevicesAction.Unpair }) }
    rowsCard(section.links, { "missing link ${it.left} ${it.right}" }) { link ->
        RowWithButton(here, sayShared(link.text), null, null, link.button, link.why, canAct, ButtonLook.Plain) { does(OnComputerDevices.PairThem(it)) }
    }
    item("came of a pairing") { CameOf(page.outcome?.takeIf { it.action is DevicesAction.Introduce }) }
    for (line in section.lines) note(say(line.applicationSentence()))
}

private val DevicesIcon.sign get() = when (this) {
    DevicesIcon.Computer -> Sign.Computer
    DevicesIcon.Phone -> Sign.Phone
    DevicesIcon.Unknown -> Sign.Devices
}

/** A new page can reuse a button's number. Replacing the whole button cancels any press that began on the old page. */
@Composable
private fun RowWithButton(
    here: DevicesOnPage, title: Words, second: Words?, start: Start?, button: DevicesButton?, why: Sentence?, canAct: Boolean, look: ButtonLook, presses: (Long) -> Unit,
) {
    val reason = why?.let { sayShared(it) }
    // Every one of these changes a pairing, and in the demo there is none.
    if (!WaysOut.areOpen) return Row(title, second, start, titleLetters = Letters.BesideButton)
    // The others have a button, and all of them stand in one card.
    if (button == null) return Row(title, second, start, note = reason, noteTone = Tone.Soft, titleLetters = Letters.BesideButton)
    val handle = button.handle
    key(here.computer, here.number, handle) {
        val press = if (handle != null && canAct) Press.Yes else Press.Not(reason, isSaidElsewhere = true)
        ActionRow(
            title, Action.Button(sayShared(button.label), press, look) { if (handle != null && canAct) presses(handle) }, second, start,
            note = reason, noteTone = Tone.Soft,
        )
    }
}

/** What has come of the last change, below what it was about. It's always called, so that TalkBack says it when it comes. */
@Composable
private fun CameOf(outcome: DevicesOutcome?) {
    val words = outcome?.text?.let { sayShared(it) }
    val isDone = outcome?.result == DevicesResult.Confirmed
    Failure(words.takeUnless { isDone })
    Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) { if (words != null && isDone) Note(words) }
}

/** The question before a device is unpaired. Another question is another sheet, so a finger that is on this one can't answer that. */
@Composable
internal fun UnpairSheet(question: DevicesConfirmation, page: ComputerDevicesPage, number: Long, does: (OnComputerDevices) -> Unit) = key(page.computer, number, question.handle) {
    val cancels = { does(OnComputerDevices.Cancel(question.handle)) }
    // The page is busy for as long as it asks, so only an old reading counts here.
    val press = if (page.status == DevicesStatus.Current) Press.Yes else Press.Not()
    Sheet(
        cancels, sayShared(question.title),
        foot = {
            MainButton(sayShared(question.yes), { does(OnComputerDevices.Confirm(question.handle)) }, press, ButtonLook.Danger)
            MainButton(sayShared(question.no), cancels, look = ButtonLook.Plain)
        },
    ) {
        Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 16.dp), Arrangement.spacedBy(10.dp)) {
            for (text in question.texts) Paragraph(sayShared(text))
        }
    }
}

/**
 * The editor for the name. It saves only with its button, and only as long as the "Rename" from which it was opened still stands on the page. When that
 * one has gone, what was typed stays to be read, but it never becomes a change of another button.
 */
@Composable
internal fun RenameSheet(here: DevicesOnPage, does: (OnComputerDevices) -> Unit) {
    val editor = here.editor
    val draft = editor.draft ?: return
    val rename = here.page?.takeIf { it.computer == here.computer }?.section?.rename
    val isSameButton = here.number == draft.number && here.page?.takesActions == true && rename?.button?.handle == draft.handle
    val press = if (!isSameButton) Press.Not(rename?.why?.let { sayShared(it) }) else if (canBeName(draft.text)) Press.Yes else Press.Not()
    key(draft.number, draft.handle) {
        Sheet(
            { editor.draft = null }, sayShared(draft.words.ask),
            foot = { close ->
                MainButton(
                    sayShared(draft.words.save),
                    {
                        editor.draft = null
                        does(OnComputerDevices.Save(draft.handle, draft.text))
                    },
                    press,
                )
                MainButton(sayShared(draft.words.cancel), close, look = ButtonLook.Plain)
            },
            isUnkept = { editor.draft?.isChanged == true },
        ) {
            Field(
                sayShared(draft.words.label), draft.text, { typed -> editor.draft = editor.draft?.copy(text = typed) }, sayShared(draft.words.text),
                typed = Typed.Name, isKept = true, isFirst = true,
            )
        }
    }
}
