package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.catalog.Blocker
import io.cortexkit.alfonso.bridge.catalog.Button
import io.cortexkit.alfonso.bridge.catalog.ByItself
import io.cortexkit.alfonso.bridge.catalog.CheckTrouble
import io.cortexkit.alfonso.bridge.catalog.Chosen
import io.cortexkit.alfonso.bridge.catalog.ComputerName
import io.cortexkit.alfonso.bridge.catalog.FailedCheck
import io.cortexkit.alfonso.bridge.catalog.Filter
import io.cortexkit.alfonso.bridge.catalog.Kind
import io.cortexkit.alfonso.bridge.catalog.Memory
import io.cortexkit.alfonso.bridge.catalog.Module
import io.cortexkit.alfonso.bridge.catalog.Newer
import io.cortexkit.alfonso.bridge.catalog.NoButton
import io.cortexkit.alfonso.bridge.catalog.Note
import io.cortexkit.alfonso.bridge.catalog.Package
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.catalog.Platform
import io.cortexkit.alfonso.bridge.catalog.Public
import io.cortexkit.alfonso.bridge.catalog.PublicTrouble
import io.cortexkit.alfonso.bridge.catalog.Published
import io.cortexkit.alfonso.bridge.catalog.Reason as UpdateReason
import io.cortexkit.alfonso.bridge.catalog.Row
import io.cortexkit.alfonso.bridge.catalog.Seen
import io.cortexkit.alfonso.bridge.catalog.State
import io.cortexkit.alfonso.bridge.catalog.Switch
import io.cortexkit.alfonso.bridge.catalog.SwitchStatus
import io.cortexkit.alfonso.bridge.catalog.Trouble
import io.cortexkit.alfonso.bridge.catalog.UpdateCheck
import io.cortexkit.alfonso.bridge.catalog.UpdateHow
import io.cortexkit.alfonso.bridge.catalog.Used
import io.cortexkit.alfonso.bridge.catalog.UsedByFonso
import io.cortexkit.alfonso.bridge.catalog.Users
import io.cortexkit.alfonso.bridge.catalog.WhichComputer
import io.cortexkit.alfonso.bridge.features.PackagePage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CatalogWordsTest {
    private val studio = ComputerName(ComputerKey("key-studio"), "studio", null)
    private val now = 1_795_000_000_000L

    @Test
    fun `the words of the catalog cover every code and fit on the page`() {
        val out = FourthSupport()

        Filter.values().forEach { out.show("Filter ${it.name}", CatalogWords.filter(it)) }
        assertEquals("Plugins", Finished.text(CatalogWords.filter(Filter.Plugins)))
        assertEquals("Memory packs", Finished.text(CatalogWords.filter(Filter.MemoryPacks)))
        Kind.values().forEach { out.show("Kind ${it.name}", CatalogWords.kind(it)) }
        assertEquals("Package", Finished.text(CatalogWords.kind(Kind.Other)))

        val usedCases = listOf(
            Used.NotInstalled,
            Used.ByNobody,
            Used.NotKnown,
            Used.By(3, 1, listOf(WhichComputer("m1", studio)), isAll = true),
            Used.By(1, 2, emptyList(), isAll = true),
            Used.By(0, 0, listOf(WhichComputer("m1", studio), WhichComputer("m2", null)), isAll = true),
            Used.By(0, 2, emptyList(), isAll = false),
            Used.By(0, 0, emptyList(), isAll = true),
            Used.By(0, 0, emptyList(), isAll = false),
        )
        usedCases.forEachIndexed { index, u -> out.show("Used case $index", CatalogWords.used(u)) }
        assertEquals("Used by 3 Fonsos and 1 project", Finished.text(CatalogWords.used(usedCases[3])!!))
        assertEquals("Installed · Not in use", Finished.text(CatalogWords.used(Used.ByNobody)!!))
        assertNull(CatalogWords.used(Used.NotKnown))
        assertEquals("Used by Juniper", out.show("Used by one", CatalogWords.used(Used.By(1, 0, emptyList(), isAll = true), "Juniper")))
        assertEquals("Used by Juniper and 2 projects", Finished.text(CatalogWords.used(usedCases[4], "Juniper")!!))
        assertEquals("a name that can't be seen", "Used by 1 Fonso", Finished.text(CatalogWords.used(Used.By(1, 0, emptyList(), isAll = true), " ")!!))
        // Fonsos and projects each decide a form, and a computer that hasn't answered changes the beginning.
        for (isAll in listOf(true, false)) for (fonsos in 0L..2L) for (projects in 0L..2L) {
            if (fonsos + projects == 0L) continue
            val used = Used.By(fonsos, projects, emptyList(), isAll)
            out.show("Used by $fonsos and $projects all=$isAll", CatalogWords.used(used))
            if (fonsos == 1L) out.show("Used by a name and $projects all=$isAll", CatalogWords.used(used, "Juniper"))
        }
        assertEquals("Used by 1 Fonso and 1 project", Finished.text(CatalogWords.used(Used.By(1, 1, emptyList(), isAll = true))!!))
        assertEquals("Used by 2 projects", Finished.text(CatalogWords.used(Used.By(0, 2, emptyList(), isAll = true))!!))
        assertEquals("Used by at least 2 Fonsos and 1 project", Finished.text(CatalogWords.used(Used.By(2, 1, emptyList(), isAll = false))!!))
        val plugin = Row(
            PackageId("plugin", "@samira-k/tide-tables"), Kind.Plugin, null, io.cortexkit.alfonso.bridge.catalog.Title("Tide tables", null), null, null, null, Used.NotInstalled, null, 2, null, false,
        )
        assertEquals("Plugin · Reads 2 · Not installed", out.show("Row of a plugin", CatalogWords.rowDetail(plugin)))
        assertEquals("Plugin · Reads 2 · Changes 0 · Not installed", out.show("Row of a plugin", CatalogWords.rowDetail(plugin.copy(changes = 0))))

        for (trouble in listOf<PublicTrouble?>(null, PublicTrouble.NoAnswer, PublicTrouble.Refused(503), PublicTrouble.Unreadable, PublicTrouble.Endless)) {
            for (partial in listOf(false, true)) {
                for (readAt in listOf<Long?>(null, now)) {
                    val pub = Public(isReading = trouble == null, trouble = trouble, readAt = readAt, isPartial = partial)
                    out.showEach("Public ${trouble?.let { it::class.simpleName }} partial=$partial readAt=$readAt", CatalogWords.publicNotes(pub))
                    out.show("At", CatalogWords.readAt(pub, utc))
                }
            }
        }

        val statuses = listOf<Note>(
            Note.Checking(studio, now),
            Note.Silent(studio, null),
            Note.Silent(studio, now),
            Note.Refused(studio, now),
            Note.Unreadable(studio, 4),
        )
        statuses.forEach { out.show("List note ${it::class.simpleName}", CatalogWords.note(it, utc)) }

        val emptyList = io.cortexkit.alfonso.bridge.catalog.List(emptyList(), null, Public(false, null, now, false), emptyList(), null, true)
        out.show("Empty without search", CatalogWords.empty(emptyList, ""))
        out.show("Empty with search", CatalogWords.empty(emptyList, "Memory pack"))
        assertEquals("Nothing in the catalog matches “Memory pack”.", Finished.text(CatalogWords.empty(emptyList, "Memory pack")!!))
        assertNull(CatalogWords.empty(emptyList.copy(isSurelyEmpty = false), ""))

        out.show("Switch title", CatalogWords.switchTitleLabel())
        out.show("Switch scope", CatalogWords.switchScopeText())
        out.show("Switch access", CatalogWords.switchAccessText())
        assertNull(CatalogWords.switchStatus(null))
        SwitchStatus.values().forEach { status ->
            out.show("SwitchStatus $status", CatalogWords.switchStatus(Switch(true, null, status, null, studio)))
        }
        assertEquals(
            "Not changed. Another device changed this setting first.",
            Finished.text(CatalogWords.switchStatus(Switch(true, null, SwitchStatus.ChangedElsewhere, null, studio))!!),
        )

        // A package page from the core's examples, plus the labels under its title.
        val sample = FourthPages(17).catalogs(2) { it.`package`?.its != null }.first { it.`package`?.its != null }
        out.show("Missing package", CatalogWords.packageMissing(PackagePage(sample.`package`!!.id, null, null, emptyList(), emptyList())))
        assertNull(CatalogWords.packageMissing(sample.`package`!!))

        out.show("Turn on for", CatalogWords.turnOnForFonso())
        out.show("Remove on computer", CatalogWords.removeOnComputerLabel())
        out.showLine("Title blank fallback", CatalogWords.title(io.cortexkit.alfonso.bridge.catalog.Title("", null)))
        out.showLine("Project name null fallback", CatalogWords.projectName(io.cortexkit.alfonso.bridge.catalog.UsedInProject("p1", null)))
        out.showLine("Project name given", CatalogWords.projectName(io.cortexkit.alfonso.bridge.catalog.UsedInProject("p1", "Harbour")))
        out.show("Works on label", CatalogWords.labelWorksOn())
        out.show("Published label", CatalogWords.publishedLabel())
        out.show("Here label", CatalogWords.labelHere())
        out.show("On computers label", CatalogWords.labelOnComputers())
        out.show("Used by label", CatalogWords.labelUsedBy())
        out.show("Can label", CatalogWords.canLabel())

        val scopePublisher = io.cortexkit.alfonso.bridge.catalog.Publisher("@studio", false, false)
        val certified = io.cortexkit.alfonso.bridge.catalog.Publisher("@cortexkit", false, true)
        val pkg = sample.`package`!!.its!!.copy(outside = "@studio")
        out.show("Outside publisher", CatalogWords.publisherWarning(pkg))
        out.show("Cortex publisher", CatalogWords.publisherWarning(pkg.copy(outside = null)))
        out.showLine("Publisher certified", CatalogWords.publisher(certified))
        out.showLine("Publisher scope", CatalogWords.publisher(scopePublisher))
        assertEquals("CortexKit · Version 1.2.0", Finished.text(CatalogWords.versionLine(certified, "1.2.0")!!))
        out.show("Publisher version with scope", CatalogWords.versionLine(scopePublisher, "1.2.0"))
        out.show("Publisher version unknown", CatalogWords.versionLine(null, null))

        out.show("Platforms", CatalogWords.platforms(listOf(Platform.MacOs, Platform.Windows, Platform.Linux, Platform.Other)))
        assertEquals("macOS, Windows, Linux and Other", Finished.text(CatalogWords.platforms(listOf(Platform.MacOs, Platform.Windows, Platform.Linux, Platform.Other))!!))
        val published = pkg.published ?: Published("1.2.0", now, listOf(Platform.MacOs), 5, 2, false, null, null, true)
        out.showTimed("Published day", now, { moment -> CatalogWords.publishedDay(published.copy(at = now), moment, utc) })

        out.showEach("Tool facts plugin", CatalogWords.toolFacts(published.copy(actionsComeLater = false, reads = 4L, changes = 2L), Kind.Plugin).flatMap { listOf(it.first, it.second) })
        out.showEach("Tool facts ability", CatalogWords.toolFacts(published.copy(actionsComeLater = false, reads = 4L, changes = 2L), Kind.Ability).flatMap { listOf(it.first, it.second) })
        out.show("Tool note later", CatalogWords.toolNote(published.copy(actionsComeLater = true)))
        assertEquals(emptyList<Any>(), CatalogWords.toolFacts(published.copy(actionsComeLater = true), Kind.Plugin))

        listOf<String?>(null, "project", "agent", "base", "role-from-later").forEach { role ->
            out.show("Memory role $role", CatalogWords.memoryRole(role))
        }
        out.showLine("Memory summary", CatalogWords.memorySummary(Memory("project", null, null, "A summary from the computer")))

        listOf(
            State.Ready(false),
            State.Ready(true),
            State.NeedsApproval,
            State.NotReady(emptyList()),
            State.NotReady(listOf(Module("basal", "Automations"))),
            State.NotAvailable,
            State.NotInstalled,
            State.Unknown,
            State.Offline,
        ).forEach { state -> out.show("Computer state $state", CatalogWords.state(state)) }
        assertEquals("Not ready yet · Waiting for Automations", Finished.text(CatalogWords.state(State.NotReady(listOf(Module("basal", null))))))

        listOf(Seen.Now, Seen.Never, Seen.Earlier(now)).forEach { seen -> out.show("Seen $seen", CatalogWords.seen(seen)) }
        listOf(Chosen.Version("1.0.0"), Chosen.Nothing, Chosen.Unknown).forEach { c -> out.show("Chosen $c", CatalogWords.chosen(c)) }

        listOf(
            Trouble.ServiceSilent to Module("basal", null),
            Trouble.ServiceRefused to Module("cerebellum", null),
            Trouble.ServiceUnclear to null,
            Trouble.ServiceSilent to null,
            Trouble.ServiceRefused to null,
            Trouble.ServiceUnclear to Module("plexus", null),
            Trouble.RegistrySilent to null,
            Trouble.PublisherNotApproved to null,
            Trouble.ChosenAnew to null,
            Trouble.Other("future_word") to null,
        ).forEach { (trouble, mod) -> out.show("Blocker ${trouble::class.simpleName}", CatalogWords.blocker(Blocker(trouble, mod))) }
        listOf("basal", "prefrontal", "plexus", "cerebellum", "magic-context", "unknown-part").forEach { id ->
            out.show("Service $id", CatalogWords.service(id))
        }

        assertEquals("Unnamed service", Finished.text(CatalogWords.service("unknown-part")))
        assertEquals("A service didn’t answer about this package. It tries again by itself.", Finished.text(CatalogWords.trouble(Trouble.ServiceSilent)))

        val newer = listOf<Newer>(
            Newer.Available("1.3.0", UpdateHow.ByItself, false),
            Newer.Available("1.3.0", UpdateHow.ByHand(UpdateReason.Access), true),
            Newer.None,
            Newer.Unknown,
        )
        newer.forEach { n ->
            out.show("Newer line $n", CatalogWords.newerLine(n))
            out.show("Newer unknown $n", CatalogWords.newerUnknown(n))
            out.show("Needs approval note $n", CatalogWords.needsApprovalNote(n))
        }

        out.showTimed("How by itself", now, { CatalogWords.updateHow(UpdateHow.ByItself, it, utc) })
        out.show("How not said", CatalogWords.updateHow(UpdateHow.NotSaid, now, utc)?.words)
        val reasons = listOf(
            UpdateReason.Major,
            UpdateReason.TooNew(null),
            UpdateReason.TooNew(now + 26 * 3_600_000L),
            UpdateReason.Publisher,
            UpdateReason.Access,
            UpdateReason.Choices,
            UpdateReason.Connection,
            UpdateReason.Removes,
            UpdateReason.Tried,
            UpdateReason.ReviewIncomplete,
            UpdateReason.Other,
        )
        reasons.forEach { r -> out.showTimed("Reason $r", now, { moment -> CatalogWords.updateHow(UpdateHow.ByHand(r), moment, utc) }) }
        out.showTimed("Came by itself", now, { moment -> CatalogWords.cameByItself(ByItself(now, WhichComputer("m1", studio)), moment, utc) })

        out.showLine("Version title", CatalogWords.versionTitle(sample.`package`?.its?.computers?.firstOrNull()?.versions?.firstOrNull() ?: io.cortexkit.alfonso.bridge.catalog.OneVersion("1.0", null, null, State.Unknown, null, null, null, Newer.Unknown, null, io.cortexkit.alfonso.bridge.catalog.Users(emptyList(), emptyList(), emptyList(), true), null, null)))
        out.show("Wanted itself false", CatalogWords.wantedItself(false))
        out.show("Selection chosen", CatalogWords.selection(true))
        out.show("Selection false", CatalogWords.selection(false))
        assertEquals("Only here because other packages need it", Finished.text(CatalogWords.wantedItself(false)!!))

        val check = UpdateCheck(now, complete = false, failed = CheckTrouble.values().map { FailedCheck(it, "registry.example") })
        CatalogWords.checkNotes(check).forEach { out.show("Check note", it) }
        check.failed.forEach { out.showLine("Check whom", CatalogWords.checkWhom(it)) }
        CheckTrouble.values().forEach { t -> out.show("CheckTrouble $t", CatalogWords.trouble(t)) }

        out.show("Button install", CatalogWords.button(Button.Install(studio, "1.0.0")))
        out.show("Button update", CatalogWords.button(Button.Update(studio, "1.0.0", "1.1.0")))
        assertEquals("Review update to 1.1.0…", Finished.text(CatalogWords.button(Button.Update(studio, "1.0.0", "1.1.0"))!!))
        NoButton.values().forEach { why -> out.show("NoButton $why", CatalogWords.button(Button.None(why))) }
        assertNull(CatalogWords.noButton(NoButton.Installed))
        out.show("Review on", CatalogWords.reviewOn(studio))
        out.show("Not available label", CatalogWords.state(State.NotAvailable))
        out.show("Update tag true", CatalogWords.updateLabel(true))
        out.show("State unknown", CatalogWords.state(State.Unknown))
        out.show("Selection unknown", CatalogWords.selection(null)?.let { it } ?: CatalogWords.state(State.Unknown))

        // Walk all parts of core pages too.
        val pages = FourthPages(23).catalogs(30) { true }
        pages.forEach { page ->
            page.list.rows.forEach { row ->
                out.showLine("Row title", CatalogWords.title(row.title))
                out.showLine("Row summary", CatalogWords.summary(row))
                out.showLine("Row name", CatalogWords.packageName(row))
                out.show("Row detail", CatalogWords.rowDetail(row))
                out.show("Update tag", CatalogWords.updateLabel(row.update))
            }
        }

        out.show("Search", say(R.string.cat_search))
        out.show("Turn on", say(R.string.cat_turn_on_title))
        out.show("Heading above what an update changes", say(R.string.cat_changes_heading))
        out.show("Show all", CatalogWords.showAll(Users(List(44) { UsedByFonso(FonsoId("a$it"), null) }, emptyList(), emptyList(), true)))

        out.write("catalog-story", "cat_")
    }
}
