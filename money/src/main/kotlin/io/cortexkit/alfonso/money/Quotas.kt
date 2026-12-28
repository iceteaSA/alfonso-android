package io.cortexkit.alfonso.money

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.features.OnQuotas
import io.cortexkit.alfonso.bridge.features.QuotasPage
import io.cortexkit.alfonso.bridge.quotas.AccountRow
import io.cortexkit.alfonso.bridge.quotas.Card
import io.cortexkit.alfonso.bridge.quotas.PageState
import io.cortexkit.alfonso.bridge.quotas.Shows
import io.cortexkit.alfonso.bridge.quotas.Tile
import io.cortexkit.alfonso.bridge.quotas.Tone as QuotaTone
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Meter
import io.cortexkit.alfonso.ui.MeterStrip
import io.cortexkit.alfonso.ui.MeterTile
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowBadge
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.troubleBrief
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.QuotaWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

enum class ToQuotas { Back, Budgets }

/** Subscriptions as one list, with the account the core says is open over it. */
@Composable
fun QuotasScreen(page: QuotasPage?, does: (OnQuotas) -> Unit, goes: (ToQuotas) -> Unit, actions: TroubleActions? = null) {
    val list = page?.list
    val clock = clock()
    val names = page?.computers
    val words = remember(names, clock) { QuotaWords({ key -> names?.firstOrNull { it.key == key }?.name }, clock) }
    val cards = remember(list?.cards) { list?.cards.orEmpty().map { card -> listOf(ProviderPiece.Header(card)) + card.accounts.map { ProviderPiece.Account(card, it) } } }
    val state = rememberPage()
    val scope = rememberCoroutineScope()
    val hasStrip = list?.tiles?.isNotEmpty() == true
    val old = list?.let { words.old(it.refreshFailed) }
    val places = remember(cards, hasStrip, old) {
        buildMap {
            var place = (if (hasStrip) 1 else 0) + (if (old == null) 0 else 1)
            for (pieces in cards) {
                put(pieces.first().card.provider, place)
                place += pieces.size
            }
        }
    }
    val refresh = { does(OnQuotas.Refresh) }
    val leadsToBudgets = rememberOffers().has(AppPart.Budgets)
    WatchHand(does) {
        Page(say(R.string.quotas_title), { goes(ToQuotas.Back) }, say(R.string.page_back), state = state,
            hasCome = list != null && list.state != PageState.Loading, pull = Pull(say(R.string.quotas_refresh), false, refresh)) {
            if (list == null) return@Page
            if (hasStrip) item("strip", "strip") {
                MeterStrip {
                    items(list.tiles, key = Tile::provider, contentType = { "tile" }) { tile ->
                        QuotaTile(tile, words) { places[tile.provider]?.let { scope.launch { state.goTo(it) } } }
                    }
                }
            }
            old?.let { note(say(it)) }
            words.state(list.state)?.let { sentence ->
                item("state", "state") {
                    Empty(say(sentence), Sign.Clock) {
                        if (list.state == PageState.NotRead) SmallButton(say(R.string.try_again), refresh)
                    }
                }
            }
            for (pieces in cards) rowsCard(pieces, ProviderPiece::key) { piece ->
                when (piece) {
                    is ProviderPiece.Header -> ProviderHeading(piece.card, words)
                    is ProviderPiece.Account -> AccountOnCard(piece.row, piece.card.name, words) { does(OnQuotas.Open(piece.row.key)) }
                }
            }
            if (leadsToBudgets) item("budgets", "other-page") {
                Box(Modifier.padding(horizontal = 24.dp, vertical = 6.dp)) {
                    TextLink(say(R.string.quotas_see_budgets), { goes(ToQuotas.Budgets) })
                }
            }
        }
    }
    page?.open?.let { key(it.key) { QuotaAccount(it, words, does, actions) } }
}

private sealed interface ProviderPiece {
    val card: Card
    val key: String

    data class Header(override val card: Card) : ProviderPiece {
        override val key = "provider:${card.provider}"
    }

    data class Account(override val card: Card, val row: AccountRow) : ProviderPiece {
        override val key = "account:${row.key}"
    }
}

@Composable
private fun QuotaTile(tile: Tile, words: QuotaWords, jump: () -> Unit) {
    val reading = tile.shows as? Shows.Limit
    val sign = when (tile.shows) {
        Shows.QuotaUnknown -> Sign.Clock
        Shows.PayAsYouGo, Shows.Credit -> Sign.Key
        is Shows.Limit, Shows.NoReading -> null
    }
    MeterTile(own(tile.name), say(words.below(tile.shows)), words.ring(tile.shows)?.let { say(it) }, reading?.left, reading?.tone.paint(), jump, sign)
}

@Composable
private fun ProviderHeading(card: Card, words: QuotaWords) {
    Column(Modifier.padding(horizontal = 16.dp, vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        InLine {
            Paragraph(own(card.name), Letters.Title)
            words.accounts(card)?.let { Paragraph(say(it), Letters.Small) }
        }
        for (together in card.together) {
            MeterWords(say(words.together(together)), say(words.left(together)))
            Meter(together.used, together.tone.paint())
        }
    }
}

@Composable
private fun AccountOnCard(row: AccountRow, provider: String, words: QuotaWords, open: () -> Unit) {
    Column {
        val plan = row.plan?.let { RowBadge(own(it)) }
        val reset = words.savedShort(row)?.let { RowBadge(say(it), sign = Sign.Reset, spoken = words.savedSpoken(row)?.let { spoken -> say(spoken) }) }
        Row(row.name?.let(::exact) ?: own(provider), words.person(row)?.let { say(it) }, Start.ADot(row.point.stands()), End.Arrow, open,
            tone = Tone.Soft, badges = listOfNotNull(plan, reset), titleLetters = Letters.RowName)
        Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp), verticalArrangement = Arrangement.spacedBy(7.dp)) {
            val age = timed { words.age(row.age, it, includesWhy = row.trouble == null) }
            val reason = row.trouble?.let { troubleBrief(it) }
            val line = if (age != null && reason != null) dotted(listOf(age, reason)) else age ?: reason
            line?.let { Paragraph(it, Letters.Small) }
            for (limit in row.limits) QuotaLimit(limit, words, exactTime = false)
            for (pool in row.unmetered) Unmetered(pool, words)
            for (pool in row.credit) Credit(pool, words)
        }
    }
}

internal fun QuotaTone?.paint(): Tone = when (this) {
    QuotaTone.Plenty -> Tone.Moss
    QuotaTone.Tight -> Tone.Amber
    QuotaTone.UsedUp -> Tone.Brick
    QuotaTone.Unknown, null -> Tone.Faint
}

private fun QuotaTone?.stands(): Stands = when (this) {
    QuotaTone.Plenty -> Stands.Well
    QuotaTone.Tight -> Stands.Waits
    QuotaTone.UsedUp -> Stands.Wrong
    QuotaTone.Unknown -> Stands.Idle
    null -> Stands.Off
}

@Composable
internal fun WatchHand(does: (OnQuotas) -> Unit, content: @Composable () -> Unit) {
    val tell by rememberUpdatedState(does)
    Box(Modifier.pointerInput(Unit) {
        awaitEachGesture {
            awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
            tell(OnQuotas.Touched(true))
            try {
                // A tap on an account has to be delivered before the list is free to move again.
                do { val event = awaitPointerEvent(PointerEventPass.Final) } while (event.changes.any { it.pressed })
            } finally {
                tell(OnQuotas.Touched(false))
            }
        }
    }) { content() }
}
