package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.approval.Choosing
import io.cortexkit.alfonso.bridge.approvalwords.SectionWords
import io.cortexkit.alfonso.bridge.ticklist.Mark
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.ExpandingCheckRow
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Marked
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.applicationSentence

internal fun PageScope.choosing(
    choosing: Choosing, words: SectionWords?, faces: (String) -> Face?, taps: Taps, expanded: List<String>, unfolds: (String) -> Unit,
) {
    val section = choosing.section
    cardSection("pick ${section.key}", section.label)
    val parents = section.options.mapNotNull { it.within }.toSet()
    val opened = expanded.toSet()
    val hasFaces = section.options.any { faces(it.id) != null }
    fun keyOf(id: String) = "${section.key.length}:${section.key}$id"
    val visible = section.options.indices.filter { at -> section.options[at].within?.let { keyOf(it) in opened } != false }
    rowsCard(visible, { at -> "pick ${keyOf(section.options[at].id)}" }) { at ->
        val thing = section.options[at]
        val row = choosing.rows[at]
        val title = thing.title.cardWords()
        val detail = thing.detail?.cardWords()
        val on = row.mark == Mark.On || row.mark == Mark.Through
        val change: (() -> Unit)? = if (row.canChange) ({ taps.pick(section.key, thing.id, !on) }) else null
        val more = words?.rows?.getOrNull(at)?.let { listOfNotNull(it.more, it.staysOut, it.noLongerFollows) }.orEmpty().map { Marked(say(it), Tone.Soft) }
        if (thing.id in parents || thing.more != null) {
            val key = keyOf(thing.id)
            val open = key in opened
            val action = when {
                section.itemNoun == "mailbox" && open -> R.string.approval_hide_mailboxes
                section.itemNoun == "mailbox" -> R.string.approval_show_mailboxes
                open -> R.string.approval_hide_inside
                else -> R.string.approval_show_inside
            }
            val state = if (row.mark == Mark.Partly) ToggleableState.Indeterminate else ToggleableState(on)
            ExpandingCheckRow(title, detail, more, state, say(R.string.approval_partly_ticked), change, open, say(action)) { unfolds(key) }
        } else {
            val inset = if (thing.within == null) Modifier else Modifier.padding(start = 16.dp)
            val enabled = if (change != null) Modifier else Modifier.alpha(0.45f).semantics(mergeDescendants = true) { disabled() }
            val face = if (hasFaces) Start.AFace(faces(thing.id)?.shown() ?: FaceOf(null)) else null
            Box(inset.then(enabled)) {
                Row(title, detail, start = face, end = End.Check(on, paleTick = row.mark == Mark.Through), onTap = change, more = more)
            }
        }
    }
    (words?.missing ?: words?.limit)?.let { note(say(it.applicationSentence())) }
    words?.full?.let { note(say(it.applicationSentence())) }
}
