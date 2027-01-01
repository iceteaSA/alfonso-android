// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.cardwords.Choice as ChoiceOfCardwords
import io.cortexkit.alfonso.bridge.cardwords.Paragraph as ParagraphOfCardwords
import io.cortexkit.alfonso.bridge.flat.InCardwordsChoice as FlatInCardwordsChoice
import io.cortexkit.alfonso.bridge.flat.InCardwordsParagraph as FlatInCardwordsParagraph

/** Each function puts one value into the buffer and returns its place there. */
internal class CardwordsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inCardwordsChoice(from: ChoiceOfCardwords): Int {
        val id = text(from.id)
        val folder = text(from.folder)
        FlatInCardwordsChoice.startInCardwordsChoice(to)
        FlatInCardwordsChoice.addId(to, id)
        FlatInCardwordsChoice.addFolder(to, folder)
        return FlatInCardwordsChoice.endInCardwordsChoice(to)
    }

    fun inCardwordsParagraph(from: ParagraphOfCardwords): Int {
        val lines = places(from.lines) { all.sentences.inSentencesSentence(it) }
        FlatInCardwordsParagraph.startInCardwordsParagraph(to)
        FlatInCardwordsParagraph.addLines(to, lines)
        return FlatInCardwordsParagraph.endInCardwordsParagraph(to)
    }
}
