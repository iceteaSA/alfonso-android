package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm

/** Finds the Fonso's portrait by id without treating the id as display text. */
fun SharedSentence.namedFonso(): String? = pieces.firstNotNullOfOrNull { (it as? Piece.Name)?.takeIf { it.of == Of.Fonso }?.id }

/** Preserve the language table's spaces and punctuation; format only its typed values. */
fun SharedSentence.applicationSentence(moment: (Piece) -> Sentence? = { null }): Sentence =
    say(R.string.name_alone, Filling.Pieces(pieces.mapNotNull { it.filling(moment) }))

private fun Piece.filling(moment: (Piece) -> Sentence?): Filling? = when (this) {
    is Piece.Words -> Filling.Exact(text)
    is Piece.Name -> text.isolatedOr { if (of == Of.Address) Filling.Plain(it) else Filling.Name(it) }
    is Piece.Quote -> text.isolatedOr { Filling.Quoted(it) }
    is Piece.Count -> Filling.LocalNumber(number.toULong())
    is Piece.Size -> sized(bytes.toULong().coerceAtMost(Long.MAX_VALUE.toULong()).toLong())
    is Piece.Money -> Filling.Words(sentenceMoney(nanos.toULong(), currency))
    is Piece.Duration -> Filling.Words(Spans.length(millis))
    is Piece.Time, is Piece.Countdown -> moment(this)?.let(Filling::Words)
}

private inline fun String.isolatedOr(write: (String) -> Filling): Filling =
    if (startsWith('\u2068') && endsWith('\u2069')) Filling.Exact(this) else write(this)

/** Times take the clock of the day; countdowns take the clock that keeps running while the phone sleeps. */
fun Piece.Time.words(clock: Clock, now: Long): Timed = when (form) {
    TimeForm.Moment -> clock.moment(at, now)
    TimeForm.Day -> clock.dayName(at, now)
    TimeForm.Left -> countdownWords(at, now)
}

fun Piece.Countdown.words(now: Long): Timed = countdownWords(until, now)

private fun countdownWords(until: Long, now: Long): Timed =
    Spans.countdown(until, now, seconds = true) ?: say(R.string.countdown_seconds, number(0)).always()
