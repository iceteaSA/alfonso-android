package io.cortexkit.alfonso.push

import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Bundle
import androidx.core.app.NotificationCompat
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.bridge.alerts.Show
import io.cortexkit.alfonso.bridge.readFace
import io.cortexkit.alfonso.words.R as WordsR
import io.cortexkit.alfonso.words.alertText
import java.io.File

/** All of them have this number. The tag tells them apart, and Android's own one for a whole group has another number. */
private const val NUMBER = 1

/** The tag of the one that shows when nobody knows what has come. The tags of Rust that have a control character have another one. */
private const val SOMETHING = "\u0002something"

/** The ticket of a notification: in its extras for whoever takes it away, and in the intent of its tap. */
private const val TICKET = "io.cortexkit.alfonso.ticket"

/** A ticket is so long, and no other text is looked at. */
private const val TICKET_LENGTH = 32

/** Under this name Android knows the group, and has kept what the person has set for it. So it never changes. */
internal val Group.id: String
    get() = when (this) {
        Group.Asks -> "asks"
        Group.Approvals -> "approvals"
        Group.Notices -> "notices"
    }

/**
 * Android's notifications.
 *
 * @param picturesFolder where the finished pictures of the Fonsos are.
 * @param startPage the page that a tap opens.
 */
internal class AndroidDisplay(private val context: Context, private val picturesFolder: File, private val startPage: Class<out Activity>) : Display {
    private val manager = context.getSystemService(NotificationManager::class.java)

    /** Whether this process has made sure of the groups. Without its group, a notification doesn't show. */
    private var hasGroups = false

    override fun showing(): List<Showing> = manager.activeNotifications.filter { it.id == NUMBER && it.tag != null }.map { one ->
        val group = Group.entries.find { it.id == one.notification.channelId }
        Showing(one.tag, one.notification.extras.getString(TICKET), group, one.postTime)
    }

    override fun show(show: Show, endsIn: Long?) {
        val text = alertText(context, show.text)
        val locked = alertText(context, show.publicText)
        val public = begin(show.group).setContentTitle(context.getString(WordsR.string.alert_app)).setContentText(locked).build()
        val ticket = show.ticket?.text
        val shown = begin(show.group)
            .setContentTitle(alertText(context, show.title))
            .setContentText(text)
            .setStyle(NotificationCompat.BigTextStyle().bigText(text))
            .setLargeIcon(show.face?.let { readFace(picturesFolder, it) })
            // On a locked screen whose owner hides content, Android shows the public one in its place.
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setPublicVersion(public)
            .setContentIntent(tap(ticket))
            .setSilent(show.quiet)
            .addExtras(Bundle().apply { putString(TICKET, ticket) })
        if (endsIn != null) shown.setTimeoutAfter(endsIn)
        notify(show.tag, shown.build())
    }

    override fun showSomething() {
        val something = begin(Group.Notices)
            .setContentTitle(context.getString(WordsR.string.alert_app))
            .setContentText(context.getString(WordsR.string.alert_notice))
            .setContentIntent(tap(null))
        notify(SOMETHING, something.build())
    }

    override fun remove(tag: String) = manager.cancel(tag, NUMBER)
    override fun removeAll() = manager.cancelAll()

    override fun isAllowed(): Boolean = manager.areNotificationsEnabled() && groups().any { (group, isOn) -> group != Group.Notices && isOn }

    /** All groups, each with whether the person has left it on. */
    fun groups(): List<Pair<Group, Boolean>> {
        makeGroups()
        return Group.entries.map { it to (manager.getNotificationChannel(it.id)?.importance != NotificationManager.IMPORTANCE_NONE) }
    }

    private fun notify(tag: String, notification: Notification) {
        makeGroups()
        // Without the permission Android ignores it.
        manager.notify(tag, NUMBER, notification)
    }

    private fun begin(group: Group) = NotificationCompat.Builder(context, group.id)
        .setSmallIcon(R.drawable.alert_sign)
        .setAutoCancel(true)
        // Android would read the words and offer buttons for them. Nothing is answered from a notification.
        .setAllowSystemGeneratedContextualActions(false)

    /**
     * What a tap starts: our own start page, with nothing but the ticket. Any app can start that page with whatever it likes, so nothing in
     * the intent says what the tap opens, and [ticketOf] reads nothing else from it.
     */
    private fun tap(ticket: String?): PendingIntent {
        val intent = Intent(context, startPage).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (ticket != null) intent.putExtra(TICKET, ticket)
        // Android takes two intents that differ only in their extras for the same one. The beginning of a ticket is a random number.
        val number = ticket?.take(8)?.toLongOrNull(16)?.toInt() ?: 0
        return PendingIntent.getActivity(context, number, intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    }

    /** Android keeps what the person has set for a group, so making them again changes nothing. */
    private fun makeGroups() {
        if (hasGroups) return
        fun group(group: Group, name: Int, importance: Int) = NotificationChannel(group.id, context.getString(name), importance).apply {
            // Nothing on the app's icon.
            setShowBadge(false)
        }
        manager.createNotificationChannels(
            listOf(
                // With a sound, and on top of whatever is on the screen.
                group(Group.Asks, WordsR.string.notif_asks, NotificationManager.IMPORTANCE_HIGH),
                group(Group.Approvals, WordsR.string.notif_approvals, NotificationManager.IMPORTANCE_HIGH),
                // Only with a sound.
                group(Group.Notices, WordsR.string.notif_notices, NotificationManager.IMPORTANCE_DEFAULT),
            ),
        )
        hasGroups = true
    }
}

/** The ticket of a tapped notification. Null when the start page was opened in any other way, or by another app with something else in it. */
internal fun ticketOf(intent: Intent?): String? = try {
    intent?.getStringExtra(TICKET)?.takeIf { it.length == TICKET_LENGTH }
} catch (_: RuntimeException) {
    // Another app can put things into an intent that can't even be read here.
    null
}
