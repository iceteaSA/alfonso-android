package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.budgets.Allowance
import io.cortexkit.alfonso.bridge.budgets.Amount
import io.cortexkit.alfonso.bridge.budgets.Amounts
import io.cortexkit.alfonso.bridge.budgets.AtLimit
import io.cortexkit.alfonso.bridge.budgets.CannotRead
import io.cortexkit.alfonso.bridge.budgets.CheckPage
import io.cortexkit.alfonso.bridge.budgets.CheckState
import io.cortexkit.alfonso.bridge.budgets.ChosenFonso
import io.cortexkit.alfonso.bridge.budgets.ChosenProject
import io.cortexkit.alfonso.bridge.budgets.ComputerName
import io.cortexkit.alfonso.bridge.budgets.Covers
import io.cortexkit.alfonso.bridge.budgets.Decides
import io.cortexkit.alfonso.bridge.budgets.Difference
import io.cortexkit.alfonso.bridge.budgets.Kind
import io.cortexkit.alfonso.bridge.budgets.ShortList as Folded
import io.cortexkit.alfonso.bridge.budgets.Media
import io.cortexkit.alfonso.bridge.budgets.MediaRule
import io.cortexkit.alfonso.bridge.budgets.Note
import io.cortexkit.alfonso.bridge.budgets.Outcome
import io.cortexkit.alfonso.bridge.budgets.Page
import io.cortexkit.alfonso.bridge.budgets.Per
import io.cortexkit.alfonso.bridge.budgets.Reported
import io.cortexkit.alfonso.bridge.budgets.Row
import io.cortexkit.alfonso.bridge.budgets.RowKey
import io.cortexkit.alfonso.bridge.budgets.Section
import io.cortexkit.alfonso.bridge.budgets.Shown
import io.cortexkit.alfonso.bridge.budgets.SignInName
import io.cortexkit.alfonso.bridge.budgets.Span
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.bridge.budgets.WhenUnreachable
import io.cortexkit.alfonso.bridge.budgets.WhichComputer
import io.cortexkit.alfonso.bridge.budgets.Who
import io.cortexkit.alfonso.bridge.budgets.Why
import io.cortexkit.alfonso.bridge.features.BudgetsPage
import java.time.Instant

/** Pages about money with every kind of row, because the examples of the core can't make a row. */
object InventedBudgets {
    val now = Instant.parse("2026-12-24T14:06:00Z").toEpochMilli()
    private val studio = ComputerName(ComputerKey("studio"), "studio")
    private val names = listOf("Juniper", null)
    private val openRouter = SignInName("openrouter", "OpenRouter", "work")
    private val rules = listOf(
        Allowance.AsksEveryTime, Allowance.Unreadable, Allowance.Limit(dollars(5), Per.Day, dollars(1)), Allowance.Limit(dollars(50), Per.Month, null),
        Allowance.Limit(dollars(2), Per.Once, null),
    )
    private val everybody =
        names.flatMap { listOf(Who.Fonso(null, it), Who.Project(it), Who.Workspace(it)) } + Who.Everyone + Who.Some + Who.SignIn(openRouter) + Who.SignIn(null)

    fun dollars(whole: Long) = whole * 1_000_000_000

    fun shown(vararg rows: What) =
        Shown(studio, now, now, now, true, rows.mapIndexed { place, what -> Row(RowKey("$place"), Section.Overall, what, null, emptyList()) }, null)

    private fun whats(): List<What> = buildList {
        for (isSo in listOf(true, false)) {
            add(What.About(if (isSo) "Europe/Madrid" else "Mars", isSo, listOf(WhichComputer(studio, null), WhichComputer(null, "attic"), WhichComputer(null, null))))
            add(What.Fonso(FonsoId("juniper"), "Juniper", isSo, false))
            add(What.Fonso(FonsoId("wren"), null, false, true))
            add(What.Project("Harbour", if (isSo) "Town" else null, false))
            add(What.Project(null, "Town", true))
            add(What.SignIn(if (isSo) openRouter else openRouter.copy(label = null), false))
            add(What.SignIn(null, true))
            add(What.AboutMedia(isSo, if (isSo) 1 else 2, false))
            add(What.WhenUnreachable(if (isSo) WhenUnreachable.KeepsGoing else WhenUnreachable.StopsPaidWork, true))
        }
        add(What.About("", false, emptyList()))
        add(What.AboutMedia(null, 0, true))
        for (calls in listOf(0L, 1L, 214L)) {
            add(What.Uncounted("a", openRouter, calls))
            add(What.Uncounted("a", null, calls))
            add(What.More(Folded.Fonsos, calls, false))
        }
        add(What.Overall)
        add(What.EveryFonso)
        add(What.NoMediaRule)
        AtLimit.entries.forEach { add(What.AtLimit(it)) }
        val differences = listOf(
            Difference.Limits, Difference.Something, Difference.TimeZone("Europe/Madrid", "Asia/Tokyo"), Difference.TimeZone("Europe/Madrid", "Mars"),
            Difference.AtLimit(AtLimit.Refuses, AtLimit.AsksFirst), Difference.AtLimit(AtLimit.AsksFirst, AtLimit.Refuses),
            Difference.WhenUnreachable(WhenUnreachable.KeepsGoing, WhenUnreachable.StopsPaidWork),
            Difference.WhenUnreachable(WhenUnreachable.StopsPaidWork, WhenUnreachable.KeepsGoing),
        )
        for (report in listOf(Reported.NotSynced, Reported.At(now), Reported.OutOfDate(now - DAY), Reported.Nothing)) {
            add(What.Computer(WhichComputer(null, null), report, differences))
        }
        for (who in everybody) {
            for (span in Span.entries) for (outcome in listOf(Outcome.Refused, Outcome.AskedFirst, Outcome.Waits(studio.key, "card"))) {
                add(What.Reached(who, span, dollars(5), now, outcome))
            }
            for (covers in listOf(Covers.Everything, Covers.Other) + Media.entries.map { Covers.Only(it) }) {
                rules.forEach { add(What.MediaRule(MediaRule(who, covers, it))) }
            }
        }
    }

    private fun notes() = listOf(
        Note.HeldToday(420_000_000), Note.NotPriced(1), Note.NotPriced(3), Note.Parts(Span.Day, dollars(3), dollars(2), dollars(1)),
        Note.CountsOnlyFor(Span.Day), Note.CountsOnlyFor(Span.Month), Note.CountsForNothing, Note.IncludesLastReport,
    )

    private fun checks(): List<CheckPage> {
        val media = MediaRule(Who.Fonso(null, "Juniper"), Covers.Only(Media.Images), rules[2])
        val kinds = listOf(
            Kind(Media.Images, Decides.Nothing, emptyList(), 0), Kind(Media.Video, Decides.Rule(media), listOf(media, media.copy(allowance = rules[3])), 1),
            Kind(Media.Speech, Decides.SomeRuleThatAsks, emptyList(), 2), Kind(Media.Transcription, Decides.Unreadable, emptyList(), 0),
        )
        val states = listOf(
            CheckState.NoComputer, CheckState.NoFonsos, CheckState.NotChosen, CheckState.Checking, CheckState.Unreadable, CheckState.Checked(now, kinds),
        ) + Why.entries.map { CheckState.CannotRead(it) }
        return states.flatMapIndexed { place, state ->
            val name = names[place % 2]
            listOf(
                CheckPage(studio, ChosenFonso(FonsoId("juniper"), name), ChosenProject("harbour", name), emptyList(), emptyList(), state),
                CheckPage(null, null, null, emptyList(), emptyList(), state),
            )
        }
    }

    /** Pages that together have every kind of row, note and trouble. */
    fun pages(): List<BudgetsPage> {
        val amounts = listOf(null, 0L, 4_000_000L, dollars(5)).flatMap { spent -> listOf(null, dollars(25)).map { Amount(spent, it, false, null) } }
        val rows = whats().mapIndexed { place, what ->
            val mark = AtLimit.entries.getOrNull(place % 3)
            Row(RowKey("$place"), Section.Overall, what, Amounts(amounts[place % amounts.size], amounts[(place + 3) % amounts.size], mark), notes())
        }
        val shown = Shown(studio, now, now, now, true, rows, null)
        val troubles = listOf(null) + Why.entries.flatMap { why -> listOf(1L, 3L).map { CannotRead(why, studio, it) } }
        val checks = checks()
        return List(maxOf(troubles.size, checks.size)) { place ->
            BudgetsPage(Page(troubles[place % troubles.size], false, shown), checks[place % checks.size], emptyMap(), emptyMap())
        }
    }
}
