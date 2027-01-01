// Made by rust/phone-mirror from rust/phone-core/src/chatting/behind/mod.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.chat.Finding
import io.cortexkit.alfonso.bridge.chat.Hit
import io.cortexkit.alfonso.bridge.chat.Step
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.bridge.shells.StepLines

/** What the person does on the page of a step. */
sealed interface OnStep {
    /** The arrow to the next call. */
    data object Next : OnStep

    /** The arrow to the call before this one. */
    data object Before : OnStep

    /** "Try again". */
    data object Again : OnStep

    /**
     * The screen needs these lines of a text. **Asking for a text that the page doesn't have any more does nothing:**
     * the page has said by then what stands in its place.
     */
    data class Lines(
        /** The text, by [Text.number][io.cortexkit.alfonso.bridge.shells.Text.number]. */
        val text: Long,
        /** Which ones. */
        val from: RowsFrom,
    ) : OnStep

    /**
     * Whether the end of the output is on the screen. While it is, the newest lines of a running command come by
     * themselves. A page begins with them, so it's only to be said when the person scrolls away from there and when
     * they come back.
     */
    data class Follows(val on: Boolean) : OnStep

    /** "Copy". The text comes in [StepNews.copied]. */
    data class Copy(val number: Long) : OnStep

    /** "Share". The file comes in [StepNews.file]. */
    data class Share(val number: Long) : OnStep
}

/**
 * What the person does in the search.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnSearch {
    /** The field says something else now. To be said with each letter: when the question goes out is decided here. */
    data class Types(val text: String) : OnSearch {
        override fun toString() = "Types(..)"
    }

    /** "More results". */
    data object More : OnSearch

    /** "Try again". */
    data object Again : OnSearch

    /**
     * A tap on the hit with this [Hit.message][io.cortexkit.alfonso.bridge.chat.Hit.message]. The chat is shown at the
     * message, on [View.Chat], and the search stays under it: [Kind.Show] with [View.Search] brings it back as it was.
     */
    data class GoTo(val text: String) : OnSearch {
        override fun toString() = "GoTo(..)"
    }
}

/**
 * The content of [View.Step].
 *
 * Everything in it is always there as a whole, except [StepNews.lines], which has only those that are new, and
 * [StepNews.copied], which comes once.
 */
data class StepNews(
    /** Each input on this page gives it back. */
    val number: Long,
    /**
     * The first batch of the page, and the first one after the screen has lost it. The screen has no line of any text
     * then.
     */
    val isWhole: Boolean,
    /**
     * The step. Its long texts are never in it, only how many lines each has. A text keeps its
     * [Text.number][io.cortexkit.alfonso.bridge.shells.Text.number] as long as its lines do. **With another number all
     * lines of before are gone,** and the first ones that are needed stand in [StepNews.lines] already.
     */
    val step: Step,
    /**
     * How the pictures that the call has returned look now, in the order of
     * [Step.pictures][io.cortexkit.alfonso.bridge.chat.Step.pictures]. It's empty until they were asked for.
     * [PictureShows.opens] is what a tap opens, as an [OpenDocument.Named].
     */
    val pictures: List<PictureShows>,
    /**
     * How the Fonsos look that the page of the tool's maker shows
     * ([Step.fonsos][io.cortexkit.alfonso.bridge.chat.Step.fonsos]), all of them.
     */
    val faces: List<Pair<FonsoId, Face>>,
    /** Lines that are new, or that go on now. Each takes the place of the one with the same number. */
    val lines: List<TextLines>,
    /** What the person copies, for the clipboard. */
    val copied: Copied?,
    /**
     * The file with a whole text, for another app, since one was last asked for. An output that is still being printed
     * is in it as far as it was held then.
     */
    val file: CopyIs,
)

/** Some lines of one text of a step. */
data class TextLines(
    /** The text. */
    val text: Long,
    /** The lines. */
    val lines: StepLines,
)

/** The content of [View.Search]. */
data class SearchNews(
    /** Each input on this page gives it back. */
    val number: Long,
    /** The hits take the place of all that the screen has. Otherwise they come below those. */
    val isWhole: Boolean,
    /** How the search stands. */
    val state: Finding,
    /** The hits, or those that are new. */
    val hits: List<Hit>,
    /** "More results" can stand there. */
    val hasMore: Boolean,
    /** What to say when some older messages couldn't be searched. */
    val gap: SearchGapWords?,
)

/** A quiet note about what the search couldn't reach, never a retry prompt. */
sealed interface SearchGapWords {
    /** The shared catalog has a sentence for the service's reason. */
    data class Explained(val sentence: io.cortexkit.alfonso.bridge.sentences.Sentence) : SearchGapWords

    /** Only the service has words for the reason. */
    data class Quoted(val quoted: io.cortexkit.alfonso.bridge.causes.Quoted) : SearchGapWords

    /** The service didn't give a readable reason. */
    data object Unexplained : SearchGapWords
}
