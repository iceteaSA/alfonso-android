package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.tappableElement
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsBottomHeight
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.constrainHeight
import androidx.compose.ui.unit.constrainWidth
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.Texts
import java.util.Locale
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.filterNotNull

/** How far a page is scrolled, and whether its end was in sight. */
@Stable
class PageState internal constructor(internal val list: LazyListState) {
    /**
     * Whether the last line of the page was really drawn in the visible part, and not below the foot, a sheet or the edge. It stays true
     * from then on. An approval lets nobody say yes before it. For another text take another [rememberPage].
     */
    var endWasSeen by mutableStateOf(false)
        internal set

    /** Nothing lies above what is seen. */
    val isAtStart: Boolean get() = !list.canScrollBackward

    /** Rows that intersect the viewport, not the ones the list prepared ahead of a scroll. Read from an effect. */
    fun visibleKeys(): List<Any> = with(list.layoutInfo) {
        visibleItemsInfo.mapNotNull { item ->
            item.key.takeIf { item.offset < viewportEndOffset && item.offset + item.size > viewportStartOffset }
        }
    }

    /** Back to the beginning with the next measuring, without a way there: the page is about somebody else now. */
    fun beginsAnew() = list.requestScrollToItem(0)

    /**
     * A finger is on the list of a [ListSheet], or of a [Page] that `tellsTouch`, from its going down until whatever it has pressed was done. A list whose rows come and go by
     * themselves waits with that until the finger has gone, so that nobody presses another row than the one that they saw.
     */
    var isTouched by mutableStateOf(false)
        internal set

    /** The end was drawn, and [endWasSeen] says it as soon as the page is composed anew. */
    internal var isEndDrawn by mutableStateOf(false)

    /** The keys of the pieces that were seen to their end, see [Watched]. */
    internal var drawn by mutableStateOf(emptySet<Any>())

    /** The page was drawn while something on it was still watched. */
    internal var wasDrawn by mutableStateOf(false)

    /**
     * This watched piece has still to be scrolled into sight. False before the page was drawn for the first time, because nobody knows it yet and
     * most pages are short: what stands for it at the foot would only flash there.
     */
    fun waitsFor(key: Any) = wasDrawn && key !in drawn

    /** The pieces whose first line was seen, and those whose last line was, as long as the other one wasn't. */
    internal var begun by mutableStateOf(emptySet<Any>())
    internal var ended by mutableStateOf(emptySet<Any>())
    internal var ways by mutableStateOf(emptyMap<Any, Way>())

    /**
     * Where the part of this watched piece lies that nobody has seen yet, for one with a [Watched.place]. Null once all of it was seen, and before the page was
     * drawn with it.
     */
    fun wayTo(key: Any): Way? = if (key in drawn) null else ways[key]

    /** Scrolls towards that part: up to the beginning of the piece, or one screen down. Its beginning stays clear of what fades at the upper edge. */
    suspend fun goesTo(watched: Watched) {
        val place = watched.place
        if (wayTo(watched.key) == Way.Up && place != null) list.animateScrollToItem(place, -fade) else goOn()
    }

    /** How high the fade at the upper edge is, in pixels. */
    internal var fade = 0

    /** Called while the page is drawn. What it reads draws the page once more when it changes, so nothing is missed when the page comes to rest. */
    internal fun looksAt(one: Watched) {
        if (one.place == null) {
            if (list.hasEndOf(one.key) && (!one.needsRest || isAtRest)) drawn += one.key
            return
        }
        val now = list.layoutInfo
        val piece = now.visibleItemsInfo.find { it.key == one.key }
        val bottom = now.viewportEndOffset - now.afterContentPadding
        // A page that isn't scrolled fades nothing at its upper edge.
        val top = if (isAtStart) 0 else fade / 2
        if (piece != null && (!one.needsRest || isAtRest)) {
            if (piece.offset in top..<bottom && one.key !in begun) begun += one.key
            if (piece.offset + piece.size in 1..bottom && one.key !in ended) ended += one.key
        }
        if (one.key in begun && one.key in ended) {
            drawn += one.key
            return
        }
        val isAbove = when {
            piece == null -> (now.visibleItemsInfo.firstOrNull()?.index ?: 0) > one.place
            one.key !in begun -> piece.offset < top
            else -> piece.offset + piece.size < 1
        }
        val way = if (isAbove) Way.Up else Way.Down
        if (ways[one.key] != way) ways += one.key to way
    }

    /** How wide the page itself is, in pixels, without the room beside it. 0 until it was measured. */
    internal var width by mutableIntStateOf(0)

    /** Scrolls one screen further, less two lines, so that nobody loses the place. */
    suspend fun goOn() {
        val seen = list.layoutInfo
        list.animateScrollBy((seen.viewportEndOffset - seen.afterContentPadding) * 0.85f)
    }

    /**
     * Scrolls down until this piece stands above the foot as a whole, or with its beginning at the top if it's larger than the screen. For something
     * new that somebody has to see before they press. Nothing moves when it's in sight already.
     */
    suspend fun showsBelow(key: Any) {
        // A piece that has just come is in the list from the next frame on.
        withFrameNanos {}
        while (true) {
            val seen = list.layoutInfo
            val piece = seen.visibleItemsInfo.find { it.key == key }
            if (piece != null) {
                val hidden = piece.offset + piece.size - (seen.viewportEndOffset - seen.afterContentPadding)
                if (hidden > 0) list.animateScrollBy(minOf(hidden, piece.offset).toFloat())
                return
            }
            if (isAtEnd) return
            goOn()
        }
    }

    /** The last line is in sight, so there's nothing further down. */
    val isAtEnd: Boolean get() = !list.canScrollForward

    /** Nothing moves the list, neither a finger nor a fling that goes on after it. */
    val isAtRest: Boolean get() = !list.isScrollInProgress

    /**
     * Where the first of these pieces that is in sight stands, as it was measured last: its place in the page, and how far below the upper edge of the
     * list it begins, in pixels. That's below 0 for one that begins above the edge. Null when none of them is in sight.
     */
    fun inSight(pieces: IntRange): Pair<Int, Int>? = list.layoutInfo.visibleItemsInfo.firstOrNull { it.index in pieces && it.offset + it.size > 0 }?.let { it.index to it.offset }

    /**
     * With the next measuring this piece stands [at] so many pixels below the upper edge, see [inSight]. For a page on which pieces come or go above the
     * place where somebody reads. A list finds that place again by itself when a few do, and with hundreds of them it doesn't.
     *
     * To be said right after the page with those pieces was composed, before it's measured. It ends a scrolling, so wait with the pieces until
     * [isAtRest].
     */
    fun holds(place: Int, at: Int) = list.requestScrollToItem(maxOf(0, place), -at)

    /** The same for the end of the page, which has so many pieces now. */
    fun holdsEnd(pieces: Int) = list.requestScrollToItem(maxOf(0, pieces - 1))

    /** Scrolls to the item with this place in the page. */
    suspend fun goTo(place: Int) = list.animateScrollToItem(place)
}

/**
 * Keeps the end of a page in sight while its text grows, as long as the person hasn't scrolled away from it. Back at the end, it follows again.
 *
 * @param last the number of what stands at the end now. With another one, the page goes there.
 */
@Composable
fun FollowsTheEnd(state: PageState, last: Long?) {
    var follows by remember(state) { mutableStateOf(true) }
    // Only a finger decides it: new lines push the end out of sight, too.
    LaunchedEffect(state) {
        snapshotFlow { state.list.isScrollInProgress to state.isAtEnd }.collect { (isScrolled, isAtEnd) -> if (isScrolled) follows = isAtEnd }
    }
    LaunchedEffect(state, last) {
        val count = state.list.layoutInfo.totalItemsCount
        if (follows && count > 0) state.list.scrollToItem(count - 1)
    }
}

/**
 * @param about what the page is about. With another one it begins at the top, and its end wasn't seen.
 * @param at the piece to begin at instead, by its place on the page.
 */
@Composable
fun rememberPage(about: Any? = null, at: Int = 0): PageState {
    val list = rememberSaveable(about, saver = LazyListState.Saver) { LazyListState(at) }
    return remember(list) { PageState(list) }
}

/**
 * Says which pieces are in sight, once at the beginning and then each time that the page has come to rest or that other pieces are in sight. For a page that
 * brings something only for what is seen, such as pictures.
 *
 * @param onRest gets their keys from top to bottom, those of headings and notes too.
 */
@Composable
fun InSight(page: PageState, onRest: (keys: List<Any>) -> Unit) {
    val hears by rememberUpdatedState(onRest)
    LaunchedEffect(page) {
        snapshotFlow { if (page.list.isScrollInProgress) null else page.list.layoutInfo.visibleItemsInfo.filter { it.offset + it.size > 0 }.map { it.key }.ifEmpty { null } }
            .filterNotNull().distinctUntilChanged().collect { hears(it) }
    }
}

/**
 * A piece of a page that has to be read before something can be done.
 *
 * @property key the piece's key in the page. For another text it has to be another one.
 * @property needsRest it only counts while nothing moves the page, so that a fling past it isn't taken for reading. Only on a [Page].
 * @property place where it stands in the page, for a piece that can come above what is in sight. Its first line has to be seen as well then, though not in the
 *   same moment as the last one, and [PageState.wayTo] says where it lies. Only on a [Page].
 * @property onSeen its last line was really drawn in the visible part, and not below the foot, a sheet or the edge. Said once for each [key]. That
 *   the page grows afterwards changes nothing: what stands above it now stood there already, or is new and none of this piece.
 */
@Immutable
data class Watched(val key: Any, val needsRest: Boolean = false, val place: Int? = null, val onSeen: () -> Unit)

/** Where somebody has to scroll to. */
enum class Way { Up, Down }

/** What can stand on a [Page]. Each piece is an item of a list, so only what is seen is made. */
interface PageScope {
    /** The texts for [section] and [note]. Inside of a piece, too. */
    fun say(sentence: Sentence): Words
    fun say(line: Line): Words
    fun say(resource: Int): Words = say(Sentence(resource, null, emptyList()))

    /**
     * One piece: a card, a button, some words.
     *
     * @param key what this piece is, so that it stays the same one when others come or go around it. Any text or number that is unique here.
     * @param sort pieces of one sort are built alike. What has gone from sight is then used again for the next one of its sort.
     */
    fun item(key: Any, sort: String = "piece", content: @Composable () -> Unit)

    /**
     * Pieces of one sort, any number of them. Only those that are seen are made.
     *
     * @param key what each is, by its place. It has to be unique on the page.
     */
    fun items(count: Int, key: (Int) -> Any, sort: String, content: @Composable (Int) -> Unit)

    /** The heading of what follows. In amber when what stands below it waits for the person before everything else. */
    fun section(words: Words, count: Long? = null, action: SectionAction? = null, tone: Tone = Tone.Soft)

    /** Small words below a card, about that card. */
    fun note(words: Words)

    /**
     * A card with a row for each of these, and of any length: only the rows that are seen are made.
     *
     * @param key what a row is about. It has to stay the same while the row changes.
     * @param hasLine whether a line parts a row from the one above it. Not for a piece that belongs to the row above.
     */
    fun <T> rowsCard(rows: List<T>, key: (T) -> Any, hasLine: (T) -> Boolean = { true }, row: @Composable (T) -> Unit)

    /**
     * A card of its own for each of these, and any number of them: only those that are seen are made. For things that say too much for a
     * row of [rowsCard].
     *
     * @param key what a card is about. It has to stay the same while the card changes.
     */
    fun <T> cards(things: List<T>, key: (T) -> Any, card: @Composable (T) -> Unit)

    /**
     * A card with a text of any length, one paragraph below the other: only those that are seen are made. [rememberPieces] cuts the long ones.
     *
     * @param key what the text is. [endOf] says how its last paragraph is called for [Watched].
     */
    fun textCard(key: String, text: List<Revealed>, letters: Letters = Letters.Code)

    /** A card whose paragraphs can be drawn independently as they come into view. */
    fun textCard(key: String, count: Int, paragraph: @Composable (Int) -> Unit)
}

/** The key of the last paragraph of a [PageScope.textCard]. */
fun endOf(key: String, text: List<Revealed>): Any = "$key ${text.lastIndex}"

/** What can be done with all of a section, in the color of a link at its end. */
class SectionAction(internal val words: Words, internal val press: Press = Press.Yes, internal val onPress: () -> Unit)

/**
 * Who wants something from the person, in the bar of the page on which they answer it.
 *
 * @property words "Tally asks".
 * @property from the computer, "On studio". It's never left out when it's known: a person who allows something has to know where.
 * @property face the Fonso's. Null for a program or the account, which have none.
 * @property apart what tells a Fonso from another one with this name, or from one that this phone doesn't know. The core says when that's needed.
 * @property more one more line, such as what a worker is working on.
 * @property tile the sign of a program that asks. It has no face.
 */
@Immutable
data class Asking(val words: Words, val from: Words?, val face: FaceOf? = null, val apart: String? = null, val more: Words? = null, val fromSign: Sign? = Sign.Computer, val tile: OnTile? = null)

/**
 * What a page is about, in two lines beside its back button: somebody's face, a title, and a small line with the facts about it, such as when it was
 * and how long.
 */
@Immutable
data class Heading(val title: Words, val second: Words?, val face: FaceOf? = null)

/**
 * A page with a bar.
 *
 * @param title null while nobody knows it yet.
 * @param about a Fonso or a computer whose name is the title, with its face. Then [title] isn't needed.
 * @param asks somebody asks for something on this page. They stand at the beginning of the bar in place of the title, and the button that
 *   closes the page is a cross at its end. Then neither [title] nor [isOver] is needed, and [actions] have no place.
 * @param heads two lines in place of the title. Then neither [title] nor [about] is needed, and [actions] have no place.
 * @param onBack where the round button at the left leads. Null when there's no way back.
 * @param isOver the page lies over another one and is closed instead of left. Its button is a cross then.
 * @param actions at most two [RoundButton]s at the right.
 * @param foot buttons that always stay in sight, above the keyboard.
 * @param last what stands below the [foot] and never leaves the screen, also when large letters leave the foot so little room that it has to scroll:
 *   the button that says no.
 * @param watches each hears when its piece of the page was read to its end.
 * @param hasCome false while the core has said nothing about the page. Then there's the bar, and after a moment the wheel.
 * @param pull for a page that nobody keeps up to date: pulled down, it's read anew.
 * @param above what stays below the bar while the page is scrolled: the [Tabs] of its parts. As little as possible, because it takes its room from
 *   the page on every phone.
 * @param tellsTouch [PageState.isTouched] says when a finger is on what is scrolled.
 * @param editorAtEnd give the footer room for both answers while the focused editor scrolls into the space above them.
 */
@Composable
fun Page(
    title: Words?, onBack: (() -> Unit)?, back: Words, about: Named? = null, isOver: Boolean = false, asks: Asking? = null,
    actions: (@Composable () -> Unit)? = null, foot: (@Composable ColumnScope.() -> Unit)? = null, last: (@Composable ColumnScope.() -> Unit)? = null,
    state: PageState = rememberPage(), watches: List<Watched> = emptyList(), hasCome: Boolean = true, pull: Pull? = null, heads: Heading? = null,
    above: (@Composable ColumnScope.() -> Unit)? = null, editorAtEnd: Boolean = false, tellsTouch: Boolean = false, content: PageScope.() -> Unit,
) {
    val texts = LocalLook.current.texts
    if (state.isEndDrawn) LaunchedEffect(state) { state.endWasSeen = true }
    for (one in watches) if (one.key in state.drawn) key(one.key) {
        val seen by rememberUpdatedState(one.onSeen)
        LaunchedEffect(state) { seen() }
    }
    val unseen = watches.filter { it.key !in state.drawn }
    state.fade = with(LocalDensity.current) { FADE.roundToPx() }
    Frame(
        bar = {
            if (above == null) TheBar(title, onBack, back, about, isOver, asks, heads, actions)
            else Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
                TheBar(title, onBack, back, about, isOver, asks, heads, actions)
                Column(Modifier.widthIn(max = WIDEST).fillMaxWidth(), content = above)
            }
        },
        foot = foot,
        last = last,
        editorAtEnd = editorAtEnd,
        fades = { fadesOf(state.list) },
        onDrawn = if (!hasCome || state.isEndDrawn && unseen.isEmpty()) null else ({
            if (!state.isEndDrawn && state.list.isAtEnd()) state.isEndDrawn = true
            if (unseen.isNotEmpty() && !state.wasDrawn) state.wasDrawn = true
            for (one in unseen) if (one.key !in state.drawn) state.looksAt(one)
        }),
    ) { bottom ->
        if (!hasCome) return@Frame ComesLate()
        val room = remember(bottom, state) { InTheMiddle(top = 4.dp, bottom) { state.width = it } }
        val list = @Composable { modifier: Modifier ->
            LazyColumn(modifier.fillMaxSize().then(if (tellsTouch) Modifier.tells(state) else Modifier).then(room.measures), state.list, room) { OnPage(this, texts).content() }
        }
        if (pull == null) list(Modifier) else Pulled(pull, list)
    }
}

@Composable
private fun TheBar(
    title: Words?, onBack: (() -> Unit)?, back: Words, about: Named?, isOver: Boolean, asks: Asking?, heads: Heading?, actions: (@Composable () -> Unit)?,
) = when {
    asks != null -> AskingBar(asks, onBack, back)
    heads != null -> HeadingBar(heads, onBack, back)
    else -> Bar(title, about, onBack, back, isOver, actions)
}

internal class OnPage(private val list: LazyListScope, private val texts: Texts) : PageScope {
    private var sections = 0
    private var notes = 0

    override fun say(sentence: Sentence) = texts.say(sentence)
    override fun say(line: Line) = texts.say(line)
    override fun item(key: Any, sort: String, content: @Composable () -> Unit) = list.item(key, sort) { content() }

    override fun items(count: Int, key: (Int) -> Any, sort: String, content: @Composable (Int) -> Unit) = list.items(count, key, { sort }) { content(it) }

    override fun section(words: Words, count: Long?, action: SectionAction?, tone: Tone) =
        list.item("section ${sections++} ${words.said}", "section") { Section(words, count, action, tone) }

    override fun note(words: Words) = list.item("note ${notes++}", "note") { Note(words) }

    override fun textCard(key: String, text: List<Revealed>, letters: Letters) = textCard(key, text.size) { at -> Paragraph(text[at], letters) }

    override fun textCard(key: String, count: Int, paragraph: @Composable (Int) -> Unit) = list.items(count, { "$key $it" }, { "paragraph" }) { at ->
        val piece = pieceOf(at, count)
        Box(
            Modifier.padding(start = 16.dp, end = 16.dp, bottom = if (piece.isLast) 12.dp else 0.dp).fillMaxWidth().cardBack(LocalLook.current, piece = piece)
                .padding(start = 16.dp, end = 16.dp, top = if (at == 0) 14.dp else 0.dp, bottom = if (piece.isLast) 14.dp else 0.dp),
        ) { paragraph(at) }
    }

    private fun pieceOf(at: Int, count: Int) = when {
        count == 1 -> Piece.Whole
        at == 0 -> Piece.First
        at == count - 1 -> Piece.Last
        else -> Piece.Middle
    }

    override fun <T> rowsCard(rows: List<T>, key: (T) -> Any, hasLine: (T) -> Boolean, row: @Composable (T) -> Unit) {
        if (rows.isEmpty()) return
        list.items(rows.size, { key(rows[it]) }, { "row" }) { at ->
            val piece = pieceOf(at, rows.size)
            val line = if (at == 0 || !hasLine(rows[at])) Modifier else Modifier.lineAbove(colors.hairline)
            Box(
                Modifier.padding(start = 16.dp, end = 16.dp, bottom = if (piece.isLast) 12.dp else 0.dp)
                    .fillMaxWidth().cardBack(LocalLook.current, piece = piece).then(line),
            ) { row(rows[at]) }
        }
    }

    override fun <T> cards(things: List<T>, key: (T) -> Any, card: @Composable (T) -> Unit) =
        list.items(things.size, { key(things[it]) }, { "card" }) { card(things[it]) }
}

/**
 * A page with one thing to do and no bar: signing in, pairing, deleting the account. Its title is a part of what is scrolled.
 *
 * @param foot the buttons. They stay at the lower edge.
 * @param action a round button above the title, kept in view without taking room from the title's line.
 * @param beforeTitle content that scrolls with the title but needs to be read before it.
 * @param compact use smaller gaps when a code needs to stay above the buttons at large text sizes.
 */
@Composable
fun FullPage(
    title: Words?, foot: (@Composable ColumnScope.() -> Unit)? = null, action: (@Composable () -> Unit)? = null,
    beforeTitle: (@Composable ColumnScope.() -> Unit)? = null, compact: Boolean = false, content: @Composable ColumnScope.() -> Unit,
) {
    val scroll = rememberScrollState()
    Frame(
        bar = if (action == null) null else ({ Box(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 8.dp), Alignment.CenterEnd) { action() } }),
        foot = foot, last = null,
        fades = { Fades(minOf(1f, scroll.value / FADE.toPx()), if (scroll.canScrollForward) 1f else 0f) },
        onDrawn = null,
    ) { bottom ->
        val top = if (compact) 8.dp else if (action == null) 36.dp else 12.dp
        Column(Modifier.fillMaxSize().verticalScroll(scroll).wrapContentWidth().widthIn(max = WIDEST).fillMaxWidth().padding(top = top, bottom = bottom)) {
            beforeTitle?.invoke(this)
            if (title != null) Text(title, TextLook.fullTitle, colors.ink, Modifier.padding(start = 22.dp, end = 22.dp, bottom = if (compact) 8.dp else 14.dp).semantics { heading() })
            content()
        }
    }
}

/** A paragraph of a [FullPage]. */
@Composable
fun FullWords(words: Words, marks: List<Mark> = emptyList(), compact: Boolean = false) =
    Text(words, marks, TextLook.body, colors.ink, Modifier.padding(start = 22.dp, end = 22.dp, bottom = if (compact) 8.dp else 16.dp))

/**
 * The words in capitals, for a heading. TalkBack reads capitals letter by letter, so it gets the words as they are.
 *
 * The app's own words follow its language: in Turkish the capital of "i" is "İ", and "BILGISAYAR" would be a mistake. A name can be of any
 * language, so it gets the capitals that most have.
 */
@Composable
internal fun Words.inCapitals(): Words {
    val locale = if (isOwn) Locale.ROOT else LocalConfiguration.current.locales[0]
    return Words(shown.uppercase(locale), said, isOwn = isOwn)
}

/**
 * The heading of a part of a page. On a [Page] it's [PageScope.section].
 *
 * @param figure a number with words in it, in the place of [count]: "2 of 3".
 * @param end some small words at the other end of the line, such as how many lines are new and how many went.
 */
@Composable
fun Section(words: Words, count: Long? = null, action: SectionAction? = null, tone: Tone = Tone.Soft, figure: Words? = null, end: (@Composable () -> Unit)? = null) {
    val name = @Composable {
        HeadingAndFigure(Modifier.padding(top = 16.dp, bottom = 8.dp).semantics(mergeDescendants = true) { heading() }) {
            Text(words.inCapitals(), TextLook.section, tone.color(colors))
            (figure ?: count?.let { own(it.toString()) })?.let { Text(it, TextLook.meta, if (tone == Tone.Soft) colors.faint else tone.color(colors)) }
        }
    }
    Box(Modifier.fillMaxWidth().padding(horizontal = 22.dp)) {
        if (action == null && end != null) return@Box WordsAndEnd(name, { Box(Modifier.padding(top = 16.dp, bottom = 8.dp)) { end() } })
        if (action == null) return@Box name()
        WordsAndEnd(
            words = { Box(Modifier.heightIn(min = 48.dp), Alignment.BottomStart) { name() } },
            end = {
                // The words stand in one line with the heading, and a finger finds them in the room above.
                Box(Modifier.heightIn(min = 48.dp).pressed(action.press, 8.dp, onPress = action.onPress).padding(bottom = 6.dp), Alignment.BottomEnd) {
                    Linked(action.words, isAddress = false)
                }
            },
        )
    }
}

/** The figure stands right behind the heading. Where that would break a word of the heading, it goes below. */
@Composable
private fun HeadingAndFigure(modifier: Modifier, content: @Composable () -> Unit) = Layout(content, modifier) { measurables, constraints ->
    val loose = constraints.copy(minWidth = 0, minHeight = 0)
    val heading = measurables.first()
    val figure = measurables.getOrNull(1)?.measure(loose)
    val beside = if (figure == null) 0 else figure.width + 6.dp.roundToPx()
    val room = if (constraints.hasBoundedWidth) maxOf(0, constraints.maxWidth - beside) else Constraints.Infinity
    val isBelow = figure != null && heading.minIntrinsicWidth(constraints.maxHeight) > room
    val words = heading.measure(if (isBelow) loose else loose.copy(maxWidth = room))
    val width = if (isBelow) maxOf(words.width, beside) else words.width + beside
    val height = if (isBelow) words.height + figure.height else maxOf(words.height, figure?.height ?: 0)
    layout(constraints.constrainWidth(width), constraints.constrainHeight(height)) {
        words.placeRelative(0, 0)
        figure?.placeRelative(if (isBelow) 0 else words.width + beside - figure.width, if (isBelow) words.height else 0)
    }
}

/** A form section has the same label as a field, but the heading is not part of an input. */
@Composable
fun FormLabel(words: Words) {
    Text(words, TextLook.label, colors.soft, Modifier.padding(start = 22.dp, end = 22.dp, bottom = 5.dp).semantics { heading() })
}

/** Small words below a card, about that card. On a [Page] it's [PageScope.note]. */
@Composable
fun Note(words: Words, marks: List<Mark> = emptyList()) {
    // At double text size, narrower notes split the last option of the command for pairing a phone.
    val inset = if (marks.any { it.isCode } && LocalDensity.current.fontScale > 1.3f) 16.dp else 24.dp
    Text(words, marks, TextLook.toolDetail, colors.soft, Modifier.padding(start = inset, end = inset, bottom = 14.dp))
}

@Composable
internal fun Bar(
    title: Words?, about: Named?, onBack: (() -> Unit)?, back: Words, isOver: Boolean, actions: (@Composable () -> Unit)?, second: Words? = null,
    start: (@Composable () -> Unit)? = null,
) {
    CompositionLocalProvider(LocalDensity provides barDensity()) {
        InBar(
            start = { if (start != null) start() else if (onBack != null) RoundButton(if (isOver) Sign.Close else Sign.Back, back, onBack) },
            middle = {
                Row(Modifier.semantics(mergeDescendants = true) { heading() }, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
                    if (about is Named.Fonso) Face(about.face, FaceSize.Small)
                    val words = title ?: about?.let { say(it.name) }
                    if (words != null && second != null) Column(Modifier.weight(1f, fill = false), horizontalAlignment = Alignment.CenterHorizontally) {
                        Text(words, TextLook.pageTitle, colors.ink, align = TextAlign.Center, lines = 2)
                        Text(second, TextLook.toolDetail, colors.soft, align = TextAlign.Center)
                    }
                    else if (words != null) Text(words, TextLook.pageTitle, colors.ink, Modifier.weight(1f, fill = false), TextAlign.Center, lines = 2)
                }
            },
            end = { Row(horizontalArrangement = Arrangement.spacedBy(2.dp)) { actions?.invoke() } },
        )
    }
}

/** What stands in a bar. The middle one stands in the middle of the page and not of what the buttons leave, as long as there's room for that. */
@Composable
internal fun InBar(start: @Composable () -> Unit, middle: @Composable () -> Unit, end: @Composable () -> Unit) {
    Layout(
        {
            Box { start() }
            Box { middle() }
            Box { end() }
        },
        Modifier.fillMaxWidth().padding(horizontal = 12.dp),
    ) { (left, middle, right), constraints ->
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        val start = left.measure(loose)
        val end = right.measure(loose)
        val gap = 8.dp.roundToPx()
        val room = constraints.maxWidth - start.width - end.width - 2 * gap
        val name = middle.measure(loose.copy(maxWidth = room.coerceAtLeast(0)))
        val height = maxOf(56.dp.roundToPx(), name.height)
        layout(constraints.maxWidth, height) {
            start.placeRelative(0, (height - start.height) / 2)
            end.placeRelative(constraints.maxWidth - end.width, (height - end.height) / 2)
            val least = start.width + gap
            val most = constraints.maxWidth - end.width - gap - name.width
            name.placeRelative(((constraints.maxWidth - name.width) / 2).coerceIn(least, maxOf(least, most)), (height - name.height) / 2)
        }
    }
}

@Composable
private fun AskingBar(asks: Asking, onClose: (() -> Unit)?, close: Words) {
    CompositionLocalProvider(LocalDensity provides barDensity()) {
        Row(Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(start = 16.dp, end = 14.dp, top = 4.dp, bottom = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            Row(Modifier.weight(1f).semantics(mergeDescendants = true) { heading() }, Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
                if (asks.face != null) Face(asks.face, FaceSize.Row) else if (asks.tile != null) Tile(asks.tile)
                Column {
                    // Whole, however long: it says whom the person is about to trust.
                    Text(asks.words, TextLook.cardTitle, colors.ink)
                    if (asks.from != null) Row(horizontalArrangement = Arrangement.spacedBy(5.dp), verticalAlignment = Alignment.CenterVertically) {
                        if (asks.fromSign != null) Drawn(asks.fromSign, 14.dp, colors.soft)
                        Text(asks.from, TextLook.toolDetail, colors.soft)
                    }
                    if (asks.more != null) Text(asks.more, TextLook.toolDetail, colors.soft)
                    if (asks.apart != null) IdBelow(asks.apart)
                }
            }
            if (onClose != null) RoundButton(Sign.Close, close, onClose)
        }
    }
}

@Composable
private fun HeadingBar(heads: Heading, onBack: (() -> Unit)?, back: Words) {
    CompositionLocalProvider(LocalDensity provides barDensity()) {
        Row(Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(horizontal = 12.dp, vertical = 4.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
            if (onBack != null) RoundButton(Sign.Back, back, onBack)
            Row(Modifier.weight(1f).semantics(mergeDescendants = true) { heading() }, Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
                if (heads.face != null) Face(heads.face, FaceSize.Small)
                Column {
                    Text(heads.title, TextLook.pageTitle, colors.ink)
                    if (heads.second != null) Text(heads.second, TextLook.toolDetail, colors.soft)
                }
            }
        }
    }
}

/** How strong the two fades are, from 0 to 1. */
internal class Fades(val top: Float, val bottom: Float)

internal val FADE = 24.dp

/**
 * What both kinds of page have in common: the room for Android's bars and the keyboard, the fades, and the foot.
 *
 * @param onDrawn called after each drawing of the page that nothing covers. Null when nobody wants to know.
 */
@Composable
internal fun Frame(
    bar: (@Composable () -> Unit)?, foot: (@Composable ColumnScope.() -> Unit)?, last: (@Composable ColumnScope.() -> Unit)?, fades: ContentDrawScope.() -> Fades,
    onDrawn: (() -> Unit)?, editorAtEnd: Boolean = false,
    content: @Composable (bottom: Dp) -> Unit,
) {
    val paper = colors.paper
    val overlays = LocalOverlays.current
    val hasFoot = foot != null || last != null
    val beside = Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))
    // Without a foot the page goes on behind Android's line for gestures, and its end keeps away from it. The three buttons have a place of their
    // own, as in a foot: words behind them could be read as badly as the buttons.
    val hasButtons = WindowInsets.tappableElement.asPaddingValues().calculateBottomPadding() > 0.dp
    val endsAbove = hasFoot || hasButtons
    val bottom = if (endsAbove) FADE else WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding() + 16.dp
    Layout(
        {
            Box(
                Modifier.semantics {
                    isTraversalGroup = true
                    traversalIndex = -1f
                }.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top)).then(beside),
            ) { bar?.invoke() }
            Box(
                Modifier.semantics { isTraversalGroup = true }.then(beside).then(if (endsAbove) Modifier.consumeWindowInsets(WindowInsets.navigationBars) else Modifier).drawWithContent {
                    drawContent()
                    fade(fades(), paper, endsAbove)
                    if (onDrawn != null && !overlays.isCovered) onDrawn()
                },
            ) { content(bottom) }
            // Read while measuring, because the keyboard comes in with an animation, and composing the page for each of its frames is slow.
            Spacer(Modifier.windowInsetsBottomHeight(if (endsAbove) WindowInsets.navigationBars.union(WindowInsets.ime) else WindowInsets.ime))
            if (hasFoot) {
                Column(
                    Modifier.semantics {
                        isTraversalGroup = true
                        traversalIndex = 1f
                    }.fillMaxWidth().then(beside).padding(top = 2.dp, bottom = 6.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    // With very large letters on a small phone the foot would leave nothing of the page.
                    if (foot != null) {
                        val scroll = rememberScrollState()
                        Column(Modifier.weight(1f, fill = false).fades(scroll::value) { scroll.canScrollForward }.verticalScroll(scroll).widthIn(max = WIDEST), content = foot)
                    }
                    if (last != null) Column(Modifier.widthIn(max = WIDEST), content = last)
                }
            }
        },
        Modifier.fillMaxSize(),
    ) { measurables, constraints ->
        val loose = constraints.copy(minHeight = 0)
        val top = measurables[0].measure(loose)
        val lowest = measurables[2].measure(loose)
        val rest = (constraints.maxHeight - top.height - lowest.height).coerceAtLeast(0)
        // The text box needs a finger's height even when the keyboard and both answers use most of the window.
        val footRoom = if (editorAtEnd) (rest - 56.dp.roundToPx()).coerceAtLeast(0) else rest * 6 / 10
        val end = measurables.getOrNull(3)?.measure(loose.copy(maxHeight = footRoom))
        overlays.foot = lowest.height + (end?.height ?: 0)
        val height = rest - (end?.height ?: 0)
        val middle = measurables[1].measure(constraints.copy(minHeight = height, maxHeight = height))
        layout(constraints.maxWidth, constraints.maxHeight) {
            middle.place(0, top.height)
            top.place(0, 0)
            end?.place(0, top.height + height)
        }
    }
}

/** What goes on above or below fades into the paper. A gradient of the paper's own color, so nothing half transparent lies over the page. */
private fun ContentDrawScope.fade(fades: Fades, paper: Color, endsAbove: Boolean) {
    val height = FADE.toPx()
    val none = paper.copy(alpha = 0f)
    if (fades.top > 0f) drawRect(Brush.verticalGradient(listOf(paper, none), 0f, height), Offset.Zero, Size(size.width, height), alpha = fades.top)
    if (endsAbove) {
        val from = size.height - height
        drawRect(Brush.verticalGradient(listOf(none, paper), from, size.height), Offset(0f, from), Size(size.width, height))
    }
}

internal fun ContentDrawScope.fadesOf(list: LazyListState) = Fades(
    if (list.firstVisibleItemIndex > 0) 1f else minOf(1f, list.firstVisibleItemScrollOffset / FADE.toPx()),
    if (list.canScrollForward) 1f else 0f,
)

/** The last piece is there, and its lower edge is above the end of what can be seen. */
private fun LazyListState.isAtEnd(): Boolean {
    val now = layoutInfo
    val last = now.visibleItemsInfo.lastOrNull() ?: return false
    return last.index == now.totalItemsCount - 1 && last.offset + last.size <= now.viewportEndOffset - now.afterContentPadding
}

/** This piece is there, and its lower edge is in the part that can be seen, above the fade. */
internal fun LazyListState.hasEndOf(key: Any): Boolean {
    val now = layoutInfo
    val piece = now.visibleItemsInfo.find { it.key == key } ?: return false
    return piece.offset + piece.size in 1..now.viewportEndOffset - now.afterContentPadding
}

/** On a tablet or an unfolded phone the page doesn't get wider than this and stands in the middle. */
internal val WIDEST = 600.dp

/**
 * The room around what is scrolled in a list. At the sides it's what the width that the page was given has more than [WIDEST]. The window is
 * never asked, because two pages can stand beside each other in it. The list itself takes the whole width, so that a finger beside the
 * rows scrolls it, too.
 *
 * It isn't a state: [measures] stands right around the list, and a list asks for its padding while it's measured, which is always after that.
 */
internal class InTheMiddle(private val top: Dp, private val bottom: Dp, private val isWide: (Int) -> Unit = {}) : PaddingValues {
    private var side = 0.dp

    val measures = Modifier.layout { list, constraints ->
        side = ((constraints.maxWidth.toDp() - WIDEST) / 2).coerceAtLeast(0.dp)
        isWide(minOf(constraints.maxWidth, WIDEST.roundToPx()))
        val placed = list.measure(constraints)
        layout(placed.width, placed.height) { placed.place(0, 0) }
    }

    override fun calculateLeftPadding(layoutDirection: LayoutDirection) = side
    override fun calculateRightPadding(layoutDirection: LayoutDirection) = side
    override fun calculateTopPadding() = top
    override fun calculateBottomPadding() = bottom
}

/**
 * The place of a piece of a page that the core has said nothing about yet, below others that are there. After a moment it has the wheel.
 *
 * @param atOnce the core itself has waited that moment already, and says that something comes.
 */
@Composable
fun ComesLater(atOnce: Boolean = false) = Box(Modifier.height(96.dp)) { ComesLate(above = 36.dp, atOnce) }

/** Nothing at first, because most pages come at once, and then the wheel. */
@Composable
internal fun ComesLate(above: Dp = 120.dp, atOnce: Boolean = false) {
    var isLate by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        delay(300)
        isLate = true
    }
    Box(Modifier.fillMaxSize(), Alignment.TopCenter) { if (isLate || atOnce) Box(Modifier.padding(top = above)) { Wheel(24.dp) } }
}
