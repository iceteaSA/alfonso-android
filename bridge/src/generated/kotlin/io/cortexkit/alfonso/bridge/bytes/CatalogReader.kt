// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.catalog.Blocker as BlockerOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Button as ButtonOfCatalog
import io.cortexkit.alfonso.bridge.catalog.ByItself as ByItselfOfCatalog
import io.cortexkit.alfonso.bridge.catalog.CheckTrouble as CheckTroubleOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Chosen as ChosenOfCatalog
import io.cortexkit.alfonso.bridge.catalog.ComputerName as ComputerNameOfCatalog
import io.cortexkit.alfonso.bridge.catalog.FailedCheck as FailedCheckOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Filter as FilterOfCatalog
import io.cortexkit.alfonso.bridge.catalog.GitHub as GitHubOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Kind as KindOfCatalog
import io.cortexkit.alfonso.bridge.catalog.LastChange as LastChangeOfCatalog
import io.cortexkit.alfonso.bridge.catalog.List as ListOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Memory as MemoryOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Module as ModuleOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Newer as NewerOfCatalog
import io.cortexkit.alfonso.bridge.catalog.NoButton as NoButtonOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Note as NoteOfCatalog
import io.cortexkit.alfonso.bridge.catalog.OnComputer as OnComputerOfCatalog
import io.cortexkit.alfonso.bridge.catalog.OneVersion as OneVersionOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Package as PackageOfCatalog
import io.cortexkit.alfonso.bridge.catalog.PackageId as PackageIdOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Platform as PlatformOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Public as PublicOfCatalog
import io.cortexkit.alfonso.bridge.catalog.PublicTrouble as PublicTroubleOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Published as PublishedOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Publisher as PublisherOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Reason as ReasonOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Row as RowOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Seen as SeenOfCatalog
import io.cortexkit.alfonso.bridge.catalog.State as StateOfCatalog
import io.cortexkit.alfonso.bridge.catalog.Switch as SwitchOfCatalog
import io.cortexkit.alfonso.bridge.catalog.SwitchId as SwitchIdOfCatalog
import io.cortexkit.alfonso.bridge.catalog.SwitchStatus as SwitchStatusOfCatalog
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

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CatalogReader(private val all: DownReader) {
    private val inCatalogBlockerModule = FlatInCatalogModule()
    private val inCatalogBlockerWhat = FlatInCatalogTrouble()
    private val inCatalogButtonInstallComputer = FlatInCatalogComputerName()
    private val inCatalogButtonUpdateComputer = FlatInCatalogComputerName()
    private val inCatalogByItselfOn = FlatInCatalogWhichComputer()
    private val inCatalogLastChangeOn = FlatInCatalogWhichComputer()
    private val inCatalogListNotes = FlatInCatalogNote()
    private val inCatalogListPublicIt = FlatInCatalogPublic()
    private val inCatalogListRows = FlatInCatalogRow()
    private val inCatalogListSwitchIt = FlatInCatalogSwitch()
    private val inCatalogNewerAvailableHow = FlatInCatalogUpdateHow()
    private val inCatalogNoteCheckingComputer = FlatInCatalogComputerName()
    private val inCatalogNoteRefusedComputer = FlatInCatalogComputerName()
    private val inCatalogNoteSilentComputer = FlatInCatalogComputerName()
    private val inCatalogNoteUnreadableComputer = FlatInCatalogComputerName()
    private val inCatalogOnComputerCheck = FlatInCatalogUpdateCheck()
    private val inCatalogOnComputerChosen = FlatInCatalogChosen()
    private val inCatalogOnComputerComputer = FlatInCatalogComputerName()
    private val inCatalogOnComputerSeen = FlatInCatalogSeen()
    private val inCatalogOnComputerState = FlatInCatalogState()
    private val inCatalogOnComputerTrouble = FlatInCatalogBlocker()
    private val inCatalogOnComputerVersions = FlatInCatalogOneVersion()
    private val inCatalogOneVersionCameByItself = FlatInCatalogByItself()
    private val inCatalogOneVersionGithub = FlatInCatalogGitHub()
    private val inCatalogOneVersionMemory = FlatInCatalogMemory()
    private val inCatalogOneVersionPublisher = FlatInCatalogPublisher()
    private val inCatalogOneVersionState = FlatInCatalogState()
    private val inCatalogOneVersionTitle = FlatInCatalogTitle()
    private val inCatalogOneVersionUpdate = FlatInCatalogNewer()
    private val inCatalogOneVersionUsers = FlatInCatalogUsers()
    private val inCatalogPackageButton = FlatInCatalogButton()
    private val inCatalogPackageComputers = FlatInCatalogOnComputer()
    private val inCatalogPackagePublicIt = FlatInCatalogPublic()
    private val inCatalogPackagePublished = FlatInCatalogPublished()
    private val inCatalogPackageRow = FlatInCatalogRow()
    private val inCatalogPackageUsers = FlatInCatalogUsers()
    private val inCatalogPublicTrouble = FlatInCatalogPublicTrouble()
    private val inCatalogPublishedMemory = FlatInCatalogMemory()
    private val inCatalogRowId = FlatInCatalogPackageId()
    private val inCatalogRowPublisher = FlatInCatalogPublisher()
    private val inCatalogRowTitle = FlatInCatalogTitle()
    private val inCatalogRowUsed = FlatInCatalogUsed()
    private val inCatalogStateNotReadyWaitsFor = FlatInCatalogModule()
    private val inCatalogSwitchChanged = FlatInCatalogLastChange()
    private val inCatalogSwitchGoesTo = FlatInCatalogComputerName()
    private val inCatalogUpdateCheckFailed = FlatInCatalogFailedCheck()
    private val inCatalogUpdateHowByHandReason = FlatInCatalogReason()
    private val inCatalogUsedByComputers = FlatInCatalogWhichComputer()
    private val inCatalogUsersComputers = FlatInCatalogWhichComputer()
    private val inCatalogUsersFonsos = FlatInCatalogUsedByFonso()
    private val inCatalogUsersProjects = FlatInCatalogUsedInProject()
    private val inCatalogViewTop = FlatInCatalogPackageId()
    private val inCatalogWhichComputerPaired = FlatInCatalogComputerName()

    fun inCatalogList(from: FlatInCatalogList): ListOfCatalog = ListOfCatalog(
        rows = list(from.rowsLength()) { inCatalogRow(from.rows(inCatalogListRows, it)) },
        top = if (from.hasTop()) from.top() else null,
        public = inCatalogPublic(from.publicIt(inCatalogListPublicIt)),
        notes = list(from.notesLength()) { inCatalogNote(from.notes(inCatalogListNotes, it)) },
        switch = from.switchIt(inCatalogListSwitchIt)?.let { inCatalogSwitch(it) },
        isSurelyEmpty = from.isSurelyEmpty(),
        canCountPlugins = from.canCountPlugins(),
    )

    fun inCatalogRow(from: FlatInCatalogRow, last: RowOfCatalog? = null): RowOfCatalog = RowOfCatalog(
        id = inCatalogPackageId(from.id(inCatalogRowId)),
        kind = inCatalogKind(from.kind()),
        category = from.category(),
        toolsFromServer = from.toolsFromServer(),
        picture = from.picture(),
        title = inCatalogTitle(from.title(inCatalogRowTitle)),
        publisher = from.publisher(inCatalogRowPublisher)?.let { inCatalogPublisher(it) },
        summary = from.summary(),
        role = from.role(),
        used = inCatalogUsed(from.used(inCatalogRowUsed), last?.used),
        soleFonsoName = from.soleFonsoName(),
        reads = if (from.hasReads()) from.reads() else null,
        changes = if (from.hasChanges()) from.changes() else null,
        update = from.update(),
    )

    fun inCatalogPackageId(from: FlatInCatalogPackageId): PackageIdOfCatalog = PackageIdOfCatalog(
        kind = from.kind(),
        name = from.name(),
    )

    fun inCatalogKind(number: Int): KindOfCatalog = KindOfCatalog.entries[number]

    fun inCatalogTitle(from: FlatInCatalogTitle): TitleOfCatalog = TitleOfCatalog(
        text = from.text(),
        scope = from.scope(),
    )

    fun inCatalogPublisher(from: FlatInCatalogPublisher): PublisherOfCatalog = PublisherOfCatalog(
        name = from.name(),
        isRepository = from.isRepository(),
        isCertified = from.isCertified(),
    )

    fun inCatalogUsed(from: FlatInCatalogUsed, last: UsedOfCatalog? = null): UsedOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogUsedVariant.NotInstalled -> UsedOfCatalog.NotInstalled
        FlatInCatalogUsedVariant.ByNobody -> UsedOfCatalog.ByNobody
        FlatInCatalogUsedVariant.NotKnown -> UsedOfCatalog.NotKnown
        FlatInCatalogUsedVariant.By -> UsedOfCatalog.By(
            fonsos = from.fonsos(),
            projects = from.projects(),
            computers = if (from.computersSame()) before((last as? UsedOfCatalog.By)).computers else list(from.computersLength()) { inCatalogWhichComputer(from.computers(inCatalogUsedByComputers, it)) },
            isAll = from.isAll(),
        )
        else -> throw BadBytes("UsedOfCatalog $variant")
    }

    fun inCatalogWhichComputer(from: FlatInCatalogWhichComputer): WhichComputerOfCatalog = WhichComputerOfCatalog(
        machine = from.machine(),
        paired = from.paired(inCatalogWhichComputerPaired)?.let { inCatalogComputerName(it) },
    )

    fun inCatalogComputerName(from: FlatInCatalogComputerName): ComputerNameOfCatalog = ComputerNameOfCatalog(
        key = ComputerKey(from.key()),
        name = from.name(),
        mark = from.mark(),
    )

    fun inCatalogPublic(from: FlatInCatalogPublic): PublicOfCatalog = PublicOfCatalog(
        isReading = from.isReading(),
        trouble = from.trouble(inCatalogPublicTrouble)?.let { inCatalogPublicTrouble(it) },
        readAt = if (from.hasReadAt()) from.readAt() else null,
        isPartial = from.isPartial(),
    )

    fun inCatalogPublicTrouble(from: FlatInCatalogPublicTrouble): PublicTroubleOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogPublicTroubleVariant.NoAnswer -> PublicTroubleOfCatalog.NoAnswer
        FlatInCatalogPublicTroubleVariant.Refused -> PublicTroubleOfCatalog.Refused(status = from.status())
        FlatInCatalogPublicTroubleVariant.Unreadable -> PublicTroubleOfCatalog.Unreadable
        FlatInCatalogPublicTroubleVariant.Endless -> PublicTroubleOfCatalog.Endless
        else -> throw BadBytes("PublicTroubleOfCatalog $variant")
    }

    fun inCatalogNote(from: FlatInCatalogNote): NoteOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogNoteVariant.Checking -> NoteOfCatalog.Checking(
            computer = inCatalogComputerName(from.computer(inCatalogNoteCheckingComputer)),
            since = if (from.hasSince()) from.since() else null,
        )
        FlatInCatalogNoteVariant.Silent -> NoteOfCatalog.Silent(
            computer = inCatalogComputerName(from.computer(inCatalogNoteSilentComputer)),
            since = if (from.hasSince()) from.since() else null,
        )
        FlatInCatalogNoteVariant.Refused -> NoteOfCatalog.Refused(
            computer = inCatalogComputerName(from.computer(inCatalogNoteRefusedComputer)),
            since = if (from.hasSince()) from.since() else null,
        )
        FlatInCatalogNoteVariant.Unreadable -> NoteOfCatalog.Unreadable(
            computer = inCatalogComputerName(from.computer(inCatalogNoteUnreadableComputer)),
            count = from.count(),
        )
        else -> throw BadBytes("NoteOfCatalog $variant")
    }

    fun inCatalogSwitch(from: FlatInCatalogSwitch): SwitchOfCatalog = SwitchOfCatalog(
        on = if (from.hasOn()) from.on() else null,
        changed = from.changed(inCatalogSwitchChanged)?.let { inCatalogLastChange(it) },
        status = if (from.hasStatus()) inCatalogSwitchStatus(from.status()) else null,
        tap = if (from.hasTap()) SwitchIdOfCatalog(from.tap()) else null,
        goesTo = from.goesTo(inCatalogSwitchGoesTo)?.let { inCatalogComputerName(it) },
    )

    fun inCatalogLastChange(from: FlatInCatalogLastChange): LastChangeOfCatalog = LastChangeOfCatalog(
        at = from.at(),
        on = inCatalogWhichComputer(from.on(inCatalogLastChangeOn)),
    )

    fun inCatalogSwitchStatus(number: Int): SwitchStatusOfCatalog = SwitchStatusOfCatalog.entries[number]

    fun inCatalogPackage(from: FlatInCatalogPackage, last: PackageOfCatalog? = null): PackageOfCatalog = PackageOfCatalog(
        row = if (from.rowSame()) before(last).row else inCatalogRow(from.row(inCatalogPackageRow), last?.row),
        outside = from.outside(),
        published = from.published(inCatalogPackagePublished)?.let { inCatalogPublished(it, last?.published) },
        public = inCatalogPublic(from.publicIt(inCatalogPackagePublicIt)),
        computers = list(from.computersLength()) { inCatalogOnComputer(from.computers(inCatalogPackageComputers, it)) },
        users = inCatalogUsers(from.users(inCatalogPackageUsers)),
        button = inCatalogButton(from.button(inCatalogPackageButton)),
    )

    fun inCatalogPublished(from: FlatInCatalogPublished, last: PublishedOfCatalog? = null): PublishedOfCatalog = PublishedOfCatalog(
        version = from.version(),
        at = if (from.hasAt()) from.at() else null,
        platforms = if (from.platformsSame()) before(last).platforms else list(from.platformsLength()) { inCatalogPlatform(from.platforms(it)) },
        reads = if (from.hasReads()) from.reads() else null,
        changes = if (from.hasChanges()) from.changes() else null,
        actionsComeLater = from.actionsComeLater(),
        namespace = from.namespace(),
        memory = from.memory(inCatalogPublishedMemory)?.let { inCatalogMemory(it, last?.memory) },
        isNew = from.isNew(),
    )

    fun inCatalogPlatform(number: Int): PlatformOfCatalog = PlatformOfCatalog.entries[number]

    fun inCatalogMemory(from: FlatInCatalogMemory, last: MemoryOfCatalog? = null): MemoryOfCatalog = MemoryOfCatalog(
        role = from.role(),
        serves = if (from.servesSame()) before(last).serves else if (from.servesVector() == null) null else list(from.servesLength()) { from.serves(it) },
        defaultFor = if (from.defaultForSame()) before(last).defaultFor else if (from.defaultForVector() == null) null else list(from.defaultForLength()) { from.defaultFor(it) },
        summary = from.summary(),
    )

    fun inCatalogOnComputer(from: FlatInCatalogOnComputer): OnComputerOfCatalog = OnComputerOfCatalog(
        computer = inCatalogComputerName(from.computer(inCatalogOnComputerComputer)),
        state = inCatalogState(from.state(inCatalogOnComputerState)),
        seen = inCatalogSeen(from.seen(inCatalogOnComputerSeen)),
        chosen = inCatalogChosen(from.chosen(inCatalogOnComputerChosen)),
        versions = list(from.versionsLength()) { inCatalogOneVersion(from.versions(inCatalogOnComputerVersions, it)) },
        trouble = from.trouble(inCatalogOnComputerTrouble)?.let { inCatalogBlocker(it) },
        approve = from.approve(),
        check = from.check(inCatalogOnComputerCheck)?.let { inCatalogUpdateCheck(it) },
    )

    fun inCatalogState(from: FlatInCatalogState): StateOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogStateVariant.Ready -> StateOfCatalog.Ready(isGoing = from.isGoing())
        FlatInCatalogStateVariant.NeedsApproval -> StateOfCatalog.NeedsApproval
        FlatInCatalogStateVariant.NotReady -> StateOfCatalog.NotReady(
            waitsFor = list(from.waitsForLength()) { inCatalogModule(from.waitsFor(inCatalogStateNotReadyWaitsFor, it)) },
        )
        FlatInCatalogStateVariant.NotAvailable -> StateOfCatalog.NotAvailable
        FlatInCatalogStateVariant.NotInstalled -> StateOfCatalog.NotInstalled
        FlatInCatalogStateVariant.Unknown -> StateOfCatalog.Unknown
        FlatInCatalogStateVariant.Offline -> StateOfCatalog.Offline
        else -> throw BadBytes("StateOfCatalog $variant")
    }

    fun inCatalogModule(from: FlatInCatalogModule): ModuleOfCatalog = ModuleOfCatalog(
        id = from.id(),
        name = from.name(),
    )

    fun inCatalogSeen(from: FlatInCatalogSeen): SeenOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogSeenVariant.Now -> SeenOfCatalog.Now
        FlatInCatalogSeenVariant.Earlier -> SeenOfCatalog.Earlier(at = from.at())
        FlatInCatalogSeenVariant.Never -> SeenOfCatalog.Never
        else -> throw BadBytes("SeenOfCatalog $variant")
    }

    fun inCatalogChosen(from: FlatInCatalogChosen): ChosenOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogChosenVariant.Version -> ChosenOfCatalog.Version(version = from.version())
        FlatInCatalogChosenVariant.Nothing -> ChosenOfCatalog.Nothing
        FlatInCatalogChosenVariant.Unknown -> ChosenOfCatalog.Unknown
        else -> throw BadBytes("ChosenOfCatalog $variant")
    }

    fun inCatalogOneVersion(from: FlatInCatalogOneVersion): OneVersionOfCatalog = OneVersionOfCatalog(
        version = from.version(),
        title = from.title(inCatalogOneVersionTitle)?.let { inCatalogTitle(it) },
        publisher = from.publisher(inCatalogOneVersionPublisher)?.let { inCatalogPublisher(it) },
        state = inCatalogState(from.state(inCatalogOneVersionState)),
        isChosen = if (from.hasIsChosen()) from.isChosen() else null,
        isWantedItself = if (from.hasIsWantedItself()) from.isWantedItself() else null,
        neededBy = if (from.neededByVector() == null) null else list(from.neededByLength()) { from.neededBy(it) },
        update = inCatalogNewer(from.update(inCatalogOneVersionUpdate)),
        cameByItself = from.cameByItself(inCatalogOneVersionCameByItself)?.let { inCatalogByItself(it) },
        users = inCatalogUsers(from.users(inCatalogOneVersionUsers)),
        memory = from.memory(inCatalogOneVersionMemory)?.let { inCatalogMemory(it) },
        github = from.github(inCatalogOneVersionGithub)?.let { inCatalogGitHub(it) },
    )

    fun inCatalogNewer(from: FlatInCatalogNewer): NewerOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogNewerVariant.Available -> NewerOfCatalog.Available(
            version = from.version(),
            how = inCatalogUpdateHow(from.how(inCatalogNewerAvailableHow)),
            needsApproval = from.needsApproval(),
        )
        FlatInCatalogNewerVariant.None -> NewerOfCatalog.None
        FlatInCatalogNewerVariant.Unknown -> NewerOfCatalog.Unknown
        else -> throw BadBytes("NewerOfCatalog $variant")
    }

    fun inCatalogUpdateHow(from: FlatInCatalogUpdateHow): UpdateHowOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogUpdateHowVariant.ByItself -> UpdateHowOfCatalog.ByItself
        FlatInCatalogUpdateHowVariant.ByHand -> UpdateHowOfCatalog.ByHand(reason = inCatalogReason(from.reason(inCatalogUpdateHowByHandReason)))
        FlatInCatalogUpdateHowVariant.NotSaid -> UpdateHowOfCatalog.NotSaid
        else -> throw BadBytes("UpdateHowOfCatalog $variant")
    }

    fun inCatalogReason(from: FlatInCatalogReason): ReasonOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogReasonVariant.Major -> ReasonOfCatalog.Major
        FlatInCatalogReasonVariant.TooNew -> ReasonOfCatalog.TooNew(at = if (from.hasAt()) from.at() else null)
        FlatInCatalogReasonVariant.Publisher -> ReasonOfCatalog.Publisher
        FlatInCatalogReasonVariant.Access -> ReasonOfCatalog.Access
        FlatInCatalogReasonVariant.Choices -> ReasonOfCatalog.Choices
        FlatInCatalogReasonVariant.Connection -> ReasonOfCatalog.Connection
        FlatInCatalogReasonVariant.Removes -> ReasonOfCatalog.Removes
        FlatInCatalogReasonVariant.Tried -> ReasonOfCatalog.Tried
        FlatInCatalogReasonVariant.ReviewIncomplete -> ReasonOfCatalog.ReviewIncomplete
        FlatInCatalogReasonVariant.Other -> ReasonOfCatalog.Other
        else -> throw BadBytes("ReasonOfCatalog $variant")
    }

    fun inCatalogByItself(from: FlatInCatalogByItself): ByItselfOfCatalog = ByItselfOfCatalog(
        at = from.at(),
        on = inCatalogWhichComputer(from.on(inCatalogByItselfOn)),
    )

    fun inCatalogUsers(from: FlatInCatalogUsers): UsersOfCatalog = UsersOfCatalog(
        fonsos = list(from.fonsosLength()) { inCatalogUsedByFonso(from.fonsos(inCatalogUsersFonsos, it)) },
        projects = list(from.projectsLength()) { inCatalogUsedInProject(from.projects(inCatalogUsersProjects, it)) },
        computers = list(from.computersLength()) { inCatalogWhichComputer(from.computers(inCatalogUsersComputers, it)) },
        isAll = from.isAll(),
    )

    fun inCatalogUsedByFonso(from: FlatInCatalogUsedByFonso): UsedByFonsoOfCatalog = UsedByFonsoOfCatalog(
        id = FonsoId(from.id()),
        name = from.name(),
    )

    fun inCatalogUsedInProject(from: FlatInCatalogUsedInProject): UsedInProjectOfCatalog = UsedInProjectOfCatalog(
        id = from.id(),
        name = from.name(),
    )

    fun inCatalogGitHub(from: FlatInCatalogGitHub): GitHubOfCatalog = GitHubOfCatalog(
        repository = from.repository(),
        skill = from.skill(),
        digest = from.digest(),
    )

    fun inCatalogBlocker(from: FlatInCatalogBlocker): BlockerOfCatalog = BlockerOfCatalog(
        what = inCatalogTrouble(from.what(inCatalogBlockerWhat)),
        module = from.module(inCatalogBlockerModule)?.let { inCatalogModule(it) },
    )

    fun inCatalogTrouble(from: FlatInCatalogTrouble): TroubleOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogTroubleVariant.ServiceSilent -> TroubleOfCatalog.ServiceSilent
        FlatInCatalogTroubleVariant.ServiceRefused -> TroubleOfCatalog.ServiceRefused
        FlatInCatalogTroubleVariant.ServiceUnclear -> TroubleOfCatalog.ServiceUnclear
        FlatInCatalogTroubleVariant.RegistrySilent -> TroubleOfCatalog.RegistrySilent
        FlatInCatalogTroubleVariant.PublisherNotApproved -> TroubleOfCatalog.PublisherNotApproved
        FlatInCatalogTroubleVariant.ChosenAnew -> TroubleOfCatalog.ChosenAnew
        FlatInCatalogTroubleVariant.Other -> TroubleOfCatalog.Other(word = from.word())
        else -> throw BadBytes("TroubleOfCatalog $variant")
    }

    fun inCatalogUpdateCheck(from: FlatInCatalogUpdateCheck): UpdateCheckOfCatalog = UpdateCheckOfCatalog(
        at = from.at(),
        complete = from.complete(),
        failed = list(from.failedLength()) { inCatalogFailedCheck(from.failed(inCatalogUpdateCheckFailed, it)) },
    )

    fun inCatalogFailedCheck(from: FlatInCatalogFailedCheck): FailedCheckOfCatalog = FailedCheckOfCatalog(
        why = inCatalogCheckTrouble(from.why()),
        whom = from.whom(),
    )

    fun inCatalogCheckTrouble(number: Int): CheckTroubleOfCatalog = CheckTroubleOfCatalog.entries[number]

    fun inCatalogButton(from: FlatInCatalogButton): ButtonOfCatalog = when (val variant = from.variant()) {
        FlatInCatalogButtonVariant.Install -> ButtonOfCatalog.Install(
            computer = inCatalogComputerName(from.computer(inCatalogButtonInstallComputer)),
            version = from.version(),
        )
        FlatInCatalogButtonVariant.Update -> ButtonOfCatalog.Update(
            computer = inCatalogComputerName(from.computer(inCatalogButtonUpdateComputer)),
            from = from.from(),
            to = from.to(),
        )
        FlatInCatalogButtonVariant.None -> ButtonOfCatalog.None(why = inCatalogNoButton(from.why()))
        else -> throw BadBytes("ButtonOfCatalog $variant")
    }

    fun inCatalogNoButton(number: Int): NoButtonOfCatalog = NoButtonOfCatalog.entries[number]

    fun inCatalogView(from: FlatInCatalogView): ViewOfCatalog = ViewOfCatalog(
        filter = inCatalogFilter(from.filter()),
        search = from.search(),
        top = from.top(inCatalogViewTop)?.let { inCatalogPackageId(it) },
    )

    fun inCatalogFilter(number: Int): FilterOfCatalog = FilterOfCatalog.entries[number]
}
