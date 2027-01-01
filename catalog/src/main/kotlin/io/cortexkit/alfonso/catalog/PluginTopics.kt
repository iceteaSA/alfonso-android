package io.cortexkit.alfonso.catalog

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.catalog.Row as PackageOf
import io.cortexkit.alfonso.bridge.features.PluginTopic
import io.cortexkit.alfonso.bridge.features.RowWords
import io.cortexkit.alfonso.bridge.packagewords.Category
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.things.say as shared
import io.cortexkit.alfonso.words.Texts
import io.cortexkit.alfonso.words.applicationSentence
import java.text.Collator

internal data class SaidRow(val fact: PackageOf, val words: RowWords)

internal class PluginTopics(rows: List<SaidRow>, topics: List<PluginTopic>, texts: Texts) {
    val groups: List<Group>
    val inUse: List<SaidRow> = rows.filter { it.words.inUse != null }

    init {
        val collator = Collator.getInstance(texts.languageLocale)
        val members = rows.groupBy { it.words.topic }
        groups = topics.map { Group(it, members[it.category].orEmpty()) }
            .sortedWith(compareBy<Group> { it.words.category == Category.Other }
                .thenBy(collator) { texts.write(it.words.label.applicationSentence()) }.thenBy { it.words.code })
    }

    data class Group(val words: PluginTopic, val rows: List<SaidRow>)
}

@Composable
internal fun TopicRow(group: PluginTopics.Group, count: String?, onTap: () -> Unit) {
    val end = count?.let { End.Value(own(it)) + End.Arrow } ?: End.Arrow
    Row(shared(group.words.label), group.words.examples?.let { said(it) }, Start.ASign(topicSign(group.words.category)), end, onTap)
}

private fun topicSign(topic: Category): Sign = when (topic) {
    Category.AiModels -> Sign.Spark
    Category.Browser -> Sign.Computer
    Category.Calendar -> Sign.Day
    Category.Code -> Sign.Braces
    Category.Communication -> Sign.Mail
    Category.Data -> Sign.Disk
    Category.Design -> Sign.Pen
    Category.Documents -> Sign.File
    Category.Finance -> Sign.Purse
    Category.Infrastructure -> Sign.Devices
    Category.Lifestyle -> Sign.Person
    Category.Media -> Sign.Picture
    Category.Meetings -> Sign.People
    Category.Observability -> Sign.Pulse
    Category.Sales -> Sign.Flag
    Category.Search -> Sign.Search
    Category.Tasks -> Sign.List
    Category.Other -> Sign.Box
}
