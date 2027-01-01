package io.cortexkit.alfonso.keys

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.KeysToChange
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.ToDoRow
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberOneTap
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R

/**
 * The keys and passwords that a removed computer had, to tick off one by one. Each is changed at the company that gave it, and the app can't see that. So
 * only the person knows which are done.
 *
 * While a tick is being written nothing here can be tapped, and nothing looks different, because that is over in a moment.
 *
 * @param does gets the number of what was tapped, as the core has given it for this list.
 */
@Composable
fun KeysToChangeScreen(list: KeysToChange, does: (Long) -> Unit) {
    val tap = rememberOneTap(list)
    val taps = { number: Long? -> if (number != null) tap.takes { does(number) } }
    Page(say(list.words.title), { taps(list.close) }, say(R.string.page_back)) {
        item("about") { Note(say(list.words.text)) }
        // Two of them can have the same name, and only the place tells them apart.
        rowsCard(list.words.rows.withIndex().toList(), { "key ${it.index}" }) { (at, key) ->
            ToDoRow(own(key.name), key.changed, { taps(list.rows.getOrNull(at)) }, key.kind?.let { say(it) }, state = say(key.state), isHeld = list.rows.isEmpty())
        }
        item("incomplete") { Note(say(list.words.incomplete)) }
        item("delete") { MainButton(say(list.words.delete), { taps(list.delete) }, look = ButtonLook.Plain) }
    }
}
