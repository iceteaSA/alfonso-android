package io.cortexkit.alfonso.ui

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.AnnotatedString
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class TitlePartsTest : ScreenTest() {
    @Test fun rowBadges() = looks("row-badges", Display.all) {
        Page(own("Accounts"), {}, say(R.string.page_back)) {
            item("rows") {
                RowsCard {
                    Row(own("Harbour letters"), own("On studio"), Start.ADot(Stands.Well), End.Arrow, {}, tone = Tone.Soft,
                        badges = listOf(plan, resets), titleLetters = Letters.RowName)
                    Row(exact("letters-and-posters@harbour.example"), end = End.Arrow, onTap = {},
                        badges = listOf(plan, resets), titleLetters = Letters.RowName)
                    Row(own("Juniper"), own("Uses the limit for every Fonso"), start = Start.AFace(FaceOf("juniper.png")),
                        badges = listOf(RowBadge(own("At its limit"), Tone.Brick, outlined = true)))
                }
            }
        }
    }

    @Test fun accountSheet() = looks("sheet-about-one", Display.all) {
        Page(own("Accounts"), {}, say(R.string.page_back)) {}
        Sheet({}, exact("letters-and-posters@harbour.example"), over = own("Harbour letters")) {
            RowsCard { Line(own("Plan"), own("Pro")) }
        }
    }

    @Test fun linesInCards() = looks("lines-in-cards", Display.all) {
        Page(own("Answered request"), {}, say(R.string.page_back)) {
            item("values") {
                RowsCard {
                    ValueLine(own("Secret"), own("printer-key"))
                    ValueLine(own("What for"), own("“Order 200 prints of the handout, and send them to the harbour office.”"))
                    ValueLine(own("Sent only to the address"), exact("letters-and-posters.harbour.example"))
                }
            }
            item("file") {
                Card {
                    Paragraph(own("New persona, written by Juniper."), Letters.Small)
                    LineInCard(own("persona-sign-writer.md"), Sign.File, {})
                    LineInCard(own("the-signs-along-the-harbour-walk-in-three-languages.md"), Sign.File, null, own("It isn’t on this computer any more."))
                    Paragraph(own("Made of"), Letters.Small)
                }
            }
        }
    }

    @Test fun `the badges move together and are part of the one spoken row`() {
        var opens = 0
        val name = "Harbour letters and posters"
        screen({
            Page(own("Accounts"), {}, say(R.string.page_back)) {
                item("row") {
                    RowsCard {
                        Row(own(name), own("On studio"), end = End.Arrow, onTap = { opens++ },
                            badges = listOf(plan, resets), titleLetters = Letters.RowName)
                    }
                }
            }
        }, Display.Large) {
            val all = listOf(name, "Pro", "2 saved resets", "On studio").map { AnnotatedString(it) }
            val row = onNode(hasClickAction() and hasText(name))
            row.assert(SemanticsMatcher.expectValue(SemanticsProperties.Text, all))
            val heading = onNodeWithText(name, useUnmergedTree = true).getUnclippedBoundsInRoot()
            val first = onNodeWithText("Pro", useUnmergedTree = true).getUnclippedBoundsInRoot()
            val second = onNodeWithText("2 saved resets", useUnmergedTree = true).getUnclippedBoundsInRoot()
            assertTrue(first.top >= heading.bottom)
            assertTrue(first.top < second.bottom && second.top < first.bottom)
            assertTrue(first.right < second.left)
            onNodeWithText("Pro", useUnmergedTree = true).performTouchInput { click() }
            assertEquals(1, opens)
        }
    }

    @Test fun `the sheet's close uses the same held guard as a drag`() {
        var closed = 0
        for (held in listOf(true, false)) screen({
            Sheet({ closed++ }, own("Harbour letters"), isHeld = held, over = own("Account"))
        }) {
            val button = onNodeWithContentDescription("Close")
            if (held) button.assertIsNotEnabled()
            button.performTouchInput { click() }
            assertEquals(if (held) 0 else 1, closed)
        }
    }

    private val plan = RowBadge(own("Pro"))
    private val resets = RowBadge(own("+2"), sign = Sign.Reset, spoken = own("2 saved resets"))
}
