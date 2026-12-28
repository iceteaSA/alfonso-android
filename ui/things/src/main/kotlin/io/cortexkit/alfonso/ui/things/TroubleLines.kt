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
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CopyCodeBox
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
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

/** The reason that follows a reading's age in a list. The remedies are on the page behind the row. */
@Composable
fun troubleBrief(trouble: Trouble): Words = say(trouble.short ?: trouble.says)

/** What went wrong and what the person can do about it. */
@Composable
fun TroubleLines(trouble: Trouble, actions: TroubleActions?, retry: (() -> Unit)? = null) {
    var copied by remember { mutableStateOf(false) }
    val copy: (String) -> Unit = { copied = actions?.copy?.invoke(it) == true }
    val says = say(trouble.says)
    val doubt = trouble.doubt?.let { say(it) }
    val help = trouble.help?.let { say(it) }
    val reason = trouble.reason?.let { say(it) }
    val quotes = trouble.quotes.map { quote -> say(TroubleWords.quote(quote)) to quote.from?.let(::own) }
    val read = listOfNotNull(says, doubt, help, reason) + quotes.flatMap { listOfNotNull(it.first, it.second) }
    Card {
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            SignOf(Sign.Warning, 16.dp, Tone.Amber)
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Column(Modifier.clearAndSetSemantics { contentDescription = read.joinToString("\n", transform = ::text) },
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Paragraph(says, Letters.Title)
                    doubt?.let { Paragraph(it, Letters.Second) }
                    help?.let { Paragraph(it, Letters.Second) }
                    reason?.let { Paragraph(it, Letters.Second) }
                    for ((quote, from) in quotes) Column(Modifier.padding(start = 8.dp, top = 4.dp)) {
                        Paragraph(quote, Letters.Quote)
                        from?.let { Paragraph(it, Letters.Small) }
                    }
                }
                if (actions != null) {
                    trouble.link?.let { link -> TextLink(say(link.title), { actions.link(link.address) }) }
                    // A program is installed on one computer, so without knowing which there's nowhere to go.
                    trouble.step?.takeIf { it !is Leads.InstallProgram || trouble.computer != null }?.let { step ->
                        TroubleWords.step(step)?.let { TextLink(say(it), { actions.step(step, trouble.computer) }) }
                    }
                }
                if (trouble.canTryAgain && retry != null) TextLink(say(R.string.try_again), retry)
                trouble.command?.let { command ->
                    if (actions == null) {
                        Paragraph(say(command.title), Letters.Small)
                        Paragraph(exact(command.text), Letters.Code)
                    } else CopyCodeBox(say(command.title), command.text, say(R.string.copy), { copy(command.text) })
                }
                if (trouble.code != null || trouble.details != null && actions != null) {
                    FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        trouble.code?.let { Box(Modifier.align(Alignment.CenterVertically)) { Paragraph(exact(it), Letters.Code, Tone.Soft) } }
                        if (actions != null) trouble.details?.let { TextLink(say(R.string.worker_copy_details), { copy(it) }) }
                    }
                }
            }
        }
    }
    if (copied) Said(say(R.string.copied)) { copied = false }
}
