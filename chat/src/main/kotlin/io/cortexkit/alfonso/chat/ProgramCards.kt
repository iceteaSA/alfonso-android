package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.features.ProgramsPage
import io.cortexkit.alfonso.bridge.programs.Bar
import io.cortexkit.alfonso.bridge.programs.Card
import io.cortexkit.alfonso.bridge.programs.CardId
import io.cortexkit.alfonso.bridge.programs.Explanation
import io.cortexkit.alfonso.bridge.programs.ExplanationPlace
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.ProblemButton
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say as sayCause
import io.cortexkit.alfonso.words.ProgramWords
import io.cortexkit.alfonso.words.R

/** Install status and actions for a refused message. We only read the status while the card is open, not when just its marker is visible. */
@Stable
class ChatPrograms(
    page: ProgramsPage?, val inSight: (CardId, Boolean) -> Unit, val lookAgain: () -> Unit, val opens: (ComputerKey, Program) -> Unit,
) {
    private var shown = page
    internal var cards by mutableStateOf(page?.cards.orEmpty().associate { it.id to it.card })
        private set
    internal var computers by mutableStateOf(page?.computers.orEmpty().toMap())
        private set

    fun shows(page: ProgramsPage?) {
        if (shown === page) return
        shown = page
        cards = page?.cards.orEmpty().associate { it.id to it.card }
        computers = page?.computers.orEmpty().toMap()
    }
}

internal class ProgramProblem(val title: Words, val words: Words?, val note: Words?, val button: ProblemButton?, val sendAgain: Boolean, val progress: Float?, val explanation: Explanation?)

@Composable
internal fun ChatPrograms.problem(card: Card): ProgramProblem {
    val line = card.line
    val words = ProgramWords(computers[line.computer])
    val heading = words.card(card)
    val button = if (card.couldNotBeRead) ProblemButton(say(R.string.try_again), ButtonLook.Dark, staysOpen = true, onPress = lookAgain)
        else line.button?.let { ProblemButton(say(words.open(it)), ButtonLook.Dark, staysOpen = true) { opens(line.computer, line.program) } }
    val unavailable = line.noInstall?.takeUnless { card.couldNotBeRead }?.let { say(words.noInstall(it, line.program)) }
    val explanation = line.explanation?.takeUnless { card.couldNotBeRead }
    val reason = if (explanation == null) words.cardReason(card)?.let { say(it) } else null
    val note = if (unavailable == null) reason else if (reason == null) unavailable else unavailable.below(reason)
    val progress = when (val bar = (line.says as? Says.Installing)?.bar?.takeUnless { card.couldNotBeRead }) {
        is Bar.Loading -> bar.total?.takeIf { it > 0 }?.let { (bar.received.toDouble() / it).toFloat() }
        Bar.Checking -> 1f
        Bar.Starting, null -> null
    }
    val title = if (explanation?.place == ExplanationPlace.Heading) sayCause(explanation.trouble.says) else say(heading.title)
    return ProgramProblem(title, heading.text?.let { say(it) }, note, button, card.sendAgain, progress, explanation)
}
