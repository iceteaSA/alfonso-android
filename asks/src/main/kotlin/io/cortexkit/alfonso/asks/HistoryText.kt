package io.cortexkit.alfonso.asks

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.history.EntryWording
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.spokenIn
import io.cortexkit.alfonso.ui.things.filed

/** Use a reading only for display. Details that show or copy a command use the filed value instead. */
@Composable
internal fun EntryWording?.read(path: String, excerpt: Boolean = false): Words? {
    val reading = this ?: return null
    val paragraphs = reading.texts.firstOrNull { it.first == path }?.second ?: return null
    return filed(paragraphs.map { it.lines }, null, excerpt = excerpt)?.spokenIn(reading.language)
}

@Composable
internal fun EntryWording?.written(path: String, value: String): Words {
    val asWritten = this?.texts?.any { (key, paragraphs) -> key == path && paragraphs == null } == true
    return checkNotNull(filed(null, value, englishFallback = !asWritten))
}
