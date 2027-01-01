package io.cortexkit.alfonso.chat

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnSearch
import io.cortexkit.alfonso.bridge.SearchGapWords
import io.cortexkit.alfonso.bridge.SearchPage
import io.cortexkit.alfonso.bridge.chat.Finding
import io.cortexkit.alfonso.bridge.chat.Hit
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.FindPage
import io.cortexkit.alfonso.ui.FoundCard
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MissingRows
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say as sayShared
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ChatWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.TroubleWords

/** The core's page of the search, in a form that a test can make. */
@Immutable
data class SearchShown(val state: Finding, val hits: List<Hit>, val hasMore: Boolean, val gap: SearchGapWords? = null)

fun SearchPage.shown() = SearchShown(news.state, hits, news.hasMore, news.gap)

/**
 * The search in the open chat.
 *
 * @param page null while the core has said nothing about it. Then the field is there already, so that nobody has to wait with typing.
 * @param computer the one that is searched, as far as it's known.
 * @param text what the field says. The core never says it, so whoever keeps this page keeps the text, too.
 * @param onGoes the person wants to see this hit in its chat.
 */
@Composable
fun SearchScreen(page: SearchShown?, name: String?, computer: ComputerName?, text: String, does: (OnSearch) -> Unit, onGoes: (Hit) -> Unit, onBack: () -> Unit) =
    FindPage(say(R.string.chat_search), text, { does(OnSearch.Types(it)) }, onBack, say(R.string.page_back)) {
        if (page == null) return@FindPage
        val hits = page.hits
        items(hits.size, { hits[it].message }, "hit") { at -> OneHit(hits[at], name) { onGoes(hits[at]) } }
        val instead = ChatWords.finding(page.state, hits.isNotEmpty(), computer, hasGap = page.gap != null)
        when {
            instead != null -> item("instead", "instead") {
                when (page.state) {
                    Finding.Looking -> Waiting(say(instead))
                    Finding.Failed -> Empty(say(instead), if (hits.isEmpty()) Sign.Search else null) { SmallButton(say(R.string.try_again), { does(OnSearch.Again) }) }
                    Finding.Nothing, Finding.Found, Finding.NotAvailable -> Empty(say(instead), Sign.Search)
                }
            }
            page.hasMore || hits.isNotEmpty() && page.state == Finding.Looking -> item("more", "more") {
                MissingRows(say(R.string.search_more), isComing = page.state == Finding.Looking) { does(OnSearch.More) }
            }
        }
        val gap = page.gap
        if (instead == null && gap != null) item("gap", "gap") {
            val words = when (gap) {
                is SearchGapWords.Explained -> sayShared(gap.sentence)
                is SearchGapWords.Quoted -> say(TroubleWords.quote(gap.quoted))
                SearchGapWords.Unexplained -> say(R.string.search_incomplete)
            }
            Box(Modifier.padding(start = 24.dp, end = 24.dp, top = 12.dp, bottom = 4.dp)) {
                Paragraph(words, Letters.Small, isCentered = true)
            }
        }
    }

@Composable
private fun OneHit(hit: Hit, name: String?, onTap: () -> Unit) {
    val clock = clock()
    val time = timed { now -> ChatWords.time(hit, now, clock) } ?: return
    val starts = if (hit.isCut) hit.words.trimEnd().removeSuffix("…") + "…" else hit.words
    FoundCard(say(ChatWords.speaker(hit.from, name)), time, starts, hit.marks.map { (from, to) -> from.toInt() until to.toInt() }, onTap)
}
