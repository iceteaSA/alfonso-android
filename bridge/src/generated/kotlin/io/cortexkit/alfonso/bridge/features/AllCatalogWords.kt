// Made by rust/phone-mirror from rust/phone-all/src/catalog/words.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.packagewords.CatalogPackageSays
import io.cortexkit.alfonso.bridge.packagewords.CatalogSays
import io.cortexkit.alfonso.bridge.packagewords.Category
import io.cortexkit.alfonso.bridge.packagewords.InstallSays
import io.cortexkit.alfonso.bridge.packagewords.Line
import io.cortexkit.alfonso.bridge.packagewords.ReviewSays
import io.cortexkit.alfonso.bridge.packagewords.RowSays
import io.cortexkit.alfonso.bridge.packagewords.TextSays
import io.cortexkit.alfonso.bridge.packagewords.UnderWaySays
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** Words around the package facts, in the same order as the corresponding facts. */
data class CatalogWords(
    /** Words around the list. */
    val list: CatalogSays,
    /** The filters in the order of the catalog's filter control. */
    val filters: List<Sentence>,
    /** One member per row, in the order of the list. */
    val rows: List<RowWords>,
    /** Categories with rows, on the unsearched Plugins page. */
    val topics: List<PluginTopic>,
    /** The open package, if it's known. */
    val `package`: CatalogPackageSays?,
    /** What can be said if the open package isn't known. */
    val missing: List<Sentence>,
    /** The requests that aren't over, in the order of the open package's requests. */
    val underWay: List<UnderWaySays>,
    /** The moving parts of the installation sheet. */
    val install: InstallSays?,
    /** What was disclosed in the review, unchanged by a tick or a new answer about the installation. */
    val review: ReviewSays?,
    /** The headings and notes of the program or file comparison. */
    val text: TextSays?,
)

/** The words and the placement of a list row. */
data class RowWords(
    /** What is shown in the list, or inside a plugin category. */
    val row: RowSays,
    /** The shorter words under "In use", when the plugin is in use. */
    val inUse: RowSays?,
    /** The plugin's category, which only helps to find it. */
    val topic: Category?,
)

/** A category with at least one result. */
data class PluginTopic(
    /** Stable identity for retaining the open category. */
    val category: Category,
    /** Stable key for saving its scroll position. */
    val code: String,
    /** Localized category heading. */
    val label: Sentence,
    /** Examples in the order in which the person sees the plugins. */
    val examples: Line?,
)
