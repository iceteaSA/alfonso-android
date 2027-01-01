package io.cortexkit.alfonso.catalog

import io.cortexkit.alfonso.bridge.approval.ForGood
import io.cortexkit.alfonso.bridge.approval.Paragraph
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.Rows
import io.cortexkit.alfonso.bridge.approval.RowsId
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.install.AccessBox
import io.cortexkit.alfonso.bridge.install.AccessChange
import io.cortexkit.alfonso.bridge.install.AccessOperation
import io.cortexkit.alfonso.bridge.install.Asked
import io.cortexkit.alfonso.bridge.install.Changed
import io.cortexkit.alfonso.bridge.install.Changelog
import io.cortexkit.alfonso.bridge.install.ChangelogEntry
import io.cortexkit.alfonso.bridge.install.Choice
import io.cortexkit.alfonso.bridge.install.ChoiceKind
import io.cortexkit.alfonso.bridge.install.Choices
import io.cortexkit.alfonso.bridge.install.ChoicesVersion
import io.cortexkit.alfonso.bridge.install.Choosing
import io.cortexkit.alfonso.bridge.install.Computer
import io.cortexkit.alfonso.bridge.install.Content
import io.cortexkit.alfonso.bridge.install.Archive
import io.cortexkit.alfonso.bridge.install.End
import io.cortexkit.alfonso.bridge.install.Files
import io.cortexkit.alfonso.bridge.install.Flow
import io.cortexkit.alfonso.bridge.install.FlowUpdate
import io.cortexkit.alfonso.bridge.install.From
import io.cortexkit.alfonso.bridge.install.Mark
import io.cortexkit.alfonso.bridge.install.More
import io.cortexkit.alfonso.bridge.install.Need
import io.cortexkit.alfonso.bridge.install.NeededBy
import io.cortexkit.alfonso.bridge.install.NoYes
import io.cortexkit.alfonso.bridge.install.Package
import io.cortexkit.alfonso.bridge.install.PackageKind
import io.cortexkit.alfonso.bridge.install.Page
import io.cortexkit.alfonso.bridge.install.Permissions
import io.cortexkit.alfonso.bridge.install.Plugin
import io.cortexkit.alfonso.bridge.install.PluginAction
import io.cortexkit.alfonso.bridge.install.PluginRow
import io.cortexkit.alfonso.bridge.install.PluginUpdate
import io.cortexkit.alfonso.bridge.install.Prose
import io.cortexkit.alfonso.bridge.install.Review
import io.cortexkit.alfonso.bridge.install.Risk
import io.cortexkit.alfonso.bridge.install.Row
import io.cortexkit.alfonso.bridge.install.Scope
import io.cortexkit.alfonso.bridge.install.ScopeRow
import io.cortexkit.alfonso.bridge.install.Section
import io.cortexkit.alfonso.bridge.install.Service
import io.cortexkit.alfonso.bridge.install.SignIn
import io.cortexkit.alfonso.bridge.install.Source
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.bridge.install.Status
import io.cortexkit.alfonso.bridge.install.Subject
import io.cortexkit.alfonso.bridge.install.Tools
import io.cortexkit.alfonso.bridge.install.Update
import io.cortexkit.alfonso.bridge.install.UsedBy
import io.cortexkit.alfonso.bridge.install.User
import io.cortexkit.alfonso.bridge.install.Version
import io.cortexkit.alfonso.bridge.install.What
import io.cortexkit.alfonso.bridge.signed.Computer as SignedComputer
import io.cortexkit.alfonso.bridge.signed.Decision
import io.cortexkit.alfonso.bridge.signed.Holder
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.signed.Named
import io.cortexkit.alfonso.bridge.signed.Permission
import io.cortexkit.alfonso.bridge.signed.PermissionLine
import io.cortexkit.alfonso.bridge.signed.Row as SignedRow
import io.cortexkit.alfonso.bridge.signed.Subject as SignedSubject
import io.cortexkit.alfonso.bridge.signed.SubjectKind

// The invented reviews of the approved pictures.

internal const val STEADY = 86_400_000L

internal fun prose(vararg paragraphs: String) = Prose(paragraphs.map { Paragraph(listOf(Part.Words(it))) })
private val certified = From.Publisher("@cortexkit", "5f0c", isCertified = true)
private val persona = PackageKind.Persona

private fun pkg(kind: PackageKind, name: String, version: String, status: Status, summary: String = "", parents: List<String> = emptyList(), from: From = certified) =
    Package(name, version, kind, status, from, parents, if (summary.isEmpty()) prose() else prose(summary), emptyList(), false, null)

internal fun sheet(asked: Asked, review: Review?, state: State = State.Reviewing, noYes: NoYes? = null, canSayYes: Boolean = review != null && noYes == null && state == State.Reviewing) = Page(
    asked, Computer(studio.key.text, "studio", false), Version(7), ChoicesVersion(3), state, review, null, emptyList(), false, emptyList(), null, null, null, false, End.At(STEADY + 9 * 60_000L), noYes,
    canSayYes, false, STEADY - 1_000, STEADY - 1_000, null, state is State.Failed || noYes == NoYes.Expired || noYes is NoYes.Incomplete, null,
)

internal fun over(sheet: Page): CatalogPage = page(one = if (sheet.asked.kind == persona) technicalLead else flow).copy(sheet = sheet)

internal val technicalLead = ability.copy(
    id = rows[2].id, its = ability.its!!.copy(row = rows[2], published = published.copy(platforms = emptyList(), reads = null, changes = null)),
    review = asked(What.Add, persona, rows[2].id.name, "1.0.0", "Technical lead"),
)

private val board = Flow(
    "@cortexkit/flow-board-tidy", "5.0.0", false, prose("Tidy the board"), prose("Reminds this Fonso about overdue work and unanswered questions."), prose("Every weekday at 09:00"),
    prose("It looks at the board, and wakes the Fonso once when something has waited for too long."), listOf("Board, waits and unfinished work. No private text."), emptyList(), emptyList(),
    listOf("Notifies" to "Wakes this Fonso"), Source("javascript", 2_048, "77aa"), null,
)

/** Picture 153: a persona that brings two packages along, one of which is there already. */
internal val installPersona = Review(
    "review-1", "d1", Subject(persona, "@cortexkit/persona-cto", "1.0.0", "Technical lead", prose()), null, true, emptyList(),
    listOf(
        pkg(persona, "@cortexkit/persona-cto", "1.0.0", Status.Added), pkg(persona, "@cortexkit/persona-base", "1.1.0", Status.Present, parents = listOf("@cortexkit/persona-cto")),
        pkg(PackageKind.Flow, "@cortexkit/flow-board-tidy", "5.0.0", Status.Added, parents = listOf("@cortexkit/persona-base")),
    ),
    listOf(Section("basal", "Flows", Content.Flows(listOf(board)))), emptyList(), emptyList(), null, emptyList(),
)
internal val addPersona get() = technicalLead.review!!

private fun files(name: String, from: String, to: String, canBeCompared: Boolean = true) = Files(name, Archive(from, "aa"), Archive(to, "bb"), canBeCompared)
internal val twoUse = UsedBy(listOf("juniper", "wren").map { User("agent_$it", "@cortexkit/flow-board-tidy", "auto") }, 2, false)

/** Picture 156: an update of a flow with a warning. */
internal val updateFlow = Review(
    "review-2", "d2", Subject(PackageKind.Flow, "@cortexkit/flow-board-tidy", "5.0.0", "Tidy the board", prose()), null, true, emptyList(),
    listOf(pkg(PackageKind.Flow, "@cortexkit/flow-board-tidy", "5.0.0", Status.Updated("4.8.0"))),
    listOf(
        Section(
            "basal", "Flows",
            Content.Flows(
                listOf(
                    board.copy(
                        purpose = prose(), canChange = listOf("Posts to one room"), warnings = listOf(prose("New access. Posting to a room needs your approval for each Fonso.")),
                        update = FlowUpdate(4, null, listOf(Row("Can change", Changed.Added, null, "Posts to one room")), AccessChange(emptyList(), false)),
                    ),
                ),
            ),
        ),
    ),
    emptyList(), emptyList(), Update(listOf(files("@cortexkit/flow-board-tidy", "4.8.0", "5.0.0")), twoUse, addsNoAccess = false), emptyList(),
)
internal val updateTidy get() = flow.review!!

/** Pictures 232 and 233: an automation that comes with a persona gets more access. */
internal val updatePersona = Review(
    "review-3", "d3", Subject(persona, "@cortexkit/persona-cto", "1.1.0", "Technical lead", prose()), null, true, emptyList(),
    listOf(
        pkg(persona, "@cortexkit/persona-cto", "1.1.0", Status.Updated("1.0.0")),
        pkg(PackageKind.Flow, "@cortexkit/flow-github", "5.2.0", Status.Updated("5.1.0"), parents = listOf("@cortexkit/persona-cto")),
    ),
    listOf(
        Section(
            "basal", "Flows",
            Content.Flows(
                listOf(
                    board.copy(
                        `package` = "@cortexkit/flow-github", version = "5.2.0", title = prose("GitHub activity"), purpose = prose("Tells this Fonso about new issues, comments and test results."),
                        canRead = listOf("Also issues, pull requests and test results"),
                        update = FlowUpdate(
                            51, null, listOf(Row("Can read", Changed.Changed, "GitHub notices", "Also issues, pull requests and test results")),
                            AccessChange(listOf(readsGitHub), false),
                        ),
                    ),
                ),
            ),
        ),
    ),
    emptyList(), emptyList(), Update(listOf(files("@cortexkit/flow-github", "5.1.0", "5.2.0")), null, addsNoAccess = false), emptyList(),
)
internal val readsGitHub get() = More.OperationAdded(AccessOperation("plexus", "github_read", prose("Service Connections: read issues, pull requests and test results on GitHub")))
internal fun box(ticked: Boolean) = AccessBox("@cortexkit/flow-github", prose("GitHub activity"), listOf(readsGitHub), ticked)
internal val updateLead = asked(What.Update("1.0.0"), persona, "@cortexkit/persona-cto", "1.1.0", "Technical lead")

// ---- A plugin with ticks that count on all computers ----

private val fonsoNames = listOf("Juniper", "Wren", "Moss")
private fun picks(names: List<String> = fonsoNames) =
    Choices("fonsos", "Which Fonsos may use Notion?", null, listOf("@samira-k/notion" to "2.0.0"), ChoiceKind.Fonsos, 0, 8, names.map { Choice("agent_${it.lowercase()}", it, false) })

internal fun mayUseNotion(name: String) = ForGood(
    "fonsos", listOf(PermissionLine("$name may use Notion.", emptyList())),
    Permission(
        "plexus", Decision.Use,
        listOf(
            SignedRow(
                Holder.Fonso(Named("agent_${name.lowercase()}", name, "this phone", false), null), SignedSubject(SubjectKind.Package, Named("@samira-k/notion", "Notion", "guard", false), null), null,
                emptyList(), signsIn = false, emptyList(),
            ),
        ),
        listOf(SignedComputer("a1", "a1", "studio", "this phone", false), SignedComputer("b2", "b2", "home-pc", "this phone", false)), emptyList(), emptyList(), null,
    ),
    Lasts.UntilRevoked,
)

private val notion = Service("Notion", "https://mcp.notion.example/mcp", Tools.Reviewed(12, 5), listOf(Scope("read_content", "Read your pages")))
internal val installNotion = Review(
    "review-4", "d4", Subject(PackageKind.Plugin, "@samira-k/notion", "2.0.0", "Notion", prose("Reads and writes the pages of a workspace.")), null, true, emptyList(),
    listOf(pkg(PackageKind.Plugin, "@samira-k/notion", "2.0.0", Status.Added, from = From.Publisher("@samira-k", "9c1d", false))),
    listOf(
        Section(
            "plexus", "Plugins",
            Content.Plugins(
                listOf(
                    Plugin(
                        "@samira-k/notion", "2.0.0", notion, listOf(ScopeRow(Scope("read_content", "Read your pages"), null), ScopeRow(Scope("update_content", "Change your pages"), null)),
                        listOf(Need("notion", null)), emptyList(), null,
                    ),
                ),
            ),
        ),
    ),
    listOf(SignIn(Need("notion", null), null, listOf(NeededBy("@samira-k/notion", "2.0.0", "plexus")))), listOf(picks()), null, emptyList(),
)
internal val addNotion = asked(What.Add, PackageKind.Plugin, "@samira-k/notion", "2.0.0", "Notion")

/** @param wasRead the last of the sentences was in sight. */
internal fun ticked(wasRead: Boolean, names: List<String> = listOf("Juniper", "Wren"), onASheet: Boolean = false, ticks: TicksAllow = TicksAllow.These(names.map(::mayUseNotion))): Page =
    sheet(addNotion, installNotion.copy(choices = listOf(picks((fonsoNames + names).distinct())))).copy(
        choosing = listOf(Choosing("fonsos", names.map { "agent_${it.lowercase()}" }, emptyList())), ticksAllow = ticks, permissions = Permissions(names.size.toLong(), 64, 4_000, 700_000), asksTwice = true,
        rows = if (ticks is TicksAllow.These) Rows(RowsId(5), onASheet, wasRead) else null, canSayYes = wasRead, waitsForTheEnd = !wasRead && ticks is TicksAllow.These,
        noYes = when (ticks) {
            TicksAllow.Reading -> NoYes.ReadingTicks
            TicksAllow.NotRead -> NoYes.TicksNotRead
            else -> null
        },
    )

private val searches = PluginAction(Risk.Read, false, emptyList(), "Search pages", false, false, false, false)
internal val updateNotion = installNotion.copy(
    id = "review-5", digest = "d5", packages = listOf(installNotion.packages[0].copy(status = Status.Updated("1.9.0"))), choices = emptyList(),
    sections = listOf(
        Section(
            "plexus", "Plugins",
            Content.Plugins(
                listOf(
                    (installNotion.sections[0].content as Content.Plugins).plugins[0].copy(
                        scopes = listOf(
                            ScopeRow(Scope("read_content", "Read your pages"), Mark.Kept), ScopeRow(Scope("update_content", "Change your pages"), Mark.New),
                        ),
                        update = PluginUpdate(
                            "1.9.0", false,
                            listOf(
                                PluginRow.Address("https://old.notion.example/mcp", "https://mcp.notion.example/mcp"),
                                PluginRow.Action("search_pages", Changed.Changed, searches, searches.copy(risk = Risk.Destructive, asksFirst = true, targets = listOf("web.host")), listOf("inputs")),
                            ),
                        ),
                    ),
                ),
            ),
        ),
    ),
    update = Update(listOf(files("@samira-k/notion", "1.9.0", "2.0.0", canBeCompared = false)), UsedBy(List(14) { User("agent_$it", "@samira-k/notion", if (it == 1) "loses" else "auto") }, 44, true), addsNoAccess = false),
)

// ---- The approved pictures of the two tabs, with what publishers say is new ----

private fun news(vararg versions: Pair<String, List<String>>, earlierAreMissing: Boolean = false) =
    Changelog(versions.map { (version, changes) -> ChangelogEntry(version, changes.map { prose(it) }) }, earlierAreMissing)

private val linear = Plugin(
    "@cortexkit/plugin-linear", "1.4.0", Service("Linear", "https://mcp.linear.example/mcp", Tools.Reviewed(9, 4), emptyList()), emptyList(), listOf(Need("linear", null)), emptyList(),
    PluginUpdate("1.2.0", true, emptyList()),
)
private val trees = listOf("Cedar", "Birch", "Maple", "Willow", "Aspen", "Hazel", "Rowan", "Alder", "Linden", "Juniper")

/** An update that needs nothing new, and that 44 Fonsos use. */
internal val updateLinear = Review(
    "review-6", "d6", Subject(PackageKind.Plugin, "@cortexkit/plugin-linear", "1.4.0", "Linear", prose("Issues, projects and comments in Linear.")), null, true, emptyList(),
    listOf(
        pkg(PackageKind.Plugin, "@cortexkit/plugin-linear", "1.4.0", Status.Updated("1.2.0")).copy(
            changelog = news(
                "1.4.0" to listOf("Create an issue from a chat message.", "Shorter lists: only open issues are read first."), "1.3.0" to listOf("Works with more than one Linear workspace."),
                "1.2.1" to listOf("Comments with a table are read in full."),
            ),
        ),
    ),
    listOf(Section("plexus", "Plugins", Content.Plugins(listOf(linear)))), listOf(SignIn(Need("linear", null), null, listOf(NeededBy("@cortexkit/plugin-linear", "1.4.0", "plexus")))), emptyList(),
    Update(
        listOf(files("@cortexkit/plugin-linear", "1.2.0", "1.4.0")),
        UsedBy(List(44) { User(if (it < trees.size) trees[it] else "Fonso ${it + 1}", "@cortexkit/plugin-linear", "auto") }, 44, false), addsNoAccess = true,
    ),
    emptyList(),
)
internal val tapLinear = asked(What.Update("1.2.0"), PackageKind.Plugin, "@cortexkit/plugin-linear", "1.4.0", "Linear")

private const val REPORT = "@orchard/morning-report"
private val orchard = From.Publisher("@orchard", "7e2a", isCertified = false)

/** An update by another publisher that may do more. */
internal val updateReport = Review(
    "review-7", "d7", Subject(PackageKind.Flow, REPORT, "1.0.3", "Morning report", prose("Writes what happened overnight.")), null, true, emptyList(),
    listOf(
        pkg(PackageKind.Flow, REPORT, "1.0.3", Status.Updated("1.0.0"), from = orchard)
            .copy(changelog = news("1.0.3" to listOf("Small fixes."), "1.0.2" to listOf("The report comes as a table."), earlierAreMissing = true)),
    ),
    listOf(
        Section(
            "basal", "Flows",
            Content.Flows(
                listOf(
                    board.copy(
                        `package` = REPORT, version = "1.0.3", title = prose("Morning report"), purpose = prose("Writes what happened overnight."),
                        update = FlowUpdate(3, null, emptyList(), AccessChange(newInReport, false)),
                    ),
                ),
            ),
        ),
    ),
    emptyList(), emptyList(), Update(listOf(files(REPORT, "1.0.0", "1.0.3")), null, addsNoAccess = false), emptyList(),
)
private val newInReport get() = listOf(More.FolderAdded("~/Work/Reports"), More.WakeForSummary)
internal val tapReport = asked(What.Update("1.0.0"), PackageKind.Flow, REPORT, "1.0.3", "Morning report")
internal val reportNeedsTick = sheet(tapReport, updateReport, noYes = NoYes.AllowMoreAccess).copy(access = listOf(AccessBox(REPORT, prose("Morning report"), newInReport, false)))

/** A first installation with the notes of its version, and with Fonsos to choose. */
internal val installNotionWithNotes = installNotion.copy(
    id = "review-8", digest = "d8", packages = installNotion.packages.map { it.copy(changelog = news("2.0.0" to listOf("Databases with more than 100 rows are read in full."))) },
)

/** The same update of a persona, whose publisher has written about both packages. */
internal val updatePersonaWithNotes = updatePersona.copy(
    packages = updatePersona.packages.map { it.copy(changelog = news(it.version to listOf("Small fixes in ${it.name.substringAfterLast('/')}."))) },
)

internal fun Review.withoutNotes() = copy(packages = packages.map { it.copy(changelog = null) })
