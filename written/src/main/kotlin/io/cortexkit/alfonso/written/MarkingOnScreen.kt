package io.cortexkit.alfonso.written

import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.content.res.TypedArray
import android.graphics.Canvas
import android.graphics.PointF
import android.graphics.Rect
import android.graphics.RectF
import android.graphics.drawable.Drawable
import android.view.ActionMode
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.Menu
import android.view.MenuItem
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.widget.Magnifier
import android.widget.PopupWindow
import androidx.core.view.size
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import kotlin.math.roundToInt

/**
 * What stands on the bar over marked words, besides "Copy", "Share" and "Select all".
 *
 * @property quotes takes the words into the message field. Only a chat has it.
 * @property inFront what a page adds before everything else, such as a note on these lines.
 * @property atEnd what a page adds behind everything else, for something that is rarely needed.
 */
class MarkBar(val quotes: ((String) -> Unit)? = null, val inFront: List<Own> = emptyList(), val atEnd: List<Own> = emptyList()) {
    class Own(val words: Sentence, val does: (from: Spot, to: Spot, words: String) -> Unit)
}

/** A part of the text that is on the screen now: a whole block, or a piece of one. */
interface PartOnScreen {
    val number: Long
    val drawn: Drawn?

    /** Which heights of the block it shows. */
    val from: Int
    val to: Int

    /** Where its upper left corner is, from that of the view, also when it has been scrolled out of sight. Null when it isn't there any more. */
    fun corner(): PointF?

    /** What of it can be seen, in the view. */
    fun seen(): RectF?

    /** Scrolls the page so far that this height of the part comes into sight. It can lie beyond the part, where the text goes on. */
    fun bring(height: Float)
}

/**
 * The hand's side of a [Marking]: Android's own handles, its magnifier and its floating bar.
 *
 * It asks nobody for a layout of its own. Where a handle stands comes from the lines that are drawn. It knows views and not Compose, so a list of either
 * kind can use it: the list says which parts are on the screen, and when they have moved.
 */
class MarkingOnScreen(private val view: View, val marking: Marking, private val around: Around, private val letters: () -> Letters, private val bar: () -> MarkBar) {
    private val parts = LinkedHashMap<Any, PartOnScreen>()
    private val context: Context = view.context
    private val density = view.resources.displayMetrics.density
    private val magnifier by lazy(LazyThreadSafetyMode.NONE) { Magnifier.Builder(view).build() }
    private var wasMagnified = false
    private var mode: ActionMode? = null

    /** The finger is on a handle or still down after the long press. */
    private var isHeld = false
    private var start: Handle? = null
    private var end: Handle? = null

    init {
        marking.color = style(android.R.attr.textColorHighlight) { it.getColor(0, marking.color) }
        marking.hear += ::changed
    }

    private fun <T> style(attribute: Int, read: (TypedArray) -> T): T {
        val values = context.obtainStyledAttributes(intArrayOf(attribute))
        return read(values).also { values.recycle() }
    }

    // Parts

    fun shows(key: Any, part: PartOnScreen) {
        parts[key] = part
        moved()
    }

    fun hides(key: Any) {
        parts.remove(key)
        moved()
    }

    /** The page was scrolled, or something wide in it was. */
    fun moved() {
        if (!marking.isThere) return
        place()
        mode?.invalidateContentRect()
    }

    /** The page is closed. */
    fun ends() {
        marking.hear.clear()
        marking.clear()
        finish()
    }

    private fun spotAt(x: Float, y: Float): Spot? {
        var best: PartOnScreen? = null
        var its = PointF()
        var least = Float.MAX_VALUE
        for (part in parts.values) {
            val corner = part.corner() ?: continue
            if (part.drawn?.texts?.isNotEmpty() != true) continue
            val far = maxOf(corner.y - y, y - corner.y - (part.to - part.from), 0f)
            if (far < least) {
                least = far
                best = part
                its = corner
            }
        }
        val part = best ?: return null
        // A finger below the last line of a piece means that line, and not one of the next piece.
        val height = (y - its.y).coerceIn(0f, (part.to - part.from - 1).toFloat()) + part.from
        return part.drawn?.letterAt(x - its.x, height, part.number, around)?.let { Spot(part.number, it.text, it.letter) }
    }

    /** Where this end stands in the view: x, and the upper and lower edge of its line. Null when it's out of sight. */
    internal fun caretOf(isEnd: Boolean): Caret? {
        val spot = (if (isEnd) marking.to else marking.from) ?: return null
        for (part in parts.values) {
            if (part.number != spot.block) continue
            val caret = part.drawn?.caret(spot.text, spot.letter, isEnd, part.number, around) ?: continue
            if (caret.top < part.from || caret.top >= part.to) continue
            val corner = part.corner() ?: continue
            val seen = part.seen() ?: continue
            val top = caret.top - part.from + corner.y
            val bottom = caret.bottom - part.from + corner.y
            // The handle hangs below the line, so that's the edge that has to be seen.
            return Caret(caret.x + corner.x, top.roundToInt(), bottom.roundToInt(), caret.isSeen && bottom > seen.top && bottom <= seen.bottom + 1, caret.isFromRight)
        }
        return null
    }

    // The finger that marks

    /** A long press. False when there's no word. */
    fun begin(x: Float, y: Float): Boolean {
        val spot = spotAt(x, y) ?: return false
        isHeld = true
        if (!begin(spot)) {
            isHeld = false
            return false
        }
        view.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
        return true
    }

    /** Marks the word at this place without a finger, for TalkBack. */
    fun begin(spot: Spot): Boolean {
        now?.takeIf { it !== this }?.marking?.clear()
        now = this
        val begins = marking.begin(spot)
        // Where there's no word nothing is marked, and the next tap has no marking to end.
        if (!marking.isThere) now = null
        return begins
    }

    /** It goes on, and takes whole words with it. */
    fun reaches(x: Float, y: Float) {
        atEdge(y) { spotAt(x, y)?.let(marking::reaches) }
        spotAt(x, y)?.let(marking::reaches)
    }

    fun lifts() {
        isHeld = false
        scrolls = null
        if (marking.isThere) place()
        showBar()
    }

    // Dragging to the edge

    private var scrolls: (() -> Unit)? = null
    private var isScrolling = false

    /** Near the edge of what can be seen of the text the page goes on, and the finger marks what comes. */
    private fun atEdge(y: Float, again: () -> Unit) {
        val reach = EDGE * density
        val seen = parts.values.mapNotNull { part -> part.seen()?.takeIf { !it.isEmpty }?.let { part to it } }
        val lowest = seen.maxByOrNull { it.second.bottom }
        val highest = seen.minByOrNull { it.second.top }
        val step = STEP * density
        val (part, height) = when {
            lowest != null && y > lowest.second.bottom - reach -> lowest.first to lowest.second.bottom + step
            highest != null && y < highest.second.top + reach -> highest.first to highest.second.top - step
            else -> null to 0f
        }
        scrolls = if (part == null) null else {
            {
                part.corner()?.let { part.bring(height - it.y) }
                again()
            }
        }
        if (scrolls != null && !isScrolling) {
            isScrolling = true
            view.postOnAnimation(goesOn)
        }
    }

    private val goesOn = object : Runnable {
        override fun run() {
            val scroll = scrolls
            isScrolling = scroll != null
            if (scroll == null) return
            // Whether there's still an edge is found out anew with the places after this step.
            scroll()
            view.postOnAnimationDelayed(this, PAUSE)
        }
    }

    // Handles and bar

    private fun changed() {
        if (!marking.isThere) return finish()
        place()
        if (isHeld) mode?.hide(ActionMode.DEFAULT_HIDE_DURATION.toLong()) else showBar()
        mode?.invalidateContentRect()
    }

    private fun finish() {
        if (now === this) now = null
        isHeld = false
        scrolls = null
        start?.dismiss()
        end?.dismiss()
        start = null
        end = null
        if (wasMagnified) magnifier.dismiss()
        mode?.let {
            mode = null
            it.finish()
        }
    }

    private fun place() {
        if (!view.isAttachedToWindow) return
        (start ?: Handle(isEnd = false).also { start = it }).place(caretOf(isEnd = false))
        (end ?: Handle(isEnd = true).also { end = it }).place(caretOf(isEnd = true))
    }

    private fun showBar() {
        if (!marking.isThere) return
        val mode = mode
        if (mode == null) {
            this.mode = view.startActionMode(actions, ActionMode.TYPE_FLOATING)
        } else {
            mode.hide(0)
            mode.invalidateContentRect()
        }
    }

    private val actions = object : ActionMode.Callback2() {
        private var own = emptyList<MarkBar.Own>()
        var shown: Menu? = null

        override fun onCreateActionMode(mode: ActionMode, menu: Menu): Boolean {
            val bar = bar()
            shown = menu
            own = bar.inFront + bar.atEnd
            bar.inFront.forEachIndexed { at, one -> menu.add(Menu.NONE, FIRST_OWN + at, at, letters().texts.write(one.words)) }
            fun add(id: Int, words: String) {
                menu.add(Menu.NONE, id, menu.size, words).setShowAsAction(MenuItem.SHOW_AS_ACTION_IF_ROOM)
            }
            fun add(id: Int, words: Int) = add(id, letters().string(words))
            // Both are for another app.
            if (WaysOut.areOpen) add(android.R.id.copy, R.string.copy)
            if (bar.quotes != null) add(QUOTE, R.string.written_quote)
            if (WaysOut.areOpen && marking.text?.canBeShared == true) add(android.R.id.shareText, R.string.written_share)
            add(android.R.id.selectAll, R.string.written_select_all)
            bar.atEnd.forEachIndexed { at, one -> add(FIRST_OWN + bar.inFront.size + at, letters().texts.write(one.words)) }
            return true
        }

        override fun onPrepareActionMode(mode: ActionMode, menu: Menu) = false

        override fun onActionItemClicked(mode: ActionMode, item: MenuItem): Boolean {
            val words = marking.words()
            when (val id = item.itemId) {
                android.R.id.selectAll -> return true.also { marking.all() }
                android.R.id.copy -> copy(context, words)
                android.R.id.shareText -> share(words)
                QUOTE -> bar().quotes?.invoke(words)
                else -> own.getOrNull(id - FIRST_OWN)?.does?.invoke(marking.from ?: return false, marking.to ?: return false, words) ?: return false
            }
            marking.clear()
            return true
        }

        override fun onDestroyActionMode(mode: ActionMode) {
            if (this@MarkingOnScreen.mode == null) return
            this@MarkingOnScreen.mode = null
            marking.clear()
        }

        override fun onGetContentRect(mode: ActionMode, view: View, bounds: Rect) {
            val from = caretOf(isEnd = false)?.takeIf { it.isSeen }
            val to = caretOf(isEnd = true)?.takeIf { it.isSeen }
            val isOneLine = from != null && to != null && from.top == to.top
            bounds.set(
                if (isOneLine) minOf(from.x, to.x).roundToInt() else 0, from?.top ?: 0,
                if (isOneLine) maxOf(from.x, to.x).roundToInt() else view.width, to?.let { it.bottom + (end?.tall ?: 0) } ?: view.height,
            )
        }
    }

    private fun share(words: String) {
        val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, words)
        context.startActivity(Intent.createChooser(send, null).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    }

    /** One of the two handles, in a small window of its own: so it lies over everything and can be held also where it hangs over something else. */
    @SuppressLint("ViewConstructor", "ClickableViewAccessibility") // TalkBack marks with the actions of the block.
    internal inner class Handle(private val isEnd: Boolean) : View(context) {
        private val atLeft = style(android.R.attr.textSelectHandleLeft) { it.getDrawable(0) }
        private val atRight = style(android.R.attr.textSelectHandleRight) { it.getDrawable(0) }
        private var isTurned = false
        private val shown: Drawable? get() = if (isEnd == isTurned) atLeft else atRight
        private val wide get() = shown?.intrinsicWidth ?: 0
        val tall get() = shown?.intrinsicHeight ?: 0

        /** A finger needs more room than the handle has. */
        private val beside get() = maxOf(0, (FINGER * density).roundToInt() - wide) / 2
        private val window = PopupWindow(this).apply {
            isClippingEnabled = false
            isSplitTouchEnabled = true
            windowLayoutType = WindowManager.LayoutParams.TYPE_APPLICATION_SUB_PANEL
            setBackgroundDrawable(null)
            animationStyle = 0
        }

        /** From the finger to the middle of the line that it means. */
        private var toLineX = 0f
        private var toLineY = 0f

        fun place(caret: Caret?) {
            // While a finger holds it, it stays, also when the page scrolls below it for a moment.
            if (caret == null || !caret.isSeen) return if (isHeld) Unit else dismiss()
            if (caret.isFromRight != isTurned) {
                isTurned = caret.isFromRight
                invalidate()
            }
            // Android's pictures have their tip at three quarters of the left one, and at one quarter of the right one.
            val tip = if (shown === atLeft) wide * 3 / 4 else wide / 4
            val at = IntArray(2)
            view.getLocationInWindow(at)
            val x = at[0] + caret.x.roundToInt() - tip - beside
            val y = at[1] + caret.bottom
            val width = wide + 2 * beside
            val height = maxOf(tall, (FINGER * density).roundToInt())
            if (window.isShowing) window.update(x, y, width, height)
            else {
                window.width = width
                window.height = height
                window.showAtLocation(view, Gravity.NO_GRAVITY, x, y)
            }
        }

        fun dismiss() = window.dismiss()

        override fun onDraw(canvas: Canvas) {
            val shown = shown ?: return
            shown.setBounds(beside, 0, beside + wide, tall)
            shown.draw(canvas)
        }

        override fun onTouchEvent(event: MotionEvent): Boolean {
            val at = IntArray(2)
            view.getLocationOnScreen(at)
            holds(event.actionMasked, event.rawX - at[0], event.rawY - at[1])
            return true
        }

        /** @param x and [y] the finger in the view. */
        fun holds(action: Int, x: Float, y: Float) {
            when (action) {
                MotionEvent.ACTION_DOWN -> {
                    val caret = caretOf(isEnd) ?: return
                    isHeld = true
                    toLineX = caret.x - x
                    toLineY = (caret.top + caret.bottom) / 2f - y
                    mode?.hide(ActionMode.DEFAULT_HIDE_DURATION.toLong())
                }
                MotionEvent.ACTION_MOVE -> {
                    fun follows() {
                        spotAt(x + toLineX, y + toLineY)?.let { marking.moves(isEnd, it) }
                    }
                    atEdge(y + toLineY, ::follows)
                    follows()
                    caretOf(isEnd)?.let {
                        magnifier.show(x + toLineX, (it.top + it.bottom) / 2f)
                        wasMagnified = true
                    }
                    mode?.hide(ActionMode.DEFAULT_HIDE_DURATION.toLong())
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    if (wasMagnified) magnifier.dismiss()
                    lifts()
                }
            }
        }
    }

    /** What stands on the bar, as long as it's there. */
    internal val menu: Menu? get() = actions.shown.takeIf { mode != null }

    internal fun handle(isEnd: Boolean): Handle? = if (isEnd) end else start

    companion object {
        /** Only one text has something marked. For the main thread. It's null again when the marking ends, and at the latest when its page does. */
        @SuppressLint("StaticFieldLeak")
        internal var now: MarkingOnScreen? = null

        private const val QUOTE = 1
        private const val FIRST_OWN = 100

        // In dp
        private const val FINGER = 48f
        private const val EDGE = 40f
        private const val STEP = 72f

        /** In milliseconds, between two steps of the page. */
        private const val PAUSE = 60L
    }
}
