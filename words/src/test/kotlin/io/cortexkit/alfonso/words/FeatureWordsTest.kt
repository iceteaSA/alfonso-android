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
import io.cortexkit.alfonso.bridge.automations.Fires
import io.cortexkit.alfonso.bridge.automations.FiresOn
import io.cortexkit.alfonso.bridge.automations.KeyNeeded as FlowKey
import io.cortexkit.alfonso.bridge.automations.LastRun
import io.cortexkit.alfonso.bridge.automations.Makers
import io.cortexkit.alfonso.bridge.automations.Name
import io.cortexkit.alfonso.bridge.automations.NamePart
import io.cortexkit.alfonso.bridge.automations.Offer
import io.cortexkit.alfonso.bridge.automations.Outcome as FlowOutcome
import io.cortexkit.alfonso.bridge.automations.ParamKind
import io.cortexkit.alfonso.bridge.automations.PersonaName
import io.cortexkit.alfonso.bridge.automations.Question as FlowQuestion
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.Sheet as OneFlowSheet
import io.cortexkit.alfonso.bridge.automations.Standing as FlowStanding
import io.cortexkit.alfonso.bridge.automations.TheirWords
import io.cortexkit.alfonso.bridge.budgets.Amount as Spent
import io.cortexkit.alfonso.bridge.budgets.AtLimit
import io.cortexkit.alfonso.bridge.budgets.ShortList as Folded
import io.cortexkit.alfonso.bridge.budgets.Outcome
import io.cortexkit.alfonso.bridge.budgets.Reported
import io.cortexkit.alfonso.bridge.budgets.Span
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.bridge.budgets.WhichComputer
import io.cortexkit.alfonso.bridge.budgets.Who
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.BudgetsPage
import io.cortexkit.alfonso.bridge.features.HistoryPage
import io.cortexkit.alfonso.bridge.features.JourneyPage
import io.cortexkit.alfonso.bridge.features.MakeupPreviewPage
import io.cortexkit.alfonso.bridge.features.QuotasPage
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.features.SignInsPage
import io.cortexkit.alfonso.bridge.features.VerifyPage
import io.cortexkit.alfonso.bridge.features.WorkerPage
import io.cortexkit.alfonso.bridge.history.By
import io.cortexkit.alfonso.bridge.history.Device
import io.cortexkit.alfonso.bridge.history.DeviceKind
import io.cortexkit.alfonso.bridge.history.Effect
import io.cortexkit.alfonso.bridge.history.Given
import io.cortexkit.alfonso.bridge.history.Named
import io.cortexkit.alfonso.bridge.history.Row as HistoryRow
import io.cortexkit.alfonso.bridge.history.What as HistoryWhat
import io.cortexkit.alfonso.bridge.history.Who as HistoryWho
import io.cortexkit.alfonso.bridge.permissions.ComputerName as PermissionComputer
import io.cortexkit.alfonso.bridge.permissions.Place
import io.cortexkit.alfonso.bridge.permissions.PlaceState
import io.cortexkit.alfonso.bridge.permissions.Seen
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
        AutomationKey(ComputerKey("k"), "f"), null, name("Remind Juniper at ", "2026-12-24T18:00:00Z"), null, null, emptyList(), reaches, installedBy = null, installerName = null, standing, false, 3,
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
        assertEquals("Uninstall “Remind Juniper at 18:00”? | It stops running on home-pc. Its history stays.", Finished.text(flows.question(question, now)))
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
    fun `after a move a flow says how it stands and why`() {
        fun sheet(standing: FlowStanding) = OneFlowSheet(
            card(standing), home, CameFrom.NotKnown, Fires(FiresOn.AsItSays, null), false, null, emptyList(), null, FlowDetails.NotYet, null,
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
        fun text(what: What) = words.text(what, shown, now).map { Finished.text(it.words) }
        val juniper = What.Reached(Who.Fonso(null, "Juniper"), Span.Day, InventedBudgets.dollars(5), at("2026-12-24T14:02:00Z"), Outcome.Waits(ComputerKey("k"), "c"))
        assertEquals("Juniper reached its daily limit of $5.00.", title(juniper))
        assertEquals(listOf("Today 14:02 · Waiting for your answer"), text(juniper))
        assertEquals(listOf("Yesterday 22:41 · Refused"), text(juniper.copy(at = at("2026-12-23T22:41:00Z"), outcome = Outcome.Refused)))
        assertEquals("“Harbour” reached its monthly limit of $5.00.", title(juniper.copy(whose = Who.Project("Harbour"), span = Span.Month)))
        fun computer(report: Reported) = text(What.Computer(WhichComputer(null, "home-pc"), report, emptyList())).single()
        assertEquals("Reported today at 14:02", computer(Reported.At(at("2026-12-24T14:02:00Z"))))
        assertEquals("Out of date · Last report today at 09:12", computer(Reported.OutOfDate(at("2026-12-24T09:12:00Z"))))
        val about = What.About("Europe/Madrid", noLimits = false, emptyList())
        assertEquals("Days and months follow Central European Time.", text(about).last())
        assertEquals("14 more haven’t spent this month", title(What.More(Folded.Fonsos, 14, false)))
        assertEquals("1 more hasn’t spent this month", title(What.More(Folded.Fonsos, 1, false)))

        fun amount(spent: Long?, limit: Long?, what: What = What.Overall) =
            Spent(spent, limit, false, null).let { listOfNotNull(words.amount(it, what), words.limit(it, what)).joinToString(" ", transform = Finished::text) }
        assertEquals("$14.20 of $25.00", amount(14_200_000_000, InventedBudgets.dollars(25)))
        assertEquals("$71.90 no limit", amount(71_900_000_000, null))
        assertEquals("nobody has reported it, so it's no 0", "— of $25.00", amount(null, InventedBudgets.dollars(25)))
        assertEquals("the part of a computer has no limit", "$1.60", amount(1_600_000_000, null, What.Computer(WhichComputer(null, null), Reported.Nothing, emptyList())))
        assertEquals("$25.00", amount(null, InventedBudgets.dollars(25), What.EveryFonso))
        assertEquals("At its limit", Finished.text(words.mark(AtLimit.Refuses)))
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
    fun `who has answered, and from where`() {
        val words = HistoryWords(utc)
        fun by(by: By) = Finished.text(words.by(examples.historyRow!!.copy(by = by)))
        assertEquals("this phone", by(By.You(Device.ThisPhone)))
        assertEquals("Alfonso on studio", by(By.You(Device.AlfonsoOn("studio"))))
        assertEquals("on a computer one answers in the app", "Alfonso on Laptop", by(By.You(Device.Other("Laptop", DeviceKind.Computer))))
        assertEquals("Mila’s tablet", by(By.You(Device.Other("Mila’s tablet", DeviceKind.NotKnown))))
        assertEquals("a device that’s no longer paired", by(By.You(Device.NoLongerPaired(null, DeviceKind.Phone))))
        assertEquals("by Cedar", by(By.Fonso(Named(FonsoId("c"), "Cedar"))))
        assertEquals("It isn’t known what was answered", Finished.text(words.answer(Given(Effect.NotKnown, null))))
        assertEquals("24 December 2026, 13:47:09", utc.toTheSecond(at("2026-12-24T13:47:09Z")))
    }

    @Test
    fun `nobody has asked for what was given on the page of the permissions`() {
        val words = HistoryWords(utc)
        fun got(vararg names: String) =
            Finished.text(words.asker(examples.historyRow!!.copy(who = HistoryWho.NotNamed, what = HistoryWhat.PermissionGiven, forWhom = names.map { Named(FonsoId(it), it) }))!!)
        assertEquals("On the Permissions page", got())
        assertEquals("Cedar", got("Cedar"))
        assertEquals("Cedar and Marble", got("Cedar", "Marble"))
        assertEquals("Cedar and 3 others", got("Cedar", "Marble", "Juniper", "Wren"))
    }

    @Test
    fun `a computer asks`() {
        val sheet = examples.sheet!!.copy(askedBy = "Approvals", endsAt = now + 281 * SECOND, approve = Approve.Works)
        assertEquals("Approvals on studio asks:", Finished.text(VerifyWords.asks(sheet, studio)))
        assertEquals("Expires in 4:41.", Finished.text(VerifyWords.expires(sheet, now)))
        assertEquals("the time left is never less than it says", "Expires in 0:01.", Finished.text(VerifyWords.expires(sheet, now + 281 * SECOND - 1)))
        assertNull(VerifyWords.expires(sheet, now + 281 * SECOND))
        assertEquals("Approve with your fingerprint", Finished.text(VerifyWords.approve(sheet, Means.Fingerprint)!!))
        assertEquals("Delete the history on studio?", Finished.text(VerifyWords.check(CheckFor.DeleteHistory(studio))))
        assertEquals("Verify it’s you | Run “Forget old notes”?", Finished.text(VerifyWords.checkToRun("Forget old notes")))
    }

    // ---- Permissions ----

    @Test
    fun `a permission that doesn't count on a computer yet`() {
        fun waits(waiting: Waiting?) =
            PermissionWords.waiting(Place(PermissionComputer(ComputerKey("k"), "home-pc", null), Seen.WithTheList, PlaceState.Allowed, null, waiting, true, null, readProblem = null))
        assertEquals("Needs your confirmation on home-pc", Finished.text(waits(Waiting.NeedsCheck)!!))
        assertEquals("Doesn’t count on home-pc yet", Finished.text(waits(Waiting.Other)!!))
        assertNull(waits(null))
    }

    // ---- What one line has room for ----

    /** The buttons and marks for which the pictures have a single line, on a phone 360 wide. Longer words would be cut or wrap. */
    @Test
    fun `short words are short`() {
        val most = mapOf(
            "flow_pause" to 12, "flow_resume" to 12, "flow_uninstall" to 12, "flow_uninstalling" to 14, "flows_title" to 12, "flows_templates" to 10,
            "flows_filter_failed" to 12, "budget_mark_refuses" to 14, "budget_mark_asks" to 14, "open_card" to 14, "budget_today" to 12,
            "budget_this_month" to 12, "perm_confirm" to 14, "perm_again" to 14, "secret_kind_key" to 12, "secret_kind_login" to 12,
            "secret_kind_sudo" to 18, "secret_save" to 10, "sign_in_save" to 10, "quota_hold" to 24, "quota_hold_again" to 24, "verify_approve" to 10,
            "verify_scroll" to 30, "verify_close_without" to 30, "history_allowed_now" to 14, "history_title" to 14, "history_all_fonsos" to 14,
        )
        for ((key, letters) in most) {
            val sentence = Finished.all.getValue(key to null)
            assertTrue("$key: “$sentence” has ${sentence.length} letters, and there's room for $letters", sentence.length <= letters)
        }
    }
}
