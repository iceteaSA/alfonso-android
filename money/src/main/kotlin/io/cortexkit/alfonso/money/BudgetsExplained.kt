package io.cortexkit.alfonso.money

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.budgets.Shown
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.BudgetWords
import io.cortexkit.alfonso.words.R

/** How the limits on the page work. It's made of the reply that the page shows now, so a rule that changes meanwhile changes here, too. */
@Composable
internal fun LimitsExplained(shown: Shown, words: BudgetWords, close: () -> Unit) {
    val all = remember(shown, words) { words.explained(shown) }
    ListSheet(close, say(R.string.budget_how), actions = { RoundButton(Sign.Close, say(R.string.page_close), it) }, isAboutOne = true) {
        items(all.size, { it }, "explained") { at ->
            val one = all[at]
            Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp), Arrangement.spacedBy(2.dp)) {
                Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(say(one.title), Letters.RowName) }
                for (line in one.lines) Paragraph(say(line))
            }
        }
    }
}
