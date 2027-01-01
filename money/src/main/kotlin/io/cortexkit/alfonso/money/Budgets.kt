package io.cortexkit.alfonso.money

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.budgets.Outcome
import io.cortexkit.alfonso.bridge.budgets.Row as BudgetLine
import io.cortexkit.alfonso.bridge.budgets.Section
import io.cortexkit.alfonso.bridge.budgets.Shown
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.bridge.features.BudgetsPage
import io.cortexkit.alfonso.bridge.features.OnBudgets
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.ValueLine
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.timedAll
import io.cortexkit.alfonso.words.BudgetWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed

enum class ToBudgets { Back, Quotas }

/**
 * Spending as reported by the core: first the numbers and what is wrong with them. How limits work stands in a sheet of its own. The page never adds
 * totals, tests limits or orders spenders.
 */
@Composable
fun BudgetsScreen(page: BudgetsPage?, does: (OnBudgets) -> Unit, goes: (ToBudgets) -> Unit) {
    val clock = clock()
    val computers = page?.computers
    val words = remember(computers, clock) { BudgetWords({ computers?.get(it) }, clock) }
    val data = page?.page
    val shown = data?.shown
    val sections = remember(shown?.rows) { shown?.rows.orEmpty().groupBy { it.section } }
    var check by rememberSaveable { mutableStateOf(false) }
    var explains by rememberSaveable { mutableStateOf(false) }
    val refresh = { does(OnBudgets.Read) }
    val toQuotas = if (rememberOffers().has(AppPart.Quotas)) ({ goes(ToBudgets.Quotas) }) else null
    Page(say(R.string.budgets_title), { goes(ToBudgets.Back) }, say(R.string.page_back),
        actions = if (shown == null) null else ({ RoundButton(Sign.Info, say(R.string.budget_how), { explains = true }) }),
        hasCome = data != null && !data.isReading, pull = Pull(say(R.string.quotas_refresh), false, refresh)) {
        if (data == null) return@Page
        data.cannotRead?.let { problem ->
            item("cannot-read", "notice") {
                val lines = timedAll { now ->
                    val heading = words.cannotRead(problem, shown, now)
                    listOfNotNull(Timed(heading.title, heading.changesAt), heading.text?.let { Timed(it, heading.changesAt) })
                }
                if (shown == null) {
                    Empty(say(lines.first().words), Sign.Clock, lines.getOrNull(1)?.words?.let { say(it) }) { SmallButton(say(R.string.try_again), refresh) }
                } else for (line in lines) Note(say(line.words))
            }
        }
        if (shown != null && page != null) {
            if (data.cannotRead == null) item("read", "notice") { timed(isSteady = true) { words.read(shown, it) }?.let { Note(it) } }
            fun rows(section: Section) = sections[section].orEmpty()
            for (row in rows(Section.Overall)) item(row.key.text, "overall") { OverallCard(row, words) }
            for (line in words.differ(shown)) note(say(line))
            uncounted(rows(Section.Uncounted), shown, words, does)
            fun spenders(section: Section, after: InCard? = null) {
                // The limit for everyone without one of their own is a rule, and stands with the others.
                val rows = rows(section).filter { it.what != What.EveryFonso }
                if (rows.isEmpty()) return
                item("heading ${section.name}", "section") { words.section(section)?.let { ColumnsHeading(say(it)) } }
                inCard(rows.map { row -> InCard(row.key.text) { Spender(row, shown, page, words, does) } } + listOfNotNull(after))
            }
            spenders(Section.Computers)
            spenders(Section.Fonsos)
            spenders(Section.Projects)
            val quotas = toQuotas?.let { goesThere -> InCard("to-quotas") { Row(say(R.string.budget_subscriptions_link), end = End.Arrow, onTap = goesThere, tone = Tone.Link) } }
            spenders(Section.SignIns, quotas)
            if (rows(Section.SignIns).isEmpty() && quotas != null) inCard(listOf(quotas))
            media(rows(Section.Media), shown, words) { check = true }
            val rules = rows(Section.Fonsos).filter { it.what == What.EveryFonso } + rows(Section.AtLimit)
            if (rules.isNotEmpty()) {
                words.section(Section.AtLimit)?.let { section(say(it)) }
                rowsCard(rules, { it.key.text }) { Rule(it, shown, words) }
            }
            if (rows(Section.Reached).isNotEmpty()) {
                words.section(Section.Reached)?.let { section(say(it)) }
                rowsCard(rows(Section.Reached), { it.key.text }) { ReachedRow(it, shown, words, does) }
            }
        } else {
            if (data.cannotRead == null) item("no-computers", "notice") { Empty(say(R.string.conn_no_computers), Sign.Computer) }
            if (toQuotas != null) item("to-quotas", "other-page") {
                Box(Modifier.padding(horizontal = 24.dp, vertical = 6.dp)) { TextLink(say(R.string.budget_subscriptions_link), toQuotas) }
            }
        }
    }
    if (check && page != null) MediaCheck(page.check, page.faces, words, does) { check = false }
    if (explains && shown != null) LimitsExplained(shown, words) { explains = false }
    // Amounts that come back later don't open it again by themselves. While nothing was read yet, somebody may only have come back to the app.
    if (explains && data != null && !data.isReading && shown == null) LaunchedEffect(Unit) { explains = false }
}

/** One line of a card in which not every line is a row of the core. */
private class InCard(val key: String, val row: @Composable () -> Unit)

private fun PageScope.inCard(lines: List<InCard>) = rowsCard(lines, { it.key }) { it.row() }

private fun PageScope.uncounted(rows: List<BudgetLine>, shown: Shown, words: BudgetWords, does: (OnBudgets) -> Unit) {
    val many = rows.size > 1
    if (many) note(say(R.string.budget_uncounted_many))
    rowsCard(rows, { it.key.text }) { row ->
        val key = row.what as? What.Uncounted ?: return@rowsCard
        val title = if (many) words.title(key, shown) else words.uncounted(key)
        // On its page the person can say what it costs.
        title?.let { Row(say(it), if (many) say(words.calls(key)) else null, end = End.Arrow, onTap = { does(OnBudgets.OpenSignIn(shown.computer.key, key.credential)) }) }
    }
}

@Composable
private fun Spender(row: BudgetLine, shown: Shown, page: BudgetsPage, words: BudgetWords, does: (OnBudgets) -> Unit) {
    val more = row.what as? What.More ?: return SpenderRow(row, shown, page.faces, words)
    words.title(more, shown)?.let { Row(say(it), end = End.Unfolds(more.isOpen), onTap = { does(OnBudgets.Unfold(more.list, !more.isOpen)) }) }
}

/** The rules for generated media. Those that this phone can't show stand above them, because the list looks whole without that. */
private fun PageScope.media(rows: List<BudgetLine>, shown: Shown, words: BudgetWords, checks: () -> Unit) {
    if (rows.isEmpty()) return
    words.section(Section.Media)?.let { section(say(it)) }
    for (row in rows) (row.what as? What.AboutMedia)?.let(words::hidden)?.let { note(say(it)) }
    val rules = rows.filter { it.what !is What.AboutMedia }.map { row ->
        InCard(row.key.text) {
            when (val what = row.what) {
                is What.MediaRule -> words.title(what, shown)?.let { Row(say(it), say(words.allows(what.mediaRule.allowance)), Start.ATile(OnTile.ASign(Sign.Picture))) }
                else -> Rule(row, shown, words)
            }
        }
    }
    // The invented computer of the demo has no answer to it.
    val check = InCard("check-fonso") { Row(say(R.string.budget_check), end = End.Arrow, onTap = checks, tone = Tone.Link) }.takeIf { WaysOut.areOpen }
    (rules + listOfNotNull(check)).let { if (it.isNotEmpty()) inCard(it) }
}

@Composable
private fun Rule(row: BudgetLine, shown: Shown, words: BudgetWords) {
    words.rule(row, shown)?.let { rule -> ValueLine(say(rule.name), dotted(rule.values.map { say(it) })) }
}

@Composable
private fun ReachedRow(row: BudgetLine, shown: Shown, words: BudgetWords, does: (OnBudgets) -> Unit) {
    val reached = row.what as? What.Reached ?: return
    val title = say(words.title(reached, shown) ?: return)
    val second = timed { now -> words.at(reached, now) }
    val start = Start.ASign(Sign.Pause, Tone.Soft, isAsWideAsFace = true)
    val waits = reached.outcome as? Outcome.Waits ?: return Row(title, second, start)
    Row(title, second, start, End.Value(say(R.string.open_card), Tone.Link), { does(OnBudgets.OpenApproval(waits.computer, waits.card)) })
}
