package io.cortexkit.alfonso.money

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnQuotas
import io.cortexkit.alfonso.bridge.features.OpenAccount
import io.cortexkit.alfonso.bridge.quotas.AccountPage
import io.cortexkit.alfonso.bridge.quotas.Age
import io.cortexkit.alfonso.bridge.quotas.Button
import io.cortexkit.alfonso.bridge.quotas.CreditPool
import io.cortexkit.alfonso.bridge.quotas.Limit
import io.cortexkit.alfonso.bridge.quotas.ResetUse
import io.cortexkit.alfonso.bridge.quotas.SavedResets
import io.cortexkit.alfonso.bridge.quotas.UnmeteredPool
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.HoldButton
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.Meter
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.QuotaWords
import io.cortexkit.alfonso.words.R

@Composable
internal fun QuotaAccount(account: OpenAccount, words: QuotaWords, does: (OnQuotas) -> Unit, actions: TroubleActions?) {
    val page = account.page
    val close = { does(OnQuotas.Close) }
    val working = page?.resets?.rows?.any { it.button == Button.Working } == true
    val title = page?.row?.name?.let(::exact) ?: page?.providerName?.let(::own) ?: say(R.string.quotas_title)
    Sheet(close, title, isHeld = working, over = page?.providerName?.let(::own), closeAtStart = true, isFull = page?.row?.trouble != null) {
        WatchHand(does) {
            Column {
                if (page == null) {
                    Note(say(words.notThereYet()))
                } else {
                    page.row.trouble?.let { TroubleLines(it, actions) }
                    words.standing(page)?.let { Note(say(it)) }
                    page.organisation?.let { Note(own(it)) }
                    AccountLimits(page, words)
                    page.resets?.let { SavedResets(it, page, words, actions) { does(OnQuotas.Held(account.key, it)) } }
                    Reading(page, words)
                    page.resets?.takeIf { it.byItself == ResetUse.ByHand }?.let { Note(say(words.byItself(page, it))) }
                }
            }
        }
    }
}

@Composable
private fun AccountLimits(page: AccountPage, words: QuotaWords) {
    val row = page.row
    if (row.limits.isNotEmpty()) {
        Section(say(R.string.quotas_limits))
        Card {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) { for (limit in row.limits) QuotaLimit(limit, words, exactTime = true) }
        }
    } else if (row.age is Age.NoReading && row.trouble == null) {
        Note(say(words.notThereYet()))
    }
    if (row.unmetered.isNotEmpty()) {
        Section(say(R.string.quotas_pools))
        Card { for (pool in row.unmetered) Unmetered(pool, words) }
    }
    if (row.credit.isNotEmpty()) {
        Section(say(R.string.quotas_credit_heading))
        Card { for (pool in row.credit) Credit(pool, words) }
    }
}

@Composable
internal fun QuotaLimit(limit: Limit, words: QuotaWords, exactTime: Boolean) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        val amount = timed { words.used(limit, it) }
        MeterWords(say(words.limit(limit.name)), amount)
        Meter((limit.usedPercent / 100).toFloat(), limit.tone.paint())
        if (exactTime) timed { words.startsOver(limit, it) }?.let { Paragraph(it, Letters.Small) }
    }
}

@Composable
internal fun Unmetered(pool: UnmeteredPool, words: QuotaWords) {
    MeterWords(pool.title?.let(::own) ?: say(R.string.quotas_pools), say(words.charge(pool)))
}

@Composable
internal fun Credit(pool: CreditPool, words: QuotaWords) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        MeterWords(own(pool.label), say(words.credit(pool)))
        pool.used?.let { Meter(it.toFloat(), if (pool.isEmpty) Tone.Brick else Tone.Moss) }
        timed { words.creditNote(pool, it) }?.let { Paragraph(it, Letters.Small) }
    }
}

@Composable
internal fun MeterWords(title: Words, value: Words?) {
    if (value == null || LocalDensity.current.fontScale > 1.3f) {
        Paragraph(title, Letters.Meta)
        value?.let { Paragraph(it, Letters.Small) }
    } else Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Column(Modifier.weight(1f)) { Paragraph(title, Letters.Meta) }
        Paragraph(value, Letters.Small)
    }
}

@Composable
private fun SavedResets(resets: SavedResets, page: AccountPage, words: QuotaWords, actions: TroubleActions?, hold: (io.cortexkit.alfonso.bridge.quotas.ResetKind?) -> Unit) {
    Section(say(R.string.quotas_saved_resets))
    Card {
        Paragraph(say(words.available(resets)), Letters.Title)
        timed { words.expiries(resets, it) }?.let { Paragraph(it, Letters.Small) }
    }
    for (row in resets.rows) {
        words.kind(row)?.let {
            Card {
                Paragraph(say(it), Letters.Title)
                timed { now -> words.expires(row, now) }?.let { expiry -> Paragraph(expiry, Letters.Small) }
                words.kindNote(row)?.let { note -> Paragraph(say(note), Letters.Small) }
            }
        }
        val below = timed { words.below(row, page, it) }
        row.button?.let { button ->
            val press = when (button) {
                Button.Hold, is Button.HoldAgain -> Press.Yes
                Button.Working -> Press.UnderWay
                is Button.Blocked -> Press.Not(checkNotNull(below))
            }
            HoldButton(say(words.button(button)), { hold(row.kind) }, press)
            if (press == Press.Yes && below != null) Note(below)
        }
        val trouble = row.trouble
        if (trouble != null) TroubleLines(trouble, actions)
        else row.outcome?.let { outcome -> timed { words.outcome(outcome, page, it) }?.let { Note(it) } }
    }
    if (resets.byItself != ResetUse.ByHand) Note(say(words.byItself(page, resets)))
}

@Composable
private fun Reading(page: AccountPage, words: QuotaWords) {
    val row = page.row
    Section(say(R.string.quotas_reading_heading))
    RowsCard {
        row.plan?.let { Line(say(R.string.quotas_plan), own(it)) }
        val read = timed { words.read(page, it) } ?: say(R.string.quota_no_number)
        Line(say(R.string.quotas_read), read)
        if (row.trouble == null) {
            when (val age = row.age) {
                is Age.Old -> timed { words.age(age, it) }?.let { Line(say(R.string.quotas_refresh), it) }
                is Age.Stale -> timed { words.refresh(age, it) }?.let { Line(say(R.string.quotas_refresh), it) }
                Age.Fresh, is Age.NoReading -> Unit
            }
            words.whyNot(row.age)?.let { Line(say(R.string.quotas_why), say(it)) }
        }
        words.on(page)?.let { Line(say(R.string.quotas_on), say(it)) }
    }
}
