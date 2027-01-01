package io.cortexkit.alfonso.words

/** The moments in the history of answers, in the places that this app has for them. The sentences around them come from the core. */
object HistoryWords {
    /** "14:02", at the end of a row. The day stands above the rows. */
    fun time(at: Long, clock: Clock): Sentence = say(R.string.name_alone, Filling.Time(clock.time(at)))

    /** Beside "When": "24 December 2026, 13:47:09". */
    fun exactly(at: Long, clock: Clock): Sentence = say(R.string.name_alone, Filling.Time(clock.toTheSecond(at)))
}
