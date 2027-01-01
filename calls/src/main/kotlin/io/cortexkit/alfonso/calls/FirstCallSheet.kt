package io.cortexkit.alfonso.calls

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.CallConsent
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.SheetTop
import io.cortexkit.alfonso.ui.TwoButtons
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.CallWords

/**
 * Asks before the first call with a provider, after the computer has chosen the route but before it receives anything about the call.
 *
 * @param notice says to whom the voice would go.
 * @param agrees "Agree and call". Only this makes the call.
 * @param declines "Not now", "back", a tap beside the sheet and a drag down.
 */
@Composable
fun FirstCallSheet(notice: CallConsent, agrees: () -> Unit, declines: () -> Unit) {
    val title = say(CallWords.consentTitle(notice))
    Sheet(declines, title, top = { SheetTop(title) }) {
        Column(Modifier.padding(start = 20.dp, end = 20.dp, bottom = 16.dp), Arrangement.spacedBy(12.dp)) {
            for (sentences in CallWords.consentBody(notice)) Paragraph(together(sentences.map { say(it) }), Letters.Body)
        }
        // Keep the buttons after the last paragraph in the same scroll, even when the words need more than one screen.
        TwoButtons(
            { Button44(say(CallWords.consentNotNow()), declines) },
            { Button44(say(CallWords.consentAgree()), agrees, look = ButtonLook.Dark) },
        )
    }
}
