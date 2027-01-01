package io.cortexkit.alfonso

import android.content.res.Resources
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.GoTo
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnDeleting
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.OpenStep
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.connections.ConnectionKey
import io.cortexkit.alfonso.bridge.connections.Seen
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenArtifacts
import io.cortexkit.alfonso.bridge.features.OpenCatalog
import io.cortexkit.alfonso.bridge.features.OpenComputerDevices
import io.cortexkit.alfonso.bridge.features.OpenConnection
import io.cortexkit.alfonso.bridge.features.OpenHistory
import io.cortexkit.alfonso.bridge.features.OpenNotices
import io.cortexkit.alfonso.bridge.features.OpenProfile
import io.cortexkit.alfonso.bridge.features.OpenPrograms
import io.cortexkit.alfonso.bridge.features.OpenProject
import io.cortexkit.alfonso.bridge.features.OpenQuotas
import io.cortexkit.alfonso.bridge.features.OpenReach
import io.cortexkit.alfonso.bridge.features.OpenRestore
import io.cortexkit.alfonso.bridge.features.OpenRun
import io.cortexkit.alfonso.bridge.features.OpenSecrets
import io.cortexkit.alfonso.bridge.features.ReachAt
import io.cortexkit.alfonso.bridge.features.RefusedMessage
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.members.Draft
import io.cortexkit.alfonso.bridge.members.Joins
import io.cortexkit.alfonso.catalog.wholeCatalog
import io.cortexkit.alfonso.flows.allFlows
import io.cortexkit.alfonso.navigation.AtNotices
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.FlowKey
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.navigation.SettingsPage
import io.cortexkit.alfonso.navigation.Sheet
import kotlin.math.roundToInt
import io.cortexkit.alfonso.bridge.members.Open as OpenMembers

// How the pages of the app and those of the core belong together. Each area has its lines in each of these, and OpenPages does the rest.

/** What the core has to do while this page is open. Nothing for one that needs nothing, such as the licenses. */
internal fun needs(page: Destination): List<Needs> = when (page) {
    is Destination.Question -> listOf(Needs.OfCore(Kind.Open(OpenPage.Question(page.id, page.computer))))
    is Destination.Approval -> listOf(Needs.OfCore(Kind.Open(OpenPage.Approval(ApprovalKey(page.computer, page.id)))))
    is Destination.Device -> listOf(Needs.OfCore(Kind.Open(page.setupHandle?.let { OpenPage.SetupRequest(it) } ?: OpenPage.Card(page.card))))
    // The core forgets the tapped alert with every other page that it shows, so it hears of it after this one, and again whenever this one comes back.
    Destination.Arrived -> listOf(Needs.OfCore(Kind.Show(View.Account), Kind.Account(OnAccount.AlertTapped)))
    Destination.SetupArrival -> listOf(Needs.OfCore(Kind.Show(View.Account), Kind.Account(OnAccount.SetupAlertTapped)))
    // What is allowed now stays open beside the history of all, or each turn to that tab would read the permissions of every computer anew.
    is Destination.History -> if (page.fonso == null) listOf(itsPermissions, historyOf(page)) else listOf(historyOf(page))
    Destination.Catalog, is Destination.CatalogPackage -> listOf(itsCatalog)
    is Destination.Connections -> listOf(itsConnections)
    is Destination.Project -> listOf(projectOf(page))
    // The secrets are only asked for once somebody wants to see them. The last one is the one in front.
    is Destination.SignIns -> signInsOf(page).let { its ->
        if (!page.hasLooked) listOf(programsOfSignIns, its) else if (page.isSecrets) listOf(programsOfSignIns, its, secrets) else listOf(programsOfSignIns, secrets, its)
    }
    is Destination.Recovery -> listOf(recoveryOf(page))
    is Destination.Behind -> behindChatOf(page)
    is Destination.MadeOf -> listOf(madeOf(page))
    is Destination.Mail -> listOf(mailOf(page))
    is Destination.Persona -> listOf(personaOf(page))
    is Destination.Hiring -> listOf(hiringOf(page))
    Destination.Budgets -> listOf(budgetsNeed)
    Destination.Quotas -> listOf(quotasNeed)
    Destination.Rooms -> listOf(Needs.OfCore(Kind.Show(View.Rooms)))
    Destination.NewRoom -> listOf(Needs.OfCore(Kind.Show(View.Rooms)), newRoom)
    is Destination.Room -> listOf(Needs.OfCore(Kind.Show(View.Room(page.id))), membersOf(page.id))
    is Destination.Thread -> listOf(threadOf(page))
    is Destination.Flows -> listOfNotNull(itsFlows, page.key?.let(::keyOf))
    is Destination.Run -> listOf(runOf(page))
    is Destination.Permissions -> listOf(itsPermissions)
    is Destination.Removal -> listOf(removalOf(page))
    is Destination.Computer -> listOf(programsOn(page), restoreOn(page), devicesOn(page), versionsOfAll.copy(isPart = true))
    is Destination.Folders -> listOf(foldersOf(page))
    is Destination.Reach -> listOf(reachOf(page))
    is Destination.Settings -> when (page.page) {
        SettingsPage.Personalization -> listOf(profileOf(page))
        // The first page says how much the app keeps on the phone, and it's counted only while this is shown.
        SettingsPage.All, SettingsPage.Storage -> listOf(Needs.OfCore(Kind.Show(View.Storage)))
        SettingsPage.Diagnostics -> listOf(Needs.OfCore(Kind.Show(View.Record)))
        // `Open` begins the steps for asking. The core ends them as soon as it's told to show another page, so it's sent with each return to this
        // one. While the steps are open, it does nothing.
        SettingsPage.DeleteAccount -> listOf(Needs.OfCore(Kind.Show(View.Account), Kind.Account(OnAccount.Delete(OnDeleting.Open))))
        SettingsPage.LookAndFeel, SettingsPage.Notifications, SettingsPage.Licenses -> emptyList()
    }
    Destination.Computers, is Destination.Parts, Destination.Updates -> listOf(versionsOfAll)
    Destination.AddComputer, Destination.ScanCode -> emptyList()
    is Destination.SearchInChat -> listOf(Needs.OfSearch(page.chat))
    is Destination.FoundInChat -> listOf(Needs.OfChat(page.fonso, page.message), programsOfChat(page.fonso))
    is Destination.WorkTranscript -> listOf(Needs.OfTranscript(page.open))
    is Destination.Document -> listOf(Needs.OfCore(Kind.Open(OpenPage.Document(page.file)), page.notes?.let { Kind.Open(OpenPage.Notes(it)) }))
    is Destination.Step -> listOf(Needs.OfCore(Kind.Open(OpenPage.Step(OpenStep(page.chat, page.call))), again = Kind.Show(View.Step)))
    is Destination.Notes -> listOf(Needs.OfCore(Kind.Open(OpenPage.Notes(page.open))))
}

/** The list of the flows and everything below it are one page of the core, which hears each time what is looked at. */
internal val itsFlows = Needs.OfFeature("flows", Open.Automations(allFlows))

/** The place for a key that a flow waits for. It has the secrets of the core for itself as long as it's open, also when their list lies further below. */
internal fun keyOf(key: FlowKey) = Needs.OfFeature(key, Open.Secrets(OpenSecrets.Service(key.computer, key.provider, key.connection)))

/** It's told how large the person reads, too, so that the first picture is arranged only once. */
internal fun runOf(page: Destination.Run) = Needs.OfFeature(
    page, Open.Run(OpenRun(page.computer, page.run, page.fonso, (Resources.getSystem().configuration.fontScale * 100).roundToInt().toLong())),
)

/** The history of answers, of one Fonso or of all. */
internal fun historyOf(page: Destination.History) = Needs.OfFeature(page, Open.History(OpenHistory(page.fonso)))

/** The list and the package over it are one page of the core, which hears each time what is looked at. */
internal val itsCatalog = Needs.OfFeature("catalog", Open.Catalog(OpenCatalog(wholeCatalog, null, null)))

/** The same for the connections. */
internal val itsConnections = Needs.OfFeature("connections", Open.Connections(ConnectionsAt.List))
internal fun projectOf(page: Destination.Project) = Needs.OfFeature(page, Open.Project(OpenProject(page.computer, page.project)))

/** The two lists of one page, each with a feature of its own. */
internal fun signInsOf(page: Destination.SignIns) = (page.seeks ?: page.provider)?.let { Needs.OfFeature(it, Open.SignIns(it)) } ?: signIns
private val signIns = Needs.OfFeature("sign-ins", Open.SignIns(SignInsAt.List))
internal val secrets = Needs.OfFeature("secrets", Open.Secrets(OpenSecrets.List))

/** A new room begins with nothing in its form. What somebody has filled in comes back through [forms]. */
internal const val NEW_ROOM = "new room"
internal val newRoom = Needs.OfFeature(NEW_ROOM, Open.Members(OpenMembers.NewRoom(Draft(title = null, Joins.InviteOnly, emptyList(), computer = null))))

/** What can be done with a room. It's open for as long as the room is, because its repair stands on the page itself. */
internal fun membersOf(room: RoomId) = Needs.OfFeature("members of ${room.text}", Open.Members(OpenMembers.Room(room)))
internal fun threadOf(page: Destination.Thread) = Needs.OfFeature(page, Open.Threads(page.open))

/** Making a recovery file that a computer asks for, or opening one. */
internal fun recoveryOf(page: Destination.Recovery) = Needs.OfFeature(page, Open.Recovery(page.opens))

internal const val HIRING_PAGE = "hiring"

internal fun hiringOf(page: Destination.Hiring) = Needs.OfFeature(HIRING_PAGE, Open.Hiring(page.opens))
internal val budgetsNeed = Needs.OfFeature(Destination.Budgets, Open.Budgets)
internal val quotasNeed = Needs.OfFeature(Destination.Quotas, Open.Quotas(OpenQuotas(null)))
/** The programs that can be installed on a computer: the sheet about one of them opens on the computer's page. */
internal fun programsOn(page: Destination.Computer) = Needs.OfFeature(page, Open.Programs(OpenPrograms(emptyList(), emptyList(), null)))

/** Restore status lives beside Programs, never in front of its sheet. Opening the list of computers starts no watches. */
internal fun restoreOn(page: Destination.Computer) = Needs.OfFeature(page.key, Open.Restore(OpenRestore(page.key)), isPart = true)

/** The devices that are paired with it are only read, and only listened for, while its page is open. */
internal fun devicesOn(page: Destination.Computer) = Needs.OfFeature(page.key, Open.ComputerDevices(OpenComputerDevices(page.key)), isPart = true)

/**
 * The versions and updates of all computers. The list of the computers, the page of each, the one with its parts and the one with the updates share one
 * page of the core, so that an answer for one of them counts for the others, too. Each says when it's in front: see [AtVersions].
 */
internal val versionsOfAll = Needs.OfFeature("versions of all computers", Open.AllComputers)

internal data class ProgramsOfChat(val fonso: FonsoId)

internal fun programsOfChat(fonso: FonsoId, refused: List<RefusedMessage> = emptyList()) =
    Needs.OfFeature(ProgramsOfChat(fonso), Open.Programs(OpenPrograms(refused, emptyList(), null)), isPart = true)

internal val programsOfSignIns = Needs.OfFeature("programs of sign-ins", Open.Programs(OpenPrograms(emptyList(), emptyList(), null)), isPart = true)

internal const val PROGRAM_SHEET_ABOUT = "program sheet over a page"

/** The feature of programs while its sheet lies over another page or panel. `OpenPrograms.sheet` opens it at once with that sheet. */
internal fun programSheetNeed(program: ProgramPlace) =
    Needs.OfFeature(PROGRAM_SHEET_ABOUT, Open.Programs(OpenPrograms(emptyList(), emptyList(), program.computer to program.program)))
internal fun foldersOf(page: Destination.Folders) = Needs.OfFeature(page, Open.Folders(page.computer))
internal fun reachOf(page: Destination.Reach) = Needs.OfFeature(page, Open.Reach(OpenReach(page.computer, ReachAt.Services)))

/** What all Fonsos know about the person. */
internal fun profileOf(page: Destination.Settings) = Needs.OfFeature(page, Open.Profile(OpenProfile(showsKnown = false)))
internal val PERSONALIZATION = Destination.Settings(SettingsPage.Personalization)

/** The same for the home page, with this Fonso in its middle and this sheet over it. */
internal fun needsAtHome(pane: Pane, fonso: FonsoId?, sheet: Sheet?): List<Needs> = when {
    fonso == null -> listOf(Needs.OfCore(Kind.Show(View.Home)))
    pane == Pane.Details -> listOf(Needs.OfCore(Kind.Show(View.Details(fonso))), shellsOf(fonso))
    else -> buildList {
        add(if (pane == Pane.Chat) Needs.OfChat(fonso) else Needs.OfCore(Kind.Show(View.Fonso(fonso))))
        if (pane == Pane.Chat) add(programsOfChat(fonso))
        if (pane == Pane.Board) add(artifactsOf(fonso))
        if (sheet == Sheet.Creature) addAll(panelOf(fonso))
    }
}

/** The same for the bell: two of its tabs show notices, which are a feature of their own. */
internal fun needsInBell(at: AtNotices?): List<Needs> = listOf(noticesOf(at))

internal fun noticesOf(at: AtNotices?) = Needs.OfFeature(at ?: "notices", Open.Notices(at?.notice?.let(OpenNotices::One) ?: OpenNotices.List))

/** The tab beside the board. Nothing is read for it before somebody looks at it, but the core says whether it's there at all. */
internal fun artifactsOf(fonso: FonsoId) = Needs.OfFeature("artifacts of ${fonso.text}", Open.Artifacts(OpenArtifacts(fonso, isInFront = false)), isPart = true)

/** Where a feature leads after a tap on its page. Null when nobody has built that way yet, and for what isn't a page: a Fonso, a chat, the web. */
internal fun pageOf(place: GoTo): Destination? = when (place) {
    is GoTo.Question -> Destination.Question(place.question, null)
    is GoTo.Approval -> Destination.Approval(place.computer, ApprovalId(place.card))
    is GoTo.Connection -> Destination.Connections(ConnectionsAt.One(OpenConnection(ConnectionKey(place.computer, place.id), Seen(place.seen))))
    is GoTo.Removal -> Destination.Removal(place.computer, place.module, place.id)
    is GoTo.SignIn -> Destination.SignIns(seeks = SignInsAt.Credential(place.computer, place.id))
    is GoTo.Fonso, is GoTo.Chat, is GoTo.Web -> null
}

/** The page for something that a feature wants to have opened now, for example from its row in the bell. Null as long as nobody has built it. */
internal fun pageOf(open: Open): Destination? = when (open) {
    is Open.Automations -> Destination.Flows(open.view)
    is Open.Catalog -> open.openCatalog.`package`?.let(Destination::CatalogPackage) ?: Destination.Catalog
    is Open.Connections -> Destination.Connections(open.connectionsAt)
    is Open.History -> Destination.History(open.openHistory.fonso)
    is Open.Members -> when (val its = open.open) {
        is OpenMembers.NewRoom -> Destination.NewRoom
        is OpenMembers.Room -> Destination.Room(its.room)
    }
    is Open.Threads -> Destination.Thread(open.openThread)
    is Open.Project -> Destination.Project(open.openProject.computer, open.openProject.project)
    is Open.SignIns -> Destination.SignIns(seeks = open.signInsAt as? SignInsAt.Credential, provider = open.signInsAt as? SignInsAt.Provider)
    is Open.Recovery -> Destination.Recovery(open.openRecovery)
    is Open.Secrets -> if (open.openSecrets == OpenSecrets.List) Destination.SignIns(isSecrets = true) else null
    is Open.Hiring -> Destination.Hiring(open.openHiring)
    Open.Budgets -> Destination.Budgets
    is Open.Quotas -> Destination.Quotas
    is Open.Folders -> Destination.Folders(open.computer)
    is Open.Reach -> Destination.Reach(open.openReach.computer)
    is Open.Profile -> PERSONALIZATION
    is Open.Mail -> Destination.Mail(open.openMail.fonso)
    is Open.Run -> open.openRun.let { Destination.Run(it.computer, it.run, it.fonso) }
    else -> null
}
