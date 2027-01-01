package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.CheckFor
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Card as FlowCard
import io.cortexkit.alfonso.bridge.automations.AsksFor
import io.cortexkit.alfonso.bridge.automations.AutomationKey
import io.cortexkit.alfonso.bridge.automations.CameFrom
import io.cortexkit.alfonso.bridge.automations.ComputerName as FlowComputer
import io.cortexkit.alfonso.bridge.automations.Details as FlowDetails
import io.cortexkit.alfonso.bridge.automations.DurationBound
import io.cortexkit.alfonso.bridge.automations.DurationUnit
import io.cortexkit.alfonso.bridge.automations.Fires
import io.cortexkit.alfonso.bridge.automations.FiresOn
import io.cortexkit.alfonso.bridge.automations.KeyNeeded as FlowKey
import io.cortexkit.alfonso.bridge.automations.LastRun
import io.cortexkit.alfonso.bridge.automations.Makers
import io.cortexkit.alfonso.bridge.automations.Name
import io.cortexkit.alfonso.bridge.automations.NamePart
import io.cortexkit.alfonso.bridge.automations.Need
import io.cortexkit.alfonso.bridge.automations.Offer
import io.cortexkit.alfonso.bridge.automations.Outcome as FlowOutcome
import io.cortexkit.alfonso.bridge.automations.ParamKind
import io.cortexkit.alfonso.bridge.automations.PersonaName
import io.cortexkit.alfonso.bridge.automations.Question as FlowQuestion
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.Sheet as OneFlowSheet
import io.cortexkit.alfonso.bridge.automations.Standing as FlowStanding
import io.cortexkit.alfonso.bridge.automations.TheirWords
import io.cortexkit.alfonso.bridge.automations.Update
import io.cortexkit.alfonso.bridge.budgets.Amount as Spent
import io.cortexkit.alfonso.bridge.budgets.Amounts
import io.cortexkit.alfonso.bridge.budgets.AtLimit
import io.cortexkit.alfonso.bridge.budgets.Difference
import io.cortexkit.alfonso.bridge.budgets.Note
import io.cortexkit.alfonso.bridge.budgets.ShortList as Folded
import io.cortexkit.alfonso.bridge.budgets.Outcome
import io.cortexkit.alfonso.bridge.budgets.Reported
import io.cortexkit.alfonso.bridge.budgets.Row
import io.cortexkit.alfonso.bridge.budgets.RowKey
import io.cortexkit.alfonso.bridge.budgets.Section
import io.cortexkit.alfonso.bridge.budgets.Span
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.bridge.budgets.WhenUnreachable
import io.cortexkit.alfonso.bridge.budgets.WhichComputer
import io.cortexkit.alfonso.bridge.budgets.Who
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.BudgetsPage
import io.cortexkit.alfonso.bridge.features.ComputerDevicesPage
import io.cortexkit.alfonso.bridge.features.HistoryPage
import io.cortexkit.alfonso.bridge.features.JourneyPage
import io.cortexkit.alfonso.bridge.features.MakeupPreviewPage
import io.cortexkit.alfonso.bridge.features.QuotasPage
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.features.SignInsPage
import io.cortexkit.alfonso.bridge.features.VerifyPage
import io.cortexkit.alfonso.bridge.features.WorkerPage
import io.cortexkit.alfonso.bridge.history.Named
import io.cortexkit.alfonso.bridge.history.Row as HistoryRow
import io.cortexkit.alfonso.bridge.permissions.Waiting
import io.cortexkit.alfonso.bridge.quotas.Age as QuotaAge
import io.cortexkit.alfonso.bridge.quotas.Limit
import io.cortexkit.alfonso.bridge.quotas.LimitName
import io.cortexkit.alfonso.bridge.quotas.Shows
import io.cortexkit.alfonso.bridge.quotas.Together
import io.cortexkit.alfonso.bridge.quotas.Tone
import io.cortexkit.alfonso.bridge.quotas.WhyNoReading
import io.cortexkit.alfonso.bridge.signins.Allowance
import io.cortexkit.alfonso.bridge.signins.Cost
import io.cortexkit.alfonso.bridge.signins.CostChoice
import io.cortexkit.alfonso.bridge.signins.PlanChoice
import io.cortexkit.alfonso.bridge.signins.Price
import io.cortexkit.alfonso.bridge.verify.Approve
import io.cortexkit.alfonso.bridge.verify.Sheet
import java.time.Instant
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Finished sentences of the pages of the features, with invented names. Where the design of a page shows a sentence, the test has that one. */
class FeatureWordsTest {
    private val now = Instant.parse("2026-12-24T14:06:00Z").toEpochMilli()
    private val studio = ComputerName("studio", null)

    private fun at(text: String) = Instant.parse(text).toEpochMilli()

    /** Values with an id that only the core gives out. A test takes one of these and puts its own words into it. */
    private class Ones : FeatureExamples.Taker {
        var flowQuestion: FlowQuestion? = null
        var historyRow: HistoryRow? = null
        var sheet: Sheet? = null

        override fun automations(page: AutomationsPage) { page.sheet?.asking?.let { flowQuestion = it } }
        override fun history(page: HistoryPage) { page.its.rows.firstOrNull()?.let { historyRow = it } }
        override fun verify(page: VerifyPage) { page.sheet?.let { sheet = it } }
        override fun budgets(page: BudgetsPage) {}
        override fun computerDevices(page: ComputerDevicesPage) {}
        override fun journey(page: JourneyPage) {}
        override fun makeupPreview(page: MakeupPreviewPage) {}
        override fun quotas(page: QuotasPage) {}
        override fun secrets(page: SecretsPage) {}
        override fun signIns(page: SignInsPage) {}
        override fun worker(page: WorkerPage) {}
    }

    private val examples by lazy {
        val made = FeatureExamples(5)
        Ones().also { ones -> while (ones.flowQuestion == null || ones.historyRow == null || ones.sheet == null) made.next(ones) }
    }

    // ---- Money, percentages and days ----

    @Test
    fun `money`() {
        fun money(nano: Long) = Finished.text(dollars(nano))
        assertEquals("$14.20", money(14_200_000_000))
        assertEquals("$1,234.50", money(1_234_500_000_000))
        assertEquals("nobody has spent anything", "$0.00", money(0))
        assertEquals("somebody has spent a little", "<$0.01", money(4_999_999))
        assertEquals("$0.01", money(5_000_000))
        assertEquals("−$0.42", money(-420_000_000))
        fun written(minor: Long, exponent: Long, unit: String) = amount(minor, exponent, unit)?.let(Finished::text)
        assertEquals("$192.19", written(19_219, 2, "USD"))
        assertEquals("€3.00", written(3, 0, "eur"))
        assertEquals("¥250", written(250, 0, "JPY"))
        assertEquals("1 credit", written(10, 1, "credit"))
        assertEquals("12.5 credits", written(125, 1, "credit"))
        assertEquals("1,000 credits", written(1_000, 0, "credits"))
        assertEquals("a unit that we don't know is the provider's own word", "40 “points”", written(40, 0, "points"))
        assertNull(written(1, 1_000, "USD"))
    }

    @Test
    fun `a percentage never says that all of it is used, or nothing, when that isn't so`() {
        for ((used, words) in listOf(0.0 to "0%", 0.004 to "0.1%", 37.5 to "37.5%", 41.0 to "41%", 52.64 to "52.6%", 99.97 to "99.9%", 100.0 to "100%", 112.0 to "112%", Double.NaN to "0%")) {
            assertEquals(words, Finished.text(percentUsed(used)))
        }
        for ((left, words) in listOf(0.0 to "0%", 0.001 to "1%", 0.63 to "63%", 0.999 to "99%", 1.0 to "100%")) assertEquals(words, Finished.text(wholePercent(left)))
    }

    @Test
    fun `days beside this one have names`() {
        fun day(text: String) = Finished.text(utc.dayAndTime(at(text), now))
        assertEquals("Today at 18:00", day("2026-12-24T18:00:00Z"))
        assertEquals("Tomorrow at 07:30", day("2026-12-25T07:30:00Z"))
        assertEquals("Yesterday at 22:41", day("2026-12-23T22:41:00Z"))
        assertEquals("27 Dec at 09:00", day("2026-12-27T09:00:00Z"))
        assertEquals("2 Jan 2027 at 10:00", day("2027-01-02T10:00:00Z"))
    }

    // ---- Flows ----

    private val fonsos = mapOf(FonsoId("j") to "Juniper", FonsoId("m") to "Moss")
    private val flows = FlowWords(fonsos::get, { studio }, utc)
    private val home = FlowComputer(ComputerKey("k"), "home-pc", null)
    private fun name(before: String, moment: String) = Name(listOf(NamePart.Text(TheirWords(before)), NamePart.At(at(moment))))

    private fun card(standing: FlowStanding, reaches: Reaches = Reaches.Fonso(FonsoId("j")), lastRun: LastRun? = null) = FlowCard(
        AutomationKey(ComputerKey("k"), "f"), null, name("Remind Juniper at ", "2026-12-24T18:00:00Z"), null, null, emptyList(), reaches, fonso = null, installedBy = null, installerName = null, standing, 3,
        lastRun, null, null, Offer(false, false, false), null,
    )

    private fun fires(on: FiresOn, line: String? = null) = Finished.text(flows.fires(Fires(on, line?.let(::TheirWords)), now))

    @Test
    fun `what a flow is called, with a moment in it`() {
        fun called(moment: String) = Finished.text(flows.name(name("Remind Juniper at ", moment), now))
        assertEquals("Remind Juniper at 18:00", called("2026-12-24T18:00:00Z"))
        assertEquals("Remind Juniper at 07:30 tomorrow", called("2026-12-25T07:30:00Z"))
        assertEquals("Remind Juniper at 09:00 on 27 Dec", called("2026-12-27T09:00:00Z"))
        assertEquals("An automation", Finished.text(flows.name(Name(listOf(NamePart.Text(TheirWords(" \n")))), now)))
        val question = examples.flowQuestion!!.copy(name = name("Remind Juniper at ", "2026-12-24T18:00:00Z"), computer = home, forEveryFonso = false)
        assertEquals("Remove “Remind Juniper at 18:00”? | It stops running on home-pc. Its history stays.", Finished.text(flows.question(question, now)))
    }

    @Test
    fun `the last line on the card of a flow`() {
        fun line(card: FlowCard) = Finished.text(flows.line(card, now))
        assertEquals("Waiting · Reaches Juniper", line(card(FlowStanding.Waiting)))
        assertEquals("Paused by Moss · Reaches Moss", line(card(FlowStanding.Paused(FonsoId("m")), Reaches.Fonso(FonsoId("m")))))
        assertEquals(
            "Running · Reaches Juniper · last run succeeded 2h ago",
            line(card(FlowStanding.Running, lastRun = LastRun(now - 2 * HOUR, FlowOutcome.Succeeded))),
        )
        assertEquals(
            "a new word of the computer isn't shown",
            "It isn’t known how this stands · Reaches every Fonso · last run 5m ago",
            line(card(FlowStanding.Other("hibernating"), Reaches.EveryFonso, LastRun(now - 5 * MINUTE, FlowOutcome.Other("evaporated")))),
        )
    }

    @Test
    fun `why a flow needs the person, with the time only where it helps`() {
        fun need(need: Need, card: FlowCard) = flows.need(card, need, now)
        fun failed(ago: Long) = need(Need.RunFailed, card(FlowStanding.LastRunFailed, lastRun = LastRun(now - ago, FlowOutcome.Failed)))
        assertEquals("Failed 3 min ago.", Finished.text(failed(3 * MINUTE)))
        assertEquals("Failed at 12:06.", Finished.text(failed(2 * HOUR)))
        assertEquals("Failed 3 d ago.", Finished.text(failed(3 * DAY)))
        // The words change by themselves, so a screen has to know when.
        assertTrue(failed(3 * MINUTE).changesAt!! <= now + MINUTE)
        val runs = card(FlowStanding.Running)
        assertEquals("An update is waiting for approval.", Finished.text(need(Need.UpdateApproval, runs.copy(update = Update.WaitsForApproval(3)))))
        assertEquals("An update needs a key from the vault.", Finished.text(need(Need.Key, runs.copy(update = Update.NeedsKey(3)))))
        assertEquals("Waiting for key access", Finished.text(need(Need.Key, card(FlowStanding.WaitsForKey))))
        assertEquals("Needs your decision", Finished.text(need(Need.Decision, card(FlowStanding.NeedsReconciling))))
        assertEquals("Turned off", Finished.text(need(Need.StoppedByComputer, card(FlowStanding.Paused(null)))))
    }

    @Test
    fun `the state and the last run of a flow stand in one line`() {
        fun line(standing: FlowStanding, ago: Long) = Finished.text(flows.inShort(card(standing, lastRun = LastRun(now - ago, FlowOutcome.Failed)), now))
        assertEquals("Running · last run 2 min ago", line(FlowStanding.Running, 2 * MINUTE))
        assertEquals("Last run failed · 2 min ago", line(FlowStanding.LastRunFailed, 2 * MINUTE))
        assertEquals("Paused", Finished.text(flows.inShort(card(FlowStanding.Paused(null)), now)))
    }

    @Test
    fun `how old the list is stands there only when it is old`() {
        assertNull(flows.checked(now - 10 * MINUTE + 1, now))
        assertEquals("Checked 10 min ago", Finished.text(flows.checked(now - 10 * MINUTE, now)!!))
    }

    @Test
    fun `after a move a flow says how it stands and why`() {
        fun sheet(standing: FlowStanding) = OneFlowSheet(
            card(standing), home, CameFrom.NotKnown, Fires(FiresOn.AsItSays, null), false, null, emptyList(), null, null, FlowDetails.NotYet, null,
        )
        val says = TheirWords("Its key is not kept on this computer yet. Allow it on Studio to let it run.")
        for (standing in listOf(FlowStanding.AfterMove(says), FlowStanding.Paused(by = null))) {
            if (standing is FlowStanding.AfterMove) {
                assertEquals("Doesn’t run here", Finished.text(flows.standing(card(standing))))
                assertEquals("Its key is not kept on this computer yet. Allow it on Studio to let it run.", Finished.text(flows.moved(sheet(standing))!!))
            }
        }
        assertEquals("Waits for your approval", Finished.text(flows.standing(card(FlowStanding.WaitsAfterMove))))
        assertEquals("Waits for your approval · Reaches Juniper", Finished.text(flows.line(card(FlowStanding.WaitsAfterMove), now)))
        assertEquals("Waiting for approval", Finished.text(flows.standing(card(FlowStanding.WaitsForApproval))))
        assertEquals(
            "It moved here with Juniper. Approve it on home-pc to let it run again.",
            Finished.text(flows.moved(sheet(FlowStanding.WaitsAfterMove))!!),
        )
        assertNull(flows.moved(sheet(FlowStanding.Paused(null))))
        // A move's own words never replace the card's short state.
        assertTrue(flows.line(card(FlowStanding.AfterMove(says)), now).words != flows.moved(sheet(FlowStanding.AfterMove(says))))
    }

    @Test
    fun `who has installed a flow of its own`() {
        val card = card(FlowStanding.Running)
        assertNull(flows.installedBy(card))
        assertNull("nothing of the name can be seen", flows.installedBy(card.copy(installerName = " \u200b")))
        assertEquals("Installed by Harbour", Finished.write(flows.installedBy(card.copy(installerName = "Harbour"))!!))
    }

    @Test
    fun `a key can be added until its time is over`() {
        val key = FlowKey("openai", TheirWords("work-key"), now + HOUR)
        val button = flows.addKey(key, now)!!
        assertEquals("Add key…", Finished.write(button.words))
        assertEquals(now + HOUR, button.changesAt)
        assertNull(flows.addKey(key, now + HOUR))
        assertNull("nobody has said until when", flows.addKey(key.copy(until = null), now)!!.changesAt)
    }

    @Test
    fun `when or on what a flow runs`() {
        assertEquals("Tomorrow at 07:30", fires(FiresOn.Once(at("2026-12-25T07:30:00Z"))))
        // Finished.text refuses a sentence with a "/", because that is how a code looks. The name of a zone has one, so this takes write.
        val daily = FiresOn.Daily(onWeekdays = true, 9, 0, "Europe/Madrid")
        assertEquals("Weekdays at 09:00 (Europe/Madrid)", Finished.write(flows.fires(Fires(daily, null), now)!!.words))
        val weekly = FiresOn.Weekly(io.cortexkit.alfonso.bridge.automations.Weekday.Monday, 9, 0, "Europe/Madrid")
        assertEquals("Every Monday at 09:00 (Madrid)", Finished.write(flows.fires(Fires(weekly, null), now)!!.words))
        val newYork = weekly.copy(zone = "America/New_York")
        assertEquals("Every Monday at 09:00 (New York)", Finished.write(flows.fires(Fires(newYork, null), now)!!.words))
        assertEquals("Every Monday at 09:00", fires(newYork.copy(zone = "Z")))
        assertEquals("the phone's own zone needs no name", "Daily at 09:05", fires(daily.copy(onWeekdays = false, minute = 5, zone = "Z")))
        assertNull("the computer's own line says it", fires(daily.copy(zone = "Mars"), "every day on Mars"))
        assertEquals("It isn’t known when it runs", fires(daily.copy(zone = "Mars")))
        val spans = listOf(
            1L to "second", 45L to "45 seconds", 60L to "minute", 900L to "15 minutes", 5_400L to "90 minutes", 3_600L to "hour", 21_600L to "6 hours", 86_400L to "day",
            172_800L to "2 days",
        )
        for ((seconds, words) in spans) assertEquals("Every $words", fires(FiresOn.Every(seconds)))
        assertEquals("A pull request gets feedback", fires(FiresOn.Event("plexus", "pull_request_review")))
        assertEquals("New proposal from Context and Memory Manager", fires(FiresOn.Event("magic-context", "docs_proposal")))
        assertEquals("When Context and Memory Manager’s memory review has items", fires(FiresOn.Event("magic-context", "memory_keeper_list")))
        assertEquals("On an event of Model Runner", fires(FiresOn.Event("broca", "some_new_event")))
    }

    @Test
    fun `until when a moment that a template asks for may lie`() {
        fun asks(seconds: Long?) = Finished.text(flows.asksFor(AsksFor(TheirWords("When"), ParamKind.Moment(seconds), true)).label)
        assertEquals("A time within the next 4 weeks, 2 days", asks(30L * 24 * 3600))
        assertEquals("A time within the next 3 hours, 20 minutes", asks(12_000))
        assertEquals("A time", asks(null))
    }

    @Test
    fun `template duration ranges keep their exact amounts and units`() {
        fun label(kind: ParamKind) = Finished.text(flows.asksFor(AsksFor(TheirWords("Check every"), kind, true)).label)
        assertEquals("5 minutes to 1 day", label(ParamKind.Duration(DurationBound(5, DurationUnit.Minutes), DurationBound(1, DurationUnit.Days))))
        assertEquals("61 seconds to 999999999 days", label(ParamKind.Duration(DurationBound(61, DurationUnit.Seconds), DurationBound(999_999_999, DurationUnit.Days))))
        assertEquals("1 hour to 2 hours", label(ParamKind.Duration(DurationBound(1, DurationUnit.Hours), DurationBound(2, DurationUnit.Hours))))
        assertEquals("Something this app can’t describe", label(ParamKind.Other("duration")))
        assertEquals("Something this app can’t describe", label(ParamKind.Other("future")))
        assertEquals("A whole number from 1 to 5", label(ParamKind.Number(1, 5)))
    }

    @Test
    fun `who may make a copy of a template`() {
        fun makers(vararg titles: String?) =
            Finished.text(flows.makers(Makers.Personas(titles.mapIndexed { place, title -> PersonaName("$place", title?.let(::TheirWords)) })))
        assertEquals("Every Fonso with the Alfonso persona may make one", makers("Alfonso"))
        assertEquals("Every Fonso with the Alfonso, Writer or Tester persona may make one", makers("Alfonso", "Writer", "Tester"))
        assertEquals("an id isn't a name", "Every Fonso with the Alfonso persona may make one, and so may those with a persona that this phone doesn’t know", makers("Alfonso", null))
        assertEquals("Only a Fonso with a certain persona may make one", makers(null))
    }

    // ---- Quotas and budgets ----

    private val quotas = QuotaWords({ studio }, utc)

    @Test
    fun `how much of a subscription is left`() {
        fun used(percent: Double, tone: Tone, resetsAt: Long?) = Finished.text(quotas.used(Limit("l", LimitName.Week, percent, tone, resetsAt), now))
        assertEquals("37.5% used · in 2h 13m", used(37.5, Tone.Plenty, now + 2 * HOUR + 13 * MINUTE))
        assertEquals("88% used · in 1d 6h", used(88.0, Tone.Tight, now + 30 * HOUR))
        assertEquals("10% used · in 6d", used(10.0, Tone.Plenty, now + 6 * DAY))
        assertEquals("Used up · back in 2h", used(100.0, Tone.UsedUp, now + 2 * HOUR))
        assertEquals("no time stands beside a number that is old", "100% used", used(100.0, Tone.Tight, now - 1))
        fun below(name: LimitName) = Finished.text(quotas.below(Shows.Limit(name, 0.5, Tone.Plenty)))
        assertEquals(
            listOf("Weekly limit left", "5-hour limit left", "1-hour limit left", "Daily limit left", "3-day limit left", "Monthly limit left", "90-minute limit left", "“Opus” left", "Limit left"),
            listOf(
                LimitName.Week, LimitName.Hours(5), LimitName.Hours(1), LimitName.Day, LimitName.Days(3), LimitName.Month, LimitName.Minutes(90), LimitName.Named("Opus"), LimitName.Unnamed,
            ).map(::below),
        )
        val together = Together(LimitName.Week, 2, 0.94, listOf(0.6, 0.46), Tone.Plenty)
        assertEquals("Week together", Finished.text(quotas.together(together)))
        assertEquals("0.9 of 2 left", Finished.text(quotas.left(together)))
        assertEquals("nearly nothing isn't nothing", "0.1 of 2 left", Finished.text(quotas.left(together.copy(left = 0.01))))
        assertEquals("nearly all isn't all", "1.9 of 2 left", Finished.text(quotas.left(together.copy(left = 1.99))))
    }

    @Test
    fun `money that was spent`() {
        val words = BudgetWords({ null }, utc)
        val shown = InventedBudgets.shown()
        fun title(what: What) = Finished.text(words.title(what, shown)!!)
        fun at(what: What.Reached) = Finished.text(words.at(what, now).words)
        val juniper = What.Reached(Who.Fonso(null, "Juniper"), Span.Day, InventedBudgets.dollars(5), at("2026-12-24T14:02:00Z"), Outcome.Waits(ComputerKey("k"), "c"))
        assertEquals("Juniper reached its daily limit of $5.00.", title(juniper))
        assertEquals("Today 14:02 · Waiting for your answer", at(juniper))
        assertEquals("Yesterday 22:41 · Refused", at(juniper.copy(at = at("2026-12-23T22:41:00Z"), outcome = Outcome.Refused)))
        assertEquals("“Harbour” reached its monthly limit of $5.00.", title(juniper.copy(whose = Who.Project("Harbour"), span = Span.Month)))
        fun report(report: Reported) = words.outOfDate(report, now)?.let { Finished.text(it.words) }
        assertNull("a report that is up to date is nothing to say", report(Reported.At(at("2026-12-24T14:02:00Z"))))
        assertEquals("Last report today at 09:12", report(Reported.OutOfDate(at("2026-12-24T09:12:00Z"))))
        assertEquals("the hour alone would be taken for today's", "Last report 22 Dec at 09:12", report(Reported.OutOfDate(at("2026-12-22T09:12:00Z"))))
        assertEquals("Not synced yet", report(Reported.NotSynced))
        assertEquals("No report yet", report(Reported.Nothing))
        assertEquals("14 more haven’t spent this month", title(What.More(Folded.Fonsos, 14, false)))
        assertEquals("1 more hasn’t spent this month", title(What.More(Folded.Fonsos, 1, false)))

        fun amount(spent: Long?, limit: Long?) = Spent(spent, limit, false, null).let { listOfNotNull(words.spent(it), words.limitOf(it)).joinToString(" ", transform = Finished::text) }
        assertEquals("$14.20 of $25.00", amount(14_200_000_000, InventedBudgets.dollars(25)))
        assertEquals("one spender without a limit has no words about it", "$71.90", amount(71_900_000_000, null))
        assertEquals("No limit", Finished.text(words.noLimit()))
        assertEquals("nobody has reported it, so it's no 0", "— of $25.00", amount(null, InventedBudgets.dollars(25)))
        assertEquals("$0.00", amount(0, null))
        assertEquals("At its limit", Finished.text(words.mark(AtLimit.Refuses)))
    }

    private val budgets = BudgetWords({ null }, utc)

    @Test
    fun `the rules of a computer, and whose limit is meant`() {
        fun rule(what: What, vararg others: What, amounts: Amounts? = null): Pair<String, List<String>> {
            val row = Row(RowKey("rule"), Section.AtLimit, what, amounts, emptyList())
            val shown = InventedBudgets.shown(*others).let { it.copy(rows = it.rows + row) }
            return budgets.rule(row, shown)!!.let { Finished.text(it.name) to it.values.map(Finished::text) }
        }
        fun limits(day: Long?, month: Long?) = Amounts(Spent(null, day, false, null), Spent(null, month, false, null), null)
        val own = What.Fonso(FonsoId("juniper"), "Juniper", ownLimits = true, folded = false)
        assertEquals("Limit for each Fonso" to listOf("None"), rule(What.EveryFonso, own.copy(ownLimits = false), amounts = limits(null, null)))
        assertEquals("Limit for each other Fonso" to listOf("$5.00 a day", "$50.00 a month"), rule(What.EveryFonso, own, amounts = limits(InventedBudgets.dollars(5), InventedBudgets.dollars(50))))
        assertEquals("At a limit" to listOf("Asks you first"), rule(What.AtLimit(AtLimit.AsksFirst)))
        assertEquals("At a limit" to listOf("Paid work is refused"), rule(What.AtLimit(AtLimit.Refuses)))
        assertEquals("Computers out of contact" to listOf("Paid work stops"), rule(What.WhenUnreachable(WhenUnreachable.StopsPaidWork, true)))
        assertEquals("Computers out of contact" to listOf("Paid work goes on"), rule(What.WhenUnreachable(WhenUnreachable.KeepsGoing, true)))
        assertEquals("All generated media" to listOf("Asks every time"), rule(What.NoMediaRule))
    }

    @Test
    fun `how limits work is told with the settings of this computer`() {
        fun explained(vararg rows: What) = budgets.explained(InventedBudgets.shown(*rows)).associate { Finished.text(it.title) to it.lines.map(Finished::text) }
        val attic = WhichComputer(null, "attic")
        val usual = explained(What.About("Europe/Madrid", noLimits = false, emptyList()), What.AtLimit(AtLimit.AsksFirst), What.WhenUnreachable(WhenUnreachable.StopsPaidWork, true))
        assertEquals(
            listOf("What counts", "Whose limits these are", "At a limit", "If other computers can’t be reached", "Why today’s amount can change", "Changing limits"), usual.keys.toList(),
        )
        assertEquals("Days and months follow Central European Time.", usual.getValue("Whose limits these are").last())
        assertEquals(listOf("A call or a dictation can’t wait for a card. At a limit it ends, and says so."), usual.getValue("At a limit").drop(1))
        assertEquals("Only media allowances still use the last known totals.", usual.getValue("If other computers can’t be reached").last())
        assertEquals(listOf("You change limits and media rules in Alfonso on studio."), usual.getValue("Changing limits"))

        val other = explained(
            What.About("", noLimits = true, listOf(attic, WhichComputer(null, null))), What.AtLimit(AtLimit.Refuses), What.WhenUnreachable(WhenUnreachable.KeepsGoing, true),
            What.Computer(attic, Reported.Nothing, listOf(Difference.AtLimit(AtLimit.Refuses, AtLimit.AsksFirst), Difference.TimeZone("", "Europe/Madrid"))),
            What.AboutMedia(acrossComputers = null, unreadable = 0, isUnreadable = false),
        )
        assertEquals("No general spending limits are set on studio. Media rules are separate.", other.getValue("Whose limits these are").first())
        assertEquals("The time zone for days and months isn’t known.", other.getValue("Whose limits these are").last())
        assertEquals(1, other.getValue("At a limit").size)
        assertEquals(listOf("Limits are checked with the last totals reported for this period."), other.getValue("If other computers can’t be reached"))
        assertEquals(
            listOf("attic · At a limit, it asks you first.", "attic · Its days and months follow Central European Time.", "Another computer · Something is set differently there, and this app can’t show what."),
            other.getValue("Differences between computers"),
        )
        assertEquals(listOf("These rules apply on studio. Voice messages, dictation and calls don’t count."), other.getValue("Generated media"))
    }

    @Test
    fun `a computer with other settings says so in its row, and one without a row above`() {
        val attic = WhichComputer(null, "attic")
        fun row(vararg differs: Difference) = budgets.differ(What.Computer(attic, Reported.At(now), differs.toList())).map(Finished::text)
        assertEquals(emptyList<String>(), row())
        assertEquals(listOf("Its limits are different"), row(Difference.Limits))
        assertEquals(listOf("Its rules are different"), row(Difference.Something, Difference.AtLimit(AtLimit.Refuses, AtLimit.AsksFirst)))
        val about = What.About("Europe/Madrid", false, listOf(attic))
        assertEquals(listOf("Limits differ on attic"), budgets.differ(InventedBudgets.shown(about)).map(Finished::text))
        assertEquals(emptyList<String>(), budgets.differ(InventedBudgets.shown(about, What.Computer(attic, Reported.At(now), listOf(Difference.Limits)))).map(Finished::text))
    }

    @Test
    fun `only what may be wrong with an amount stands beside it`() {
        fun note(note: Note) = budgets.note(note)?.let(Finished::text)
        assertEquals("1 call has no price yet", note(Note.NotPriced(1)))
        assertEquals("208 calls have no price yet", note(Note.NotPriced(208)))
        assertEquals("This report counts for today but not for this month.", note(Note.CountsOnlyFor(Span.Day)))
        assertNull(note(Note.HeldToday(1)))
        assertNull(note(Note.Parts(Span.Day, 1, 1, 1)))
        assertNull(note(Note.IncludesLastReport))
    }

    // ---- Sign-ins ----

    @Test
    fun `what a plan costs, and what a choice takes away`() {
        val words = SignInWords(utc)
        fun price(period: String?) = Finished.text(words.price(PlanChoice("max", "Max 20x", "Anthropic", Price("USD", 2, 20_000, period), false, false))!!)
        assertEquals("Anthropic, $200.00 a month", price("month"))
        assertEquals("Anthropic, $200.00 a year", price("year"))
        assertEquals("Anthropic, $200.00 for each “fortnight”", price("fortnight"))
        assertEquals("Anthropic, $200.00", price(null))
        fun loses(amount: String, unit: String) = words.costs(CostChoice(Cost.PayPerUse, false, true, Allowance(amount, unit), false)).map(Finished::text)
        assertEquals(listOf("Saving removes the $5.00 monthly allowance."), loses("5", "usd"))
        assertEquals(listOf("Saving removes the monthly allowance of 1,000 requests."), loses("1000", "request"))
        assertEquals(listOf("Saving removes the monthly allowance of 1 request."), loses("1.0", "request").map { it.replace("1.0", "1") })
        assertEquals(listOf("Saving removes the monthly allowance of 3 “minutes”."), loses("3", "minutes"))
        assertEquals("what isn't a number has no words", emptyList<String?>(), loses("a lot", "request"))
        val units = listOf("token", "second", "character", "image", "result", "video", "utf8_byte", "utf16_unit")
        for (unit in units) for (amount in listOf("1", "2")) assertEquals(1, loses(amount, unit).size)
    }

    // ---- The history of answers, and whether it's you ----

    @Test
    fun `when something was answered`() {
        val at = at("2026-12-24T13:47:09Z")
        assertEquals("13:47", Finished.text(HistoryWords.time(at, utc)))
        assertEquals("24 December 2026, 13:47:09", Finished.text(HistoryWords.exactly(at, utc)))
    }

    @Test
    fun `a computer asks`() {
        val sheet = examples.sheet!!.copy(askedBy = "Approvals", endsAt = now + 281 * SECOND, approve = Approve.Works)
        assertEquals("Approvals on studio asks:", Finished.text(VerifyWords.asks(sheet, studio)))
        assertEquals("Expires in 4:41.", Finished.text(VerifyWords.expires(sheet, now)))
        assertEquals("the time left is never less than it says", "Expires in 0:01.", Finished.text(VerifyWords.expires(sheet, now + 281 * SECOND - 1)))
        assertNull(VerifyWords.expires(sheet, now + 281 * SECOND))
        assertEquals("Approve", Finished.text(VerifyWords.approve(sheet)!!))
        assertEquals("Delete the history on studio?", Finished.text(VerifyWords.check(CheckFor.DeleteHistory(studio))))
        assertEquals("Verify it’s you | Run “Forget old notes”?", Finished.text(VerifyWords.checkToRun("Forget old notes")))
    }

    // ---- What one line has room for ----

    /** The buttons and marks for which the pictures have a single line, on a phone 360 wide. Longer words would be cut or wrap. */
    @Test
    fun `short words are short`() {
        val most = mapOf(
            "flow_pause" to 12, "flow_resume" to 12, "flow_remove" to 12, "flow_remove_yes" to 12, "flow_removing" to 14, "flows_title" to 12,
            "budget_mark_refuses" to 14, "budget_mark_asks" to 14, "open_card" to 14, "budget_today" to 12,
            "budget_this_month" to 12, "budget_month" to 9, "secret_kind_key" to 12, "secret_kind_login" to 12,
            "secret_kind_sudo" to 18, "secret_save" to 10, "sign_in_save" to 10, "quota_hold" to 24, "quota_hold_again" to 24, "verify_approve" to 10,
            "verify_scroll" to 30, "verify_close_without" to 30, "history_allowed_now" to 14, "history_title" to 14, "history_all_fonsos" to 14,
        )
        for ((key, letters) in most) {
            val sentence = Finished.all.getValue(key to null)
            assertTrue("$key: “$sentence” has ${sentence.length} letters, and there's room for $letters", sentence.length <= letters)
        }
    }
}
