package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Beginning
import io.cortexkit.alfonso.bridge.Closed
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Leaves
import io.cortexkit.alfonso.bridge.LeavingFacts
import io.cortexkit.alfonso.bridge.LeavingStep
import io.cortexkit.alfonso.bridge.MayHaveRun
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.Reason
import io.cortexkit.alfonso.bridge.SignedOut
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.WhySignedOut
import io.cortexkit.alfonso.bridge.WouldBeLost
import io.cortexkit.alfonso.bridge.changes.Kind
import io.cortexkit.alfonso.bridge.join.ProxyTrouble

/** The words for what goes before every page: whether the app can show any, the account, and leaving it. */
object AppWords {
    /** What stands in place of the pages. Null when they can be shown, and when [JoinWords] has the page. */
    fun stage(stage: Stage): Heading? = when (stage) {
        Stage.Starting -> Heading(say(R.string.app_starting), say(R.string.app_starting_long))
        // "Try again" goes on with the deleting.
        is Stage.CantOpen -> stage.leaves?.let { Heading(left(it), say(R.string.signed_out_not_deleted)) } ?: Heading(
            say(R.string.app_cant_open),
            when (stage.why) {
                Closed.Keys -> say(R.string.app_cant_open_keys)
                Closed.InUse -> say(R.string.app_cant_open_in_use)
                Closed.Full -> say(R.string.app_cant_open_full)
                Closed.NewerApp -> say(R.string.app_cant_open_newer)
                Closed.System -> say(R.string.app_cant_open_system)
            },
        )
        Stage.SignedOut -> Heading(say(R.string.sign_in_title), say(R.string.sign_in_text))
        Stage.NoComputer -> Heading(say(R.string.no_computer_title), say(R.string.no_computer_text))
        Stage.Ready -> null
    }

    fun storageFull(facts: AppFacts): Sentence? = if (facts.storageFull) say(R.string.app_storage_full) else null

    /** What the phone had kept and can't read any more. */
    fun lost(reason: Reason): Sentence = when (reason) {
        Reason.Damaged -> say(R.string.app_lost_damaged)
        Reason.Foreign -> say(R.string.app_lost_foreign)
        Reason.KeyGone -> say(R.string.app_lost_key)
        Reason.AccountUnreadable -> say(R.string.app_lost_account)
    }

    /** That no alert would ever open, for the settings. Null when they do. */
    fun alerts(facts: AppFacts): Sentence? = if (facts.alertsCantReach) say(R.string.alerts_cant_reach) else null

    /** Why the phone has no connection to its account. Null when the person can do nothing about it. */
    fun account(trouble: AccountTrouble): Sentence? = when (trouble) {
        AccountTrouble.SignInAgain -> say(R.string.account_sign_in_again)
        AccountTrouble.NotActive -> say(R.string.refusal_not_active)
        AccountTrouble.OtherKey -> say(R.string.account_other_key)
        is AccountTrouble.NoCommonVersion -> when (trouble.older) {
            Older.ThisApp -> say(R.string.app_too_old)
            Older.TheOther -> null
        }
        is AccountTrouble.Proxy -> proxy(trouble)
    }

    /**
     * What is wrong with the proxy of the phone's network. As long as nothing gets through it, no computer outside of that network can be reached, so
     * it also stands on the pages where somebody waits for one. Null for every other trouble, because those only concern the account.
     */
    fun proxy(trouble: AccountTrouble?): Sentence? = (trouble as? AccountTrouble.Proxy)?.let { proxy(it.why) }

    internal fun proxy(why: ProxyTrouble): Sentence = when (why) {
        ProxyTrouble.NoAnswer -> say(R.string.proxy_no_answer)
        ProxyTrouble.Refuses -> say(R.string.proxy_refuses)
        ProxyTrouble.WantsSignIn -> say(R.string.proxy_wants_sign_in)
        ProxyTrouble.CannotBeUsed -> say(R.string.proxy_cannot_be_used)
        ProxyTrouble.Untrusted -> say(R.string.network_certificate_untrusted)
        ProxyTrouble.Expired -> say(R.string.network_certificate_expired)
        ProxyTrouble.WrongHost -> say(R.string.network_certificate_wrong_host)
    }

    /** Why the phone isn't signed in any more, what was lost with it, and of how much nobody knows what became of it. One paragraph. */
    fun signedOut(signedOut: SignedOut): List<Sentence> = removed(left(signedOut.why), signedOut)

    private fun left(why: WhySignedOut): Sentence = when (why) {
        WhySignedOut.ByThePerson -> say(R.string.refusal_removed)
        WhySignedOut.StillListed -> say(R.string.signed_out_listed)
        WhySignedOut.DeviceRemoved -> say(R.string.signed_out_elsewhere)
        WhySignedOut.AccountDeleted -> say(R.string.refusal_deleted)
    }

    private fun removed(why: Sentence, signedOut: SignedOut): List<Sentence> {
        val lost = listOf(
            signedOut.posts to R.plurals.lost_posts, signedOut.drafts to R.plurals.lost_drafts, signedOut.answers to R.plurals.lost_answers,
            signedOut.notes to R.plurals.note_count, signedOut.recordings to R.plurals.lost_recordings,
        ).filter { it.first > 0 }.map { (count, words) -> Filling.Words(count(words, count)) }
        return listOfNotNull(
            why, listed(lost)?.let { say(R.string.signed_out_lost, it) }, if (signedOut.changes > 0) count(R.plurals.lost_changes, signedOut.changes) else null,
        )
    }

    /** Something from before the start of which nobody can say whether it was done. */
    fun mayHaveRun(what: MayHaveRun, computers: (ComputerKey) -> ComputerName?): Heading =
        Heading(TapWords.kind(what.kind), say(R.string.may_have_run, what.computer?.let(computers).calledComputer()))

    /** The question before something is thrown away, and what it means. */
    fun leaving(leaving: LeavingFacts, computers: (ComputerKey) -> ComputerName?): Heading = when (val what = leaving.what) {
        Leaves.Phone -> Heading(say(R.string.leave_phone), say(R.string.leave_phone_text))
        is Leaves.Computer -> Heading(say(R.string.leave_computer, computers(what.computer).calledComputer()), say(R.string.leave_computer_text))
    }

    /** The button that does it. */
    fun leave(what: Leaves): Sentence = when (what) {
        Leaves.Phone -> say(R.string.leave_phone_yes)
        is Leaves.Computer -> say(R.string.leave_computer_yes)
    }

    /** How far it is, or why it didn't work. Null as long as nothing has happened. */
    fun leavingStep(leaving: LeavingFacts, computers: (ComputerKey) -> ComputerName?): Sentence? = when (leaving.step) {
        LeavingStep.Asks, LeavingStep.Checking, is LeavingStep.Reviewed -> null
        LeavingStep.UnderWay -> when (val what = leaving.what) {
            Leaves.Phone -> say(R.string.leave_phone_going)
            is Leaves.Computer -> say(R.string.leave_computer_going, computers(what.computer).calledComputer())
        }
        is LeavingStep.Refused -> say(R.string.refusal_other)
        LeavingStep.NotConfirmed -> say(R.string.leave_not_confirmed)
    }

    /** What signing out anyway would mean. Null when it isn't offered. */
    fun leaveAnyway(step: LeavingStep): Sentence? = when (step) {
        LeavingStep.Asks, LeavingStep.Checking, is LeavingStep.Reviewed, LeavingStep.UnderWay -> null
        is LeavingStep.Refused, LeavingStep.NotConfirmed -> say(R.string.leave_anyway_text)
    }

    /** Above what exists nowhere but on this phone. */
    fun lostTitle(what: Leaves, computers: (ComputerKey) -> ComputerName?): Sentence = when (what) {
        Leaves.Phone -> say(R.string.leave_lost_phone)
        is Leaves.Computer -> say(R.string.leave_lost_computer, computers(what.computer).calledComputer())
    }

    /**
     * What would be lost, one line for each, and nothing left out: the person decides here whether they can do without it. What is on its way to a
     * computer isn't lost, see [onTheWay].
     */
    fun lost(lost: WouldBeLost, fonsos: (FonsoId) -> String?): List<Sentence> = buildList {
        for (post in lost.posts) if (!post.mayHaveArrived) add(line(null, post.words, 0))
        for (message in lost.messages) if (!message.mayHaveArrived) add(line(nameOf(fonsos(message.fonso)), message.words, message.files, toFonso = true))
        for (draft in lost.drafts) {
            val to = draft.field as? Field.Fonso
            add(line(to?.let { nameOf(fonsos(it.fonso)) }, draft.words, draft.files, toFonso = to != null))
        }
        for (notes in lost.notes) NoteWords.counted(notes.drafts)?.let { add(say(R.string.leave_notes_not_sent, calledFonso(notes.fonso?.let(fonsos)), it)) }
        repeat(lost.answers.size) { add(say(R.string.leave_half_answer)) }
        lostRecordings(lost.recordings)?.let(::add)
    }

    /** "To Moss: The bridge is closed until". The files are named only when there are no words. */
    private fun line(to: Filling.Name?, words: Beginning, files: Long, toFonso: Boolean = false): Sentence {
        // It stands in one line, so it's cleaned like a name. Behind "To Moss:" nobody takes it for words of the app.
        val behind = nameOf(words.text) ?: if (files > 0) Filling.Words(count(R.plurals.file_count, files)) else null
        return when {
            to == null && toFonso -> if (behind == null) say(R.string.leave_to_fonso) else say(R.string.leave_to_fonso_with, behind)
            to == null -> if (behind == null) say(R.string.leave_to_room) else say(R.string.leave_to_room_with, behind)
            behind == null -> say(R.string.leave_to, to)
            else -> say(R.string.leave_to_with, to, behind)
        }
    }

    /** What has left the phone and has no answer yet. It isn't lost: only this phone won't hear what comes of it. Null when there's nothing. */
    fun onTheWay(lost: WouldBeLost, fonsos: (FonsoId) -> String?): Sentence? {
        val approvals = lost.approvals + lost.changes.count { it.kind == Kind.Approve }
        val things = buildList {
            for (message in lost.messages) if (message.mayHaveArrived) add(say(R.string.way_message, calledFonso(fonsos(message.fonso))))
            for (post in lost.posts) if (post.mayHaveArrived) add(say(R.string.way_post))
            for (change in lost.changes) if (change.kind != Kind.Approve) add(onTheWay(change.kind))
            for (notes in lost.notes) NoteWords.counted(notes.onTheirWay)?.let { add(say(R.string.way_notes, it, calledFonso(notes.fonso?.let(fonsos)))) }
        }
        val each = things.groupingBy { it }.eachCount().map { (thing, many) -> if (many == 1) thing else say(R.string.way_many, Filling.Words(thing), number(many.toLong())) }
        val all = (if (approvals > 0) listOf(count(R.plurals.way_approvals, approvals)) else emptyList()) + each
        val listed = all.map<Sentence, Filling> { Filling.Words(it) }.reduceRightOrNull { one, rest -> words(R.string.list_comma, one, rest) } ?: return null
        return say(R.string.leave_on_the_way, listed)
    }

    /** What was asked of a computer, in the middle of a sentence. */
    private fun onTheWay(kind: Kind): Sentence = when (kind) {
        Kind.Answer -> say(R.string.way_answer)
        Kind.Clarify -> say(R.string.way_ask_back)
        Kind.KeepForLater, Kind.ParkClosed -> say(R.string.way_park)
        Kind.Dismiss -> say(R.string.way_dismiss)
        Kind.Approve -> count(R.plurals.way_approvals, 1)
        Kind.Stop -> say(R.string.way_stop)
        Kind.SetDnd -> say(R.string.way_quiet_on)
        Kind.ClearDnd -> say(R.string.way_quiet_off)
        Kind.CreateRoom -> say(R.string.way_create_room)
        Kind.Invite -> say(R.string.way_invite)
        Kind.Remove -> say(R.string.way_remove)
        Kind.Leave -> say(R.string.way_leave_room)
        Kind.EndRoom -> say(R.string.way_end_room)
        Kind.AgreeToPost -> say(R.string.way_agree)
        Kind.RunCommand -> say(R.string.way_command)
        Kind.Unmute -> say(R.string.way_unmute)
        Kind.Revoke -> say(R.string.way_permission)
        Kind.UseSavedReset -> say(R.string.way_reset)
        Kind.ApplyPlan -> say(R.string.way_plan)
        Kind.StartMove -> say(R.string.way_move)
        Kind.StopMove -> say(R.string.way_stop_move)
        Kind.OpenAgain, Kind.OfAFeature, Kind.PublishPermission -> say(R.string.way_other)
    }

    /** "2 voice messages that aren’t text yet", for recordings on this phone that haven’t become text. Null when there are none. */
    fun lostRecordings(count: Long): Sentence? = if (count > 0) count(R.plurals.leave_recordings, count) else null
}
