package io.cortexkit.alfonso

import android.content.Context
import io.cortexkit.alfonso.bridge.Country
import io.cortexkit.alfonso.words.R
import java.util.Locale

/**
 * Android's names of all countries, for the sentence that says where a new computer is. The services give only a country's two letters.
 *
 * It's in the language of the app and not in that of the phone, which can be one that the app doesn't speak. A country for which Android has no name comes
 * back with its letters, and is left out. All of them take a cheap phone longer than one picture on the screen, so not on the main thread.
 */
internal fun Context.countries(): List<Country> = countriesIn(Locale.forLanguageTag(getString(R.string.app_language)))

internal fun countriesIn(language: Locale): List<Country> = Locale.getISOCountries().mapNotNull { code ->
    Country(code, Locale.Builder().setRegion(code).build().getDisplayCountry(language)).takeUnless { it.name.isBlank() || it.name == code }
}
