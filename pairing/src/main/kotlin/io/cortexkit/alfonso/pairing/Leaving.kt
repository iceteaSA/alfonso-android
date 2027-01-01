package io.cortexkit.alfonso.pairing

import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Leaves
import io.cortexkit.alfonso.bridge.LeavingFacts
import io.cortexkit.alfonso.bridge.LeavingStep
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.ManyLines
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OneLine
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.AppWords
import io.cortexkit.alfonso.words.R

/**
 * Signing out, or removing a computer: what would be lost is said before anything happens. It lies as a sheet over whatever is open.
 *
 * @param computers what the person calls a computer, and [fonsos] the same for a Fonso. Null for one that this phone doesn't know.
 */
@Composable
fun LeavingSheet(leaving: LeavingFacts, computers: (ComputerKey) -> ComputerName?, fonsos: (FonsoId) -> String?, does: (OnLeaving) -> Unit) {
    val heading = AppWords.leaving(leaving, computers)
    val isUnderWay = leaving.step == LeavingStep.UnderWay
    val anyway = AppWords.leaveAnyway(leaving.step)
    Sheet(
        { does(OnLeaving.Keep) }, say(heading.title), heading.text?.let { say(it) }, isHeld = isUnderWay,
        foot = {
            val review = leaving.step as? LeavingStep.Reviewed
            val checking = leaving.step == LeavingStep.Checking
            val press = if (isUnderWay || checking) Press.UnderWay else Press.Yes
            Failure(if (anyway == null) null else AppWords.leavingStep(leaving, computers)?.let { say(it) }, anyway?.takeIf { leaving.what == Leaves.Phone }?.let { say(it) })
            // A press that began before the warning changed must not finish on the new question.
            key(leaving.what, leaving.step, leaving.anyway) {
                if (leaving.what == Leaves.Phone && review?.warned == true) {
                    Wash(null) { Paragraph(say(R.string.leave_last_approver), tone = Tone.Ink) }
                }
                if (anyway == null) MainButton(say(AppWords.leave(leaving.what)), { does(OnLeaving.Yes) }, press, ButtonLook.Danger)
                else {
                    MainButton(say(R.string.try_again), { does(OnLeaving.Yes) })
                    if (leaving.what == Leaves.Phone) {
                        val offer = leaving.anyway
                        // The offer counts once, and only for the losses that stand here. Without one, nothing would happen.
                        MainButton(say(R.string.leave_anyway), { if (offer != null) does(OnLeaving.Anyway(offer)) }, if (offer != null) Press.Yes else Press.Not(), ButtonLook.DangerPlain)
                    }
                }
                if (!isUnderWay) MainButton(say(R.string.leave_keep), { does(OnLeaving.Keep) }, look = ButtonLook.Plain)
            }
        },
    ) {
        val lost = AppWords.lost(leaving.lost, fonsos)
        if (lost.isNotEmpty()) Wash(say(AppWords.lostTitle(leaving.what, computers))) { ManyLines { for (one in lost) OneLine(say(one)) } }
        AppWords.onTheWay(leaving.lost, fonsos)?.let { Note(say(it)) }
    }
}
