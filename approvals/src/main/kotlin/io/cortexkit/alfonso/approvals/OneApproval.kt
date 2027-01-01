package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.ApprovalPage
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R

/**
 * The approval with which this place was opened, as soon as the core has it.
 *
 * The core has one approval at a time. Right after the person has opened another one, [newest] is still the card before, with a yes on it. Whoever
 * then taps on what they take for their card would allow something else. So the page waits with its wheel until the core names this very card.
 * The id on the page itself can't tell the two apart: a change of settings goes over to a newer card, and then the page has the id of that one.
 *
 * @param card what the place was opened with.
 * @param newest the approval that the core has open now, whichever that is.
 * @param does gets the number of the page that the person saw, which goes back to the core with what they did.
 */
@Composable
fun OneApproval(
    card: ApprovalKey, newest: ApprovalPage?, means: Means?, faces: (String) -> Face?, does: (number: Long, what: OnApproval) -> Unit, goes: (ToApproval) -> Unit,
) = key(card) { // Another card has other buttons, also where they look the same: a finger that went down on one of this card can't be lifted on one of the next.
    // One that lies below another page, or that moves away, keeps what it has shown.
    val last = remember { arrayOfNulls<ApprovalPage>(1) }
    if (newest?.opened == card) last[0] = newest
    val page = last[0]
    val now by rememberUpdatedState(newest)
    if (page == null) Page(null, { goes(ToApproval.Close) }, say(R.string.page_close), isOver = true, hasCome = false) {}
    else key(page.number, page.core) {
        val what = page.page.what
        // A cached card can stand behind another screen, but its editor belongs only to the current opening.
        val shown = if (what?.field != null && newest?.isSameAs(page) != true) page.page.copy(what = what.copy(field = null)) else page.page
        ApprovalScreen(
            shown, page.text, page.face, means, faces,
            // A cached card takes no taps. When page numbering starts over, a different card can have the same number.
            { input -> if (now?.isSameAs(page) == true) does(page.number, input) }, goes, page.words, page.computerRefusesPhone, page.vaultHold,
        )
    }
}

/** Whether both are from the same opening of the same card. */
private fun ApprovalPage.isSameAs(other: ApprovalPage) = opened == other.opened && number == other.number && core == other.core
