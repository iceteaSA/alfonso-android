package io.cortexkit.alfonso.catalog

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.catalog.Button
import io.cortexkit.alfonso.bridge.catalog.Chosen
import io.cortexkit.alfonso.bridge.catalog.ComputerName as Name
import io.cortexkit.alfonso.bridge.catalog.Filter
import io.cortexkit.alfonso.bridge.catalog.Kind
import io.cortexkit.alfonso.bridge.catalog.List as Listed
import io.cortexkit.alfonso.bridge.catalog.Module
import io.cortexkit.alfonso.bridge.catalog.Newer
import io.cortexkit.alfonso.bridge.catalog.Note
import io.cortexkit.alfonso.bridge.catalog.OnComputer
import io.cortexkit.alfonso.bridge.catalog.OneVersion
import io.cortexkit.alfonso.bridge.catalog.Package
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.catalog.Platform
import io.cortexkit.alfonso.bridge.catalog.Public
import io.cortexkit.alfonso.bridge.catalog.Published
import io.cortexkit.alfonso.bridge.catalog.Publisher
import io.cortexkit.alfonso.bridge.catalog.Row
import io.cortexkit.alfonso.bridge.catalog.Seen
import io.cortexkit.alfonso.bridge.catalog.State
import io.cortexkit.alfonso.bridge.catalog.Switch
import io.cortexkit.alfonso.bridge.catalog.SwitchId
import io.cortexkit.alfonso.bridge.catalog.Title
import io.cortexkit.alfonso.bridge.catalog.Used
import io.cortexkit.alfonso.bridge.catalog.UsedByFonso
import io.cortexkit.alfonso.bridge.catalog.Users
import io.cortexkit.alfonso.bridge.catalog.View
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.PackagePage
import io.cortexkit.alfonso.bridge.install.Asked
import io.cortexkit.alfonso.bridge.install.PackageKind
import io.cortexkit.alfonso.bridge.install.What
import io.cortexkit.alfonso.ui.things.fonso

// Values that the tests have written down: the invented packages of the approved pictures.

internal const val AT = 1_798_034_760_000L
internal const val DAY = 24 * 3_600_000L

internal val studio = Name(ComputerKey("studio-key"), "studio", null)
internal val homePc = Name(ComputerKey("home-pc-key"), "home-pc", null)
internal val attic = Name(ComputerKey("attic-key"), "attic", null)

internal fun face(name: String) = Face("$name.png", null)
internal val fonsos = listOf("Juniper", "Wren", "Moss").map { KnownFonso(FonsoId("agent_${it.lowercase()}"), fonso(it, face(it))) }

internal val ours = Publisher("@cortexkit", isRepository = false, isCertified = true)

internal fun row(
    kind: Kind, name: String, title: String, summary: String?, used: Used = Used.NotInstalled, update: Boolean = false, publisher: Publisher? = ours, scope: String? = null, soleFonso: String? = null,
    reads: Long? = null, changes: Long? = null,
) = Row(PackageId(kind.name.lowercase(), name), kind, null, false, null, Title(title, scope), publisher, summary, null, used, soleFonso, reads, changes, update)

internal fun usedBy(fonsos: Long = 0, projects: Long = 0, isAll: Boolean = true) = Used.By(fonsos, projects, emptyList(), isAll)

internal val tidy = row(
    Kind.Flow, "@cortexkit/flow-board-tidy", "Tidy the board", "Keeps a Fonso’s board true: finds forgotten work and waits that no longer wait on anything.", usedBy(fonsos = 4), update = true,
)
internal val calendar = row(Kind.Ability, "@cortexkit/ability-calendar", "Calendar", "Reads your calendars and adds events to them, in the calendar app this computer has.")
internal val rows = listOf(
    tidy,
    row(Kind.MemoryPack, "@cortexkit/memory-swe", "Software engineering", "How a software project’s memories are kept and maintained.", usedBy(projects = 3)),
    row(Kind.Persona, "@cortexkit/persona-cto", "Technical lead", "Runs a group of projects: plans the work, hires Fonsos and reviews what they ship.", usedBy(fonsos = 1), soleFonso = "Juniper"),
    row(Kind.Plugin, "@samira-k/tide-tables", "Tide tables", "Looks up the tides of any harbour.", publisher = Publisher("@samira-k", false, false), scope = "@samira-k", reads = 2),
    calendar,
)

internal val fresh = Public(isReading = false, trouble = null, readAt = AT, isPartial = false)
internal val isOn = Switch(true, null, null, SwitchId(1), studio)
internal val anew = View(Filter.All, "", null)

internal val pluginsView = View(Filter.Plugins, "", null)

internal fun plugin(name: String, title: String, topic: String?, used: Used = Used.NotInstalled, reads: Long? = null) =
    row(Kind.Plugin, "@example/$name", title, null, used, reads = reads).copy(category = topic, toolsFromServer = reads == null)

internal val today = plugin("today", "Today", "tasks", usedBy(fonsos = 3)).copy(summary = "Plan the work for the week.", update = true)
internal val pluginRows = listOf(
    plugin("pages", "Paper Shelf", "documents").copy(summary = "Find and update your files."),
    plugin("inbox", "Inbox Mirror", "communication").copy(publisher = Publisher("@example", false, false), summary = "Read your mail."),
    plugin("ideas", "Idea Board", "tasks").copy(summary = "Keep a list of things to do.", picture = "idea-logo"),
    today,
    plugin("notes", "Week Notes", "tasks", reads = 2).copy(summary = "Read notes for each project."),
    plugin("calendar", "Day View", "calendar", Used.ByNobody).copy(summary = "See what is on your calendar."),
    plugin("extra", "Quick Copy", null, Used.NotKnown),
)

internal fun pluginList(rows: List<Row> = pluginRows, public: Public = fresh, complete: Boolean = true) =
    listOf(rows, public, switch = null).copy(canCountPlugins = complete)

internal fun listOf(rows: List<Row>, public: Public = fresh, notes: List<Note> = emptyList(), switch: Switch? = isOn, isSurelyEmpty: Boolean = false) =
    Listed(rows, null, public, notes, switch, isSurelyEmpty, canCountPlugins = false)

internal fun page(list: Listed = listOf(rows), one: PackagePage? = null, faces: List<Pair<FonsoId, Face>> = fonsos.map { it.id to face(it.id.text) }) = CatalogPage(
    list, one, null, null, emptyList(), faces, listOf(studio, homePc, attic).map { it.key to ComputerName(it.name, it.mark) },
    sampleWords(list, one),
)

internal val nobody = Users(emptyList(), emptyList(), emptyList(), isAll = true)
internal val published = Published("1.0.0", AT - 16 * DAY, listOf(Platform.MacOs), 2, 1, false, "calendar", null, isNew = true)

internal fun version(version: String, state: State = State.Ready(false), update: Newer = Newer.None, users: Users = nobody) =
    OneVersion(version, null, ours, state, true, true, null, update, null, users, null, null)

internal fun on(computer: Name, state: State, versions: List<OneVersion> = emptyList(), seen: Seen = Seen.Now) =
    OnComputer(computer, state, seen, Chosen.Version("4.8.0"), versions, null, null, null)

internal fun asked(what: What, kind: PackageKind, name: String, version: String, title: String) = Asked(studio.key.text, what, kind, name, version, null, title)

/** Not installed anywhere, as in the picture of an ability. */
internal val ability = PackagePage(
    calendar.id, Package(calendar, null, published, fresh, listOf(on(studio, State.NotInstalled)), nobody, Button.Install(studio, "1.0.0")),
    asked(What.Add, PackageKind.Ability, calendar.id.name, "1.0.0", "Calendar"), emptyList(), emptyList(),
)

internal val threeComputers = listOf(
    on(studio, State.Ready(false)), on(homePc, State.NotReady(listOf(Module("basal", "Automations")))), on(attic, State.Offline, seen = Seen.Never),
)
internal val twoUsers = Users(listOf("Juniper", "Wren").map { UsedByFonso(FonsoId("agent_${it.lowercase()}"), it) }, emptyList(), emptyList(), isAll = true)

/** Installed on three computers and with an update, as in the picture of a flow. */
internal val flow = PackagePage(
    tidy.id, Package(tidy, null, published.copy(version = "5.0.0", platforms = emptyList(), reads = null, changes = null), fresh, threeComputers, twoUsers, Button.Update(studio, "4.8.0", "5.0.0")),
    asked(What.Update("4.8.0"), PackageKind.Flow, tidy.id.name, "5.0.0", "Tidy the board"), emptyList(), emptyList(),
)
