// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.catalog.Blocker as BlockerOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Button as ButtonOfCatalog
import io.cortexkit.alfonso.bridge.catalog.ByItself as ByItselfOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Chosen as ChosenOfCatalog
import io.cortexkit.alfonso.bridge.catalog.ComputerName as ComputerNameOfCatalog
import io.cortexkit.alfonso.bridge.catalog.FailedCheck as FailedCheckOfCatalog
import io.cortexkit.alfonso.bridge.catalog.GitHub as GitHubOfCatalog
import io.cortexkit.alfonso.bridge.catalog.LastChange as LastChangeOfCatalog
import io.cortexkit.alfonso.bridge.catalog.List as ListOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Memory as MemoryOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Module as ModuleOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Newer as NewerOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Note as NoteOfCatalog
import io.cortexkit.alfonso.bridge.catalog.OnComputer as OnComputerOfCatalog
import io.cortexkit.alfonso.bridge.catalog.OneVersion as OneVersionOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Package as PackageOfCatalog
import io.cortexkit.alfonso.bridge.catalog.PackageId as PackageIdOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Public as PublicOfCatalog
import io.cortexkit.alfonso.bridge.catalog.PublicTrouble as PublicTroubleOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Published as PublishedOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Publisher as PublisherOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Reason as ReasonOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Row as RowOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Seen as SeenOfCatalog
import io.cortexkit.alfonso.bridge.catalog.State as StateOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Switch as SwitchOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Title as TitleOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Trouble as TroubleOfCatalog
import io.cortexkit.alfonso.bridge.catalog.UpdateCheck as UpdateCheckOfCatalog
import io.cortexkit.alfonso.bridge.catalog.UpdateHow as UpdateHowOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Used as UsedOfCatalog
import io.cortexkit.alfonso.bridge.catalog.UsedByFonso as UsedByFonsoOfCatalog
import io.cortexkit.alfonso.bridge.catalog.UsedInProject as UsedInProjectOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Users as UsersOfCatalog
import io.cortexkit.alfonso.bridge.catalog.View as ViewOfCatalog
import io.cortexkit.alfonso.bridge.catalog.WhichComputer as WhichComputerOfCatalog
import io.cortexkit.alfonso.bridge.flat.InCatalogBlocker as FlatInCatalogBlocker
import io.cortexkit.alfonso.bridge.flat.InCatalogButton as FlatInCatalogButton
import io.cortexkit.alfonso.bridge.flat.InCatalogButtonVariant as FlatInCatalogButtonVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogByItself as FlatInCatalogByItself
import io.cortexkit.alfonso.bridge.flat.InCatalogChosen as FlatInCatalogChosen
import io.cortexkit.alfonso.bridge.flat.InCatalogChosenVariant as FlatInCatalogChosenVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogComputerName as FlatInCatalogComputerName
import io.cortexkit.alfonso.bridge.flat.InCatalogFailedCheck as FlatInCatalogFailedCheck
import io.cortexkit.alfonso.bridge.flat.InCatalogGitHub as FlatInCatalogGitHub
import io.cortexkit.alfonso.bridge.flat.InCatalogLastChange as FlatInCatalogLastChange
import io.cortexkit.alfonso.bridge.flat.InCatalogList as FlatInCatalogList
import io.cortexkit.alfonso.bridge.flat.InCatalogMemory as FlatInCatalogMemory
import io.cortexkit.alfonso.bridge.flat.InCatalogModule as FlatInCatalogModule
import io.cortexkit.alfonso.bridge.flat.InCatalogNewer as FlatInCatalogNewer
import io.cortexkit.alfonso.bridge.flat.InCatalogNewerVariant as FlatInCatalogNewerVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogNote as FlatInCatalogNote
import io.cortexkit.alfonso.bridge.flat.InCatalogNoteVariant as FlatInCatalogNoteVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogOnComputer as FlatInCatalogOnComputer
import io.cortexkit.alfonso.bridge.flat.InCatalogOneVersion as FlatInCatalogOneVersion
import io.cortexkit.alfonso.bridge.flat.InCatalogPackage as FlatInCatalogPackage
import io.cortexkit.alfonso.bridge.flat.InCatalogPackageId as FlatInCatalogPackageId
import io.cortexkit.alfonso.bridge.flat.InCatalogPublic as FlatInCatalogPublic
import io.cortexkit.alfonso.bridge.flat.InCatalogPublicTrouble as FlatInCatalogPublicTrouble
import io.cortexkit.alfonso.bridge.flat.InCatalogPublicTroubleVariant as FlatInCatalogPublicTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogPublished as FlatInCatalogPublished
import io.cortexkit.alfonso.bridge.flat.InCatalogPublisher as FlatInCatalogPublisher
import io.cortexkit.alfonso.bridge.flat.InCatalogReason as FlatInCatalogReason
import io.cortexkit.alfonso.bridge.flat.InCatalogReasonVariant as FlatInCatalogReasonVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogRow as FlatInCatalogRow
import io.cortexkit.alfonso.bridge.flat.InCatalogSeen as FlatInCatalogSeen
import io.cortexkit.alfonso.bridge.flat.InCatalogSeenVariant as FlatInCatalogSeenVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogState as FlatInCatalogState
import io.cortexkit.alfonso.bridge.flat.InCatalogStateVariant as FlatInCatalogStateVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogSwitch as FlatInCatalogSwitch
import io.cortexkit.alfonso.bridge.flat.InCatalogTitle as FlatInCatalogTitle
import io.cortexkit.alfonso.bridge.flat.InCatalogTrouble as FlatInCatalogTrouble
import io.cortexkit.alfonso.bridge.flat.InCatalogTroubleVariant as FlatInCatalogTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogUpdateCheck as FlatInCatalogUpdateCheck
import io.cortexkit.alfonso.bridge.flat.InCatalogUpdateHow as FlatInCatalogUpdateHow
import io.cortexkit.alfonso.bridge.flat.InCatalogUpdateHowVariant as FlatInCatalogUpdateHowVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogUsed as FlatInCatalogUsed
import io.cortexkit.alfonso.bridge.flat.InCatalogUsedByFonso as FlatInCatalogUsedByFonso
import io.cortexkit.alfonso.bridge.flat.InCatalogUsedInProject as FlatInCatalogUsedInProject
import io.cortexkit.alfonso.bridge.flat.InCatalogUsedVariant as FlatInCatalogUsedVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogUsers as FlatInCatalogUsers
import io.cortexkit.alfonso.bridge.flat.InCatalogView as FlatInCatalogView
import io.cortexkit.alfonso.bridge.flat.InCatalogWhichComputer as FlatInCatalogWhichComputer

/** Each function puts one value into the buffer and returns its place there. */
internal class CatalogDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inCatalogList(from: ListOfCatalog): Int {
        val rows = places(from.rows) { inCatalogRow(it) }
        val publicIt = inCatalogPublic(from.public)
        val notes = places(from.notes) { inCatalogNote(it) }
        val switchIt = from.switch?.let { inCatalogSwitch(it) } ?: 0
        FlatInCatalogList.startInCatalogList(to)
        FlatInCatalogList.addRows(to, rows)
        from.top?.let { present { FlatInCatalogList.addTop(to, it) } }
        FlatInCatalogList.addPublicIt(to, publicIt)
        FlatInCatalogList.addNotes(to, notes)
        FlatInCatalogList.addSwitchIt(to, switchIt)
        FlatInCatalogList.addIsSurelyEmpty(to, from.isSurelyEmpty)
        FlatInCatalogList.addCanCountPlugins(to, from.canCountPlugins)
        return FlatInCatalogList.endInCatalogList(to)
    }

    fun inCatalogRow(from: RowOfCatalog): Int {
        val id = inCatalogPackageId(from.id)
        val category = from.category?.let { text(it) } ?: 0
        val picture = from.picture?.let { text(it) } ?: 0
        val title = inCatalogTitle(from.title)
        val publisher = from.publisher?.let { inCatalogPublisher(it) } ?: 0
        val summary = from.summary?.let { text(it) } ?: 0
        val role = from.role?.let { text(it) } ?: 0
        val used = inCatalogUsed(from.used)
        val soleFonsoName = from.soleFonsoName?.let { text(it) } ?: 0
        FlatInCatalogRow.startInCatalogRow(to)
        FlatInCatalogRow.addId(to, id)
        FlatInCatalogRow.addKind(to, from.kind.ordinal)
        FlatInCatalogRow.addCategory(to, category)
        FlatInCatalogRow.addToolsFromServer(to, from.toolsFromServer)
        FlatInCatalogRow.addPicture(to, picture)
        FlatInCatalogRow.addTitle(to, title)
        FlatInCatalogRow.addPublisher(to, publisher)
        FlatInCatalogRow.addSummary(to, summary)
        FlatInCatalogRow.addRole(to, role)
        FlatInCatalogRow.addUsed(to, used)
        FlatInCatalogRow.addSoleFonsoName(to, soleFonsoName)
        from.reads?.let { present { FlatInCatalogRow.addReads(to, it) } }
        from.changes?.let { present { FlatInCatalogRow.addChanges(to, it) } }
        FlatInCatalogRow.addUpdate(to, from.update)
        return FlatInCatalogRow.endInCatalogRow(to)
    }

    fun inCatalogPackageId(from: PackageIdOfCatalog): Int {
        val kind = text(from.kind)
        val name = text(from.name)
        FlatInCatalogPackageId.startInCatalogPackageId(to)
        FlatInCatalogPackageId.addKind(to, kind)
        FlatInCatalogPackageId.addName(to, name)
        return FlatInCatalogPackageId.endInCatalogPackageId(to)
    }

    fun inCatalogTitle(from: TitleOfCatalog): Int {
        val text = text(from.text)
        val scope = from.scope?.let { text(it) } ?: 0
        FlatInCatalogTitle.startInCatalogTitle(to)
        FlatInCatalogTitle.addText(to, text)
        FlatInCatalogTitle.addScope(to, scope)
        return FlatInCatalogTitle.endInCatalogTitle(to)
    }

    fun inCatalogPublisher(from: PublisherOfCatalog): Int {
        val name = text(from.name)
        FlatInCatalogPublisher.startInCatalogPublisher(to)
        FlatInCatalogPublisher.addName(to, name)
        FlatInCatalogPublisher.addIsRepository(to, from.isRepository)
        FlatInCatalogPublisher.addIsCertified(to, from.isCertified)
        return FlatInCatalogPublisher.endInCatalogPublisher(to)
    }

    fun inCatalogUsed(from: UsedOfCatalog): Int = when (from) {
        UsedOfCatalog.NotInstalled -> {
            FlatInCatalogUsed.startInCatalogUsed(to)
            FlatInCatalogUsed.addVariant(to, FlatInCatalogUsedVariant.NotInstalled)
            FlatInCatalogUsed.endInCatalogUsed(to)
        }
        UsedOfCatalog.ByNobody -> {
            FlatInCatalogUsed.startInCatalogUsed(to)
            FlatInCatalogUsed.addVariant(to, FlatInCatalogUsedVariant.ByNobody)
            FlatInCatalogUsed.endInCatalogUsed(to)
        }
        UsedOfCatalog.NotKnown -> {
            FlatInCatalogUsed.startInCatalogUsed(to)
            FlatInCatalogUsed.addVariant(to, FlatInCatalogUsedVariant.NotKnown)
            FlatInCatalogUsed.endInCatalogUsed(to)
        }
        is UsedOfCatalog.By -> {
            val computers = places(from.computers) { inCatalogWhichComputer(it) }
            FlatInCatalogUsed.startInCatalogUsed(to)
            FlatInCatalogUsed.addVariant(to, FlatInCatalogUsedVariant.By)
            FlatInCatalogUsed.addFonsos(to, from.fonsos)
            FlatInCatalogUsed.addProjects(to, from.projects)
            FlatInCatalogUsed.addComputers(to, computers)
            FlatInCatalogUsed.addIsAll(to, from.isAll)
            FlatInCatalogUsed.endInCatalogUsed(to)
        }
    }

    fun inCatalogWhichComputer(from: WhichComputerOfCatalog): Int {
        val machine = text(from.machine)
        val paired = from.paired?.let { inCatalogComputerName(it) } ?: 0
        FlatInCatalogWhichComputer.startInCatalogWhichComputer(to)
        FlatInCatalogWhichComputer.addMachine(to, machine)
        FlatInCatalogWhichComputer.addPaired(to, paired)
        return FlatInCatalogWhichComputer.endInCatalogWhichComputer(to)
    }

    fun inCatalogComputerName(from: ComputerNameOfCatalog): Int {
        val key = text(from.key.text)
        val name = text(from.name)
        val mark = from.mark?.let { text(it) } ?: 0
        FlatInCatalogComputerName.startInCatalogComputerName(to)
        FlatInCatalogComputerName.addKey(to, key)
        FlatInCatalogComputerName.addName(to, name)
        FlatInCatalogComputerName.addMark(to, mark)
        return FlatInCatalogComputerName.endInCatalogComputerName(to)
    }

    fun inCatalogPublic(from: PublicOfCatalog): Int {
        val trouble = from.trouble?.let { inCatalogPublicTrouble(it) } ?: 0
        FlatInCatalogPublic.startInCatalogPublic(to)
        FlatInCatalogPublic.addIsReading(to, from.isReading)
        FlatInCatalogPublic.addTrouble(to, trouble)
        from.readAt?.let { present { FlatInCatalogPublic.addReadAt(to, it) } }
        FlatInCatalogPublic.addIsPartial(to, from.isPartial)
        return FlatInCatalogPublic.endInCatalogPublic(to)
    }

    fun inCatalogPublicTrouble(from: PublicTroubleOfCatalog): Int = when (from) {
        PublicTroubleOfCatalog.NoAnswer -> {
            FlatInCatalogPublicTrouble.startInCatalogPublicTrouble(to)
            FlatInCatalogPublicTrouble.addVariant(to, FlatInCatalogPublicTroubleVariant.NoAnswer)
            FlatInCatalogPublicTrouble.endInCatalogPublicTrouble(to)
        }
        is PublicTroubleOfCatalog.Refused -> {
            FlatInCatalogPublicTrouble.startInCatalogPublicTrouble(to)
            FlatInCatalogPublicTrouble.addVariant(to, FlatInCatalogPublicTroubleVariant.Refused)
            FlatInCatalogPublicTrouble.addStatus(to, from.status)
            FlatInCatalogPublicTrouble.endInCatalogPublicTrouble(to)
        }
        PublicTroubleOfCatalog.Unreadable -> {
            FlatInCatalogPublicTrouble.startInCatalogPublicTrouble(to)
            FlatInCatalogPublicTrouble.addVariant(to, FlatInCatalogPublicTroubleVariant.Unreadable)
            FlatInCatalogPublicTrouble.endInCatalogPublicTrouble(to)
        }
        PublicTroubleOfCatalog.Endless -> {
            FlatInCatalogPublicTrouble.startInCatalogPublicTrouble(to)
            FlatInCatalogPublicTrouble.addVariant(to, FlatInCatalogPublicTroubleVariant.Endless)
            FlatInCatalogPublicTrouble.endInCatalogPublicTrouble(to)
        }
    }

    fun inCatalogNote(from: NoteOfCatalog): Int = when (from) {
        is NoteOfCatalog.Checking -> {
            val computer = inCatalogComputerName(from.computer)
            FlatInCatalogNote.startInCatalogNote(to)
            FlatInCatalogNote.addVariant(to, FlatInCatalogNoteVariant.Checking)
            FlatInCatalogNote.addComputer(to, computer)
            from.since?.let { present { FlatInCatalogNote.addSince(to, it) } }
            FlatInCatalogNote.endInCatalogNote(to)
        }
        is NoteOfCatalog.Silent -> {
            val computer = inCatalogComputerName(from.computer)
            FlatInCatalogNote.startInCatalogNote(to)
            FlatInCatalogNote.addVariant(to, FlatInCatalogNoteVariant.Silent)
            FlatInCatalogNote.addComputer(to, computer)
            from.since?.let { present { FlatInCatalogNote.addSince(to, it) } }
            FlatInCatalogNote.endInCatalogNote(to)
        }
        is NoteOfCatalog.Refused -> {
            val computer = inCatalogComputerName(from.computer)
            FlatInCatalogNote.startInCatalogNote(to)
            FlatInCatalogNote.addVariant(to, FlatInCatalogNoteVariant.Refused)
            FlatInCatalogNote.addComputer(to, computer)
            from.since?.let { present { FlatInCatalogNote.addSince(to, it) } }
            FlatInCatalogNote.endInCatalogNote(to)
        }
        is NoteOfCatalog.Unreadable -> {
            val computer = inCatalogComputerName(from.computer)
            FlatInCatalogNote.startInCatalogNote(to)
            FlatInCatalogNote.addVariant(to, FlatInCatalogNoteVariant.Unreadable)
            FlatInCatalogNote.addComputer(to, computer)
            FlatInCatalogNote.addCount(to, from.count)
            FlatInCatalogNote.endInCatalogNote(to)
        }
    }

    fun inCatalogSwitch(from: SwitchOfCatalog): Int {
        val changed = from.changed?.let { inCatalogLastChange(it) } ?: 0
        val goesTo = from.goesTo?.let { inCatalogComputerName(it) } ?: 0
        FlatInCatalogSwitch.startInCatalogSwitch(to)
        from.on?.let { present { FlatInCatalogSwitch.addOn(to, it) } }
        FlatInCatalogSwitch.addChanged(to, changed)
        from.status?.let { present { FlatInCatalogSwitch.addStatus(to, it.ordinal) } }
        from.tap?.let { present { FlatInCatalogSwitch.addTap(to, it.number) } }
        FlatInCatalogSwitch.addGoesTo(to, goesTo)
        return FlatInCatalogSwitch.endInCatalogSwitch(to)
    }

    fun inCatalogLastChange(from: LastChangeOfCatalog): Int {
        val on = inCatalogWhichComputer(from.on)
        FlatInCatalogLastChange.startInCatalogLastChange(to)
        FlatInCatalogLastChange.addAt(to, from.at)
        FlatInCatalogLastChange.addOn(to, on)
        return FlatInCatalogLastChange.endInCatalogLastChange(to)
    }

    fun inCatalogPackage(from: PackageOfCatalog): Int {
        val row = inCatalogRow(from.row)
        val outside = from.outside?.let { text(it) } ?: 0
        val published = from.published?.let { inCatalogPublished(it) } ?: 0
        val publicIt = inCatalogPublic(from.public)
        val computers = places(from.computers) { inCatalogOnComputer(it) }
        val users = inCatalogUsers(from.users)
        val button = inCatalogButton(from.button)
        FlatInCatalogPackage.startInCatalogPackage(to)
        FlatInCatalogPackage.addRow(to, row)
        FlatInCatalogPackage.addOutside(to, outside)
        FlatInCatalogPackage.addPublished(to, published)
        FlatInCatalogPackage.addPublicIt(to, publicIt)
        FlatInCatalogPackage.addComputers(to, computers)
        FlatInCatalogPackage.addUsers(to, users)
        FlatInCatalogPackage.addButton(to, button)
        return FlatInCatalogPackage.endInCatalogPackage(to)
    }

    fun inCatalogPublished(from: PublishedOfCatalog): Int {
        val version = text(from.version)
        val platforms = ordinals(from.platforms) { it.ordinal }
        val namespace = from.namespace?.let { text(it) } ?: 0
        val memory = from.memory?.let { inCatalogMemory(it) } ?: 0
        FlatInCatalogPublished.startInCatalogPublished(to)
        FlatInCatalogPublished.addVersion(to, version)
        from.at?.let { present { FlatInCatalogPublished.addAt(to, it) } }
        FlatInCatalogPublished.addPlatforms(to, platforms)
        from.reads?.let { present { FlatInCatalogPublished.addReads(to, it) } }
        from.changes?.let { present { FlatInCatalogPublished.addChanges(to, it) } }
        FlatInCatalogPublished.addActionsComeLater(to, from.actionsComeLater)
        FlatInCatalogPublished.addNamespace(to, namespace)
        FlatInCatalogPublished.addMemory(to, memory)
        FlatInCatalogPublished.addIsNew(to, from.isNew)
        return FlatInCatalogPublished.endInCatalogPublished(to)
    }

    fun inCatalogMemory(from: MemoryOfCatalog): Int {
        val role = from.role?.let { text(it) } ?: 0
        val serves = from.serves?.let { places(it, evenIfEmpty = true) { text(it) } } ?: 0
        val defaultFor = from.defaultFor?.let { places(it, evenIfEmpty = true) { text(it) } } ?: 0
        val summary = from.summary?.let { text(it) } ?: 0
        FlatInCatalogMemory.startInCatalogMemory(to)
        FlatInCatalogMemory.addRole(to, role)
        FlatInCatalogMemory.addServes(to, serves)
        FlatInCatalogMemory.addDefaultFor(to, defaultFor)
        FlatInCatalogMemory.addSummary(to, summary)
        return FlatInCatalogMemory.endInCatalogMemory(to)
    }

    fun inCatalogOnComputer(from: OnComputerOfCatalog): Int {
        val computer = inCatalogComputerName(from.computer)
        val state = inCatalogState(from.state)
        val seen = inCatalogSeen(from.seen)
        val chosen = inCatalogChosen(from.chosen)
        val versions = places(from.versions) { inCatalogOneVersion(it) }
        val trouble = from.trouble?.let { inCatalogBlocker(it) } ?: 0
        val approve = from.approve?.let { text(it) } ?: 0
        val check = from.check?.let { inCatalogUpdateCheck(it) } ?: 0
        FlatInCatalogOnComputer.startInCatalogOnComputer(to)
        FlatInCatalogOnComputer.addComputer(to, computer)
        FlatInCatalogOnComputer.addState(to, state)
        FlatInCatalogOnComputer.addSeen(to, seen)
        FlatInCatalogOnComputer.addChosen(to, chosen)
        FlatInCatalogOnComputer.addVersions(to, versions)
        FlatInCatalogOnComputer.addTrouble(to, trouble)
        FlatInCatalogOnComputer.addApprove(to, approve)
        FlatInCatalogOnComputer.addCheck(to, check)
        return FlatInCatalogOnComputer.endInCatalogOnComputer(to)
    }

    fun inCatalogState(from: StateOfCatalog): Int = when (from) {
        is StateOfCatalog.Ready -> {
            FlatInCatalogState.startInCatalogState(to)
            FlatInCatalogState.addVariant(to, FlatInCatalogStateVariant.Ready)
            FlatInCatalogState.addIsGoing(to, from.isGoing)
            FlatInCatalogState.endInCatalogState(to)
        }
        StateOfCatalog.NeedsApproval -> {
            FlatInCatalogState.startInCatalogState(to)
            FlatInCatalogState.addVariant(to, FlatInCatalogStateVariant.NeedsApproval)
            FlatInCatalogState.endInCatalogState(to)
        }
        is StateOfCatalog.NotReady -> {
            val waitsFor = places(from.waitsFor) { inCatalogModule(it) }
            FlatInCatalogState.startInCatalogState(to)
            FlatInCatalogState.addVariant(to, FlatInCatalogStateVariant.NotReady)
            FlatInCatalogState.addWaitsFor(to, waitsFor)
            FlatInCatalogState.endInCatalogState(to)
        }
        StateOfCatalog.NotAvailable -> {
            FlatInCatalogState.startInCatalogState(to)
            FlatInCatalogState.addVariant(to, FlatInCatalogStateVariant.NotAvailable)
            FlatInCatalogState.endInCatalogState(to)
        }
        StateOfCatalog.NotInstalled -> {
            FlatInCatalogState.startInCatalogState(to)
            FlatInCatalogState.addVariant(to, FlatInCatalogStateVariant.NotInstalled)
            FlatInCatalogState.endInCatalogState(to)
        }
        StateOfCatalog.Unknown -> {
            FlatInCatalogState.startInCatalogState(to)
            FlatInCatalogState.addVariant(to, FlatInCatalogStateVariant.Unknown)
            FlatInCatalogState.endInCatalogState(to)
        }
        StateOfCatalog.Offline -> {
            FlatInCatalogState.startInCatalogState(to)
            FlatInCatalogState.addVariant(to, FlatInCatalogStateVariant.Offline)
            FlatInCatalogState.endInCatalogState(to)
        }
    }

    fun inCatalogModule(from: ModuleOfCatalog): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        FlatInCatalogModule.startInCatalogModule(to)
        FlatInCatalogModule.addId(to, id)
        FlatInCatalogModule.addName(to, name)
        return FlatInCatalogModule.endInCatalogModule(to)
    }

    fun inCatalogSeen(from: SeenOfCatalog): Int = when (from) {
        SeenOfCatalog.Now -> {
            FlatInCatalogSeen.startInCatalogSeen(to)
            FlatInCatalogSeen.addVariant(to, FlatInCatalogSeenVariant.Now)
            FlatInCatalogSeen.endInCatalogSeen(to)
        }
        is SeenOfCatalog.Earlier -> {
            FlatInCatalogSeen.startInCatalogSeen(to)
            FlatInCatalogSeen.addVariant(to, FlatInCatalogSeenVariant.Earlier)
            FlatInCatalogSeen.addAt(to, from.at)
            FlatInCatalogSeen.endInCatalogSeen(to)
        }
        SeenOfCatalog.Never -> {
            FlatInCatalogSeen.startInCatalogSeen(to)
            FlatInCatalogSeen.addVariant(to, FlatInCatalogSeenVariant.Never)
            FlatInCatalogSeen.endInCatalogSeen(to)
        }
    }

    fun inCatalogChosen(from: ChosenOfCatalog): Int = when (from) {
        is ChosenOfCatalog.Version -> {
            val version = text(from.version)
            FlatInCatalogChosen.startInCatalogChosen(to)
            FlatInCatalogChosen.addVariant(to, FlatInCatalogChosenVariant.Version)
            FlatInCatalogChosen.addVersion(to, version)
            FlatInCatalogChosen.endInCatalogChosen(to)
        }
        ChosenOfCatalog.Nothing -> {
            FlatInCatalogChosen.startInCatalogChosen(to)
            FlatInCatalogChosen.addVariant(to, FlatInCatalogChosenVariant.Nothing)
            FlatInCatalogChosen.endInCatalogChosen(to)
        }
        ChosenOfCatalog.Unknown -> {
            FlatInCatalogChosen.startInCatalogChosen(to)
            FlatInCatalogChosen.addVariant(to, FlatInCatalogChosenVariant.Unknown)
            FlatInCatalogChosen.endInCatalogChosen(to)
        }
    }

    fun inCatalogOneVersion(from: OneVersionOfCatalog): Int {
        val version = text(from.version)
        val title = from.title?.let { inCatalogTitle(it) } ?: 0
        val publisher = from.publisher?.let { inCatalogPublisher(it) } ?: 0
        val state = inCatalogState(from.state)
        val neededBy = from.neededBy?.let { places(it, evenIfEmpty = true) { text(it) } } ?: 0
        val update = inCatalogNewer(from.update)
        val cameByItself = from.cameByItself?.let { inCatalogByItself(it) } ?: 0
        val users = inCatalogUsers(from.users)
        val memory = from.memory?.let { inCatalogMemory(it) } ?: 0
        val github = from.github?.let { inCatalogGitHub(it) } ?: 0
        FlatInCatalogOneVersion.startInCatalogOneVersion(to)
        FlatInCatalogOneVersion.addVersion(to, version)
        FlatInCatalogOneVersion.addTitle(to, title)
        FlatInCatalogOneVersion.addPublisher(to, publisher)
        FlatInCatalogOneVersion.addState(to, state)
        from.isChosen?.let { present { FlatInCatalogOneVersion.addIsChosen(to, it) } }
        from.isWantedItself?.let { present { FlatInCatalogOneVersion.addIsWantedItself(to, it) } }
        FlatInCatalogOneVersion.addNeededBy(to, neededBy)
        FlatInCatalogOneVersion.addUpdate(to, update)
        FlatInCatalogOneVersion.addCameByItself(to, cameByItself)
        FlatInCatalogOneVersion.addUsers(to, users)
        FlatInCatalogOneVersion.addMemory(to, memory)
        FlatInCatalogOneVersion.addGithub(to, github)
        return FlatInCatalogOneVersion.endInCatalogOneVersion(to)
    }

    fun inCatalogNewer(from: NewerOfCatalog): Int = when (from) {
        is NewerOfCatalog.Available -> {
            val version = text(from.version)
            val how = inCatalogUpdateHow(from.how)
            FlatInCatalogNewer.startInCatalogNewer(to)
            FlatInCatalogNewer.addVariant(to, FlatInCatalogNewerVariant.Available)
            FlatInCatalogNewer.addVersion(to, version)
            FlatInCatalogNewer.addHow(to, how)
            FlatInCatalogNewer.addNeedsApproval(to, from.needsApproval)
            FlatInCatalogNewer.endInCatalogNewer(to)
        }
        NewerOfCatalog.None -> {
            FlatInCatalogNewer.startInCatalogNewer(to)
            FlatInCatalogNewer.addVariant(to, FlatInCatalogNewerVariant.None)
            FlatInCatalogNewer.endInCatalogNewer(to)
        }
        NewerOfCatalog.Unknown -> {
            FlatInCatalogNewer.startInCatalogNewer(to)
            FlatInCatalogNewer.addVariant(to, FlatInCatalogNewerVariant.Unknown)
            FlatInCatalogNewer.endInCatalogNewer(to)
        }
    }

    fun inCatalogUpdateHow(from: UpdateHowOfCatalog): Int = when (from) {
        UpdateHowOfCatalog.ByItself -> {
            FlatInCatalogUpdateHow.startInCatalogUpdateHow(to)
            FlatInCatalogUpdateHow.addVariant(to, FlatInCatalogUpdateHowVariant.ByItself)
            FlatInCatalogUpdateHow.endInCatalogUpdateHow(to)
        }
        is UpdateHowOfCatalog.ByHand -> {
            val reason = inCatalogReason(from.reason)
            FlatInCatalogUpdateHow.startInCatalogUpdateHow(to)
            FlatInCatalogUpdateHow.addVariant(to, FlatInCatalogUpdateHowVariant.ByHand)
            FlatInCatalogUpdateHow.addReason(to, reason)
            FlatInCatalogUpdateHow.endInCatalogUpdateHow(to)
        }
        UpdateHowOfCatalog.NotSaid -> {
            FlatInCatalogUpdateHow.startInCatalogUpdateHow(to)
            FlatInCatalogUpdateHow.addVariant(to, FlatInCatalogUpdateHowVariant.NotSaid)
            FlatInCatalogUpdateHow.endInCatalogUpdateHow(to)
        }
    }

    fun inCatalogReason(from: ReasonOfCatalog): Int = when (from) {
        ReasonOfCatalog.Major -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.Major)
            FlatInCatalogReason.endInCatalogReason(to)
        }
        is ReasonOfCatalog.TooNew -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.TooNew)
            from.at?.let { present { FlatInCatalogReason.addAt(to, it) } }
            FlatInCatalogReason.endInCatalogReason(to)
        }
        ReasonOfCatalog.Publisher -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.Publisher)
            FlatInCatalogReason.endInCatalogReason(to)
        }
        ReasonOfCatalog.Access -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.Access)
            FlatInCatalogReason.endInCatalogReason(to)
        }
        ReasonOfCatalog.Choices -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.Choices)
            FlatInCatalogReason.endInCatalogReason(to)
        }
        ReasonOfCatalog.Connection -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.Connection)
            FlatInCatalogReason.endInCatalogReason(to)
        }
        ReasonOfCatalog.Removes -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.Removes)
            FlatInCatalogReason.endInCatalogReason(to)
        }
        ReasonOfCatalog.Tried -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.Tried)
            FlatInCatalogReason.endInCatalogReason(to)
        }
        ReasonOfCatalog.ReviewIncomplete -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.ReviewIncomplete)
            FlatInCatalogReason.endInCatalogReason(to)
        }
        ReasonOfCatalog.Other -> {
            FlatInCatalogReason.startInCatalogReason(to)
            FlatInCatalogReason.addVariant(to, FlatInCatalogReasonVariant.Other)
            FlatInCatalogReason.endInCatalogReason(to)
        }
    }

    fun inCatalogByItself(from: ByItselfOfCatalog): Int {
        val on = inCatalogWhichComputer(from.on)
        FlatInCatalogByItself.startInCatalogByItself(to)
        FlatInCatalogByItself.addAt(to, from.at)
        FlatInCatalogByItself.addOn(to, on)
        return FlatInCatalogByItself.endInCatalogByItself(to)
    }

    fun inCatalogUsers(from: UsersOfCatalog): Int {
        val fonsos = places(from.fonsos) { inCatalogUsedByFonso(it) }
        val projects = places(from.projects) { inCatalogUsedInProject(it) }
        val computers = places(from.computers) { inCatalogWhichComputer(it) }
        FlatInCatalogUsers.startInCatalogUsers(to)
        FlatInCatalogUsers.addFonsos(to, fonsos)
        FlatInCatalogUsers.addProjects(to, projects)
        FlatInCatalogUsers.addComputers(to, computers)
        FlatInCatalogUsers.addIsAll(to, from.isAll)
        return FlatInCatalogUsers.endInCatalogUsers(to)
    }

    fun inCatalogUsedByFonso(from: UsedByFonsoOfCatalog): Int {
        val id = text(from.id.text)
        val name = from.name?.let { text(it) } ?: 0
        FlatInCatalogUsedByFonso.startInCatalogUsedByFonso(to)
        FlatInCatalogUsedByFonso.addId(to, id)
        FlatInCatalogUsedByFonso.addName(to, name)
        return FlatInCatalogUsedByFonso.endInCatalogUsedByFonso(to)
    }

    fun inCatalogUsedInProject(from: UsedInProjectOfCatalog): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        FlatInCatalogUsedInProject.startInCatalogUsedInProject(to)
        FlatInCatalogUsedInProject.addId(to, id)
        FlatInCatalogUsedInProject.addName(to, name)
        return FlatInCatalogUsedInProject.endInCatalogUsedInProject(to)
    }

    fun inCatalogGitHub(from: GitHubOfCatalog): Int {
        val repository = text(from.repository)
        val skill = from.skill?.let { text(it) } ?: 0
        val digest = from.digest?.let { text(it) } ?: 0
        FlatInCatalogGitHub.startInCatalogGitHub(to)
        FlatInCatalogGitHub.addRepository(to, repository)
        FlatInCatalogGitHub.addSkill(to, skill)
        FlatInCatalogGitHub.addDigest(to, digest)
        return FlatInCatalogGitHub.endInCatalogGitHub(to)
    }

    fun inCatalogBlocker(from: BlockerOfCatalog): Int {
        val what = inCatalogTrouble(from.what)
        val module = from.module?.let { inCatalogModule(it) } ?: 0
        FlatInCatalogBlocker.startInCatalogBlocker(to)
        FlatInCatalogBlocker.addWhat(to, what)
        FlatInCatalogBlocker.addModule(to, module)
        return FlatInCatalogBlocker.endInCatalogBlocker(to)
    }

    fun inCatalogTrouble(from: TroubleOfCatalog): Int = when (from) {
        TroubleOfCatalog.ServiceSilent -> {
            FlatInCatalogTrouble.startInCatalogTrouble(to)
            FlatInCatalogTrouble.addVariant(to, FlatInCatalogTroubleVariant.ServiceSilent)
            FlatInCatalogTrouble.endInCatalogTrouble(to)
        }
        TroubleOfCatalog.ServiceRefused -> {
            FlatInCatalogTrouble.startInCatalogTrouble(to)
            FlatInCatalogTrouble.addVariant(to, FlatInCatalogTroubleVariant.ServiceRefused)
            FlatInCatalogTrouble.endInCatalogTrouble(to)
        }
        TroubleOfCatalog.ServiceUnclear -> {
            FlatInCatalogTrouble.startInCatalogTrouble(to)
            FlatInCatalogTrouble.addVariant(to, FlatInCatalogTroubleVariant.ServiceUnclear)
            FlatInCatalogTrouble.endInCatalogTrouble(to)
        }
        TroubleOfCatalog.RegistrySilent -> {
            FlatInCatalogTrouble.startInCatalogTrouble(to)
            FlatInCatalogTrouble.addVariant(to, FlatInCatalogTroubleVariant.RegistrySilent)
            FlatInCatalogTrouble.endInCatalogTrouble(to)
        }
        TroubleOfCatalog.PublisherNotApproved -> {
            FlatInCatalogTrouble.startInCatalogTrouble(to)
            FlatInCatalogTrouble.addVariant(to, FlatInCatalogTroubleVariant.PublisherNotApproved)
            FlatInCatalogTrouble.endInCatalogTrouble(to)
        }
        TroubleOfCatalog.ChosenAnew -> {
            FlatInCatalogTrouble.startInCatalogTrouble(to)
            FlatInCatalogTrouble.addVariant(to, FlatInCatalogTroubleVariant.ChosenAnew)
            FlatInCatalogTrouble.endInCatalogTrouble(to)
        }
        is TroubleOfCatalog.Other -> {
            val word = text(from.word)
            FlatInCatalogTrouble.startInCatalogTrouble(to)
            FlatInCatalogTrouble.addVariant(to, FlatInCatalogTroubleVariant.Other)
            FlatInCatalogTrouble.addWord(to, word)
            FlatInCatalogTrouble.endInCatalogTrouble(to)
        }
    }

    fun inCatalogUpdateCheck(from: UpdateCheckOfCatalog): Int {
        val failed = places(from.failed) { inCatalogFailedCheck(it) }
        FlatInCatalogUpdateCheck.startInCatalogUpdateCheck(to)
        FlatInCatalogUpdateCheck.addAt(to, from.at)
        FlatInCatalogUpdateCheck.addComplete(to, from.complete)
        FlatInCatalogUpdateCheck.addFailed(to, failed)
        return FlatInCatalogUpdateCheck.endInCatalogUpdateCheck(to)
    }

    fun inCatalogFailedCheck(from: FailedCheckOfCatalog): Int {
        val whom = from.whom?.let { text(it) } ?: 0
        FlatInCatalogFailedCheck.startInCatalogFailedCheck(to)
        FlatInCatalogFailedCheck.addWhy(to, from.why.ordinal)
        FlatInCatalogFailedCheck.addWhom(to, whom)
        return FlatInCatalogFailedCheck.endInCatalogFailedCheck(to)
    }

    fun inCatalogButton(from: ButtonOfCatalog): Int = when (from) {
        is ButtonOfCatalog.Install -> {
            val computer = inCatalogComputerName(from.computer)
            val version = text(from.version)
            FlatInCatalogButton.startInCatalogButton(to)
            FlatInCatalogButton.addVariant(to, FlatInCatalogButtonVariant.Install)
            FlatInCatalogButton.addComputer(to, computer)
            FlatInCatalogButton.addVersion(to, version)
            FlatInCatalogButton.endInCatalogButton(to)
        }
        is ButtonOfCatalog.Update -> {
            val computer = inCatalogComputerName(from.computer)
            val itsFrom = text(from.from)
            val itsTo = text(from.to)
            FlatInCatalogButton.startInCatalogButton(to)
            FlatInCatalogButton.addVariant(to, FlatInCatalogButtonVariant.Update)
            FlatInCatalogButton.addComputer(to, computer)
            FlatInCatalogButton.addFrom(to, itsFrom)
            FlatInCatalogButton.addTo(to, itsTo)
            FlatInCatalogButton.endInCatalogButton(to)
        }
        is ButtonOfCatalog.None -> {
            FlatInCatalogButton.startInCatalogButton(to)
            FlatInCatalogButton.addVariant(to, FlatInCatalogButtonVariant.None)
            FlatInCatalogButton.addWhy(to, from.why.ordinal)
            FlatInCatalogButton.endInCatalogButton(to)
        }
    }

    fun inCatalogView(from: ViewOfCatalog): Int {
        val search = text(from.search)
        val top = from.top?.let { inCatalogPackageId(it) } ?: 0
        FlatInCatalogView.startInCatalogView(to)
        FlatInCatalogView.addFilter(to, from.filter.ordinal)
        FlatInCatalogView.addSearch(to, search)
        FlatInCatalogView.addTop(to, top)
        return FlatInCatalogView.endInCatalogView(to)
    }
}
