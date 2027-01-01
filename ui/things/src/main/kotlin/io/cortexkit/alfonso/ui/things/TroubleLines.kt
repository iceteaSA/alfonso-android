package io.cortexkit.alfonso.ui.things

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CallIsOver
import io.cortexkit.alfonso.ui.CopyCodeBox
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.TroubleWords

@Immutable
data class TroubleActions(val step: (Leads, String?) -> Unit, val link: (String) -> Unit, val copy: (String) -> Boolean)

/** Use the same step and label whether the page gives it a link or a button. */
@Composable
fun troubleStep(trouble: Trouble?, actions: TroubleActions?): Pair<Words, () -> Unit>? {
    if (trouble == null || actions == null) return null
    val step = trouble.step ?: return null
    // A program is installed on one computer, so without knowing which there's nowhere to go.
    if (step is Leads.InstallProgram && trouble.computer == null) return null
    val label = TroubleWords.step(step) ?: return null
    return say(label) to { actions.step(step, trouble.computer) }
}

/** The reason that follows a reading's age in a list. The remedies are on the page behind the row. */
@Composable
fun troubleBrief(trouble: Trouble): Words = say(trouble.short ?: trouble.says)

/** An inline cause keeps the message bar or call page's existing pace and typography. */
enum class TroubleLook { Card, Voice, Call, Work }

/** What went wrong and what the person can do about it. */
@Composable
fun TroubleLines(trouble: Trouble, actions: TroubleActions?, look: TroubleLook = TroubleLook.Card, inCard: Boolean = false, showSays: Boolean = true, fallbackHelp: Words? = null, retry: (() -> Unit)? = null) {
    if (look == TroubleLook.Card && !inCard) {
        Card {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                SignOf(Sign.Warning, 16.dp, Tone.Amber)
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    TroubleContent(trouble, actions, retry, look, showSays = showSays, fallbackHelp = fallbackHelp)
                }
            }
        }
    } else if (look == TroubleLook.Work) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            TroubleContent(trouble, actions, retry, look, showSays = showSays, fallbackHelp = fallbackHelp)
        }
    } else {
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) { TroubleContent(trouble, actions, retry, look, inCard, showSays, fallbackHelp) }
    }
}

@Composable
private fun TroubleContent(trouble: Trouble, actions: TroubleActions?, retry: (() -> Unit)?, look: TroubleLook, inCard: Boolean = false, showSays: Boolean = true, fallbackHelp: Words? = null) {
    var copied by remember { mutableStateOf(false) }
    val copy: (String) -> Unit = { copied = actions?.copy?.invoke(it) == true }
    val says = if (showSays) say(trouble.says) else null
    val doubt = trouble.doubt?.let { say(it) }
    val help = trouble.help?.let { say(it) } ?: fallbackHelp
    val reason = trouble.reason?.let { say(it) }
    val quotes = trouble.quotes.map { quote -> say(TroubleWords.quote(quote)) to quote.from?.let(::own) }
    val work = look == TroubleLook.Work
    val read = (if (work) listOfNotNull(says, doubt, reason, help) else listOfNotNull(says, doubt, help, reason)) +
        quotes.flatMap { listOfNotNull(it.first, it.second) }
    val centered = look == TroubleLook.Call
    if (read.isNotEmpty()) Column(
        Modifier.clearAndSetSemantics {
            contentDescription = read.joinToString("\n", transform = ::text)
            if (look == TroubleLook.Voice || look == TroubleLook.Call) liveRegion = LiveRegionMode.Polite
        },
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        if (says != null) when (look) {
            TroubleLook.Card -> if (inCard) Paragraph(says, tone = Tone.Ink) else Paragraph(says, Letters.Title)
            TroubleLook.Voice -> Paragraph(says, Letters.Second)
            TroubleLook.Call -> CallIsOver(says)
            TroubleLook.Work -> Paragraph(says, Letters.Title, Tone.Soft)
        }
        doubt?.let { Paragraph(it, Letters.Second, isCentered = centered) }
        if (!work) help?.let { Paragraph(it, Letters.Second, isCentered = centered) }
        reason?.let { Paragraph(it, Letters.Second, isCentered = centered) }
        if (work) help?.let { Paragraph(it, Letters.Second, Tone.Soft) }
        for ((quote, from) in quotes) Column(Modifier.padding(start = 8.dp, top = 4.dp)) {
            Paragraph(quote, Letters.Quote)
            from?.let { Paragraph(it, Letters.Small) }
        }
    }
    if (actions != null) trouble.link?.let { link -> TextLink(say(link.title), { actions.link(link.address) }) }
    if (look == TroubleLook.Card || work) troubleStep(trouble, actions)?.let { (label, open) ->
        if (work) SmallButton(label, open) else TextLink(label, open)
    }
    if (trouble.canTryAgain && retry != null) TextLink(say(R.string.try_again), retry)
    trouble.command?.let { command ->
        if (actions == null) {
            Paragraph(say(command.title), Letters.Small)
            Paragraph(exact(command.text), Letters.Code)
        } else CopyCodeBox(say(command.title), command.text, say(R.string.copy), { copy(command.text) })
    }
    if (!work && (trouble.code != null || trouble.details != null && actions != null)) {
        FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            trouble.code?.let { Box(Modifier.align(Alignment.CenterVertically)) { Paragraph(exact(it), Letters.Code, Tone.Soft) } }
            if (actions != null) trouble.details?.let { CopyDetails(it, copy) }
        }
    }
    if (copied) Said(say(R.string.copied)) { copied = false }
}

/** A failed work card puts its technical details below the rest of the work, not among the remedies. */
@Composable
fun TroubleCopyDetails(trouble: Trouble, actions: TroubleActions?) {
    TroubleCopyDetails(trouble.details, actions?.copy)
}

@Composable
internal fun TroubleCopyDetails(details: String?, copy: ((String) -> Boolean)?) {
    if (details == null || copy == null) return
    var copied by remember(details) { mutableStateOf(false) }
    CopyDetails(details) { copied = copy(it) }
    if (copied) Said(say(R.string.copied)) { copied = false }
}

@Composable
private fun CopyDetails(details: String, copy: (String) -> Unit) = TextLink(say(R.string.worker_copy_details), { copy(details) })
