package io.cortexkit.alfonso.ui

import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Test

class NoticesTest : ScreenTest() {
    private val moss = SentBy(FaceOf("moss.png"), own("Moss"), own("2 hr ago"), unread = own("Unread"))
    private val price = own("The price for the wider sign has arrived.")
    private val says = own("148 euros for one, 270 for two. The offer ends on Friday, and the printer needs the sizes by four o’clock today or the sign comes after the holidays.")

    @Test
    fun notices() = looks("notices", Display.all) {
        Page(own("Notices"), {}, say(R.string.page_back)) {
            item("back") { BackLine(own("Notices")) {} }
            item("one") { NoticeCard(moss, price, says, {}) { Along(own("Offer from the printer"), Sign.File, {}) } }
            item("urgent") { NoticeCard(SentBy(null, own("Alfonso"), own("3 hr ago"), urgent = own("Urgent"), unread = own("Unread")), own("Juniper’s work has stopped moving."), null, {}) }
            item("said") { NoticeCard(moss.copy(unread = null), null, own("The handout is with the printer. You can pick it up on Thursday from ten."), {}, end = own("✓ Resolved · It’s there")) }
            item("other") { OtherList(own("Muted (1)")) {} }
        }
    }

    @Test
    fun whole() = looks("notice-whole", listOf(Display.Light, Display.Dark, Display.Large)) {
        Page(own("Notices"), {}, say(R.string.page_back)) {
            item("whole") {
                WholeNotice(moss.copy(unread = null), price, says, own("✓ Resolved"), own("Created 3 hr ago · Updated 2 hr ago"), {
                    Along(own("Offer from the printer"), Sign.File, {})
                    Along(own("harbour-print.example"), Sign.Out, {})
                    Along(own("Attachment"), Sign.Text, null)
                }) { MainButton(own("Dismiss"), {}, look = ButtonLook.Plain) }
            }
        }
    }

    @Test
    fun `a tap on what a notice brings along doesn't open the notice`() {
        val heard = ArrayList<String>()
        screen({ Page(own("Notices"), {}, say(R.string.page_back)) { item("one") { NoticeCard(moss, price, says, { heard += "notice" }) { Along(own("Offer"), Sign.File, { heard += "offer" }) } } } }) {
            onNodeWithText("Offer").performTouchInput { click() }
            onNodeWithText("The price for the wider sign has arrived.").performTouchInput { click() }
            assertEquals(listOf("offer", "notice"), heard)
        }
    }
}
