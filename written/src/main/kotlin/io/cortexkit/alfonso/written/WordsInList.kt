package io.cortexkit.alfonso.written

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import io.cortexkit.alfonso.bridge.chat.Fresh
import io.cortexkit.alfonso.ui.Faces
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.faces
import io.cortexkit.alfonso.ui.text
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * One text among many of a list, such as a message in a chat: what of it is measured, and which of its words are new.
 *
 * @property laid measured away from the main thread, by whoever has the list.
 */
class InList(val laid: Laid, val fresh: Fresh?)

/**
 * What a list of many texts remembers about each of them: [WordsOnPage] for all of them. **A new word in one of them draws one piece of that one,** and
 * composes nothing.
 *
 * Something is only kept for a text that has a piece on the screen, and for one in which somebody has marked words or moved something sideways.
 */
@Stable
class WordsInList internal constructor(private val makes: (key: String) -> WordsOnPage) {
    private class One(val page: WordsOnPage) {
        var pieces = 0
    }

    private val ones = HashMap<String, One>()
    private var texts: (String) -> InList? = { null }
    internal var scope: CoroutineScope? = null
    internal var marked: WordsOnPage? by mutableStateOf(null)

    /**
     * The texts of the list as they are now, by the keys that [WordsPiece] has. To be said before the list is made with them. For the main thread.
     */
    fun shows(texts: (String) -> InList?) {
        this.texts = texts
        for ((key, one) in ones) texts(key)?.let { shows(one.page, it) }
    }

    private fun shows(page: WordsOnPage, text: InList) {
        page.shows(text.laid)
        val fresh = text.fresh
        if (fresh === page.fresh || fresh == page.fresh) return
        page.fresh = fresh
        if (fresh != null) scope?.launch { page.comesIn(fresh) }
    }

    internal fun of(key: String): WordsOnPage = ones.getOrPut(key) { One(makes(key).also { page -> texts(key)?.let { shows(page, it) } }) }.page

    internal fun comes(key: String) {
        ones[key]?.let { it.pieces++ }
    }

    internal fun goes(key: String) {
        val one = ones[key] ?: return
        one.pieces--
        if (one.pieces > 0 || one.page.marking.isThere || one.page.isMovedSideways) return
        one.page.hands?.ends()
        ones -= key
    }

    internal fun each(does: (WordsOnPage) -> Unit) = ones.values.forEach { does(it.page) }

    internal fun ends() {
        each { it.hands?.ends() }
        ones.clear()
    }
}

/**
 * @param opens which links lead somewhere, and [people] the Fonsos that are named, for all of the texts. Another object draws their links and names anew.
 * @param bar what stands on the bar over marked words besides the usual, by the key of the text in which they are. It's asked each time that the bar comes up.
 */
@Composable
fun rememberWordsInList(opens: OpensWhat, people: PeopleOf, bar: (key: String) -> MarkBar): WordsInList {
    val view = LocalView.current
    val context = LocalContext.current
    val pictures = faces
    val now by rememberUpdatedState(Knows(opens, people, bar, pictures))
    val all = remember(view) {
        lateinit var all: WordsInList
        all = WordsInList { key ->
            WordsOnPage().also { page ->
                page.scope = all.scope
                now.sets(page)
                page.hands = MarkingOnScreen(view, page.marking, page, { Letters.of(context) }) { now.bar(key) }
                page.marking.hear += {
                    page.marksChanged()
                    if (page.marking.isThere) all.marked = page else if (all.marked === page) all.marked = null
                }
            }
        }
        all
    }
    all.scope = rememberCoroutineScope()
    val its = Knows(opens, people, bar, pictures)
    SideEffect { all.each(its::sets) }
    DisposableEffect(all) { onDispose { all.ends() } }
    BackHandler(all.marked != null) { all.marked?.marking?.clear() }
    return all
}

private class Knows(private val opens: OpensWhat, private val people: PeopleOf, val bar: (String) -> MarkBar, private val pictures: Faces) {
    fun sets(page: WordsOnPage) {
        page.opens = opens
        page.people = people
        page.faces = pictures
    }
}

/**
 * Which part of a text a [WordsPiece] draws. Two that draw the same are equal, also when the text has grown elsewhere, so Compose skips this part then.
 *
 * @property key which text it is.
 * @property block the block of which it's a part, from the height [from] to [to].
 * @property piece names it among those of its text.
 */
@Immutable
class InText(val key: String, internal val block: LaidBlock, val piece: String, val from: Int, val to: Int) {
    val height get() = to - from

    /** The number of its block, see [Laid.placeOf]. */
    val number get() = block.number

    override fun equals(other: Any?) = other is InText && other.key == key && other.piece == piece && other.from == from && other.to == to && other.block.number == block.number &&
        other.block.block.javaClass == block.block.javaClass
    override fun hashCode() = key.hashCode() * 31 + piece.hashCode()
}

/** The part of this text that a [Piece] of it draws. */
fun Laid.part(key: String, piece: Piece) = InText(key, blocks[piece.at], piece.key, piece.from, piece.to)

/**
 * A piece of one of the texts of a list, as wide as its room and as high as it was measured.
 *
 * @param beside what TalkBack says behind the words, such as when they were said.
 */
@Composable
fun WordsPiece(texts: WordsInList, part: InText, beside: Words? = null, does: (OnWords) -> Unit) {
    val page = remember(texts, part.key) { texts.of(part.key) }
    DisposableEffect(texts, part.key) {
        texts.comes(part.key)
        onDispose { texts.goes(part.key) }
    }
    val number = part.block.number
    val hears by rememberUpdatedState(does)
    LaunchedEffect(page, part) {
        val laid = page.laid ?: return@LaunchedEffect
        val at = laid.placeOf(number)
        val its = laid.blocks.getOrNull(at) ?: return@LaunchedEffect
        if (its.drawn != null) return@LaunchedEffect
        withContext(Dispatchers.Default) { laid.make(at) }
        page.isBack(its)
    }
    val touched = Modifier.touched(page, part.piece, { at -> Hit(page.laid?.let { it.blocks.getOrNull(it.placeOf(number)) } ?: part.block, at.x, at.y + part.from) }) { hears(it) }
    val says = if (beside == null) Modifier else Modifier.semantics(mergeDescendants = true) { stateDescription = text(beside) }
    Box(says.then(touched).fillMaxWidth().height(with(LocalDensity.current) { part.height.toDp() }), propagateMinConstraints = true) {
        OneBlock(page, number, part.block.block, page.laid?.letters ?: rememberLetters(), part.from, part.to) { hears(it) }
    }
    LinkMenu(page, part.piece) { hears(it) }
}
