package io.cortexkit.alfonso.money

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row as Along
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.budgets.Amount
import io.cortexkit.alfonso.bridge.budgets.Amounts
import io.cortexkit.alfonso.bridge.budgets.AtLimit
import io.cortexkit.alfonso.bridge.budgets.Outcome
import io.cortexkit.alfonso.bridge.budgets.Row as BudgetLine
import io.cortexkit.alfonso.bridge.budgets.Section
import io.cortexkit.alfonso.bridge.budgets.Shown
import io.cortexkit.alfonso.bridge.budgets.Tone as BudgetTone
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.bridge.features.BudgetsPage
import io.cortexkit.alfonso.bridge.features.OnBudgets
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Meter
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowBadge
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.timedAll
import io.cortexkit.alfonso.words.BudgetWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed

enum class ToBudgets { Back, Quotas }

/** Spending as reported by the core. The page never adds totals, tests limits or orders spenders. */
@Composable
fun BudgetsScreen(page: BudgetsPage?, does: (OnBudgets) -> Unit, goes: (ToBudgets) -> Unit) {
    val clock = clock()
    val computers = page?.computers
    val words = remember(computers, clock) { BudgetWords({ computers?.get(it) }, clock) }
    val data = page?.page
    val shown = data?.shown
    val sections = remember(shown?.rows) { shown?.rows.orEmpty().groupBy { it.section } }
    var check by rememberSaveable { mutableStateOf(false) }
    val refresh = { does(OnBudgets.Read) }
    val leadsToQuotas = rememberOffers().has(AppPart.Quotas)
    Page(say(R.string.budgets_title), { goes(ToBudgets.Back) }, say(R.string.page_back),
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
            if (data.cannotRead == null) item("read", "notice") { timed { words.read(shown, it) }?.let { Note(it) } }
            for ((section, rows) in sections) {
                words.section(section)?.let { this.section(say(it)) }
                budgetRows(section, rows, shown, page.faces, words, does)
                when (section) {
                    Section.Media -> item("check-fonso", "action") {
                        Box(Modifier.padding(horizontal = 16.dp, vertical = 6.dp)) { SmallButton(say(R.string.budget_check), { check = true }) }
                    }
                    Section.AtLimit -> note(say(words.change(shown)))
                    else -> Unit
                }
            }
        } else if (data.cannotRead == null) {
            item("no-computers", "notice") { Empty(say(R.string.conn_no_computers), Sign.Computer) }
        }
        if (leadsToQuotas) item("to-quotas", "other-page") {
            Box(Modifier.padding(horizontal = 24.dp, vertical = 6.dp)) { TextLink(say(R.string.quotas_title), { goes(ToBudgets.Quotas) }) }
        }
    }
    if (check && page != null) MediaCheck(page.check, page.faces, words, does) { check = false }
}

private fun PageScope.budgetRows(
    section: Section, rows: List<BudgetLine>, shown: Shown, faces: Map<FonsoId, Face>, words: BudgetWords, does: (OnBudgets) -> Unit,
) {
    when (section) {
        Section.About -> for (row in rows) item(row.key.text, "budget-about") {
            Note(say(R.string.budgets_about))
            for (line in timedAll { words.text(row.what, shown, it) }) Note(say(line.words))
        }
        Section.Uncounted -> {
            val many = rows.size > 1
            if (many) note(say(R.string.budget_uncounted_many))
            rowsCard(rows, { it.key.text }) { row ->
                val what = row.what
                if (what is What.Uncounted) UncountedKey(what, shown, words, many) { does(OnBudgets.OpenSignIn(shown.computer.key, what.credential)) }
                else BudgetRow(row, shown, faces, words, does)
            }
        }
        Section.Overall -> {
            rowsCard(rows, { it.key.text }) { BudgetRow(it.copy(notes = emptyList()), shown, faces, words, does) }
            for (row in rows) for (note in row.notes) note(say(words.note(note)))
        }
        else -> rowsCard(rows, { it.key.text }) { BudgetRow(it, shown, faces, words, does) }
    }
}

@Composable
private fun UncountedKey(key: What.Uncounted, shown: Shown, words: BudgetWords, many: Boolean, opens: () -> Unit) {
    val title = if (many) words.title(key, shown) else words.uncounted(key)
    val second = if (many) timedAll { words.text(key, shown, it) }.firstOrNull()?.let { say(it.words) } else null
    // On its page the person can say what it costs.
    title?.let { Row(say(it), second, end = End.Arrow, onTap = opens) }
}

@Composable
private fun BudgetRow(row: BudgetLine, shown: Shown, faces: Map<FonsoId, Face>, words: BudgetWords, does: (OnBudgets) -> Unit) {
    val what = row.what
    val title = words.title(what, shown)?.let { say(it) }
    val lines = timedAll { words.text(what, shown, it) }
    val second = lines.firstOrNull()?.let { say(it.words) }
    val start = when (what) {
        What.Overall -> Start.ATile(OnTile.ASign(Sign.Globe))
        is What.Computer -> Start.ATile(OnTile.ASign(Sign.Computer))
        is What.Fonso -> Start.AFace(faces[what.id]?.shown() ?: FaceOf(null))
        is What.Reached -> Start.ASign(Sign.Bad, Tone.Soft)
        else -> null
    }
    if (what is What.More && title != null) {
        Row(title, end = End.Unfolds(what.isOpen), onTap = { does(OnBudgets.Unfold(what.list, !what.isOpen)) })
        return
    }
    val waits = (what as? What.Reached)?.outcome as? Outcome.Waits
    if (waits != null && title != null) {
        Row(title, second, start, End.Value(say(R.string.open_card), Tone.Link), { does(OnBudgets.OpenApproval(waits.computer, waits.card)) })
        return
    }
    Column {
        val amounts = row.amounts
        val badge = amounts?.mark?.let { RowBadge(say(words.mark(it)), if (it == AtLimit.Refuses) Tone.Brick else Tone.Amber, outlined = true) }
        if (title != null) Row(title, second, start, badges = listOfNotNull(badge))
        val remaining = if (title == null) lines else lines.drop(1)
        if (amounts != null || remaining.isNotEmpty() || row.notes.isNotEmpty()) {
            // A title has its own room above it.
            val above = if (title == null) 12.dp else 0.dp
            Column(Modifier.padding(start = 16.dp, end = 16.dp, top = above, bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                amounts?.let { BudgetAmounts(it, what, words) }
                for (line in remaining) Paragraph(say(line.words), Letters.Second)
                for (note in row.notes) Paragraph(say(words.note(note)), Letters.Small)
            }
        }
    }
}

@Composable
private fun BudgetAmounts(amounts: Amounts, what: What, words: BudgetWords) {
    if (LocalDensity.current.fontScale > 1.3f) {
        BudgetAmount(R.string.budget_today, amounts.today, what, words)
        BudgetAmount(R.string.budget_this_month, amounts.month, what, words)
    } else Along(horizontalArrangement = Arrangement.spacedBy(20.dp)) {
        Column(Modifier.weight(1f)) { BudgetAmount(R.string.budget_today, amounts.today, what, words) }
        Column(Modifier.weight(1f)) { BudgetAmount(R.string.budget_this_month, amounts.month, what, words) }
    }
}

@Composable
private fun BudgetAmount(label: Int, amount: Amount, what: What, words: BudgetWords) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Paragraph(say(label), Letters.Small)
        InLine {
            Paragraph(say(words.amount(amount, what)), Letters.Title, if (amount.reached && amount.bar?.tone == BudgetTone.Red) Tone.Brick else Tone.Ink)
            words.limit(amount, what)?.let { Paragraph(say(it), Letters.Small) }
        }
        amount.bar?.let { bar ->
            Meter(bar.filled / 1_000f, when (bar.tone) {
                BudgetTone.Green -> Tone.Moss
                BudgetTone.Amber -> Tone.Amber
                BudgetTone.Red -> Tone.Brick
            })
        }
    }
}
