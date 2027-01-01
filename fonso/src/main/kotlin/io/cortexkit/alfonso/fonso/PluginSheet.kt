package io.cortexkit.alfonso.fonso

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.features.OnMakeup
import io.cortexkit.alfonso.bridge.makeup.SignSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.SigningSheet
import io.cortexkit.alfonso.words.MakeupWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.OutsideApprovalWords
import io.cortexkit.alfonso.words.R

/**
 * The question before plugins are turned on for all computers.
 *
 * @param cannotSign why this phone can't sign it. Then there's no button for it.
 */
@Composable
internal fun PluginSheet(asked: SignSheet, cannotSign: NotHere?, computer: ComputerName?, words: MakeupWords, means: Means?, does: (OnMakeup) -> Unit) = SigningSheet(
    asked.sheet, say(words.turnOn(asked.sheet.parts.size)), asked.hasChanged, cannotSign?.let { say(OutsideApprovalWords.notHere(it, computer, computer)) },
    yes = say(OutsideApprovalWords.allow()), pending = say(R.string.approval_verifying),
    onSign = { does(OnMakeup.Signs(it)) }, onClose = { does(OnMakeup.ClosesSheet(it)) }, check = means,
)
