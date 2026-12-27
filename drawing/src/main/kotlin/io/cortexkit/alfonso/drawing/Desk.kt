package io.cortexkit.alfonso.drawing

import android.graphics.Bitmap
import android.graphics.Canvas
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.IntSize
import androidx.core.graphics.withTranslation
import java.io.File
import java.io.IOException
import kotlin.math.ceil
import kotlin.math.floor
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.isActive
import kotlinx.coroutines.withContext

/** The small panel over the bar that is open. */
internal enum class Panel { Widths, Inks }

/** What was drawn last, for somebody who can't see it. [count] tells two of the same sort apart. */
@Immutable
internal data class Added(val sort: Sort, val count: Int) {
    enum class Sort { Line, Marker, Arrow, Box, Cover, Text }
}

/** @property isNotShown the photo can't be read at all, and otherwise the drawing couldn't be saved. */
@Immutable
internal data class Trouble(val isNotShown: Boolean)

/** A text whose field is open. [slot] is null for a new one. */
@Stable
internal class Writes(val slot: Int?, val at: Spot, val room: Int, val field: TextFieldState)

/** A photo in the size of the screen, with the size that it really has. */
@Immutable
internal class Shown(val bitmap: Bitmap, val paper: Paper)

/** @throws IOException when Android can't read it. */
internal fun shown(photo: File): Shown = Shown(photoOf(photo, LARGEST_SHOWN, isChanged = false), headerOf(photo).paper)

/** Four megapixels at most, so it stays sharp when somebody makes it a little larger, and takes 16 MB. */
private const val LARGEST_SHOWN = 2_048

/** What Android keeps of a board: [bytes], and a file with the drawing when it was too large for that. */
internal class Kept(val file: String, val isInFile: Boolean, val bytes: ByteArray)

/**
 * The board: what lies on it, what the finger is doing on it, and what is chosen in its bar. Everything here happens on the main thread, but
 * reading and making a picture.
 *
 * @param isSheet there's no photo below the drawing.
 * @param kept what was there before Android had ended the app.
 */
@Stable
internal class Desk(val isSheet: Boolean, private val keeper: Keeper, private var kept: Kept?) : Looking(), Means {
    private val painter = Painter()
    val letters: Letters get() = painter
    private val file = kept?.file ?: keeper.large.newName()
    private val work: CoroutineDispatcher = Keeper.work.asCoroutineDispatcher()

    /** False until the photo and what was kept are read. */
    var isReady by mutableStateOf(false)
        private set
    var photo by mutableStateOf<Shown?>(null)
        private set

    /** For a sheet it's as large as the room between the bars was when somebody began to draw. */
    var paper by mutableStateOf<Paper?>(null)
        private set
    var drawing by mutableStateOf(Drawing())
        private set
    var chosen by mutableStateOf(Chosen.first(isSheet))
        private set
    var panel by mutableStateOf<Panel?>(null)
    var writes by mutableStateOf<Writes?>(null)
        private set
    var added by mutableStateOf<Added?>(null)
        private set
    var trouble by mutableStateOf<Trouble?>(null)
        private set
    var isSaving by mutableStateOf(false)
        private set

    /** So many pixels a finger can move and still have stood still, and so far beside its letters it finds a text. */
    var still = 24f
    var reach = 30f

    // ---- Coming and going ----

    suspend fun opens(from: File?, into: File) {
        if (isReady) return
        val before = kept
        try {
            val (restored, isLost) = withContext(work) {
                Making.deletesBegun(into)
                val saved = before?.let { Saved.read(it.bytes) }
                // The words that were being written are in the page's state in any case.
                val large = if (before?.isInFile == true) keeper.large.read(before.file)?.let(Saved::read) else null
                val isLost = before?.isInFile == true && large == null
                val all = when {
                    large != null -> Saved(large.paper, large.drawing, saved?.unfinished)
                    // The text that was being written belonged to a drawing that is gone, so it stays as a new one.
                    isLost && saved != null -> Saved(saved.paper, saved.drawing, saved.unfinished?.copy(slot = null))
                    else -> saved
                }
                Triple(from?.let(::shown), all, keeper.lastUsed(isSheet)) to isLost
            }
            val (shown, saved, used) = restored
            // Only now: the file of a board that comes back is among them.
            if (before == null) keeper.large.deleteAll()
            begins(shown, saved, used)
            if (isLost) trouble = Trouble(isNotShown = false)
        } catch (_: IOException) {
            trouble = Trouble(isNotShown = true)
        } catch (_: OutOfMemoryError) {
            trouble = Trouble(isNotShown = true)
        }
    }

    fun begins(shown: Shown?, saved: Saved?, used: Chosen?) {
        photo = shown
        paper = shown?.paper ?: saved?.paper
        if (saved != null) drawing = saved.drawing
        // Somebody can have chosen another tool while the photo was still being read.
        if (used != null && chosen == Chosen.first(isSheet)) chosen = used
        kept = null
        isReady = true
        saved?.unfinished?.let { opensText(it.slot, it.at, it.room, it.text) }
    }

    fun keeps(): Kept? {
        kept?.let { return it }
        if (!isReady) return null
        val unfinished = writes?.let { Unfinished(it.slot, it.at, it.room, it.field.text.toString()) }
        val isLarge = Saved.size(drawing) > MOST_IN_STATE
        return Kept(file, isLarge, Saved(paper, if (isLarge) Drawing() else drawing, unfinished).written())
    }

    private fun writesDown() {
        val now = drawing
        val on = paper
        if (Saved.size(now) > MOST_IN_STATE) keeper.large.write(file) { Saved(on, now, null).written() }
    }

    /** The page is closed for good. */
    fun leaves() = keeper.large.delete(file)

    val isAnything get() = paper?.let { drawing.isAnything(it, painter) } == true

    /**
     * Makes the new picture.
     *
     * @return null when it couldn't be made, or when the page was gone before it was finished. Then there's no new file.
     */
    suspend fun makes(from: File?, into: File, memory: Long): DrawnPicture? {
        drops()
        val marks = drawing.marks
        val sheet = paper
        isSaving = true
        trouble = null
        panel = null
        try {
            // Not given up in the middle: whoever does that has a file that nobody knows of.
            val made = withContext(work + NonCancellable) {
                try {
                    Making(memory).make(from, sheet, marks, into)
                } catch (_: IOException) {
                    null
                } catch (_: OutOfMemoryError) {
                    null
                }
            }
            if (!currentCoroutineContext().isActive) {
                if (made != null) Keeper.work.execute { made.file.delete() }
                return null
            }
            if (made == null) trouble = Trouble(isNotShown = false)
            return made
        } finally {
            isSaving = false
        }
    }

    // ---- The bar ----

    /** The chosen tool a second time opens its widths. The box opens them at once, because among them is how to cover something. */
    fun taps(tool: Tool) {
        endsWriting()
        panel = when {
            tool == chosen.tool && panel == Panel.Widths -> null
            tool == chosen.tool || tool == Tool.Box -> Panel.Widths
            else -> null
        }
        uses(chosen.copy(tool = tool))
    }

    fun tapsInk() {
        panel = if (panel == Panel.Inks) null else Panel.Inks
    }

    /** A color or a width. It counts for a text that is being written, too. */
    fun takes(next: Chosen) {
        panel = null
        uses(next)
    }

    /** The outline or the cover. The panel stays, because an outline still has its widths. */
    fun covers(isCover: Boolean) = uses(chosen.copy(isCover = isCover))

    private fun uses(next: Chosen) {
        if (next == chosen) return
        chosen = next
        keeper.use(next, isSheet)
    }

    fun undo() {
        drops()
        endsWriting()
        val step = drawing.last ?: return
        drawing = drawing.undo()
        paintsAnew(step.touched)
        writesDown()
    }

    fun redo() {
        drops()
        endsWriting()
        val step = drawing.next ?: return
        drawing = drawing.redo()
        paintsAnew(step.touched)
        writesDown()
    }

    // ---- What is finished ----

    /** The whole paper in the size in which it fits, and the visible part in the size in which it's seen when that's a larger one. */
    private var whole: Finished? = null
    private var sharp: Finished? = null

    /** A text that is being moved or written, which is drawn elsewhere. */
    private var hidden: Int? = null

    /** Changes when one of the pictures has changed. */
    var painted by mutableIntStateOf(0)
        private set

    /** The picture for this view. While two fingers move the photo it's the one of the whole paper, made larger. */
    fun finished(view: View): Finished? = sharp?.takeIf { it.view == view } ?: whole

    private fun seen() = drawing.slots.mapIndexedNotNull { slot, mark -> mark.takeIf { slot != hidden } }

    override fun fits(paper: Paper, page: IntSize, room: Room) {
        // What is being drawn has places on a page that isn't there any more.
        if (frame != null && frame != Frame(paper, room)) live = null
        super.fits(paper, page, room)
    }

    /** @return the paper of a sheet. It's as large as the room until something was done on it, and stays as it is from then on. */
    fun cuts(room: Room): Paper? {
        if (isSheet && isReady && drawing.steps.isEmpty() && writes == null && live == null && room.width > 0 && room.height > 0) {
            val cut = Paper(room.width, room.height)
            if (cut != paper) paper = cut
        }
        return paper
    }

    override fun rests() {
        val frame = frame ?: return
        val view = view ?: return
        fun anew(before: Finished?, view: View): Finished {
            val room = view.roomOf(frame.paper, page.width, page.height)
            if (before != null && before.view == view && before.room == room) return before
            // Ten megabytes on a large screen, and after each pinch there's another one. What Android still draws of it stays there until then.
            before?.bitmap?.recycle()
            return Finished(view, room, painter).also { new -> for (mark in seen()) new.add(mark) }
        }
        whole = anew(whole, frame.fit)
        if (view == frame.fit) {
            sharp?.bitmap?.recycle()
            sharp = null
        } else sharp = anew(sharp, view)
        painted++
    }

    private fun paintsAnew(marks: List<Mark>) {
        if (marks.isEmpty()) return
        val area = marks.map { it.area(painter) }.reduce(Area::with)
        val seen = seen()
        whole?.again(seen, area)
        sharp?.again(seen, area)
        painted++
    }

    private fun hides(slot: Int?) {
        val before = hidden
        if (before == slot) return
        hidden = slot
        paintsAnew(listOfNotNull(before, slot).mapNotNull { drawing.slots.getOrNull(it) })
    }

    private fun adds(mark: Mark, sort: Added.Sort) {
        // Beside the photo. It can't be seen, so it's no step that somebody could take back.
        if (paper?.let { mark.area(painter).touches(it.area) } != true) return
        drawing = drawing.add(mark)
        whole?.add(mark)
        sharp?.add(mark)
        painted++
        added = Added(sort, (added?.count ?: 0) + 1)
        writesDown()
    }

    // ---- What is being drawn ----

    private class Growing(val points: GrowingPoints, val path: LinePath)

    private fun Growing.goesTo(spot: Spot): Boolean {
        if (!points.add(spot)) return false
        path.follows(points.size, points::x, points::y, view!!)
        return true
    }

    private var growing: Growing? = null

    /** For a line only its look: its points are in [growing] until it's finished. */
    private var live: Mark? = null
        set(mark) {
            field = mark
            if (mark == null) growing = null
            liveRoom = if (mark == null) null else roomFor(growing?.points?.area?.larger((mark as Mark.Line).lineWidth / 2) ?: mark.area(painter))
            liveChanged++
        }

    /** The part of the page that has to be drawn anew for it. */
    var liveRoom by mutableStateOf<Room?>(null)
        private set

    /** Changes with each new point. */
    var liveChanged by mutableIntStateOf(0)
        private set

    /** In steps, so that a line that grows needs a new place only now and then. */
    private fun roomFor(area: Area): Room? {
        val view = view ?: return null
        val paper = view.roomOf(paper ?: return null, page.width, page.height)
        fun down(at: Float) = floor((at - 2) / STEP).toInt() * STEP
        fun up(at: Float) = ceil((at + 2) / STEP).toInt() * STEP
        val room = Room(
            maxOf(paper.left, down(view.x(area.left))), maxOf(paper.top, down(view.y(area.top))),
            minOf(paper.right, up(view.x(area.right))), minOf(paper.bottom, up(view.y(area.bottom))),
        )
        return room.takeIf { it.width > 0 && it.height > 0 }
    }

    /** Draws what is being drawn, on a canvas for [room]. */
    fun drawsLive(canvas: Canvas, room: Room) {
        val mark = live ?: return
        val view = view ?: return
        val now = growing
        canvas.withTranslation(-room.left.toFloat(), -room.top.toFloat()) {
            if (now != null && mark is Mark.Line) painter.line(this, now.path, mark.ink, mark.lineWidth, mark.isMarker, view) else painter.draw(this, mark, view)
        }
    }

    // ---- The fingers ----

    private var from: Spot? = null

    /** The text that the finger has found, and whether it has moved since. */
    private var grabbed: Int? = null
    private var isMoved = false

    /** What it was put down with. Another finger can press something in the bar meanwhile. */
    private var held = chosen

    /** This touch only ends the writing. */
    private var onlyEnds = false

    override fun begins(x: Float, y: Float) {
        val spot = view?.spot(x, y) ?: return
        panel = null
        trouble = null
        onlyEnds = writes != null
        if (onlyEnds) return
        from = spot
        held = chosen
        isMoved = false
        grabbed = null
        when (held.tool) {
            Tool.Pen, Tool.Marker -> {
                growing = Growing(GrowingPoints(), LinePath()).also { it.goesTo(spot) }
                live = Mark.Line(held.ink, held.width, held.tool == Tool.Marker, NO_POINTS)
            }
            Tool.Text -> grabbed = drawing.textAt(spot, reach / view!!.scale, painter)
            Tool.Arrow, Tool.Box -> Unit
        }
    }

    override fun goesOn(x: Float, y: Float) {
        val from = from ?: return
        val view = view ?: return
        val spot = view.spot(x, y)
        if (from.to(spot) * view.scale > still) isMoved = true
        when (held.tool) {
            Tool.Pen, Tool.Marker -> {
                if (growing?.goesTo(spot) != true) return
                live = live
            }
            Tool.Arrow -> live = Mark.Arrow(held.ink, held.width, from, spot)
            Tool.Box -> live = Mark.Box(held.ink, held.width, from, spot, held.isCover)
            Tool.Text -> grabbed?.takeIf { isMoved }?.let { slot ->
                hides(slot)
                live = movedText(slot, from, spot)
            }
        }
    }

    override fun ends() {
        if (onlyEnds) {
            onlyEnds = false
            return endsWriting()
        }
        val from = from ?: return
        val mark = live
        val line = growing
        this.from = null
        live = null
        when (held.tool) {
            Tool.Pen, Tool.Marker ->
                if (line != null && mark is Mark.Line) adds(mark.copy(points = line.points.finished()), if (mark.isMarker) Added.Sort.Marker else Added.Sort.Line)
            // A tap makes none of these two.
            Tool.Arrow -> if (isMoved && mark != null) adds(mark, Added.Sort.Arrow)
            Tool.Box -> if (isMoved && mark is Mark.Box) adds(mark, if (mark.isCover) Added.Sort.Cover else Added.Sort.Box)
            Tool.Text -> {
                val slot = grabbed
                when {
                    slot == null -> if (!isMoved) opensNewText(from)
                    mark is Mark.Writing -> {
                        changes(slot, mark)
                        hides(null)
                    }
                    else -> (drawing.slots[slot] as Mark.Writing).let {
                        // The field looks like the text, and what is chosen now changes it.
                        uses(chosen.copy(ink = it.ink, width = it.width))
                        opensText(slot, it.at, it.room, it.text)
                    }
                }
            }
        }
    }

    override fun drops() {
        onlyEnds = false
        from = null
        live = null
        if (writes == null) hides(null)
    }

    // ---- Texts ----

    /** Moved as far as the finger. Its middle stays on the paper, so that nobody loses it. */
    private fun movedText(slot: Int, from: Spot, to: Spot): Mark.Writing? {
        val text = drawing.slots[slot] as? Mark.Writing ?: return null
        val paper = paper ?: return null
        val (wide, high) = painter.sizeOf(text)
        val x = (text.at.x + to.x - from.x).toFloat().coerceIn(-wide / 2, paper.wide - wide / 2)
        val y = (text.at.y + to.y - from.y).toFloat().coerceIn(-high / 2, paper.high - high / 2)
        return text.copy(at = Spot(x.toInt(), y.toInt()))
    }

    /** The finger is at the beginning of the text and in the middle of its height. Near the right edge it begins further left, or it would have no room. */
    private fun opensNewText(spot: Spot) {
        val paper = paper ?: return
        if (spot !in paper.area) return
        val high = chosen.width.letters * 1.2f
        val x = minOf(spot.x, paper.wide - (LEAST_ROOM * ONE).toInt()).coerceAtLeast(0)
        val y = (spot.y - high / 2).coerceIn(0f, maxOf(0f, paper.high - high)).toInt()
        opensText(null, Spot(x, y), maxOf(paper.wide - x - ONE / 50, ONE / 10), "")
    }

    private fun opensText(slot: Int?, at: Spot, room: Int, text: String) {
        writes = Writes(slot, at, room, TextFieldState(text))
        hides(slot)
    }

    fun endsWriting() {
        val its = writes ?: return
        writes = null
        val text = its.field.text.toString().trimEnd()
        val mark = if (text.isBlank()) null else Mark.Writing(chosen.ink, chosen.width, its.at, its.room, text)
        if (its.slot != null) changes(its.slot, mark) else if (mark != null) adds(mark, Added.Sort.Text)
        hides(null)
    }

    private fun changes(slot: Int, to: Mark.Writing?) {
        val next = drawing.change(slot, to)
        if (next === drawing) return
        val step = next.last!!
        drawing = next
        paintsAnew(step.touched)
        writesDown()
    }

    private companion object {
        /** Android ends an app that wants to keep more than about a megabyte for all of its pages together. */
        const val MOST_IN_STATE = 64 * 1024
        const val STEP = 64
        const val LEAST_ROOM = 0.35f
        val NO_POINTS = Points(IntArray(0))
    }
}
