package io.cortexkit.alfonso.catalog

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.catalog.Filter
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.catalog.Switch
import io.cortexkit.alfonso.bridge.catalog.SwitchStatus
import io.cortexkit.alfonso.bridge.catalog.View
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.packagewords.SwitchSays
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.InSight
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PackageRow
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.rememberIsCovered
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say as shared
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.applicationSentence
import io.cortexkit.alfonso.words.textsOf
import java.text.NumberFormat
import kotlinx.coroutines.delay

/**
 * The catalog: everything that a Fonso can get, whether a computer has it already or not.
 *
 * @param page null while the core has said nothing.
 * @param view what the person looks for. The page itself doesn't say it, so whoever opens it remembers the last one that this page has given out.
 * @param state how far it's scrolled. It's kept while a package lies over the list.
 */
@Composable
fun CatalogScreen(
    page: CatalogPage?, view: View, pictures: Pictures, does: (OnCatalog) -> Unit, goes: (ToCatalog) -> Unit,
    state: PageState = rememberPage(), isOnTop: Boolean = true,
) {
    val list = page?.list
    val rows = list?.rows.orEmpty()
    val words = page?.words
    val grouped = view.filter == Filter.Plugins && view.search.isBlank()
    val complete = grouped && list?.canCountPlugins == true
    val locale = LocalConfiguration.current.locales[0]
    val resources = LocalResources.current
    val rowWords = words?.rows.orEmpty()
    val topicsWords = words?.topics.orEmpty()
    val joined = remember(rows, rowWords) { rows.zip(rowWords, ::SaidRow) }
    val pendingTopics = remember(joined, topicsWords, locale, resources) { lazy { PluginTopics(joined, topicsWords, textsOf(resources)) } }
    val topics = if (grouped) pendingTopics.value else null
    var code by rememberSaveable { mutableStateOf<String?>(null) }
    val group = topics?.groups?.find { it.words.code == code }
    val topic = code.takeIf { grouped && (!complete || group != null) }
    var rememberedLabel by rememberSaveable(code) { mutableStateOf<String?>(null) }
    val groupLabel = remember(group?.words?.label, resources) {
        group?.words?.label?.let { textsOf(resources).write(it.applicationSentence()) }
    }
    LaunchedEffect(groupLabel, topic) { if (topic != null && groupLabel != null) rememberedLabel = groupLabel }
    LaunchedEffect(code, topic) { if (topic == null) code = null }
    val topicState = rememberPage(topic)
    val activeState = if (topic == null) state else topicState
    val visibleRows = when {
        topic != null -> group?.rows.orEmpty()
        topics != null -> topics.inUse
        else -> joined
    }
    val packageKeys = remember(visibleRows) { visibleRows.associate { keyOf(it.fact.id) to it.fact.id } }
    if (isOnTop) InSight(activeState) { keys ->
        val inSight = keys.mapNotNull { packageKeys[it] }
        does(OnCatalog.InSight(inSight))
        // The category has its own scroll state. Only the main list reports a package position.
        if (topic == null) {
            val top = inSight.firstOrNull().takeIf { SEARCH !in keys }
            if (top != view.top) does(OnCatalog.Looks(view.copy(top = top)))
        }
    }
    val isLate = isLate(words?.list?.notes?.any { it.isChecking } == true)
    val back: () -> Unit = if (topic == null) ({ goes(ToCatalog.Back) }) else ({ code = null })
    if (topic != null && isOnTop && page?.sheet == null) TopicBack(back)
    val countFormat = remember(locale) { NumberFormat.getIntegerInstance(locale) }.takeIf { complete }
    Page(
        group?.words?.label?.let { shared(it) }
            ?: rememberedLabel?.takeIf { topic != null }?.let { own(it) }
            ?: words?.list?.title?.let { shared(it) } ?: say(R.string.menu_catalog),
        back, say(R.string.page_back), state = activeState, hasCome = list != null,
        pull = Pull(say(R.string.quotas_refresh), list?.public?.isReading == true && rows.isNotEmpty()) { does(OnCatalog.TryAgain) },
    ) {
        list ?: return@Page
        words ?: return@Page
        if (topic == null) {
            item(SEARCH) { SearchField(shared(words.list.search), view.search, { does(OnCatalog.Looks(View(view.filter, it, null))) }) }
            val switch = list.switch
            val switchWords = words.list.switch
            if (switch != null && switchWords != null) item("switch") { AutomaticUpdates(switch, switchWords, does) }
            item("filters") {
                Box(Modifier.padding(bottom = 4.dp)) {
                    Chips(words.filters.map { shared(it) }, setOf(view.filter.ordinal), { does(OnCatalog.Looks(View(Filter.entries[it], view.search, null))) }, isFilter = true)
                }
            }
        }
        val isEmpty = if (topic == null && topics != null) topics.groups.isEmpty() else visibleRows.isEmpty()
        val public = words.list.public
        val hasEmptyPublic = isEmpty && words.list.empty == null && (list.public.isReading || list.public.trouble != null)
        if (isEmpty) words.list.empty?.let { line -> item("nothing") { Empty(shared(line), Sign.Box) } }
        if (hasEmptyPublic) public.firstOrNull()?.let { line -> item("nothing") {
            if (list.public.trouble == null) Waiting(shared(line))
            else Empty(shared(line), Sign.Away) {
                words.list.tryAgain?.let { SmallButton(shared(it), { does(OnCatalog.TryAgain) }, if (list.public.isReading) Press.UnderWay else Press.Yes) }
            }
        } }
        for ((at, line) in public.withIndex()) if (!hasEmptyPublic || at != 0) item("public $at") { Note(shared(line)) }
        if (!isEmpty) {
            if (topic == null && topics != null && visibleRows.isNotEmpty()) heading(words.list.inUse)
            rowsCard(visibleRows, { keyOf(it.fact.id) }) { row ->
                APackage(row, pictures, inUse = topic == null && topics != null) { goes(ToCatalog.Package(row.fact.id)) }
            }
            if (topic == null && topics != null) {
                heading(words.list.find)
                rowsCard(topics.groups, { "topic ${it.words.code}" }) { one ->
                    val count = remember(locale, complete, one.rows.size) { countFormat?.format(one.rows.size) }
                    TopicRow(one, count) { code = one.words.code }
                }
            }
        }
        for ((at, note) in words.list.notes.withIndex()) if (!note.isChecking || isLate) item("note $at") { Note(shared(note.words)) }
        if (!(hasEmptyPublic && list.public.trouble != null)) words.list.tryAgain?.let { label -> item("again") { Box(Modifier.padding(horizontal = 24.dp)) { TextLink(shared(label), { does(OnCatalog.TryAgain) }) } } }
    }
}

@Composable
private fun TopicBack(back: () -> Unit) {
    val isCovered = rememberIsCovered()
    val covered by produceState(true, isCovered) { snapshotFlow(isCovered).collect { value = it } }
    BackHandler(enabled = !covered, onBack = back)
}

private const val SEARCH = "search"

/** Unique among all packages: one name can stand for two kinds. */
private fun keyOf(id: PackageId) = "package ${id.kind} ${id.name}"

@Composable
private fun APackage(row: SaidRow, pictures: Pictures, inUse: Boolean, onTap: () -> Unit) {
    val words = (if (inUse) row.words.inUse else null) ?: row.words.row
    PackageRow(
        pictures.sign(row.fact.kind, row.fact.picture), said(words.title), onTap, words.by?.let { publisher(it) },
        words.summary?.let { said(it) }, shared(words.detail), words.update?.let { shared(it) },
    )
}

/**
 * The switch that counts for all computers. It stands where a computer says and never where the finger has put it. Where nobody knows how it
 * stands there's no switch at all, because one that looks off would be a lie.
 */
@Composable
private fun AutomaticUpdates(switch: Switch, words: SwitchSays, does: (OnCatalog) -> Unit) = RowsCard {
    val title = shared(words.title)
    val status = words.status?.let { shared(it) }
    val on = switch.on
    if (on == null) Row(title, second = status)
    else {
        val seen = switch.tap
        val press = when {
            seen != null -> Press.Yes
            switch.status == SwitchStatus.Checking -> Press.UnderWay
            status != null -> Press.Not(status)
            else -> Press.UnderWay
        }
        ActionRow(title, Action.Switch(on, press) { if (seen != null) does(OnCatalog.TapSwitch(seen, it)) }, note = status.takeIf { press !is Press.Not || switch.status != SwitchStatus.Unavailable }, noteTone = Tone.Soft)
    }
    Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp), Arrangement.spacedBy(8.dp)) {
        Paragraph(shared(words.scope), Letters.Small)
        Paragraph(shared(words.access), Letters.Small)
    }
}

/** True once something has gone on for three seconds. A computer usually answers before that, and then nobody has to read that it was asked. */
@Composable
private fun isLate(goesOn: Boolean): Boolean {
    var isLate by remember(goesOn) { mutableStateOf(false) }
    if (goesOn) LaunchedEffect(Unit) {
        delay(3_000)
        isLate = true
    }
    return isLate
}
