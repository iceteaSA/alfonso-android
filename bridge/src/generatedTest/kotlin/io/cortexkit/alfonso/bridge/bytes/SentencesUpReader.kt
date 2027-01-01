// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InSentencesPiece as FlatInSentencesPiece
import io.cortexkit.alfonso.bridge.flat.InSentencesPieceVariant as FlatInSentencesPieceVariant
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.sentences.Language as LanguageOfSentences
import io.cortexkit.alfonso.bridge.sentences.Of as OfOfSentences
import io.cortexkit.alfonso.bridge.sentences.Piece as PieceOfSentences
import io.cortexkit.alfonso.bridge.sentences.Sentence as SentenceOfSentences
import io.cortexkit.alfonso.bridge.sentences.TimeForm as TimeFormOfSentences

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class SentencesUpReader(private val all: UpReader) {
    private val inSentencesSentencePieces = FlatInSentencesPiece()

    fun inSentencesSentence(from: FlatInSentencesSentence): SentenceOfSentences = SentenceOfSentences(
        language = inSentencesLanguage(from.language()),
        pieces = list(from.piecesLength()) { inSentencesPiece(from.pieces(inSentencesSentencePieces, it)) },
    )

    fun inSentencesLanguage(number: Int): LanguageOfSentences = LanguageOfSentences.entries[number]

    fun inSentencesPiece(from: FlatInSentencesPiece): PieceOfSentences = when (val variant = from.variant()) {
        FlatInSentencesPieceVariant.Words -> PieceOfSentences.Words(text = from.text())
        FlatInSentencesPieceVariant.Name -> PieceOfSentences.Name(text = from.text(), of = inSentencesOf(from.of()), id = from.id())
        FlatInSentencesPieceVariant.Quote -> PieceOfSentences.Quote(text = from.text(), from = from.from())
        FlatInSentencesPieceVariant.Count -> PieceOfSentences.Count(number = from.number())
        FlatInSentencesPieceVariant.Size -> PieceOfSentences.Size(bytes = from.bytes())
        FlatInSentencesPieceVariant.Money -> PieceOfSentences.Money(nanos = from.nanos(), currency = from.currency())
        FlatInSentencesPieceVariant.Time -> PieceOfSentences.Time(at = from.at(), form = inSentencesTimeForm(from.form()))
        FlatInSentencesPieceVariant.Countdown -> PieceOfSentences.Countdown(until = from.until())
        FlatInSentencesPieceVariant.Duration -> PieceOfSentences.Duration(millis = from.millis())
        else -> throw BadBytes("PieceOfSentences $variant")
    }

    fun inSentencesOf(number: Int): OfOfSentences = OfOfSentences.entries[number]

    fun inSentencesTimeForm(number: Int): TimeFormOfSentences = TimeFormOfSentences.entries[number]
}
