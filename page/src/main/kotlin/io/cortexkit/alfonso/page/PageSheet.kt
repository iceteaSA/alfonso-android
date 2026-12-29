package io.cortexkit.alfonso.page

import android.app.Dialog
import android.content.Context
import android.os.SystemClock
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import io.cortexkit.alfonso.design.Face
import io.cortexkit.alfonso.design.R as Design
import io.cortexkit.alfonso.design.TextLook

/** A question that comes up from below, over the page. */
internal class PageSheet private constructor(context: Context, yes: Int, title: Int, private val answer: () -> Unit) :
    Dialog(context, R.style.Theme_Page_Sheet) {
    private val look = PageLook(context)
    private val words = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
    private var shownAt = 0L

    init {
        val handle = View(context).apply { background = look.shape(Design.color.faint, radius = look.dp(2).toFloat()) }
        val no = look.button(R.string.page_cancel, TextLook.name, Design.color.ink, Design.color.card, Design.color.hairline, look.dp(50)) { dismiss() }
        val go = look.button(yes, TextLook.name, Design.color.on_button, Design.color.button, height = look.dp(50)) {
            // The page decides when it asks. It could wait for a quick second tap, which would then land here, unread.
            if (SystemClock.uptimeMillis() - shownAt >= MILLISECONDS_TO_READ) {
                dismiss()
                answer()
            }
        }
        // Another app that lies over the sheet and hides what it says gets no tap through to this button.
        go.filterTouchesWhenObscured = true
        val buttons = LinearLayout(context).apply {
            addView(no, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
            addView(go, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = look.dp(12) })
        }
        words.addView(look.text(TITLE, Design.color.ink, context.getString(title)).apply { isAccessibilityHeading = true })
        val sheet = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            background = look.shape(Design.color.paper, radius = 0f).apply {
                val round = look.dp(28).toFloat()
                cornerRadii = floatArrayOf(round, round, round, round, 0f, 0f, 0f, 0f)
            }
            addView(handle, LinearLayout.LayoutParams(look.dp(36), look.dp(4)).apply { gravity = Gravity.CENTER_HORIZONTAL; topMargin = look.dp(9) })
            // A long address scrolls, and the buttons stay in sight.
            addView(ScrollView(context).apply { addView(words) }, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, 1f).apply { topMargin = look.dp(20) })
            addView(buttons, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = look.dp(20) })
            isClickable = true
        }
        val whole = FrameLayout(context).apply {
            setOnClickListener { dismiss() }
            addView(sheet, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.BOTTOM))
            setOnApplyWindowInsetsListener { _, insets ->
                @Suppress("DEPRECATION") // The newer ones need Android 11.
                sheet.setPadding(look.dp(24), 0, look.dp(24), look.dp(24) + insets.systemWindowInsetBottom)
                @Suppress("DEPRECATION")
                setPadding(insets.systemWindowInsetLeft, insets.systemWindowInsetTop, insets.systemWindowInsetRight, 0)
                insets
            }
        }
        setContentView(whole)
        window!!.run {
            setLayout(MATCH_PARENT, MATCH_PARENT)
            @Suppress("DEPRECATION")
            decorView.systemUiVisibility = decorView.systemUiVisibility or
                View.SYSTEM_UI_FLAG_LAYOUT_STABLE or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
        }
    }

    private fun add(style: TextLook, color: Int, text: CharSequence, above: Int) =
        words.addView(look.text(style, color, text), LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = look.dp(above) })

    override fun onStart() {
        super.onStart()
        shownAt = SystemClock.uptimeMillis()
    }

    companion object {
        private const val MILLISECONDS_TO_READ = 500L
        private val TITLE = TextLook(Face.PHONE, 600, R.dimen.page_sheet_title, R.dimen.page_sheet_title_line)
        private val TEXT = TextLook(Face.PHONE, 400, Design.dimen.text_notice, Design.dimen.line_notice)
        private val ADDRESS = TextLook(Face.CODE, 400, Design.dimen.text_tool_detail, Design.dimen.line_tool_detail)

        fun leave(context: Context, target: PageTarget, open: () -> Unit) =
            PageSheet(context, R.string.page_open, R.string.page_address_ask, open).apply {
                add(TextLook.pageTitle, Design.color.ink, target.host, 18)
                add(ADDRESS, Design.color.soft, target.address, 6)
                add(TextLook.toolDetail, Design.color.soft, context.getString(R.string.page_address_note), 14)
            }

        fun fully(context: Context, run: () -> Unit) =
            PageSheet(context, R.string.page_run_fully, R.string.page_run_ask, run).apply {
                add(TEXT, Design.color.ink, context.getString(R.string.page_run_risk), 14)
                add(TextLook.toolDetail, Design.color.soft, context.getString(R.string.page_run_remembered), 12)
            }
    }
}
