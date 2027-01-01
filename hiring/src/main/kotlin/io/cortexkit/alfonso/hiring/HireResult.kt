package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.ProposalNow
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.HirePage
import io.cortexkit.alfonso.bridge.hiring.Mark
import io.cortexkit.alfonso.bridge.hiring.Said
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.StepLine
import io.cortexkit.alfonso.ui.StepMark
import io.cortexkit.alfonso.ui.StepsCard
import io.cortexkit.alfonso.ui.TwoButtons
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.R

/** The steps are facts from the computer; having a chat to open isn't inferred from the last step. */
@Composable
fun HiringResult(
    page: HirePage, computer: ComputerName?, does: (OnHiring) -> Unit, openChat: (FonsoId) -> Unit, closes: () -> Unit,
    projectMade: Words? = null,
    backToForm: (() -> Unit)? = null,
) {
    val back = backToForm?.takeIf { page.offers.back }
    Sheet(
        onClose = closes, title = say(HiringWords.hireTitle(page)), state = rememberSheet(page.rests), onBack = back,
        onEnd = if (page.rests) ({ does(OnHiring.Seen) }) else null,
        foot = { ResultButtons(page, does, openChat, back, closes) },
    ) {
        projectMade?.let { Note(it) }
        val steps = HiringWords.steps(page)
        val said = HiringWords.said(page, computer)
        val reasonOnStep = page.said is Said.Reason && steps.any { it.mark == Mark.Failed }
        StepsCard(steps.map { step ->
            StepLine(say(step.text), step.mark.sign(), say(HiringWords.mark(step.mark)),
                explanation = said?.takeIf { reasonOnStep && step.mark == Mark.Failed }?.let { say(it) })
        })
        if (!reasonOnStep) said?.let { Note(say(it)) }
        HiringWords.waitsForComputer(page, computer)?.let { Note(say(it)) }
        HiringWords.stillThere(page)?.let { Note(say(it)) }
    }
}

@Composable
private fun ResultButtons(page: HirePage, does: (OnHiring) -> Unit, openChat: (FonsoId) -> Unit, back: (() -> Unit)?, closes: () -> Unit) {
    val close = back ?: closes
    val closeTitle = say(if (back == null) R.string.page_close else R.string.hire_back)
    val open = page.offers.open
    when {
        open != null -> TwoButtons(
            { Button44(closeTitle, close) },
            { Button44(say(checkNotNull(HiringWords.openButton(page))), { openChat(open) }, look = ButtonLook.Dark) },
        )
        page.offers.tryAgain -> TwoButtons(
            { Button44(closeTitle, close) },
            { Button44(say(R.string.try_again), { does(OnHiring.TryAgain) }, look = ButtonLook.Dark) },
        )
        else -> MainButton(closeTitle, close, look = ButtonLook.Plain)
    }
}

private fun Mark.sign() = when (this) {
    Mark.Waits -> StepMark.Waiting
    Mark.Runs -> StepMark.Running
    Mark.Done -> StepMark.Done
    Mark.Failed -> StepMark.Failed
}

/** Until a proposal can be opened as a form, its own state is all that can be shown here. */
@Composable
fun HiringProposal(proposal: ProposalNow, closes: () -> Unit) {
    val reading = proposal is ProposalNow.Reading && proposal.now == ReadNow.NotYet
    Page(say(R.string.hire_new_title), closes, say(R.string.page_back), hasCome = !reading) {
        note(say(HiringWords.proposalNow(proposal)))
    }
}
