package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.Country
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class CountriesTest {
    @Test
    fun `each country has a name in the language of the app, and none is only its letters`() {
        for ((language, name) in listOf("en" to "Germany", "tr" to "Almanya", "de" to "Deutschland", "zh-Hans" to "德国")) {
            val all = countriesIn(Locale.forLanguageTag(language))
            assertTrue(language, Country("DE", name) in all)
            assertTrue("$language: ${all.size}", all.size > 200)
            assertEquals(emptyList<Country>(), all.filter { it.name == it.code || it.code.length != 2 })
        }
    }
}
