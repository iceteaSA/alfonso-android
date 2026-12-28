// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InSentencesPiece as FlatInSentencesPiece
import io.cortexkit.alfonso.bridge.flat.InSentencesPieceVariant as FlatInSentencesPieceVariant
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.sentences.Piece as PieceOfSentences
import io.cortexkit.alfonso.bridge.sentences.Sentence as SentenceOfSentences

/** Each function puts one value into the buffer and returns its place there. */
internal class SentencesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inSentencesSentence(from: SentenceOfSentences): Int {
        val pieces = places(from.pieces) { inSentencesPiece(it) }
        FlatInSentencesSentence.startInSentencesSentence(to)
        FlatInSentencesSentence.addLanguage(to, from.language.ordinal)
        FlatInSentencesSentence.addPieces(to, pieces)
        return FlatInSentencesSentence.endInSentencesSentence(to)
    }

    fun inSentencesPiece(from: PieceOfSentences): Int = when (from) {
        is PieceOfSentences.Words -> {
            val text = text(from.text)
            FlatInSentencesPiece.startInSentencesPiece(to)
            FlatInSentencesPiece.addVariant(to, FlatInSentencesPieceVariant.Words)
            FlatInSentencesPiece.addText(to, text)
            FlatInSentencesPiece.endInSentencesPiece(to)
        }
        is PieceOfSentences.Name -> {
            val text = text(from.text)
            val id = from.id?.let { text(it) } ?: 0
            FlatInSentencesPiece.startInSentencesPiece(to)
            FlatInSentencesPiece.addVariant(to, FlatInSentencesPieceVariant.Name)
            FlatInSentencesPiece.addText(to, text)
            FlatInSentencesPiece.addOf(to, from.of.ordinal)
            FlatInSentencesPiece.addId(to, id)
            FlatInSentencesPiece.endInSentencesPiece(to)
        }
        is PieceOfSentences.Quote -> {
            val text = text(from.text)
            val itsFrom = from.from?.let { text(it) } ?: 0
            FlatInSentencesPiece.startInSentencesPiece(to)
            FlatInSentencesPiece.addVariant(to, FlatInSentencesPieceVariant.Quote)
            FlatInSentencesPiece.addText(to, text)
            FlatInSentencesPiece.addFrom(to, itsFrom)
            FlatInSentencesPiece.endInSentencesPiece(to)
        }
        is PieceOfSentences.Count -> {
            FlatInSentencesPiece.startInSentencesPiece(to)
            FlatInSentencesPiece.addVariant(to, FlatInSentencesPieceVariant.Count)
            FlatInSentencesPiece.addNumber(to, from.number)
            FlatInSentencesPiece.endInSentencesPiece(to)
        }
        is PieceOfSentences.Size -> {
            FlatInSentencesPiece.startInSentencesPiece(to)
            FlatInSentencesPiece.addVariant(to, FlatInSentencesPieceVariant.Size)
            FlatInSentencesPiece.addBytes(to, from.bytes)
            FlatInSentencesPiece.endInSentencesPiece(to)
        }
        is PieceOfSentences.Money -> {
            val currency = text(from.currency)
            FlatInSentencesPiece.startInSentencesPiece(to)
            FlatInSentencesPiece.addVariant(to, FlatInSentencesPieceVariant.Money)
            FlatInSentencesPiece.addNanos(to, from.nanos)
            FlatInSentencesPiece.addCurrency(to, currency)
            FlatInSentencesPiece.endInSentencesPiece(to)
        }
        is PieceOfSentences.Time -> {
            FlatInSentencesPiece.startInSentencesPiece(to)
            FlatInSentencesPiece.addVariant(to, FlatInSentencesPieceVariant.Time)
            FlatInSentencesPiece.addAt(to, from.at)
            FlatInSentencesPiece.addForm(to, from.form.ordinal)
            FlatInSentencesPiece.endInSentencesPiece(to)
        }
        is PieceOfSentences.Countdown -> {
            FlatInSentencesPiece.startInSentencesPiece(to)
            FlatInSentencesPiece.addVariant(to, FlatInSentencesPieceVariant.Countdown)
            FlatInSentencesPiece.addUntil(to, from.until)
            FlatInSentencesPiece.endInSentencesPiece(to)
        }
        is PieceOfSentences.Duration -> {
            FlatInSentencesPiece.startInSentencesPiece(to)
            FlatInSentencesPiece.addVariant(to, FlatInSentencesPieceVariant.Duration)
            FlatInSentencesPiece.addMillis(to, from.millis)
            FlatInSentencesPiece.endInSentencesPiece(to)
        }
    }
}
