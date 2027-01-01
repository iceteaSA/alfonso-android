// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.cardwords.Choice as ChoiceOfCardwords
import io.cortexkit.alfonso.bridge.cardwords.Paragraph as ParagraphOfCardwords
import io.cortexkit.alfonso.bridge.flat.InCardwordsChoice as FlatInCardwordsChoice
import io.cortexkit.alfonso.bridge.flat.InCardwordsParagraph as FlatInCardwordsParagraph
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CardwordsReader(private val all: DownReader) {
    private val inCardwordsParagraphLines = FlatInSentencesSentence()

    fun inCardwordsChoice(from: FlatInCardwordsChoice): ChoiceOfCardwords = ChoiceOfCardwords(
        id = from.id(),
        folder = from.folder(),
    )

    fun inCardwordsParagraph(from: FlatInCardwordsParagraph): ParagraphOfCardwords = ParagraphOfCardwords(
        lines = list(from.linesLength()) { all.sentences.inSentencesSentence(from.lines(inCardwordsParagraphLines, it)) },
    )
}
