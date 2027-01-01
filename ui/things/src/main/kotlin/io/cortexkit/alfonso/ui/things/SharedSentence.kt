package io.cortexkit.alfonso.ui.things

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.res.stringResource
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.spokenIn
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.ui.timedAll
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.applicationSentence
import io.cortexkit.alfonso.words.words

/** Draw a service's paragraphs where its original text used to stand. */
@Composable
fun filed(read: List<List<Sentence>>?, written: String?, englishFallback: Boolean = true, excerpt: Boolean = false): Words? {
    if (read == null) {
        val text = written ?: return null
        val marksEnglish = englishFallback && stringResource(R.string.app_language) != "en"
        return own(text).let { if (marksEnglish) it.spokenIn("en") else it }
    }
    val paragraphs = if (excerpt) read.take(1) else read
    return paragraphs.mapNotNull { lines -> lines.takeIf { it.isNotEmpty() }?.let { together(it.map { sentence -> say(sentence) }) } }
        .reduceOrNull { before, after -> before.below(after) }
}

/**
 * Puts the shared sentence together while each kind of moment refreshes from its own clock. A language that lacks a sentence has the English one, and
 * then TalkBack reads it with an English voice.
 */
@Composable
fun say(sentence: Sentence, inSentence: (io.cortexkit.alfonso.words.Sentence) -> io.cortexkit.alfonso.words.Sentence = { it }): Words {
    val words = written(sentence, inSentence)
    val tag = sentence.language.tag
    return if (tag == stringResource(R.string.app_language)) words else words.spokenIn(tag)
}

private val Language.tag get() = when (this) {
    Language.English -> "en"
    Language.Turkish -> "tr"
    Language.Spanish -> "es"
    Language.German -> "de"
    Language.French -> "fr"
    Language.SimplifiedChinese -> "zh-Hans"
}

@Composable
private fun written(sentence: Sentence, inSentence: (io.cortexkit.alfonso.words.Sentence) -> io.cortexkit.alfonso.words.Sentence): Words {
    val (left, at) = remember(sentence) {
        sentence.pieces.filterIsInstance<Piece.Countdown>().distinct() to sentence.pieces.filterIsInstance<Piece.Time>().distinct()
    }
    if (left.isEmpty() && at.isEmpty()) return say(inSentence(remember(sentence) { sentence.applicationSentence() }))
    val clock = clock()
    val steady = if (left.isEmpty()) emptyList() else timedAll(isSteady = true) { now -> left.map { it.words(now) } }
    val wall = if (at.isEmpty()) emptyList() else timedAll { now -> at.map { it.words(clock, now, isAlone = sentence.pieces.size == 1) } }
    return say(inSentence(remember(sentence, steady, wall) {
        val moments: Map<Piece, Timed> = (left.zip(steady) + at.zip(wall)).toMap()
        sentence.applicationSentence { moments[it]?.words }
    }))
}
