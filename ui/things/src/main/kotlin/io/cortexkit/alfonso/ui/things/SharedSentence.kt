package io.cortexkit.alfonso.ui.things

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timedAll
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.applicationSentence
import io.cortexkit.alfonso.words.words

/** Puts the shared sentence together while each kind of moment refreshes from its own clock. */
@Composable
fun say(sentence: Sentence): Words {
    val (left, at) = remember(sentence) {
        sentence.pieces.filterIsInstance<Piece.Countdown>().distinct() to sentence.pieces.filterIsInstance<Piece.Time>().distinct()
    }
    if (left.isEmpty() && at.isEmpty()) return say(remember(sentence) { sentence.applicationSentence() })
    val clock = clock()
    val steady = if (left.isEmpty()) emptyList() else timedAll(isSteady = true) { now -> left.map { it.words(now) } }
    val wall = if (at.isEmpty()) emptyList() else timedAll { now -> at.map { it.words(clock, now) } }
    return say(remember(sentence, steady, wall) {
        val moments: Map<Piece, Timed> = (left.zip(steady) + at.zip(wall)).toMap()
        sentence.applicationSentence { moments[it]?.words }
    })
}
