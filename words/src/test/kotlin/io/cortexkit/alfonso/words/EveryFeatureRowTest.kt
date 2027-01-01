package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.MemberComputer
import io.cortexkit.alfonso.bridge.VaultCode
import io.cortexkit.alfonso.bridge.automations.Action
import io.cortexkit.alfonso.bridge.automations.AsksFor
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.Details
import io.cortexkit.alfonso.bridge.automations.Fires
import io.cortexkit.alfonso.bridge.automations.FiresOn
import io.cortexkit.alfonso.bridge.automations.Head
import io.cortexkit.alfonso.bridge.automations.LastRuns
import io.cortexkit.alfonso.bridge.automations.NamePart
import io.cortexkit.alfonso.bridge.automations.Need
import io.cortexkit.alfonso.bridge.automations.ParamKind
import io.cortexkit.alfonso.bridge.automations.Sheet as FlowSheet
import io.cortexkit.alfonso.bridge.automations.Shows as FlowShows
import io.cortexkit.alfonso.bridge.automations.TemplateCard
import io.cortexkit.alfonso.bridge.automations.TheirWords
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.budgets.CheckState
import io.cortexkit.alfonso.bridge.budgets.Section
import io.cortexkit.alfonso.bridge.budgets.What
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
import io.cortexkit.alfonso.bridge.journey.Busy
import io.cortexkit.alfonso.bridge.journey.Card as MoveCard
import io.cortexkit.alfonso.bridge.journey.CardState
import io.cortexkit.alfonso.bridge.journey.Costs
import io.cortexkit.alfonso.bridge.journey.List as Computers
import io.cortexkit.alfonso.bridge.journey.Refusal
import io.cortexkit.alfonso.bridge.journey.Says
import io.cortexkit.alfonso.bridge.journey.Start
import io.cortexkit.alfonso.bridge.journey.StartState
import io.cortexkit.alfonso.bridge.journey.StepIs
import io.cortexkit.alfonso.bridge.journey.StepNote
import io.cortexkit.alfonso.bridge.journey.Stop
import io.cortexkit.alfonso.bridge.journey.Target
import io.cortexkit.alfonso.bridge.quotas.AccountRow
import io.cortexkit.alfonso.bridge.quotas.Blocked
import io.cortexkit.alfonso.bridge.quotas.Button
import io.cortexkit.alfonso.bridge.quotas.ProviderRefusal
import io.cortexkit.alfonso.bridge.quotas.ResetOutcome
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.secrets.At
import io.cortexkit.alfonso.bridge.secrets.Ended
import io.cortexkit.alfonso.bridge.secrets.Holder
import io.cortexkit.alfonso.bridge.secrets.Lasts
import io.cortexkit.alfonso.bridge.secrets.ReportQuestion
import io.cortexkit.alfonso.bridge.secrets.ReportState
import io.cortexkit.alfonso.bridge.secrets.ReportedBy
import io.cortexkit.alfonso.bridge.secrets.ReportedComputer
import io.cortexkit.alfonso.bridge.secrets.ReportedScope
import io.cortexkit.alfonso.bridge.secrets.Said
import io.cortexkit.alfonso.bridge.secrets.AddressTrouble
import io.cortexkit.alfonso.bridge.secrets.FormPage
import io.cortexkit.alfonso.bridge.secrets.Kept
import io.cortexkit.alfonso.bridge.secrets.LinkTrouble
import io.cortexkit.alfonso.bridge.secrets.OnOther
import io.cortexkit.alfonso.bridge.secrets.Page as SecretList
import io.cortexkit.alfonso.bridge.secrets.PlaceKind
import io.cortexkit.alfonso.bridge.secrets.PlaceTrouble
import io.cortexkit.alfonso.bridge.secrets.Row as SecretRow
import io.cortexkit.alfonso.bridge.secrets.Saving
import io.cortexkit.alfonso.bridge.secrets.SecretKind
import io.cortexkit.alfonso.bridge.secrets.Sheet as SecretSheet
import io.cortexkit.alfonso.bridge.secrets.TextTrouble
import io.cortexkit.alfonso.bridge.secrets.ValueTrouble
import io.cortexkit.alfonso.bridge.secrets.Why
import io.cortexkit.alfonso.bridge.signins.GroupKind
import io.cortexkit.alfonso.bridge.signins.SheetShows
import io.cortexkit.alfonso.bridge.signins.Shows as SignInShows
import io.cortexkit.alfonso.bridge.signins.What as SignInWhat
import io.cortexkit.alfonso.bridge.worker.Action as WorkerAction
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Everything that the pages beside the core can give gets its words, as [EveryRowTest] has it for the core's own.
 *
 * Each test plays invented pages, and then writes every sentence of its page into a file below `target/gradle/words/written`, for
 * somebody who wants to read them.
 */
class EveryFeatureRowTest {
    /** Asks for the words of whole pages, and keeps one example of each sentence that a function has said. */
    private open class Reads : RowChecks(seed = 3), FeatureExamples.Taker {
        /** By the key of the sentence and, for a plural, whether it was one. */
        val examples = HashMap<String, String>()

        override fun said(sentence: Sentence) {
            val key = Finished.keyOf(sentence)
            if (key !in examples) examples[key] = Finished.write(readable(sentence))
        }

        /** The names of the examples are no names that anybody could read, so the file has marks in their places. */
        private fun readable(sentence: Sentence): Sentence = sentence.copy(with = sentence.with.map(::readable))
        private fun readable(filling: Filling): Filling = when (filling) {
            is Filling.Name, is Filling.Quoted, is Filling.Reported, is Filling.Plain, is Filling.Folder -> Filling.Name("‹…›")
            is Filling.Pieces -> Filling.Name("‹…›")
            is Filling.Listed -> filling.copy(items = filling.items.map(::readable))
            is Filling.Span, is Filling.Relative -> filling
            is Filling.Words -> Filling.Words(readable(filling.sentence))
            is Filling.Number, is Filling.Decimal, is Filling.Amount, is Filling.Time, is Filling.Language, is Filling.Exact, is Filling.LocalNumber -> filling
        }

        fun problems() = wrong.values.joinToString("\n")

        protected fun computer(key: ComputerKey): ComputerName? = if (key.text.hashCode() % 2 == 0) ComputerName("studio", null) else null

        override fun automations(page: AutomationsPage) {}
        override fun budgets(page: BudgetsPage) {}
        override fun computerDevices(page: ComputerDevicesPage) {}
        override fun history(page: HistoryPage) {}
        override fun journey(page: JourneyPage) {}
        override fun makeupPreview(page: MakeupPreviewPage) {}
        override fun quotas(page: QuotasPage) {}
        override fun secrets(page: SecretsPage) {}
        override fun signIns(page: SignInsPage) {}
        override fun verify(page: VerifyPage) {}
        override fun worker(page: WorkerPage) {}
    }

    // ---- Flows ----

    private class FlowsRead : Reads() {
        init {
            // Random limits can be too large to express in milliseconds. Exercise both labels explicitly.
            val words = FlowWords({ null }, ::computer, utc)
            for (seconds in listOf(null, 12_000L)) {
                val whenToRun = AsksFor(TheirWords("When"), ParamKind.Moment(seconds), true)
                ours(words.asksFor(whenToRun).label)
            }
            // Hardly any random number is a round span.
            for (seconds in listOf(180L, 7_200L, 172_800L)) ours { words.fires(Fires(FiresOn.Every(seconds), null), it) }
        }

        override fun automations(page: AutomationsPage) {
            val words = FlowWords({ id -> page.fonsos.find { it.id == id }?.name }, ::computer, utc)
            Action.entries.forEach {
                ours(words.action(it))
                ours(words.note(it))
            }
            ours(words.removes)
            ours(words.filter(page.fonsos.map { it.name }, page.workspaces.map { it.name }))
            for (line in page.lines) when (val shows = line.shows) {
                is FlowShows.Kind, is FlowShows.Heading -> {}
                is FlowShows.Automation -> {
                    card(shows.card, words)
                    Need.entries.forEach { need -> ours { words.need(shows.card, need, it) } }
                }
                is FlowShows.Template -> template(shows.templateCard, words)
                is FlowShows.Removed -> {
                    ours(words.removed(shows.removedOn))
                    ours(words.more(shows.removedOn.more))
                }
            }
            when (val head = page.facts.head) {
                is Head.Template -> head.templatePage?.let { its ->
                    template(its.card, words)
                    for (asks in its.asksFor) {
                        ours(words.asksFor(asks).label)
                        ours(words.optional(asks))
                    }
                }
                is Head.All, is Head.Kind, is Head.Paused, is Head.Templates, is Head.Removed -> {}
            }
            page.facts.checkedAt?.let { at -> ours { words.checked(at, it) } }
            page.facts.notes.forEach { note -> headed { words.note(note, it) } }
            page.facts.empty?.let { empty ->
                ours(words.empty(empty, page.view))
                // Few examples have nothing typed.
                (page.view as? View.All)?.let { ours(words.empty(empty, it.copy(search = ""))) }
            }
            page.sheet?.let { sheet(it, words) }
        }

        private fun card(card: Card, words: FlowWords) {
            ours { words.name(card.name, it) }
            card.name.parts.forEach { part -> if (part is NamePart.At) ours { words.moment(part.at, it) } }
            ours { words.line(card, it) }
            ours(words.installedBy(card))
            ours(words.reaches(card.reaches))
            card.version?.let { ours(words.version(it)) }
            ours { words.inShort(card, it) }
            ours(words.whyDecision(card))
            card.update?.let {
                ours(words.update(it))
                ours(words.updateInShort(it))
            }
            card.hold?.let { hold -> headed { words.hold(hold, card.key.computer, it) } }
            card.tapped?.let { ours(words.tapped(it, card.key.computer)) }
        }

        private fun template(card: TemplateCard, words: FlowWords) {
            ours(words.made(card))
            ours(words.makers(card.makers))
        }

        private fun sheet(sheet: FlowSheet, words: FlowWords) {
            card(sheet.card, words)
            ours(words.moved(sheet))
            ours { words.cameFrom(sheet, it) }
            ours(words.reachesLabel(sheet.card.reaches))
            ours(words.setUpBy(sheet)?.name)
            (sheet.runs?.says as? LastRuns.Ran)?.lastFailure?.let { at -> ours { words.lastFailure(at, it) } }
            ours { words.fires(sheet.fires, it) }
            for (stop in words.stops(sheet, moment()).indices) ours { words.stops(sheet, it).getOrNull(stop) }
            ours(words.keptBy(sheet))
            for (key in sheet.keys) {
                ours(words.key(key))
                ours { words.addKey(key, it) }
                ours { words.keyUntil(key, it) }
            }
            ours(words.details(sheet))
            sheet.asking?.let { question ->
                headed { words.question(question, it) }
            }
            val full = (sheet.details as? Details.Here)?.full ?: return
            ours(words.unreadable(full))
            for (run in full.runs) {
                ours(words.outcome(run))
                ours(words.began(run.began))
                ours { words.age(run, it) }
            }
            for (install in full.installs) {
                ours(words.install(install, sheet.computer))
                behind(words.asked(install))
                ours { words.age(install, it) }
            }
        }
    }

    @Test
    fun `flows`() = read(
        "flows", FlowsRead(), setOf("flows_", "flow_", "template_"),
        labels = setOf(
            "flows_title", "flows_search", "flow_came_from", "flow_stops", "flow_computer",
            "flow_current_version", "flow_version_label", "flow_what_changed", "flow_what_it_does", "flow_when", "flow_set_up_by", "flow_last_failure", "flow_all_runs", "flow_more", "flow_needs_you", "flow_installs", "flow_manifest",
            "flow_key_needed", "flow_template", "template_asks_for", "template_newest",
            // The moments of the examples lie far from now. FeatureWordsTest has one of today.
            "flow_failed_at",
            // Texts writes this separator before Android 13; WordsTest exercises that list formatter directly.
            "flow_or",
            // The examples have no names of services and events that exist, and no zones. FeatureWordsTest has these.
            "flow_on_feedback", "flow_on_proposal", "flow_on_review", "flow_daily", "flow_weekdays", "flow_weekly", "flow_in_zone",
            // Its Fonso has a name in no example of a moved flow. FeatureWordsTest has it.
            "flow_moved_here",
        ),
    )

    // ---- Quotas ----

    private class QuotasRead : Reads() {
        override fun quotas(page: QuotasPage) {
            val words = QuotaWords(::computer, utc)
            ours(words.state(page.list.state))
            ours(words.old(page.list.refreshFailed))
            for (tile in page.list.tiles) {
                ours(words.ring(tile.shows))
                ours(words.below(tile.shows))
            }
            for (card in page.list.cards) {
                ours(words.accounts(card))
                for (together in card.together) {
                    ours(words.together(together))
                    ours(words.left(together))
                }
                card.accounts.forEach { row(it, words) }
            }
            ours(words.notThereYet())
            val account = page.open?.page ?: return
            row(account.row, words)
            ours(words.standing(account))
            ours { words.read(account, it) }
            ours { words.refresh(account.row.age, it) }
            behind(words.whyNot(account.row.age))
            ours(words.on(account))
            ours(words.spoken(account))
            val resets = account.resets ?: return
            ours(words.available(resets))
            ours(words.byItself(account, resets))
            ours { words.expiries(resets, it) }
            // A blocked row only names the computer if another row is waiting for its answer.
            resets.rows.firstOrNull()?.let { row ->
                val blocked = row.copy(button = Button.Blocked(Blocked.ByAnother))
                val waiting = row.copy(button = Button.HoldAgain(account.readBy))
                val two = account.copy(resets = resets.copy(rows = listOf(blocked, waiting)))
                ours { words.below(blocked, two, it) }
            }
            for (row in resets.rows) {
                ours(words.kind(row))
                ours(words.kindNote(row))
                ours { words.expires(row, it) }
                row.button?.let { ours(words.button(it)) }
                ours { words.below(row, account, it) }
                ours { words.below(row.copy(available = 1, kind = null), account, it) }
                row.outcome?.let { outcome -> outcomes(outcome).forEach { one -> ours { words.outcome(one, account, it) } } }
            }
        }

        /** The one of the example, and those that hardly any example has. */
        private fun outcomes(outcome: ResetOutcome): List<ResetOutcome> = when (outcome) {
            is ResetOutcome.ProviderRefused -> ProviderRefusal.entries.map { outcome.copy(why = it) } + outcome.copy(why = ProviderRefusal.Plain, said = "No.")
            is ResetOutcome.RecentlyReset -> listOf(
                outcome, ResetOutcome.RecentlyReset(lastResetAt = 0, cooldownUntil = null, againAt = 1_800_000), outcome.copy(cooldownUntil = null), outcome.copy(lastResetAt = null, cooldownUntil = null), outcome.copy(cooldownUntil = null, againAt = null),
            )
            else -> listOf(outcome)
        }

        private fun row(row: AccountRow, words: QuotaWords) {
            ours(words.person(row))
            ours(words.savedShort(row))
            ours(words.savedSpoken(row))
            ours { words.age(row.age, it) }
            ours { words.age(row.age, it, includesWhy = false) }
            for (limit in row.limits) {
                ours(words.limit(limit.name))
                ours { words.used(limit, it) }
                ours { words.startsOver(limit, it) }
            }
            row.unmetered.forEach { ours(words.charge(it)) }
            for (credit in row.credit) {
                ours(words.credit(credit))
                ours { words.creditNote(credit, it) }
            }
        }
    }

    @Test
    fun `quotas`() = read(
        "quotas", QuotasRead(), setOf("quotas_", "quota_"),
        labels = setOf(
            "quotas_title", "quotas_limits", "quotas_pools", "quotas_credit_heading", "quotas_saved_resets", "quotas_reading_heading", "quotas_plan",
            "quotas_read", "quotas_refresh", "quotas_why", "quotas_on", "quotas_see_budgets",
        ),
    )

    // ---- Budgets ----

    private class BudgetsRead : Reads() {
        override fun budgets(page: BudgetsPage) {
            val words = BudgetWords({ page.computers[it] }, utc)
            val shown = page.page.shown
            ours(words.reading())
            Section.entries.forEach { ours(words.section(it)) }
            page.page.cannotRead?.let { cannot ->
                for (last in setOf(shown, null)) headed { words.cannotRead(cannot, last, it) }
            }
            shown?.let { reply ->
                ours { words.read(reply, it) }
                // What a rule is called and which computers have a row of their own depends on the other rows.
                val fewer = reply.copy(rows = reply.rows.filter { it.what !is What.Computer && it.what !is What.Fonso && it.what !is What.MediaRule })
                for (one in listOf(reply, fewer)) {
                    words.differ(one).forEach(::ours)
                    one.rows.mapNotNull { words.rule(it, one) }.forEach { rule -> (rule.values + rule.name).forEach(::ours) }
                    // The zone and the missing limits are said once for each page, and the examples have all of them in one.
                    for (about in one.rows.filter { it.what is What.About }) {
                        words.explained(one.copy(rows = one.rows.filter { it === about || it.what !is What.About })).forEach { (it.lines + it.title).forEach(::ours) }
                    }
                }
                ours(words.noLimit())
                for (row in reply.rows) {
                    ours(words.title(row.what, reply))
                    ours(words.second(row.what))
                    when (val what = row.what) {
                        is What.Computer -> {
                            ours { words.outOfDate(what.report, it) }
                            words.differ(what).forEach(::ours)
                        }
                        is What.Uncounted -> {
                            ours(words.uncounted(what))
                            ours(words.calls(what))
                        }
                        is What.MediaRule -> ours(words.allows(what.mediaRule.allowance))
                        is What.AboutMedia -> ours(words.hidden(what))
                        is What.Reached -> ours { words.at(what, it) }
                        else -> Unit
                    }
                    row.amounts?.let { amounts ->
                        for (amount in listOf(amounts.today, amounts.month)) {
                            ours(words.spent(amount))
                            ours(words.limitOf(amount))
                        }
                        amounts.mark?.let { ours(words.mark(it)) }
                    }
                    row.notes.forEach { ours(words.note(it)) }
                }
            }
            ours(words.about(page.check))
            ours(words.fonso(page.check))
            ours(words.project(page.check))
            ours(words.state(page.check))
            (page.check.state as? CheckState.Checked)?.kinds?.forEach { kind ->
                ours(words.media(kind.media))
                words.decides(kind).forEach(::ours)
            }
        }
    }

    @Test
    fun `budgets`() {
        val reads = BudgetsRead()
        // The examples can't make a row, so these are written by hand.
        InventedBudgets.pages().forEach(reads::budgets)
        read(
            "budgets", reads, setOf("budgets_", "budget_"),
            labels = setOf(
                "budgets_title", "budget_how", "budget_uncounted_many", "budget_today", "budget_this_month", "budget_month", "budget_no_amount_said", "budget_subscriptions_link",
                "budget_check", "budget_check_fonso", "budget_check_project",
            ),
        )
    }

    // ---- Sign-ins and keys ----

    private class SignInsRead : Reads() {
        fun withoutVault() = ours(OutsideApprovalWords.code(VaultCode.SyncNotReady, null))

        override fun signIns(page: SignInsPage) {
            val words = SignInWords(utc)
            GroupKind.entries.forEach { ours(words.group(it)) }
            for (search in listOf(page.search, "")) ours(words.empty(page.list, search))
            (page.list.notes + page.one?.notes.orEmpty()).forEach { note -> headed { words.note(note, it) } }
            for (row in page.list.groups.flatMap { it.rows } + listOfNotNull(page.row)) {
                ours { words.line(row, it) }
                ours(words.trouble(row))
                ours(words.standing(row.standing, row.names.firstOrNull()))
                row.plan?.let { ours(words.plan(it)) }
                for (line in row.lines) {
                    ours { words.what(line.what, it) }
                    ours(words.onlyHere(line))
                    ours(words.trouble(line, "Claude"))
                    (line.what as? SignInWhat.Copy)?.let { copy ->
                        ours(words.keptOn(copy.home))
                        ours(words.check(copy.check))
                        ours(words.changesOn(copy.home))
                        ours(words.open(copy.home))
                    }
                    line.change?.let { ours(words.change(it, "Claude", line.computer)) }
                }
            }
            page.one?.let { one ->
                ours(words.shows(one))
                one.change?.let { ours(words.change(it, "Claude", one.computer)) }
                (one.shows as? SignInShows.Row)?.details?.let { details ->
                    ours { words.whose(details, one.computer, it) }
                    ours(words.explained(details))
                    ours(words.fix(details, one.computer))
                    ours(words.link(details))
                    ours(words.cost(details))
                    ours(words.withdrawn(details))
                    ours(words.versions(details))
                    ours(words.unnamed(details))
                    ours(words.readOnly(details, one.computer))
                    ours(words.keptOn(details, one.computer))
                    details.actions.forEach { ours(words.action(it, details.name, one.computer)) }
                }
            }
            page.access?.let { ours(words.access(it)) }
            val sheet = page.sheet ?: return
            ours(words.title(sheet))
            when (val shows = sheet.shows) {
                is SheetShows.Plans -> {
                    ours(words.found(shows))
                    for (plan in shows.plans) {
                        ours(words.plan(plan))
                        ours(words.price(plan))
                        ours(words.badge(plan))
                    }
                }
                is SheetShows.Cost -> for (choice in shows.choices) {
                    ours(words.title(choice))
                    ours(words.text(choice))
                    words.costs(choice).forEach(::ours)
                }
                is SheetShows.Versions -> for (version in shows.versions) {
                    headed { words.version(version, it) }
                    ours(words.inUse(version))
                }
                is SheetShows.Over -> ours(words.over(shows.sheetOver))
            }
        }
    }

    @Test
    fun `sign-ins and keys`() = read(
        "sign-ins", SignInsRead().apply { withoutVault() }, setOf("sign_ins_", "sign_in_"),
        labels = setOf(
            "sign_ins_title", "sign_ins_secrets", "sign_ins_search", "sign_ins_connections", "sign_in_services", "sign_in_services_incomplete", "sign_in_as", "sign_in_plan", "sign_in_cost", "sign_in_access", "sign_in_label",
            "sign_in_kept_on", "sign_in_cost_withdrawn", "sign_in_choose_version", "sign_in_let_find", "sign_in_set_plan",
            "sign_in_cost_note", "sign_in_save", "sign_in_versions_intro", "sign_in_versions_outcome", "sign_in_versions_offline", "sign_in_versions_keep",
            // These need an amount or a period that a computer really sends, and the examples have any text there. FeatureWordsTest has them.
            "sign_in_price_month", "sign_in_price_year", "sign_in_loses_dollars", "sign_in_loses_other",
            "sign_in_loses_token_one", "sign_in_loses_token_many", "sign_in_loses_second_one", "sign_in_loses_second_many", "sign_in_loses_character_one", "sign_in_loses_character_many",
            "sign_in_loses_image_one", "sign_in_loses_image_many", "sign_in_loses_request_one", "sign_in_loses_request_many", "sign_in_loses_result_one", "sign_in_loses_result_many",
            "sign_in_loses_video_one", "sign_in_loses_video_many", "sign_in_loses_utf8_one", "sign_in_loses_utf8_many", "sign_in_loses_utf16_one", "sign_in_loses_utf16_many",
        ),
        others = setOf(
            "sign_in_title", "sign_in_text", "sign_in_new", "sign_in_this_phone", "sign_in_change", "sign_in_google", "sign_in_github", "sign_in_apple",
            "sign_in_passkey", "sign_in_email", "sign_in_email_send", "sign_in_way_email", "sign_in_way_passkey", "sign_in_way_other",
        ),
    )

    // ---- Saved keys ----

    private class SecretsRead : Reads() {
        private var coveredSpans = false

        fun remoteComputers() {
            val words = SecretWords({ null }, { null })
            val computer = MemberComputer("fed-computer:01234567", null, null)
            ours(words.reportedOn(computer))
            ours(words.reportedOn(computer.copy(id = "")))
        }

        override fun secrets(page: SecretsPage) {
            val words = SecretWords({ key -> page.computers.find { it.first == key }?.second }, { id -> page.fonsos.find { it.id == id }?.name })
            page.list?.let { list(it, page, words) }
            when (val sheet = page.sheet) {
                null -> {}
                is SecretSheet.Revoke -> {
                    ours(words.title(sheet.revokeQuestion))
                    words.afterwards(sheet.revokeQuestion).forEach(::ours)
                }
                is SecretSheet.RevokeReported -> asks(sheet.reportQuestion, words)
                is SecretSheet.Delete -> {
                    val question = sheet.deleteQuestion
                    ours(words.question(question))
                    val other = MemberComputer("fed-computer:01234567", null, null)
                    ours(words.question(question.copy(ofAnother = other)))
                    ours(words.question(question.copy(ofAnother = other.copy(id = ""))))
                    ours(words.yes(question))
                }
                is SecretSheet.Add -> form(sheet.formPage, page.list, words)
                is SecretSheet.Keep -> {
                    val question = sheet.keepQuestion
                    ours(words.question(question))
                    for (choice in question.computers) {
                        ours(words.name(choice))
                        ours(words.yes(choice))
                        ours(words.state(choice, question))
                    }
                }
                // Everything on it is said by the shared rules, which test their own sentences.
                is SecretSheet.Edit -> Unit
                is SecretSheet.Service -> {
                    ours(words.service(sheet.servicePage))
                    // A service's own page has no kind. The others are here because a rare reason seldom meets the form of a login.
                    for (kind in SecretKind.entries + null) ours(words.saving(sheet.servicePage.saving, sheet.servicePage.computer, kind))
                    for (field in sheet.servicePage.sealed) {
                        ours(words.field(field))
                        field.trouble?.let { ours(words.trouble(it)) }
                    }
                }
            }
        }

        /** What another computer reports, in each form, because an example has few of them. */
        fun reports() {
            val words = SecretWords({ null }, { "Cedar" })
            ours(words.revokesUnknown())
            val laptop = ReportedComputer(MemberComputer("fed-computer:01234567", null, "Laptop"), null)
            val scope = ReportedScope(Lasts.Hour, null, listOf("GET"), true, null, "studio-install")
            val at = At(ComputerKey("k"), "studio")
            for (holder in listOf(Holder.Fonso(FonsoId("cedar"), false), Holder.Fonso(FonsoId("cedar"), true), Holder.Automation("deploy", 2))) {
                asks(ReportQuestion(sheetId(), "deploy-key", holder, laptop, at, true, scope), words)
            }
            ours(words.said(Said(1, "deploy-key", "studio", Ended.RevocationNotStarted)))
        }

        private fun sheetId() = io.cortexkit.alfonso.bridge.secrets.SheetId::class.java.declaredMethods.first { it.name == "box-impl" }.invoke(null, 1L) as io.cortexkit.alfonso.bridge.secrets.SheetId

        private fun asks(question: ReportQuestion, words: SecretWords) {
            ours(words.title(question))
            words.afterwards(question).forEach(::ours)
            question.scope?.let { scope -> ours { words.details(scope, question.holder, it) } }
        }

        private fun reported(by: ReportedBy, list: SecretList, words: SecretWords) {
            ours(words.reportedBy(by))
            ours(words.reportedAbout(by, list))
            ours(words.notPaired(by))
            for (row in by.secrets.flatMap { it.rows }) {
                ours(words.holder(row.holder))
                ours { words.details(row.scope, row.holder, it) }
                for (state in ReportState.entries) ours(words.state(row.copy(state = state), by.computer))
            }
        }

        private fun list(list: SecretList, page: SecretsPage, words: SecretWords) {
            ours(words.kept(list))
            (list.kept as? Kept.NoAgreement)?.list?.forEach { ours(words.says(it)) }
            ours(words.asking(list))
            ours(words.silent(list))
            ours(words.noChanges(list))
            (list.kept as? Kept.At)?.let { kept -> page.cantSign?.let { ours(words.cantSign(it, kept.computer)) } }
            ours(words.list(list))
            ours(words.catchingUp(list))
            list.said.forEach { ours(words.said(it)) }
            val shown = list.list ?: return
            ours(words.canSignIn(null))
            ours(words.empty(list, shown, page.search))
            val none = shown.copy(cards = emptyList(), sshKeys = emptyList(), elsewhere = emptyList(), reported = emptyList(), isEmpty = true)
            ours(words.empty(list, none.copy(isEmpty = false), "harbour"))
            (list.kept as? Kept.At)?.let { at ->
                for (everywhere in listOf(true, false)) ours(words.empty(list.copy(kept = at.copy(everywhere = everywhere)), none, ""))
            }
            ours(words.unreadable(shown))
            for (card in shown.cards) {
                ours(words.kind(card.kind))
                words.used(card.used).forEach(::ours)
                if (card.used is io.cortexkit.alfonso.bridge.secrets.Used.Login) ours(words.canSignIn(card.used))
                words.notes(card, shown).forEach(::ours)
                ours(words.onlyOn(card))
                ours(words.keep(card.keeping.offers))
                card.keeping.change?.let { ours(words.change(it, card)) }
                ours(words.nobody(card))
                ours(words.nobody(card.copy(here = emptyList(), others = emptyList(), unreadable = 0, isCatchingUp = false)))
                ours(words.unreadable(card.unreadable))
                ours(words.delete(card))
                ours(words.notNow(card, shown))
                card.here.forEach { row(it, null, list, words) }
                card.others.forEach { other(it, list, words) }
            }
            shown.sshKeys.forEach { key -> key.rows.forEach { row(it, null, list, words) } }
            shown.elsewhere.forEach { secret -> secret.others.forEach { other(it, list, words) } }
            shown.reported.forEach { reported(it, list, words) }
        }

        private fun other(on: OnOther, list: SecretList, words: SecretWords) {
            ours(words.other(on, list))
            ours(words.only(on))
            ours(words.unreadable(on.unreadable))
            on.rows.forEach { row(it, on, list, words) }
        }

        private fun row(row: SecretRow, on: OnOther?, list: SecretList, words: SecretWords) {
            ours(words.holder(row.holder))
            ours { words.details(row, it) }
            if (!coveredSpans) {
                coveredSpans = true
                val now = 1_798_000_000_000L
                for (span in listOf(3 * MINUTE, 4 * HOUR, 5 * DAY)) {
                    ours(words.details(row.copy(endsAt = now + span, usedAt = now - span, hasEnded = false), now).words)
                }
            }
            ours(words.program(row.program))
            ours(words.state(row, on))
        }

        /** An example has one kind and one place, and few of them have some trouble with it. */
        private fun form(form: FormPage, list: SecretList?, words: SecretWords) {
            for (kind in SecretKind.entries) {
                AddressTrouble.entries.forEach { ours(words.trouble(TextTrouble.Address(it), form.copy(kind = kind))) }
                val rare = listOf(Saving.Editing(Why.NoSeveral), Saving.Editing(Why.Refused), Saving.Editing(Why.NotWritten), Saving.Editing(Why.NoKeyToSeal), Saving.Waits(Why.NoAnswer))
                rare.forEach { ours(words.saving(it, form.computer, kind)) }
            }
            for (place in PlaceKind.entries) for (trouble in listOf(PlaceTrouble.Form, PlaceTrouble.Forbidden)) {
                ours(words.trouble(TextTrouble.Place(trouble), form.copy(place = place)))
            }
            LinkTrouble.entries.forEach { ours(words.trouble(ValueTrouble.Link(it))) }
            for (sentence in listOf(words.nameExample(), words.hostExample(), words.pathExample(), words.linkHint())) ours(sentence)
            for (place in PlaceKind.entries) {
                ours(words.place(place))
                ours(words.placeExample(place))
            }
            SecretKind.entries.forEach { ours(words.kind(it)) }
            ours(words.sealed(form, list))
            ours(words.sites(form))
            ours(words.sudo(form))
            for (trouble in listOf(null, TextTrouble.Address(AddressTrouble.Space))) ours(words.cantSave(form.copy(name = form.name.copy(trouble = trouble), sealed = emptyList())))
            ours(words.certificate(form))
            form.name.trouble?.let { ours(words.trouble(it, form)) }
            for (address in form.addresses) {
                ours(words.anyBelow(address.anyBelow))
                address.address.trouble?.let { ours(words.trouble(it, form)) }
                address.path.trouble?.let { ours(words.trouble(it, form)) }
            }
            form.placeName.trouble?.let { ours(words.trouble(it, form)) }
            for (site in form.sites) site.trouble?.let { ours(words.trouble(it, form)) }
            for (field in form.sealed) {
                ours(words.field(field))
                field.trouble?.let { ours(words.trouble(it)) }
            }
            ours(words.saving(form.saving, form.computer, form.kind))
        }
    }

    @Test
    fun `saved keys`() = read(
        "saved-keys", SecretsRead().apply { remoteComputers(); reports() }, setOf("secrets_", "secret_"),
        labels = setOf(
            "secrets_search", "secret_kind_ssh", "secret_on_others", "secret_only_elsewhere", "secret_flow", "secret_add", "secret_save",
            "secret_name", "secret_name_hint", "secret_used_heading", "secret_add_host", "secret_remove", "secret_place_heading",
            "secret_sites", "secret_add_site", "secret_start_over", "secret_service_get", "secret_service_media_choice", "secret_delete_elsewhere",
            "secret_file_choose", "secret_file_change", "secret_file_not_read",
        ),
        others = setOf("secret_never_seen", "secrets_never_seen", "secret_sent_only", "secret_signs_in", "secret_sudo_on"),
    )

    // ---- Whether it's you ----

    private class VerifyRead : Reads() {
        override fun verify(page: VerifyPage) {
            page.said?.let { ours(VerifyWords.said(it.what, it.computer)) }
            val sheet = page.sheet ?: return
            for (computer in listOf(page.computer, null)) {
                ours(VerifyWords.asks(sheet, computer))
                ours(VerifyWords.cannotShow(sheet, computer))
                ours(VerifyWords.cannotApprove(sheet, computer))
                ours(VerifyWords.waits(sheet, computer))
                sheet.failure?.let { ours(VerifyWords.failure(it, computer)) }
            }
            ours { VerifyWords.expires(sheet, it) }
            ours(VerifyWords.checkCode(sheet))
            ours(VerifyWords.approve(sheet))
            ours(VerifyWords.decline(sheet))
            ours(VerifyWords.close(sheet))
            ours(VerifyWords.scope(sheet))
            // It's no part of a page, but of Android's own.
            ours(VerifyWords.checkToRun("Forget old notes"))
        }
    }

    @Test
    fun `whether it's you`() = read("verify", VerifyRead(), setOf("verify_"), labels = setOf("verify_details"))

    // ---- The history of answers ----

    /** The core has all of its sentences. Only the moments are written here. */
    private class HistoryRead : Reads() {
        override fun history(page: HistoryPage) {
            for (row in page.its.rows) ours(HistoryWords.time(row.at, utc))
            page.answer?.let { ours(HistoryWords.exactly(it.its.at, utc)) }
        }
    }

    @Test
    fun `the history of answers`() = read(
        "history", HistoryRead(), setOf("history_"),
        labels = setOf("history_allowed_now", "history_title", "history_all_fonsos", "history_answer", "history_show_all", "history_over", "history_more", "history_delete_ask"),
    )

    // ---- Moving a Fonso to another computer ----

    private class JourneyRead : Reads() {
        /** These need several things at once that hardly ever meet in the examples: known services beside each other, or one of the rare refusals. */
        fun rare() {
            val words = JourneyWords("Juniper")
            val from = ComputerName("studio", null)
            val busy = listOf(Busy.Writing, Busy.ChatIsOpen, Busy.CannotTell, Busy.With("wernicke"), Busy.Something)
            for (why in busy.map(Refusal::Busy) + Refusal.StillArrives("wernicke")) {
                ours(words.start(Start(from, ComputerName("home-pc", null), StartState.Refused(why))))
            }
            for (to in listOf(ComputerName("home-pc", null), null)) {
                for (why in listOf(Refusal.TargetIsGone, Refusal.NoProjectFolder("Garden"), Refusal.NoWorkspaceFolder("Home"), Refusal.TargetCannotRead("claustrum"), Refusal.TargetCannotRead(null))) {
                    ours(words.start(Start(from, to, StartState.Refused(why))))
                }
            }
            val target = Target("m", null, Says.CannotTakeIt, Costs(false, null, listOf("wernicke", "magic-context")))
            words.costs(target).forEach(::ours)
            words.costs(target.copy(name = ComputerName("home-pc", null))).forEach(::ours)
            val away = MoveCard("move-1", from, null, CardState.Moves(emptyList(), null, Stop.Nothing))
            ours(words.step(StepIs.Waits, true, away))
        }

        override fun journey(page: JourneyPage) {
            val words = JourneyWords(page.name)
            ours(words.title())
            page.its.start?.let { ours(words.start(it)) }
            page.its.stop?.let { ours(words.stopFailed(it)) }
            page.its.sheet?.let { sheet ->
                ours(words.list(sheet.list))
                for (target in (sheet.list as? Computers.Are)?.targets.orEmpty()) {
                    ours(words.name(target))
                    ours { words.says(target.says, it) }
                    ours(words.text(sheet.from, target))
                    words.costs(target).forEach(::ours)
                    ours(words.button(target))
                }
            }
            val card = page.its.card ?: return
            ours(words.cardTitle(card))
            words.end(card).forEach(::ours)
            ours(words.notPaired(card))
            words.losses(card).forEach(::ours)
            val moves = card.state as? CardState.Moves ?: return
            moves.stuck?.let { ours(words.stuck(it, card)) }
            ours(words.stop(moves.stop, card))
            for (step in moves.steps) {
                ours(words.step(step.what, step.note == StepNote.NotConnected, card))
                ours(words.mark(step.mark))
                ours(words.note(step.note, step.mark))
            }
        }
    }

    @Test
    fun `moving to another computer`() = read("journey", JourneyRead().apply { rare() }, setOf("journey_"), labels = setOf("journey_open"))

    // ---- What a persona is made of ----

    private class PersonaRead : Reads() {
        override fun makeupPreview(page: MakeupPreviewPage) {
            val words = MakeupWords(null, page.computer)
            ours(words.preview(page.state))
            ours(words.persona(page.persona))
            ours(SetupWords.persona(page.persona))
        }
    }

    @Test
    fun `what a persona is made of`() = read("persona", PersonaRead(), setOf("makeup_persona_"), labels = emptySet())

    // ---- Pausing and stopping a worker ----

    private class WorkerRead : Reads() {
        private var count = 0

        override fun worker(page: WorkerPage) {
            // Every other page belongs to a Fonso without a name.
            val fonso = "Juniper".takeIf { count++ % 2 == 0 }
            val controls = page.controls
            ours(WorkerWords.state(controls.state, fonso))
            for (action in WorkerAction.entries) ours(WorkerWords.action(action, action == controls.sending))
            controls.notice?.let { ours(WorkerWords.notice(it, fonso, page.computer)) }
            controls.question?.let {
                ours(WorkerWords.loss(it.loss))
                WorkerWords.lossesToMark(it.loss).forEach(::ours)
                ours(WorkerWords.fonsoSees(fonso))
            }
        }
    }

    @Test
    fun `pausing and stopping a worker`() = read(
        "worker", WorkerRead(), setOf("worker_"),
        labels = setOf("worker_confirm_title", "worker_copy_details", "worker_dont_stop", "worker_since", "worker_stop_lose"),
        others = setOf("worker_inside"),
    )

    @Test
    fun `the shared device sentences reach the Android text renderer`() {
        // These are already translated by the shared library, not keys in Android's word list.
        val seen = mutableSetOf<String>()
        fun render(line: io.cortexkit.alfonso.bridge.sentences.Sentence) {
            Finished.write(line.applicationSentence())
        }
        val reader = object : Reads() {
            override fun computerDevices(page: ComputerDevicesPage) {
                page.section?.let { section ->
                    render(section.title)
                    section.lines.forEach(::render)
                    section.rename?.let {
                        listOfNotNull(it.label, it.main, it.noName, it.button?.label, it.why, it.ask, it.text, it.save, it.cancel).forEach(::render)
                        seen += "rename"
                    }
                    for (row in section.rows) {
                        listOfNotNull(row.name, row.button?.label, row.why).forEach(::render)
                        row.details.forEach(::render)
                        seen += "row"
                    }
                    for (link in section.links) {
                        listOfNotNull(link.text, link.button?.label, link.why).forEach(::render)
                        seen += "link"
                    }
                }
                page.confirmation?.let {
                    listOf(it.title, it.yes, it.no).forEach(::render)
                    it.texts.forEach(::render)
                    seen += "confirmation"
                }
                page.outcome?.text?.let { render(it); seen += "outcome" }
            }
        }
        val made = FeatureExamples(3)
        repeat(5_000) { made.next(reader) }
        assertEquals(setOf("rename", "row", "link", "confirmation", "outcome"), seen)
    }

    // ---- What is the same for all pages ----

    /**
     * @param beginnings with which the keys of this page begin.
     * @param others keys of another page that happen to begin in the same way.
     * @param labels those that no function says: a screen takes them from the resources, or another test has them.
     */
    private fun read(name: String, reads: Reads, beginnings: Set<String>, labels: Set<String>, others: Set<String> = emptySet()) {
        val made = FeatureExamples(3)
        val its = Finished.all.filterKeys { (key) -> key !in others && beginnings.any(key::startsWith) }
        val keys = its.keys.map { it.first }.toSet()
        repeat(60_000) { made.next(reads) }
        // Each new feature takes a part of the examples away from the others, so a rare sentence can need more of them.
        for (thousand in 1..300) {
            if (reads.examples.keys.containsAll(keys - labels)) break
            repeat(1_000) { made.next(reads) }
        }
        assertEquals("", reads.problems())
        write(name, its, reads.examples, labels)
        assertEquals("a sentence that no example has reached", emptySet<String>(), keys - reads.examples.keys - labels)
        assertEquals("a function says it after all", emptySet<String>(), labels.intersect(reads.examples.keys))
    }

    private fun write(name: String, its: Map<Pair<String, String?>, String>, examples: Map<String, String>, labels: Set<String>) {
        val lines = its.map { (key, sentence) ->
            val mark = if (key.first in labels) "·" else " "
            val form = key.second?.let { " ($it)" }.orEmpty()
            val example = examples[key.first]?.takeIf { it != sentence && key.second != "one" }?.let { "\n      $it" }.orEmpty()
            "$mark ${key.first}$form\n      $sentence$example"
        }
        Written.file("every-$name", listOf("· stands on the page by itself; a function says all others.", "") + lines)
    }
}
