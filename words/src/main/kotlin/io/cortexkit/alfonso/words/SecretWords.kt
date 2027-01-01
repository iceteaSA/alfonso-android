package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.WaitingOn
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.secrets.AddressTrouble
import io.cortexkit.alfonso.bridge.secrets.At
import io.cortexkit.alfonso.bridge.secrets.Broken
import io.cortexkit.alfonso.bridge.secrets.Card
import io.cortexkit.alfonso.bridge.secrets.CardKey
import io.cortexkit.alfonso.bridge.secrets.ChoiceState
import io.cortexkit.alfonso.bridge.secrets.Delete
import io.cortexkit.alfonso.bridge.secrets.DeleteQuestion
import io.cortexkit.alfonso.bridge.secrets.Destination
import io.cortexkit.alfonso.bridge.secrets.Ended
import io.cortexkit.alfonso.bridge.secrets.Field
import io.cortexkit.alfonso.bridge.secrets.FormPage
import io.cortexkit.alfonso.bridge.secrets.Holder
import io.cortexkit.alfonso.bridge.secrets.HowFar
import io.cortexkit.alfonso.bridge.secrets.KeepChange
import io.cortexkit.alfonso.bridge.secrets.KeepChoice
import io.cortexkit.alfonso.bridge.secrets.KeepEnd
import io.cortexkit.alfonso.bridge.secrets.KeepOffer
import io.cortexkit.alfonso.bridge.secrets.KeepQuestion
import io.cortexkit.alfonso.bridge.secrets.Kept
import io.cortexkit.alfonso.bridge.secrets.Lasts
import io.cortexkit.alfonso.bridge.secrets.LinkTrouble
import io.cortexkit.alfonso.bridge.secrets.ListTrouble
import io.cortexkit.alfonso.bridge.secrets.NameTrouble
import io.cortexkit.alfonso.bridge.secrets.NoChanges
import io.cortexkit.alfonso.bridge.secrets.NotTheSame
import io.cortexkit.alfonso.bridge.secrets.OnOther
import io.cortexkit.alfonso.bridge.secrets.Page
import io.cortexkit.alfonso.bridge.secrets.PathTrouble
import io.cortexkit.alfonso.bridge.secrets.Place
import io.cortexkit.alfonso.bridge.secrets.PlaceKind
import io.cortexkit.alfonso.bridge.secrets.PlaceTrouble
import io.cortexkit.alfonso.bridge.secrets.Program
import io.cortexkit.alfonso.bridge.secrets.ReportQuestion
import io.cortexkit.alfonso.bridge.secrets.ReportState
import io.cortexkit.alfonso.bridge.secrets.ReportedBy
import io.cortexkit.alfonso.bridge.secrets.ReportedComputer
import io.cortexkit.alfonso.bridge.secrets.ReportedRow
import io.cortexkit.alfonso.bridge.secrets.ReportedScope
import io.cortexkit.alfonso.bridge.secrets.RevokeQuestion
import io.cortexkit.alfonso.bridge.secrets.Row
import io.cortexkit.alfonso.bridge.secrets.RowState
import io.cortexkit.alfonso.bridge.secrets.Said
import io.cortexkit.alfonso.bridge.secrets.Saving
import io.cortexkit.alfonso.bridge.secrets.Says
import io.cortexkit.alfonso.bridge.secrets.SealedField
import io.cortexkit.alfonso.bridge.secrets.SecretKind
import io.cortexkit.alfonso.bridge.secrets.ServicePage
import io.cortexkit.alfonso.bridge.secrets.Shown
import io.cortexkit.alfonso.bridge.secrets.TextTrouble
import io.cortexkit.alfonso.bridge.secrets.Used
import io.cortexkit.alfonso.bridge.secrets.ValueTrouble
import io.cortexkit.alfonso.bridge.secrets.Why
import io.cortexkit.alfonso.bridge.ComputerName as PairedName
import io.cortexkit.alfonso.bridge.secrets.Line as SaysLine

/**
 * The words for the saved keys and logins that the Fonsos may use without ever seeing them.
 *
 * The name of a secret is the person's or a Fonso's own word. Inside of a sentence it stands between quotation marks, unless it's so plain that nobody can
 * take it for a word of the app, see [plainOrMarked].
 *
 * @property computer what a computer is called everywhere in the app. The rows name one without the mark that tells two with one name
 *   apart.
 * @property fonso what a Fonso is called. The rows have only its id, and the page has the names in `fonsos`.
 */
class SecretWords(private val computer: (ComputerKey) -> PairedName?, private val fonso: (FonsoId) -> String?) {
    // ---- Where the secrets are ----

    /** The first lines of the page: what secrets are, or why none can be shown. */
    fun kept(page: Page): Sentence = when (val kept = page.kept) {
        is Kept.At -> if (kept.everywhere) say(R.string.secrets_about) else say(R.string.secrets_about_one, called(kept.computer))
        is Kept.NoAgreement -> say(R.string.secrets_disagree)
        Kept.NotFound -> say(if (page.asking.isEmpty()) R.string.secrets_not_found else R.string.secrets_finding)
        Kept.Nowhere -> say(R.string.secrets_nowhere)
    }

    /** What one computer says about it, when they contradict each other. */
    fun says(line: SaysLine): Sentence {
        val who = called(line.computer)
        return when (val says = line.says) {
            Says.Itself -> say(R.string.secrets_says_itself, who)
            Says.Everywhere -> say(R.string.secrets_says_all, who)
            is Says.Other -> say(R.string.secrets_says_other, who, called(says.at))
            Says.Unpaired -> say(R.string.secrets_says_unpaired, who)
            Says.Somebody -> say(R.string.secrets_says_somebody, who)
            Says.CantTell -> say(R.string.secrets_says_cant_tell, who)
            Says.NoAnswer -> say(R.string.secrets_says_nothing, who)
        }
    }

    /** "Still asking studio…". Null when nobody is asked. */
    fun asking(page: Page): Sentence? = listed(page.asking.map(::called))?.let { say(R.string.secrets_asking, it) }

    /** "studio couldn't be asked just now." Null when all have answered. */
    fun silent(page: Page): Sentence? =
        listed(page.silent.mapIndexed { place, at -> if (place == 0) called(at) else called(at) })?.let { say(R.string.secrets_silent, it) }

    /** Why nothing can be changed from this phone. Null when something can. */
    fun noChanges(page: Page): Sentence? = page.noChanges?.let { noChanges(it, (page.kept as? Kept.At)?.computer) }

    private fun noChanges(why: NoChanges, at: At?): Sentence = when (why) {
        NoChanges.OtherKeys -> say(R.string.secrets_other_keys, named(at).calledComputer())
        NoChanges.NotAccepted -> say(R.string.secrets_not_accepted, named(at).calledComputer())
        NoChanges.KeyNotProven -> say(R.string.secrets_key_not_proven, named(at).calledComputer())
    }

    /** Why a "Delete" would come to nothing on this phone, in the words of the signed cards. */
    fun cantSign(why: NotHere, at: At): Sentence = named(at).let { OutsideApprovalWords.notHere(why, it, it) }

    // ---- The list ----

    /**
     * What stands in place of the list, or above an old one. Null when there's nothing to say. A trouble that is still there while the
     * list is read anew belongs to the last reading, so it isn't said again.
     */
    fun list(page: Page): Heading? {
        val at = (page.kept as? Kept.At)?.computer ?: return null
        val shown = page.list
        if (page.isReading) return if (shown == null) Heading(say(R.string.secrets_reading, called(at))) else null
        val why = when (val trouble = page.trouble) {
            null -> return if (shown == null) Heading(say(R.string.secrets_reading, called(at))) else null
            ListTrouble.NoAnswer -> say(R.string.secrets_no_answer, called(at))
            is ListTrouble.Refused -> why(trouble.why, at)
            ListTrouble.Unreadable -> say(R.string.secrets_unreadable_list, called(at))
        }
        return if (shown == null) Heading(why) else Heading(say(R.string.secrets_old), why)
    }

    /** That permissions are missing because the computer isn't up to date yet. Null when it is. */
    fun catchingUp(page: Page): Sentence? =
        if (page.list?.isCatchingUp == true) say(R.string.secrets_catching_up, named((page.kept as? Kept.At)?.computer).calledComputer()) else null

    /** What stands in place of the cards. Null when there are some. @param search the words that the list was searched for. */
    fun empty(page: Page, shown: Shown, search: String): Sentence? {
        if (shown.cards.isNotEmpty() || shown.sshKeys.isNotEmpty() || shown.elsewhere.isNotEmpty() || shown.reported.isNotEmpty()) return null
        if (shown.isEmpty) {
            val kept = page.kept as? Kept.At
            return if (kept == null || kept.everywhere) say(R.string.secrets_none) else say(R.string.secrets_none_on, called(kept.computer))
        }
        return quoted(search)?.let { say(R.string.secrets_no_match, it) }
    }

    /** How many rows can't be shown. Null when all are there. */
    fun unreadable(shown: Shown): Sentence? = if (shown.unreadable > 0) count(R.plurals.secrets_unreadable, shown.unreadable) else null

    // ---- One secret ----

    fun kind(kind: SecretKind): Sentence = when (kind) {
        SecretKind.Key -> say(R.string.secret_kind_key)
        SecretKind.Login -> say(R.string.secret_kind_login)
        SecretKind.Sudo -> say(R.string.secret_kind_sudo)
        SecretKind.Other -> say(R.string.secret_kind_other)
    }

    /** Where it's used, one line for each place, and then where in a request a key goes. */
    fun used(used: Used): List<Sentence> = when (used) {
        is Used.Key -> used.to.flatMap(::destination) + place(used.place)
        is Used.Login -> used.list.filter { quoted(it) != null }.map { say(R.string.secret_login_at, plainAddressOrMarked(it)) }
        is Used.Sudo -> used.list.filter { quoted(it) != null }.map { say(R.string.secret_for_sudo, plainOrMarked(it)) }
        Used.Unreadable -> listOf(say(R.string.secret_used_unknown))
    }

    private fun destination(destination: Destination): List<Sentence> {
        val address = nameOf(destination.address) ?: return listOf(say(R.string.secret_used_unknown))
        return listOfNotNull(
            quoted(destination.path)?.let { say(R.string.secret_used_under, address, plainAddressOrMarked(destination.path)) } ?: say(R.string.secret_used_everywhere, address),
            anyBelow(destination.anyBelow),
        )
    }

    /** What a `*` in front of an address covers. Null without one. */
    fun anyBelow(name: String?): Sentence? = nameOf(name)?.let { say(R.string.secret_any_below, it) }

    private fun place(place: Place?): Sentence = when (place) {
        null -> null
        Place.Bearer -> say(R.string.key_bearer)
        is Place.SignIn -> quoted(place.text)?.let { say(R.string.key_basic, plainOrMarked(place.text)) }
        is Place.Header -> quoted(place.text)?.let { say(R.string.key_header, plainOrMarked(place.text)) }
        is Place.Query -> quoted(place.text)?.let { say(R.string.key_query, plainOrMarked(place.text)) }
        is Place.Json -> quoted(place.text)?.let { say(R.string.key_json, plainAddressOrMarked(place.text)) }
    } ?: say(R.string.key_place_unknown)

    /** "Only on studio". Null for one that all computers share. */
    fun onlyOn(card: Card): Sentence? = card.onlyOn?.let { say(R.string.perm_only_on, called(it)) }

    fun reportedOn(computer: io.cortexkit.alfonso.bridge.MemberComputer): Sentence =
        nameOf(computer.name)?.let { say(R.string.approval_on, it) }
            ?: reportedComputerMark(computer)?.let { say(R.string.secret_reported_on_unknown_with_id, it) }
            ?: say(R.string.secret_reported_on_unknown)

    /**
     * What has to be said about a card besides: that its computer doesn't answer or isn't up to date, that it can't be used, or isn't on all
     * computers yet. The computer is the one whose list the card comes from, which needn't be the page's.
     */
    fun notes(card: Card, shown: Shown): List<Sentence> = buildList {
        val at = computer(card.key.vault)
        if (card.isSilent) add(say(R.string.bell_computer_silent, at.calledComputer()))
        // For the computer of the page it's said once, above all cards.
        if (card.isCatchingUp && !shown.isCatchingUp) add(say(R.string.secrets_catching_up, at.calledComputer()))
        when (card.broken) {
            null -> {}
            Broken.CantRead -> add(say(R.string.secret_cant_read, at.calledComputer()))
            Broken.AddressRefused -> add(say(R.string.secret_address_refused))
            Broken.OtherComputer -> add(say(R.string.secret_restored_elsewhere))
            is Broken.Because -> add(say(R.string.secret_cant_use, at.calledComputer()))
        }
        val behind: List<Filling> = card.waiting.filterIsInstance<WaitingOn.Computer>().map { called(it.at) }
        when {
            WaitingOn.NotPaired !in card.waiting -> listed(behind)?.let { add(say(R.string.secret_not_on_yet, it)) }
            behind.isEmpty() -> add(say(R.string.secret_not_on_yet_unpaired))
            // The computer without a name closes the list, so the others stand before it with commas.
            else -> add(say(R.string.secret_not_on_yet_and_unpaired, behind.reduce { all, next -> words(R.string.list_comma, all, next) }))
        }
    }

    /**
     * What stands in place of the permissions of a card. Null when there are some, and when nobody can say that there are none: some
     * can't be shown, or the computer is still catching up.
     */
    fun nobody(card: Card): Sentence? {
        val isSure = card.here.isEmpty() && card.others.isEmpty() && card.unreadable == 0L && !card.isCatchingUp
        return if (isSure) say(R.string.secret_nobody) else null
    }

    /** How many permissions can't be shown. Null when all are there. */
    fun unreadable(permissions: Long): Sentence? = if (permissions > 0) count(R.plurals.secret_permissions_unreadable, permissions) else null

    /**
     * The heading over the permissions on another computer, and that the secret there may be another one.
     *
     * @param card the card on which they stand. Null when only other computers have the secret, so that it's compared with none.
     */
    fun other(on: OnOther, page: Page, card: CardKey? = null): Heading = Heading(
        other(on),
        if (on.mayDiffer) say(R.string.secret_may_differ, (card?.let { computer(it.vault) } ?: named((page.kept as? Kept.At)?.computer)).calledComputer()) else null,
    )

    /** The one computer on which a secret of other computers is: "On studio". */
    fun only(on: OnOther): Sentence = on.computer?.let { say(R.string.approval_on, called(it)) } ?: other(on)

    private fun other(on: OnOther) = on.computer?.let { say(R.string.name_alone, called(it)) } ?: say(R.string.secret_unpaired_title)

    /** Who may use it: "Juniper and its workers". */
    fun holder(holder: Holder): Sentence = when (holder) {
        is Holder.Fonso -> holder.id?.let { id ->
            say(if (holder.workers) R.string.holder_with_workers else R.string.name_alone, calledFonso(fonso(id)))
        } ?: say(if (holder.workers) R.string.holder_with_workers_unknown else R.string.a_fonso_first)
        is Holder.Worker -> holder.of?.let(fonso)?.let(::nameOf)?.let { say(R.string.bell_worker, it) } ?: say(R.string.secret_a_worker)
        is Holder.Automation -> say(R.string.secret_flow_may, plainOrMarked(holder.id))
        Holder.Other -> say(R.string.secret_something)
    }

    /** "Until revoked · Last used 2 hours ago", or "Version 2 · GET only" for a flow. */
    fun details(row: Row, now: Long): Timed {
        val ends = row.endsAt?.let { ends(it, now, row.hasEnded) }
        val used = row.usedAt?.let { at ->
            Spans.passed(at, now, lastUsed) ?: Timed(say(R.string.secret_last_used_now), plus(at, MINUTE))
        }
        val words = listOfNotNull(ends?.words, methods(row.methods), used?.words).fold(lasts(row.lasts, row.holder)) { all, next -> all.then(next) }
        return Timed(words, earliest(ends?.changesAt, used?.changesAt))
    }

    private fun lasts(lasts: Lasts, holder: Holder): Sentence = when (lasts) {
        Lasts.Once -> say(R.string.secret_once)
        Lasts.Hour -> say(R.string.secret_for_hour)
        Lasts.Day -> say(R.string.secret_for_day)
        Lasts.UntilRevoked -> say(R.string.secret_until_revoked)
        Lasts.Version -> (holder as? Holder.Automation)?.let { say(R.string.flow_version, number(it.version)) } ?: say(R.string.lasts_installed)
        Lasts.Other -> say(R.string.secret_lasts_other)
    }

    private fun ends(at: Long, now: Long, hasEnded: Boolean = false): Timed = Spans.left(at, now, endsIn)?.takeIf { !hasEnded } ?: say(R.string.secret_ended).always()

    private fun methods(methods: List<String>): Sentence? =
        methods.mapNotNull(::nameOf).reduceOrNull<Filling, Filling> { all, next -> words(R.string.list_comma, all, next) }?.let { say(R.string.secret_methods, it) }

    private val endsIn = SpanForms(R.plurals.secret_ends_in_minutes, R.plurals.secret_ends_in_hours, R.plurals.secret_ends_in_days)
    private val lastUsed = SpanForms(R.plurals.secret_last_used_minutes, R.plurals.secret_last_used_hours, R.plurals.secret_last_used_days)

    /** What a permission for a program lets it do. Null for all others. */
    fun program(program: Program?): Sentence? = when (program) {
        null -> null
        is Program.Sudo -> say(R.string.secret_runs_sudo, plainOrMarked(program.user))
        is Program.Ssh -> say(R.string.secret_logs_in, plainAddressOrMarked("${program.user}@${program.address}"))
    }

    fun canSignIn(used: Used?): Sentence = (used as? Used.Login)?.let { login ->
        listed(login.list.map(::plainAddressOrMarked))?.let { say(R.string.secret_can_sign_in_to, it) }
    } ?: say(R.string.secret_can_sign_in)

    /**
     * How a permission stands. Null when it simply counts here.
     *
     * @param on the group in which it stands. Null for a permission on the vault's own computer.
     */
    fun state(row: Row, on: OnOther?): Heading? {
        val name = if (on == null) computer(row.key.vault).calledComputer() else on.computer?.let(::called)
        return when (val state = row.state) {
            RowState.Active -> if (on == null) null else name?.let { say(R.string.secret_allowed_on, it) } ?: say(R.string.secret_allowed_on_unknown)
            RowState.NotYet -> if (on == null) say(R.string.secret_not_yet) else name?.let { say(R.string.secret_not_yet_on, it) } ?: say(R.string.secret_not_yet_on_unknown)
            RowState.NotConfirmed -> name?.let { say(R.string.secret_not_confirmed, it) } ?: say(R.string.secret_not_confirmed_unknown)
            RowState.Revoking -> say(R.string.perm_revoking)
            RowState.Removing -> if (on == null) say(R.string.perm_revoking) else name?.let { say(R.string.secret_removing_on, it) } ?: say(R.string.secret_removing_on_unknown)
            RowState.RemovalNotConfirmed -> name?.let { say(R.string.secret_removal_not_confirmed, it) } ?: say(R.string.secret_removal_not_confirmed_unknown)
            RowState.Removed -> name?.let { say(R.string.secret_revoked_on, it) } ?: say(R.string.perm_revoked)
            RowState.NotKnown -> say(R.string.perm_not_known)
            is RowState.NotRevoked -> return Heading(say(R.string.perm_not_revoked), why(state.why, computer(row.key.vault), null, waits = true))
            RowState.Other -> say(R.string.perm_state_other)
        }?.let { Heading(it) }
    }

    // ---- What other computers say that they allowed ----

    /** The heading over what one computer reports. */
    fun reportedBy(by: ReportedBy): Sentence = say(R.string.secret_reported_by, called(by.computer))

    /** Below it: who says so, and why the computer of the page can't know it. */
    fun reportedAbout(by: ReportedBy, page: Page): Sentence =
        say(R.string.secret_reported_about, called(by.computer), named((page.kept as? Kept.At)?.computer).calledComputer())

    fun revokesUnknown(): Sentence = say(R.string.secret_revokes_unknown)

    fun name(at: At): Sentence = say(R.string.name_alone, called(at))

    /** That this phone has no pairing with the computer that reports. Null when it has one. */
    fun notPaired(by: ReportedBy): Sentence? = if (by.computer.member.paired == null) say(R.string.secret_unpaired_title) else null

    /** "Sign-in · For an hour · Ends in 43 min", or "Version 2 · GET only". The same stands in the row and, when it's needed there, in the question. */
    fun details(scope: ReportedScope, holder: Holder, now: Long): Timed {
        val ends = scope.endsAt?.let { ends(it, now) }
        // Two versions of an automation are two permissions, however long each of them lasts.
        val version = (holder as? Holder.Automation)?.takeIf { scope.lasts != Lasts.Version }?.let { say(R.string.flow_version, number(it.version)) }
        val all = listOfNotNull(
            if (scope.signIn) say(R.string.sign_in_label) else null, program(scope.program), version, lasts(scope.lasts, holder), ends?.words, methods(scope.methods),
            nameOf(scope.install)?.let { say(R.string.name_alone, it) },
        )
        return Timed(all.reduce { before, next -> before.then(next) }, ends?.changesAt)
    }

    /** What is known of ending it. Null when nobody has asked for that. None of these says that it has ended, because nobody here can know it. */
    fun state(row: ReportedRow, by: ReportedComputer): Sentence? = when (row.state) {
        ReportState.Reported -> null
        ReportState.Asking -> say(R.string.perm_revoking)
        ReportState.Started -> say(R.string.secret_reported_revoking, called(by))
        ReportState.NotKnown -> say(R.string.perm_not_known)
    }

    fun title(question: ReportQuestion): Sentence = say(R.string.secret_revoke_ask, plainOrMarked(question.name))

    /** Whom the yes asks, and what stays as it is. */
    fun afterwards(question: ReportQuestion): List<Sentence> {
        val on = called(question.computer)
        val asks = when (val holder = question.holder) {
            is Holder.Fonso -> say(if (holder.workers) R.string.secret_reported_ask_with_workers else R.string.secret_reported_ask, on, calledFonso(holder.id?.let(fonso)))
            is Holder.Automation -> say(R.string.secret_reported_ask_flow, on, plainOrMarked(holder.id))
            // The core asks nothing about a holder that it can't name.
            is Holder.Worker, Holder.Other -> null
        }
        return listOfNotNull(asks, if (question.hasSameName) say(R.string.secret_reported_same_name, plainOrMarked(question.name), called(question.vault)) else null)
    }

    /** The mark of a paired computer is the one that it has everywhere in the app. Without one, the end of its fingerprint tells it from another. */
    private fun called(by: ReportedComputer): Filling {
        val paired = by.member.paired?.let(computer)
        return calledComputerName(paired?.name ?: by.member.name, paired?.mark ?: by.mark)
    }

    /** What stands on the button for deleting, or in its place. */
    fun delete(card: Card): Sentence = when (card.delete) {
        Delete.Offered, is Delete.NotNow -> say(R.string.secret_delete, plainOrMarked(card.key.name))
        Delete.Checking -> say(R.string.secret_delete_checking)
        Delete.Deleting -> say(R.string.sign_in_deleting)
        Delete.NotKnown -> say(R.string.secret_delete_not_known)
    }

    /**
     * Why a card can't be deleted, or kept on one computer, at this moment.
     *
     * TODO: `Delete.NotNow` and `Keeping.works` say why. Until they have their own sentences, the other cards tell the most frequent reason.
     */
    fun notNow(card: Card, shown: Shown): Sentence = when {
        shown.cards.any { it.key != card.key && it.delete == Delete.Deleting } -> say(R.string.secret_delete_other)
        else -> say(R.string.secret_not_now)
    }

    /** What a card offers about where the secret is kept, or why it can't. Null when there's nothing. */
    fun keep(offer: KeepOffer): Sentence? = when (offer) {
        KeepOffer.Nothing -> null
        KeepOffer.ChooseVersionFirst -> say(R.string.secret_why_versions)
        KeepOffer.Choose -> say(R.string.secret_keep)
        is KeepOffer.KeepOn -> keepOnlyOn(offer.at)
        KeepOffer.Share -> say(R.string.sign_in_share_again)
    }

    private fun keepOnlyOn(at: At): Sentence = say(R.string.sign_in_keep_here, called(at))

    /** What becomes of keeping a secret on one computer, or of sharing it again. */
    fun change(change: KeepChange, card: Card): Sentence = when (val howFar = change.howFar) {
        HowFar.Checking -> say(R.string.folders_checking)
        is HowFar.UnderWay -> say(if (howFar.waitsForPerson) R.string.approval_verifying else R.string.sign_in_saving)
        HowFar.Done -> say(R.string.sign_in_saved)
        HowFar.NotHeardHere -> say(R.string.secret_kept_not_heard, called(change.computer), computer(card.key.vault).calledComputer())
        HowFar.NotKnown -> say(R.string.sign_in_unconfirmed)
    }

    /** What the page says once about something that has ended. */
    fun said(said: Said): Sentence {
        val secret = plainOrMarked(said.name)
        val on = PairedName(said.computer, null)
        fun because(why: Why) = Filling.Words(why(why, on, null, waits = true))
        return when (val what = said.what) {
            Ended.Deleted -> say(R.string.secret_deleted, secret)
            Ended.NotDeletedChanged -> say(R.string.secret_not_deleted_changed, secret)
            is Ended.NotDeleted -> say(R.string.secret_not_deleted, on.calledComputer(), secret, because(what.why))
            Ended.NotDeletedNotVerified -> say(R.string.secret_not_verified)
            Ended.NotDeletedNotSigned -> say(R.string.secret_not_signed)
            Ended.NotConfirmedStillThere -> say(R.string.secret_still_there, on.calledComputer(), secret)
            Ended.NotKnown -> say(R.string.secret_not_known, secret)
            Ended.RevokedBefore -> say(R.string.secret_revoked_before, secret)
            Ended.RevocationNotStarted -> say(R.string.secret_reported_not_started)
            Ended.NotSaved -> say(R.string.secret_not_saved, secret)
            Ended.DeletedSince -> say(R.string.secret_deleted_since, secret)
            is Ended.SavingRefused -> say(R.string.secret_saving_refused, secret, on.calledComputer(), because(what.why))
            is Ended.LeftUnclear -> what.sentence.applicationSentence()
            is Ended.KeptOnOne -> kept(what.end, said.name, on)
            is Ended.SharedAgain -> kept(what.end, said.name, on)
        }
    }

    /** How it has ended to keep a secret on one computer, or to share it with all of them again. */
    private fun kept(end: KeepEnd, name: String, on: PairedName): Sentence = when (end) {
        KeepEnd.Done -> say(R.string.sign_in_saved)
        KeepEnd.NotConfirmedStillAsBefore -> say(R.string.sign_in_not_happened, on.calledComputer())
        KeepEnd.RowChanged -> say(R.string.sign_in_why_changed, plainOrMarked(name))
        is KeepEnd.NotTheSame -> notTheSame(end.notTheSame, name, on)
        KeepEnd.Gone -> say(R.string.sign_in_why_gone)
        is KeepEnd.NotDone -> why(end.why, on, null, waits = true)
        KeepEnd.NotKnown -> say(R.string.sign_in_unconfirmed)
    }

    private fun notTheSame(what: NotTheSame, name: String, on: PairedName?): Sentence = when (what) {
        NotTheSame.Gone -> say(R.string.sign_in_why_gone)
        NotTheSame.Another -> say(R.string.sign_in_why_changed, plainOrMarked(name))
        NotTheSame.OnlyThereAlready -> say(R.string.perm_only_on, on.calledComputer())
        NotTheSame.ChooseVersionFirst -> say(R.string.secret_why_versions)
        NotTheSame.CantBeRead -> say(R.string.secret_cant_read, on.calledComputer())
    }


    // ---- The two questions ----

    fun title(question: RevokeQuestion): Sentence = say(R.string.secret_revoke_ask, plainOrMarked(question.name))

    /** What it leads to, one sentence for each thing. The yes is "Revoke". */
    fun afterwards(question: RevokeQuestion): List<Sentence> {
        val on = question.computer?.let(::called)
        val holder = when (val holder = question.holder) {
            is Holder.Fonso -> holder.id?.let { id ->
                say(if (holder.workers) R.string.perm_ask_must_ask_with_workers else R.string.perm_ask_must_ask, calledFonso(fonso(id)))
            } ?: say(if (holder.workers) R.string.perm_ask_must_ask_with_workers_unknown else R.string.perm_ask_must_ask_unknown)
            is Holder.Worker -> holder.of?.let(fonso)?.let(::nameOf)?.let { say(R.string.perm_ask_must_ask_worker, it) } ?: say(R.string.perm_ask_must_ask_worker_unknown)
            Holder.Other -> say(R.string.perm_ask_must_ask_something)
            is Holder.Automation -> null
        }
        return listOfNotNull(
            holder,
            on?.let { say(R.string.secret_revoke_on, it) } ?: say(R.string.secret_revoke_on_unknown),
            if (question.isHere) null else on?.let { say(R.string.secret_revoke_on_other, it) } ?: say(R.string.secret_revoke_on_other_unknown),
            if (question.versions > 1) count(R.plurals.secret_revoke_versions, question.versions) else null,
        )
    }

    /** The question before a secret is deleted. The yes is [yes]. */
    fun question(question: DeleteQuestion): Heading {
        val name = plainOrMarked(question.name)
        val other = question.ofAnother
        return when {
            other != null -> deleteElsewhere(name, other)
            question.everywhere != null -> Heading(say(R.string.secret_delete_ask_all, name), say(R.string.secret_delete_text_all))
            else -> Heading(say(R.string.secret_delete_ask, name), say(R.string.secret_delete_text, called(question.computer)))
        }
    }

    private fun deleteElsewhere(password: Filling, computer: io.cortexkit.alfonso.bridge.MemberComputer): Heading {
        val name = nameOf(computer.name)
        val mark = reportedComputerMark(computer)
        if (name != null || computer.paired != null) {
            val called = name ?: calledComputerName(null, mark?.text)
            return Heading(say(R.string.secret_delete_elsewhere_ask, password, called), say(R.string.secret_delete_elsewhere_text, called))
        }
        return if (mark == null) Heading(
            say(R.string.secret_delete_elsewhere_ask_unknown, password), say(R.string.secret_delete_elsewhere_text_unknown),
        ) else Heading(
            say(R.string.secret_delete_elsewhere_ask_unknown_with_id, password, mark), say(R.string.secret_delete_elsewhere_text_unknown_with_id, mark),
        )
    }

    fun question(question: KeepQuestion): Heading = Heading(say(R.string.secret_keep_ask, plainOrMarked(question.name)), say(R.string.secret_keep_text))

    /** The button of that sheet, once a computer is picked: "Keep only on studio". */
    fun yes(choice: KeepChoice): Sentence = keepOnlyOn(choice.computer)

    fun name(choice: KeepChoice): Sentence = say(R.string.name_alone, called(choice.computer))

    /** Why a computer can't keep the secret, or can't yet. Null when nothing stands against it. */
    fun state(choice: KeepChoice, question: KeepQuestion): Sentence? {
        val at = named(choice.computer)
        return when (val state = choice.state) {
            ChoiceState.Free, ChoiceState.Ready -> null
            ChoiceState.NotConnected -> say(R.string.secret_keep_not_connected)
            ChoiceState.NotKnownYet -> say(R.string.perm_note_not_yet, at.calledComputer())
            is ChoiceState.NoChanges -> noChanges(state.noChanges, choice.computer)
            ChoiceState.Checking -> say(R.string.folders_checking)
            is ChoiceState.NotTheSame ->
                // Nothing was sent yet, so nothing was refused either.
                if (state.notTheSame == NotTheSame.Another) say(R.string.secret_keep_another, at.calledComputer()) else notTheSame(state.notTheSame, question.name, at)
            is ChoiceState.NoList -> why(state.why, at, null, waits = true)
        }
    }

    /** "Delete". While Android asks, it says that it waits. */
    fun yes(question: DeleteQuestion): Sentence = say(if (question.isSigning) R.string.approval_verifying else R.string.secret_delete_yes)

    // ---- Adding one ----

    /** The five places in a request, as one chooses them. */
    fun place(place: PlaceKind): Sentence = when (place) {
        PlaceKind.Bearer -> say(R.string.secret_place_bearer)
        PlaceKind.SignIn -> say(R.string.secret_place_sign_in)
        PlaceKind.Header -> say(R.string.secret_place_header)
        PlaceKind.Query -> say(R.string.secret_place_query)
        PlaceKind.Json -> say(R.string.secret_place_json)
    }

    // The examples in empty fields are no words of a sentence, so nobody translates them.

    fun nameExample(): Sentence = say(R.string.secret_name_example, Filling.Plain("github"))
    fun hostExample(): Sentence = say(R.string.secret_host_example, Filling.Plain("api.example.com"), Filling.Plain("*.example.com"))
    fun pathExample(): Sentence = say(R.string.secret_path_example, Filling.Plain("/v1"))
    fun siteExample(): Line = Line.Own("https://example.com")

    /** In the form in which a website stands on the page of its key. */
    fun websiteExample(isLogin: Boolean): Line = Line.Own(if (isLogin) "example.com" else "api.example.com")
    fun linkHint(): Sentence = say(R.string.secret_link_hint, Filling.Plain("otpauth://totp/"))

    /** The example in the field for the name of a place. Null for the one that has none. */
    fun placeExample(place: PlaceKind): Sentence? = when (place) {
        PlaceKind.Bearer -> null
        PlaceKind.SignIn -> say(R.string.secret_place_user_example, Filling.Plain("git"))
        PlaceKind.Header -> say(R.string.secret_place_header_example, Filling.Plain("X-Api-Key"))
        PlaceKind.Query -> say(R.string.secret_place_query_example, Filling.Plain("api_key"))
        PlaceKind.Json -> say(R.string.secret_place_json_example, Filling.Plain("/auth/token"))
    }

    /** What a sealed field is for. A field of a service has the word that its computer uses. */
    fun field(field: SealedField): Line = when (field.field) {
        Field.Key -> say(R.string.secret_key)
        Field.User -> say(R.string.secret_username)
        Field.Password, Field.Sudo -> say(R.string.secret_password)
        Field.Link -> say(R.string.secret_link)
        is Field.Part -> null
    }?.let(Line::Ours) ?: quoted(field.label)?.let { Line.Own(it.text) } ?: Line.Ours(say(R.string.secret_key))

    /** Below a sealed field: that nobody else can read it. */
    fun sealed(form: FormPage, page: Page?): Sentence =
        if ((page?.kept as? Kept.At)?.everywhere == true) say(R.string.secret_sealed) else sealed(form.computer)

    /** The same for the key of a service, which only one computer gets. */
    fun sealed(on: At): Sentence = say(R.string.secret_sealed_one, called(on))

    /** Below the fields for a login: that it counts for nothing else. */
    fun sites(form: FormPage): Sentence = say(if (form.sites.size > 1) R.string.secret_sites_many else R.string.secret_sites_one)

    /** Over the field for the password of `sudo`. */
    fun sudo(form: FormPage): Sentence = say(R.string.secret_sudo_title, called(form.computer))

    /** Below a number as an address. Null when there's none. */
    fun certificate(form: FormPage): Sentence? =
        if (form.needsCertificate) say(R.string.secret_certificate, called(form.computer)) else null

    /** Why nothing can be saved yet. */
    fun cantSave(form: FormPage): Sentence = cantSave(
        listOfNotNull(form.name.trouble, form.placeName.trouble) + form.addresses.flatMap { listOfNotNull(it.address.trouble, it.path.trouble) } +
            form.sites.mapNotNull { it.trouble },
        form.sealed,
    )

    fun cantSave(page: ServicePage): Sentence = cantSave(emptyList(), page.sealed)

    private fun cantSave(troubles: List<TextTrouble>, sealed: List<SealedField>): Sentence =
        say(if (troubles.isEmpty() && sealed.all { it.trouble == null }) R.string.secret_not_all else R.string.secret_not_right)

    /** What is wrong with a text field. */
    fun trouble(trouble: TextTrouble, form: FormPage): Sentence = when (trouble) {
        is TextTrouble.Name -> when (val why = trouble.nameTrouble) {
            NameTrouble.Form -> say(R.string.secret_trouble_name)
            is NameTrouble.TooLong -> say(R.string.secret_trouble_name_long, number(why.most))
            NameTrouble.Taken -> say(R.string.secret_trouble_name_taken, plainOrMarked(form.name.text))
        }
        is TextTrouble.Address -> address(trouble.addressTrouble, form)
        is TextTrouble.Path -> when (trouble.pathTrouble) {
            PathTrouble.Space -> say(R.string.secret_trouble_path_space)
            PathTrouble.Question -> say(R.string.secret_trouble_path_question)
            PathTrouble.Form -> say(R.string.secret_trouble_path)
            PathTrouble.TooLong -> say(R.string.secret_trouble_path_long)
        }
        is TextTrouble.Place -> place(trouble.placeTrouble, form.place)
    }

    private fun address(trouble: AddressTrouble, form: FormPage): Sentence = when (trouble) {
        AddressTrouble.Space -> say(R.string.secret_trouble_space)
        AddressTrouble.NotSecure -> say(if (form.kind == SecretKind.Login) R.string.secret_trouble_http_login else R.string.secret_trouble_http, Filling.Quoted("http://"))
        AddressTrouble.OtherScheme -> say(R.string.secret_trouble_scheme, Filling.Quoted("https://"))
        AddressTrouble.UserName -> say(R.string.secret_trouble_user)
        AddressTrouble.Question -> say(R.string.secret_trouble_question)
        AddressTrouble.Fragment -> say(R.string.secret_trouble_fragment)
        AddressTrouble.NotAName -> say(R.string.secret_trouble_host, Filling.Name("api.example.com"))
        AddressTrouble.TooLong -> say(R.string.secret_trouble_host_long)
        AddressTrouble.Star -> say(if (form.kind == SecretKind.Login) R.string.secret_trouble_star_login else R.string.secret_trouble_star)
        AddressTrouble.PublicDomain -> say(R.string.secret_trouble_public)
        AddressTrouble.Port -> say(R.string.secret_trouble_port)
        AddressTrouble.NoPortHere -> say(R.string.secret_trouble_no_port)
        AddressTrouble.NoPortsYet -> say(R.string.secret_trouble_no_ports_yet, called(form.computer))
        AddressTrouble.UseTheName -> say(R.string.secret_trouble_use_name)
        AddressTrouble.NumberForm -> say(R.string.secret_trouble_number)
        AddressTrouble.NumberRefused -> say(R.string.secret_trouble_number_refused)
        AddressTrouble.Twice -> say(R.string.secret_trouble_twice)
    }

    private fun place(trouble: PlaceTrouble, place: PlaceKind): Sentence = when (trouble) {
        PlaceTrouble.Forbidden -> say(R.string.secret_trouble_header_forbidden)
        PlaceTrouble.Form -> say(
            when (place) {
                PlaceKind.SignIn -> R.string.secret_trouble_user_form
                PlaceKind.Header, PlaceKind.Bearer -> R.string.secret_trouble_header
                PlaceKind.Query -> R.string.secret_trouble_query
                PlaceKind.Json -> R.string.secret_trouble_json
            },
        )
        is PlaceTrouble.TooLong -> say(
            when (place) {
                PlaceKind.SignIn -> R.string.secret_trouble_user_long
                PlaceKind.Header, PlaceKind.Bearer -> R.string.secret_trouble_header_long
                PlaceKind.Query -> R.string.secret_trouble_query_long
                PlaceKind.Json -> R.string.secret_trouble_json_long
            },
            number(trouble.most),
        )
    }

    /** What is wrong with what stands in a sealed field. */
    fun trouble(trouble: ValueTrouble): Sentence = when (trouble) {
        is ValueTrouble.TooShort -> say(R.string.secret_trouble_short, number(trouble.least))
        is ValueTrouble.TooLong -> say(R.string.secret_trouble_long, number(trouble.most))
        ValueTrouble.Placeholder -> say(R.string.secret_trouble_placeholder)
        ValueTrouble.CantBeSent -> say(R.string.secret_trouble_cant_send)
        ValueTrouble.NotText -> say(R.string.secret_trouble_not_text)
        is ValueTrouble.Link -> when (trouble.linkTrouble) {
            LinkTrouble.NotALink -> say(R.string.secret_link_not_a_link)
            LinkTrouble.NotByTime -> say(R.string.secret_link_not_by_time)
            LinkTrouble.Twice -> say(R.string.secret_link_twice)
            LinkTrouble.UnknownSetting -> say(R.string.secret_link_unknown)
            LinkTrouble.Seed -> say(R.string.secret_link_seed)
            LinkTrouble.Algorithm -> say(R.string.secret_link_algorithm)
            LinkTrouble.Digits -> say(R.string.secret_link_digits)
            LinkTrouble.Period -> say(R.string.secret_link_period)
        }
    }

    /**
     * How far a saving is. Null while nothing has gone wrong and the person can write. Below [Saving.Waits] stand "Try again" and "Start
     * over", and what the two mean. A vault whose sharing is switched off says its own sentence instead, without offering another try.
     */
    fun saving(saving: Saving, at: At, kind: SecretKind?): Heading? = when (saving) {
        // The vault has refused it, or it never left. What was typed is gone then.
        is Saving.Editing -> saving.why?.let { why ->
            Heading(why(why, at, kind), if (why == Why.NotWritten || why == Why.DeletedSince) null else say(if (kind.isNoKey) R.string.secret_cleared_no_key else R.string.secret_cleared))
        }
        Saving.Under -> Heading(say(R.string.secret_saving_on, called(at)))
        is Saving.Waits -> Heading(
            if (saving.why == Why.NoAnswer) say(R.string.secret_why_no_answer_again, called(at)) else why(saving.why, at, kind, waits = true),
            if (saving.why is Why.SyncDisabled) null else say(if (kind.isNoKey) R.string.secret_try_again_text_no_key else R.string.secret_try_again_text),
        )
    }

    // ---- The key that a flow waits for ----

    /** The heading of the sheet, and below it what is being asked or why it can't be shown. */
    fun service(page: ServicePage): Heading {
        val name = nameOf(page.about?.name)
        val title = if (name == null) say(R.string.flow_key_needed) else say(R.string.secret_service_title, name)
        val text = when {
            page.isSaved -> say(R.string.secret_service_saved, called(page.computer))
            page.about != null -> null
            else -> page.trouble?.let { why(it, page.computer) } ?: say(R.string.secret_service_asking, called(page.computer))
        }
        return Heading(title, text)
    }

    // ---- Why something came to nothing ----

    private fun why(why: Why, at: At?, kind: SecretKind? = null, waits: Boolean = false): Sentence = why(why, named(at), kind, waits)

    /** @param waits whether the same can go again, so that nothing has to be typed anew. */
    private fun why(why: Why, on: PairedName?, kind: SecretKind?, waits: Boolean): Sentence = when (why) {
        Why.NoAnswer -> say(R.string.secret_why_no_answer, on.calledComputer())
        Why.NotReached -> say(R.string.secret_why_not_reached, on.calledComputer())
        Why.NotNow -> say(R.string.code_store)
        Why.NotReady -> say(R.string.code_setup)
        is Why.NoChanges -> when (why.noChanges) {
            NoChanges.OtherKeys -> say(R.string.secrets_other_keys, on.calledComputer())
            NoChanges.NotAccepted -> say(R.string.secrets_not_accepted, on.calledComputer())
            NoChanges.KeyNotProven -> say(R.string.secrets_key_not_proven, on.calledComputer())
        }
        Why.NotRegistered -> say(R.string.code_no_keys)
        Why.KeptElsewhere -> say(R.string.code_home_elsewhere)
        Why.NameTaken -> say(R.string.secret_why_name_taken)
        Why.Declined -> say(R.string.sign_in_why_declined)
        Why.NotAnswered -> say(R.string.sign_in_why_timed_out)
        Why.SyncOff -> say(R.string.sign_in_why_sync, on.calledComputer())
        is Why.SyncDisabled -> reported(why.message) ?: say(R.string.sign_in_why_other)
        Why.ComputerTooOld -> say(R.string.programs_too_old, on.calledComputer())
        Why.NeverShared -> say(R.string.sign_in_why_other)
        Why.PhoneNotListed -> say(R.string.sign_in_why_not_listed, on.calledComputer())
        is Why.Unusable -> why.valueTrouble?.let(::trouble) ?: say(R.string.secret_why_unusable)
        Why.NoSeveral -> say(if (kind == SecretKind.Login) R.string.secret_why_no_several_sites else R.string.secret_why_no_several)
        Why.NoSignIn -> say(R.string.secret_why_no_tokens, on.calledComputer())
        Why.NoSudo -> say(R.string.code_no_programs, on.calledComputer())
        Why.Refused -> say(if (kind == SecretKind.Key) R.string.secret_why_refused_key else R.string.secret_why_refused)
        Why.TooLong -> say(R.string.secret_why_too_long)
        Why.SealNotOpened -> say(R.string.secret_why_seal, on.calledComputer())
        Why.DeletedSince -> say(R.string.secret_why_deleted_since)
        Why.NoKeyToSeal -> say(if (kind.isNoKey) R.string.secret_why_no_key_to_lock else R.string.secret_why_no_key, on.calledComputer())
        Why.NotWritten -> say(
            when {
                waits -> R.string.secret_why_storage
                kind.isNoKey -> R.string.secret_why_storage_again_no_key
                else -> R.string.secret_why_storage_again
            },
        )
        Why.DifferentVersions -> say(R.string.secret_why_versions)
        Why.AlreadyConnected -> say(R.string.secret_why_connected)
        Why.KeyExists -> say(R.string.secret_why_key_exists, on.calledComputer())
        Why.NoSuchService -> say(R.string.secret_why_no_service, on.calledComputer())
        is Why.Other -> say(R.string.code_other)
    }

    /** A login and a password for `sudo` are typed somewhere by the computer, and nobody would call them a key. */
    private val SecretKind?.isNoKey get() = this == SecretKind.Login || this == SecretKind.Sudo

    private fun named(at: At?): PairedName? = at?.let { computer(it.key) ?: PairedName(it.name, null) }
    private fun called(at: At): Filling = named(at).calledComputer()
}
