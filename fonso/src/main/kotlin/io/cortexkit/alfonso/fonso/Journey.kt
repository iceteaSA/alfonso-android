package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.features.JourneyPage
import io.cortexkit.alfonso.bridge.features.OnJourney
import io.cortexkit.alfonso.bridge.journey.Card as MoveCard
import io.cortexkit.alfonso.bridge.journey.CardState
import io.cortexkit.alfonso.bridge.journey.List as Computers
import io.cortexkit.alfonso.bridge.journey.Mark
import io.cortexkit.alfonso.bridge.journey.Page as JourneyIts
import io.cortexkit.alfonso.bridge.journey.Says
import io.cortexkit.alfonso.bridge.journey.Stamp
import io.cortexkit.alfonso.bridge.journey.Start as Started
import io.cortexkit.alfonso.bridge.journey.StartState
import io.cortexkit.alfonso.bridge.journey.StepNote
import io.cortexkit.alfonso.bridge.journey.Stop
import io.cortexkit.alfonso.bridge.journey.StopFailed
import io.cortexkit.alfonso.bridge.journey.Target
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.StepLine
import io.cortexkit.alfonso.ui.StepMark
import io.cortexkit.alfonso.ui.Steps
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.JourneyWords
import io.cortexkit.alfonso.words.Line as Words
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SetupWords
import kotlinx.coroutines.launch

private val Started.isOpen get() = state == StartState.Underway || state == StartState.InDoubt

/** What became of the start has something to say on the page: the sheet, which says it as well, is closed. */
internal val JourneyIts.isSaidOutside get() = sheet == null && start?.isOpen == false

/** How it stands with a start: it's on its way, or its answer was lost and the computer is asked for it. */
@Composable
private fun Started?.press(words: JourneyWords): Press? = when (this?.state) {
    StartState.Underway -> Press.UnderWay
    StartState.InDoubt -> words.start(this)?.let { Press.Unsure(say(it)) }
    StartState.DidntStart, is StartState.NotStored, is StartState.Refused, null -> null
}

/**
 * The row that opens the sheet with the computers. While a start is on its way it has the wheel, and nothing can be begun anew.
 *
 * @param computer the one that the Fonso is on.
 */
@Composable
internal fun ToAnotherComputer(page: JourneyPage, computer: ComputerName?, does: (OnJourney) -> Unit) = Column {
    val its = page.its
    val words = JourneyWords(page.name)
    val said = its.start?.takeIf { its.isSaidOutside }
    // The page says above everything that its computer doesn't answer.
    val press = its.start.press(words) ?: if (its.row?.canOpen == true) Press.Yes else Press.Not(say(SetupWords.computerAway(computer)), isSaidElsewhere = true)
    Row(
        say(R.string.journey_open), end = End.Arrow, onTap = { does(OnJourney.OpenSheet) }, press = press, tone = Tone.Link,
        note = said?.let(words::start)?.let { say(it) }, noteTone = Tone.Brick,
    )
    said?.let(words::details)?.let { Box(Modifier.padding(horizontal = 16.dp)) { OwnWords(listOf(it)) } }
}

/**
 * Asks to which computer the Fonso goes. Only the button sends something, and then the Fonso's computer has the person verify that it's them.
 *
 * **What the move costs has to be in sight before the button is there:** on a small phone or with large letters it lies further down, and nobody
 * would know that the Fonso can't be reached afterwards. Until then the button leads to it.
 */
@Composable
internal fun JourneySheet(page: JourneyPage, does: (OnJourney) -> Unit) {
    val sheet = page.its.sheet ?: return
    val words = JourneyWords(page.name)
    val start = page.its.start
    val targets = (sheet.list as? Computers.Are)?.targets.orEmpty()
    val picked = targets.find { it.member == sheet.picked?.member }
    val closes = { does(OnJourney.CloseSheet) }
    val isOpen = start?.isOpen == true
    val state = rememberSheet()
    val scope = rememberCoroutineScope()
    val stamp = sheet.picked?.stamp
    // The stamp stands for the computer and for all that is said about it, so another one means that there's something new to read.
    var seen by remember { mutableStateOf<Stamp?>(null) }
    val isAtEnd = state.isAtEnd
    LaunchedEffect(isAtEnd, stamp) { if (isAtEnd) seen = stamp }
    val isRead = isAtEnd || seen == stamp || picked == null || words.costs(picked).isEmpty()
    Sheet(
        closes, say(words.title()), words.list(sheet.list)?.takeIf { sheet.list != Computers.Reading }?.let { say(it) },
        foot = {
            if (picked != null && stamp != null && !isRead) {
                MainButton(say(R.string.setup_move_scroll), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet)
            } else if (picked != null && stamp != null) {
                val press = start.press(words) ?: if (sheet.picked?.canStart == true) Press.Yes else Press.Not(say(SetupWords.computerAway(sheet.from)))
                MainButton(say(words.button(picked)), { does(OnJourney.Start(stamp)) }, press)
            } else if (sheet.list == Computers.Failed || sheet.list == Computers.NotConfirmed) MainButton(say(R.string.try_again), { does(OnJourney.ReadAgain) })
            MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
        },
        state = state,
    ) {
        if (sheet.list == Computers.Reading) words.list(sheet.list)?.let { RowsCard { Row(say(it), start = Start.AWheel) } }
        if (targets.isNotEmpty()) RowsCard {
            for (target in targets) key(target.member) { OneComputer(target, target == picked, isOpen, words) { does(OnJourney.Pick(target.member)) } }
        }
        if (picked != null) RoomForAll(targets, picked) { target ->
            Paragraph(say(words.text(sheet.from, target)))
            for (cost in words.costs(target)) Box(Modifier.padding(top = 9.dp)) { Paragraph(say(cost), tone = Tone.Amber) }
        }
        start?.takeUnless { isOpen }?.let(words::start)?.let { said ->
            Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) {
                Paragraph(say(said), tone = Tone.Brick)
                words.details(start)?.let { OwnWords(listOf(it)) }
            }
        }
    }
}

@Composable
private fun OneComputer(target: Target, isPicked: Boolean, isOpen: Boolean, words: JourneyWords, picks: () -> Unit) {
    val says = timed { now -> words.says(target.says, now) }
    val can = target.says is Says.CanTake || target.says is Says.NotConnected
    // Why it can't be chosen stands below its name already. While a start is on its way, no other one can be chosen.
    Row(
        say(words.name(target)), says, Start.AChoice(isPicked), onTap = if (isOpen && can) null else picks,
        press = if (can || says == null) Press.Yes else Press.Not(says, isSaidElsewhere = true),
    )
}

/**
 * What is said about the chosen computer, with room for what would be said about each of the others: so the list above it stays where it is
 * while the person goes through it.
 */
@Composable
private fun RoomForAll(targets: List<Target>, picked: Target, content: @Composable (Target) -> Unit) = Layout(
    {
        for (target in targets) key(target.member) {
            Column(if (target == picked) Modifier else Modifier.clearAndSetSemantics {}) { content(target) }
        }
    },
    Modifier.fillMaxWidth().padding(start = 22.dp, end = 22.dp, bottom = 14.dp),
) { measurables, constraints ->
    val all = measurables.map { it.measure(constraints.copy(minHeight = 0)) }
    layout(constraints.maxWidth, all.maxOfOrNull { it.height } ?: 0) { all.getOrNull(targets.indexOf(picked))?.placeRelative(0, 0) }
}

/**
 * The move, step by step, or how it has ended.
 *
 * @param adds leads to where a computer is paired.
 */
@Composable
internal fun JourneyCard(card: MoveCard, page: JourneyPage, does: (OnJourney) -> Unit, actions: TroubleActions?, adds: () -> Unit) = Card {
    val words = JourneyWords(page.name)
    val state = card.state
    val isStuck = state is CardState.StopIsStuck || state is CardState.Moves && state.stuck != null
    Paragraph(say(words.cardTitle(card)), Letters.Title)
    if (state is CardState.Moves) {
        state.stuck?.let { Paragraph(say(words.stuck(it, card)), tone = Tone.Brick) }
        if (state.steps.isNotEmpty()) Box(Modifier.padding(top = 10.dp)) {
            Steps(
                state.steps.map { step ->
                    StepLine(
                        say(words.step(step.what, step.note == StepNote.NotConnected, card)), step.mark.shown(), say(words.mark(step.mark)),
                        words.note(step.note, step.mark)?.let { say(it) },
                    )
                },
            )
        }
        if (state.stop == Stop.Offered || state.stop == Stop.Underway) Box(Modifier.padding(top = 6.dp)) {
            val isStopping = state.stop == Stop.Underway
            SmallButton(
                say(if (isStopping) R.string.setup_stopping_move else R.string.setup_stop_move), { does(OnJourney.Stop(card.cut)) },
                if (isStopping) Press.UnderWay else Press.Yes, ButtonLook.DangerPlain,
            )
        }
        words.stop(state.stop, card)?.let { Box(Modifier.padding(top = 10.dp)) { Paragraph(say(it), Letters.Small) } }
    }
    val explanation = page.stoppedExplanation
    val end = words.end(card)
    (if (explanation == null) end else end.take(1)).forEachIndexed { at, line -> Paragraph(say(line), tone = if (at > 0) Tone.Soft else if (isStuck) Tone.Brick else Tone.Ink) }
    if (explanation != null) TroubleLines(explanation, actions, inCard = true)
    words.notPaired(card)?.let {
        Box(Modifier.padding(top = 6.dp)) { Paragraph(say(it), tone = Tone.Amber) }
        Box(Modifier.padding(top = 6.dp)) { SmallButton(say(R.string.scan_title), adds) }
    }
    for (loss in words.losses(card)) Box(Modifier.padding(top = 6.dp)) { Paragraph(say(loss), tone = Tone.Amber) }
    page.its.stop?.let { StopCame(it, words) }
    words.details(card).takeIf { it.isNotEmpty() }?.let { OwnWords(it) }
}

/** Why the last stop has come to nothing. */
@Composable
internal fun StopCame(failed: StopFailed, words: JourneyWords) = Box(Modifier.padding(top = 6.dp)) { Paragraph(say(words.stopFailed(failed)), Letters.Small, Tone.Brick) }

/** What a computer has said in its own words, for somebody who looks after it. Closed at first. */
@Composable
private fun OwnWords(lines: List<Words>) = Column {
    var isOpen by rememberSaveable { mutableStateOf(false) }
    TextLink(say(R.string.details), { isOpen = !isOpen })
    if (isOpen) for (line in lines) Paragraph(say(line), Letters.Small)
}

private fun Mark.shown() = when (this) {
    Mark.None -> StepMark.Waiting
    Mark.Done -> StepMark.Done
    Mark.Runs -> StepMark.Running
    Mark.Waits -> StepMark.Held
    Mark.Failed -> StepMark.Failed
}
