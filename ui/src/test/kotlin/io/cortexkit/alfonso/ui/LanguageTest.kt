package io.cortexkit.alfonso.ui

import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.Texts
import java.math.BigDecimal
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/** What the app has to do for other languages than English. */
class LanguageTest : ScreenTest() {
    /** The app tells the core what it reads here, at its start and after each change of the phone. */
    @Test
    fun `the sentences say in which language they are, whatever the phone speaks`() {
        val phones = mapOf(
            "en-rGB" to "en", "de-rDE" to "de", "de-rAT" to "de", "es-rMX" to "es", "fr-rCA" to "fr", "zh-rCN" to "zh-Hans", "b+zh+Hans+HK" to "zh-Hans",
            // Nobody has translated these. Somebody who reads traditional characters gets English and not the simplified ones.
            "zh-rTW" to "en", "pt-rBR" to "en",
        )
        val said = phones.mapValues { (phone, _) ->
            RuntimeEnvironment.setQualifiers(phone)
            RuntimeEnvironment.getApplication().getString(R.string.app_language)
        }
        assertEquals(phones, said)
    }

    @Test
    fun `a long German word can go on in the next line behind its hyphen`() {
        fun shown(locale: Locale, text: String) = object : Texts() {
            override val languageLocale = locale
            override fun string(resource: Int) = text
            override fun plural(resource: Int, count: Int) = error("not a plural")
            override fun decimal(number: Double) = error("not a decimal")
            override fun amount(amount: BigDecimal) = error("no money")
        }.say(Sentence(R.string.part_of_claustrum, null, emptyList())).shown
        assertEquals("Zugangsdaten-\u200BTresor", shown(Locale.GERMANY, "Zugangsdaten-Tresor"))
        assertEquals("a short piece or a name would only look torn", "E-Mail von home-pc, Kontext- und", shown(Locale.GERMANY, "E-Mail von home-pc, Kontext- und"))
        assertEquals("English stays as it is", "Third-Party", shown(Locale.US, "Third-Party"))
    }

    @Test
    fun `two buttons with long words stand beside each other above a sheet`() = screen({
        SheetTop(own("Kommentar"), { Button44(own("Schließen"), {}) }, { Button44(own("Als offen markieren"), {}, look = ButtonLook.Dark) })
    }, Display.Large) {
        val (first, last) = listOf("Schließen", "Als offen markieren").map { onNodeWithText(it).getUnclippedBoundsInRoot() }
        assertTrue("${first.right} to ${last.left}", last.left - first.right >= 12.dp)
        assertTrue("${last.right}", last.right <= Display.Large.width.dp)
    }

    @Test
    fun `a long figure goes below its heading before it breaks a word of it`() {
        fun tops(figure: String): List<Float> {
            val tops = ArrayList<Float>()
            screen({ Section(own("在 studio 上"), figure = own(figure)) }, Display.Large) {
                tops += listOf("在 STUDIO 上", figure).map { onNodeWithText(it, useUnmergedTree = true).getUnclippedBoundsInRoot().top.value }
            }
            return tops
        }
        val (heading, below) = tops("已开启 2 项，共 3 项")
        assertTrue("$heading and $below", below > heading + 20)
        val (beside, short) = tops("2")
        assertEquals("a short one stands in its line", beside, short, 0.5f)
    }
}
