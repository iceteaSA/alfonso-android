package io.cortexkit.alfonso.fonso

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.features.OnSetup
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.setup.ModelList
import io.cortexkit.alfonso.bridge.setup.MoveQuestion
import io.cortexkit.alfonso.bridge.setup.MoveSheet as OpenMove
import io.cortexkit.alfonso.bridge.setup.Page
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Option
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.ProgramModelLine
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SetupWords
import kotlinx.coroutines.launch

/** Moving to another harness: where to, with which model, and the question before it. */
@Composable
internal fun MoveSheet(sheet: OpenMove, page: SetupPage, its: Page, does: (OnSetup) -> Unit, opensProgram: (ComputerKey, Program) -> Unit = { _, _ -> }) {
    val closes = { does(OnSetup.CloseMove) }
    val title = say(SetupWords.moveSheetTitle(sheet, page.name))
    when (sheet) {
        is OpenMove.Harnesses -> Sheet(closes, title, SetupWords.targetsNote(its.setup.targets, page.isStarting, page.on)?.takeIf { sheet.targets.isEmpty() }?.let { say(it) }) {
            for (target in sheet.targets) {
                val why = SetupWords.targetNote(target, page.name, page.on)
                Option(say(SetupWords.targetName(target)), false, { does(OnSetup.ChooseHarness(target.harness.id)) }, press = if (why == null) Press.Yes else Press.Not(say(why)))
            }
        }
        is OpenMove.Models -> {
            ListSheet(
                closes, title,
                {
                    RoundButton(Sign.Back, say(R.string.page_back), { does(OnSetup.BackInMove) })
                    RoundButton(Sign.Close, say(R.string.page_close), closes)
                },
            ) {
                val models = (sheet.models as? ModelList.Models)?.models.orEmpty()
                val programLine = (sheet.models as? ModelList.NothingToChoose)?.why as? ModelsWhy.Program
                val trouble = page.modelsTrouble
                if (trouble != null) item("models-trouble") { io.cortexkit.alfonso.ui.things.TroubleLines(trouble, actions = null) }
                val note = if (programLine != null || trouble != null) null else SetupWords.moveSheetLine(sheet, page.on)
                if (sheet.models == null && note != null) item("reading") { RowsCard { Row(say(note), start = Start.AWheel) } }
                else if (note != null) note(say(note))
                if (programLine != null) item("program") {
                    RowsCard { ProgramModelLine(programLine.line, page.on, opensProgram) }
                }
                rowsCard(models, { "${it.provider}/${it.model}/${it.variant}/${it.serviceTier}" }) { model ->
                    SetupWords.model(model, page.models)?.let { Row(say(it), end = End.Arrow, onTap = { does(OnSetup.ChooseModel(model)) }) }
                }
            }
            // Back leads to the harnesses. A drag down and a tap beside the sheet give up the whole move.
            BackHandler { does(OnSetup.BackInMove) }
        }
        is OpenMove.Question -> Question(sheet.question, page, does)
    }
}

/**
 * "Move Juniper to Claude Code?" The computer's own notice about the move stands at the end, and the yes is only there when that was in sight as a
 * whole: until then the button leads to it.
 */
@Composable
private fun Question(question: MoveQuestion, page: SetupPage, does: (OnSetup) -> Unit) {
    val state = rememberSheet(question.id)
    val scope = rememberCoroutineScope()
    var isRead by remember(state) { mutableStateOf(false) }
    val notice = SetupWords.moveQuestionNotice(question)
    val closes = { does(OnSetup.CloseMove) }
    Sheet(
        closes, say(SetupWords.moveQuestionTitle(question, page.name)), say(SetupWords.moveQuestionBody(question, page.name, page.models)), state = state,
        onBack = { does(OnSetup.BackInMove) },
        onEnd = if (notice == null) null else ({
            isRead = true
            does(OnSetup.NoticeShown(question.id))
        }),
        foot = {
            if (!question.canConfirm && notice != null && !isRead) MainButton(say(R.string.setup_move_scroll), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet)
            else MainButton(say(SetupWords.moveYes(question)), { does(OnSetup.Confirm(question.id)) }, if (question.canConfirm) Press.Yes else Press.UnderWay)
            MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        SetupWords.moveChanged(question, page.on)?.let { Wash(null) { Paragraph(say(it), tone = Tone.Ink) } }
        if (notice != null) Card { Paragraph(say(notice), tone = Tone.Ink) }
    }
}
