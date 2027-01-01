package io.cortexkit.alfonso.step

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.graphics.toArgb
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.written.BringsLines
import io.cortexkit.alfonso.written.LinesInCard
import io.cortexkit.alfonso.written.SourceLine
import io.cortexkit.alfonso.written.SourceLines
import io.cortexkit.alfonso.written.Spot
import io.cortexkit.alfonso.written.Tint
import io.cortexkit.alfonso.written.WordsOnPage
import io.cortexkit.alfonso.written.areReady
import io.cortexkit.alfonso.written.rememberLetters
import io.cortexkit.alfonso.written.rememberLinesInCard
import io.cortexkit.alfonso.written.rememberWordsOnPage
import java.util.concurrent.atomic.AtomicInteger

/** Lines of code with the words above and between them, ready to be put on the page. */
@Stable
internal class CodeOnPage(val its: LinesInCard, val on: WordsOnPage, val code: Code)

internal fun Code.asLines() = SourceLines().also { it.put(lines.mapIndexed { at, line -> at + 1L to SourceLine(line.text) }) }

@Composable
internal fun rememberCode(about: String, code: Code, source: SourceLines = remember(code) { code.asLines() }): CodeOnPage {
    val color = colors.amber.copy(alpha = 0.25f).toArgb()
    val tints = remember(code, color) {
        code.lines.flatMapIndexed { at, line -> line.marks.map { (from, until) -> Tint("found", Spot(at + 1L, 0, from.toInt()), Spot(at + 1L, 0, until.toInt()), color) } }
    }
    val its = rememberLinesInCard(about, source)
    BringsLines(its, 1L..code.lines.size) {}
    val on = rememberWordsOnPage(tints = tints)
    return remember(its, on, code) { CodeOnPage(its, on, code) }
}

/**
 * Lines of code on a page that can have hundreds of such parts. Holding all of them ready would cost the first showing more than everything else on the page, so
 * each is made ready shortly before the page's list comes to it.
 */
@Stable
internal class ComingCode(val about: String, val code: Code) {
    /** Which pieces of the page its lines are. */
    var pieces: IntRange = IntRange.EMPTY
    val source by lazy(LazyThreadSafetyMode.NONE) { code.asLines() }

    /** The list is near it, or was. Somebody can have moved the lines sideways or marked some of them, so it stays ready. */
    var isNear by mutableStateOf(false)
    var made: CodeOnPage? by mutableStateOf(null)

    companion object {
        /** For the tests: so many were made ready. Work is counted there and never timed. */
        val counted = AtomicInteger()
    }
}

/** Makes ready those that the page is near to. Once for the whole page, beside its list. */
@Composable
internal fun BringsCodes(codes: List<ComingCode>, page: PageState) {
    if (codes.isEmpty()) return
    val letters = rememberLetters()
    // The page waits a moment for what is seen first, so that it doesn't begin with empty cards.
    remember(codes) {
        val first = Snapshot.withoutReadObservation { page.first }
        codes.also { all -> for (one in all) if (one.pieces.first <= first + A_SCREEN && one.pieces.last >= first) one.isNear = true }
    }
    LaunchedEffect(codes, page, letters) {
        snapshotFlow { page.first }.collect { first ->
            for (one in codes) if (!one.isNear && one.pieces.first <= first + AHEAD && one.pieces.last >= first - A_SCREEN) {
                // Measured on another thread before anybody waits for it.
                one.source.areReady(1L..minOf(FIRST_LINES, one.code.lines.size.toLong()), letters)
                one.isNear = true
            }
        }
    }
    for (one in codes) if (one.isNear) key(one.about) {
        val made = rememberCode(one.about, one.code, one.source)
        remember(one) { ComingCode.counted.incrementAndGet() }
        SideEffect { one.made = made }
    }
}

/** The place of the uppermost piece in sight. */
private val PageState.first: Int get() = inSight(0..Int.MAX_VALUE)?.first ?: 0

/** As many pieces as a phone shows at once when each is a line of code. */
private const val A_SCREEN = 45

/** So many pieces further down everything is made ready: more than a fling gets past while another thread measures a screen of lines. */
private const val AHEAD = 150
private const val FIRST_LINES = 60L

/** One line of it, as a piece of the page. */
@Composable
internal fun ComingLine(of: ComingCode, number: Long, isFirst: Boolean, isLast: Boolean, onTap: (() -> Unit)?) {
    val made = of.made
    if (made != null) return CodeLineOf(made, number, isFirst, isLast, onTap = onTap)
    // The page has leapt to a place that nobody has come near to. For this one frame the line helps itself.
    LaunchedEffect(of) { of.isNear = true }
    CodeLineOf(rememberCode(of.about, of.code, of.source), number, isFirst, isLast, onTap = onTap)
}
