package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.signins.AccessPage
import io.cortexkit.alfonso.bridge.signins.Action
import io.cortexkit.alfonso.bridge.signins.Allowance
import io.cortexkit.alfonso.bridge.signins.ChangeKind
import io.cortexkit.alfonso.bridge.signins.ChangeState
import io.cortexkit.alfonso.bridge.signins.Changing
import io.cortexkit.alfonso.bridge.signins.ComputerName
import io.cortexkit.alfonso.bridge.signins.ConditionReason
import io.cortexkit.alfonso.bridge.signins.Cost
import io.cortexkit.alfonso.bridge.signins.CostChoice
import io.cortexkit.alfonso.bridge.signins.Details
import io.cortexkit.alfonso.bridge.signins.Fix
import io.cortexkit.alfonso.bridge.signins.GroupKind
import io.cortexkit.alfonso.bridge.signins.Home
import io.cortexkit.alfonso.bridge.signins.HomeCheck
import io.cortexkit.alfonso.bridge.signins.Line
import io.cortexkit.alfonso.bridge.signins.NotDone
import io.cortexkit.alfonso.bridge.signins.Note
import io.cortexkit.alfonso.bridge.signins.Page
import io.cortexkit.alfonso.bridge.signins.Paid
import io.cortexkit.alfonso.bridge.signins.Plan
import io.cortexkit.alfonso.bridge.signins.PlanChoice
import io.cortexkit.alfonso.bridge.signins.Price
import io.cortexkit.alfonso.bridge.signins.Row
import io.cortexkit.alfonso.bridge.signins.Sheet
import io.cortexkit.alfonso.bridge.signins.SheetOver
import io.cortexkit.alfonso.bridge.signins.SheetShows
import io.cortexkit.alfonso.bridge.signins.Shows
import io.cortexkit.alfonso.bridge.signins.SignInPage
import io.cortexkit.alfonso.bridge.signins.Standing
import io.cortexkit.alfonso.bridge.signins.VersionChoice
import io.cortexkit.alfonso.bridge.signins.What
import java.math.BigDecimal
import io.cortexkit.alfonso.bridge.ComputerName as PairedName

/**
 * The words for the sign-ins and keys that the computers themselves use, such as a subscription or the key of a provider.
 *
 * Names of providers, plans and accounts stand on the page as they are.
 */
class SignInWords(private val clock: Clock) {
    // ---- The list ----

    fun group(kind: GroupKind): Sentence = when (kind) {
        GroupKind.AiModels -> say(R.string.sign_ins_models)
        GroupKind.Search -> say(R.string.sign_ins_searching)
        GroupKind.Cloud -> say(R.string.sign_ins_cloud)
        GroupKind.Communication -> say(R.string.sign_ins_communication)
        GroupKind.Other -> say(R.string.sign_ins_other)
    }

    /** What stands in place of the groups. Null when there are some. @param search the words that the list was searched for. */
    fun empty(page: Page, search: String, hasVaultHolds: Boolean = false): Sentence? = when {
        page.groups.isNotEmpty() -> null
        quoted(search) != null && !page.isReading -> say(R.string.sign_ins_no_match, quoted(search)!!)
        page.nothing -> say(R.string.sign_ins_none)
        page.isReading -> say(R.string.sign_ins_reading)
        hasVaultHolds && page.notes.isEmpty() -> null
        // The notes say which computers haven't told their list.
        else -> say(R.string.rooms_not_whole)
    }

    /** What isn't known about one computer. */
    fun note(note: Note, now: Long): Heading = when (note) {
        is Note.NotYetRead -> Heading(say(R.string.perm_note_not_yet, called(note.computerName)))
        is Note.Silent -> since(note.since, now, say(R.string.bell_computer_silent, called(note.computer)))
            ?: Heading(say(R.string.sign_ins_not_listed, called(note.computer)))
        is Note.CantRead -> say(R.string.sign_ins_unread, called(note.computer)).let { since(note.since, now, it) ?: Heading(it) }
        is Note.PhoneAccessOff -> Heading(say(R.string.here_no_phones, called(note.computerName)))
        is Note.NotOffered -> Heading(say(R.string.sign_ins_no_vault, called(note.computerName)))
        is Note.RowsUnreadable -> Heading(say(R.string.sign_ins_incomplete, called(note.computer)))
    }

    private fun since(at: Long?, now: Long, title: Sentence): Heading? =
        at?.let { clock.near(it, now) }?.let { Heading(title, say(R.string.sign_ins_from, Filling.Time(it.text)), it.changesAt) }

    /** "home-pc, studio · API key · added 11 Dec": where a row is, and what it is there. */
    fun line(row: Row, now: Long): Timed {
        val names: List<Filling> = row.lines.map { paired(it.computer).calledComputer() }
        val computers = names.reduceOrNull { all, next -> words(R.string.list_comma, all, next) } ?: return say(R.string.computers_none_name).always()
        // The computer that keeps a sign-in knows more about it than one that has only a copy.
        val what = (row.lines.firstOrNull { it.what !is What.Copy } ?: row.lines.firstOrNull())?.let { what(it.what, now) }
        return Timed(say(R.string.name_alone, computers).then(what?.words), what?.changesAt)
    }

    /** What it is: "API key · work · added 11 Dec", the account, or that it's a copy. Null for an account without a label. */
    fun what(what: What, now: Long): Timed? = when (what) {
        is What.Account -> label(what.label)?.always()
        is What.Other -> label(what.label)?.always()
        is What.Key -> {
            val key = say(R.string.sign_in_api_key).then(label(what.label))
            what.addedAt?.let { clock.date(it, now) }?.let { Timed(key.then(say(R.string.sign_in_added, Filling.Time(it.text))), it.changesAt) } ?: key.always()
        }
        is What.Copy -> (what.home.computer?.let { say(R.string.sign_in_copy, called(it)) } ?: say(R.string.sign_in_copy_unknown)).always()
    }

    private fun label(label: String?): Sentence? = nameOf(label)?.let { say(R.string.name_alone, it) }

    /** Null when it's the same on all computers. */
    fun onlyHere(line: Line): Sentence? = if (line.onlyHere) say(R.string.sign_in_only_on, called(line.computer)) else null

    /** "Needs a new sign-in · Sign in again on studio", in the list. Null when it works everywhere. */
    fun trouble(row: Row): Sentence? {
        val state = trouble(row.standing, row.names.firstOrNull()) ?: return null
        val broken = row.lines.filter { it.standing == row.standing && it.fix != null }
        val fix = broken.firstOrNull()?.fix ?: return state
        return state.then(listed(broken.filter { it.fix == fix }.map { called(it.computer) })?.let { say(fixed(fix), it) })
    }

    /** The same for one computer. */
    fun trouble(line: Line, name: String): Sentence? =
        trouble(line.standing, name)?.then(line.fix?.let { say(fixed(it), called(line.computer)) })

    private fun fixed(fix: Fix): Int = when (fix) {
        Fix.SignInAgain -> R.string.sign_in_again_on
        Fix.ReplaceKey -> R.string.sign_in_replace_on
    }

    private fun trouble(standing: Standing, name: String?): Sentence? = if (standing == Standing.Works) null else standing(standing, name)

    /** How it stands. In the pictures only a green point says that it works; the words are for somebody who listens. */
    fun standing(standing: Standing, name: String?): Sentence = when (standing) {
        is Standing.Moving -> moving(standing)
        Standing.Works -> say(R.string.sign_in_works)
        Standing.SignedOut -> say(R.string.sign_in_signed_out)
        is Standing.Condition -> when (standing.reason) {
            ConditionReason.Verification -> say(R.string.sign_in_confirm, called(standing.provider))
            ConditionReason.Ineligible -> say(R.string.sign_in_ineligible, called(standing.provider), called(name))
            ConditionReason.Other -> say(R.string.sign_in_problem)
        }
        Standing.Unknown -> say(R.string.sign_in_state_other)
        Standing.KeyRefused -> say(R.string.sign_in_refused)
        Standing.NeedsSignIn -> say(R.string.sign_in_needs)
        Standing.Damaged -> say(R.string.sign_in_damaged)
    }

    private fun called(name: String?): Filling = nameOf(name) ?: Filling.Name("…")

    private fun moving(standing: Standing.Moving): Sentence =
        nameOf(standing.to?.name)?.let { say(R.string.standing_moving, it) }
            ?: reportedComputerMark(standing.to)?.let { say(R.string.standing_moving_unknown_with_id, it) }
            ?: say(R.string.standing_moving_unknown)

    // ---- One sign-in or key on its computer ----

    /** "mila@example.com · on home-pc", below its name: what it is, and where. */
    fun whose(details: Details, on: ComputerName?, now: Long): Timed {
        val where = say(if (details.onlyHere) R.string.sign_in_only_on else R.string.check_on, paired(on).calledComputer())
        val what = (details.what as? What.Account)?.let { label(details.signedInAs)?.always() } ?: what(details.what, now)
        return Timed(what?.words?.then(where) ?: where, what?.changesAt)
    }

    /** What stands in place of the row. Null when it's there. */
    fun shows(page: SignInPage): Sentence? = when (page.shows) {
        is Shows.Row -> null
        Shows.Gone -> say(R.string.sign_in_gone)
        Shows.NotKnown -> say(if (page.isReading) R.string.sign_ins_reading else R.string.sign_in_not_known)
    }

    /** What its state means. Null when it works. */
    fun explained(details: Details): Sentence? = when (val standing = details.standing) {
        is Standing.Moving -> moving(standing)
        Standing.Works -> null
        Standing.SignedOut -> say(R.string.sign_in_signed_out_note)
        is Standing.Condition -> when (standing.reason) {
            ConditionReason.Verification -> say(R.string.sign_in_confirm_note, called(standing.provider))
            ConditionReason.Ineligible ->
                say(if (details.link == null) R.string.sign_in_ineligible_note else R.string.sign_in_ineligible_note_page, called(standing.provider))
            ConditionReason.Other -> say(R.string.sign_in_problem_note)
        }
        Standing.Unknown -> say(R.string.sign_in_other_note)
        Standing.KeyRefused -> say(R.string.sign_in_refused_note)
        Standing.NeedsSignIn -> say(R.string.sign_in_needs_note)
        Standing.Damaged -> say(R.string.sign_in_damaged_note)
    }

    /** What only the computer itself can do. Null when there's nothing. */
    fun fix(details: Details, on: ComputerName?): Sentence? = details.fix?.let { say(fixed(it), paired(on).calledComputer()) }

    /** The way to the provider's page. Null without one. */
    fun link(details: Details): Sentence? {
        if (details.link == null) return null
        val condition = details.standing as? Standing.Condition
        return if (condition == null || condition.reason == ConditionReason.Other) say(R.string.sign_in_open_page)
        else say(R.string.sign_in_open_provider, called(condition.provider))
    }

    /** "Max 20x, found by the vault". */
    fun plan(plan: Plan): Sentence {
        val name = nameOf(plan.name) ?: return say(R.string.sign_in_cost_unknown)
        return if (plan.byPerson) say(R.string.name_alone, name) else say(R.string.sign_in_plan_found, name)
    }

    /** "Covered by a plan · Default". Null for a copy, which has none. */
    fun cost(details: Details): Sentence? {
        val cost = details.cost ?: return null
        val value = when (cost.cost) {
            null -> return say(R.string.sign_in_cost_unknown)
            Paid.PerUse -> R.string.sign_in_per_use
            Paid.ByPlan -> R.string.sign_in_by_plan
        }
        return if (cost.byPerson) say(value) else say(R.string.sign_in_cost_default, words(value))
    }

    /** That the list of plans isn't trusted any more. Null when it is. */
    fun withdrawn(details: Details): Sentence? = if (details.pricesWithdrawn) say(R.string.sign_in_plans_withdrawn) else null

    /** That there are several keys under this name. Null when there's one. */
    fun versions(details: Details): Sentence? = if (details.versions > 0) count(R.plurals.sign_in_versions, details.versions) else null

    /** How many more may use it whose name nobody knows. */
    fun unnamed(details: Details): Sentence? =
        if (details.accessUnnamed > 0) count(R.plurals.sign_in_access_unnamed, details.accessUnnamed) else null

    /** That no phone can change anything there. Null when one can. */
    fun readOnly(details: Details, on: ComputerName?): Sentence? =
        if (details.readOnly) say(R.string.sign_in_read_only, paired(on).calledComputer()) else null

    /** That another computer keeps the key alone, or is about to. Null when none does. */
    fun keptOn(details: Details, on: ComputerName?): Sentence? = details.keptOn?.let {
        if (it.isDone) say(R.string.secret_kept_not_heard, called(it.computer), paired(on).calledComputer()) else say(R.string.pairing_waiting, called(it.computer))
    }

    /** What stands on a row of the card at the bottom. @param on the computer of the page. */
    fun action(action: Action, name: String, on: ComputerName?): Sentence = when (action) {
        is Action.ClearCondition -> say(if (action.confirmed) R.string.sign_in_confirmed_it else R.string.sign_in_try_it)
        Action.TurnBackOn -> say(R.string.sign_in_turn_on)
        Action.SignOut -> say(R.string.sign_in_sign_out)
        Action.Delete -> say(R.string.sign_in_delete, called(name))
        is Action.RemoveAccess -> say(R.string.perm_revoke)
        Action.KeepOnlyHere -> say(R.string.sign_in_keep_here, paired(on).calledComputer())
        Action.ShareAgain -> say(R.string.sign_in_share_again)
    }

    /** Beside "Kept on", for a copy. */
    fun keptOn(home: Home): Sentence = home.computer?.let { say(R.string.name_alone, called(it)) } ?: say(R.string.another_computer_title)

    fun check(check: HomeCheck): Sentence = when (check) {
        HomeCheck.Done -> say(R.string.sign_in_home_checked)
        HomeCheck.Problem -> say(R.string.sign_in_home_problem)
        HomeCheck.NotYet -> say(R.string.sign_in_home_not_yet)
    }

    /** Where a copy is changed. */
    fun changesOn(home: Home): Sentence =
        home.computer?.let { say(R.string.sign_in_changes_on, called(it)) } ?: say(R.string.sign_in_changes_elsewhere)

    /** The way to it. Null when that computer isn't paired with this phone. */
    fun open(home: Home): Sentence? = home.computer?.takeIf { home.place != null }?.let { say(R.string.sign_in_open_on, called(it)) }

    /** What stands in place of an access that isn't there. Null when it is. */
    fun access(page: AccessPage): Sentence? = when {
        page.access != null -> null
        page.isGone -> say(R.string.sign_in_access_gone)
        else -> say(R.string.sign_in_not_known)
    }

    /** What becomes of a change. @param name what the sign-in or key is called. */
    fun change(change: Changing, name: String, on: ComputerName?): Sentence = when (val state = change.state) {
        ChangeState.CheckingPrices -> say(R.string.sign_in_checking_prices)
        is ChangeState.UnderWay -> if (state.waitsForPerson) say(R.string.approval_verifying) else when (change.kind) {
            ChangeKind.SignOut -> say(R.string.sign_in_signing_out)
            ChangeKind.Delete -> say(R.string.sign_in_deleting)
            ChangeKind.TurnBackOn -> say(R.string.sign_in_turning_on)
            ChangeKind.SetPlan, ChangeKind.SetCost, ChangeKind.KeepVersion, ChangeKind.KeepOnlyHere, ChangeKind.ShareAgain -> say(R.string.sign_in_saving)
            ChangeKind.ClearCondition -> say(R.string.sign_in_trying)
            ChangeKind.RemoveAccess -> say(R.string.perm_revoking)
        }
        ChangeState.Done, ChangeState.Happened -> if (change.kind == ChangeKind.RemoveAccess) {
            on?.let { say(R.string.secret_revoked_on, called(it)) } ?: say(R.string.perm_revoked)
        } else say(R.string.sign_in_saved)
        ChangeState.NotKnown -> say(R.string.sign_in_unconfirmed)
        ChangeState.DidNotHappen -> say(R.string.sign_in_not_happened, paired(on).calledComputer())
        is ChangeState.NotDone -> notDone(state.notDone, name, paired(on))
    }

    private fun notDone(why: NotDone, name: String, on: PairedName?): Sentence = when (why) {
        NotDone.Declined -> say(R.string.sign_in_why_declined)
        NotDone.NotAnswered -> say(R.string.sign_in_why_timed_out)
        NotDone.RowChanged -> say(R.string.sign_in_why_changed, called(name))
        NotDone.Gone -> say(R.string.sign_in_why_gone)
        is NotDone.HomeElsewhere ->
            why.home.computer?.let { say(R.string.sign_in_why_elsewhere, called(it)) } ?: say(R.string.sign_in_why_elsewhere_unknown)
        NotDone.ChooseVersionFirst -> say(R.string.sign_in_why_conflict)
        NotDone.SyncNotReady -> say(R.string.sign_in_why_sync, on.calledComputer())
        is NotDone.SyncDisabled -> reported(why.message) ?: say(R.string.sign_in_why_other)
        NotDone.ComputerTooOld -> say(R.string.programs_too_old, on.calledComputer())
        NotDone.PairingNotRead -> say(R.string.sign_in_why_pairing, on.calledComputer())
        NotDone.PhoneNotListed -> say(R.string.sign_in_why_not_listed, on.calledComputer())
        NotDone.PhoneNotAccepted -> say(R.string.sign_in_why_not_accepted, on.calledComputer())
        NotDone.PhoneAccessOff -> say(R.string.here_no_phones, on.calledComputer())
        NotDone.NotAccepted -> say(R.string.sign_in_why_invalid)
        NotDone.StoreFailed -> say(R.string.sign_in_why_store)
        NotDone.SignInFirst -> say(R.string.sign_in_why_sign_in)
        NotDone.NotReached -> say(R.string.perm_ask_no_answer, on.calledComputer())
        NotDone.PricesChanged -> say(R.string.sign_in_why_prices_changed)
        NotDone.PricesNotChecked -> say(R.string.sign_in_why_prices)
        NotDone.PricesWithdrawn -> say(R.string.sign_in_plans_withdrawn)
        NotDone.NeverShared, is NotDone.Refused -> say(R.string.sign_in_why_other)
    }

    // ---- The sheets ----

    /** The heading of a sheet. Null for one that is over. */
    fun title(sheet: Sheet): Sentence? {
        val label = nameOf(sheet.label)
        val name = if (label == null) called(sheet.name) else words(R.string.parts, called(sheet.name), label)
        return when (sheet.shows) {
            is SheetShows.Plans -> say(R.string.sign_in_plan_title, name)
            is SheetShows.Cost -> say(R.string.sign_in_cost_title, name)
            is SheetShows.Versions -> say(R.string.sign_in_version_title, name)
            is SheetShows.Over -> null
        }
    }

    /** Why a sheet is over. Nothing was sent. */
    fun over(over: SheetOver): Sentence = when (over) {
        SheetOver.RowChanged -> say(R.string.perm_changed)
        SheetOver.Gone -> say(R.string.sign_in_gone)
        SheetOver.PricesChanged -> say(R.string.sign_in_why_prices_changed)
        SheetOver.PricesWithdrawn -> say(R.string.sign_in_plans_withdrawn)
    }

    /** Which plan the vault has found. Null when the person has set one. */
    fun found(plans: SheetShows.Plans): Sentence? = nameOf(plans.found)?.let { say(R.string.sign_in_vault_found, it) }

    /** What a plan is called. */
    fun plan(choice: PlanChoice): Sentence = say(R.string.name_alone, nameOf(choice.name) ?: called(choice.tier))

    /** Below it: "Anthropic, $20.00 a month". */
    fun price(choice: PlanChoice): Sentence? {
        val provider = nameOf(choice.provider)
        val price = choice.price?.let(::price)
        return when {
            provider == null -> price
            price == null -> say(R.string.name_alone, provider)
            else -> say(R.string.list_comma, provider, Filling.Words(price))
        }
    }

    private fun price(price: Price): Sentence? {
        val amount = amount(price.minorUnits, price.exponent, price.currency) ?: return null
        return when (price.period) {
            null -> amount
            "month" -> say(R.string.sign_in_price_month, Filling.Words(amount))
            "year" -> say(R.string.sign_in_price_year, Filling.Words(amount))
            else -> quoted(price.period)?.let { say(R.string.sign_in_price_other, Filling.Words(amount), it) } ?: amount
        }
    }

    fun badge(choice: PlanChoice): Sentence? = if (choice.found) say(R.string.sign_in_found_badge) else null

    fun title(choice: CostChoice): Sentence = when (choice.cost) {
        Cost.Default -> say(R.string.sign_in_default)
        Cost.PayPerUse -> say(R.string.sign_in_per_use)
        Cost.CoveredByPlan -> say(R.string.sign_in_by_plan)
    }

    fun text(choice: CostChoice): Sentence = when (choice.cost) {
        Cost.Default -> say(R.string.sign_in_default_text)
        Cost.PayPerUse -> say(R.string.sign_in_per_use_text)
        Cost.CoveredByPlan -> say(R.string.sign_in_by_plan_text)
    }

    /** What this choice takes away, one sentence for each thing. */
    fun costs(choice: CostChoice): List<Sentence> = listOfNotNull(
        choice.loses?.let(::loses),
        if (choice.leavesUnknown) say(R.string.sign_in_leaves_unknown) else null,
    )

    private fun loses(allowance: Allowance): Sentence? {
        val amount = allowance.amount.toBigDecimalOrNull()?.takeIf { it.scale() in 0..MOST_DIGITS && it.precision() <= MOST_DIGITS } ?: return null
        val isOne = amount.compareTo(BigDecimal.ONE) == 0
        fun of(one: Int, many: Int) = say(if (isOne) one else many, Filling.Amount(amount))
        return when (allowance.unit) {
            "usd" -> amount(amount.unscaledValue().toLong(), amount.scale().toLong(), "USD")?.let { say(R.string.sign_in_loses_dollars, Filling.Words(it)) }
            "token" -> of(R.string.sign_in_loses_token_one, R.string.sign_in_loses_token_many)
            "second" -> of(R.string.sign_in_loses_second_one, R.string.sign_in_loses_second_many)
            "character" -> of(R.string.sign_in_loses_character_one, R.string.sign_in_loses_character_many)
            "image" -> of(R.string.sign_in_loses_image_one, R.string.sign_in_loses_image_many)
            "request" -> of(R.string.sign_in_loses_request_one, R.string.sign_in_loses_request_many)
            "result" -> of(R.string.sign_in_loses_result_one, R.string.sign_in_loses_result_many)
            "video" -> of(R.string.sign_in_loses_video_one, R.string.sign_in_loses_video_many)
            "utf8_byte" -> of(R.string.sign_in_loses_utf8_one, R.string.sign_in_loses_utf8_many)
            "utf16_unit" -> of(R.string.sign_in_loses_utf16_one, R.string.sign_in_loses_utf16_many)
            else -> quoted(allowance.unit)?.let { say(R.string.sign_in_loses_other, Filling.Amount(amount), it) }
        }
    }

    /** Which computer has saved a version, and when. */
    fun version(version: VersionChoice, now: Long): Heading {
        val on = version.computer?.let { say(R.string.name_alone, called(it)) } ?: say(R.string.another_computer_title)
        val time = version.createdAt?.let { clock.exactly(it, now) } ?: return Heading(on)
        return Heading(on, say(R.string.sign_in_created, time.filling), time.changesAt)
    }

    fun inUse(version: VersionChoice): Sentence? = if (version.inUse) say(R.string.sign_in_in_use) else null

    private fun paired(computer: ComputerName?) = computer?.let { PairedName(it.name, it.mark) }
    private fun called(computer: ComputerName) = paired(computer).calledComputer()

    private companion object {
        /** More digits than that are no allowance, and would tear the line apart. */
        const val MOST_DIGITS = 18
    }
}
