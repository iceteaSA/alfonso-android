// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InOutboxwordsHelp as FlatInOutboxwordsHelp
import io.cortexkit.alfonso.bridge.flat.InOutboxwordsHelpVariant as FlatInOutboxwordsHelpVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxwordsSays as FlatInOutboxwordsSays
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.outboxwords.Help as HelpOfOutboxwords
import io.cortexkit.alfonso.bridge.outboxwords.Says as SaysOfOutboxwords
import io.cortexkit.alfonso.bridge.outboxwords.Step as StepOfOutboxwords

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class OutboxwordsReader(private val all: DownReader) {
    private val inOutboxwordsSaysHelps = FlatInOutboxwordsHelp()
    private val inOutboxwordsSaysText = FlatInSentencesSentence()
    private val inOutboxwordsSaysTitle = FlatInSentencesSentence()

    fun inOutboxwordsSays(from: FlatInOutboxwordsSays): SaysOfOutboxwords = SaysOfOutboxwords(
        title = all.sentences.inSentencesSentence(from.title(inOutboxwordsSaysTitle)),
        text = from.text(inOutboxwordsSaysText)?.let { all.sentences.inSentencesSentence(it) },
        helps = from.helps(inOutboxwordsSaysHelps)?.let { inOutboxwordsHelp(it) },
        details = from.details(),
    )

    fun inOutboxwordsHelp(from: FlatInOutboxwordsHelp): HelpOfOutboxwords = when (val variant = from.variant()) {
        FlatInOutboxwordsHelpVariant.Step -> HelpOfOutboxwords.Step(step = inOutboxwordsStep(from.step()))
        FlatInOutboxwordsHelpVariant.Models -> HelpOfOutboxwords.Models
        FlatInOutboxwordsHelpVariant.InstallProgram -> HelpOfOutboxwords.InstallProgram(program = from.program())
        FlatInOutboxwordsHelpVariant.SwitchProgramOn -> HelpOfOutboxwords.SwitchProgramOn(program = from.program())
        FlatInOutboxwordsHelpVariant.ChooseFolder -> HelpOfOutboxwords.ChooseFolder(path = from.path())
        FlatInOutboxwordsHelpVariant.AllowProjectFiles -> HelpOfOutboxwords.AllowProjectFiles
        else -> throw BadBytes("HelpOfOutboxwords $variant")
    }

    fun inOutboxwordsStep(number: Int): StepOfOutboxwords = StepOfOutboxwords.entries[number]
}
