package io.cortexkit.alfonso.money

import io.cortexkit.alfonso.bridge.ComputerName as PairedName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.budgets.Allowance
import io.cortexkit.alfonso.bridge.budgets.Amount
import io.cortexkit.alfonso.bridge.budgets.Amounts
import io.cortexkit.alfonso.bridge.budgets.AtLimit
import io.cortexkit.alfonso.bridge.budgets.Bar
import io.cortexkit.alfonso.bridge.budgets.CheckPage
import io.cortexkit.alfonso.bridge.budgets.CheckState
import io.cortexkit.alfonso.bridge.budgets.ComputerName
import io.cortexkit.alfonso.bridge.budgets.Covers
import io.cortexkit.alfonso.bridge.budgets.Decides
import io.cortexkit.alfonso.bridge.budgets.Difference
import io.cortexkit.alfonso.bridge.budgets.Kind
import io.cortexkit.alfonso.bridge.budgets.Media
import io.cortexkit.alfonso.bridge.budgets.MediaRule
import io.cortexkit.alfonso.bridge.budgets.Note
import io.cortexkit.alfonso.bridge.budgets.Outcome
import io.cortexkit.alfonso.bridge.budgets.Page
import io.cortexkit.alfonso.bridge.budgets.Per
import io.cortexkit.alfonso.bridge.budgets.Project
import io.cortexkit.alfonso.bridge.budgets.Reported
import io.cortexkit.alfonso.bridge.budgets.Row
import io.cortexkit.alfonso.bridge.budgets.RowKey
import io.cortexkit.alfonso.bridge.budgets.Section
import io.cortexkit.alfonso.bridge.budgets.ShortList
import io.cortexkit.alfonso.bridge.budgets.Shown
import io.cortexkit.alfonso.bridge.budgets.SignInName
import io.cortexkit.alfonso.bridge.budgets.Span
import io.cortexkit.alfonso.bridge.budgets.Tone
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.bridge.budgets.WhenUnreachable
import io.cortexkit.alfonso.bridge.budgets.WhichComputer
import io.cortexkit.alfonso.bridge.budgets.Who
import io.cortexkit.alfonso.bridge.features.BudgetsPage

internal class BudgetSamples(now: Long, steady: Long) {
    val on = ComputerName(studio, "studio")
    val home = ComputerName(homePc, "home-pc")
    val juniper = FonsoId("juniper")
    val wren = FonsoId("wren")
    val picked = Project("harbour", "Harbour walk", null)
    val check = CheckPage(on, null, null, listOf(juniper to "Juniper", wren to "Wren"), listOf(picked), CheckState.NotChosen)
    val checked = CheckState.Checked(now, listOf(
        Kind(Media.Images, Decides.Rule(MediaRule(Who.Everyone, Covers.Only(Media.Images), Allowance.AsksEveryTime)), emptyList(), 0),
        Kind(Media.Video, Decides.Nothing, emptyList(), 0),
        Kind(Media.Speech, Decides.SomeRuleThatAsks, emptyList(), 0),
        Kind(Media.Transcription, Decides.Unreadable, emptyList(), 0),
        Kind(Media.Music, Decides.Nothing, emptyList(), 0),
    ))
    private val owl = FonsoId("owl")
    val faces = mapOf(juniper to Face("juniper.png", null), wren to Face("wren.png", null), owl to Face("owl.png", null))
    private val computers = mapOf(studio to PairedName("studio", null), homePc to PairedName("home-pc", null))
    private val openRouter = SignInName("openrouter", "OpenRouter", null)
    val overall = Amounts(Amount(14_200_000_000, 25_000_000_000, false, Bar(568, Tone.Green)), Amount(212_400_000_000, null, false, null), null)
    val shown = Shown(on, now, steady, now - 240_000, true, listOf(
        row("about", Section.About, What.About("Europe/Madrid", false, listOf(WhichComputer(home, null)))),
        row("all", Section.Overall, What.Overall, overall, listOf(Note.HeldToday(420_000_000), Note.NotPriced(208))),
        row("studio", Section.Computers, What.Computer(WhichComputer(on, null), Reported.At(now - 240_000), emptyList()),
            reported(12_600_000_000, 132_300_000_000), listOf(Note.Parts(Span.Day, 12_000_000_000, 420_000_000, 180_000_000))),
        row("home", Section.Computers, What.Computer(WhichComputer(home, null), Reported.OutOfDate(now - 17_640_000), listOf(Difference.AtLimit(AtLimit.Refuses, AtLimit.AsksFirst))),
            reported(1_600_000_000, 80_100_000_000), listOf(Note.IncludesLastReport)),
        everyFonso(null, null),
        row("juniper", Section.Fonsos, What.Fonso(juniper, "Juniper", false, false),
            Amounts(Amount(5_000_000_000, 5_000_000_000, true, Bar(1_000, Tone.Red)), Amount(71_900_000_000, null, false, null), AtLimit.Refuses)),
        row("wren", Section.Fonsos, What.Fonso(wren, "Wren", true, false),
            Amounts(Amount(8_200_000_000, null, false, null), Amount(60_000_000_000, 150_000_000_000, false, Bar(400, Tone.Green)), null)),
        row("owl", Section.Fonsos, What.Fonso(owl, "Owl", true, false),
            Amounts(Amount(0, 20_000_000_000, false, Bar(0, Tone.Green)), Amount(6_190_000_000, null, false, null), null)),
        row("more", Section.Fonsos, What.More(ShortList.Fonsos, 14, false)),
        row("harbour", Section.Projects, What.Project("Harbour walk", "Town", false), reported(14_200_000_000, 180_390_000_000)),
        row("openai", Section.SignIns, What.SignIn(SignInName("openai", "OpenAI", "studio"), false), reported(14_200_000_000, 150_120_000_000)),
        row("router", Section.SignIns, What.SignIn(openRouter, false), reported(0, 62_280_000_000)),
        *mediaRules(),
        row("juniper-limit", Section.Reached, What.Reached(Who.Fonso(juniper, "Juniper"), Span.Day, 5_000_000_000, now - 240_000, Outcome.Waits(studio, "juniper-card"))),
        row("router-limit", Section.Reached, What.Reached(Who.SignIn(openRouter), Span.Day, 15_000_000_000, now - 55_500_000, Outcome.Refused)),
        row("refuse", Section.AtLimit, What.AtLimit(AtLimit.Refuses)),
        row("away", Section.AtLimit, What.WhenUnreachable(WhenUnreachable.StopsPaidWork, true)),
    ), null)
    val ready = BudgetsPage(Page(null, false, shown), check, faces, computers)

    fun withRows(vararg rows: Row) = ready.copy(page = Page(null, false, shown.copy(rows = rows.toList())))

    fun unknown() = row("unknown", Section.Computers, What.Computer(WhichComputer(home, null), Reported.Nothing, emptyList()), reported(null, null))
    fun uncounted() = row("uncounted", Section.Uncounted, What.Uncounted("openrouter-key", openRouter, 214))
    fun media() = row("media", Section.Media, What.NoMediaRule)
    fun mediaRules() = arrayOf(
        row("about-media", Section.Media, What.AboutMedia(acrossComputers = false, unreadable = 1, isUnreadable = false)),
        row("juniper-images", Section.Media, What.MediaRule(MediaRule(Who.Fonso(juniper, "Juniper"), Covers.Only(Media.Images), Allowance.Limit(10_000_000_000, Per.Month, 6_400_000_000)))),
        row("anything", Section.Media, What.MediaRule(MediaRule(Who.Everyone, Covers.Everything, Allowance.AsksEveryTime))),
    )

    fun everyFonso(day: Long?, month: Long?) = row("every", Section.Fonsos, What.EveryFonso, Amounts(Amount(null, day, false, null), Amount(null, month, false, null), null))
    fun computer(name: String, report: Reported, day: Long?, month: Long?, differs: List<Difference> = emptyList(), notes: List<Note> = emptyList()) =
        row(name, Section.Computers, What.Computer(WhichComputer(null, name), report, differs), reported(day, month), notes)
    fun about(timeZone: String, vararg differ: WhichComputer) = row("about", Section.About, What.About(timeZone, false, differ.toList()))
    fun away(does: WhenUnreachable, mediaGoesOn: Boolean) = row("away", Section.AtLimit, What.WhenUnreachable(does, mediaGoesOn))
    fun all(vararg notes: Note) = row("all", Section.Overall, What.Overall, overall, notes.toList())

    private fun reported(day: Long?, month: Long?) = Amounts(Amount(day, null, false, null), Amount(month, null, false, null), null)

    private fun row(key: String, section: Section, what: What, amounts: Amounts? = null, notes: List<Note> = emptyList()) =
        Row(RowKey(key), section, what, amounts, notes)
}
