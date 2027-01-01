package io.cortexkit.alfonso.written

import android.content.ClipData
import android.content.Context
import android.graphics.Bitmap
import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.SnapshotMutationPolicy
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.referentialEqualityPolicy
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameMillis
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import io.cortexkit.alfonso.bridge.chat.Fresh
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.diagram.Diagrams
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Faces
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.faces
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.asExecutor
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException
import kotlin.math.abs

/** The pictures of the Fonsos that can be named among the words, by their ids. As long as nothing is new, it has to be the same object. */
fun interface PeopleOf {
    fun face(id: String): FaceOf?

    companion object {
        /** The page knows nobody. Names stand there without a picture. */
        val Nobody = PeopleOf { null }
    }
}

/** The app has one for all pages. Its library is only loaded when there's a diagram. */
private object OfTheApp {
    val diagrams by lazy { Diagrams() }
}

/** A test puts others here. */
internal val LocalDiagrams = compositionLocalOf<() -> Diagrams?> { { OfTheApp.diagrams } }

/** Those of the app, for whoever measures texts away from the main thread, see [Laid.of]. Asking for them loads their library. */
val diagrams: () -> Diagrams?
    @Composable @ReadOnlyComposable get() = LocalDiagrams.current

/**
 * What a page remembers about one text of it: how far wide things have been moved, what is marked, what was copied just now, and which words are new. It goes
 * when the page is closed. [rememberWordsOnPage] makes one.
 *
 * All of it is read while drawing. So something that changes draws the blocks in which it's seen, and neither composes nor measures.
 */
@Stable
class WordsOnPage internal constructor() : Around {
    override var opens: OpensWhat by mutableStateOf(OpensWhat.WebOnly)
        internal set
    internal var people: PeopleOf by mutableStateOf(PeopleOf.Nobody)
    internal var faces: Faces? by mutableStateOf(null)
    internal var bar = MarkBar()
    override var tints: List<Tint> by mutableStateOf(emptyList())
        internal set
    internal var onTint: (key: Any) -> Unit = {}

    internal fun tintAt(block: Long, at: Found.Words): Tint? {
        val spot = Spot(block, at.text, at.letter)
        return tints.lastOrNull { spot >= it.from && spot <= it.to }
    }

    /** What the person has marked in this text. */
    override val marking = Marking()

    /** The handles and the bar of the marking. */
    internal var hands: MarkingOnScreen? = null

    /** Counts the changes of the marking, which is no state of Compose. */
    private var marks by mutableIntStateOf(0)

    internal fun marksChanged() {
        marks++
    }

    /** Whoever draws calls this, and is drawn again when something else is marked. */
    internal fun seesMarks(): Int = marks

    private var peopleBefore: PeopleOf? = null
    private val pictures = HashMap<String, State<ImageBitmap?>?>()

    override fun face(id: String): Bitmap? {
        val people = people
        val faces = faces
        if (peopleBefore !== people) {
            pictures.clear()
            peopleBefore = people
        }
        return pictures.getOrPut(id) { people.face(id)?.file?.let { faces?.picture(it) } }?.value?.asAndroidBitmap()
    }

    override fun color(id: String): Int? = people.face(id)?.color

    // New words

    internal var fresh: Fresh? by mutableStateOf(null)

    /** The moment of the last frame, as long as something is coming in. */
    private var time by mutableLongStateOf(0L)

    internal suspend fun comesIn(fresh: Fresh) {
        do {
            val now = withFrameMillis { it }
            time = now
        } while (Fading.strength(fresh.since, now) < 1f)
    }

    /** From which letter of this block on the words are new. Only a block that has some asks for the time, so no other one is drawn again. */
    internal fun freshIn(number: Long): Int {
        val fresh = fresh ?: return Int.MAX_VALUE
        val block = laid?.let { its -> its.blocks.getOrNull(its.placeOf(number)) } ?: return Int.MAX_VALUE
        return if (block.starts + block.length <= fresh.from) Int.MAX_VALUE else maxOf(0L, fresh.from - block.starts).toInt()
    }

    internal fun strength(): Float = fresh?.let { Fading.strength(it.since, time) } ?: 1f

    // Sideways

    private val sideways = mutableStateMapOf<Pair<Long, Int>, Float>()

    override fun sideways(block: Long, box: Int): Int? = sideways[block to box]?.toInt()
    internal val isMovedSideways: Boolean get() = sideways.isNotEmpty()

    /** Moves the content of a box after the finger. @return how much of it was possible. */
    internal fun moves(block: Long, box: Int, drawn: Drawn, by: Float): Float {
        val most = drawn.boxes.getOrNull(box)?.most ?: return 0f
        if (most == 0) return 0f
        val before = sideways[block to box] ?: drawn.moved(box, block, this).toFloat()
        val now = (before - by).coerceIn(0f, most.toFloat())
        if (now != before) {
            sideways[block to box] = now
            hands?.moved()
        }
        return before - now
    }

    // Copying code

    private var copied: Pair<Long, List<Long>>? by mutableStateOf(null)
    private var forgets: Job? = null

    override fun isCopied(block: Long, within: List<Long>) = copied?.let { it.first == block && it.second == within } == true
    internal fun isCopied(block: Long) = copied?.first == block

    internal fun copies(block: Long, code: Found.Copies, context: Context, scope: CoroutineScope) {
        if (!copy(context, code.code)) return
        copied = block to code.within
        forgets?.cancel()
        forgets = scope.launch {
            delay(1_500)
            copied = null
        }
    }

    // The measured blocks

    /** Each block has a state of its own, so a new word draws only the block in which it stands. */
    private val shown = HashMap<Long, MutableState<LaidBlock?>>()

    internal fun shown(block: Long): LaidBlock? = stateOf(block).value

    private fun stateOf(block: Long) = shown.getOrPut(block) { mutableStateOf(null, ByDrawn) }

    internal var laid: Laid? = null
        private set

    internal fun shows(laid: Laid) {
        if (this.laid === laid) return
        this.laid = laid
        for (block in laid.blocks) stateOf(block.number).value = block
        if (shown.size > laid.blocks.size) shown.keys.retainAll { laid.placeOf(it) >= 0 }
        marking.follows(laid)
    }

    /** Works behind the scenes for as long as the page is open. */
    internal var scope: CoroutineScope? = null
    private var middle = Int.MIN_VALUE
    private var measuring: Job? = null

    /**
     * This block is on the screen now. Of a very long text only what is near it stays in the memory, and what comes near is measured again before it's seen.
     */
    internal fun sees(at: Int) {
        val laid = laid ?: return
        if (laid.blocks.size <= MANY || middle != Int.MIN_VALUE && abs(at - middle) < STEP) return
        middle = at
        laid.keeps(at - KEPT, at + KEPT)
        // What was near before is far away by now, and nobody would give it back again.
        measuring?.cancel()
        measuring = scope?.launch(Dispatchers.Default) {
            for (near in maxOf(0, at - KEPT / 2)..minOf(laid.blocks.lastIndex, at + KEPT / 2)) {
                ensureActive()
                laid.make(near)
            }
        }
    }

    /** A block that was given back is there again. */
    internal fun isBack(block: LaidBlock) {
        stateOf(block.number).value = null
        stateOf(block.number).value = block
    }

    /** A link whose address the person looks at. */
    internal class LinkAt(val link: Found.Link, val at: Rect, val piece: String?)

    internal var menu: LinkAt? by mutableStateOf(null)

    private companion object {
        /** Blocks. A text with fewer of them stays as a whole. */
        const val MANY = 120
        const val KEPT = 50
        const val STEP = 10

        /** A block that has only moved up or down isn't drawn again. */
        val ByDrawn = object : SnapshotMutationPolicy<LaidBlock?> {
            override fun equivalent(a: LaidBlock?, b: LaidBlock?) = a?.drawn != null && a.drawn === b?.drawn
        }
    }
}

/**
 * What the page knows and remembers about one text.
 *
 * @param opens which links lead somewhere. Another object draws the links anew and measures nothing.
 * @param people the pictures and colors of the Fonsos that are named.
 * @param bar what stands on the bar over marked words besides the usual.
 * @param fresh which words of a growing text are new. They fade in.
 * @param tints passages that keep a color behind them.
 * @param onTint a tap on one of them. A link in it goes first.
 */
@Composable
fun rememberWordsOnPage(
    opens: OpensWhat = OpensWhat.WebOnly, people: PeopleOf = PeopleOf.Nobody, bar: MarkBar = MarkBar(), fresh: Fresh? = null, tints: List<Tint> = emptyList(),
    onTint: (key: Any) -> Unit = {},
): WordsOnPage {
    val page = remember { WordsOnPage() }
    page.scope = rememberCoroutineScope()
    val pictures = faces
    val view = LocalView.current
    val context = LocalContext.current
    SideEffect {
        page.opens = opens
        page.people = people
        page.faces = pictures
        page.bar = bar
        page.fresh = fresh
        page.tints = tints
        page.onTint = onTint
    }
    if (fresh != null) LaunchedEffect(fresh) { page.comesIn(fresh) }
    DisposableEffect(page, view) {
        val hands = MarkingOnScreen(view, page.marking, page, { Letters.of(context) }) { page.bar }
        page.marking.hear += page::marksChanged
        page.hands = hands
        onDispose {
            hands.ends()
            page.hands = null
        }
    }
    val isMarked by remember(page) {
        derivedStateOf {
            page.seesMarks()
            page.marking.isThere
        }
    }
    BackHandler(isMarked) { page.marking.clear() }
    return page
}

/**
 * The texts that [WrittenWords] has measured last. A list forgets a row that has left the screen, and without this a post that comes back would be measured
 * again on the main thread, in the middle of a fling. For the main thread.
 */
object LastLaid {
    private const val TEXTS = 40
    private const val LETTERS = 60_000
    private val kept = ArrayDeque<Laid>()

    internal fun find(words: Written, room: Room, letters: Letters): Laid? {
        // By the object and not by its words: comparing those would take as long as reading them.
        val at = kept.indexOfFirst { it.words === words && it.room == room && it.letters === letters }
        if (at < 0) return null
        return kept.removeAt(at).also(kept::addLast)
    }

    internal fun keeps(laid: Laid) {
        // The source of a diagram stands there only until the drawing has come.
        if (laid.waitsForDiagram) return
        kept.removeAll { it.words === laid.words }
        kept.addLast(laid)
        while (kept.size > TEXTS || kept.size > 1 && kept.sumOf { it.lettersInIt } > LETTERS) kept.removeFirst()
    }

    /** The phone has left its account, and nobody's words may stay. */
    fun forget() = kept.clear()
}

/** Measures a text for [WrittenWords] at the moment at which Compose asks how high it is. */
@Stable
internal class Measures {
    private class Asked(val words: Written, val room: Room, val letters: Letters) {
        fun isFor(words: Written, room: Room, letters: Letters) = this.words === words && this.room == room && this.letters === letters
    }

    private var asked: Asked? = null
    private var laid: Laid? = null

    /** What another thread has finished after the page had stopped waiting. It's read while measuring, so its arrival measures the page once more. */
    private var late by mutableStateOf<Pair<Written, Laid>?>(null, referentialEqualityPolicy())

    /** Null when it takes longer than a page may wait. Then the words come later. */
    fun lay(words: Written, room: Room, letters: Letters, diagrams: () -> Diagrams?): Laid? {
        val arrived = late
        if (asked?.isFor(words, room, letters) == true) {
            if (arrived != null && arrived.first === words && arrived.second.room == room && arrived.second.letters === letters && arrived.second !== laid) laid = arrived.second.also(LastLaid::keeps)
            return laid
        }
        LastLaid.find(words, room, letters)?.let { kept ->
            asked = Asked(words, room, letters)
            return kept.also { laid = it }
        }
        return measured(words, room, letters, diagrams)?.also(LastLaid::keeps)
    }

    private fun measured(words: Written, room: Room, letters: Letters, diagrams: () -> Diagrams?): Laid? {
        val before = laid?.takeIf { it.room == room && it.letters === letters }
        asked = Asked(words, room, letters)
        val new = if (before == null) words.blocks.map { it.block } else before.words.blocks.mapTo(HashSet()) { Same(it.block) }.let { known -> words.blocks.filter { Same(it.block) !in known }.map { it.block } }
        val isLong = new.sumOf { it.length() } > AT_ONCE
        val hasDiagram = new.any(::hasDiagram)
        if (!isLong && !hasDiagram) return (before?.after(words) ?: Laid.of(words, room, Measurer(letters), true, null)).also { laid = it }

        val threads = Dispatchers.Default.asExecutor()
        val work = FutureTask {
            // What was there is taken over as it is, unless there's a diagram to draw, which the first measuring has left out.
            before?.takeIf { !hasDiagram }?.after(words) ?: Laid.of(words, room, letters, true, if (hasDiagram) diagrams() else null, threads)
        }
        threads.execute {
            work.run()
            runCatching { work.get() }.getOrNull()?.let { late = words to it }
        }
        laid = try {
            work.get(WAITS, TimeUnit.MILLISECONDS)
        } catch (_: TimeoutException) {
            when {
                // Words that a person reads already never go away.
                before != null -> before.after(words)
                isLong -> null
                // The source of a diagram stands there until its drawing comes.
                else -> Laid.of(words, room, Measurer(letters), true, null)
            }
        }
        return laid
    }

    /** The same object, and not only an equal one. */
    private class Same(private val block: Block) {
        override fun equals(other: Any?) = other is Same && other.block === block
        override fun hashCode() = System.identityHashCode(block)
    }

    private fun hasDiagram(block: Block): Boolean = when (block) {
        is Block.Code -> block.isDiagram
        is Block.List -> block.items.any { item -> item.blocks.any(::hasDiagram) }
        is Block.Quote -> block.blocks.any(::hasDiagram)
        is Block.Callout -> block.blocks.any(::hasDiagram)
        else -> false
    }

    companion object {
        /** So many letters are measured where they stand. That's quicker than asking another thread. */
        private const val AT_ONCE = 2_000

        /** In milliseconds. Longer than this no page keeps its first frame back. */
        private const val WAITS = 100L

        /** How high a text will be about, while nobody has measured it yet. */
        fun guess(words: Written, room: Room, letters: Letters): Int {
            val type = letters.types(Letters.Kind(room.look)).text
            val inLine = (2 * room.width / type.paint.textSize).toInt().coerceAtLeast(1)
            return words.blocks.sumOf { (it.block.length() / inLine + 1) * type.line + letters.dp(12f) }
        }
    }
}

/** @return whether it's on the clipboard, see [WaysOut.copies]. */
internal fun copy(context: Context, text: String): Boolean = WaysOut.copies(context, ClipData.newPlainText(null, text))
