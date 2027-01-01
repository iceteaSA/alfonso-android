package io.cortexkit.alfonso.money

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.Placeable
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.budgets.Amount
import io.cortexkit.alfonso.bridge.budgets.Amounts
import io.cortexkit.alfonso.bridge.budgets.AtLimit
import io.cortexkit.alfonso.bridge.budgets.Note
import io.cortexkit.alfonso.bridge.budgets.Row as BudgetLine
import io.cortexkit.alfonso.bridge.budgets.Shown
import io.cortexkit.alfonso.bridge.budgets.Tone as BudgetTone
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.ui.Badge
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Face
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Meter
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tile
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.BudgetWords
import io.cortexkit.alfonso.words.R
import kotlin.math.max

/** Wide enough for "$1,234.56". Every row has these widths, so the amounts stand below each other although a list measures each row alone. */
private val COLUMN = 68.sp
private val BETWEEN = 6.dp
private val BEHIND_FACE = 10.dp

/** Above this size of the letters two columns leave no room for a name, so a row has its amounts below it and the headings have no columns. */
private const val LARGEST_IN_COLUMNS = 1.2f

@Composable
private fun hasColumns() = LocalDensity.current.fontScale <= LARGEST_IN_COLUMNS

/** The heading of a list of spenders, with what the two columns of its rows are. */
@Composable
internal fun ColumnsHeading(words: Words) {
    if (!hasColumns()) return Section(words)
    val width = with(LocalDensity.current) { COLUMN.toDp() }
    Section(words, end = {
        // The heading stands nearer to the edge of the page than the amounts in the card do.
        Row(Modifier.semantics(mergeDescendants = true) {}.padding(end = 10.dp), Arrangement.spacedBy(BETWEEN)) {
            for (period in listOf(R.string.budget_today, R.string.budget_month)) {
                Box(Modifier.width(width), Alignment.CenterEnd) { Paragraph(say(period), Letters.Meta, Tone.Soft) }
            }
        }
    })
}

/** What everybody has spent together, and how full the limits are. */
@Composable
internal fun OverallCard(row: BudgetLine, words: BudgetWords) {
    val amounts = row.amounts
    Card {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            if (amounts != null) {
                if (hasColumns()) Row(horizontalArrangement = Arrangement.spacedBy(20.dp)) {
                    Box(Modifier.weight(1f)) { OverallAmount(R.string.budget_today, amounts.today, words) }
                    Box(Modifier.weight(1f)) { OverallAmount(R.string.budget_this_month, amounts.month, words) }
                } else {
                    OverallAmount(R.string.budget_today, amounts.today, words)
                    OverallAmount(R.string.budget_this_month, amounts.month, words)
                }
                amounts.mark?.let { Mark(it, words) }
            }
            for (note in row.notes) words.note(note)?.let { Paragraph(say(it), Letters.Small) }
        }
    }
}

@Composable
private fun OverallAmount(period: Int, amount: Amount, words: BudgetWords) {
    Column(Modifier.semantics(mergeDescendants = true) {}, Arrangement.spacedBy(4.dp)) {
        Paragraph(say(period), Letters.Small)
        val limit = say(words.limitOf(amount) ?: words.noLimit())
        if (amount.limit != null) InLine {
            Paragraph(spent(amount, words), Letters.Title, toneOf(amount))
            Paragraph(limit, Letters.Small)
        } else {
            Paragraph(spent(amount, words), Letters.Title, toneOf(amount))
            Paragraph(limit, Letters.Small)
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

/** A dash says nothing when it's read aloud. */
@Composable
private fun spent(amount: Amount, words: BudgetWords): Words {
    val shown = say(words.spent(amount))
    return if (amount.spent == null) shown.saidAs(say(R.string.budget_no_amount_said)) else shown
}

/** Only a 0 that somebody has reported is pale. What nobody knows isn't one. */
private fun toneOf(amount: Amount) = when {
    amount.reached && amount.bar?.tone == BudgetTone.Red -> Tone.Brick
    amount.spent == 0L -> Tone.Faint
    else -> Tone.Ink
}

@Composable
private fun Mark(mark: AtLimit, words: BudgetWords) = Badge(say(words.mark(mark)), if (mark == AtLimit.Refuses) Tone.Brick else Tone.Amber)

/** A computer, a Fonso, a project or a sign-in with what it has spent. */
@Composable
internal fun SpenderRow(row: BudgetLine, shown: Shown, faces: Map<FonsoId, Face>, words: BudgetWords) {
    val what = row.what
    val title = words.title(what, shown)?.let { say(it) } ?: return
    val second = words.second(what)?.let { say(it) }
    val report = (what as? What.Computer)?.let { computer -> timed { now -> words.outOfDate(computer.report, now) } }
    val differs = (what as? What.Computer)?.let(words::differ).orEmpty()
    val notes = row.notes.mapNotNull(words::note)
    SpenderLayout(
        start = {
            when (what) {
                is What.Computer -> Tile(OnTile.ASign(Sign.Computer))
                is What.Fonso -> Face(faces[what.id]?.shown() ?: FaceOf(null))
                is What.SignIn -> Tile(OnTile.AProvider(what.name?.provider, title))
                else -> Tile(OnTile.ASign(Sign.Folder))
            }
        },
        name = title,
        details = {
            second?.let { Box { Paragraph(it, Letters.Small) } }
            report?.let { Box { Paragraph(it, Letters.Small, Tone.Amber) } }
            for (line in differs) Box { Paragraph(say(line), Letters.Small) }
            row.amounts?.mark?.let { Box(Modifier.padding(top = 3.dp)) { Mark(it, words) } }
        },
        amounts = row.amounts,
        words = words,
        notes = { for (note in notes) Box { Paragraph(say(note), Letters.Small, Tone.Amber) } },
    )
}

/** What stands below the first line of a row, and where. */
private class Placed(val piece: Placeable, val x: Int, val y: Int)

/** An amount with its limit below it. */
private class Measured(val lines: List<Placeable>) {
    val width = lines.maxOf { it.width }
    val height = lines.sumOf { it.height }
}

private fun List<Measurable>.within(width: Int) = Measured(map { it.measure(Constraints(maxWidth = width)) })
private fun List<Measurable>.wanted() = maxOfOrNull { it.maxIntrinsicWidth(Constraints.Infinity) } ?: 0

/**
 * The amounts of a row stand in the columns of its list. Where the name would have to break inside of a word for that, or an amount is too long, they
 * go below the name, each with its period above it. Nothing is ever cut off.
 *
 * @param details small lines below the name. Those that are longer than the room beside the columns stand below the whole line.
 * @param notes sentences below everything.
 */
@Composable
private fun SpenderLayout(
    start: @Composable () -> Unit, name: Words, details: @Composable () -> Unit, amounts: Amounts?, words: BudgetWords, notes: @Composable () -> Unit,
) {
    val hasColumns = hasColumns()
    // Compose takes a hyphen for a place where a line may end, and Android then breaks "home-pc" behind the p. Only a space is one for both.
    val isWhole = remember(name) { text(name).let { ' ' !in it || '-' in it } }
    val pieces = listOf<@Composable () -> Unit>(
        { Box { start() } }, { Box { Paragraph(name, Letters.Title) } }, details,
        { amounts?.let { Spent(R.string.budget_today, it.today, words) } }, { amounts?.let { Spent(R.string.budget_this_month, it.month, words) } },
        // They get no place where the amounts have theirs in the columns.
        { if (amounts != null) for (period in listOf(R.string.budget_today, R.string.budget_this_month)) Period(period) },
        notes,
    )
    Layout(pieces, Modifier.semantics(mergeDescendants = true) {}.fillMaxWidth().heightIn(min = 50.dp).padding(horizontal = 16.dp, vertical = 10.dp)) { measurables, constraints ->
        val (starts, names, small, today, month) = measurables
        val periods = measurables[5]
        val sentences = measurables[6]
        val both = listOf(today, month).filter { it.isNotEmpty() }
        val whole = constraints.maxWidth
        val picture = starts.single().measure(Constraints(maxWidth = whole))
        val title = names.single()
        val from = picture.width + BEHIND_FACE.roundToPx()
        val column = COLUMN.roundToPx()
        val between = BETWEEN.roundToPx()

        val besideName = whole - from - 2 * (column + between)
        val needed = if (isWhole) title.maxIntrinsicWidth(Constraints.Infinity) else title.minIntrinsicWidth(Constraints.Infinity)
        val widest = both.maxOfOrNull { it.wanted() } ?: 0
        val isInColumns = both.isNotEmpty() && hasColumns && needed <= besideName && widest <= column

        val room = max(0, if (isInColumns) besideName else whole - from)
        val named = title.measure(Constraints(maxWidth = room))
        val areBelowName = small.wanted() <= room || !isInColumns
        val said = small.map { it.measure(Constraints(maxWidth = if (areBelowName) room else whole - from)) }
        val saidHigh = said.sumOf { it.height }
        val block = named.height + if (areBelowName) saidHigh else 0
        val right = if (isInColumns) both.map { it.within(column) } else emptyList()
        val first = max(max(picture.height, block), right.maxOfOrNull { it.height } ?: 0)

        var height = first
        val lower = ArrayList<Placed>()
        if (!areBelowName) height += 2.dp.roundToPx()
        var next = if (areBelowName) (first - block) / 2 + named.height else height
        for (line in said) {
            lower += Placed(line, from, next)
            next += line.height
        }
        if (!areBelowName) height = next
        if (both.isNotEmpty() && !isInColumns) {
            val gap = 8.dp.roundToPx()
            val wanted = max(widest, periods.wanted())
            // Below the name if they have room there, or else below the picture as well, or one below the other.
            val at = if (2 * wanted + gap <= whole - from) from else 0
            val half = (whole - at - gap) / 2
            val areBeside = wanted <= half
            var lowest = height
            for ((index, one) in both.withIndex()) {
                var y = gap + if (areBeside) height else lowest
                for (line in (listOf(periods[index]) + one).within(if (areBeside) half else whole).lines) {
                    lower += Placed(line, if (areBeside) at + index * (half + gap) else 0, y)
                    y += line.height
                }
                lowest = max(lowest, y)
            }
            height = lowest
        }
        if (sentences.isNotEmpty()) {
            val at = if (hasColumns) from else 0
            height += 4.dp.roundToPx()
            for (sentence in sentences) {
                lower += Placed(sentence.measure(Constraints(maxWidth = whole - at)), at, height)
                height += lower.last().piece.height
            }
        }

        // A row of one line is as high as a finger needs, and stands in the middle of that.
        val above = max(0, constraints.minHeight - height) / 2
        layout(whole, max(height, constraints.minHeight)) {
            picture.placeRelative(0, above + (first - picture.height) / 2)
            named.placeRelative(from, above + (first - block) / 2)
            for ((index, one) in right.withIndex()) {
                val end = whole - (right.lastIndex - index) * (column + between)
                var y = above + (first - one.height) / 2
                for (line in one.lines) {
                    line.placeRelative(end - line.width, y)
                    y += line.height
                }
            }
            for (one in lower) one.piece.placeRelative(one.x, above + one.y)
        }
    }
}

/** The amount and below it its limit. The heading of the column isn't a part of the row, so whoever listens gets the period with the amount. */
@Composable
private fun Spent(period: Int, amount: Amount, words: BudgetWords) {
    val spent = spent(amount, words)
    Box { Paragraph(spent.saidAs(say(period) + spent), Letters.RowName, toneOf(amount)) }
    words.limitOf(amount)?.let { Box { Paragraph(say(it), Letters.Meta, Tone.Soft) } }
}

/** Above an amount that stands in no column. It's said with the amount already. */
@Composable
private fun Period(period: Int) = Box(Modifier.clearAndSetSemantics {}) { Paragraph(say(period), Letters.Small) }
