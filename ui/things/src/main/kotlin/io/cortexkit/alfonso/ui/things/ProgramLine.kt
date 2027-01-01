package io.cortexkit.alfonso.ui.things

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.programs.Line
import io.cortexkit.alfonso.bridge.programs.ExplanationPlace
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.Line as WordsLine
import io.cortexkit.alfonso.words.ProgramWords

/**
 * A program that a model needs and that isn't ready on its computer: the same line as below a sign-in, with the button that
 * opens the program's sheet. It keeps no state of its own, so a form can put it where its model row stands and put the ordinary
 * model row back in the same place once the program is ready.
 */
@Composable
fun ProgramModelLine(line: Line, computer: ComputerName?, opens: (ComputerKey, Program) -> Unit) {
    val words = ProgramWords(computer)
    // The computer's own words about a trouble stand quietly below our sentence; when the phone can't install it, why stands above them.
    val explanation = line.explanation
    val reason: Words? = when (explanation?.place) {
        ExplanationPlace.Reason -> troubleBrief(explanation.trouble)
        ExplanationPlace.Heading -> null
        ExplanationPlace.Advice, null -> when (val reason = words.lineReason(line)) {
            is WordsLine.Own -> if (explanation == null) own(reason.text) else null
            is WordsLine.Ours -> say(reason.sentence)
            null -> null
        }
    }
    val noInstall = if (line.button == null) line.noInstall?.let { say(words.noInstall(it, line.program)) } else null
    val title = if (explanation?.place == ExplanationPlace.Heading) troubleBrief(explanation.trouble) else say(words.line(line))
    val button = line.button
    if (button != null) {
        ActionRow(
            title = title,
            action = Action.Button(say(words.open(button)), onPress = { opens(line.computer, line.program) }),
            note = reason, noteTone = Tone.Soft, third = noInstall,
        )
    } else {
        Row(
            title = title, second = noInstall, note = reason, noteTone = Tone.Soft,
            start = Start.AWheel.takeIf { line.says is Says.Installing || line.says is Says.Asked || (line.says as? Says.SwitchedOff)?.progress != null },
        )
    }
}
