package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.changes.Done
import io.cortexkit.alfonso.bridge.changes.Kind
import io.cortexkit.alfonso.bridge.changes.MuteScope
import io.cortexkit.alfonso.bridge.changes.MuteTime
import io.cortexkit.alfonso.bridge.changes.RunState
import io.cortexkit.alfonso.bridge.outbox.FileTrouble
import io.cortexkit.alfonso.bridge.outbox.RequestTooLong

/** The words for what came of a command. */
object TapWords {
    /**
     * What to say at the end of a command. Null when it's done and the page shows it.
     *
     * @param computer the one that the command was for.
     * @param fonso the name of the Fonso that it was about, if it was about one.
     */
    fun end(end: End, computer: ComputerName?, fonso: String?): Sentence? = when (end) {
        // All but the first are what somebody wanted to read, and nothing has happened.
        End.Done, is End.Draft, is End.Staged, is End.RecordPiece, is End.Shared -> null
        is End.ContentReported -> null
        is End.Did -> done(end.done, computer)
        is End.Refused -> refused(end.why, computer, fonso)
        End.NotSent -> say(R.string.end_not_sent, computer.calledComputer())
        End.Restoring -> say(R.string.end_restoring, computer.calledComputer())
        is End.MaybeArrived -> say(if (end.looked) R.string.end_maybe_looked else R.string.end_maybe, computer.calledComputer())
    }

    private fun done(done: Done, computer: ComputerName?): Sentence? = when (done) {
        // `Kept`: the computer's store of secrets answers later, and the page of the approval shows it then.
        // How a move goes on stands on the row of the Fonso.
        Done.Plain, Done.Kept, is Done.Moves -> null
        is Done.Stopped -> if (done.wasRunning) null else say(R.string.done_reply_over)
        is Done.Room -> if (done.finished) null else say(R.string.done_room_later, computer.calledComputer())
        is Done.Ran -> when (done.how) {
            RunState.Applied -> say(R.string.done_command)
            RunState.Scheduled -> say(R.string.done_command_later)
            RunState.Started -> say(R.string.done_command_started)
            RunState.StopIncomplete -> say(R.string.command_stop_incomplete)
        }
    }

    private fun refused(why: Refused, computer: ComputerName?, fonso: String?): Sentence = when (why) {
        Refused.Malformed -> say(R.string.refused_malformed)
        Refused.StorageFull -> say(R.string.refused_storage_full)
        Refused.Storage -> say(R.string.refused_storage)
        Refused.TooLate -> say(R.string.refused_too_late)
        Refused.Changed -> say(R.string.refused_changed)
        Refused.NotPaired -> say(R.string.refused_not_paired)
        is Refused.Code -> code(why.code, fonso)
        Refused.NotNow -> say(R.string.refused_not_now)
        Refused.Gone -> say(R.string.refused_gone)
        Refused.Moving -> say(R.string.refused_moving, calledFonso(fonso))
        Refused.MovedAway -> say(R.string.refused_moved_away, calledFonso(fonso))
        Refused.WithoutPhotos -> say(R.string.photos_nothing_sent)
        is Refused.Files -> files(why.why, computer, fonso)
        is Refused.Photo -> QuestionWords.photo(why.why)
        Refused.TooLong -> say(R.string.share_too_long)
        is Refused.MessageTooLong -> tooLong(why.size)
        // The strip in the field says what is recorded there.
        is Refused.Voice -> VoiceWords.notBegun(why.why)
        Refused.HasArrived -> say(R.string.chat_has_it_already)
        Refused.NotTakenBack -> say(R.string.chat_still_waits)
        Refused.RetryIncomplete -> say(R.string.chat_retry_incomplete)
    }

    /** A message that has more than its computer takes at once. */
    internal fun tooLong(size: RequestTooLong): Sentence = say(R.string.message_too_long, sized(size.bytes), sized(size.maxBytes))

    /** Why a message can't take these files. It hasn't left, and everything is still in the field. */
    private fun files(why: FileTrouble, computer: ComputerName?, fonso: String?): Sentence = when (why) {
        is FileTrouble.TooLarge -> why.limit?.let { say(R.string.stop_file_too_large_limit, computer.calledComputer(), sized(it)) }
            ?: say(R.string.stop_file_too_large_text)
        FileTrouble.NoSpace -> say(R.string.stop_file_no_space, computer.calledComputer())
        FileTrouble.NotTaken -> say(R.string.stop_file_not_taken, calledFonso(fonso))
        FileTrouble.Damaged -> say(R.string.refused_file_damaged)
        FileTrouble.Lost, FileTrouble.NotOnThisDevice -> say(R.string.refused_file_gone)
        FileTrouble.NotPermitted -> say(R.string.stop_file_not_permitted, computer.calledComputer())
        FileTrouble.FolderChanged -> say(R.string.refused_file_folder)
        FileTrouble.FolderUnsafe -> say(R.string.stop_file_folder_unsafe, computer.calledComputer())
        FileTrouble.TooMany -> say(R.string.stop_too_many_files_text)
        is FileTrouble.TooLargeTogether -> why.limit?.let { say(R.string.stop_files_too_large_limit, sized(it)) }
            ?: say(R.string.stop_files_too_large_text)
    }

    /** A computer can have new codes at any time. The person never sees one, only that it said no. */
    private fun code(code: String, fonso: String?): Sentence = when (code) {
        "until_not_in_future" -> say(R.string.refused_past)
        "person_route_required", "operator_required" -> say(R.string.refused_no_right)
        "unknown_head" -> say(R.string.refused_no_fonso, calledFonso(fonso))
        "invalid_request" -> say(R.string.refused_choice)
        "storage_error" -> say(R.string.refused_not_saved, calledFonso(fonso))
        else -> say(R.string.refused_code)
    }

    /** What something was that the person has asked for, for a list of such things. */
    fun kind(kind: Kind): Sentence = when (kind) {
        Kind.Answer -> say(R.string.kind_answer)
        Kind.Clarify -> say(R.string.kind_ask_back)
        Kind.KeepForLater, Kind.ParkClosed -> say(R.string.kind_park)
        Kind.OpenAgain -> say(R.string.again_open)
        Kind.Dismiss -> say(R.string.kind_dismiss)
        Kind.Approve -> say(R.string.kind_approve)
        Kind.Stop -> say(R.string.kind_stop)
        Kind.SetDnd -> say(R.string.kind_quiet_on)
        Kind.ClearDnd -> say(R.string.kind_quiet_off)
        Kind.CreateRoom -> say(R.string.kind_create_room)
        Kind.Invite -> say(R.string.kind_invite)
        Kind.Remove -> say(R.string.kind_remove)
        Kind.Leave -> say(R.string.kind_leave)
        Kind.EndRoom -> say(R.string.kind_end_room)
        Kind.RunCommand -> say(R.string.kind_command)
        Kind.Unmute -> say(R.string.kind_unmute)
        Kind.AgreeToPost -> say(R.string.kind_agree)
        Kind.Revoke -> say(R.string.kind_revoke)
        Kind.UseSavedReset -> say(R.string.kind_reset)
        Kind.ApplyPlan -> say(R.string.kind_plan)
        Kind.StartMove -> say(R.string.kind_move)
        Kind.StopMove -> say(R.string.kind_stop_move)
        Kind.OfAFeature, Kind.PublishPermission -> say(R.string.kind_other)
    }

    /** For how long notices are muted, as a choice. */
    fun mute(time: MuteTime): Sentence = when (time) {
        MuteTime.Day -> say(R.string.mute_day)
        MuteTime.Week -> say(R.string.mute_week)
        MuteTime.Forever -> say(R.string.mute_forever)
    }

    /** Which notices are muted, as a choice. */
    fun mute(scope: MuteScope): Sentence = when (scope) {
        MuteScope.Sender -> say(R.string.mute_sender)
        MuteScope.Kind -> say(R.string.mute_kind)
    }
}
