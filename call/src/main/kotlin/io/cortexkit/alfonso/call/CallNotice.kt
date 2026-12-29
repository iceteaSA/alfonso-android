package io.cortexkit.alfonso.call

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Person
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import android.net.Uri
import android.os.Build
import io.cortexkit.alfonso.words.R as WordsR

/** The notification of a call: whom it's with, for how long, and "Hang up". */
internal class CallNotice(private val context: Context, call: CallNumber, private val who: Who) {
    /** A tap on an old notification must not end a new call. */
    private val address = Uri.fromParts("call", "${call.high}/${call.low}", null)

    /** By the time of day, because Android's clock in a notification counts that way. */
    private var since: Long? = null

    fun runs() {
        since = System.currentTimeMillis()
    }

    fun isOurs(intent: Intent) = intent.data == address

    fun make(): Notification {
        val channel = NotificationChannel(CHANNEL, context.getString(WordsR.string.notif_calls), NotificationManager.IMPORTANCE_DEFAULT)
        // It stands high in the list, but a call that somebody has begun by hand needs no sound.
        channel.setSound(null, null)
        channel.setShowBadge(false)
        context.getSystemService(NotificationManager::class.java).createNotificationChannel(channel)

        val since = since
        val notice = Notification.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.call_phone)
            .setContentTitle(who.name)
            .setContentText(context.getString(if (since == null) WordsR.string.call_notice_connecting else WordsR.string.call_voice_call_label))
            .setContentIntent(who.open)
            .setCategory(Notification.CATEGORY_CALL)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            // Also for people who hide what notifications say on the locked phone. It has only a name and no word of the talk, and without this
            // Android would leave the button out there, and nobody could hang up without unlocking the phone first.
            .setVisibility(Notification.VISIBILITY_PUBLIC)
            .setShowWhen(since != null)
            .setUsesChronometer(since != null)
        if (since != null) notice.setWhen(since)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            val person = Person.Builder().setName(who.name).setIcon(who.picture).setImportant(true).build()
            notice.setStyle(Notification.CallStyle.forOngoingCall(person, hangUp()))
            notice.setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
        } else {
            // Android 10 and 11 have no style for calls.
            val icon = Icon.createWithResource(context, R.drawable.call_phone)
            notice.setLargeIcon(who.picture)
            notice.addAction(Notification.Action.Builder(icon, context.getString(WordsR.string.call_hang_up_label), hangUp()).build())
        }
        return notice.build()
    }

    private fun hangUp() = PendingIntent.getService(
        context,
        0,
        Intent(context, CallService::class.java).setAction(HANG_UP).setData(address),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )

    companion object {
        const val NUMBER = 0xca11
        const val HANG_UP = "io.cortexkit.alfonso.call.HANG_UP"
        private const val CHANNEL = "calls"
    }
}
