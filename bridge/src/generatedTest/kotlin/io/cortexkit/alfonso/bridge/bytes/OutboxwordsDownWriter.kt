// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InOutboxwordsHelp as FlatInOutboxwordsHelp
import io.cortexkit.alfonso.bridge.flat.InOutboxwordsHelpVariant as FlatInOutboxwordsHelpVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxwordsSays as FlatInOutboxwordsSays
import io.cortexkit.alfonso.bridge.outboxwords.Help as HelpOfOutboxwords
import io.cortexkit.alfonso.bridge.outboxwords.Says as SaysOfOutboxwords

/** Each function puts one value into the buffer and returns its place there. */
internal class OutboxwordsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inOutboxwordsSays(from: SaysOfOutboxwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val text = from.text?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val helps = from.helps?.let { inOutboxwordsHelp(it) } ?: 0
        val details = from.details?.let { text(it) } ?: 0
        FlatInOutboxwordsSays.startInOutboxwordsSays(to)
        FlatInOutboxwordsSays.addTitle(to, title)
        FlatInOutboxwordsSays.addText(to, text)
        FlatInOutboxwordsSays.addHelps(to, helps)
        FlatInOutboxwordsSays.addDetails(to, details)
        return FlatInOutboxwordsSays.endInOutboxwordsSays(to)
    }

    fun inOutboxwordsHelp(from: HelpOfOutboxwords): Int = when (from) {
        is HelpOfOutboxwords.Step -> {
            FlatInOutboxwordsHelp.startInOutboxwordsHelp(to)
            FlatInOutboxwordsHelp.addVariant(to, FlatInOutboxwordsHelpVariant.Step)
            FlatInOutboxwordsHelp.addStep(to, from.step.ordinal)
            FlatInOutboxwordsHelp.endInOutboxwordsHelp(to)
        }
        HelpOfOutboxwords.Models -> {
            FlatInOutboxwordsHelp.startInOutboxwordsHelp(to)
            FlatInOutboxwordsHelp.addVariant(to, FlatInOutboxwordsHelpVariant.Models)
            FlatInOutboxwordsHelp.endInOutboxwordsHelp(to)
        }
        is HelpOfOutboxwords.InstallProgram -> {
            val program = text(from.program)
            FlatInOutboxwordsHelp.startInOutboxwordsHelp(to)
            FlatInOutboxwordsHelp.addVariant(to, FlatInOutboxwordsHelpVariant.InstallProgram)
            FlatInOutboxwordsHelp.addProgram(to, program)
            FlatInOutboxwordsHelp.endInOutboxwordsHelp(to)
        }
        is HelpOfOutboxwords.SwitchProgramOn -> {
            val program = text(from.program)
            FlatInOutboxwordsHelp.startInOutboxwordsHelp(to)
            FlatInOutboxwordsHelp.addVariant(to, FlatInOutboxwordsHelpVariant.SwitchProgramOn)
            FlatInOutboxwordsHelp.addProgram(to, program)
            FlatInOutboxwordsHelp.endInOutboxwordsHelp(to)
        }
        is HelpOfOutboxwords.ChooseFolder -> {
            val path = from.path?.let { text(it) } ?: 0
            FlatInOutboxwordsHelp.startInOutboxwordsHelp(to)
            FlatInOutboxwordsHelp.addVariant(to, FlatInOutboxwordsHelpVariant.ChooseFolder)
            FlatInOutboxwordsHelp.addPath(to, path)
            FlatInOutboxwordsHelp.endInOutboxwordsHelp(to)
        }
        HelpOfOutboxwords.AllowProjectFiles -> {
            FlatInOutboxwordsHelp.startInOutboxwordsHelp(to)
            FlatInOutboxwordsHelp.addVariant(to, FlatInOutboxwordsHelpVariant.AllowProjectFiles)
            FlatInOutboxwordsHelp.endInOutboxwordsHelp(to)
        }
    }
}
