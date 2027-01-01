package io.cortexkit.alfonso.ui.things

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.outbox.Command
import io.cortexkit.alfonso.bridge.outboxwords.Help
import io.cortexkit.alfonso.bridge.outboxwords.Step
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.TroubleWords

/** Where a message's reason can lead on this phone. A missing destination has no link. */
class OutboxActions(val help: (Help, ComputerKey?) -> (() -> Unit)?, val copy: (String) -> Boolean)

/** Outbox reasons use the same labels as other causes, and only link to pages this screen can open. */
@Composable
fun outboxLink(help: Help?, computer: ComputerKey?, actions: OutboxActions?, models: (() -> Unit)? = null): Pair<Words, () -> Unit>? {
    if (help == null) return null
    val label = when (help) {
        is Help.Step -> when (help.step) {
            Step.SignInAgain, Step.OpenSignIns, Step.RemoveOneKey, Step.ReplaceKey -> TroubleWords.step(Leads.SignIns(null))
            Step.OpenPermissions -> TroubleWords.step(Leads.Permissions)
            Step.OpenAutomations -> TroubleWords.step(Leads.Automations)
            Step.OpenComputers -> TroubleWords.step(Leads.Computers)
            Step.UpdateApp -> TroubleWords.appUpdate()
            else -> null
        }
        is Help.InstallProgram -> TroubleWords.step(Leads.InstallProgram(help.program))
        Help.Models -> TroubleWords.chooseModel()
        else -> null
    } ?: return null
    val open = if (help == Help.Models) models else actions?.help?.invoke(help, computer)
    return open?.let { say(label) to it }
}

fun Command.onMessage(): OnMessage? = when (this) {
    Command.TryNow -> OnMessage.TryNow
    Command.SendAgain -> OnMessage.SendAgain
    Command.Edit -> OnMessage.Edit
    Command.Delete -> OnMessage.Delete
    Command.Agree, Command.Send, Command.TakeIn -> null
}

@Composable
fun OutboxDetails(code: String?, details: String?, actions: OutboxActions?, showDetails: Boolean) {
    val shownCode = code?.takeIf { it.isNotBlank() }
    shownCode?.let { Paragraph(exact(it), Letters.Code, Tone.Soft) }
    if (showDetails && !details.isNullOrBlank()) Paragraph(exact(details), Letters.Small, Tone.Soft)
    val copy = listOfNotNull(shownCode, details?.takeIf { it.isNotBlank() }).joinToString("\n")
    if (copy.isNotEmpty()) TroubleCopyDetails(copy, actions?.copy)
}
