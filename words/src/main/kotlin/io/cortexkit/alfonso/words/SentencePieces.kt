package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm

/** Finds the Fonso's portrait by id without treating the id as display text. */
fun SharedSentence.namedFonso(): String? = pieces.firstNotNullOfOrNull { (it as? Piece.Name)?.takeIf { it.of == Of.Fonso }?.id }

/** The whole sentence with its times in the phone's form, and when one of them reads differently. A countdown can't stand in it. */
fun SharedSentence.timedSentence(clock: Clock, now: Long): Timed {
    val times = pieces.filterIsInstance<Piece.Time>().associateWith { it.words(clock, now, isAlone = pieces.size == 1) }
    return Timed(applicationSentence { times[it]?.words }, earliest(*times.values.map { it.changesAt }.toTypedArray()))
}

/** Preserve the language table's spaces and punctuation; format only its typed values. Without [moment] the times in it are left out. */
fun SharedSentence.applicationSentence(moment: (Piece) -> Sentence? = { null }): Sentence =
    say(R.string.name_alone, Filling.Pieces(pieces.mapNotNull { it.filling(moment) }))

/** The sentence with its times and countdowns as they are now, for a text that never changes afterwards, such as a notification. */
fun SharedSentence.asOf(clock: Clock, now: Long, steady: Long): Sentence = applicationSentence { piece ->
    when (piece) {
        is Piece.Time -> piece.words(clock, now, isAlone = pieces.size == 1).words
        is Piece.Countdown -> piece.words(steady).words
        else -> null
    }
}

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

/**
 * Times take the clock of the day; countdowns take the clock that keeps running while the phone sleeps.
 *
 * @param isAlone the sentence is nothing but this moment, as a heading above a list is. Only there a day can be "Today" or "Yesterday". Between other
 * words that would read "restored from Today", so there it's the date, with the year if that's another one.
 */
fun Piece.Time.words(clock: Clock, now: Long, isAlone: Boolean): Timed = when (form) {
    TimeForm.Moment -> clock.moment(at, now)
    TimeForm.Day -> if (isAlone) clock.dayName(at, now) else clock.date(at, now).let { Timed(say(R.string.name_alone, Filling.Time(it.text)), it.changesAt) }
    TimeForm.Clock -> say(R.string.name_alone, Filling.Time(clock.time(at))).always()
    TimeForm.Left -> countdownWords(at, now)
}

fun Piece.Countdown.words(now: Long): Timed = countdownWords(until, now)

private fun countdownWords(until: Long, now: Long): Timed =
    Spans.countdown(until, now, seconds = true) ?: say(R.string.countdown_seconds, number(0)).always()
