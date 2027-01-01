package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.writing.ToWriting
import io.cortexkit.alfonso.writing.Writings
import io.cortexkit.alfonso.writing.rememberSpokenFields

/**
 * The way to speak into the fields of a question or of the notes on a document. Their screens don't know the module that records.
 *
 * @param computer the page's computer by its name, for the sentences, and [key] for the approval that lifts a spending limit there.
 */
@Composable
internal fun <F> rememberSpokenFields(
    core: Core, writings: Writings, navigator: Navigator, computer: ComputerName?, key: ComputerKey?, named: (F) -> WritingField?,
): SpokenFields<F> = rememberSpokenFields(
    core, writings, computer,
    goes = { to -> if (to is ToWriting.Approval) (to.computer ?: key)?.let { navigator.open(Destination.Approval(it, ApprovalId(to.id))) } },
    rememberCauseActions(navigator), named,
)
