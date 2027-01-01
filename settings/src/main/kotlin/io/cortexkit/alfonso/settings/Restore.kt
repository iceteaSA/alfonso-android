package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.features.RestoreCause
import io.cortexkit.alfonso.bridge.features.RestoreChecklist
import io.cortexkit.alfonso.bridge.features.RestoreNotice
import io.cortexkit.alfonso.bridge.features.RestoreProgress
import io.cortexkit.alfonso.bridge.features.RestoreRun
import io.cortexkit.alfonso.bridge.features.RestoreTask
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.Hairline
import io.cortexkit.alfonso.ui.Marked
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.ToDoRow
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.say as sayShared
import io.cortexkit.alfonso.words.TroubleWords

// Bringing a lost computer back onto this one. The person starts, stops and undoes that at the computer. The phone only shows how it stands, and what is
// left to do after it.

/** The run and what has become of it, as one thing to press that opens its parts. */
@Composable
internal fun RestoreCard(run: RestoreRun, computer: ComputerKey, actions: TroubleActions?, opensParts: () -> Unit) = RowsCard {
    val now = dotted(listOfNotNull(run.phase, run.progress?.text).map { sayShared(it) }).takeUnless { run.phase == null && run.progress == null }
    val before = run.causes.flatMap { listOfNotNull(it.text, it.advice) } + listOfNotNull(run.unchanged, run.lostRemoved)
    val next = run.continuation?.let { sayShared(it) }
    val hasParts = run.hasSheet
    Row(
        sayShared(run.heading),
        // While it goes on by itself, that is as quiet as the rest. Once it has ended, it's what the person has to know.
        second = if (run.isUnfinished) now else listOfNotNull(now, next).reduceOrNull { first, second -> first.below(second) },
        start = Start.ASign(Sign.Reset, if (run.isUnfinished) Tone.Amber else Tone.Ink), end = if (hasParts) End.Arrow else null, onTap = if (hasParts) opensParts else null,
        isCard = true, more = before.map { Marked(sayShared(it), Tone.Soft) } + listOfNotNull(next?.takeIf { run.isUnfinished }?.let { Marked(it, Tone.Ink) }),
        meter = run.progress?.part(),
    )
    for ((name, opens) in run.causes.mapNotNull { it.step }.distinct().mapNotNull { way(it, computer, actions) }) Row(name, end = End.Arrow, onTap = opens)
}

/** Only a run with an id can be followed. A sheet about another one could change under the finger into this one's. */
internal val RestoreRun.hasSheet get() = id != null && parts.isNotEmpty()

/** How each part of the backup stands. */
@Composable
internal fun RestoreParts(run: RestoreRun, computer: ComputerKey, actions: TroubleActions?, closes: () -> Unit) =
    Sheet(closes, sayShared(run.heading), run.chats?.let { sayShared(it) }) {
        // The rows have room of their own, and begin where the title does.
        Column(Modifier.padding(start = 6.dp, end = 6.dp, bottom = 16.dp)) {
            for ((at, part) in run.parts.withIndex()) {
                if (at > 0) Box(Modifier.padding(horizontal = 16.dp)) { Hairline() }
                Row(
                    sayShared(part.name), part.progress?.let { sayShared(it.text) }, end = part.state?.let { End.Value(sayShared(it), if (part.isBack) Tone.Moss else Tone.Soft) },
                    more = part.causes.flatMap { listOfNotNull(it.text, it.advice) }.map { Marked(sayShared(it), Tone.Soft) },
                )
                for ((name, opens) in part.causes.mapNotNull { it.step }.distinct().mapNotNull { way(it, computer, actions) }) {
                    Box(Modifier.padding(horizontal = 16.dp)) { TextLink(name, opens, about = sayShared(part.name)) }
                }
            }
        }
    }

/** What the person does themselves. Nothing here does it for them: a box only says that it's done, and a link only leads there. */
@Composable
internal fun RestoreToDo(checklist: RestoreChecklist, computer: ComputerKey, actions: TroubleActions?, ticks: (OnComputer.Tick) -> Unit) = RowsCard {
    for (task in checklist.shown) {
        val lines = task.causes.flatMap { listOfNotNull(it.text, it.advice) }.map { sayShared(it) }
        val run = checklist.run
        val id = task.id
        ToDoRow(
            lines.first(), isDone = task.done == true, onChange = if (task.canTick && run != null && id != null) ({ ticks(OnComputer.Tick(run, id, it)) }) else null,
            second = lines.drop(1).reduceOrNull { first, second -> first.below(second) }, isOnItsWay = task.pending,
            link = task.causes.firstNotNullOfOrNull { it.step }?.let { way(it, computer, actions) },
        )
    }
}

/** Without any words nobody knows what a box is for. */
internal val RestoreChecklist.shown: List<RestoreTask> get() = rows.filter { it.causes.isNotEmpty() }

/** What has become of the last tick. It's always called, so that TalkBack says it when it comes. */
@Composable
internal fun RestoreSays(notice: RestoreNotice?) = Failure(
    notice?.let { sayShared(it.text) }, notice?.causes?.flatMap(RestoreCause::lines)?.map { sayShared(it) }?.reduceOrNull { first, second -> first.below(second) },
)

private fun RestoreCause.lines() = listOfNotNull(text, advice)

private fun RestoreProgress.part(): Float? = if (total > 0) (done.toDouble() / total).toFloat() else null

@Composable
private fun way(step: Leads, computer: ComputerKey, actions: TroubleActions?): Pair<Words, () -> Unit>? {
    if (actions == null) return null
    val name = TroubleWords.step(step) ?: return null
    return say(name) to { actions.step(step, computer.text) }
}
