package io.cortexkit.alfonso.home

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.DockFilter
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Mood
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.ui.BarGroup
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.DeskTile
import io.cortexkit.alfonso.ui.Dotted
import io.cortexkit.alfonso.ui.Face
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.GroupButton
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.WAIT_CARD_MARGIN
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.things.WaitsCard
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.BellWords
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.fonsoName

internal enum class GridFilter(val words: Int) {
    All(R.string.work_all), NeedsYou(R.string.desk_needs_you), Working(R.string.standing_working), Idle(R.string.standing_idle),
}

internal fun HomeRow.matches(filter: GridFilter): Boolean = when (filter) {
    GridFilter.All -> true
    GridFilter.NeedsYou -> badge.waiting > 0L
    // A Fonso can work, or be idle, while a question or approval still needs the person. Its card says "Working" or "Idle" also then, so it's below
    // that chip as well as below "Needs you".
    GridFilter.Working -> mood == Mood.Working
    GridFilter.Idle -> mood != Mood.Working
}

internal fun List<HomeRow>.shownInGrid(filter: GridFilter, query: String): List<HomeRow> {
    val seeks = query.trim()
    return this.filter { it.matches(filter) && (seeks.isEmpty() || it.name?.contains(seeks, ignoreCase = true) == true) }
}

internal fun List<NeedsRow>.forGrid(fonsos: Set<FonsoId>): List<NeedsRow> = filter { it.fonso?.fonso?.let(fonsos::contains) == true }

/** How many cards each chip leaves, with the same words in the search. */
internal fun List<HomeRow>.countsInGrid(query: String): Map<GridFilter, Int> = GridFilter.entries.associateWith { shownInGrid(it, query).size }

internal data class WaitingCard(val row: NeedsRow, val groupSize: Int = 0)

/** Bell rows already come in order, with consecutive questions from the same Fonso. */
internal fun List<NeedsRow>.withQuestionHeadings(): List<WaitingCard> = buildList(size) {
    var at = 0
    while (at < this@withQuestionHeadings.size) {
        val first = this@withQuestionHeadings[at++]
        if (first.key !is NeedsKey.Question) {
            add(WaitingCard(first))
            continue
        }
        val rest = at
        while (at < this@withQuestionHeadings.size) {
            val next = this@withQuestionHeadings[at]
            if (next.key !is NeedsKey.Question || next.fonso?.fonso != first.fonso?.fonso) break
            at++
        }
        add(WaitingCard(first, 1 + at - rest))
        for (index in rest until at) add(WaitingCard(this@withQuestionHeadings[index]))
    }
}

@Stable
class AllFonsosPlace internal constructor(internal val list: LazyGridState, query: String = "", filter: GridFilter = GridFilter.All, searches: Boolean = false) {
    internal var query by mutableStateOf(query)
    internal var filter by mutableStateOf(filter)
    internal var searches by mutableStateOf(searches)
}

@Composable
private fun GridHeader(place: AllFonsosPlace, counts: Map<GridFilter, Int>, filterIsOn: Boolean, openFilter: () -> Unit) {
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val sameLine = maxWidth >= 630.dp && LocalDensity.current.fontScale <= 1.3f
        Column {
            Row(
                Modifier.fillMaxWidth().heightIn(min = 64.dp).padding(horizontal = 20.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(say(R.string.menu_fonsos), Letters.Large) }
                if (sameLine) Box(Modifier.weight(1f)) { GridChips(place, counts) } else Spacer(Modifier.weight(1f))
                BarGroup {
                    GroupButton(if (place.searches) Sign.Close else Sign.Search, say(if (place.searches) R.string.page_close else R.string.desk_search_fonsos), {
                        place.searches = !place.searches
                        if (!place.searches) place.query = ""
                    })
                    GroupButton(Sign.Filter, say(R.string.desk_filter_fonsos), openFilter, dot = if (filterIsOn) Dotted(say(R.string.filter_is_on)) else null)
                }
            }
            if (!sameLine) Box(Modifier.padding(start = 20.dp, end = 20.dp, bottom = 8.dp)) { GridChips(place, counts) }
            if (place.searches) SearchField(say(R.string.desk_search_fonsos), place.query, { place.query = it }, isFirst = true)
        }
    }
}

@Composable
private fun GridChips(place: AllFonsosPlace, counts: Map<GridFilter, Int>) {
    val figures = GridFilter.entries.map { own((counts[it] ?: 0).toString()) }
    val titles = GridFilter.entries.mapIndexed { index, filter -> say(filter.words).let { it.saidAs(it + figures[index]) } }
    Chips(titles, setOf(place.filter.ordinal), { place.filter = GridFilter.entries[it] }, isInCard = true, figures = figures)
}

@Composable
private fun FonsoTile(row: HomeRow, pick: () -> Unit) {
    val pause = (row.standing as? Standing.Paused)?.words
    val stands = if (pause == null) timed { HomeWords.standing(row, it) }
        else say(HomeWords.pauseLine(pause)).saidAs(say(HomeWords.pauseSentence(pause)))
    val summary = (row.standing as? Standing.Held)?.says?.let { Line.Own(it) } ?: HomeWords.speech(row.speech)
    val waiting = HomeWords.badge(row.badge)?.takeIf { row.badge.waiting > 0L }?.let {
        say(HomeWords.deskWaiting(row.badge.waiting)).saidAs(say(it))
    }
    DeskTile(say(fonsoName(row.name)), row.face.shown(), stands, row.standing.dot.takeIf { pause == null }, say(summary), waiting, wrapState = pause != null, opens = pick)
}

@Composable
private fun WaitingHeading(count: Int) = Section(say(R.string.desk_needs_you), count.toLong(), tone = Tone.Soft)

@Composable
private fun WaitingCard(one: WaitingCard, inGrid: Boolean, open: (NeedsRow) -> Unit) {
    Column {
        if (one.groupSize > 0) {
            val sides = if (inGrid) 2.dp else 18.dp
            Row(
                Modifier.padding(start = sides, end = sides, top = 3.dp, bottom = 7.dp).semantics(mergeDescendants = true) { heading() },
                Arrangement.spacedBy(7.dp), Alignment.CenterVertically,
            ) {
                Row(Modifier.weight(1f, fill = false), Arrangement.spacedBy(9.dp), Alignment.CenterVertically) {
                    one.row.fonso?.let { Face(it.face.shown(), FaceSize.Small) }
                    Paragraph(say(BellWords.group(one.row)), Letters.Title)
                }
                Paragraph(own(one.groupSize.toString()), Letters.Meta, Tone.Faint)
            }
        }
        WaitsCard(one.row, margin = if (inGrid) PaddingValues(0.dp) else WAIT_CARD_MARGIN) { open(one.row) }
    }
}

@Composable
private fun WaitingColumn(rows: List<NeedsRow>, open: (NeedsRow) -> Unit) {
    val cards = remember(rows) { rows.withQuestionHeadings() }
    Box(Modifier.width(1.dp).fillMaxHeight().background(colors.hairline))
    LazyColumn(
        Modifier.width(319.dp).fillMaxHeight().background(lerp(colors.paper, colors.chosen, 0.35f))
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Vertical)),
        contentPadding = PaddingValues(top = 6.dp, bottom = 12.dp),
    ) {
        item("needs") { WaitingHeading(rows.size) }
        items(cards, key = { "needs ${it.row.key}" }) { WaitingCard(it, inGrid = false, open) }
    }
}

/** Above the phone and desk branches, so folding the window does not reset a search. */
@Composable
fun rememberAllFonsosPlace(): AllFonsosPlace {
    val list = rememberLazyGridState()
    return rememberSaveable(list, saver = listSaver(
        save = { listOf(it.query, it.filter.name, it.searches) },
        restore = { AllFonsosPlace(list, it[0] as String, GridFilter.valueOf(it[1] as String), it[2] as Boolean) },
    )) { AllFonsosPlace(list) }
}

@Composable
fun AllFonsos(
    desk: WindowLayout.Desk, home: Home, waiting: List<NeedsRow>, place: AllFonsosPlace,
    pick: (FonsoId) -> Unit, openFilter: () -> Unit, openWaiting: (NeedsRow) -> Unit,
) {
    val rows = remember(home.rows, place.filter, place.query) { home.rows.shownInGrid(place.filter, place.query) }
    val counts = remember(home.rows, place.query) { home.rows.countsInGrid(place.query) }
    val active = remember(waiting) { waiting.filterNot { it.ended || it.kept } }
    val folded = remember(active, rows, place.filter, desk.hasWaitingColumn) {
        if (desk.hasWaitingColumn || place.filter != GridFilter.NeedsYou) emptyList() else active.forGrid(rows.mapTo(HashSet()) { it.fonso })
    }
    val narrowCards = remember(folded) { folded.withQuestionHeadings() }
    Row(Modifier.fillMaxSize()) {
        Column(Modifier.weight(1f).fillMaxHeight().windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Vertical))) {
            GridHeader(place, counts, home.facts.filter != DockFilter.Off, openFilter)
            LazyVerticalGrid(
                GridCells.Adaptive(280.dp), Modifier.fillMaxSize(), place.list,
                contentPadding = PaddingValues(start = 20.dp, end = 20.dp, bottom = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp), verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                if (folded.isNotEmpty()) {
                    item("needs", span = { GridItemSpan(maxLineSpan) }) { WaitingHeading(folded.size) }
                    items(narrowCards, key = { "needs ${it.row.key}" }, span = { GridItemSpan(maxLineSpan) }) { card ->
                        WaitingCard(card, inGrid = true, openWaiting)
                    }
                }
                items(rows, key = { "fonso ${it.fonso.text}" }) { row -> FonsoTile(row) { pick(row.fonso) } }
            }
        }
        if (desk.hasWaitingColumn) WaitingColumn(active, openWaiting)
    }
}
