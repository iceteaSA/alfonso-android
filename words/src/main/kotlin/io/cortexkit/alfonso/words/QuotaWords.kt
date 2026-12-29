package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.quotas.AccountPage
import io.cortexkit.alfonso.bridge.quotas.AccountRow
import io.cortexkit.alfonso.bridge.quotas.Age
import io.cortexkit.alfonso.bridge.quotas.Blocked
import io.cortexkit.alfonso.bridge.quotas.Button
import io.cortexkit.alfonso.bridge.quotas.Card
import io.cortexkit.alfonso.bridge.quotas.Charge
import io.cortexkit.alfonso.bridge.quotas.CreditPool
import io.cortexkit.alfonso.bridge.quotas.Funding
import io.cortexkit.alfonso.bridge.quotas.Limit
import io.cortexkit.alfonso.bridge.quotas.LimitName
import io.cortexkit.alfonso.bridge.quotas.PageState
import io.cortexkit.alfonso.bridge.quotas.Person
import io.cortexkit.alfonso.bridge.quotas.ProviderRefusal
import io.cortexkit.alfonso.bridge.quotas.ResetKind
import io.cortexkit.alfonso.bridge.quotas.ResetOutcome
import io.cortexkit.alfonso.bridge.quotas.ResetRow
import io.cortexkit.alfonso.bridge.quotas.ResetUse
import io.cortexkit.alfonso.bridge.quotas.SavedResets
import io.cortexkit.alfonso.bridge.quotas.Shows
import io.cortexkit.alfonso.bridge.quotas.Standing
import io.cortexkit.alfonso.bridge.quotas.Together
import io.cortexkit.alfonso.bridge.quotas.Tone
import io.cortexkit.alfonso.bridge.quotas.UnmeteredPool
import io.cortexkit.alfonso.bridge.quotas.WhyNoReading
import io.cortexkit.alfonso.bridge.quotas.WhyStale
import kotlin.math.roundToLong

/**
 * The words for the subscriptions and how much of them is left.
 *
 * **What nobody has reported is a dash or a sentence, and never a 0.** The names of accounts, plans and providers come finished from the
 * core and stand on the page as they are.
 *
 * @property computer what a computer is called. The pages name each by its key, and the page beside them has the names.
 */
class QuotaWords(private val computer: (ComputerKey) -> ComputerName?, private val clock: Clock) {
    /** What stands in place of the cards. Null when there are some. Beside [PageState.NotRead] stands "Try again". */
    fun state(state: PageState): Sentence? = when (state) {
        PageState.Loading -> say(R.string.quotas_reading)
        is PageState.NotOffered -> state.computers.singleOrNull()?.let { say(R.string.quotas_not_offered, computer(it).calledComputer()) }
            ?: say(R.string.quotas_not_offered_any)
        PageState.NotRead -> say(R.string.quotas_unread)
        PageState.Nothing -> say(R.string.quotas_none)
        PageState.Ready -> null
    }

    /** That the numbers are older ones. Null when they aren't. */
    fun old(refreshFailed: Boolean): Sentence? = if (refreshFailed) say(R.string.quotas_old) else null

    // ---- The strip and the cards ----

    /** Inside the ring of a provider: "63%". Null when there's only a picture of what [below] says. */
    fun ring(shows: Shows): Sentence? = when (shows) {
        is Shows.Limit -> wholePercent(shows.left)
        Shows.NoReading -> say(R.string.quota_no_number)
        Shows.QuotaUnknown, Shows.PayAsYouGo, Shows.Credit -> null
    }

    /** Below the name of a provider in the strip: "5-hour limit left". The number above it is what is left, and the one beside a [limit] what is used. */
    fun below(shows: Shows): Sentence = when (shows) {
        is Shows.Limit -> left(shows.name)
        Shows.QuotaUnknown -> say(R.string.quota_unknown)
        Shows.PayAsYouGo -> say(R.string.quota_pay_as_you_go)
        Shows.Credit -> say(R.string.quota_credit)
        Shows.NoReading -> say(R.string.quota_no_reading_short)
    }

    private fun left(name: LimitName): Sentence = when (name) {
        is LimitName.Named -> quoted(name.text)?.let { say(R.string.quota_named_left, it) } ?: say(R.string.quota_unnamed_left)
        is LimitName.Minutes -> count(R.plurals.quota_minutes_left, name.number)
        is LimitName.Hours -> count(R.plurals.quota_hours_left, name.number)
        is LimitName.Days -> count(R.plurals.quota_days_left, name.number)
        LimitName.Day -> say(R.string.quota_day_left)
        LimitName.Week -> say(R.string.quota_week_left)
        LimitName.Month -> say(R.string.quota_month_left)
        LimitName.Unnamed -> say(R.string.quota_unnamed_left)
    }

    /** What a limit is called: "5 hours", "Week", or the provider's own name for it. */
    fun limit(name: LimitName): Sentence = when (name) {
        is LimitName.Named -> nameOf(name.text)?.let { say(R.string.name_alone, it) } ?: say(R.string.quota_limit)
        is LimitName.Minutes -> count(R.plurals.quota_minutes, name.number)
        is LimitName.Hours -> count(R.plurals.quota_hours, name.number)
        LimitName.Day -> say(R.string.quota_day)
        is LimitName.Days -> count(R.plurals.quota_days, name.number)
        LimitName.Week -> say(R.string.quota_week)
        LimitName.Month -> say(R.string.quota_month)
        LimitName.Unnamed -> say(R.string.quota_limit)
    }

    /** "2 accounts", "2 keys", or "2 accounts · 1 key", because two keys can belong to one account. Null for a single one. */
    fun accounts(card: Card): Sentence? {
        if (card.accounts.size < 2) return null
        val accounts = if (card.known > 0) count(R.plurals.quota_accounts, card.known.toLong()) else null
        val keys = if (card.keys > 0) count(R.plurals.quota_keys, card.keys.toLong()) else null
        return if (accounts != null && keys != null) say(R.string.parts, Filling.Words(accounts), Filling.Words(keys)) else accounts ?: keys
    }

    /** "Week together". */
    fun together(together: Together): Sentence = when (val name = together.name) {
        is LimitName.Named -> nameOf(name.text)?.let { say(R.string.quota_together, it) } ?: say(R.string.quota_unnamed_together)
        is LimitName.Minutes -> count(R.plurals.quota_minutes_together, name.number)
        is LimitName.Hours -> count(R.plurals.quota_hours_together, name.number)
        is LimitName.Days -> count(R.plurals.quota_days_together, name.number)
        LimitName.Day -> say(R.string.quota_day_together)
        LimitName.Week -> say(R.string.quota_week_together)
        LimitName.Month -> say(R.string.quota_month_together)
        LimitName.Unnamed -> say(R.string.quota_unnamed_together)
    }

    /** Beside it: "0.9 of 2 left". It says none and all only when that is so. */
    fun left(together: Together): Sentence {
        val all = together.accounts.toDouble()
        val rounded = (together.left * 10).roundToLong() / 10.0
        val left = when {
            !together.left.isFinite() -> 0.0
            rounded == 0.0 && together.left > 0 -> 0.1
            rounded == all && together.left < all -> all - 0.1
            else -> rounded
        }
        return say(R.string.quota_of_left, Filling.Decimal(left), number(together.accounts))
    }

    /** Who it is, when several accounts have one name. Null when that is clear. */
    fun person(row: AccountRow): Sentence? = when (val person = row.person) {
        null -> null
        is Person.Known -> nameOf(person.text)?.let { say(R.string.quota_person, it) } ?: say(R.string.quota_person_unknown)
        Person.NotKnown -> say(R.string.quota_person_unknown)
    }

    /** "+2", on the small mark beside the plan. Null without a saved reset. */
    fun savedShort(row: AccountRow): Sentence? = if (row.savedResets > 0) say(R.string.quota_saved_short, number(row.savedResets)) else null

    /** The same for somebody who listens: "+2 resets". */
    fun savedSpoken(row: AccountRow): Sentence? = if (row.savedResets > 0) count(R.plurals.quota_saved, row.savedResets) else null

    /** That the numbers aren't of a moment ago, and why. Null when they are. */
    fun age(age: Age, now: Long, includesWhy: Boolean = true): Timed? = when (age) {
        Age.Fresh -> null
        is Age.Stale -> {
            val why = age.why?.takeIf { includesWhy }?.let(::why)
            age.readAt?.let { if (includesWhy) Ages.spelled(it, now) else Ages.full(it, now) }?.inside { say(R.string.quota_last_reading, it).then(why) }
                ?: say(R.string.quota_refresh_failing).then(why).always()
        }
        is Age.Old -> age.readAt?.let { Ages.spelled(it, now) }?.inside { say(R.string.quota_last_reading, it) } ?: say(R.string.quota_age_unknown).always()
        is Age.NoReading -> if (includesWhy) say(R.string.quota_no_reading_short).then(why(age.whyNoReading)).always()
            else say(R.string.quota_no_reading_row).always()
    }

    /** Null for a reason that this app doesn't know. That it fails is said without it. It always stands behind a point. */
    private fun why(why: WhyStale): Sentence? = when (why) {
        WhyStale.ProviderSilent -> say(R.string.quota_why_silent)
        WhyStale.SignInRefused -> say(R.string.quota_why_refused)
        WhyStale.ProviderLimits -> say(R.string.quota_why_limits)
        is WhyStale.Other -> null
    }

    private fun why(why: WhyNoReading): Sentence? = when (why) {
        WhyNoReading.NoSignIn -> say(R.string.quota_why_no_sign_in)
        WhyNoReading.NoQuota -> say(R.string.quota_why_no_quota)
        WhyNoReading.SignInRefused -> say(R.string.quota_why_refused)
        WhyNoReading.SignInBroken -> say(R.string.quota_why_broken)
        is WhyNoReading.Says -> reported(why.text)
        is WhyNoReading.Other -> null
    }

    /** Beside a limit: "37.5% used · in 2h 13m", "Used up · back in 2h". */
    fun used(limit: Limit, now: Long): Timed {
        val isUsedUp = limit.tone == Tone.UsedUp
        val words = if (isUsedUp) say(R.string.quota_used_up) else say(R.string.quota_used, Filling.Words(percentUsed(limit.usedPercent)))
        val left = limit.resetsAt?.let { Spans.ahead(it, now) } ?: return words.always()
        return Timed(words.then(if (isUsedUp) say(R.string.quota_back, Filling.Span(left.words)) else left.words), left.changesAt)
    }

    /** Below it on the page of the account: "Starts over 24 Dec, 16:19". Null when nobody says it, or when it has passed. */
    fun startsOver(limit: Limit, now: Long): Timed? = limit.resetsAt?.takeIf { it > now }?.let { at ->
        clock.near(at, now).let { Timed(say(R.string.quota_starts_over, Filling.Time(it.text)), earliest(it.changesAt, at)) }
    }

    /** Beside the provider's name of a pool that nobody measures. */
    fun charge(pool: UnmeteredPool): Sentence = when (pool.charge) {
        Charge.Included -> say(R.string.quota_unknown)
        Charge.PayAsYouGo -> say(R.string.quota_pay_as_you_go)
    }

    /** "$12.40 of $20.00", "$12.40 left", or a dash. */
    fun credit(pool: CreditPool): Sentence {
        val left = pool.remaining?.let { amount(it.minor, it.exponent, it.unit) } ?: return say(R.string.quota_no_number)
        val total = pool.total?.let { amount(it.minor, it.exponent, it.unit) } ?: return say(R.string.quota_credit_left, Filling.Words(left))
        return say(R.string.quota_credit_of, Filling.Words(left), Filling.Words(total))
    }

    /** Below it: "Bought · expires 3 Jan · tops up in 6d". Null when there is nothing to say. */
    fun creditNote(pool: CreditPool, now: Long): Timed? {
        val from = when (pool.funding) {
            null -> null
            Funding.Plan -> say(R.string.quota_funding_plan)
            Funding.Bought -> say(R.string.quota_funding_bought)
            Funding.Granted -> say(R.string.quota_funding_granted)
        }
        val ends = pool.expiresAt?.let { expires(it, now, isFirst = from == null) }
        val fills = pool.resetsAt?.let { Spans.ahead(it, now) }?.insideSpan {
            say(if (from == null && ends == null) R.string.quota_tops_up_first else R.string.quota_tops_up, it)
        }
        val words = listOfNotNull(from, ends?.words, fills?.words).reduceOrNull { all, next -> all.then(next) } ?: return null
        return Timed(words, earliest(ends?.changesAt, fills?.changesAt))
    }

    /** That it's over is written with a large letter also behind a point, as every state is. */
    private fun expires(at: Long, now: Long, isFirst: Boolean): Timed {
        if (at <= now) return say(R.string.quota_expired).always()
        val day = clock.date(at, now)
        return Timed(say(if (isFirst) R.string.quota_expires_first else R.string.quota_expires, Filling.Time(day.text)), earliest(day.changesAt, at))
    }

    // ---- The page of one account ----

    /** What stands in place of the page while no computer has said something of the account. */
    fun notThereYet(): Sentence = say(R.string.quota_no_reading)

    /** That the account isn't there any more, or has to be chosen anew. Null when it's there. */
    fun standing(page: AccountPage): Sentence? = when (page.standing) {
        Standing.Here -> null
        Standing.ChooseAgain -> say(R.string.quota_choose_again, computer(page.readBy).calledComputer())
        Standing.Gone -> say(R.string.quota_account_gone)
    }

    /** Beside "Read": "4 min ago". Null when nobody knows it. */
    fun read(page: AccountPage, now: Long): Timed? = page.readAt?.let { if (page.row.trouble == null) Ages.spelled(it, now) else Ages.full(it, now) }

    /** Beside "Refresh", when it fails: "failing since 5 min ago". Null when it doesn't. */
    fun refresh(age: Age, now: Long): Timed? {
        if (age !is Age.Stale) return null
        return age.since?.let { Ages.spelled(it, now) }?.inside { say(R.string.quota_failing_since, it) } ?: say(R.string.quota_failing).always()
    }

    /** Beside "Why". Null when there's no reason that this app knows. */
    fun whyNot(age: Age): Sentence? = when (age) {
        is Age.Stale -> age.why?.let(::why)
        is Age.NoReading -> why(age.whyNoReading)
        Age.Fresh, is Age.Old -> null
    }

    /** Beside "On": "studio, home-pc". */
    fun on(page: AccountPage): Sentence? {
        val names: List<Filling> = page.computers.map { computer(it).calledComputer() }
        return names.reduceOrNull { all, next -> words(R.string.list_comma, all, next) }?.let { say(R.string.name_alone, it) }
    }

    // ---- Saved resets ----

    /** "2 resets to use". */
    fun available(resets: SavedResets): Sentence = count(R.plurals.quota_resets, resets.available)

    /** "Expires 12 Jan · Expires 2 Feb". Null when nobody says it. */
    fun expiries(resets: SavedResets, now: Long): Timed? = resets.expiries.map { expires(it, now, isFirst = true) }
        .reduceOrNull { all, next -> Timed(all.words.then(next.words), earliest(all.changesAt, next.changesAt)) }

    /** What one kind of saved reset is called. Null for a provider without kinds. */
    fun kind(row: ResetRow): Sentence? = when (row.kind) {
        null -> null
        ResetKind.Session -> say(R.string.quota_reset_session)
        ResetKind.Weekly -> say(R.string.quota_reset_weekly)
        ResetKind.Full -> say(R.string.quota_reset_full)
        ResetKind.ModelWeekly -> say(R.string.quota_reset_model)
        is ResetKind.Other -> say(R.string.quota_reset_other)
    }

    /** What a kind does, where its name doesn't say it. */
    fun kindNote(row: ResetRow): Sentence? = if (row.kind == ResetKind.ModelWeekly) say(R.string.quota_reset_model_note) else null

    /** Below one kind: when the next one of it ends. */
    fun expires(row: ResetRow, now: Long): Timed? = row.expiresAt?.let { expires(it, now, isFirst = true) }

    /** Whether the computer uses them by itself. */
    fun byItself(page: AccountPage, resets: SavedResets): Sentence = when (resets.byItself) {
        ResetUse.ByHand -> say(R.string.quota_by_hand)
        ResetUse.BeforeExpiry -> say(R.string.quota_before_expiry, computer(page.readBy).calledComputer())
        ResetUse.WhenWorkStops -> say(R.string.quota_when_work_stops, computer(page.readBy).calledComputer())
    }

    /** What stands on the button of a saved reset. One that can't be held now keeps its words and is pale. */
    fun button(button: Button): Sentence = when (button) {
        Button.Hold, is Button.Blocked -> say(R.string.quota_hold)
        Button.Working -> say(R.string.quota_working)
        is Button.HoldAgain -> say(R.string.quota_hold_again)
    }

    /** For somebody who listens: what the button does, because "now" alone doesn't name the account. */
    fun spoken(page: AccountPage): Sentence = say(R.string.quota_hold_label, provider(page))

    /** Below the button: what a hold costs, or why it can't be held. */
    fun below(row: ResetRow, page: AccountPage, now: Long): Timed? = when (val button = row.button) {
        null, Button.Working -> null
        Button.Hold -> when {
            row.kind != null -> say(R.string.quota_uses_kind)
            row.available == 1L -> say(R.string.quota_uses_last, provider(page))
            else -> say(R.string.quota_uses_one, provider(page), number(row.available))
        }.always()
        is Button.HoldAgain -> say(R.string.quota_hold_again_text, computer(button.computer).calledComputer()).always()
        is Button.Blocked -> when (val by = button.blocked) {
            // Only the row that waits for its answer names the computer.
            Blocked.ByAnother -> (page.resets?.rows?.firstNotNullOfOrNull { it.button as? Button.HoldAgain }
                ?.let { say(R.string.quota_blocked, computer(it.computer).calledComputer()) } ?: say(R.string.quota_blocked_somewhere)).always()
            is Blocked.Until ->
                if (by.at <= now) say(R.string.quota_blocked_reading).always()
                else clock.near(by.at, now).let {
                    Timed(say(R.string.quota_blocked_until, Filling.Time(it.text)), earliest(it.changesAt, by.at))
                }
        }
    }

    private fun provider(page: AccountPage): Filling = calledProvider(page.providerName)

    /** What became of the last hold. */
    fun outcome(outcome: ResetOutcome, page: AccountPage, now: Long): Timed {
        val on = computer(page.readBy)
        return when (outcome) {
            ResetOutcome.Reset -> say(R.string.quota_reset_done).always()
            is ResetOutcome.AnEarlierOne -> clock.near(outcome.redeemedAt, now).let { Timed(say(R.string.quota_reset_earlier, Filling.Time(it.text)), it.changesAt) }
            ResetOutcome.NobodyKnows -> say(R.string.quota_reset_nobody_knows).always()
            ResetOutcome.NoneLeft -> say(R.string.quota_reset_none_left).always()
            ResetOutcome.NothingToReset -> say(R.string.quota_reset_nothing).always()
            ResetOutcome.NotUnderstood -> say(R.string.quota_reset_not_understood, on.calledComputer()).always()
            is ResetOutcome.RecentlyReset -> recently(outcome, now)
            is ResetOutcome.ProviderRefused -> refused(outcome, page).always()
            ResetOutcome.ProviderSilent -> say(R.string.quota_reset_silent, company(page)).always()
            ResetOutcome.Forbidden -> say(R.string.quota_reset_forbidden).always()
            ResetOutcome.AccountGone -> say(R.string.quota_reset_gone, on.calledComputer(), provider(page)).always()
            ResetOutcome.PersonNeeded -> say(R.string.quota_choose_again, on.calledComputer()).always()
            ResetOutcome.ProviderNotSupported -> say(R.string.quota_reset_not_here).always()
            ResetOutcome.RequestRefused, is ResetOutcome.Refused -> say(R.string.quota_reset_refused, on.calledComputer()).always()
            ResetOutcome.NotReached -> say(R.string.quota_reset_not_reached, on.calledComputer()).always()
            is ResetOutcome.NotStored -> say(if (outcome.isFull) R.string.quota_reset_storage_full else R.string.quota_reset_storage).always()
            ResetOutcome.NotConfirmed -> say(R.string.quota_reset_unsure).always()
        }
    }

    private fun recently(recently: ResetOutcome.RecentlyReset, now: Long): Timed {
        val cooldown = recently.cooldownUntil
        val last = recently.lastResetAt?.let { clock.near(it, now) }
        val again = recently.againAt?.let { clock.near(it, now) }
        return when {
            cooldown != null -> clock.near(cooldown, now).let { Timed(say(R.string.quota_reset_cooldown, Filling.Time(it.text)), it.changesAt) }
            again == null -> say(R.string.quota_reset_recently).always()
            last == null -> Timed(say(R.string.quota_reset_recently_after, Filling.Time(again.text)), again.changesAt)
            else -> Timed(say(R.string.quota_reset_recently_at, Filling.Time(last.text), Filling.Time(again.text)), earliest(last.changesAt, again.changesAt))
        }
    }

    private fun refused(refused: ResetOutcome.ProviderRefused, page: AccountPage): Sentence = when (refused.why) {
        ProviderRefusal.NotWithThisPlan -> say(R.string.quota_reset_plan, company(page))
        ProviderRefusal.NotAllowed -> say(R.string.quota_reset_not_allowed, company(page))
        ProviderRefusal.Plain -> quoted(refused.said)?.let { say(R.string.quota_reset_refused_said, company(page), it) }
            ?: say(R.string.quota_reset_refused, company(page))
    }

    /** Who stands behind the two providers that have saved resets. For all others the provider's own name says it. */
    private fun company(page: AccountPage): Filling = when (page.provider) {
        "claude" -> Filling.Name("Anthropic")
        "codex" -> Filling.Name("OpenAI")
        else -> provider(page)
    }
}
