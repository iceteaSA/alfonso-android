package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.permissions.AllowedState
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.Change
import io.cortexkit.alfonso.bridge.permissions.Choice
import io.cortexkit.alfonso.bridge.permissions.ConfirmAll
import io.cortexkit.alfonso.bridge.permissions.ComputerName
import io.cortexkit.alfonso.bridge.permissions.Effect
import io.cortexkit.alfonso.bridge.permissions.Elsewhere
import io.cortexkit.alfonso.bridge.permissions.EndsWith
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.HolderPage
import io.cortexkit.alfonso.bridge.permissions.HolderRow
import io.cortexkit.alfonso.bridge.permissions.Kept
import io.cortexkit.alfonso.bridge.permissions.LeftOut
import io.cortexkit.alfonso.bridge.permissions.Mail
import io.cortexkit.alfonso.bridge.permissions.MailTo
import io.cortexkit.alfonso.bridge.permissions.Module
import io.cortexkit.alfonso.bridge.permissions.NotHere
import io.cortexkit.alfonso.bridge.permissions.NotRevoked
import io.cortexkit.alfonso.bridge.permissions.NotSigned
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.Offer
import io.cortexkit.alfonso.bridge.permissions.Place
import io.cortexkit.alfonso.bridge.permissions.PlaceState
import io.cortexkit.alfonso.bridge.permissions.Question
import io.cortexkit.alfonso.bridge.permissions.RemovalState
import io.cortexkit.alfonso.bridge.permissions.Row
import io.cortexkit.alfonso.bridge.permissions.Seen
import io.cortexkit.alfonso.bridge.permissions.Sheet
import io.cortexkit.alfonso.bridge.permissions.SheetPart
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.bridge.permissions.SignedChange
import io.cortexkit.alfonso.bridge.permissions.SignedState
import io.cortexkit.alfonso.bridge.permissions.StoppedBy
import io.cortexkit.alfonso.bridge.permissions.Waiting
import io.cortexkit.alfonso.bridge.permissions.WentBackNotice
import io.cortexkit.alfonso.bridge.permissions.WhichComputer
import io.cortexkit.alfonso.bridge.permissions.WhyLeftOut
import io.cortexkit.alfonso.bridge.ComputerName as PairedName
import io.cortexkit.alfonso.bridge.approval.NotHere as CannotSign

/**
 * The words for the page with everything that is allowed without asking.
 *
 * A row can also be a lasting refusal ([Effect.Refused]). To remove it allows more and not less, so it has other words everywhere.
 */
object PermissionWords {
    /**
     * Who has something, at the beginning of a line.
     *
     * For [HolderKey.Installed] the page always shows the id beside it, because a plugin can call itself whatever it likes.
     */
    fun holder(row: HolderRow): Sentence = holder(row.key, row.name)

    fun holder(key: HolderKey, name: String?): Sentence = when (key) {
        is HolderKey.Fonso -> say(R.string.name_alone, fonsoIn(name))
        is HolderKey.FonsoAndWorkers -> say(R.string.holder_with_workers, fonsoIn(name))
        HolderKey.AnyFonso -> say(R.string.perm_any_fonso)
        is HolderKey.Project -> quoted(name)?.let { say(R.string.holder_project, it) } ?: say(R.string.perm_a_project)
        HolderKey.Modules -> say(R.string.perm_services)
        is HolderKey.Installed -> say(R.string.name_alone, nameOf(name) ?: words(R.string.perm_installed))
        HolderKey.Programs -> say(R.string.perm_programs)
        HolderKey.Flows -> say(R.string.perm_flows)
        HolderKey.Yours -> say(R.string.perm_yours)
        HolderKey.Others -> say(R.string.perm_others)
    }

    private fun fonsoIn(name: String?): Filling = calledUnknownFonso(name)

    /** "3 permissions". */
    fun count(row: HolderRow): Sentence = count(R.plurals.perm_count, row.count)

    /** What stands below the name of a plugin that somebody else has written. Null for all others. */
    fun holderNote(row: HolderRow): Sentence? = if (row.key is HolderKey.Installed) say(R.string.perm_installed) else null

    /** "Checked 5 min ago", at the top. */
    fun checked(at: Long, now: Long): Timed {
        val since = between(at, now)
        fun next(unit: Long) = plus(at, (since / unit + 1) * unit)
        return when {
            since < MINUTE -> Timed(say(R.string.perm_checked_now), next(MINUTE))
            since < HOUR -> Timed(say(R.string.perm_checked_minutes, number(since / MINUTE)), next(MINUTE))
            since < DAY -> Timed(say(R.string.perm_checked_hours, number(since / HOUR)), next(HOUR))
            else -> Timed(count(R.plurals.perm_checked_days, since / DAY), next(DAY))
        }
    }

    /** What the page is about, and how old it is: "What your Fonsos may do without asking you. Checked just now." */
    fun intro(checkedAt: Long?, now: Long): Timed =
        checkedAt?.let { checked(it, now) }?.let { Timed(say(R.string.perm_intro_checked, Filling.Words(it.words)), it.changesAt) } ?: say(R.string.perm_intro).always()

    fun wentBack(notice: WentBackNotice, clock: Clock, now: Long): Timed {
        val day = clock.date(notice.toMs, now, fullMonth = true)
        return Timed(say(R.string.perm_went_back, paired(notice.computer).calledComputer(), Filling.Time(day.text)), day.changesAt)
    }

    /** What stands in place of an empty list: that nothing is allowed, if every computer has said so, or that it's being read. */
    fun empty(nothing: Boolean): Sentence = say(if (nothing) R.string.perm_nothing else R.string.perm_reading)

    /** The same for a search. */
    fun noMatch(query: String): Sentence = quoted(query)?.let { say(R.string.perm_no_match, it) } ?: say(R.string.perm_reading)

    // ---- One permission ----

    /** What has to be said about a row before anything else: that it's a refusal, or allows a lot. Null when neither is so. */
    fun mark(row: Row): Sentence? = when (row.effect) {
        Effect.Allowed -> if (row.broad) say(R.string.perm_broad) else null
        // Once it's over everywhere, "Not allowed" beside "Allowed again" would say two things.
        Effect.Refused -> if (row.revoked) null else say(R.string.perm_refused)
        Effect.Unknown -> say(R.string.perm_effect_unknown)
    }

    /** That it allows nothing at the moment. Null when it counts. */
    fun counts(row: Row): Sentence? = if (row.counts) null else say(R.string.perm_doesnt_count)

    /** "One of Juniper's workers", when it isn't the Fonso itself. */
    fun worker(row: Row, fonso: String?): Sentence? = if (row.throughWorker) say(R.string.bell_worker, calledFonso(fonso)) else null

    /** "Only GET and HEAD requests". Null when there's no such limit. */
    fun methods(row: Row): Sentence? = OutsideApprovalWords.methods(row.methods)

    /** When it ends by itself. Null when it doesn't. */
    fun ends(row: Row, now: Long, clock: Clock): Timed? {
        val with = when (row.ends.with) {
            null -> null
            EndsWith.Worker -> say(R.string.perm_until_worker)
            EndsWith.FlowVersion -> say(R.string.lasts_installed)
            EndsWith.Itself -> say(R.string.perm_by_itself)
        }
        val at = row.ends.at ?: return with?.always()
        if (row.ends.over || at <= now) return say(R.string.perm_time_over).always()
        if (with == null) return clock.end(at, now)
        return clock.near(at, now).let { Timed(with.then(say(R.string.perm_latest, Filling.Time(it.text))), earliest(it.changesAt, at)) }
    }

    private fun Clock.end(at: Long, now: Long): Timed {
        val exactly = exactly(at, now)
        return when (daysTo(at, now)) {
            0L -> Timed(say(R.string.perm_ends_at, exactly.filling), at)
            1L -> Timed(say(R.string.perm_ends_tomorrow), exactly.changesAt)
            else -> Timed(say(R.string.perm_ends_on, exactly.filling), dayBefore(at))
        }
    }

    /** That its Fonso has moved away and left it behind. */
    fun left(row: Row, fonso: String?): Sentence? {
        val now = row.fonsoIsOn ?: return null
        val here = row.places.firstOrNull()?.computer
        return say(R.string.perm_left, inside(here), calledFonso(fonso), inside(now))
    }

    /**
     * Whom a rule about mail is about, one line for each thing. The words of the row can say less.
     *
     * @param isAsked it stands in a question or on a sheet, see [inside].
     */
    fun mail(mail: Mail, isAsked: Boolean): List<Sentence> = when (mail) {
        is Mail.Unreadable -> listOf(say(R.string.perm_mail_unreadable))
        is Mail.Rule -> buildList {
            val rule = mail.rule
            nameOf(rule.account)?.let { add(say(R.string.perm_mail_account, it)) }
            rule.from.mapNotNull(::nameOf).forEach { add(say(R.string.perm_mail_from, it)) }
            add(
                when (val to = rule.to) {
                    is MailTo.Address -> say(R.string.perm_mail_to, address(to.address))
                    is MailTo.AnyoneAt -> say(R.string.perm_mail_to, words(R.string.perm_mail_anyone_at, address(to.domain)))
                    MailTo.Anyone -> say(R.string.perm_mail_to, words(R.string.perm_mail_anyone))
                    is MailTo.RepliesTo -> say(R.string.perm_mail_replies, address(to.address))
                },
            )
            rule.sentFrom?.let { add(on(it, isAsked, R.string.perm_mail_sent_from, R.string.perm_mail_sent_from_unknown, R.string.perm_mail_sent_from_unknown_with_id)) }
            if (rule.readsLikeAnother) add(say(R.string.perm_mail_same))
        }
    }

    private fun address(address: String): Filling = nameOf(address) ?: Filling.Name("…")

    /** What the person can do with a row. [Offer.OnComputer] is no button, only a line. */
    fun offer(offer: Offer): Sentence? = when (offer) {
        Offer.Revoke -> say(R.string.perm_revoke)
        Offer.AllowAgain -> say(R.string.perm_again)
        Offer.OnComputer -> say(R.string.perm_on_computer)
        Offer.Nothing -> null
    }

    /** "home-pc", and beside it since when nobody has asked it. */
    fun seen(place: Place, now: Long, clock: Clock): Timed? = when (val seen = place.seen) {
        Seen.WithTheList -> null
        is Seen.NotSince -> notSince(seen.at, now, clock)
    }

    private fun notSince(at: Long?, now: Long, clock: Clock): Timed = at?.let { moment ->
        clock.near(moment, now).let { Timed(say(R.string.perm_not_since, Filling.Time(it.text)), it.changesAt) }
    } ?: say(R.string.perm_not_checked).always()

    /** What keeps it from counting on this computer. Null when nothing does. */
    fun stoppedBy(place: Place): Sentence? = when (val by = place.stoppedBy) {
        null -> null
        is StoppedBy.Refusal -> quoted(by.otherRow.words.text)?.let { say(R.string.perm_stopped_by, it) } ?: say(R.string.perm_stopped_by_other)
        StoppedBy.Another -> say(R.string.perm_stopped_by_other)
    }

    /** That it's on this computer and doesn't count there yet. Null when it does. With [Place.canConfirm] "Confirm…" stands beside it. */
    fun waiting(place: Place): Sentence? = when (place.waiting) {
        null -> null
        Waiting.NeedsCheck -> say(R.string.perm_needs_confirm, inside(place.computer))
        Waiting.Other -> say(R.string.perm_not_counting_yet, inside(place.computer))
    }

    /** What is going on with it on one computer. Null when it simply is in force there. */
    fun state(place: Place, effect: Effect): Sentence? = if (effect == Effect.Refused) refusal(place) else when (val state = place.state) {
        PlaceState.Allowed -> null
        is PlaceState.Revoking -> say(if (state.asksThePerson) R.string.approval_verifying else R.string.perm_revoking)
        is PlaceState.Revoked -> say(if (state.stopping) R.string.perm_revoked_stopping else R.string.perm_revoked)
        is PlaceState.Pending -> say(R.string.perm_pending)
        PlaceState.NotKnown -> say(R.string.perm_not_known)
        PlaceState.NotReached -> say(R.string.perm_not_reached, first(place.computer))
        is PlaceState.NotRevoked -> notDone(state.why, place, R.string.perm_not_revoked)
        is PlaceState.Kept -> kept(state.kept, place, isRefusal = false)
        is PlaceState.Signed -> signed(state, place)
    }

    private fun refusal(place: Place): Sentence? = when (val state = place.state) {
        PlaceState.Allowed -> null
        is PlaceState.Revoking -> say(if (state.asksThePerson) R.string.approval_verifying else R.string.approval_sending)
        is PlaceState.Revoked -> say(R.string.perm_again_done, inside(place.computer))
        is PlaceState.Pending -> say(R.string.perm_again_pending, first(place.computer))
        PlaceState.NotKnown -> say(R.string.perm_again_not_known)
        PlaceState.NotReached -> say(R.string.perm_again_not_reached, first(place.computer))
        is PlaceState.NotRevoked -> notDone(state.why, place, R.string.perm_again_not)
        is PlaceState.Kept -> kept(state.kept, place, isRefusal = true)
        is PlaceState.Signed -> signed(state, place)
    }

    private fun signed(signed: PlaceState.Signed, place: Place): Sentence = when (signed.state) {
        SignedState.UnderWay, SignedState.Telling -> when (signed.change) {
            SignedChange.Confirm -> say(R.string.perm_signed_confirmed, inside(place.computer))
            SignedChange.AllowAgain -> say(R.string.perm_signed_again)
        }
        SignedState.Unsure -> say(R.string.perm_signed_unsure)
        SignedState.NotKnown -> say(R.string.perm_signed_not_known)
        SignedState.Refused -> when (signed.change) {
            SignedChange.Confirm -> say(R.string.perm_signed_not_confirmed, inside(place.computer))
            SignedChange.AllowAgain -> say(R.string.perm_again_not)
        }
        SignedState.NotReached -> say(R.string.perm_ask_no_answer, first(place.computer))
    }

    private fun notDone(why: NotRevoked, place: Place, refused: Int): Sentence = when (why) {
        NotRevoked.NotVerified -> say(R.string.perm_not_verified)
        NotRevoked.RowChanged -> say(R.string.perm_changed)
        NotRevoked.Unavailable -> say(R.string.perm_unavailable, first(place.computer))
        is NotRevoked.Refused -> say(refused)
    }

    private fun kept(kept: Kept, place: Place, isRefusal: Boolean): Sentence = when (kept) {
        Kept.Here -> say(if (isRefusal) R.string.perm_removed_here else R.string.perm_revoked_here, inside(place.computer))
        is Kept.Removing -> say(if (isRefusal) R.string.perm_removing else R.string.perm_revoking_elsewhere)
        is Kept.Everywhere -> say(if (isRefusal) R.string.perm_removed_all else R.string.perm_revoked_all)
        is Kept.Failed -> say(if (isRefusal) R.string.perm_removed_failed else R.string.perm_revoked_failed, inside(place.computer))
        Kept.Unreadable -> say(if (isRefusal) R.string.perm_removal_unreadable else R.string.perm_revoke_unreadable)
    }

    /** "mbp: Not confirmed", one line for each computer on which a removal is still under way. */
    fun removal(place: Place, effect: Effect): List<Sentence> {
        val isRefusal = effect == Effect.Refused
        return when (val kept = (place.state as? PlaceState.Kept)?.kept) {
            null, Kept.Here, Kept.Unreadable -> emptyList()
            is Kept.Removing -> kept.on.map { say(R.string.perm_state_on, first(it.computer), Filling.Words(removal(it.state, isRefusal))) }
            is Kept.Everywhere -> kept.on.map { say(R.string.perm_state_on, first(it.computer), Filling.Words(removal(it.state, isRefusal))) }
            is Kept.Failed -> kept.on.map { say(R.string.perm_state_on, first(it.computer), Filling.Words(allowed(it.state, isRefusal))) }
        }
    }

    private fun removal(state: RemovalState, isRefusal: Boolean): Sentence = when (state) {
        RemovalState.Removed -> say(if (isRefusal) R.string.perm_state_removed else R.string.perm_revoked)
        RemovalState.Queued -> say(R.string.perm_state_queued)
        RemovalState.Pending -> say(if (isRefusal) R.string.perm_state_pending else R.string.perm_state_revoking)
        RemovalState.NotConfirmed -> say(R.string.perm_state_not_confirmed)
        RemovalState.Other -> say(R.string.perm_state_other)
    }

    private fun allowed(state: AllowedState, isRefusal: Boolean): Sentence = when (state) {
        AllowedState.Active -> say(R.string.perm_state_active)
        AllowedState.Removed -> say(if (isRefusal) R.string.perm_state_removed else R.string.perm_revoked)
        AllowedState.Expired -> say(R.string.perm_state_expired)
        AllowedState.Replaced -> say(R.string.perm_state_replaced)
        AllowedState.Queued -> say(R.string.perm_state_queued)
        AllowedState.Pending -> say(if (isRefusal) R.string.perm_state_changing else R.string.perm_state_revoking)
        AllowedState.NotConfirmed -> say(R.string.perm_state_not_confirmed)
        AllowedState.Refused -> say(R.string.perm_state_refused)
        AllowedState.Other -> say(R.string.perm_state_other)
    }

    /**
     * That it also counts on a computer that this phone can't ask. A revoke doesn't reach that one.
     *
     * @param isAsked it stands in a question or on a sheet, see [inside].
     */
    fun elsewhere(elsewhere: Elsewhere, effect: Effect, isAsked: Boolean): Sentence {
        fun on(named: Int, unknown: Int, withId: Int) = on(elsewhere.computer, isAsked, named, unknown, withId)
        fun refused() = on(R.string.perm_also_refused, R.string.perm_also_refused_unknown, R.string.perm_also_refused_unknown_with_id)
        val isRefusal = effect == Effect.Refused
        return when (elsewhere.why) {
            NotHere.NotPaired -> if (isRefusal) on(R.string.perm_also_refused_not_paired, R.string.perm_also_refused_not_paired_unknown, R.string.perm_also_refused_not_paired_unknown_with_id)
                else on(R.string.perm_also_not_paired, R.string.perm_also_not_paired_unknown, R.string.perm_also_not_paired_unknown_with_id)
            NotHere.NotRead -> if (isRefusal) refused() else on(R.string.perm_also_not_read, R.string.perm_also_not_read_unknown, R.string.perm_also_not_read_unknown_with_id)
            NotHere.NotKnown -> if (isRefusal) refused() else on(R.string.perm_also, R.string.perm_also_unknown, R.string.perm_also_unknown_with_id)
            NotHere.NotThereYet -> say(R.string.perm_state_on, first(elsewhere.computer, isAsked), words(R.string.perm_state_not_there_yet))
        }
    }

    // ---- A row with several computers ----

    /**
     * "home-pc, studio": the computers on which it simply counts. One that says that it's over isn't among them, nor is one where something
     * is in the way. Those have a line of their own, see [state], [waiting] and [stoppedBy]. Null when it's so for all of them.
     *
     * When the same thing stops it on all of them, that's said once and without a name. Then all of them stand here.
     */
    fun where(row: Row): Sentence? {
        val on = if (isStoppedAlike(row)) row.places else row.places.filter(::isPlain)
        if (row.everywhere && on.size == row.places.size) return say(R.string.perm_all_computers)
        val names: List<Filling> = on.map { inside(it.computer) }
        return names.reduceOrNull { some, next -> words(R.string.list_comma, some, next) }?.let { say(R.string.name_alone, it) }
    }

    /** The same with when it ends: "home-pc, studio · Ends tomorrow". */
    fun whereAndHowLong(row: Row, now: Long, clock: Clock): Timed? {
        val where = where(row)
        val ends = ends(row, now, clock) ?: return where?.always()
        return if (where == null) ends else Timed(where.then(ends.words), ends.changesAt)
    }

    /**
     * What is going on with it on one of its computers, with the name of that one: "studio: Revoke pending". The name is left out when the
     * sentence has it already, or when it's the only computer and stands above it, see [where].
     */
    fun state(place: Place, row: Row): Sentence? = state(place, row.effect)?.at(place, row)

    /** The same for each of its computers. What is so on all of them is said once and without a name. */
    fun states(row: Row): List<Pair<Place, Sentence>> {
        val same = row.places.map { state(it, row.effect) }.distinct().singleOrNull()
        if (same != null && row.places.size > 1 && row.elsewhere.isEmpty()) return listOf(row.places.first() to same)
        return row.places.mapNotNull { place -> state(place, row)?.let { place to it } }
    }

    fun seen(place: Place, row: Row, now: Long, clock: Clock): Timed? = seen(place, now, clock)?.let { Timed(it.words.at(place, row), it.changesAt) }
    fun stoppedBy(place: Place, row: Row): Sentence? = stoppedBy(place)?.at(place, row)

    private fun Sentence.at(place: Place, row: Row): Sentence {
        val isNamed = with.any { it == first(place.computer) || it == inside(place.computer) }
        // While it's being removed on the others, each computer has a line of its own below, this one, too.
        val namesAll = when ((place.state as? PlaceState.Kept)?.kept) {
            is Kept.Removing, is Kept.Everywhere, is Kept.Failed -> true
            Kept.Here, Kept.Unreadable, null -> false
        }
        val isAlone = row.places.size == 1 && row.elsewhere.isEmpty() && (isPlain(place) || place.stoppedBy != null || namesAll)
        return if (isNamed || isAlone) this else say(R.string.perm_state_on, first(place.computer), Filling.Words(this))
    }

    /**
     * While a removal is under way, or nobody knows whether it was one: where it hasn't happened yet. "It still counts on studio until that’s
     * confirmed there." Without it a row that says "Revoke pending", or that the computers are being told, looks as if it were gone. Null
     * when nothing of that kind is going on.
     */
    fun stillCounts(row: Row): Sentence? {
        // This one says so itself: "studio hasn’t removed this yet. Until then it’s still not allowed."
        fun saysIt(place: Place) = row.effect == Effect.Refused && place.state is PlaceState.Pending
        val here = row.places.filter { isPlain(it) && isUnderWay(it.state) && !saysIt(it) }.map { inside(it.computer) }
        val others = row.places.mapNotNull { ((it.state as? PlaceState.Kept)?.kept as? Kept.Removing)?.on }.flatten()
        val there = others.filter { it.state != RemovalState.Removed }.map { known(it.computer) }
        val names: List<Filling> = (here + there.filterNotNull()).distinct()
        return when {
            null !in there -> listed(names)?.let { say(R.string.perm_still_counts, it) }
            names.isEmpty() -> say(R.string.perm_still_counts_another)
            // The computer without a name closes the list, so the others stand before it with commas.
            else -> say(R.string.perm_still_counts_and_another, names.reduce { some, next -> words(R.string.list_comma, some, next) })
        }
    }

    /** It's in force on this computer, and nothing keeps it from counting. */
    private fun isPlain(place: Place) = place.state !is PlaceState.Revoked && place.state !is PlaceState.Kept && place.waiting == null && place.stoppedBy == null

    /** One and the same thing keeps it from counting on each of its computers, and it's over on none. */
    private fun isStoppedAlike(row: Row): Boolean {
        val by = row.places.firstOrNull()?.stoppedBy ?: return false
        return row.places.all { it.stoppedBy == by && it.waiting == null && it.state !is PlaceState.Revoked && it.state !is PlaceState.Kept }
    }

    private fun isUnderWay(state: PlaceState): Boolean = when (state) {
        is PlaceState.Revoking, is PlaceState.Pending, PlaceState.NotKnown -> true
        is PlaceState.Signed -> state.change == SignedChange.AllowAgain && when (state.state) {
            SignedState.UnderWay, SignedState.Unsure, SignedState.Telling, SignedState.NotKnown -> true
            SignedState.Refused, SignedState.NotReached -> false
        }
        PlaceState.Allowed, is PlaceState.Revoked, PlaceState.NotReached, is PlaceState.NotRevoked, is PlaceState.Kept -> false
    }

    /**
     * "studio:", in front of what this computer says about a permission that is in force and doesn't work. Its own words come right behind it and
     * aren't part of a sentence of ours. Null when it's the only computer, because its name stands on the row already.
     */
    fun says(place: Place, row: Row): Sentence? = if (row.places.size == 1) null else say(R.string.perm_says, first(place.computer))

    /** On the page of one holder that has none. As long as something couldn't be read there, nobody knows that. */
    fun none(page: HolderPage): Sentence = say(if (page.notes.isEmpty()) R.string.perm_none else R.string.perm_none_here)

    /** Above the rows: that several of them wait on this computer, and how many. */
    fun confirmAll(all: ConfirmAll): Heading = Heading(say(R.string.perm_needs_confirm, inside(all.computer)), count(R.plurals.perm_count, all.count))

    // ---- What isn't known ----

    /** Something that the person has to know about the list. */
    fun note(note: Note, now: Long, clock: Clock): Heading = when (note) {
        is Note.NotYetRead -> from(say(R.string.perm_note_not_yet, first(note.computer)), note.since, R.string.perm_note_from, now, clock)
        is Note.Silent -> if (note.since == null) Heading(say(R.string.perm_note_silent, first(note.computer)))
        else from(say(R.string.bell_computer_silent, first(note.computer)), note.since, R.string.perm_note_from, now, clock)
        is Note.NotAllowed -> Heading(notAllowed(note.computer))
        is Note.ModuleOff ->
            from(say(R.string.perm_note_off, name(note.module), inside(note.computer)), note.readAt, R.string.perm_note_off_from, now, clock)
        is Note.ModuleUnread -> Heading(unread(note.module, note.computer))
        is Note.NotKept -> Heading(count(R.plurals.perm_note_not_kept, note.count, inside(note.computer)))
        is Note.ModuleIncomplete -> Heading(say(R.string.perm_note_incomplete, name(note.module), inside(note.computer)))
        is Note.RowsUnreadable -> Heading(count(R.plurals.perm_note_rows, note.count, inside(note.computer)))
    }

    private fun from(title: Sentence, at: Long?, words: Int, now: Long, clock: Clock): Heading =
        at?.let { clock.near(it, now) }?.let { Heading(title, say(words, Filling.Time(it.text)), it.changesAt) } ?: Heading(title)

    private fun notAllowed(computer: ComputerName) = say(R.string.perm_note_not_allowed, inside(computer))
    private fun unread(module: Module, computer: ComputerName) = say(R.string.perm_note_unread, name(module), inside(computer))

    /** The name of a computer by itself, with its mark when two are called the same. */
    fun computer(computer: ComputerName): Sentence = computerName(paired(computer))

    /** The name of the part of CortexKit that watches over a permission. */
    fun module(module: Module): Sentence = say(R.string.name_alone, name(module))

    private fun name(module: Module) = part(module.id, module.name)

    // ---- The question before something is removed ----

    /** Why one row can't be signed now. */
    fun leftOut(row: LeftOut, now: Long, clock: Clock): Timed = when (val why = row.why) {
        is WhyLeftOut.NotBefore -> why.number?.let { clock.near(it, now) }?.let { Timed(say(R.string.perm_ask_not_before, Filling.Time(it.text)), it.changesAt) }
            ?: say(R.string.perm_ask_not_yet).always()
        else -> leftOut(why).always()
    }

    private fun leftOut(why: WhyLeftOut): Sentence = when (why) {
        WhyLeftOut.Changed -> say(R.string.perm_ask_changed)
        is WhyLeftOut.ModuleAway -> say(R.string.perm_ask_module_away, name(why.module), inside(why.computer))
        WhyLeftOut.NotReady -> say(R.string.perm_ask_not_ready)
        is WhyLeftOut.NotBefore -> say(R.string.perm_ask_not_yet)
        WhyLeftOut.NotPossible -> say(R.string.perm_ask_cant_sign)
    }

    /** What stands in place of the question. Null when the person can answer or sign, and when each row has its own reason, see [leftOut]. */
    fun asking(asking: Asking, now: Long, clock: Clock): Timed? =
        if (asking is Asking.NothingLeft && asking.list.isNotEmpty()) asking.list.map { leftOut(it, now, clock) }.distinct().singleOrNull() else instead(asking)?.always()

    private fun instead(asking: Asking): Sentence? = when (asking) {
        Asking.Reading -> say(R.string.perm_reading)
        is Asking.Ask, is Asking.Sign -> null
        is Asking.NothingLeft, Asking.Over -> say(R.string.perm_ask_over)
        Asking.CantSign -> say(R.string.perm_ask_cant_sign)
        Asking.NotHere -> say(R.string.perm_ask_gone)
        is Asking.NoAnswer -> say(R.string.perm_ask_no_answer, first(asking.computer))
        is Asking.NotAllowed -> notAllowed(asking.computer)
        is Asking.CantRead -> unread(asking.module, asking.computer)
    }

    fun title(question: Question): Sentence = when (question.change) {
        Change.Revoke -> say(R.string.perm_ask_revoke)
        Change.AllowAgain -> say(R.string.perm_ask_again)
    }

    /** "For: Juniper". What it covers stands behind it, in the words of the row. */
    fun holder(question: Question): Sentence = say(R.string.perm_ask_for, Filling.Words(holder(question.holder, question.holderName)))

    /** What it leads to, one sentence for each thing. Empty when there's nothing to say. */
    fun afterwards(question: Question): List<Sentence> = listOfNotNull(
        if (!question.asksAgain) null else say(
            when (question.change) {
                Change.Revoke -> R.string.perm_ask_must_ask
                Change.AllowAgain -> R.string.perm_ask_will_ask
            },
            calledFonso(question.holderName),
        ),
        if (question.countsAgain.isEmpty()) null else say(R.string.perm_ask_counts_again),
        // It stays there whatever is chosen, so nobody may believe that it ends everywhere.
        listed(question.silent.map(::inside))?.let {
            say(if (question.change == Change.Revoke) R.string.perm_still_allowed else R.string.perm_still_refused, it)
        },
    )

    /** What there is to choose, and what it means for the other computers. */
    fun choice(choice: Choice, question: Question): Heading {
        val computers = question.choices.filterIsInstance<Choice.Only>().map { it.computer }
        return when (choice) {
            Choice.Everywhere -> Heading(say(R.string.perm_all_computers), atTheBeginning(computers)?.let { say(R.string.name_alone, it) })
            is Choice.These -> Heading(say(R.string.perm_these_computers), atTheBeginning(choice.computers)?.let { say(R.string.name_alone, it) })
            is Choice.Only -> {
                val others = computers.filter { it.key != choice.computer.key }
                Heading(
                    say(R.string.perm_only_on, inside(choice.computer)),
                    when (question.change) {
                        Change.Revoke -> atTheBeginning(others)?.let { say(if (others.size == 1) R.string.perm_keeps else R.string.perm_keep, it) }
                        Change.AllowAgain -> listed(others.map(::inside))?.let { say(R.string.perm_still_not, it) }
                    },
                )
            }
        }
    }

    /** What stands on the button. It always says where. */
    fun yes(choice: Choice, question: Question): Sentence = when (choice) {
        Choice.Everywhere -> say(if (question.change == Change.Revoke) R.string.perm_yes_all else R.string.perm_yes_again_all)
        is Choice.These -> say(if (question.change == Change.Revoke) R.string.perm_yes_these else R.string.perm_yes_again_these)
        is Choice.Only -> say(if (question.change == Change.Revoke) R.string.perm_yes_on else R.string.perm_yes_again_on, inside(choice.computer))
    }

    // ---- The sheet for something that is signed for several computers: "Confirm…" and "Allow again…" ----

    fun title(sheet: Sheet): Sentence = when (sheet.change) {
        SignedChange.Confirm -> say(if (sheet.parts.size > 1) R.string.perm_sheet_confirm_many else R.string.perm_sheet_confirm)
        SignedChange.AllowAgain ->
            if (sheet.asksAgain) holder(sheet)?.let { say(R.string.perm_sheet_again, it) } ?: say(R.string.perm_sheet_again_unknown) else say(R.string.perm_ask_again)
    }

    private fun holder(sheet: Sheet): Filling? = when (sheet.holder) {
        is HolderKey.Fonso, is HolderKey.FonsoAndWorkers -> calledFonso(sheet.holderName)
        HolderKey.AnyFonso, is HolderKey.Project, HolderKey.Modules, is HolderKey.Installed, HolderKey.Programs, HolderKey.Flows,
        HolderKey.Yours, HolderKey.Others -> nameOf(sheet.holderName)
    }

    /** Below the lines of one part: on which computers it counts then, and when it ends. The lines are the owner's own sentences. */
    fun where(part: SheetPart, now: Long, clock: Clock): Timed {
        val on = part.computers?.let { OutsideApprovalWords.on(it, areAll = true) } ?: say(R.string.perm_all_computers)
        val end = part.endsAtMs?.let { clock.near(it, now) } ?: return on.always()
        return Timed(on.then(say(R.string.lasts_until, Filling.Time(end.text))), end.changesAt)
    }

    /** "32 of 47", when more permissions wait to be confirmed than one signature can take. Null when it takes all of them. */
    fun some(sheet: Sheet): Sentence? =
        sheet.waiting?.takeIf { it > sheet.parts.size }?.let { say(R.string.perm_sheet_some, number(sheet.parts.size.toLong()), number(it)) }

    /** What it leads to, one sentence for each thing. What isn't in it has its reasons in [leftOut]. */
    fun afterwards(sheet: Sheet): List<Sentence> = when (sheet.change) {
        SignedChange.Confirm -> listOfNotNull(if (sheet.belongsTogether) say(R.string.perm_sheet_whole_confirm) else null)
        SignedChange.AllowAgain -> listOfNotNull(
            if (sheet.belongsTogether) say(R.string.perm_sheet_whole_again) else null,
            sheet.parts.singleOrNull()?.let { part ->
                if (part.computers == null) say(R.string.perm_sheet_goes_away_all)
                else OutsideApprovalWords.where(part.computers.orEmpty())?.let { say(R.string.perm_sheet_goes_away, it) }
            },
            if (sheet.asksAgain) say(R.string.perm_ask_will_ask, calledFonso(sheet.holderName)) else null,
            if (sheet.countsAgain.isEmpty()) null else say(R.string.perm_ask_counts_again),
        )
    }

    /** Why this phone can't sign what stands on the sheet. Then the sheet has no button. */
    fun cannotSign(why: CannotSign, sheet: Sheet): Sentence =
        // The sentence of a card goes on with "You can still decline", and here is nothing to decline.
        if (why == CannotSign.NotAccepted) say(R.string.perm_here_not_accepted, inside(sheet.computer)) else OutsideApprovalWords.notHere(why, null, paired(sheet.computer))

    /** Below the button, until the end of the sheet was in sight. */
    fun scroll(sheet: Sheet): Sentence = say(if (sheet.change == SignedChange.Confirm) R.string.perm_sheet_scroll else R.string.text_scroll)

    /** What stands on the button. While Android asks, it says that it waits. */
    fun yes(sheet: Sheet, means: Means): Sentence = if (sheet.state == SheetState.Signing) say(R.string.approval_verifying) else when (sheet.change) {
        SignedChange.Confirm -> means.with(R.string.perm_sheet_confirm_yes)
        SignedChange.AllowAgain -> means.with(R.string.perm_sheet_again_yes)
    }

    /** Why nothing was signed. Null when nothing has gone wrong. */
    fun notSigned(sheet: Sheet): Sentence? = when (val state = sheet.state) {
        SheetState.Ready, SheetState.Signing -> null
        is SheetState.NotSigned -> when (val why = state.notSigned) {
            NotSigned.NotVerified -> say(R.string.perm_not_verified)
            is NotSigned.Time -> OutsideApprovalWords.time(why.timeState)
            NotSigned.NotPossible -> say(R.string.perm_sheet_not_signed)
        }
    }

    /** "home-pc and studio", as the first words of a sentence. */
    private fun atTheBeginning(computers: List<ComputerName>): Filling? =
        listed(computers.mapIndexed { place, computer -> if (place == 0) first(computer) else inside(computer) })

    private fun paired(computer: ComputerName) = PairedName(computer.name, computer.mark)
    private fun inside(computer: ComputerName?) = computer?.let(::paired).calledComputer()
    private fun first(computer: ComputerName?) = computer?.let(::paired).calledComputer()

    /**
     * A computer as another one has named it. Null when it has no name.
     *
     * @param isAsked the person is about to press on something because of these words. The name of a computer that isn't paired is only
     *   somebody's word, and one that somebody has taken over could call itself "studio". So its id stands beside it. The rows of the page
     *   leave it out: nothing is decided by them.
     */
    private fun known(computer: WhichComputer, isAsked: Boolean = false): Filling.Name? {
        computer.paired?.let { return paired(it).calledComputer() }
        val name = nameOf(computer.name) ?: return null
        return idOf(computer, isAsked)?.let { Filling.Name(name.text, it.text) } ?: name
    }

    private fun idOf(computer: WhichComputer, isAsked: Boolean) = if (isAsked) nameOf(computer.shortId) else null

    /** The sentence about it: with its name, or one of the two that say "another computer". */
    private fun on(computer: WhichComputer, isAsked: Boolean, named: Int, unknown: Int, unknownWithId: Int): Sentence =
        known(computer, isAsked)?.let { say(named, it) } ?: idOf(computer, isAsked)?.let { say(unknownWithId, it) } ?: say(unknown)

    /** Only for a place where it stands alone, such as before a colon. */
    private fun first(computer: WhichComputer, isAsked: Boolean = false): Filling = known(computer, isAsked)
        ?: idOf(computer, isAsked)?.let { words(R.string.computer_marked, words(R.string.another_computer_title), it) }
        ?: words(R.string.another_computer_title)
}
