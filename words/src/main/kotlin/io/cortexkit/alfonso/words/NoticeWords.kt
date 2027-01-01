package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.changes.MuteScope
import io.cortexkit.alfonso.bridge.changes.MuteTime
import io.cortexkit.alfonso.bridge.notices.Attachment
import io.cortexkit.alfonso.bridge.notices.Full
import io.cortexkit.alfonso.bridge.notices.Muted
import io.cortexkit.alfonso.bridge.notices.NoticeKind
import io.cortexkit.alfonso.bridge.notices.Resolved
import io.cortexkit.alfonso.bridge.notices.Told
import io.cortexkit.alfonso.bridge.notices.Who

/** The words for the notices in the bell. What a notice says is its sender's own. */
object NoticeWords {
    /** Who has sent it, as it stands above a notice. */
    fun who(who: Who): Sentence = when (who) {
        is Who.Fonso -> nameOf(who.name)?.let { say(R.string.name_alone, it) } ?: say(R.string.fonso)
        Who.App -> say(R.string.notices_from_app)
        is Who.Automation, is Who.Other -> say(R.string.name_alone, sender(who) ?: UNREADABLE)
    }

    private fun sender(who: Who): Filling? = when (who) {
        is Who.Fonso -> nameOf(who.name)
        is Who.Automation -> nameOf(who.name) ?: UNREADABLE
        is Who.Other -> nameOf(who.name) ?: UNREADABLE
        // The computer itself speaks as the app.
        Who.App -> words(R.string.notices_from_app)
    }

    /** "✓ Resolved · The review is complete". */
    fun resolved(resolved: Resolved, now: Long, clock: Clock): Timed {
        // A service says it in one sentence. More than that would be a text of its own, and there's no place for one.
        val ours = resolved.read?.flatMap { it.lines }?.singleOrNull()
        if (ours != null) return ours.timedSentence(clock, now).let { Timed(say(R.string.notices_resolved).then(it.words), it.changesAt) }
        return (nameOf(resolved.words)?.let { say(R.string.notices_resolved_with, it) } ?: say(R.string.notices_resolved)).always()
    }

    /** What it brings along, by its title. */
    fun attachment(attachment: Attachment): Sentence = nameOf(attachment.title)?.let { say(R.string.name_alone, it) } ?: say(R.string.attachment_other)

    /** "Created 3 hr ago · Updated 2 hr ago", below an open notice. */
    fun times(full: Full, now: Long): Timed {
        val updated = Ages.worded(full.row.updatedAt, now)
        val created = full.createdAt?.let { Ages.worded(it, now) } ?: return updated.inside { say(R.string.notices_updated, it) }
        return Timed(say(R.string.notices_created_updated, Filling.Words(created.words), Filling.Words(updated.words)), earliest(created.changesAt, updated.changesAt))
    }

    /** Small, below "Mute notices like this": what that would be about. */
    fun like(who: Who, kind: NoticeKind?): Sentence = nameOf(kind?.label)?.let { label ->
        sender(who)?.let { say(R.string.notices_like_about, it, label) } ?: say(R.string.notices_like_about_unknown, label)
    } ?: which(who, kind)

    /** Which notices are muted by this choice. */
    fun choice(who: Who, kind: NoticeKind?, scope: MuteScope): Sentence = which(who, kind.takeIf { scope == MuteScope.Kind })

    /** Which notices this mute keeps away. */
    fun muted(muted: Muted): Sentence = which(muted.who, muted.kind)

    /** @param kind null for all of the sender. A kind without a readable name is only "some notices": what its computer calls it says nothing to a person. */
    private fun which(who: Who, kind: NoticeKind?): Sentence {
        val sender = sender(who)
        if (kind == null) return sender?.let { say(R.string.notices_all_from, it) } ?: say(R.string.notices_all_from_unknown)
        val label = nameOf(kind.label)
        if (label == null) return sender?.let { say(R.string.notices_some_from, it) } ?: say(R.string.notices_some_from_unknown)
        return sender?.let { say(R.string.notices_about, label, it) } ?: say(R.string.notices_about_unknown, label)
    }

    /** For how long, as a choice. */
    fun time(time: MuteTime): Sentence = when (time) {
        MuteTime.Day -> say(R.string.mute_day)
        MuteTime.Week -> say(R.string.mute_week)
        MuteTime.Forever -> say(R.string.mute_forever)
    }

    /** "Until Tue 14:02", below a mute. */
    fun until(muted: Muted, now: Long, clock: Clock): Timed {
        val until = muted.until ?: return say(R.string.notices_until_off).always()
        return clock.near(until, now).let { Timed(say(R.string.lasts_until, Filling.Time(it.text)), it.changesAt) }
    }

    /** "Muted (1)". */
    fun mutedCount(many: Int): Sentence = say(R.string.notices_muted, number(many.toLong()))

    /** A computer that hasn't said what it has. What was read of it before still stands there. */
    fun unread(computer: ComputerName): Sentence = say(R.string.notices_not_read, computer.calledComputer())

    /** What became of the last thing that the person did. */
    fun told(told: Told): Sentence = when (told) {
        Told.NotThere -> say(R.string.notices_gone)
        Told.NotMuted -> say(R.string.notices_not_muted)
        Told.NotChanged -> say(R.string.notices_not_changed)
        is Told.NotSent -> say(R.string.notices_not_sent, told.computer.calledComputer())
    }

    private val UNREADABLE = Filling.Name("…")
}
