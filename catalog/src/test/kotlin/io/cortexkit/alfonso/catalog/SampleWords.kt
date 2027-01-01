package io.cortexkit.alfonso.catalog

import io.cortexkit.alfonso.bridge.catalog.List as Listed
import io.cortexkit.alfonso.bridge.catalog.Row
import io.cortexkit.alfonso.bridge.catalog.Used
import io.cortexkit.alfonso.bridge.features.CatalogWords
import io.cortexkit.alfonso.bridge.features.PackagePage
import io.cortexkit.alfonso.bridge.features.PluginTopic
import io.cortexkit.alfonso.bridge.features.RowWords
import io.cortexkit.alfonso.bridge.packagewords.ButtonSays
import io.cortexkit.alfonso.bridge.packagewords.CatalogPackageSays
import io.cortexkit.alfonso.bridge.packagewords.CatalogSays
import io.cortexkit.alfonso.bridge.packagewords.Category
import io.cortexkit.alfonso.bridge.packagewords.ComputerSays
import io.cortexkit.alfonso.bridge.packagewords.Line
import io.cortexkit.alfonso.bridge.packagewords.RowSays
import io.cortexkit.alfonso.bridge.packagewords.SwitchSays
import io.cortexkit.alfonso.bridge.packagewords.UsersSays
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence

// Small labels for finding controls and asserting taps, not expected translations.
internal fun label(text: String) = Sentence(Language.English, listOf(Piece.Words(text)))

private fun category(code: String?): Category = Category.entries.firstOrNull {
    it.name.equals(code?.replace("-", ""), ignoreCase = true)
} ?: Category.Other

internal fun sampleRow(row: Row, grouped: Boolean): RowWords {
    val topic = category(row.category).takeIf { grouped && row.kind.name == "Plugin" }
    val words = RowSays(Line.Own(row.title.text), null, row.summary?.let(Line::Own), label(if (row.category == "communication") "Plugin · Messages and email" else "Package"), null)
    return RowWords(words, words.takeIf { topic != null && row.used is Used.By }, topic)
}

internal fun sampleTopics(rows: List<RowWords>) = rows.mapNotNull { it.topic }.distinct().map { topic ->
    val title = when (topic) {
        Category.Communication -> "Messages and email"
        Category.Tasks -> "Tasks and projects"
        else -> topic.name
    }
    PluginTopic(topic, topic.name.lowercase(), label(title), null)
}

private fun samplePackage(page: PackagePage): CatalogPackageSays? {
    val facts = page.its ?: return null
    val title = facts.row.title.text
    val users = facts.users.fonsos.map { Line.Own(it.name ?: "A Fonso") }
    return CatalogPackageSays(
        Line.Own(title), Line.Own(facts.row.id.name), label("Package"), null, null, null, null, emptyList(), emptyList(), null,
        if (page.review != null) ButtonSays.Review(label("Review update to 5.0.0…")) else ButtonSays.Nothing,
        label("On your computers"), facts.computers.map {
            ComputerSays(label(it.computer.name), label("Status"), null, null, it.approve?.let { _ -> label("Review on ${it.computer.name}…") }, null, emptyList(), emptyList())
        }, UsersSays(label("Used by"), users, emptyList(), emptyList(), label("Show all")),
        label("Turn on for a Fonso…") to label("Turn on for a Fonso"), label("Remove it in Alfonso"),
    )
}

internal fun sampleWords(list: Listed, one: PackagePage?): CatalogWords {
    val grouped = list.rows.any { it.category != null }
    val rows = list.rows.map { sampleRow(it, grouped) }
    return CatalogWords(
        CatalogSays(
            label("Catalog"), label("Search"), label("In use"), label("Find a plugin"),
            list.switch?.let { SwitchSays(label("Automatic package updates"), null, label("Scope"), label("Access")) },
            null, if (list.public.isPartial) listOf(label("Catalog results are partial.")) else emptyList(), emptyList(), null,
        ),
        listOf("All", "Plugins", "Skills", "Automations", "Personas", "Memory packs", "Abilities").map(::label),
        rows, sampleTopics(rows), one?.let(::samplePackage), emptyList(), emptyList(), null, null, null,
    )
}
