package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.outbox.Awaits
import io.cortexkit.alfonso.bridge.outbox.FileTrouble
import io.cortexkit.alfonso.bridge.outbox.ForNow
import io.cortexkit.alfonso.bridge.outbox.Message
import io.cortexkit.alfonso.bridge.outbox.ModelEnd
import io.cortexkit.alfonso.bridge.outbox.ModelList
import io.cortexkit.alfonso.bridge.outbox.NotBack
import io.cortexkit.alfonso.bridge.outbox.PausedBy
import io.cortexkit.alfonso.bridge.outbox.State
import io.cortexkit.alfonso.bridge.outbox.To
import io.cortexkit.alfonso.bridge.outbox.WaitsFor
import io.cortexkit.alfonso.bridge.outbox.Why
import io.cortexkit.alfonso.bridge.outbox.WithoutEnd

/** The Fonso's computer can't open its keys now, and no model hears a message without one. */
private const val VAULT_IS_AWAY = "credential_vault_unavailable"

/**
 * The words for a message or a post that hasn't arrived for sure.
 *
 * @property computers what the person calls a computer, see `AppFacts.computers`.
 * @property fonsos the name of a Fonso, see `HomeRow.name`.
 * @property fonsoIsOn the computer of the Fonso that all of these are for, when the page knows it: a message for a Fonso doesn't name one.
 * @property isOffline whether the phone itself has no network. Then it isn't the computer that can't be reached.
 */
class PostWords(
    private val computers: (ComputerKey) -> ComputerName?,
    private val fonsos: (FonsoId) -> String?,
    private val isOffline: Boolean,
    private val clock: Clock,
    private val fonsoIsOn: ComputerName? = null,
    private val modelName: (provider: String, model: String) -> String? = { _, _ -> null },
) {
    /** How a message stands. Null when the computer has it and there's nothing more to say. */
    fun state(message: Message, now: Long): Heading? = state(message.state, message.to, now)

    /** The same for a message that stands in a chat already, whose row has only its state. */
    fun state(state: State, to: To, now: Long): Heading? = when (state) {
        State.OnItsWay -> Heading(say(R.string.post_sending))
        is State.Waiting -> waiting(state, to, now)
        is State.Taken -> state.awaits?.let { taken(it, to) }
        is State.Stopped -> stopped(state.why, to, now)
    }

    private fun waiting(state: State.Waiting, to: To, now: Long): Heading {
        val what = state.what
        // What an earlier try has left open is said first: it's why the person must not send the words again.
        if (state.mayHaveArrived && (what is WaitsFor.Computer || what is WaitsFor.Service ||
                what is WaitsFor.Restore || what is WaitsFor.Refusal)
        ) return dropped(to)
        return when (what) {
            is WaitsFor.Computer -> if (isOffline) Heading(say(R.string.post_offline), say(R.string.post_offline_text))
            else name(what.computer).calledComputer().let { Heading(say(R.string.cant_reach, it), say(R.string.post_cant_reach_text, it)) }
            is WaitsFor.Service ->
                name(what.computer).calledComputer().let { Heading(say(R.string.post_not_ready, it), say(R.string.post_not_ready_text, it)) }
            is WaitsFor.Restore -> Heading(
                say(R.string.post_computer_restored, name(what.computer).calledComputer()), say(R.string.post_computer_restored_text),
            )
            is WaitsFor.Answer -> dropped(to)
            WaitsFor.Place -> Heading(say(R.string.post_waiting_fonso), say(R.string.post_place_text, recipientName(to)))
            WaitsFor.Move -> Heading(say(R.string.post_waiting_fonso), say(R.string.post_move_text, recipientName(to)))
            is WaitsFor.Agreement -> Heading(
                say(R.string.post_agree, recipientName(to)), say(R.string.post_agree_text, recipientName(to), name(what.computer).calledComputer()),
            )
            is WaitsFor.Refusal -> refusal(what, to, now)
            WaitsFor.Files -> Heading(say(R.string.post_files))
            WaitsFor.Storage -> Heading(say(R.string.post_storage), say(R.string.post_storage_text))
        }
    }

    private fun dropped(to: To): Heading {
        val text = when (to) {
            is To.Room -> R.string.post_dropped_room
            is To.Fonso, is To.Chat -> R.string.post_dropped_text
        }
        return Heading(say(R.string.post_dropped), say(text))
    }

    /** The computer has refused it for now: why, and when it goes again or until when the app goes on trying. */
    private fun refusal(what: WaitsFor.Refusal, to: To, now: Long): Heading {
        val computer = computerOf(to)
        val title = waitingTitle(what.by, computer)
        val held = waitsForSomething(what.by, to, atComputer = false)
        val why = Filling.Words(held ?: now(what.by, to))
        val (next, until) = what.next to what.until
        // A time that is named for the next try is what the person wants to know. The end counts only when it comes first.
        val (sentence, at) = when {
            next != null && (until == null || next < until) -> R.string.post_sends_at to next
            until != null -> R.string.post_keeps_trying to until
            else -> return Heading(title, held ?: say(R.string.post_sends_later, why))
        }
        val time = clock.exactly(at, now)
        return Heading(title, say(sentence, why, time.filling), time.changesAt)
    }

    private fun waitingTitle(by: ForNow, computer: ComputerName?): Sentence = when (by) {
        ForNow.AccountLimit, ForNow.NoAccountNow, ForNow.AccountBusy -> say(R.string.post_waiting_account)
        ForNow.SpendCheck -> say(R.string.details_paused)
        is ForNow.ModelList -> say(R.string.post_waiting_models)
        ForNow.VaultNotOpen -> say(R.string.post_waiting_vault)
        is ForNow.Restoring -> say(R.string.post_waiting_restore)
        is ForNow.ReplyPaused -> say(R.string.details_paused)
        ForNow.Busy -> say(R.string.post_not_ready, computer.calledComputer())
    }

    private fun now(by: ForNow, to: To): Sentence = when (by) {
        ForNow.AccountLimit -> say(R.string.post_limit)
        ForNow.NoAccountNow -> say(R.string.post_no_account_now)
        ForNow.AccountBusy -> say(R.string.post_busy_account)
        ForNow.SpendCheck -> say(R.string.post_spend_check)
        is ForNow.ModelList -> when (by.modelList) {
            ModelList.Withdrawn -> say(R.string.post_models_withdrawn)
            ModelList.Unchecked -> say(R.string.post_models_unchecked, computerOf(to).calledComputer())
            ModelList.Replaced -> say(R.string.post_models_changed)
            ModelList.Other -> say(R.string.post_models_other)
        }
        ForNow.VaultNotOpen, is ForNow.Restoring, is ForNow.ReplyPaused -> checkNotNull(waitsForSomething(by, to, atComputer = false))
        ForNow.Busy -> say(R.string.post_busy, computerOf(to).calledComputer())
    }

    /** The computer has the message, and it waits there. All of its words can be new ones. */
    private fun taken(awaits: Awaits, to: To): Heading = when (val held = awaits.withoutEnd) {
        WithoutEnd.Asleep -> Heading(say(R.string.post_waiting_asleep, recipientName(to)))
        is WithoutEnd.Refusal -> held.by.let { by ->
            Heading(waitingTitle(by, computerOf(to)), waitsForSomething(by, to, atComputer = true) ?: now(by, to))
        }
        null -> when {
            awaits.party == "runner" && awaits.reason == "runner_restart" -> Heading(say(R.string.post_restarting))
            awaits.party == "runner" && awaits.reason == VAULT_IS_AWAY -> Heading(say(R.string.post_vault, computerOf(to).calledComputer()))
            awaits.party == "rooms_hub" -> Heading(say(R.string.post_hub))
            else -> Heading(say(R.string.post_taken_waits, computerOf(to).calledComputer(), recipientName(to)))
        }
    }

    private fun waitsForSomething(by: ForNow, to: To, atComputer: Boolean): Sentence? {
        val computer = computerOf(to)
        return when (by) {
            ForNow.VaultNotOpen -> say(if (atComputer) R.string.post_vault_wait_computer else R.string.post_vault_wait_phone, computer.calledComputer())
            is ForNow.Restoring -> say(
                if (atComputer) R.string.post_restore_wait_computer else R.string.post_restore_wait_phone,
                Filling.Words(notBack(by.reason, by.path, computer)),
            )
            is ForNow.ReplyPaused -> say(
                if (atComputer) R.string.post_reply_wait_computer else R.string.post_reply_wait_phone,
                Filling.Words(paused(by.by, fonsoOf(to))),
            )
            else -> null
        }
    }

    private fun stopped(why: Why, to: To, now: Long): Heading {
        val computer = computerOf(to)
        val title = say(R.string.stop_title)
        return when (why) {
            Why.MayHaveArrived -> Heading(say(R.string.stop_maybe), say(R.string.stop_maybe_text, computer.calledComputer()))
            is Why.Refused -> {
                val reason = then(why.by, computer, fonsoOf(to))
                val until = why.until?.let { clock.exactly(it, now) }
                Heading(
                    unreachableTitle(to),
                    if (until == null) reason else say(R.string.stop_until, Filling.Words(reason), until.filling),
                    until?.changesAt,
                )
            }
            Why.TakenBack -> Heading(say(R.string.stop_taken_back), say(R.string.stop_taken_back_text, recipientName(to)))
            Why.TooLong -> Heading(title, say(R.string.stop_too_long))
            is Why.NoFolder -> Heading(title, folderOf(why.path)?.let { say(R.string.stop_no_folder_at, it) } ?: say(R.string.stop_no_folder))
            is Why.NotRestored -> Heading(title, notBack(why.reason, why.path, computer))
            Why.NotBackedUp -> Heading(title, ChatWords.notBackedUp(computer))
            Why.WasMoving -> Heading(title, say(R.string.stop_was_moving))
            is Why.ModelGone -> Heading(title, modelGone(why, computer))
            is Why.RequestTooLong -> Heading(title, TapWords.tooLong(why.size))
            Why.Moved -> Heading(title, say(R.string.stop_moved, recipientName(to)))
            Why.NotPaired -> Heading(say(R.string.stop_not_paired), say(R.string.stop_not_paired_text))
            Why.ChatNotRunning -> Heading(title, say(R.string.stop_not_running, recipientName(to)))
            Why.Paused -> Heading(title, say(R.string.stop_paused, recipientName(to)))
            Why.NoAccount -> Heading(title, say(R.string.stop_no_account))
            Why.SpendingPlacementChanged -> Heading(title, say(R.string.stop_spending_placement_changed))
            Why.SpendCheckUnavailable -> Heading(title, say(R.string.stop_spend_check_unavailable))
            is Why.NoProgram -> Heading(
                title,
                say(
                    if (why.isBroken) R.string.stop_program_broken else R.string.stop_no_program,
                    why.harness?.let(HomeWords::program) ?: calledProgram(null),
                    computer.calledComputer(),
                ),
            )
            is Why.ProgramSwitchedOff -> Heading(
                title,
                say(R.string.stop_program_switched_off, why.harness?.let(HomeWords::program) ?: calledProgram(null), computer.calledComputer()),
            )
            is Why.NotDelivered -> Heading(
                unreachableTitle(to),
                when (why.reason) {
                    "runner_unavailable" -> say(R.string.stop_restarted, recipientName(to))
                    VAULT_IS_AWAY -> say(R.string.stop_vault, computer.calledComputer())
                    else -> say(R.string.stop_not_reached_text, recipientName(to))
                },
            )
            is Why.HostRefused -> Heading(title, host(why.cause, to))
            Why.Archived -> Heading(title, say(R.string.stop_archived, recipientName(to)))
            is Why.Released -> {
                val end = why.deletedAt?.let { clock.exactly(it, now) }
                Heading(title, if (end == null) say(R.string.stop_released) else say(R.string.stop_released_at, end.filling), end?.changesAt)
            }
            Why.NotAllowed -> Heading(
                title,
                when (to) {
                    is To.Room -> say(R.string.stop_not_allowed_room)
                    is To.Fonso, is To.Chat -> say(R.string.stop_not_allowed, computer.calledComputer())
                },
            )
            Why.RunnerRefused -> Heading(title, say(R.string.stop_runner))
            Why.NotChecked -> Heading(title, say(R.string.stop_not_checked))
            Why.Invalid -> Heading(title, say(R.string.stop_invalid, computer.calledComputer()))
            Why.TooLarge -> Heading(say(R.string.stop_too_large), say(R.string.stop_too_large_text))
            Why.IdConflict -> Heading(title, say(R.string.stop_conflict, computer.calledComputer()))
            Why.Files -> Heading(say(R.string.stop_files), say(R.string.stop_files_text, computer.calledComputer()))
            is Why.File -> file(why.why, computer, to)
            Why.RoomEnded -> Heading(title, say(R.string.stop_room_closed))
            Why.NotInRoom -> Heading(title, say(R.string.stop_not_in_room))
            Why.Unknown -> Heading(title, say(R.string.stop_unknown, computer.calledComputer()))
        }
    }

    /** The same reasons as in [now], when the app has stopped trying. */
    private fun then(by: ForNow, computer: ComputerName?, fonso: String?): Sentence = when (by) {
        ForNow.AccountLimit -> say(R.string.stop_limit)
        ForNow.NoAccountNow -> say(R.string.stop_no_account_now)
        ForNow.AccountBusy -> say(R.string.stop_busy_account)
        ForNow.SpendCheck -> say(R.string.stop_spend_check_unavailable)
        is ForNow.ModelList -> when (by.modelList) {
            ModelList.Withdrawn -> say(R.string.post_models_withdrawn)
            ModelList.Unchecked -> say(R.string.stop_models_unchecked, computer.calledComputer())
            ModelList.Replaced -> say(R.string.stop_models_changed)
            ModelList.Other -> say(R.string.post_models_other)
        }
        ForNow.VaultNotOpen -> say(R.string.stop_vault, computer.calledComputer())
        is ForNow.Restoring -> notBack(by.reason, by.path, computer)
        is ForNow.ReplyPaused -> paused(by.by, fonso)
        ForNow.Busy -> say(R.string.stop_busy, computer.calledComputer())
    }

    private fun notBack(reason: NotBack, path: String?, computer: ComputerName?): Sentence = when (reason) {
        NotBack.Underway -> say(R.string.chat_restore_underway)
        NotBack.NeedsFolder -> folderOf(path)?.let { say(R.string.chat_restore_needs_folder_at, computer.calledComputer(), it) }
            ?: say(R.string.chat_restore_needs_folder, computer.calledComputer())
        NotBack.StillUsed -> say(R.string.chat_restore_still_used)
        NotBack.Failing -> say(R.string.chat_restore_failing)
        NotBack.NeedsOwner -> say(R.string.chat_restore_needs_owner, computer.calledComputer())
    }

    private fun paused(by: PausedBy, fonso: String?): Sentence = when (by) {
        PausedBy.SignIn -> say(R.string.post_reply_sign_in, calledFonso(fonso))
        PausedBy.AccountLimit -> say(R.string.post_reply_account_limit, calledFonso(fonso))
        PausedBy.SpendLimit -> say(R.string.post_reply_spend_limit, calledFonso(fonso))
        PausedBy.SpendCheck -> say(R.string.post_reply_spend_check)
        PausedBy.HeldTool -> say(R.string.post_reply_approval, calledFonso(fonso))
        PausedBy.Restart -> say(R.string.post_reply_restart, calledFonso(fonso))
        is PausedBy.Other -> say(R.string.post_reply_paused, calledFonso(fonso))
    }

    private fun modelGone(why: Why.ModelGone, computer: ComputerName?): Sentence = when (why.end) {
        ModelEnd.NotSignedIn -> knownProviderName(why.provider)?.let { say(R.string.stop_model_provider_no_sign_in, it, computer.calledComputer()) }
            ?: say(R.string.stop_model_no_sign_in, computer.calledComputer())
        ModelEnd.Unknown -> {
            val provider = why.provider
            val model = why.model
            val name = if (provider != null && model != null) nameOf(modelName(provider, model)?.takeUnless { it == model || it == "$provider/$model" }) else null
            name?.let { say(R.string.stop_named_model_gone, it, computer.calledComputer()) } ?: say(R.string.stop_model_gone)
        }
    }

    /** The program that a Fonso runs in has said no. New causes can come at any time. */
    private fun host(cause: String?, to: To): Sentence = when (cause) {
        "attachment_unreadable" -> say(R.string.stop_host_file)
        "host_configuration_invalid" -> say(R.string.stop_host_setup)
        "host_version_unsupported" -> say(R.string.stop_host_version)
        "host_policy_refused" -> say(R.string.stop_host_policy)
        else -> say(R.string.stop_host_other, recipientName(to))
    }

    private fun file(trouble: FileTrouble, computer: ComputerName?, to: To): Heading {
        val title = say(R.string.stop_files)
        return when (trouble) {
            is FileTrouble.TooLarge -> Heading(
                say(R.string.stop_file_too_large),
                trouble.limit?.let { say(R.string.stop_file_too_large_limit, computer.calledComputer(), sized(it)) } ?: say(R.string.stop_file_too_large_text),
            )
            FileTrouble.NoSpace -> Heading(title, say(R.string.stop_file_no_space, computer.calledComputer()))
            FileTrouble.NotTaken -> Heading(title, say(R.string.stop_file_not_taken, recipientName(to)))
            FileTrouble.Damaged -> Heading(title, say(R.string.stop_file_damaged))
            FileTrouble.Lost -> Heading(title, say(R.string.stop_file_lost, computer.calledComputer()))
            FileTrouble.NotPermitted -> Heading(title, say(R.string.stop_file_not_permitted, computer.calledComputer()))
            FileTrouble.FolderChanged -> Heading(title, say(R.string.stop_file_folder_changed))
            FileTrouble.FolderUnsafe -> Heading(title, say(R.string.stop_file_folder_unsafe, computer.calledComputer()))
            FileTrouble.NotOnThisDevice -> Heading(say(R.string.stop_file_gone), say(R.string.stop_file_gone_text))
            FileTrouble.TooMany -> Heading(say(R.string.stop_too_many_files), say(R.string.stop_too_many_files_text))
            is FileTrouble.TooLargeTogether -> Heading(
                say(R.string.stop_files_too_large),
                trouble.limit?.let { say(R.string.stop_files_too_large_limit, sized(it)) } ?: say(R.string.stop_files_too_large_text),
            )
        }
    }

    private fun name(computer: ComputerKey) = computers(computer)

    /** The message for a Fonso goes to wherever it lives. */
    private fun computerOf(to: To): ComputerName? = when (to) {
        is To.Fonso -> fonsoIsOn
        is To.Chat -> computers(to.chat.computer)
        is To.Room -> computers(to.room.computer)
    }

    private fun fonsoOf(to: To): String? = when (to) {
        is To.Fonso -> fonsos(to.fonso)
        is To.Chat, is To.Room -> null
    }

    private fun unreachableTitle(to: To): Sentence = when (to) {
        is To.Chat -> say(R.string.stop_not_reached_sender_unknown)
        is To.Fonso -> say(R.string.stop_not_reached, calledFonso(fonsoOf(to)))
        is To.Room -> say(R.string.stop_not_reached_room)
    }

    private fun recipientName(to: To): Filling.Name = if (to is To.Room) calledRoom(null) else calledFonso(fonsoOf(to))
}
