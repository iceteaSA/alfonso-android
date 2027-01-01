package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.features.JourneyPage
import io.cortexkit.alfonso.bridge.features.OnJourney
import io.cortexkit.alfonso.bridge.features.OnSetup
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.mail.MailContent
import io.cortexkit.alfonso.bridge.makeup.Summary
import io.cortexkit.alfonso.bridge.setup.Known
import io.cortexkit.alfonso.bridge.setup.MoveCard
import io.cortexkit.alfonso.bridge.setup.MoveState
import io.cortexkit.alfonso.bridge.setup.Page
import io.cortexkit.alfonso.bridge.setup.QuietKind
import io.cortexkit.alfonso.bridge.setup.QuietRow
import io.cortexkit.alfonso.bridge.setup.StartState
import io.cortexkit.alfonso.bridge.setup.Step
import io.cortexkit.alfonso.bridge.setup.StepState
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.StepLine
import io.cortexkit.alfonso.ui.StepMark
import io.cortexkit.alfonso.ui.Steps
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.JourneyWords
import io.cortexkit.alfonso.words.MakeupWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SetupWords
import io.cortexkit.alfonso.words.computerName
import io.cortexkit.alfonso.words.fonsoName

/**
 * What the Fonso runs on, what it's made of, and whether it's to be left alone.
 *
 * @param journey the move to another computer. The move to another harness is in [its]. Only one of the two can run at a time, and the core leaves out the row
 *   of the other one meanwhile.
 * @param has whether the Fonso's computer offers a part of the app.
 */
internal fun PageScope.setup(
    page: SetupPage, its: Page, madeOf: Summary?, mail: MailContent?, journey: JourneyPage?, has: (AppPart) -> Boolean, does: (OnSetup) -> Unit, doesJourney: (OnJourney) -> Unit,
    actions: TroubleActions?,
    asksQuiet: (QuietKind) -> Unit, goes: (ToBehind) -> Unit,
) {
    val setup = its.setup
    readAt(page, its)
    section(say(R.string.hire_runs_on))
    val harness = SetupWords.harness(setup.harness)
    val model = SetupWords.model(setup.model, page.models)
    // Where the Fonso can't be moved, the reason stands in the place of the row.
    // The invented computer of the demo never says which other programs a Fonso could run in, so this would be "Reading…" for ever.
    val isSilent = setup.targets == Known.NotYet && !WaysOut.areOpen
    val noTargets = if (setup.canMove || setup.card != null || setup.start != null || isSilent) null else SetupWords.targetsNote(setup.targets, page.isStarting, page.on)
    val triesAgain = noTargets != null && setup.targets == Known.Failed
    val hasRow = journey?.its?.row != null && has(AppPart.Move)
    if (page.on != null || hasRow || harness != null || model != null || setup.plan != null || setup.canMove || triesAgain) item("runs on") {
        RowsCard {
            if (page.on != null) Line(say(R.string.hire_computer), say(computerName(page.on)))
            if (journey != null && hasRow) ToAnotherComputer(journey, page.on, doesJourney)
            if (harness != null) Line(say(R.string.setup_harness), say(harness))
            if (model != null) Line(say(R.string.model_label), say(model))
            setup.plan?.let {
                Row(say(R.string.setup_new_plan), start = Start.ASign(Sign.Timer), end = End.Value(say(SetupWords.planRow(it))) + End.Arrow, onTap = { does(OnSetup.OpenPlan) })
            }
            if (setup.canMove) Row(say(R.string.setup_move_open), end = End.Arrow, onTap = { does(OnSetup.OpenMove) }, tone = Tone.Link)
            if (triesAgain && noTargets != null) ActionRow(say(noTargets), Action.Button(say(R.string.try_again)) { does(OnSetup.ReadAnew) })
        }
    }
    if (noTargets != null && !triesAgain) note(say(noTargets))
    SetupWords.startLine(setup.start, page.name, page.on)?.let { line ->
        item("start") {
            if (setup.start?.state is StartState.OnItsWay) RowsCard { Row(say(line), start = Start.AWheel) }
            else Wash(null) { Paragraph(say(line), tone = Tone.Ink) }
        }
    }
    setup.card?.let { item("move") { Moving(it, page, does) } }
    if (journey != null) {
        val words = JourneyWords(journey.name)
        val card = journey.its.card
        // What has come of a tap is said also when the row or the card that it belonged to has gone meanwhile.
        val start = journey.its.start?.takeIf { !hasRow && card == null && journey.its.isSaidOutside }?.let(words::start)
        val stop = journey.its.stop?.takeIf { card == null }?.let(words::stopFailed)
        for ((what, said) in listOf("computer start" to start, "computer stop" to stop)) if (said != null) item(what) { Wash(null) { Paragraph(say(said), tone = Tone.Ink) } }
        if (card != null) item("computer move") { JourneyCard(card, journey, doesJourney, actions) { goes(ToBehind.AddComputer) } }
    }
    val persona = SetupWords.persona(setup.persona)
    val hears = mail?.takeIf { it.row.isShown }?.rowWords
    if (persona != null || has(AppPart.MadeOf) || hears != null) item("made of") {
        RowsCard {
            persona?.let { Row(say(R.string.hire_persona), say(it)) }
            if (has(AppPart.MadeOf)) Row(say(R.string.hire_made_of), madeOf?.let { say(MakeupWords(page.name, page.on).summary(it)) }, end = End.Arrow, onTap = { goes(ToBehind.MadeOf) })
            if (hears != null) Row(say(hears.label), hears.value?.let { say(it) }, end = End.Arrow, onTap = { goes(ToBehind.Mail) })
        }
    }
    if (setup.quiet.isNotEmpty()) item("quiet") { RowsCard { for (row in setup.quiet) Quiet(row, page) { asksQuiet(row.kind) } } }
}

@Composable
private fun Quiet(row: QuietRow, page: SetupPage, opens: () -> Unit) = Row(
    say(SetupWords.quietKind(row.kind)), SetupWords.quietDetail(row, page.name, clock())?.let { say(it) }, end = End.Arrow, onTap = opens,
    press = if (row.isSending) Press.UnderWay else Press.Yes, note = SetupWords.quietNews(row, page.name, page.on)?.let { say(it) }, noteTone = Tone.Brick,
)

/** Until when the Fonso is to be left alone. The answer closes it: how far it is stands at the row. */
@Composable
internal fun QuietSheet(row: QuietRow, page: SetupPage, does: (OnSetup) -> Unit, onClose: () -> Unit) =
    Sheet(onClose, say(SetupWords.quietSheetTitle(row.kind)), say(fonsoName(page.name))) {
        for (until in row.choices) {
            MainButton(say(SetupWords.until(until, row.kind, clock())), { does(OnSetup.Quieten(row.kind, until)); onClose() }, look = ButtonLook.Plain)
        }
        if (row.canEnd) MainButton(say(SetupWords.endQuiet(row.kind, page.name)), { does(OnSetup.EndQuiet(row.kind)); onClose() })
    }

/** A move to another harness, step by step, or how it has ended. */
@Composable
private fun Moving(card: MoveCard, page: SetupPage, does: (OnSetup) -> Unit) = Card {
    Paragraph(say(SetupWords.moveTitle(card, page.name)), Letters.Title, if (card.state is MoveState.Stuck) Tone.Amber else Tone.Ink)
    val state = card.state
    val explanation = page.stoppedExplanation?.takeIf { state is MoveState.Stopped && !state.byPerson }
    if (explanation == null) {
        SetupWords.moveStoppedNote(card, page.name)?.let { Paragraph(say(it)) }
    } else {
        Paragraph(say(explanation.says))
        explanation.help?.let { Paragraph(say(it), Letters.Second) }
    }
    if (card.steps.isNotEmpty()) Box(Modifier.padding(top = 10.dp)) { Steps(card.steps.map { stepOf(it, card, page) }) }
    val stop = card.stop
    if (card.canStop || stop != null || card.canTryAgain) Box(Modifier.padding(top = 6.dp)) {
        InLine {
            if (card.canTryAgain) SmallButton(say(R.string.try_again), { does(OnSetup.TryAgain(card.switch)) })
            val words = SetupWords.stopOnItsWay(stop)?.let { say(it) } ?: say(R.string.setup_stop_move)
            if (card.canStop || stop != null) {
                SmallButton(words, { does(OnSetup.StopMove(card.switch)) }, if (stop == null) Press.Yes else Press.UnderWay, ButtonLook.DangerPlain)
            }
        }
    }
    SetupWords.moveStopNews(card, page.name, page.on)?.let { Paragraph(say(it), tone = Tone.Amber) }
}

@Composable
private fun stepOf(step: Step, card: MoveCard, page: SetupPage): StepLine {
    val clock = clock()
    // The core says at most three of them.
    val details = listOf(0, 1, 2).mapNotNull { at -> timed { now -> SetupWords.moveStepDetail(step, now, clock).getOrNull(at) } }
    val mark = when (step.state) {
        StepState.Done -> StepMark.Done
        StepState.Running -> StepMark.Running
        is StepState.Waiting -> StepMark.Held
        StepState.Failed -> StepMark.Failed
        StepState.NotYet -> StepMark.Waiting
    }
    return StepLine(
        say(SetupWords.moveStepName(step.name, card.to, page.name)), mark, say(SetupWords.moveStepState(step.state)), details.reduceOrNull { all, next -> all.below(next) },
    )
}
