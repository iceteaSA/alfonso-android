package io.cortexkit.alfonso.ui.things

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.permissions.QuestionId
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.PermissionWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch
import io.cortexkit.alfonso.bridge.permissions.Sheet as ToSign

/**
 * The question before something is signed for several computers. It has exactly the lines that are signed, and none that a computer has only said.
 *
 * Whoever signs has had every line in front of them: until the end was in sight, the button only leads to it. A sheet with another id begins
 * anew, so nothing that was read on the one before counts for it.
 *
 * @param hasChanged the person has signed this before, and it has become another one since.
 * @param cannotSign why this phone can't sign it. Then there's no button for it.
 * @param yes what stands on the button that signs, beside the sign of the [check].
 * @param check how this phone checks the person for the signature. Null when a tap is enough, or when nobody knows it yet.
 * @param pending what stands on it while the signature is made. It can't be pressed then.
 * @param id what tells the holder from another one of the same name, where the name isn't enough.
 */
@Composable
fun SigningSheet(
    sheet: ToSign, title: Words, hasChanged: Boolean, cannotSign: Words?, yes: Words, pending: Words, onSign: (QuestionId) -> Unit, onClose: (QuestionId) -> Unit,
    check: Means?, id: String? = null,
) {
    OnlyThisWindow()
    val state = rememberSheet(sheet.id)
    var isRead by remember(state) { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val clock = clock()
    val closes = { onClose(sheet.id) }
    Sheet(
        closes, title, PermissionWords.some(sheet)?.let { say(it) }, state = state, onEnd = { isRead = true },
        foot = {
            if (cannotSign == null) {
                if (sheet.state == SheetState.Signing) MainButton(pending, {}, Press.UnderWay)
                else if (isRead) MainButton(yes, { onSign(sheet.id) }, check = check)
                else MainButton(say(R.string.text_scroll), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet)
            }
            MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        if (hasChanged) Wash(null) { Paragraph(say(R.string.perm_ask_changed), tone = Tone.Ink) }
        if (id != null) Below { Paragraph(exact(id), Letters.Code, Tone.Soft) }
        for (part in sheet.parts) Card {
            Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                for (line in part.lines) {
                    Paragraph(own(line.text), Letters.Title)
                    // The exact id of a plugin is among them. It's signed, and the name in the sentence isn't.
                    for (rest in line.leavesOut) Paragraph(exact(rest), Letters.Code, Tone.Soft)
                }
                timed { now -> PermissionWords.where(part, now, clock) }?.let { Fact(Sign.Computer, it) }
            }
        }
        val afterwards = PermissionWords.afterwards(sheet)
        if (afterwards.isNotEmpty()) Below { for (one in afterwards) Paragraph(say(one)) }
        val why = cannotSign ?: PermissionWords.notSigned(sheet)?.let { say(it) }
        if (why != null) Wash(null) { Paragraph(why, tone = Tone.Ink) }
    }
}

/** Words on the sheet itself, in line with its title. */
@Composable
private fun Below(content: @Composable () -> Unit) =
    Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 10.dp), Arrangement.spacedBy(6.dp)) { content() }
