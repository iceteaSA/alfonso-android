package io.cortexkit.alfonso.page

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.Configuration
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import io.cortexkit.alfonso.design.R as Design
import io.cortexkit.alfonso.design.TextLook

/** The bar at the top, the page or a message below it, and the lines at the bottom. It's made anew when the colors of the phone change. */
@SuppressLint("ViewConstructor") // No layout file ever makes one.
internal class PageScreen(context: Context, title: String, detail: String, isOfDemo: Boolean, private val actions: Actions) : LinearLayout(context) {
    interface Actions {
        fun source()
        fun more(anchor: View)
        fun close()
        fun fully()
        fun stop()
        fun leavesDemo()
    }

    private val look = PageLook(context)
    private val middle = FrameLayout(context)
    private val notes = LinearLayout(context).apply { orientation = VERTICAL }
    private lateinit var detail: TextView
    private val demo = if (isOfDemo) demoLine() else null

    init {
        orientation = VERTICAL
        setBackgroundColor(look.color(Design.color.paper))
        demo?.let { addView(it, LayoutParams(MATCH_PARENT, WRAP_CONTENT)) }
        addView(bar(title, detail, canGiveOut = !isOfDemo))
        addView(line())
        addView(choice())
        addView(line())
        addView(middle, LayoutParams(MATCH_PARENT, 0, 1f))
        addView(notes)
        setOnApplyWindowInsetsListener { _, insets ->
            @Suppress("DEPRECATION") // The newer ones need Android 11. These also hold the keyboard, for a page with fields.
            setPadding(insets.systemWindowInsetLeft, insets.systemWindowInsetTop, insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
            demo?.goesToEdges(insets.systemWindowInsetLeft, insets.systemWindowInsetRight)
            insets
        }
        @Suppress("DEPRECATION")
        systemUiVisibility = SYSTEM_UI_FLAG_LAYOUT_STABLE or SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
    }

    private fun line() = View(context).apply {
        setBackgroundColor(look.color(Design.color.hairline))
        layoutParams = LayoutParams(MATCH_PARENT, look.size(Design.dimen.hairline_width).coerceAtLeast(1))
    }

    /** The same line as above every other page of the demo, see `DemoLine` in ui/. Its words grow less than others, so that there's room for the page. */
    private fun demoLine(): LinearLayout {
        val configuration = Configuration(resources.configuration).apply { fontScale = fontScale.coerceAtMost(LARGEST_IN_LINE) }
        val look = PageLook(context.createConfigurationContext(configuration))
        return LinearLayout(context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setBackgroundColor(look.color(Design.color.wash))
            addView(look.text(TextLook.toolDetail, Design.color.soft, context.getString(R.string.page_demo)), LayoutParams(0, WRAP_CONTENT, 1f).apply { setMargins(0, look.dp(8), 0, look.dp(8)) })
            addView(look.button(R.string.page_demo_leave, TextLook.label, Design.color.ink, height = look.dp(40)) { actions.leavesDemo() }, LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        }
    }

    /** The page keeps clear of a camera at its side, and the color of the line goes on below it. */
    private fun LinearLayout.goesToEdges(left: Int, right: Int) {
        setPadding(left + look.dp(18), 0, right + look.dp(2), 0)
        layoutParams = (layoutParams as LayoutParams).apply {
            leftMargin = -left
            rightMargin = -right
        }
    }

    private fun bar(title: String, detail: String, canGiveOut: Boolean) = LinearLayout(context).apply {
        gravity = Gravity.CENTER_VERTICAL
        setPadding(look.dp(18), look.dp(12), look.dp(16), look.dp(12))
        clipToPadding = false
        addView(ImageView(context).apply { setImageResource(R.drawable.page_file) }, LayoutParams(look.dp(24), look.dp(24)))
        val words = LinearLayout(context).apply {
            orientation = VERTICAL
            addView(look.text(TextLook.pageTitle, Design.color.ink, title).oneLine().apply { isAccessibilityHeading = true })
            this@PageScreen.detail = look.text(TextLook.toolDetail, Design.color.soft, detail).oneLine()
            addView(this@PageScreen.detail, LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { topMargin = look.dp(2) })
        }
        addView(words, LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = look.dp(10); marginEnd = look.dp(12) })
        val round = look.size(Design.dimen.round_button)
        // Behind it are only the ways to another app and to the phone's files.
        if (canGiveOut) addView(look.roundButton(R.drawable.page_more, R.string.page_more, actions::more), LayoutParams(round, round))
        addView(look.roundButton(R.drawable.page_close, R.string.page_leave) { actions.close() }, LayoutParams(round, round).apply { marginStart = look.dp(12) })
    }

    private fun TextView.oneLine() = apply {
        isSingleLine = true
        ellipsize = android.text.TextUtils.TruncateAt.MIDDLE
    }

    private fun choice() = LinearLayout(context).apply {
        setPadding(look.dp(18), 0, look.dp(18), look.dp(10))
        val height = look.dp(34)
        val page = look.button(R.string.page_page, TextLook.smallButton, Design.color.ink, Design.color.chosen, Design.color.soft, height) { }
        page.isSelected = true
        addView(page, LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        val source = look.button(R.string.page_source, TextLook.smallButton, Design.color.soft, Design.color.card, Design.color.hairline, height) { actions.source() }
        addView(source, LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { marginStart = look.dp(8) })
    }

    fun showDetail(words: String) {
        detail.text = words
    }

    /** Puts the page itself there, also when it comes from an earlier screen. */
    fun showPage(page: View) {
        (page.parent as? ViewGroup)?.removeView(page)
        middle.removeAllViews()
        middle.addView(page, MATCH_PARENT, MATCH_PARENT)
    }

    fun showPreparing(computer: String) = message(null, context.getString(R.string.page_preparing, computer), null, null)

    fun showMessage(title: Int, detail: String?, tryAgain: (() -> Unit)?) = message(title, null, detail, tryAgain)

    private fun message(title: Int?, waiting: String?, detail: String?, tryAgain: (() -> Unit)?) {
        middle.removeAllViews()
        notes.removeAllViews()
        val inside = LinearLayout(context).apply {
            orientation = VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(look.dp(32), 0, look.dp(32), look.dp(40))
            if (waiting != null) {
                addView(ProgressBar(context).apply { indeterminateTintList = android.content.res.ColorStateList.valueOf(look.color(Design.color.soft)) }, LayoutParams(look.dp(28), look.dp(28)))
                addView(look.text(TextLook.second, Design.color.soft, waiting).centered(), LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { topMargin = look.dp(14) })
            }
            if (title != null) addView(look.text(TextLook.cardTitle, Design.color.ink, context.getString(title)).centered())
            if (detail != null) addView(look.text(TextLook.second, Design.color.soft, detail).centered(), LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { topMargin = look.dp(6) })
            if (tryAgain != null) {
                val again = look.button(R.string.page_try_again, TextLook.smallButton, Design.color.ink, Design.color.card, Design.color.hairline, look.size(Design.dimen.round_button), tryAgain)
                addView(again, LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { topMargin = look.dp(18) })
            }
        }
        middle.addView(inside, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.CENTER))
    }

    private fun TextView.centered() = apply { gravity = Gravity.CENTER }

    fun showNotes(list: List<PageNote>) {
        notes.removeAllViews()
        if (list.isEmpty()) return
        notes.addView(line())
        notes.setPadding(0, 0, 0, 0)
        for (note in list) {
            when (note) {
                PageNote.NoAnswer -> note(context.getString(R.string.page_no_answer), R.string.page_stop, actions::stop)
                PageNote.Lighter -> note(context.getString(R.string.page_lighter), R.string.page_run_fully, actions::fully)
                PageNote.OldWebView -> note(context.getString(R.string.page_old))
                PageNote.NotKeptApart -> note(context.getString(R.string.page_not_apart))
                is PageNote.Said -> note(note.sentence)
                is PageNote.LeftOut -> note(note.sentence)
            }
        }
    }

    private fun note(words: String, action: Int? = null, press: () -> Unit = {}) {
        val row = LinearLayout(context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(look.dp(18), 0, look.dp(18 - 16).takeIf { action != null } ?: look.dp(18), 0)
            val text = look.text(TextLook.toolDetail, Design.color.soft, words)
            text.setPadding(0, look.dp(12), 0, look.dp(12))
            addView(text, LayoutParams(0, WRAP_CONTENT, 1f))
            // Its own space to the side makes it large enough for a finger, and its words end where the text above ends.
            if (action != null) addView(look.button(action, TextLook.option, Design.color.ink, height = look.dp(44), press = press), LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        }
        notes.addView(row, LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }
}

/** How much larger than usual the words of the line get at most. The line above the other pages has the same limit, `barDensity` in ui/. */
private const val LARGEST_IN_LINE = 1.3f
