package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.CommandsFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HeldBack
import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.commands.Card as CommandCard
import io.cortexkit.alfonso.bridge.commands.CommandKey
import io.cortexkit.alfonso.bridge.commands.Doing
import io.cortexkit.alfonso.bridge.commands.Ended
import io.cortexkit.alfonso.bridge.commands.Fact as CommandFact
import io.cortexkit.alfonso.bridge.commands.Figure
import io.cortexkit.alfonso.bridge.commands.How as RunEnd
import io.cortexkit.alfonso.bridge.commands.Notice
import io.cortexkit.alfonso.bridge.commands.OpenRun
import io.cortexkit.alfonso.bridge.commands.Preview
import io.cortexkit.alfonso.bridge.commands.PreviewState
import io.cortexkit.alfonso.bridge.commands.Summary as Summarizing
import io.cortexkit.alfonso.bridge.commands.SummaryStep
import io.cortexkit.alfonso.bridge.commands.Tone
import io.cortexkit.alfonso.bridge.commands.WhyNothing
import io.cortexkit.alfonso.bridge.context.Breakdown
import io.cortexkit.alfonso.bridge.context.Cache
import io.cortexkit.alfonso.bridge.context.Cause
import io.cortexkit.alfonso.bridge.context.Dropped
import io.cortexkit.alfonso.bridge.context.OtherModel
import io.cortexkit.alfonso.bridge.context.Part
import io.cortexkit.alfonso.bridge.context.PartRow
import io.cortexkit.alfonso.bridge.context.Rebuilt
import io.cortexkit.alfonso.bridge.context.RebuiltFor
import io.cortexkit.alfonso.bridge.context.Share
import io.cortexkit.alfonso.bridge.context.StepKey
import io.cortexkit.alfonso.bridge.context.StepRow
import io.cortexkit.alfonso.bridge.context.Summary
import io.cortexkit.alfonso.bridge.context.SummaryStands
import io.cortexkit.alfonso.bridge.context.Tokens
import io.cortexkit.alfonso.bridge.context.Verdict
import io.cortexkit.alfonso.bridge.details.ModelName
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.features.ContextPage
import io.cortexkit.alfonso.bridge.features.FoldersPage
import io.cortexkit.alfonso.bridge.features.ProgramsPage
import io.cortexkit.alfonso.bridge.features.ProjectPage
import io.cortexkit.alfonso.bridge.features.ReachAt
import io.cortexkit.alfonso.bridge.features.ReachPage
import io.cortexkit.alfonso.bridge.features.RunPage
import io.cortexkit.alfonso.bridge.features.ShellsPage
import io.cortexkit.alfonso.bridge.folders.NotNow
import io.cortexkit.alfonso.bridge.folders.State as FolderState
import io.cortexkit.alfonso.bridge.folders.Trouble as FoldersTrouble
import io.cortexkit.alfonso.bridge.folders.Why as FolderWhy
import io.cortexkit.alfonso.bridge.makeup.AbilityNote
import io.cortexkit.alfonso.bridge.makeup.AbilityRow
import io.cortexkit.alfonso.bridge.makeup.Bar
import io.cortexkit.alfonso.bridge.makeup.CantSave
import io.cortexkit.alfonso.bridge.makeup.FlowRow
import io.cortexkit.alfonso.bridge.makeup.Group
import io.cortexkit.alfonso.bridge.makeup.Hold
import io.cortexkit.alfonso.bridge.makeup.Job
import io.cortexkit.alfonso.bridge.makeup.Key as MakeupKey
import io.cortexkit.alfonso.bridge.makeup.Missing
import io.cortexkit.alfonso.bridge.makeup.Need
import io.cortexkit.alfonso.bridge.makeup.NotSaved
import io.cortexkit.alfonso.bridge.makeup.PersonaChange
import io.cortexkit.alfonso.bridge.makeup.PluginNote
import io.cortexkit.alfonso.bridge.makeup.PluginRow
import io.cortexkit.alfonso.bridge.makeup.Remark
import io.cortexkit.alfonso.bridge.makeup.Role
import io.cortexkit.alfonso.bridge.makeup.RoleFrom
import io.cortexkit.alfonso.bridge.makeup.Row as MakeupRow
import io.cortexkit.alfonso.bridge.makeup.Said
import io.cortexkit.alfonso.bridge.makeup.SectionRow
import io.cortexkit.alfonso.bridge.makeup.Shortcut
import io.cortexkit.alfonso.bridge.makeup.SkillRow
import io.cortexkit.alfonso.bridge.makeup.Source
import io.cortexkit.alfonso.bridge.makeup.Starts
import io.cortexkit.alfonso.bridge.makeup.State as ItemState
import io.cortexkit.alfonso.bridge.makeup.Summary as MadeOf
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.makeup.Trouble
import io.cortexkit.alfonso.bridge.makeup.Use
import io.cortexkit.alfonso.bridge.makeup.WhyNotSaved
import io.cortexkit.alfonso.bridge.profile.LineOfReplyLength
import io.cortexkit.alfonso.bridge.profile.LineOfTechnical
import io.cortexkit.alfonso.bridge.profile.LineOfText
import io.cortexkit.alfonso.bridge.profile.Lines
import io.cortexkit.alfonso.bridge.profile.Locked
import io.cortexkit.alfonso.bridge.profile.Page as Profile
import io.cortexkit.alfonso.bridge.profile.ReplyLength
import io.cortexkit.alfonso.bridge.profile.Technical
import io.cortexkit.alfonso.bridge.profile.ValueOfReplyLength
import io.cortexkit.alfonso.bridge.profile.ValueOfTechnical
import io.cortexkit.alfonso.bridge.profile.ValueOfText
import io.cortexkit.alfonso.bridge.profile.What
import io.cortexkit.alfonso.bridge.programs.Bar as Install
import io.cortexkit.alfonso.bridge.programs.Broken
import io.cortexkit.alfonso.bridge.programs.Card as ProgramCard
import io.cortexkit.alfonso.bridge.programs.DownloadConnection
import io.cortexkit.alfonso.bridge.programs.FailedWhy
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line as ProgramLine
import io.cortexkit.alfonso.bridge.programs.NoInstall
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Page as SheetPage
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Refusal
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.bridge.programs.TheirWords
import io.cortexkit.alfonso.bridge.project.DefaultPack
import io.cortexkit.alfonso.bridge.project.Ending
import io.cortexkit.alfonso.bridge.project.FactOfDefaultPack
import io.cortexkit.alfonso.bridge.project.FactOfFolders
import io.cortexkit.alfonso.bridge.project.FactOfListOfMember
import io.cortexkit.alfonso.bridge.project.FactOfMaybeKind
import io.cortexkit.alfonso.bridge.project.FactOfPackNow
import io.cortexkit.alfonso.bridge.project.Folders
import io.cortexkit.alfonso.bridge.project.Kind
import io.cortexkit.alfonso.bridge.project.Mark
import io.cortexkit.alfonso.bridge.project.Meaning
import io.cortexkit.alfonso.bridge.project.Member
import io.cortexkit.alfonso.bridge.project.Origin
import io.cortexkit.alfonso.bridge.project.Outside
import io.cortexkit.alfonso.bridge.project.Pack
import io.cortexkit.alfonso.bridge.project.PackId
import io.cortexkit.alfonso.bridge.project.PackNow
import io.cortexkit.alfonso.bridge.project.PackStatus
import io.cortexkit.alfonso.bridge.project.Page as Project
import io.cortexkit.alfonso.bridge.project.Refusal as ProjectRefusal
import io.cortexkit.alfonso.bridge.project.Step
import io.cortexkit.alfonso.bridge.project.Subject
import io.cortexkit.alfonso.bridge.reach.Because
import io.cortexkit.alfonso.bridge.reach.Is
import io.cortexkit.alfonso.bridge.reach.Page as Reach
import io.cortexkit.alfonso.bridge.reach.Reading
import io.cortexkit.alfonso.bridge.reach.ServiceRow
import io.cortexkit.alfonso.bridge.reach.Stands
import io.cortexkit.alfonso.bridge.reach.Thing
import io.cortexkit.alfonso.bridge.reach.Title
import io.cortexkit.alfonso.bridge.reach.Trouble as ReachTrouble
import io.cortexkit.alfonso.bridge.run.Card as StepCard
import io.cortexkit.alfonso.bridge.run.Detail
import io.cortexkit.alfonso.bridge.run.Rect
import io.cortexkit.alfonso.bridge.run.Stands as RunStands
import io.cortexkit.alfonso.bridge.run.State
import io.cortexkit.alfonso.bridge.run.StepKind
import io.cortexkit.alfonso.bridge.run.Whole
import io.cortexkit.alfonso.bridge.run.Why
import io.cortexkit.alfonso.bridge.shells.Choice
import io.cortexkit.alfonso.bridge.shells.Commands
import io.cortexkit.alfonso.bridge.shells.How
import io.cortexkit.alfonso.bridge.shells.ListState
import io.cortexkit.alfonso.bridge.hiring.Change as HireChange
import io.cortexkit.alfonso.bridge.hiring.Delivery
import io.cortexkit.alfonso.bridge.hiring.PartKind
import io.cortexkit.alfonso.bridge.shells.Phase
import io.cortexkit.alfonso.bridge.shells.Place
import io.cortexkit.alfonso.bridge.shells.ShellRow
import io.cortexkit.alfonso.bridge.shells.StopButton
import io.cortexkit.alfonso.bridge.shells.StopSaid
import io.cortexkit.alfonso.bridge.shells.Who
import java.lang.reflect.Proxy
import java.time.Instant
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The pages beside the core, each with an invented story and its finished sentences, written out by hand. Each test also writes its
 * sentences into a file for a person to read, see [Written].
 */
class BesideTheCoreTest {
    private val now = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()
    private val studio = ComputerName("studio", null)
    private val key = ComputerKey("k")

    @Test
    fun hireDeliveryIsAWayUnlessTheChangeIsOff() {
        val change = HireChange(PartKind.Skill, "Review skill", true, Delivery.Pinned)
        assertEquals("Review skill: Pinned", Finished.text(HiringWords.change(change)))
        assertEquals("Review skill: Direct", Finished.text(HiringWords.change(change.copy(delivery = Delivery.Direct))))
        assertEquals("Review skill: Search", Finished.text(HiringWords.change(change.copy(delivery = Delivery.Search))))
        assertEquals("Review skill: off", Finished.text(HiringWords.change(change.copy(on = false))))
    }

    /** What a page says, line by line, and what it has to be. */
    private class Told {
        val lines = ArrayList<String>()

        fun says(expected: String, sentence: Sentence?) = says(expected, sentence?.let(Finished::text))
        fun says(expected: String, timed: Timed?) = says(expected, Finished.text(timed))
        fun says(expected: String, heading: Heading?) = says(expected, Finished.text(heading))
        fun says(expected: String, line: Line?) = says(expected, Finished.text(line))
        fun ours(expected: List<String>, sentences: List<Sentence>) = says(expected.joinToString(" / "), sentences.joinToString(" / ", transform = Finished::text))
        fun lines(expected: List<String>, lines: List<Line>) = says(expected.joinToString(" / "), lines.joinToString(" / ") { Finished.text(it)!! })

        private fun says(expected: String, text: String?) {
            assertEquals(expected, text)
            lines += text.orEmpty()
        }

        fun part(name: String) {
            lines += listOf("", "== $name ==")
        }
    }

    private fun page(name: String, tell: Told.() -> Unit) = Written.file(name, Told().apply(tell).lines)

    /**
     * Some ids can only be made by the core. So a page that holds one is taken from the examples of the core, and the test puts its story
     * into it.
     */
    private inline fun <reified P : Any, T : Any> example(crossinline take: (P) -> T?): T {
        var found: T? = null
        val taker = Proxy.newProxyInstance(Examples.Taker::class.java.classLoader, arrayOf(Examples.Taker::class.java)) { _, _, given ->
            if (found == null) found = given.orEmpty().filterIsInstance<P>().firstNotNullOfOrNull { take(it) }
            null
        } as Examples.Taker
        val examples = Examples(7)
        repeat(100_000) { if (found == null) examples.next(taker) }
        return found ?: error("no example has one")
    }

    // ---- What a Fonso is made of ----

    private fun skill(use: Use?, need: Need? = null, reasonCode: String? = null, reason: String? = null, shortcut: Shortcut = Shortcut.Settled) = SkillRow(
        "Release notes", Source("shared", "Shared folder", null), use, Use.entries, need == Need.Mandatory, use == null, false, Use.Search, null, null, need,
        false, reasonCode, reason, reason == null && reasonCode != null, shortcut, "l1",
    )

    private fun flow(state: ItemState = ItemState.Fine, comesWith: String? = null, notSaved: NotSaved? = null) = FlowRow(
        "Tide warnings", null, null, true, false, true, false, null, false, state, "basal", comesWith, 1, false, notSaved,
    )

    private fun ability(note: AbilityNote? = null, unavailable: String? = null, reads: List<String>? = null) =
        AbilityRow("@cortexkit/ability-calendar", "Calendar", "1.0.0", false, true, true, true, unavailable, reads, false, false, true, note)

    private fun notSaved(code: String?, reason: String? = null, turningOn: Boolean = true) = NotSaved(code, reason, null, turningOn)

    @Test
    fun `what a Fonso is made of`() = page("makeup") {
        val words = MakeupWords("Juniper", studio)
        says("What Juniper is made of", words.title())
        says("SWE head now, Notes from the next refresh on.", words.personaChange(PersonaChange.Named("SWE head", "Notes")))
        says("SWE head now, another one from the next refresh on.", words.personaChange(PersonaChange.Unnamed("SWE head")))
        says("Another version of SWE head from the next refresh on.", words.personaChange(PersonaChange.Version("SWE head")))
        says("24 capabilities, 1 automation, 2 skills", words.summary(MadeOf(24, 1, 2)))
        says("1 capability, 0 automations", words.summary(MadeOf(1, 0, null)))
        for ((tab, name) in Tab.entries.zip(listOf("Tools", "Automations", "Skills", "Workers", "Plugins", "Abilities", "Memory"))) says(name, words.tab(tab))
        part("Headings")
        says("Mandatory", words.heading(Group.Tools(Need.Mandatory)))
        says("Importance not known", words.heading(Group.Tools(Need.Other("vital"))))
        says("Active for Juniper", words.heading(Group.Active))
        says("Available to Juniper", words.available())
        ours(listOf("CortexKit sets these up for Juniper."), words.hints(Group.Available(Starts.Automatic)))
        ours(listOf("Off hides a skill.", "Search lets Juniper find it when needed.", "Pinned also puts a shortcut in the prompt."), words.hints(Group.Skills))
        ours(listOf("Choose which services Juniper can use."), words.hints(Group.Plugins))
        says("On studio", words.heading(Group.Abilities))
        says("2 of 3 on", words.number(Group.Abilities, MakeupRow.Group(3, 2)))
        says("2 of 3", words.number(Group.Plugins, MakeupRow.Group(3, 2)))
        says("4", words.number(Group.Skills, MakeupRow.Group(4, null)))
        assertNull(words.number(Group.Active, MakeupRow.Group(null, null)))
        part("When something isn't there")
        says("Reading automations…", words.remark(Remark.Reading, Tab.Flows))
        says("Service Connections on studio isn’t answering right now.", words.remark(Remark.NotRead(Trouble.NoAnswer), Tab.Plugins))
        says("Browser and Computer Use on studio refused to show this.", words.remark(Remark.NotRead(Trouble.Refused("new_code", null)), Tab.Abilities))
        says("No plugin is installed on studio yet. Plugins come from the Catalog.", words.remark(Remark.Nothing, Tab.Plugins))
        part("Tools and flows")
        says("A short note tells Juniper how to call the tools from code.", words.meaning(io.cortexkit.alfonso.bridge.makeup.Way.Pinned))
        ours(listOf("Comes with “Calendar”"), words.flow(flow(comesWith = "Calendar")))
        ours(listOf("Comes with an ability"), words.flow(flow(comesWith = "@cortexkit/ability-calendar")))
        ours(listOf("Needs Automations, which studio doesn’t run."), words.flow(flow(ItemState.ProviderMissing)))
        ours(listOf("Install this automation in the Catalog first."), words.flow(flow(notSaved = notSaved("flow_not_installed"))))
        ours(listOf("studio refused this change. It wasn’t saved."), words.flow(flow(notSaved = notSaved("some_new_code"))))
        says("1 active", words.active(flow()))
        part("Skills")
        lines(listOf("[Shared folder]", "Required by “SWE head”"), words.skill(skill(Use.Pinned, Need.Mandatory), "SWE head"))
        lines(listOf("[Shared folder]", "Waiting to add the shortcut to the prompt."), words.skill(skill(Use.Pinned, shortcut = Shortcut.WillBeAdded), null))
        lines(listOf("[Shared folder]", "Unavailable.", "This skill isn’t installed."), words.skill(skill(null, reasonCode = "not_installed"), null))
        lines(listOf("[Shared folder]", "Unavailable.", "This choice can’t be changed now."), words.skill(skill(null, reasonCode = "some_new_code"), null))
        lines(listOf("[Shared folder]", "[At most 12 skills can be pinned.]"), words.skill(skill(Use.Search, reason = "At most 12 skills can be pinned."), null))
        says("Reset “Release notes” to Search", words.reset(skill(Use.Pinned)))
        part("Workers and memory")
        lines(
            listOf("Look things up and review comments. They can’t change files.", "Picked for studio", "[reader 1.4.0]"),
            words.role(Role(Job.Sidekicks, RoleFrom.Computer, "@harbour/reader" to "1.4.0", false)),
        )
        part("Plugins")
        fun plugin(note: PluginNote?, on: Boolean = true) = words.plugin(PluginRow("@x/drive", "Google Drive", on, true, true, false, false, null, note))
        lines(listOf("Verify it’s you before studio can use “Google Drive”."), plugin(null))
        lines(listOf("“Google Drive” stays off. Verifying it’s you didn’t complete."), plugin(PluginNote.NotSaved(notSaved("operator_confirmation_declined"))))
        lines(listOf("Service Connections refused, so “Google Drive” stays on."), plugin(PluginNote.NotSaved(notSaved("some_new_code", turningOn = false))))
        lines(listOf("“Google Drive” stays off. Service Connections wasn’t reached."), plugin(PluginNote.NotSaved(notSaved(null))))
        lines(listOf("It isn’t off yet.", "[Two requests are still running.]"), plugin(PluginNote.NotOffYet("Two requests are still running."), on = false))
        lines(listOf("This version of Alfonso can’t confirm this. Do it on a computer."), plugin(PluginNote.CantConfirm))
        lines(listOf("studio can’t revoke this on all computers. Revoke it on each computer instead."), plugin(PluginNote.CannotRevokeAll))
        lines(listOf("studio couldn’t tell which permission was meant, so nothing was revoked."), plugin(PluginNote.UnclearRevokeTarget))
        part("Abilities")
        says("@cortexkit · version 1.0.0 · It can read.", words.about(ability()))
        lines(listOf("Reads: Harbour walk, Work"), words.ability(ability(reads = listOf("Harbour walk", "Work"))))
        lines(listOf("Reads nothing now."), words.ability(ability(reads = emptyList())))
        lines(
            listOf("The publisher withdrew this version.", "Remove this ability, or install a fixed version from the Catalog page."),
            words.ability(ability(unavailable = "ability_version_revoked")),
        )
        lines(listOf("This ability can’t be used right now."), words.ability(ability(unavailable = "some_new_code")))
        fun refused(code: String, reason: String? = null) = words.ability(ability(AbilityNote.NotSaved(notSaved(code, reason))))
        lines(listOf("“Calendar” stays off. Verifying it’s you didn’t complete."), refused("operator_confirmation_declined"))
        lines(listOf("“Calendar” needs access on studio first. Allow it there, then try again."), refused("ability_store_unavailable", "setup_needed"))
        lines(listOf("“Calendar” stays off: what it reads isn’t on studio."), refused("ability_store_unavailable", "some_new_reason"))
        lines(listOf("“Calendar” stays off: Browser and Computer Use refused."), refused("some_new_code"))
        says("Choose up to 3", words.limit(SectionRow("Calendars it may read", 0, 3, false, null)))
        part("At the bottom")
        fun bar(changes: Long, needsCheck: Boolean = false) = Bar(changes, null, emptyList(), true, emptyList(), 0, false, needsCheck, true)
        says("1 change", words.changes(bar(1)))
        says("2 changes", words.changes(bar(2)))
        assertNull(words.changes(bar(0)))
        says("Verify it’s you to save", words.save(bar(1, needsCheck = true)))
        says("Discard 2 changes? | What Juniper is made of stays as it was.", words.discard(bar(2)))
        says("Discard 1 change? | What Juniper is made of stays as it was.", words.discard(bar(1)))
        says("Choose at least one calendar first.", words.hold(Hold.Choose("Calendar", Missing(1, "calendar"))))
        says("Choose at least 2 in “Calendar” first.", words.hold(Hold.Choose("Calendar", Missing(2, "calendar"))))
        says("Turn on or update at most 1 ability in one save.", words.hold(Hold.TooManyAbilities(1)))
        fun cantSave(why: WhyNotSaved, name: String = "tides") = words.cantSave(CantSave(Tab.Tools, MakeupKey.Tool("tides"), name, why))
        says("This needs a newer CortexKit on studio.", cantSave(WhyNotSaved.NoRevision))
        says("tides isn’t offered anymore. Take the change back, or choose something else.", cantSave(WhyNotSaved.NotOffered))
        says("“Web search” isn’t offered anymore. Take the change back, or choose something else.", cantSave(WhyNotSaved.NotOffered, "Web search"))
        says("Model Runner isn’t running right now.", cantSave(WhyNotSaved.ProviderDown("broca")))
        assertNull(words.endsElsewhere(bar(1)))
        says("This also turns off a plugin on your other computers.", words.endsElsewhere(bar(1).copy(endsElsewhere = 1)))
        says("This also turns off 2 plugins on your other computers.", words.endsElsewhere(bar(2).copy(endsElsewhere = 2)))
        says("Not possible anymore, so taken out of your changes: “Tide warnings”, “Notion”", words.said(Said.FellOut(listOf("Tide warnings", "Notion"))))
        says("A service you picked doesn’t have that tool on studio. Nothing was saved.", words.said(Said.Refused("served_by_unknown", null)))
        says("studio refused the change. Nothing was saved.", words.said(Said.Refused("some_new_code", null)))
    }

    // ---- Shells ----

    private fun shell(how: How, ended: Long? = null) = ShellRow("t", "Check every picture’s size", "magick identify", Who.Fonso, Place.Computer, how, now - 14 * MINUTE, ended)
    private fun list(state: ListState, runs: Long?, isSilent: Boolean = false, rows: List<ShellRow> = emptyList(), cut: Long? = null): Commands {
        // The id of a computer is one that only the core makes.
        val from = example<ShellsPage, Commands> { page -> page.list?.takeIf { it.computer != null } }
        return from.copy(choice = Choice.Own, state = state, runs = runs, isSilent = isSilent, rows = rows, cut = cut)
    }

    @Test
    fun `the shells of a Fonso`() = page("shells") {
        fun how(how: How, seconds: Boolean = false) = ShellsWords.how(how, now, seconds)
        says("Running · 1m 12s", how(How.Running(now - 72 * SECOND), seconds = true))
        says("Running · 1m", how(How.Running(now - 72 * SECOND)))
        says("Running · 1m", how(How.Running(now - 5 * SECOND)))
        says("Running · 2h 5m", how(How.Running(now - 2 * HOUR - 5 * MINUTE)))
        says("Quiet for 6m", how(How.Quiet(now - 6 * MINUTE)))
        says("Waiting to start", how(How.Waiting))
        says("Exit 0", how(How.Exit(0)))
        says("Signal 9", how(How.Signal(9)))
        says("Timed out", how(How.TimedOut))
        says("Stopped by you", how(How.StoppedByYou))
        assertNull(how(How.Open))
        says("Build server · waiting for a free server", ShellsWords.place(Place.BuildServer(Phase.WaitsForServer), studio))
        says("Build server", ShellsWords.place(Place.BuildServer(null), studio))
        says("A worker", ShellsWords.who(Who.Worker(null, null), "Juniper", null))
        says("[Draw the map for the handout]", ShellsWords.who(Who.Worker(null, null), "Juniper", "Draw the map for the handout"))
        part("The list")
        says("No shells in the last 30 minutes.", ShellsWords.note(list(ListState.Current, 0), studio, "Juniper"))
        says("Couldn’t read the shells on studio. Trying again…", ShellsWords.note(list(ListState.Failed, null), studio, "Juniper"))
        says("Showing the last shells read. The latest refresh failed.", ShellsWords.note(list(ListState.Failed, 1), studio, "Juniper"))
        says("studio isn’t answering. These are the last shells read.", ShellsWords.note(list(ListState.Older, 1, isSilent = true), studio, "Juniper"))
        assertNull("a list with rows needs no word", ShellsWords.note(list(ListState.Current, 1, rows = listOf(shell(How.Exit(0)))), studio, "Juniper"))
        says("Showing the newest 500.", ShellsWords.cut(list(ListState.Current, 0, cut = 500)))
        part("The page of one")
        says("Quiet for 6m · since 13:52", ShellsWords.head(shell(How.Quiet(now - 6 * MINUTE)), now, utc))
        says("Stopped by you · after 14m 20s", ShellsWords.head(shell(How.StoppedByYou, now + 20 * SECOND), now, utc))
        says("Stopped by you · 14:06", ShellsWords.end(shell(How.StoppedByYou, now), now, utc))
        says("Finished · exit 0 · 2m 14s", ShellsWords.end(shell(How.Exit(0), now - 14 * MINUTE + 134 * SECOND), now, utc))
        says("Failed · exit 23 · 2m", ShellsWords.end(shell(How.Exit(23), now - 12 * MINUTE), now, utc))
        assertNull(ShellsWords.end(shell(How.Waiting), now, utc))
        part("Stop")
        says("Hold to stop | This ends the command on studio. Juniper sees that you stopped it.", ShellsWords.stop(StopButton.Offered, studio, "Juniper"))
        says("Stopping…", ShellsWords.stop(StopButton.Stopping, studio, "Juniper"))
        says("studio isn’t answering, so this can’t be stopped from here.", ShellsWords.stop(StopButton.Silent, studio, "Juniper"))
        says("This phone can look at shells on studio, but not stop them.", ShellsWords.stop(StopButton.OnlyLooks, studio, "Juniper"))
        says("It had already ended.", ShellsWords.said(StopSaid.AlreadyEnded, studio))
        says("studio couldn’t confirm that it stopped.", ShellsWords.said(StopSaid.NotConfirmed, studio))
        says("studio didn’t answer.", ShellsWords.said(StopSaid.NoAnswer, studio))
        says("This shell isn’t listed anymore.", ShellsWords.said(StopSaid.NotListed, studio))
    }

    // ---- What fills a chat's context ----

    private fun step(verdict: Verdict, kept: Double, cause: Cause? = null, rebuilt: Rebuilt? = null) = StepRow(
        StepKey("s"), now, verdict, cause != null, kept, Tokens(18_400, false), Tokens(61_000, false), Tokens(402, true), Tokens(840, false),
        false, false, false, cause, rebuilt,
    )

    @Test
    fun `what fills a chat's context`() = page("context") {
        val breakdown = Breakdown(
            Tokens(124_000, false), 200_000, null, Share(0.62, false), false, listOf(PartRow(Part.Memory, Tokens(6_100, true), 31)), null, emptyList(), true, now - 2 * MINUTE,
        )
        says("124k", ContextWords.tokens(breakdown.total!!))
        says("of 200k usable tokens", ContextWords.total(breakdown))
        says("62%", ContextWords.share(breakdown.used!!))
        says("≈ marks Context and Memory Manager’s estimates · As of 14:04", ContextWords.note(breakdown, now, utc))
        says("Memory · 31", ContextWords.part(breakdown.parts.single()))
        says("≈6.1k", ContextWords.size(breakdown.parts.single()))
        says("not counted", ContextWords.size(PartRow(Part.Reasoning, null, null)))
        says("Something else", ContextWords.part(PartRow(Part.Other("thinking_hold"), null, null)))
        for ((count, text) in listOf(0L to "0", 594L to "594", 18_249L to "18.2k", 999_960L to "1M", 1_240_000L to "1.24M")) says(text, tokens(count))
        for ((part, text) in listOf(0.999 to "99.9%", 0.9997 to "99.9%", 1.0 to "100%", 0.0004 to "0.1%", 0.0 to "0%", 1.5 to "150%", Double.NaN to "0%")) says(text, percent(part))
        part("The cache")
        says("Bust", ContextWords.busts(Cache(null, 1, 212)))
        says("Busts", ContextWords.busts(Cache(null, 0, 212)))
        says("Steps", ContextWords.steps(Cache(null, 0, 212)))
        val rebuilt = Rebuilt(
            RebuiltFor.Full, true, null, OtherModel("claude-opus-5-5", "claude-opus-5-6"), true, false, Dropped(1, 1_200),
        )
        val bust = step(Verdict.Bust, 0.22, Cause.HistoryRebuilt, rebuilt)
        says("Bust", ContextWords.verdict(bust.verdict))
        says("Unknown", ContextWords.verdict(Verdict.Other("some_new_word")))
        says("22% kept", ContextWords.kept(bust))
        says("Read 18.4k · Wrote 61k · New ≈402 · Out 840", ContextWords.figures(bust))
        ours(
            listOf(
                "Context and Memory Manager rebuilt the history.", "Context and Memory Manager built the history because the context was full, in an emergency pass.",
                "Changed: model “claude-opus-5-5” → “claude-opus-5-6”, system prompt.", "Dropped 1 message (1.2k tokens).",
            ),
            ContextWords.notes(bust),
        )
        ours(listOf("Other reason."), ContextWords.notes(step(Verdict.Warning, 0.5, Cause.Other("some_new_word"))))
        part("A summary")
        fun summary(stands: SummaryStands, next: Long? = null, run: Long? = null) = Summary(stands, message = null, null, 5, run, now - 14 * MINUTE, next, now)
        fun said(summary: Summary) = ContextWords.summary(summary, now, utc)
        says("Summarizing history | Started 13:52 · run 2", said(summary(SummaryStands.Running, run = 2)))
        says("5 waiting", ContextWords.progress(summary(SummaryStands.Running)))
        says("Summarizing history waits until 15:06", said(summary(SummaryStands.WaitsForAccount, now + HOUR)))
        says("Summarizing history · waits for an account’s limit", said(summary(SummaryStands.WaitsForAccount)))
        says("Summarizing history paused after a failed run | Tries again at 15:06", said(summary(SummaryStands.PausedAfterFailure, now + HOUR)))
        says("History summarized at 14:06 | The summaries replace them at the next request.", said(summary(SummaryStands.Finished)))
        part("The whole page")
        val nowhere = example<ContextPage, ContextPage> { it }.copy(on = null)
        says("It isn’t known which computer has this chat, or it isn’t paired with this phone.", ContextWords.missing(nowhere))
    }

    // ---- Commands ----

    private fun card(preview: Preview, doing: Doing? = null): CommandCard =
        CommandCard(CommandKey("magic-context", "wrapup"), "Summarize history", emptyList(), true, preview, null, doing, null, false, true)

    @Test
    fun `commands and what became of them`() = page("commands") {
        val words = CommandWords("Juniper", studio)
        val command = CommandKey("magic-context", "wrapup")
        fun fact(text: String?) = CommandFact("To summarize", text, Tone.Neutral, null)
        says("Context and Memory Manager", words.service(command))
        says("[1,199 messages]", words.fact(fact("1,199 messages")))
        says("—", words.fact(fact(null)))
        says("61% (was 78%)", words.figure(Figure(fact("61%"), "78%")))
        says("Run Summarize history", words.run(card(Preview(PreviewState.Reads, null))))
        says("Run", words.runShort(card(Preview(PreviewState.Reads, null))))
        says("Loading the preview…", words.preview(card(Preview(PreviewState.Reads, null))))
        says("Fill in the values first.", words.preview(card(Preview(PreviewState.NeedsValues, null))))
        part("Why it can't run now")
        val shown = example<CommandsFacts, io.cortexkit.alfonso.bridge.commands.Shown> { it.page.card?.preview?.shown }
        fun cannot(reason: String?) = words.preview(card(Preview(PreviewState.IsThere, shown.copy(isPossible = false, reason = reason))))
        says("No changes are waiting yet.", cannot("nothing_to_land"))
        says("What is marked as no longer needed is all in Juniper’s recent work, so nothing can be taken out yet.", cannot("queued_in_recent_tail"))
        says("Juniper is in the middle of a thinking step. Try again when it finishes.", cannot("thinking_hold"))
        says("Context and Memory Manager doesn’t manage this chat.", cannot("not_managed"))
        says("Nothing is running in this chat.", cannot("nothing_running"))
        says("The program that runs this chat isn’t answering. Try again in a moment.", cannot("program_not_answering"))
        says("The program that runs this chat can’t do this yet.", cannot("not_supported_here"))
        says("This is already on.", cannot("already_on"))
        says("This is already off.", cannot("already_off"))
        says("This command can’t run right now.", cannot("some_new_code"))
        part("What became of it")
        fun nothing(why: WhyNothing) = words.notice(Notice.NothingRan(why), command)
        val said = mapOf(
            "approval_declined" to "The approval was declined, so nothing ran.", "approval_expired" to "The approval wasn’t given in time, so nothing ran.",
            "approval_unavailable" to "The computer couldn’t ask, or nobody answered. Nothing ran.", "not_applied" to "Nothing was changed.",
            "some_new_word" to "The command was refused.",
        )
        for ((word, text) in said) says(text, nothing(WhyNothing.Said(word)))
        says("Couldn’t reach Context and Memory Manager on studio. Try again.", nothing(WhyNothing.NotReached))
        says("This phone isn’t allowed to run commands on studio.", nothing(WhyNothing.NotAllowed))
        says("This phone couldn’t store the command, so nothing ran.", nothing(WhyNothing.NotStored))
        fun end(how: RunEnd) = words.ended(Ended(command, "Summarize history", how, emptyList(), null))
        says("Takes effect on Juniper’s next request.", end(RunEnd.Scheduled))
        says("Stopped, but something may still be running.", end(RunEnd.StopIncomplete))
        says("The reply hasn’t ended yet. Run it again.", end(RunEnd.ReplyNotEnded))
        says("The reply hasn’t ended yet. Run it again.", words.notice(Notice.ReplyNotEnded, command))
        says("Couldn’t confirm whether the command ran. Check Juniper before running it again.", end(RunEnd.Open))
        says("nobody says that it ran", "It ended with an answer this app doesn’t know.", end(RunEnd.OtherWord("some_new_word")))
        says("Checking whether “Summarize history” ran…", words.openRun(OpenRun(command, "Summarize history")))
        part("A summary of the history")
        val running = Summarizing(SummaryStep.Runs, 1_199, 340, 1, now - 4 * MINUTE, null)
        fun summary(summary: Summarizing) = words.summary(summary, now, utc)
        says("Summarizing 1199 messages | Run 2. Context and Memory Manager writes the summaries over several model runs, a few minutes in all.", summary(running))
        says("340 of 1199", words.progress(running))
        says("Context and Memory Manager is summarizing older messages · 340 of 1199", words.line(running, now, utc))
        val over = running.copy(step = SummaryStep.Finished(now), done = 1_199, runs = 4)
        says(
            "History summarized: 1199 messages | 14:02 to 14:06. The summaries replace those messages at Juniper’s next request.", summary(over),
        )
        says("4 runs", words.progress(over))
        says("1 run", words.progress(over.copy(runs = 1)))
        says("Waiting for the account until 15:06 | Summarizing goes on then by itself.", summary(running.copy(step = SummaryStep.WaitsForAccount(now + HOUR))))
        says("A summary run failed | Context and Memory Manager tries again at 15:06.", summary(running.copy(step = SummaryStep.FailedRun(now + HOUR))))
        says("Summarizing stopped at 14:06 | The chat’s history changed while it ran.", summary(running.copy(step = SummaryStep.Stopped(now, true))))
        says("Closing this doesn’t stop it.", words.closing(running))
        assertNull(words.closing(over))
    }

    private fun Told.says(why: String, expected: String, sentence: Sentence?) {
        assertEquals(why, expected, sentence?.let(Finished::text))
        says(expected, sentence)
    }

    // ---- A project ----

    private val general = Pack(PackId("@cortexkit/memory-general", "1.4.0"), "General memory", null, Mark.Certified)
    private val software = Kind("swe", "Software", null)

    private fun project(change: Project.() -> Project = { this }) = ProjectPage(
        Project(
            "studio", "Harbour walk", false, FactOfFolders.Is(Folders(listOf("/home/mila/harbour-walk"), false)),
            FactOfListOfMember.Is(listOf(Member(FonsoId("f"), "Juniper", true))), FactOfMaybeKind.Is(software),
            FactOfPackNow.Is(PackNow.Chosen(general, PackStatus.Ready)), null, null, true, false, null, null,
        ).change(),
        null, emptyList(),
    )

    @Test
    fun `a project`() = page("project") {
        val words = ProjectWords(project())
        says("[Harbour walk]", words.title())
        says("[Software]", words.kind())
        says("[General memory]", words.pack())
        ours(listOf("CortexKit · Version 1.4.0"), words.packNotes())
        assertNull(words.folders())
        says("Head of the project", words.role(Member(FonsoId("f"), "Juniper", true)))
        says("Not set", ProjectWords(project { copy(kind = FactOfMaybeKind.Is(null)) }).kind())
        says("None of this project’s folders are on studio.", ProjectWords(project { copy(folders = FactOfFolders.Is(Folders(emptyList(), false))) }).folders())
        fun chosen(status: PackStatus) = ProjectWords(project { copy(pack = FactOfPackNow.Is(PackNow.Chosen(general.copy(publisher = "@samira-k"), status))) }).packNotes()
        ours(listOf("@samira-k · Version 1.4.0", "This version was withdrawn. Pick another memory pack."), chosen(PackStatus.Blocked))
        ours(listOf("@samira-k · Version 1.4.0", "This pack isn’t on studio. Install it there or pick another one."), chosen(PackStatus.NotHere))
        val none = PackNow.Default(FactOfDefaultPack.Is(DefaultPack.Nothing))
        ours(
            listOf("There’s no default pack for this project, so it saves no new memories.", "Couldn’t be read again, so this may have changed."),
            ProjectWords(project { copy(pack = FactOfPackNow.CantRead(none)) }).packNotes(),
        )
        part("Another one")
        val pack = Subject.Pack(general)
        says("Change the kind to “Software”?", words.title(Subject.Kind(software)))
        says("Clear the project kind?", words.title(Subject.Kind(null)))
        says("Use this memory pack?", words.title(pack))
        says("Use it with your fingerprint", words.yes(pack, Means.Fingerprint))
        says("Clear it with your screen lock", words.yes(Subject.Kind(null), Means.ScreenLock))
        says("Back to “General memory”…", ProjectWords(project { copy(back = pack) }).back())
        val question = example<ProjectPage, io.cortexkit.alfonso.bridge.project.Question> { (it.page.step as? Step.Ask)?.question }
        fun meaning(subject: Subject, meaning: Meaning) = words.meaning(question.copy(subject = subject, meaning = meaning))
        fun uses(count: Long) = Meaning.Uses(general, Origin.Chosen, Outside.Memories(count))
        ours(
            listOf("214 of this project’s memories are in categories that pack doesn’t have. These memories stay stored, but nightly upkeep will skip them."),
            meaning(pack, uses(214)),
        )
        ours(
            listOf("1 of this project’s memories is in categories that pack doesn’t have. These memories stay stored, but nightly upkeep will skip them."),
            meaning(pack, uses(1)),
        )
        ours(
            listOf(
                "This project will stop saving new memories. Existing memories stay stored. Pick a memory pack or change the kind back to resume saving.",
                "Nightly upkeep will skip 1 memory.",
            ),
            meaning(Subject.Kind(null), Meaning.StopsSaving(1)),
        )
        part("How it has ended")
        fun ended(ending: Ending) = words.step(Step.Ended(pack, ending))
        says("The former choice stays. Verifying it’s you didn’t complete.", ended(Ending.Declined))
        says("The project changed on the computer. The page shows its current state. Choose again if you still want this change.", ended(Ending.Changed))
        says("This phone can’t change projects on studio. Change it in Alfonso there.", ended(Ending.Refused(ProjectRefusal.NotAllowed, null)))
        says("The computer refused this change.", ended(Ending.Refused(ProjectRefusal.Other, "some_new_code")))
    }

    // ---- The person, folders, what the phone may use ----

    private fun text(text: String?) = LineOfText(text?.let(ValueOfText::Is) ?: ValueOfText.NotSet, false)

    @Test
    fun `what every Fonso knows about the person`() = page("profile") {
        val words = ProfileWords { studio }
        says("Your name | Your full name, as your Fonsos write it.", words.row(What.Name))
        says("What you know | So explanations fit it.", words.row(What.Knows(io.cortexkit.alfonso.bridge.profile.Scope(io.cortexkit.alfonso.bridge.profile.ScopeKind.Project, "p"))))
        val lines = Lines(
            text("Mila Brandt"), text(null), text("she/her"), LineOfTechnical(ValueOfTechnical.Is(Technical.Everyday), false),
            LineOfReplyLength(ValueOfReplyLength.NotKnown, false), text("Europe/Madrid"), 2,
        )
        says("[Mila Brandt]", words.value(lines.name))
        says("Not set", words.value(lines.called))
        says("[Madrid]", words.zone(lines.timeZone))
        says("Everyday", words.value(lines.technical))
        says("Chosen in a newer Alfonso", words.value(lines.replyLength))
        says("Concise", words.length(ReplyLength.Concise))
        says("2 lines", words.known(lines))
        says("1 line", words.known(lines.copy(knownIn = 1)))
        says("Not set", words.known(lines.copy(knownIn = 0)))
        val page = Profile(lines, null, null, null, emptyList())
        assertEquals("a page that is simply there needs no word", emptyList<Sentence>(), words.notes(page))
        ours(listOf("You can change these when a paired computer answers."), words.notes(page.copy(locked = Locked.NoComputer)))
        ours(listOf("Couldn’t read this from studio again, so it may have changed."), words.notes(page.copy(notRead = listOf(key))))
        ours(listOf("Couldn’t read this from studio."), words.notes(page.copy(lines = null, notRead = listOf(key))))
        says("Use at most 64 characters.", words.problem(io.cortexkit.alfonso.bridge.profile.Problem.TooLong(64)))
        says("This change couldn’t be confirmed.", words.saved(io.cortexkit.alfonso.bridge.profile.SavedEnd.NotConfirmed))
    }

    @Test
    fun `the folders of a computer`() = page("folders") {
        val from = example<FoldersPage, FoldersPage> { page -> page.takeIf { it.its.sheet != null && it.its.projects.isNotEmpty() } }
        val calm = from.its.copy(isReading = false, nothing = false, trouble = null, unreadable = 0, wasChanged = false)
        fun page(its: io.cortexkit.alfonso.bridge.folders.Page, isStarting: Boolean = false) = FoldersWords(FoldersPage(studio, isStarting, its))
        val words = page(calm)
        fun state(state: FolderState) = words.state(from.its.projects.first().copy(state = state))
        says("Approved", state(FolderState.Approved))
        says("Approve…", state(FolderState.ToApprove))
        says("Can’t verify this folder.", state(FolderState.CannotVerify))
        says("Approve it on studio.", state(FolderState.NotNow(NotNow.NotOffered)))
        val why = listOf(
            "The folder changed. Check it again.", "You didn’t approve it.", "Confirmation isn’t available right now.", "studio refused it.",
            "This didn’t reach studio. Try again.", "studio hasn’t confirmed it yet.",
        )
        for ((one, text) in FolderWhy.entries.zip(why)) says(text, words.why(one))
        ours(listOf("2 folders can’t be shown here. Look at them on studio."), page(calm.copy(unreadable = 2)).notes())
        ours(listOf("1 folder can’t be shown here. Look at it on studio."), page(calm.copy(unreadable = 1)).notes())
        ours(listOf("No folders."), page(calm.copy(nothing = true)).notes())
        val tooOld = calm.copy(trouble = FoldersTrouble.NotOffered)
        ours(listOf("studio can’t show its folders here yet. Update CortexKit there."), page(tooOld).notes())
        assertEquals("a computer that is just starting isn't too old", emptyList<Sentence>(), page(tooOld, isStarting = true).notes())
        val sheet = from.its.sheet!!.copy(kind = io.cortexkit.alfonso.bridge.folders.Kind.Project)
        says("Project folder · On studio", words.title(sheet))
    }

    @Test
    fun `what this phone may use`() = page("reach") {
        fun page(trouble: ReachTrouble?, services: List<ServiceRow>? = emptyList(), checkedAt: Long? = now - MINUTE, isStarting: Boolean = false) = ReachWords(
            ReachPage(studio, isStarting, ReachAt.Services, Reach(key, services, Reading(false, checkedAt, trouble, 0)), null, null),
        )
        val words = page(null)
        says("To change what this phone may use, open Computers in Alfonso on studio.", words.footer())
        says("Credential Vault", words.service(ServiceRow("claustrum", Title.Words("Claustrum"), Stands.SomeOn)))
        says("[Harbour tickets]", words.service(ServiceRow("tickets", Title.Words("Harbour tickets"), Stands.AllOn)))
        for ((stands, text) in Stands.entries.zip(listOf("All on", "Some on", "View only", "Off"))) says(text, words.stands(stands))
        fun because(why: Because) = words.because(Thing("t", Title.Words("Call"), null, Is.NotThere(why)))
        says("Not available: needs “Voice and Media” and 2 more", because(Because.Needs(Title.Words("Voice and Media"), 2)))
        says("Not available: needs “read_notes”", because(Because.Needs(Title.Code("read_notes"), 0)))
        says("Not available: “Notes” isn’t running", because(Because.NotRunning(Title.Words("Notes"))))
        says("Only in the release version of the app", because(Because.OnlyInRelease))
        says("Not checked since 14:05", page(ReachTrouble.Away).reading(now, utc))
        says("studio isn’t answering.", page(ReachTrouble.Away, checkedAt = null).reading(now, utc))
        says("studio refused to say what this phone may use. · Not checked since 14:05", page(ReachTrouble.Refused).reading(now, utc))
        assertNull("a computer that is just starting isn't too old", page(ReachTrouble.NotOffered, isStarting = true).reading(now, utc))
        assertNull(words.reading(now, utc))
    }

    // ---- The picture of a run ----

    private fun step(name: String, state: State, time: WorkTime, detail: Detail? = null) = StepCard(
        "s", StepKind.Seat, OwnWords(name), ModelName("Anthropic", "Claude Opus 5.6"), "high", state, time, null, null, detail, null, emptyList(), null, Rect(0f, 0f, 1f, 1f),
    )

    @Test
    fun `the picture of a run`() = page("run") {
        fun whole(state: State, time: WorkTime = WorkTime.Unknown, paused: Long = 0) = Whole(state, time, 3, paused, 6, false, null)
        fun line(whole: Whole, stands: RunStands = RunStands.Good) = RunWords.whole(whole, stands, now)
        says("3 of 6 done · running 11m", line(whole(State.Running, WorkTime.Since(now - 11 * MINUTE, 0))))
        says("3 of 6 done · 1 paused · running 1h 32m", line(whole(State.Running, WorkTime.Since(now - 92 * MINUTE, 0), paused = 1)))
        says("3 of 6 done", line(whole(State.Running, WorkTime.Since(now - 11 * MINUTE, 0)), RunStands.NotRefreshed))
        says("3 of 6 done · finished in 41m", line(whole(State.Done, WorkTime.Took(41 * MINUTE, began = 0, ended = 41 * MINUTE)), RunStands.NotRefreshed))
        says("3 of 6 done · failed after 5m", line(whole(State.Failed, WorkTime.Took(5 * MINUTE, began = 0, ended = 5 * MINUTE))))
        says("3 of 6 done · waiting for review", line(whole(State.WaitsForReview)))
        says("Showing 1000 of 1240 steps", RunWords.cut(whole(State.Running).copy(steps = 1_000, isCut = true, ofAll = 1_240)))
        says("Showing the first 1000 steps", RunWords.cut(whole(State.Running).copy(steps = 1_000, isCut = true)))
        part("The steps")
        val classify = step("Classify", State.Done, WorkTime.Took(4 * SECOND, began = 0, ended = 4 * SECOND))
        says("Done · 4s", RunWords.status(classify, now))
        says("[Claude Opus 5.6 · high]", RunWords.model(classify))
        val replaced = step("Seat 2", State.Failed, WorkTime.Took(3 * MINUTE, began = 0, ended = 3 * MINUTE), Detail.Replaced(Why.HitItsTimeLimit))
        says("Failed · Replaced", RunWords.status(replaced, now))
        says("Failed: “The model run ended with an error.” · Replaced", RunWords.spokenStatus(replaced.copy(failure = OwnWords("The model run ended with an error.")), now))
        says("This attempt hit its time limit and was stopped, so it was replaced.", RunWords.why(replaced))
        says("Waiting for an answer · 24m", RunWords.status(step("Mason", State.WaitsForAnswer, WorkTime.InState(now - 24 * MINUTE)), now))
        says("[2 of 2 seats]", RunWords.detail(step("Gather", State.Done, WorkTime.Unknown, Detail.Words(OwnWords("2 of 2 seats")))))
        says("Seat", RunWords.name(step(" ", State.NotStarted, WorkTime.Unknown)))
        part("When it can't be read")
        val page = example<RunPage, RunPage> { page -> page.takeIf { it.computer != null && it.shown != null } }
        fun note(stands: RunStands, hasPicture: Boolean = false) =
            RunWords.note(page.copy(computer = page.computer!!.copy(name = studio), stands = stands, shown = page.shown.takeIf { hasPicture }))
        says("Reading how it ran", note(RunStands.Good))
        says("Couldn’t refresh. This shows how the run looked when last read.", note(RunStands.NotRefreshed, hasPicture = true))
        says("Couldn’t read how this ran. Trying again.", note(RunStands.NotRefreshed))
        says("studio has no record of this run anymore.", note(RunStands.Over(io.cortexkit.alfonso.bridge.run.Over.NoRecord)))
    }

    // ---- Programs ----

    private fun program(says: Says, program: Program = Program.ClaudeCode, noInstall: NoInstall? = null, kind: InstallKind = InstallKind.Install) =
        ProgramLine(key, program, says, kind, OpenWith.Install, noInstall)
    private fun card(line: ProgramLine, couldNotBeRead: Boolean = false) = ProgramCard(line, couldNotBeRead, true)

    @Test
    fun `installing a program`() = page("programs") {
        val words = ProgramWords(studio)
        says(
            "Claude Code isn’t installed | This chat needs Claude Code, and studio doesn’t have it. Your message stays here.", words.card(card(program(Says.Missing))),
        )
        says("Claude Code is ready | studio has it now. Your message can go out.", words.card(card(program(Says.Ready))))
        says("Couldn’t check whether Claude Code is on studio.", words.card(card(program(Says.Missing), couldNotBeRead = true)))
        says("Needs Claude Code, which isn’t on studio.", words.line(program(Says.Missing)))
        says("Needs another program, which isn’t on studio.", words.line(program(Says.Missing, Program.Other("some-new-one"))))
        val loading = Install.Loading(84_000_000, 162_300_000)
        says("Installing Claude Code, 84 of 162 MB", words.line(program(Says.Installing(loading))))
        says("Install it in Alfonso on studio.", words.noInstall(NoInstall.There, Program.ClaudeCode))
        val broken = program(Says.Broken("2.1.9", TheirWords("exit status 1")))
        says("[exit status 1]", words.lineReason(broken))
        part("The sheet")
        val from = example<ProgramsPage, io.cortexkit.alfonso.bridge.programs.Sheet> { it.sheet }
        fun sheet(page: SheetPage, isConnected: Boolean = true, kind: InstallKind = InstallKind.Install, program: Program = Program.ClaudeCode) =
            from.copy(program = program, kind = kind, page = page, isConnected = isConnected)
        fun title(expected: String, page: SheetPage) = says(expected, words.title(sheet(page)))
        fun text(page: SheetPage, vararg expected: String) = ours(expected.asList(), words.text(sheet(page)))
        val asks = SheetPage.Asks(162_000_000)
        title("Install Claude Code on studio?", asks)
        text(
            asks, "Your Claude subscription works only through Claude Code, Anthropic’s own program. It isn’t on studio yet.",
            "studio downloads a version that CortexKit has tested, 162 MB. Only CortexKit uses it.",
        )
        says("Anthropic’s terms apply.", words.termsApply(Program.ClaudeCode))
        val again = sheet(SheetPage.Asks(null), kind = InstallKind.Beside(Broken("2.1.9", TheirWords("exit status 1"))))
        says("Install a Claude Code that works on studio?", words.title(again))
        ours(
            listOf(
                "The Claude Code 2.1.9 on studio doesn’t work with CortexKit.",
                "studio downloads a version that CortexKit has tested. Only CortexKit uses it.", "Yours stays as it is.",
            ),
            words.text(again),
        )
        says("[exit status 1]", words.reason(again))
        title("Installing Claude Code on studio…", SheetPage.Runs(loading))
        text(SheetPage.Runs(loading), "84 of 162 MB", "It goes on when you close this.")
        text(SheetPage.Runs(Install.Loading(84_000_000, null)), "84 MB", "It goes on when you close this.")
        text(SheetPage.Failed(FailedWhy.WrongFile, null), "The download wasn’t what CortexKit has signed, so studio threw it away.")
        title("Claude Code couldn’t be installed", SheetPage.Failed(FailedWhy.Other, null))
        val off = program(Says.SwitchedOff(null)).copy(button = null)
        val switchOn = "Switch it on in Alfonso on studio, in the settings under Third-Party Harnesses."
        says("Claude Code is switched off on studio", words.line(off))
        says(switchOn, words.lineReason(off))
        says("Claude Code is switched off on studio | $switchOn", words.card(card(off)))
        title("Claude Code is switched off on studio", SheetPage.SwitchedOff(loading))
        text(SheetPage.SwitchedOff(loading), switchOn, "Installing Claude Code…", "84 of 162 MB", "It goes on when you close this.")
        val brokenPi = SheetPage.Failed(FailedWhy.Message(TheirWords("Pi needs a newer Node.js.")), null)
        title("Pi needs a newer Node.js.", brokenPi)
        text(brokenPi)
        val wrongClock = SheetPage.Refused(Refusal.Message(TheirWords("This computer’s clock seems to be wrong.")))
        title("This computer’s clock seems to be wrong.", wrongClock)
        text(wrongClock)
        text(SheetPage.Failed(FailedWhy.TookTooLong, null), "Claude Code was started on studio and didn’t answer in time. Closing other programs there can help.")
        for ((connection, expected) in listOf(
            DownloadConnection.ProxyUnreachable to "The download stopped: the proxy on studio doesn’t answer. Check the network or proxy settings there.",
            DownloadConnection.ProxyRefused to "The download stopped: the proxy on studio doesn’t let it reach the publisher. Whoever runs that network can allow it.",
            DownloadConnection.ProxyWantsSignIn to "The download stopped: the proxy on studio wants a sign-in. Add it to the proxy settings there.",
            DownloadConnection.TlsUntrusted to "The download stopped: studio doesn’t trust the connection to the publisher. A company network or an antivirus program may be inspecting it.",
            DownloadConnection.TlsExpired to "The download stopped: the publisher’s certificate has expired or isn’t valid yet. Check the date and time on studio.",
            DownloadConnection.TlsWrongHost to "The download stopped: something else answered in place of the publisher. Check the network on studio, for example for a sign-in page.",
        )) text(SheetPage.Failed(FailedWhy.Connection(connection), null), expected)
        text(SheetPage.Failed(FailedWhy.UnsafePath, null), "CortexKit can’t use the copy of Claude Code that it has recorded on studio.")
        text(SheetPage.Refused(Refusal.UnsafePath), "CortexKit can’t use the copy of Claude Code that it has recorded on studio.")
        text(SheetPage.Refused(Refusal.StateDamaged), "CortexKit on studio can’t read its record of installed programs.")
        text(SheetPage.Refused(Refusal.Busy), "Claude Code is in use on studio right now. Try again in a moment.")
        text(SheetPage.Refused(Refusal.AlreadyAsking), "studio already asks for this. Answer the question there first.")
        text(SheetPage.Refused(Refusal.TooManyQuestions), "Other questions wait for an answer on studio. Answer them first.")
        text(SheetPage.Refused(Refusal.NobodyAnswered), "Nobody answered on studio, so nothing was installed.")
        text(SheetPage.Refused(Refusal.NotVerified), "Nothing was installed. Verifying it’s you didn’t complete.")
        text(SheetPage.Refused(Refusal.Other), "studio refused to install Claude Code.")
        text(SheetPage.NotSent, "This didn’t reach studio. Nothing was installed.")
        text(SheetPage.NotReached, "studio isn’t answering. Try again when it’s back.")
        ours(
            listOf("studio isn’t answering. This page goes on when it’s back.", "Waiting for studio…"), words.text(sheet(SheetPage.Asked, isConnected = false)),
        )
    }

    @Test
    fun `a program of the person's own`() = page("programs of the person") {
        val words = ProgramWords(studio)
        val from = example<ProgramsPage, io.cortexkit.alfonso.bridge.programs.Sheet> { it.sheet }
        fun sheet(kind: InstallKind, page: SheetPage, program: Program) = from.copy(program = program, kind = kind, page = page, isConnected = true)
        val pi = InstallKind.SetUp("0.62.1")
        says("Needs Pi, and yours on studio isn’t set up for CortexKit yet.", words.line(program(Says.Found, Program.Pi, kind = pi)))
        says("Needs Pi, and yours on studio isn’t set up for CortexKit yet.", words.line(program(Says.Found, Program.Pi, kind = InstallKind.SetUp(null))))
        val newer = InstallKind.SetUp("2.5.1")
        says("Needs OpenCode 2, and yours on studio isn’t set up for CortexKit yet.", words.line(program(Says.Found, Program.OpenCode, kind = newer)))
        says("Setting up Pi, 4 of 12 MB", words.line(program(Says.Installing(Install.Loading(4_000_000, 12_000_000)), Program.Pi, kind = pi)))
        says("Setting up Pi, almost done", words.line(program(Says.Installing(Install.Checking), Program.Pi, kind = pi)))
        val asks = sheet(pi, SheetPage.Asks(12_000_000), Program.Pi)
        says("Set up your Pi for CortexKit?", words.title(asks))
        ours(
            listOf(
                "Pi 0.62.1 is on studio, and CortexKit doesn’t use it yet.",
                "CortexKit downloads what it adds, 12 MB. Only CortexKit uses it. Your Pi stays as it is.",
            ),
            words.text(asks),
        )
        says("Pi couldn’t be set up", words.title(sheet(pi, SheetPage.Refused(Refusal.NotInstalled), Program.Pi)))
        ours(listOf("studio has no Pi. Install it there first."), words.text(sheet(pi, SheetPage.Refused(Refusal.NotInstalled), Program.Pi)))
        val old = Broken("1.0.4", null)
        val beside = sheet(InstallKind.BesideOpenCode1(old), SheetPage.Asks(null), Program.OpenCode)
        says("Install OpenCode 2?", words.title(beside))
        ours(
            listOf(
                "studio has OpenCode 1, and CortexKit needs OpenCode 2.",
                "studio downloads a version that CortexKit has tested. Only CortexKit uses it.", "Your OpenCode 1 and its chats stay as they are.",
            ),
            words.text(beside),
        )
        says("Install an OpenCode 2 that works?", words.title(sheet(InstallKind.Beside(old), SheetPage.Asks(null), Program.OpenCode)))
    }

    // ---- A Fonso that waits ----

    @Test
    fun `a Fonso that waits before it can begin`() = page("held") {
        fun held(why: HeldBack, name: String? = "Mila") = ChatWords.held(Standing.Held(why, "Your computer has to allow it.", null), name)
        says("Mila waits for a permission", held(HeldBack.NeedsPermission))
        says("Mila is starting its chat", held(HeldBack.Starting))
        says("Mila couldn’t start", held(HeldBack.CouldntStart))
        says("Unnamed Fonso couldn’t start", held(HeldBack.CouldntStart, null))
    }

    // ---- On one line ----

    /** The picture shows these on one line of a phone that is 360 wide. So many signs fit there in the size of that place. */
    @Test
    fun `what stands on one line fits there`() {
        fun fits(most: Int, sentences: List<Sentence>) {
            for (sentence in sentences) Finished.text(sentence).let { assertTrue("$it: ${it.length} signs", it.length <= most) }
        }
        val makeup = MakeupWords("Juniper", studio)
        fits(12, Tab.entries.map(makeup::tab) + Use.entries.map(makeup::use))
        fits(24, listOf(Bar(12, null, emptyList(), true, emptyList(), 0, false, true, true), Bar(12, null, emptyList(), true, emptyList(), 0, true, true, true)).map(makeup::save))
        val how = listOf(How.Running(now - 25 * HOUR), How.Quiet(now - 25 * HOUR), How.Waiting, How.Exit(255), How.Signal(15), How.StoppedByYou, How.TimedOut)
        fits(20, how.map { ShellsWords.how(it, now, seconds = false)!!.words })
        val states = State.entries.map { step("Seat 2", it, WorkTime.Unknown) }.map { RunWords.status(it, now).words }
        fits(22, states)
        val reach = ReachWords(ReachPage(studio, false, ReachAt.Services, Reach(key, null, Reading(false, null, null, 0)), null, null))
        fits(12, Stands.entries.map { reach.stands(it)!! })
        fits(14, Technical.entries.map(ProfileWords { null }::technical) + ReplyLength.entries.map(ProfileWords { null }::length))
    }
}
