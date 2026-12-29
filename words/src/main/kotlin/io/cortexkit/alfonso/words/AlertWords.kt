package io.cortexkit.alfonso.words

import android.content.Context
import android.os.SystemClock
import io.cortexkit.alfonso.bridge.alerts.AlertText
import io.cortexkit.alfonso.bridge.alerts.ApprovalKind
import io.cortexkit.alfonso.bridge.alerts.Asker
import io.cortexkit.alfonso.bridge.alerts.Fixed
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence

/** Puts the notification's fixed values into the app's resources. Written text is not translated. */
fun alertText(context: Context, text: AlertText): String = when (text) {
    is AlertText.Written -> text.text
    is AlertText.Read -> {
        val texts = textsOf(context.resources)
        val clock = clockOf(context)
        val now = System.currentTimeMillis()
        val steady = SystemClock.elapsedRealtime()
        fun line(sentence: SharedSentence) = texts.write(sentence.applicationSentence { piece ->
            when (piece) {
                is Piece.Time -> piece.words(clock, now).words
                is Piece.Countdown -> piece.words(steady).words
                else -> null
            }
        })
        val title = text.text.title?.flatMap { it.lines }?.joinToString("\n", transform = ::line) ?: text.writtenTitle
        val body = text.text.body?.flatMap { it.lines }?.joinToString("\n", transform = ::line) ?: text.writtenBody
        if (body == null) title else "$title\n$body"
    }
    is AlertText.Fixed -> fixedAlert(text.fixed, { id, with -> context.getString(id, *with) }) { id, count, with ->
        context.resources.getQuantityString(id, count.toULong().coerceAtMost(Int.MAX_VALUE.toULong()).toInt(), count.toULong().toString(), *with)
    }
}

internal fun fixedAlert(text: Fixed, string: (Int, Array<out String>) -> String, plural: (Int, Long, Array<out String>) -> String): String {
    fun says(resource: Int, vararg with: String) = string(resource, with)
    fun many(resource: Int, count: Long, vararg with: String) = plural(resource, count, with)
    return when (text) {
        Fixed.App -> says(R.string.alert_app)
        Fixed.Security -> says(R.string.alert_security)
        Fixed.Decision -> says(R.string.alert_decision)
        Fixed.Update -> says(R.string.alert_update)
        Fixed.Mention -> says(R.string.alert_mention)
        Fixed.Notice -> says(R.string.alert_notice)
        Fixed.Notices -> says(R.string.alert_notices)
        Fixed.Confirmation -> says(R.string.alert_confirmation)
        Fixed.Something -> says(R.string.alert_new)
        is Fixed.InRoom -> says(R.string.alert_in_room, text.name, text.room)
        is Fixed.AForm -> many(if (text.isLater) R.plurals.alert_form_again else R.plurals.alert_form, text.questions, text.title)
        is Fixed.OnQuestion -> says(R.string.alert_on_question, text.question, text.excerpt)
        is Fixed.Repository -> text.name?.let { says(R.string.alert_repository_for, it) } ?: says(R.string.alert_repository)
        Fixed.Settings -> says(R.string.alert_settings)
        is Fixed.EscapeBy -> when (val asker = text.asker) {
            is Asker.Worker -> asker.of?.let { says(R.string.alert_escape_worker_of, it) } ?: says(R.string.alert_escape_worker)
            is Asker.Fonso -> asker.name?.let { says(R.string.alert_escape_fonso_named, it) } ?: says(R.string.alert_escape_fonso)
        }
        is Fixed.Approve -> {
            val first = says(when (text.kind) {
                ApprovalKind.Secret -> R.string.alert_secret
                ApprovalKind.Automation -> R.string.alert_automation
                ApprovalKind.View -> R.string.alert_view
                ApprovalKind.OnThisPhone -> R.string.alert_this_phone
                ApprovalKind.Other -> R.string.alert_approval
            })
            text.subject?.let { "$first\n$it" } ?: first
        }
        is Fixed.Replied -> many(R.plurals.alert_replied, text.notes, text.file)
        is Fixed.NoticesFrom -> when {
            text.names.isEmpty() -> many(R.plurals.alert_from_none, text.count)
            text.names.size == 1 -> many(R.plurals.alert_from_one, text.count, text.names[0])
            else -> many(if (text.hasMore) R.plurals.alert_from_more else R.plurals.alert_from_two, text.count, text.names[0], text.names[1])
        }
        is Fixed.UnsentTo -> says(R.string.alert_unsent_to, text.name ?: says(R.string.alert_app))
    }
}
