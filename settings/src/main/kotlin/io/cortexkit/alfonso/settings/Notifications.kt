package io.cortexkit.alfonso.settings

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R

/**
 * What Android says about the notifications of this app. Nobody else knows it, and it can change whenever the person was in Android's settings.
 *
 * @property canArrive false on a phone without Google's services, which bring them.
 * @property isAllowed for the app as a whole.
 * @property groups each with whether it's on. Android has a page for each of them, and only there they can be changed.
 * @property cantBeOpened the key is lost with which the phone opens them. Only signing in again makes a new one.
 */
data class NotificationFacts(val canArrive: Boolean, val isAllowed: Boolean, val groups: List<Pair<Group, Boolean>>, val cantBeOpened: Boolean) {
    /** What the first page of the settings says of them. */
    val areOn get() = canArrive && isAllowed
}

/** Where the page leads. */
sealed interface ToNotifications {
    data object Back : ToNotifications

    /** Android's question, or its page about this app when it doesn't ask any more. */
    data object TurnOn : ToNotifications

    /** Android's page of this group. */
    data class Of(val group: Group) : ToNotifications
    data object SignInAgain : ToNotifications
}

/** @param facts null until Android has said it. */
@Composable
fun NotificationsPage(facts: NotificationFacts?, goes: (ToNotifications) -> Unit) =
    Page(say(R.string.set_notifications), { goes(ToNotifications.Back) }, say(R.string.page_back), hasCome = facts != null) {
        if (facts == null) return@Page
        if (!facts.canArrive) {
            item("none") { Wash(null) { Paragraph(say(R.string.notif_not_available), tone = Tone.Ink) } }
            return@Page
        }
        if (facts.cantBeOpened) item("key") {
            Wash(null) {
                Paragraph(say(R.string.alerts_cant_reach), tone = Tone.Ink)
                SmallButton(say(R.string.account_sign_in_button), { goes(ToNotifications.SignInAgain) })
            }
        }
        if (!facts.isAllowed) {
            note(say(R.string.notifications_text))
            item("on") { MainButton(say(R.string.notifications_turn_on), { goes(ToNotifications.TurnOn) }) }
            return@Page
        }
        item("groups") {
            RowsCard {
                for ((group, isOn) in facts.groups) {
                    val value = End.Value(say(if (isOn) R.string.set_on else R.string.set_off))
                    Row(say(group.words), start = Start.ASign(group.sign), end = value + End.Out, onTap = { goes(ToNotifications.Of(group)) })
                }
            }
        }
        note(say(R.string.notifications_text))
    }

private val Group.words get() = when (this) {
    Group.Asks -> R.string.notif_asks
    Group.Approvals -> R.string.notif_approvals
    Group.Notices -> R.string.notif_notices
}

private val Group.sign get() = when (this) {
    Group.Asks -> Sign.Bubble
    Group.Approvals -> Sign.Shield
    Group.Notices -> Sign.Bell
}
