package io.cortexkit.alfonso.mail

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import io.cortexkit.alfonso.bridge.mail.Content
import io.cortexkit.alfonso.bridge.mail.OnMail
import io.cortexkit.alfonso.bridge.mail.Pick
import io.cortexkit.alfonso.bridge.mail.PickRow
import io.cortexkit.alfonso.bridge.mailrules.PickRowWords
import io.cortexkit.alfonso.bridge.mailrules.PickWords
import io.cortexkit.alfonso.bridge.mailrules.Private
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.flow.collectLatest

/** All addresses that the computers know. Those that can't be taken stand there as well, each with its reason. */
@Composable
internal fun PickPage(pick: Pick, words: PickWords, presses: Presses, does: (OnMail) -> Unit, back: () -> Unit) {
    val state = rememberPage("pick")
    TellsTouch(state, does)
    val rows = pick.rows.zip(words.rows)
    val noMatch = words.noMatch?.let { say(it) }
    val below = words.below.map { say(it) }
    val addThere = words.addThere?.let { say(it) }
    Page(
        say(words.title), back, say(R.string.page_back), state = state, tellsTouch = true,
        above = { SearchField(say(words.search), pick.query.text, { does(OnMail.Searched(Private(it))) }, isPrivate = true) },
    ) {
        rowsCard(rows, { (row, _) -> row.key }) { (row, its) -> Pickable(row, its) { does(OnMail.Picked(row.key)) } }
        if (noMatch != null) note(noMatch)
        for (one in below) note(one)
        item("connect") {
            RowsCard { Row(say(words.connect), end = End.Arrow, onTap = { presses.on { (it as? Content.Pick)?.pick?.connect } }, press = pick.connect.asPress) }
        }
        if (addThere != null) note(addThere)
    }
}

@Composable
private fun Pickable(row: PickRow, words: PickRowWords, picks: () -> Unit) {
    val canBeTaken = row.whyNot == null
    Row(
        address(words.address), words.line?.let { say(it) }, row.mailbox.source.start, End.Arrow.takeIf { canBeTaken }, picks,
        // The line below the address says why.
        if (canBeTaken) Press.Yes else Press.Not(),
    )
}

/**
 * New addresses come in while somebody looks at the list, and the core puts them where they belong. It waits with that while a finger is on the list or the
 * list still moves, or somebody would press another row than the one that they saw.
 */
@Composable
private fun TellsTouch(state: PageState, does: (OnMail) -> Unit) {
    val tells by rememberUpdatedState(does)
    LaunchedEffect(state) {
        var said = false
        fun says(touches: Boolean) {
            if (said != touches) tells(OnMail.Touching(touches))
            said = touches
        }
        try {
            snapshotFlow { state.isTouched || !state.isAtRest }.collectLatest {
                // Between the finger and the fling that it has begun, nothing moves for a moment.
                if (!it && said) withFrameNanos {}
                says(it)
            }
        } finally {
            says(false)
        }
    }
}
