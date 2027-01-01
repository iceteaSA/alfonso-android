package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.alerts.Ticket
import io.cortexkit.alfonso.bridge.devices.Place
import io.cortexkit.alfonso.bridge.devices.Kind as CardKind
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.notices.NoticeKey
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.Where
import java.util.UUID
import io.cortexkit.alfonso.navigation.Target as Outside

// Where a tapped alert leads, and whether what a new one is about is in front already.

/** Main thread. The navigator keeps the place until the app can show pages. */
internal fun Navigator.goesTo(ticket: Ticket, alert: Target, core: Sends) {
    val before = where.value
    if (!fromOutside(ticket, placeOf(alert))) return
    // The core reads the account's list now. If exactly one addition is on it, its card comes over the bell.
    if (alert == Target.Additions) core.send(Kind.Account(OnAccount.AdditionTapped))
    // The page for it tells the core of the tap when it's opened. When it was there already, nothing is opened, and it's a new alert all the same.
    if (alert == Target.Account && !isWaiting(ticket) && where.value == before) {
        when (before.above.lastOrNull()) {
            Destination.Arrived -> core.send(Kind.Account(OnAccount.AlertTapped))
            Destination.SetupArrival -> core.send(Kind.Account(OnAccount.SetupAlertTapped))
            else -> Unit
        }
    }
}

/** Where an alert of the account has led, see [Core.goTo]. */
internal fun Navigator.goesTo(place: Place) {
    when (place) {
        // A deletion of the account has no page of its own: how it stands and how it's stopped is on its card in the bell.
        is Place.Page -> comes(if (place.card.kind == CardKind.Deletion) Outside.Bell else Outside.Page(Destination.Device(place.card)))
        is Place.SetupRequest -> finishesSetupAlert(place.card)
        Place.Bell -> comes(Outside.Bell)
    }
}

// Each comes only once, so each gets a ticket of its own.
private fun Navigator.comes(target: Outside) = fromOutside(UUID.randomUUID().toString(), target)

/** Null when the app itself is the place. */
internal fun placeOf(alert: Target): Outside? = when (alert) {
    is Target.Question -> Outside.Page(Destination.Question(alert.id, alert.computer))
    is Target.Approval -> Outside.Page(Destination.Approval(alert.computer, alert.id))
    is Target.Review -> Outside.Page(Destination.Notes(ReviewId(alert.id), alert.computer))
    is Target.Room -> Outside.Page(Destination.Room(alert.id, alert.post))
    is Target.Message -> Outside.Message(alert.fonso, alert.call, alert.eventAtMs)
    is Target.Chat -> Outside.Message(alert.fonso, null)
    // The sheet for it opens itself over everything, as long as the computer still asks.
    is Target.Confirmation -> null
    // It names nothing: only the account's own list says what it was about.
    Target.Account -> Outside.Page(Destination.Arrived)
    is Target.Notice -> Outside.Notices(NoticeKey(alert.computer, alert.id))
    Target.Notices -> Outside.Notices(null)
    // Its words outside could be anybody's, so only the account's own list says what was added.
    Target.Bell, Target.Additions -> Outside.Bell
}

/**
 * Whether the person is looking at exactly this, so that no alert has to say it. Any thread. A post is only seen if it's one of those in sight, and a
 * message only where the newest one is: whoever has scrolled up sees nothing of what comes in below.
 *
 * @param seen the posts that can be seen now, and of which room.
 * @param reads whose chat stands at its newest message, also while another pane or page is in front.
 * @param isCovered something lies over all pages that isn't in [where], such as the page of a call.
 */
internal fun isInFront(alert: Target, where: Where, seen: SeenPosts?, reads: FonsoId?, atDesk: Boolean = false, picked: FonsoId? = null, isCovered: Boolean = false): Boolean {
    if (isCovered || where.sheet != null) return false
    val page = where.above.lastOrNull()
    if (page == null) {
        val chat = (alert as? Target.Message)?.fonso ?: (alert as? Target.Chat)?.fonso
        val showsChat = if (atDesk) !where.isAll && where.pane != Pane.Details && picked == chat else where.pane == Pane.Chat
        return chat != null && chat == reads && showsChat
    }
    return when (alert) {
        is Target.Question -> page is Destination.Question && page.id == alert.id
        is Target.Approval -> page is Destination.Approval && page.id == alert.id && page.computer == alert.computer
        is Target.Room -> page is Destination.Room && page.id == alert.id && seen?.room == alert.id && alert.post in seen.posts
        else -> false
    }
}

/** The posts of a room of which something can be seen, from the first to the last one. */
internal class SeenPosts(val room: RoomId, val posts: LongRange)
