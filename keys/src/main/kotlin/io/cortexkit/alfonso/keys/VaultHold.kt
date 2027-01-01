package io.cortexkit.alfonso.keys

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.features.VaultHold
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R

/** What the person can do on a computer that is keeping this phone away from its vault. */
internal fun PageScope.vaultHolds(holds: List<VaultHold>, goes: (ToKeys) -> Unit, retry: (ComputerKey) -> Unit) {
    for (hold in holds) item("vault hold ${hold.computer.text}") {
        Card {
            val title = say(hold.words.text)
            Paragraph(title)
            val command = hold.words.command
            CodeBox(command, say(R.string.copy), isWhole = true) { goes(ToKeys.Copy(command)) }
            SmallButton(say(R.string.try_again), { retry(hold.computer) }, about = title)
        }
    }
}
