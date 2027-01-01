package io.cortexkit.alfonso.permissions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AlsoEnding
import io.cortexkit.alfonso.bridge.AlsoEndingWords
import io.cortexkit.alfonso.bridge.AlsoEnds
import io.cortexkit.alfonso.bridge.AskingWords
import io.cortexkit.alfonso.bridge.ChoiceWords
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.LeftOutWords
import io.cortexkit.alfonso.bridge.PermissionWarning
import io.cortexkit.alfonso.bridge.QuestionWords
import io.cortexkit.alfonso.bridge.SheetWords
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.causes.Paragraph as PermissionParagraph
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.Change
import io.cortexkit.alfonso.bridge.permissions.Choice
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.LeftOut
import io.cortexkit.alfonso.bridge.permissions.Mail
import io.cortexkit.alfonso.bridge.permissions.Question
import io.cortexkit.alfonso.bridge.permissions.Sheet as ToSign
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.bridge.permissions.WhyLeftOut
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.OneInRoomOfAll
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Option
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Point
import io.cortexkit.alfonso.ui.Points
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.filed
import io.cortexkit.alfonso.ui.things.id
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.PermissionWords as OwnWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

/**
 * What stands between a tap and a change: the question before something is taken back, what is signed for "Confirm…" and "Allow again…", or
 * why there's nothing to ask. It lies over whichever page the tap was on, also one of another area.
 *
 * It's one sheet from the reading to the end, so it comes up once and only its content changes.
 *
 * @param words what the core says on it. Null while the core has said nothing.
 * @param cannotSign why this phone can't sign what stands there. Then there's no button for it.
 * @param reasons those of the page below. The sheet has the one that says why nothing can be asked.
 * @param means how this phone checks the person before it signs. Null as long as nobody knows it.
 * @param alsoEnds what a yes ends beside what it's about, for each choice. The core sends it together with the question.
 */
@Composable
fun AskingSheet(
    asking: Asking, words: AskingWords?, cannotSign: NotHere?, means: Means?, reasons: Reasons = NoReasons, alsoEnds: AlsoEnds? = null,
    warnings: List<PermissionWarning> = emptyList(), does: (OnPermissions) -> Unit,
) {
    OnlyThisWindow()
    val question = (asking as? Asking.Ask)?.question
    val toSign = (asking as? Asking.Sign)?.sheet
    // A question about another row begins with its own first choice. The same one gets a new number when a computer has answered meanwhile, and
    // then the choice stays only if it means the same computers as before. Otherwise nothing is chosen: "all computers" could be more of them.
    val asked = question?.let { "${it.change} ${it.row.text}" }
    val covered = question?.let { asks -> asks.choices.map { asks.covers(it) } }.orEmpty()
    var chosenFor by rememberSaveable { mutableStateOf<String?>(null) }
    var lastChosen by rememberSaveable { mutableStateOf<String?>(null) }
    val chosen = if (chosenFor == asked && covered.size > 1) covered.indexOf(lastChosen) else 0
    val chooses = { at: Int ->
        chosenFor = asked
        lastChosen = covered.getOrNull(at)
    }
    if (asked != null && chosenFor != asked) SideEffect { chooses(0) }
    val state = rememberSheet(toSign?.id ?: question?.id)
    var isRead by remember(state) { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val closes = { does(OnPermissions.Dismiss) }
    val asks = (words as? AskingWords.Question)?.words
    val signs = (words as? AskingWords.Sheet)?.words
    val instead = (words as? AskingWords.Instead)?.words
    val reason = if (asking.canHaveReason) reasons.question else null
    // Our own sentences for these two are a guess: that the app is too old, or that the computer wasn't there.
    val saysInstead = reason?.isExact == true && (asking is Asking.CantSign || asking is Asking.NoAnswer)
    val title = when {
        saysInstead -> reason?.let { say(it.says) }
        else -> (asks?.title ?: signs?.title ?: instead?.title)?.let { say(it) }
    }
    val below = asks?.whom ?: signs?.some
    Sheet(
        closes, title ?: say(if (words == null) R.string.perm_reading else R.string.perm_sheet_none), below?.let { say(it) }, state = state, onEnd = { isRead = true },
        foot = {
            when (asking) {
                is Asking.Ask -> {
                    val choices = asking.question.choices
                    // What else ends can stand below the edge, above all with large letters.
                    if (!isRead) MainButton(say(OwnWords.scroll(asking.question)), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet)
                    // Its words can need a line more for one choice than for another. The list above mustn't slide because of that.
                    else if (chosen in choices.indices) OneInRoomOfAll(choices.size, chosen) { at -> asks?.choices?.getOrNull(at)?.let { Yes(choices[at], it, asking.question, does) } }
                    else if (choices.isNotEmpty()) MainButton(
                        say(OwnWords.press(asking.question)), {}, Press.Not(say(R.string.perm_choose_again)), if (asking.question.change == Change.Revoke) ButtonLook.Danger else ButtonLook.Dark,
                    )
                }
                is Asking.Sign -> if (cannotSign == null && signs != null) {
                    // A finger that went down on the old sheet did not agree to the new words.
                    if (isRead || asking.sheet.state == SheetState.Signing) key(asking.sheet.id) { signs.button?.let { Yes(asking.sheet, it, means, does) } }
                    // Whoever signs has had every line in front of them.
                    else signs.scroll?.let { MainButton(say(it), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet) }
                }
                else -> if (asking.canBeTriedAgain) MainButton(say(R.string.try_again), { does(OnPermissions.Again) })
            }
            // When it's over already or can't be done here, there's nothing to cancel.
            val isEnd = question == null && toSign == null && asking != Asking.Reading
            MainButton(say(if (isEnd) R.string.done else R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        when (asking) {
            Asking.Reading -> Box(Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 32.dp), Alignment.Center) { Wheel(24.dp) }
            is Asking.Ask -> if (asks != null) About(asking.question, asks, chosen, alsoEnds, chooses)
            is Asking.Sign -> {
                if (signs != null) About(asking.sheet, signs)
                for (warning in warnings) Wash(say(warning.heading)) {
                    warning.text?.let { Paragraph(say(it), tone = Tone.Ink) }
                    for (why in warning.reasons) TroubleLines(why, reasons.actions, inCard = true)
                }
            }
            // With one reason for all of them it's the title.
            is Asking.NothingLeft -> if (title == null) NotNow(asking.list, instead?.leftOut.orEmpty())
            is Asking.CantSign, Asking.Over, Asking.NotHere, is Asking.NoAnswer, is Asking.NotAllowed, is Asking.CantRead -> Unit
        }
        if (reason != null) Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) {
            TroubleLines(reason, reasons.actions, inCard = true, showSays = !saysInstead)
        }
    }
}

/** Something didn't answer, and it can be another way in a moment. Everything else stays as it is, however often it's asked. */
private val Asking.canBeTriedAgain get() = when (this) {
    is Asking.NoAnswer, is Asking.CantRead -> true
    is Asking.NothingLeft -> list.any { it.why is WhyLeftOut.ModuleAway || it.why == WhyLeftOut.NotReady }
    Asking.Reading, is Asking.Ask, is Asking.Sign, is Asking.CantSign, Asking.Over, Asking.NotHere, is Asking.NotAllowed -> false
}

/** Only where a computer has said no or nothing. Never beside something that the person can say yes to: there stands only what was checked. */
private val Asking.canHaveReason get() = when (this) {
    is Asking.CantSign, is Asking.NoAnswer, is Asking.NotAllowed, is Asking.CantRead -> true
    Asking.Reading, is Asking.Ask, is Asking.Sign, is Asking.NothingLeft, Asking.Over, Asking.NotHere -> false
}

/** Which computers a choice means, so that the same words over other computers aren't taken for the same choice. */
private fun Question.covers(choice: Choice): String = when (choice) {
    Choice.Everywhere -> "all " + (choices.filterIsInstance<Choice.Only>().map { it.computer.key.text } + fleetTargets.map { it.paired?.key?.text ?: it.shortId } + silent.map { it.key.text }).joinToString()
    is Choice.These -> "these " + choice.computers.joinToString { it.key.text }
    is Choice.Only -> "only ${choice.computer.key.text}"
}

@Composable
private fun Yes(choice: Choice, words: ChoiceWords, question: Question, does: (OnPermissions) -> Unit) = MainButton(
    say(words.button), { does(OnPermissions.Confirm(question.id, (choice as? Choice.Only)?.computer?.key)) },
    look = if (question.change == Change.Revoke) ButtonLook.Danger else ButtonLook.Dark,
)

@Composable
private fun Yes(sheet: ToSign, button: Sentence, means: Means?, does: (OnPermissions) -> Unit) = MainButton(
    say(button), { does(OnPermissions.Sign(sheet.id)) }, if (sheet.state == SheetState.Signing) Press.UnderWay else Press.Yes, check = means,
)

/** What would be taken back, and what follows from it. */
@Composable
private fun ColumnScope.About(question: Question, words: QuestionWords, chosen: Int, alsoEnds: AlsoEnds?, chooses: (Int) -> Unit) {
    // The same texts as on the row that was pressed, in the person's language where all of them is known.
    val read = question.read
    Id(question.holder, question.needsId)
    Card {
        Paragraph(translated(read?.subject, question.subject.text), Letters.Title)
        question.heldBy?.let { Paragraph(own(it.text)) }
        // The computer's own sentence can say less than the rule about mail, which stands there in full.
        question.sentence?.takeIf { question.mail !is Mail.Rule }?.let {
            Paragraph(filed(read?.scope?.map { one -> one.lines }, null) ?: inPersonsWords(words.sentence, it.text))
        }
        for (one in words.mail) Paragraph(say(one))
    }
    Below(listOfNotNull(question.removalNote?.let { translated(read?.removalNote, it.text) }) + words.afterwards.map { say(it) })
    // Above the choices, so that it's in sight before the button on a small phone, too.
    if (alsoEnds?.question == question.id) OneInRoomOfAll(alsoEnds.choices.size, chosen) { EndsToo(alsoEnds.heading, alsoEnds.choices[it].ends) }
    if (words.choices.size > 1) words.choices.forEachIndexed { at, choice -> Option(say(choice.title), at == chosen, { chooses(at) }, choice.text?.let { say(it) }) }
}

/** The other permissions that end with what is chosen. They stand here only to be read: their computers do it by themselves. */
@Composable
private fun EndsToo(heading: Sentence, ends: List<AlsoEnding>) {
    if (ends.isEmpty()) return
    Points(
        say(heading),
        ends.map { one ->
            val lines = when (val words = one.words) {
                is AlsoEndingWords.Ours -> words.paragraphs.flatMap { it.lines }.map { say(it) }
                is AlsoEndingWords.AsWritten -> listOf(own(words.text))
            }
            Point(lines, one.places?.let { say(it) })
        },
    )
}

/** Everything that is signed, line by line, and nothing that the computer has only said about it. */
@Composable
private fun ColumnScope.About(sheet: ToSign, words: SheetWords) {
    Id(sheet.holder, sheet.needsId)
    for ((part, says) in sheet.parts.zip(words.parts)) Card {
        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            for (line in part.lines) {
                Paragraph(own(line.text), Letters.Second, Tone.Ink)
                for (rest in line.leavesOut) Paragraph(exact(rest), Letters.Code, Tone.Soft)
            }
            if (says.reach.isNotEmpty()) Paragraph(dotted(says.reach.map { say(it) }), Letters.Meta, Tone.Soft)
        }
    }
    if (sheet.leftOut.isNotEmpty()) NotNow(sheet.leftOut, words.leftOut)
    Below(words.afterwards.map { say(it) })
    val why = words.blocked ?: words.notSigned
    if (why != null) Wash(null) { Paragraph(say(why), tone = Tone.Ink) }
}

/** What isn't on the sheet although the person has pressed on it, each with its reason. */
@Composable
private fun NotNow(all: List<LeftOut>, words: List<LeftOutWords>) = Card {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        all.forEachIndexed { at, one -> Column {
            val says = words.getOrNull(at)
            Paragraph(inPersonsWords(says?.name, one.row.words.text), Letters.Second, Tone.Ink)
            says?.let { Paragraph(say(it.reason), Letters.Small, Tone.Amber) }
        } }
    }
}

@Composable
private fun translated(read: List<PermissionParagraph>?, written: String) = filed(read?.map { it.lines }, written) ?: own(written)

/** The core's translation of the computer's words, which it only has when these are names of actions. Otherwise the words as they are. */
@Composable
private fun inPersonsWords(translated: Sentence?, written: String) = translated?.let { say(it) } ?: own(written)

/** The id of the holder, where the name doesn't say who it is. */
@Composable
private fun Id(holder: HolderKey, isNeeded: Boolean) {
    val id = (if (isNeeded) holder.id else null) ?: return
    Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { Paragraph(exact(id), Letters.Code, Tone.Soft) }
}

@Composable
private fun Below(words: List<Words>) {
    if (words.isEmpty()) return
    Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp), Arrangement.spacedBy(6.dp)) { for (one in words) Paragraph(one) }
}
