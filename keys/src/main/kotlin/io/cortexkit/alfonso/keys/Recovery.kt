package io.cortexkit.alfonso.keys

import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row as AlongRow
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onVisibilityChanged
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.RecoveryWords as TheWords
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.features.CardNow
import io.cortexkit.alfonso.bridge.features.CardPage
import io.cortexkit.alfonso.bridge.features.FilePage
import io.cortexkit.alfonso.bridge.features.MakingNow
import io.cortexkit.alfonso.bridge.features.OnRecovery
import io.cortexkit.alfonso.bridge.features.OpenRecovery
import io.cortexkit.alfonso.bridge.features.RecoveryPage
import io.cortexkit.alfonso.bridge.features.UnfinishedFile
import io.cortexkit.alfonso.bridge.list
import io.cortexkit.alfonso.bridge.recovery.End
import io.cortexkit.alfonso.bridge.recovery.Make
import io.cortexkit.alfonso.bridge.recovery.NoMake
import io.cortexkit.alfonso.bridge.recovery.OpeningPage
import io.cortexkit.alfonso.bridge.recovery.Page as RecoveryState
import io.cortexkit.alfonso.bridge.recovery.Stage
import io.cortexkit.alfonso.bridge.recovery.Touch
import io.cortexkit.alfonso.bridge.wipe
import io.cortexkit.alfonso.ui.Asking
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End as RowEnd
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.Failed
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NoScreenshots
import io.cortexkit.alfonso.ui.NumberedWords
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.StepLine
import io.cortexkit.alfonso.ui.StepMark
import io.cortexkit.alfonso.ui.StepsCard
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.isOver
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.RecoveryMark
import io.cortexkit.alfonso.words.RecoveryWords
import io.cortexkit.alfonso.words.computerName

/** Where the pages of the recovery lead. */
sealed interface ToRecovery {
    data object Back : ToRecovery

    /** The page of a file that isn't saved yet. */
    data class Unfinished(val card: OpenRecovery.Card) : ToRecovery

    /** Android's page on which a screen lock is set up. */
    data object LockSettings : ToRecovery
}

/**
 * Getting the vault back: the page on which a computer asks this phone for a recovery file, or "Vault recovery" with the 24 words of such a file.
 *
 * @param page null while the core has said nothing.
 * @param means how Android checks the person on this phone.
 * @param leftBehind the names of partial copies Android couldn't delete, or null names if the provider didn't give them.
 * @param sawLeftBehind called when a warning enters the visible part of the page, not when the stack prepares a page offscreen.
 */
@Composable
fun RecoveryScreen(
    page: RecoveryPage?, means: Means?, does: (OnRecovery) -> Unit, goes: (ToRecovery) -> Unit,
    leftBehind: List<String?> = emptyList(), sawLeftBehind: () -> Unit = {},
    actions: TroubleActions? = null,
) = when (page) {
    null -> Page(null, { goes(ToRecovery.Back) }, say(R.string.page_back), hasCome = false) {}
    is RecoveryPage.Card -> AskedFile(page.cardPage, means, does, goes, leftBehind, sawLeftBehind, actions)
    is RecoveryPage.File -> when (val opening = page.filePage.opening) {
        is OpeningPage.Start -> OpensFile(page.filePage, opening, does, goes, leftBehind, sawLeftBehind)
        is OpeningPage.Words -> TheirWords(opening, does)
    }
}

// ---- A computer asks for a file ----

@Composable
private fun AskedFile(
    card: CardPage, means: Means?, does: (OnRecovery) -> Unit, goes: (ToRecovery) -> Unit,
    leftBehind: List<String?>, sawLeftBehind: () -> Unit,
    actions: TroubleActions?,
) {
    // A tap here allows something, so no other app may lie over it.
    OnlyThisWindow()
    val making = (card.now as? CardNow.Is)?.making ?: return NoCard(card, goes)
    val page = making.page
    // Closing is one of the touches, because the page may have to ask first. It ends by itself.
    val touches = { touch: Touch -> does(OnRecovery.Touch(page.id, touch)) }
    BackHandler { touches(Touch.Close) }
    Page(
        title = null, onBack = { touches(Touch.Close) }, back = say(R.string.page_close), asks = asking(card),
        foot = { Buttons(making, card.name, means, touches, goes) },
        last = if (page.declines) ({ TheNo(page, touches) }) else null,
    ) {
        if (page.stage == Stage.Asked) asked(card, making) else madeSoFar(card, making, leftBehind, sawLeftBehind, actions)
    }
    RecoveryWords.leaveQuestion(card)?.let { question ->
        Sheet(
            { touches(Touch.Stay) }, say(question.title), question.text?.let { say(it) },
            foot = {
                MainButton(say(RecoveryWords.button(Touch.Leave)), { touches(Touch.Leave) }, look = ButtonLook.Danger)
                MainButton(say(RecoveryWords.button(Touch.Stay)), { touches(Touch.Stay) }, look = ButtonLook.Plain)
            },
        )
    }
}

@Composable
private fun asking(card: CardPage) = Asking(say(RecoveryWords.sender()), say(computerName(card.name)), tile = OnTile.ASign(Sign.Key))

/** It's being read, or there's none. */
@Composable
private fun NoCard(card: CardPage, goes: (ToRecovery) -> Unit) = Page(
    title = null, onBack = { goes(ToRecovery.Back) }, back = say(R.string.page_close), asks = asking(card), hasCome = card.now != CardNow.Reading,
) {
    val heading = RecoveryWords.cardNow(card) ?: return@Page
    item("instead") { Failed(say(heading.title), heading.text?.let { say(it) }) { MainButton(say(R.string.page_close), { goes(ToRecovery.Back) }, look = ButtonLook.Plain) } }
}

private fun PageScope.asked(card: CardPage, making: MakingNow) {
    // A card that this phone can't read says nothing that could stand here.
    if (making.page.facts != null) item("what") {
        Wash(null) {
            Box(Modifier.semantics { heading() }) { Paragraph(say(R.string.recovery_title), Letters.Title) }
            Paragraph(say(RecoveryWords.askedText(card)))
            timed(isSteady = true) { steady -> RecoveryWords.expiry(making, steady) }?.let { Fact(Sign.Clock, it, Tone.Amber) }
        }
    }
    item("facts") {
        val clock = clock()
        Card {
            Fact(Sign.Computer, say(computerName(card.name)))
            RecoveryWords.keyFact(making)?.let { Fact(Sign.Key, say(it)) }
            timed { now -> RecoveryWords.askedAt(making, now, clock) }?.let { Fact(Sign.Clock, it) }
        }
    }
    if (making.page.facts != null) note(say(RecoveryWords.notVault()))
    leftOver(card, making)
}

/** From the tap on: the three steps, and what has come of them. */
private fun PageScope.madeSoFar(card: CardPage, making: MakingNow, leftBehind: List<String?>, sawLeftBehind: () -> Unit, actions: TroubleActions?) {
    val stage = making.page.stage
    item("title") {
        Box(Modifier.padding(start = 22.dp, end = 22.dp, top = 14.dp, bottom = 12.dp).semantics { heading() }) { Paragraph(say(R.string.recovery_title), Letters.Large) }
    }
    val steps = RecoveryWords.steps(stage, card.name)
    if (steps.isNotEmpty()) item("steps") { StepsCard(steps.map { StepLine(say(it.text), markOf(it.mark, stage), say(RecoveryWords.mark(it.mark))) }) }
    val showsCopies = leftBehind.isNotEmpty() && (stage is Stage.Unsaved || stage is Stage.Saving)
    if (showsCopies) unfinishedCopies(leftBehind, sawLeftBehind)
    when (stage) {
        Stage.CannotLock -> RecoveryWords.cannotLock(card).let { problem -> item("problem") { RowsCard { Row(say(problem.title), problem.text?.let { say(it) }, WARNS) } } }
        is Stage.Saved -> saved(RecoveryWords.savedLines(card))
        is Stage.Over -> if (making.explanation != null) item("end") {
            val explanation = making.explanation ?: return@item
            TroubleLines(explanation, actions, fallbackHelp = say(RecoveryWords.askAgainOn(card.name)))
        } else RecoveryWords.end(stage.end, card)?.let { end ->
            // Nothing is wrong when the person has said no.
            item("end") { RowsCard { Row(say(end), start = if (stage.end == End.Declined) Start.ASign(Sign.Good, Tone.Moss) else WARNS) } }
        }
        Stage.Declining -> RecoveryWords.stageNote(stage)?.let { item("declining") { RowsCard { Row(say(it), start = Start.AWheel) } } }
        Stage.Asked, Stage.Passkey, Stage.Approval, Stage.Sealing, Stage.Again, Stage.NeedsPasskey, is Stage.Unsaved, is Stage.Saving -> {
            RecoveryWords.stageNote(stage)?.let { note(say(it)) }
            val unsaved = RecoveryWords.unsavedNote(stage)
            if (unsaved != null) note(say(unsaved))
            else if (showsCopies) note(say(RecoveryWords.notSavedOutside()))
            RecoveryWords.againNote(stage)?.let { note(say(it)) }
        }
    }
    leftOver(card, making)
}

/** The first line says that it's saved, the second one is the name of the file, and the others what else is needed. */
private fun PageScope.saved(lines: List<Line>) {
    val title = lines.firstOrNull() ?: return
    item("saved") { RowsCard { Row(say(title), (lines.getOrNull(1) as? Line.Own)?.let { exact(it.text) }, Start.ASign(Sign.Good, Tone.Moss)) } }
    for (line in lines.drop(2)) note(say(line))
}

/** A passkey without a file, and why this phone can't make one. */
private fun PageScope.leftOver(card: CardPage, making: MakingNow) {
    if (making.page.stage == Stage.Asked || making.page.stage == Stage.CannotLock) RecoveryWords.makeReason(card)?.let { why -> item("why not") { RowsCard { Row(say(why), start = WARNS) } } }
    RecoveryWords.passkeyNote(card)?.let { note(say(it)) }
}

private val WARNS = Start.ASign(Sign.Warning, Tone.Amber)

private fun PageScope.unfinishedCopies(names: List<String?>, sawLeftBehind: () -> Unit) {
    names.take(3).forEachIndexed { index, name ->
        item("unfinished copy $index") {
            val warning = RecoveryWords.leftBehind(name)
            Box(Modifier.onVisibilityChanged(minFractionVisible = 0f) { if (it) sawLeftBehind() }) {
                RowsCard { Row(say(warning.title), warning.text?.let { say(it) }, WARNS) }
            }
        }
    }
}

/** While the page waits for a tap, sealing the file, which is the last step, isn't going on, so no wheel turns for it. */
private fun markOf(mark: RecoveryMark, stage: Stage): StepMark = when (mark) {
    RecoveryMark.Done -> StepMark.Done
    RecoveryMark.Now -> if (stage == Stage.Again || stage == Stage.NeedsPasskey) StepMark.Waiting else StepMark.Running
    RecoveryMark.Waits -> StepMark.Waiting
}

@Composable
private fun Buttons(making: MakingNow, computer: ComputerName?, means: Means?, touches: (Touch) -> Unit, goes: (ToRecovery) -> Unit) {
    val page = making.page
    val stage = page.stage
    // The core takes no touch before this moment, so that a finger that wanted something else doesn't meet a new button. It doesn't look ready either.
    val look = if (isOver(page.worksFrom)) ButtonLook.Dark else ButtonLook.Quiet
    Failure(page.line?.let { say(RecoveryWords.line(it, computer)) })
    when (stage) {
        Stage.Asked -> {
            if (page.make == Make.Works) MainButton(say(RecoveryWords.button(Touch.Make)), { touches(Touch.Make) }, look = look, check = means)
            else if ((page.make as? Make.Not)?.why == NoMake.NotHere(NotHere.NoScreenLock)) MainButton(say(R.string.open_settings), { goes(ToRecovery.LockSettings) })
        }
        Stage.CannotLock -> if (page.make == Make.Works) MainButton(say(RecoveryWords.button(Touch.AnotherManager)), { touches(Touch.AnotherManager) }, look = look)
        Stage.Again -> MainButton(say(RecoveryWords.button(Touch.TryAgain)), { touches(Touch.TryAgain) }, look = look)
        Stage.NeedsPasskey -> MainButton(say(R.string.recovery_use_passkey), { touches(Touch.TryAgain) }, look = look)
        is Stage.Unsaved -> MainButton(say(RecoveryWords.button(Touch.Save)), { touches(Touch.Save) }, look = look)
        is Stage.Saving -> MainButton(say(RecoveryWords.button(Touch.Save)), {}, Press.UnderWay)
        is Stage.Saved, is Stage.Over -> MainButton(say(RecoveryWords.button(Touch.Close)), { touches(Touch.Close) }, look = look)
        Stage.Passkey, Stage.Approval, Stage.Sealing, Stage.Declining -> Unit
    }
}

/** It stays in sight also with very large letters, and what follows a yes stands below both buttons. */
@Composable
private fun TheNo(page: RecoveryState, touches: (Touch) -> Unit) {
    MainButton(say(RecoveryWords.button(Touch.Decline)), { touches(Touch.Decline) }, look = ButtonLook.Plain)
    if (page.stage == Stage.Asked) RecoveryWords.verifyNote(page.make)?.let { note ->
        Box(Modifier.padding(start = 24.dp, end = 24.dp, bottom = 8.dp)) { Paragraph(say(note), Letters.Small, isCentered = true) }
    }
}

// ---- Opening a file ----

@Composable
private fun OpensFile(
    file: FilePage, opening: OpeningPage.Start, does: (OnRecovery) -> Unit, goes: (ToRecovery) -> Unit,
    leftBehind: List<String?>, sawLeftBehind: () -> Unit,
) = Page(
    say(RecoveryWords.openingTitle(opening)), { goes(ToRecovery.Back) }, say(R.string.page_back),
    foot = {
        RecoveryWords.openButton(opening)?.let { MainButton(say(it), { does(OnRecovery.Choose) }, if (opening.isBusy) Press.UnderWay else Press.Yes, sign = Sign.File) }
    },
) {
    item("intro") {
        Column(Modifier.padding(start = 24.dp, end = 24.dp, top = 6.dp, bottom = 14.dp), Arrangement.spacedBy(10.dp)) {
            for (words in RecoveryWords.openingIntro()) Paragraph(say(words), Letters.Quote, Tone.Soft)
        }
    }
    unfinishedCopies(leftBehind, sawLeftBehind)
    rowsCard(file.unfinished, { "${it.computer.text} ${it.card}" }) { AnUnfinished(it, goes) }
    RecoveryWords.openTroubleOrNull(opening)?.let { trouble -> item("trouble") { RowsCard { Row(say(trouble.title), trouble.text?.let { say(it) }, WARNS) } } }
}

@Composable
private fun AnUnfinished(file: UnfinishedFile, goes: (ToRecovery) -> Unit) = Row(
    say(RecoveryWords.unfinishedTitle(file)), say(RecoveryWords.unfinishedNote(file, clock())), Start.ATile(OnTile.ASign(Sign.Key)), RowEnd.Arrow,
    { goes(ToRecovery.Unfinished(OpenRecovery.Card(file.computer, file.card))) },
)

/** The 24 words. Nothing keeps them but this page, for as long as it's there. */
@Composable
private fun TheirWords(opening: OpeningPage.Words, does: (OnRecovery) -> Unit) {
    NoScreenshots()
    val back = { does(OnRecovery.Back) }
    // Another page was over this one, and the words were wiped when this one went from sight. The core still has the page, so it's told to close it.
    val areGone = remember(opening.words) { opening.words.bytes.array.all { it == 0.toByte() } }
    if (areGone) {
        LaunchedEffect(opening.words) { back() }
        return Page(say(RecoveryWords.openingTitle(opening)), back, say(R.string.page_back), hasCome = false) {}
    }
    LetsGoOf(opening.words)
    BackHandler { back() }
    val words = remember(opening.words) { opening.words.list().map(::own) }
    Page(
        say(RecoveryWords.openingTitle(opening)), back, say(R.string.page_back), foot = { MainButton(say(RecoveryWords.wordsDoneButton()), back) },
    ) {
        RecoveryWords.wordsKeyLine(opening)?.let { note(say(it)) }
        item("words") { NumberedWords(words, isInTwo = true) }
        val (needs, warning) = RecoveryWords.wordsLines(opening)
        note(say(needs))
        item("warning") { Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { WarningLine(say(warning)) } }
    }
}

@Composable
private fun WarningLine(words: Words) = AlongRow(
    Modifier.semantics(mergeDescendants = true) {}, Arrangement.spacedBy(9.dp), Alignment.CenterVertically,
) {
    SignOf(Sign.Warning, 18.dp, Tone.Amber)
    Paragraph(words, Letters.Small, Tone.Ink)
}

/** Wipes the words when the page goes, but not when Android only makes the activity anew: then the next one shows the same words. */
@Composable
private fun LetsGoOf(words: TheWords) {
    val activity = LocalActivity.current
    // The core can give the same words in other bytes, and each of these has to go.
    val all = remember { ArrayList<TheWords>() }
    SideEffect { if (all.none { it.bytes.array === words.bytes.array }) all += words }
    DisposableEffect(all) { onDispose { if (activity?.isChangingConfigurations != true) all.forEach { it.wipe() } } }
}
