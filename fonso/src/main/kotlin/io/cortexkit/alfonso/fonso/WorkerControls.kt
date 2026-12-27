package io.cortexkit.alfonso.fonso

import android.content.ClipData
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.ClipEntry
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnWorker
import io.cortexkit.alfonso.bridge.features.WorkerPage
import io.cortexkit.alfonso.bridge.worker.Action
import io.cortexkit.alfonso.bridge.worker.Notice
import io.cortexkit.alfonso.bridge.worker.Question
import io.cortexkit.alfonso.bridge.worker.View
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Mark
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.TwoButtons
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.WorkerWords
import kotlinx.coroutines.launch

@Composable
internal fun WorkerButtons(
    controls: View, rowPaused: Boolean, reads: (() -> Unit)?, transcript: Sentence?, closes: () -> Unit, does: (OnWorker) -> Unit,
) {
    val actions = (controls.actions + listOfNotNull(controls.sending)).distinct()
    androidx.compose.runtime.SideEffect { android.util.Log.i("alfonso-core", "n4 sheet draws state ${controls.state} actions ${controls.actions.size}") }
    val sending = controls.sending
    val underway = sending?.let { say(WorkerWords.action(it, sending = true)) }
    fun press(action: Action) = when {
        sending == action -> Press.UnderWay
        underway != null -> Press.Not(underway, isSaidElsewhere = true)
        else -> Press.Yes
    }
    val hasResume = Action.Resume in actions
    // Keep Transcript away from the position in which Resume can appear when the first reading arrives.
    val transcriptBelow = hasResume || (rowPaused && controls.state == null && controls.notice == null)
    if (hasResume) {
        MainButton(say(WorkerWords.action(Action.Resume, sending == Action.Resume)), { does(OnWorker.Press(Action.Resume, controls.mark)) }, press(Action.Resume))
    } else if (transcriptBelow) {
        Spacer(Modifier.height(62.dp))
    } else if (transcript != null && reads != null) {
        MainButton(say(transcript), reads)
    }

    val secondary = buildList<Action?> {
        if (transcriptBelow && reads != null) add(null)
        addAll(actions.filterNot { it == Action.Resume })
    }
    when {
        controls.notice == Notice.Campaign || controls.notice == Notice.CampaignPaused -> MainButton(say(R.string.done), closes, look = ButtonLook.Plain)
        secondary.isEmpty() -> Spacer(Modifier.height(56.dp))
        else -> secondary.chunked(2).forEach { buttons ->
            TwoButtons(
                { HalfWorkerButton(buttons[0], controls, reads, does, buttons[0]?.let(::press) ?: Press.Yes) },
                {
                    if (buttons.size == 2) HalfWorkerButton(buttons[1], controls, reads, does, buttons[1]?.let(::press) ?: Press.Yes)
                    else Spacer(Modifier.height(48.dp))
                },
            )
        }
    }
}

@Composable
private fun HalfWorkerButton(action: Action?, controls: View, reads: (() -> Unit)?, does: (OnWorker) -> Unit, press: Press) {
    if (action == null) {
        if (reads != null) Button44(say(R.string.work_transcript), reads)
    } else {
        Button44(say(WorkerWords.action(action, controls.sending == action)), { does(OnWorker.Press(action, controls.mark)) }, press)
    }
}

@Composable
internal fun WorkerNotice(page: WorkerPage, fonso: String?) {
    val notice = page.controls.notice ?: return
    Note(say(WorkerWords.notice(notice, fonso, page.computer)))
    if (notice is Notice.Refused) {
        val clipboard = LocalClipboard.current
        val scope = rememberCoroutineScope()
        MainButton(say(R.string.worker_copy_details), {
            scope.launch { clipboard.setClipEntry(ClipEntry(ClipData.newPlainText(null, notice.code))) }
        }, look = ButtonLook.Plain)
    }
}

@Composable
internal fun StopWorker(question: Question, fonso: String?, does: (OnWorker) -> Unit) {
    val dismiss = { does(OnWorker.Dismiss) }
    val loss = WorkerWords.loss(question.loss)
    Sheet(dismiss, say(R.string.worker_confirm_title), foot = {
        MainButton(say(if (loss == null) R.string.stop else R.string.worker_stop_lose), {
            does(OnWorker.Confirm(question.mark, question.loss))
        }, if (question.ready) Press.Yes else Press.UnderWay, look = ButtonLook.Danger)
        MainButton(say(R.string.worker_dont_stop), dismiss, look = ButtonLook.Plain)
    }) {
        if (loss != null) Note(say(loss), WorkerWords.lossesToMark(question.loss).map { Mark(say(it)) })
        Note(say(WorkerWords.fonsoSees(fonso)))
    }
}
