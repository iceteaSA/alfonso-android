// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Arrived
import io.cortexkit.alfonso.bridge.Command
import io.cortexkit.alfonso.bridge.Opening
import io.cortexkit.alfonso.bridge.Signal
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.flat.Arrived as FlatArrived
import io.cortexkit.alfonso.bridge.flat.Command as FlatCommand
import io.cortexkit.alfonso.bridge.flat.Opening as FlatOpening
import io.cortexkit.alfonso.bridge.flat.Signal as FlatSignal
import io.cortexkit.alfonso.bridge.flat.View as FlatView

internal class UpReader() {
    private var cachedApproval: ApprovalUpReader? = null
    internal val approval: ApprovalUpReader
        get() = cachedApproval ?: ApprovalUpReader(this).also { cachedApproval = it }
    private var cachedAutomations: AutomationsUpReader? = null
    internal val automations: AutomationsUpReader
        get() = cachedAutomations ?: AutomationsUpReader(this).also { cachedAutomations = it }
    private var cachedBudgets: BudgetsUpReader? = null
    internal val budgets: BudgetsUpReader
        get() = cachedBudgets ?: BudgetsUpReader(this).also { cachedBudgets = it }
    private var cachedBytes: BytesUpReader? = null
    internal val bytes: BytesUpReader
        get() = cachedBytes ?: BytesUpReader(this).also { cachedBytes = it }
    private var cachedCall: CallUpReader? = null
    internal val call: CallUpReader
        get() = cachedCall ?: CallUpReader(this).also { cachedCall = it }
    private var cachedCatalog: CatalogUpReader? = null
    internal val catalog: CatalogUpReader
        get() = cachedCatalog ?: CatalogUpReader(this).also { cachedCatalog = it }
    private var cachedChanges: ChangesUpReader? = null
    internal val changes: ChangesUpReader
        get() = cachedChanges ?: ChangesUpReader(this).also { cachedChanges = it }
    private var cachedChat: ChatUpReader? = null
    internal val chat: ChatUpReader
        get() = cachedChat ?: ChatUpReader(this).also { cachedChat = it }
    private var cachedCommands: CommandsUpReader? = null
    internal val commands: CommandsUpReader
        get() = cachedCommands ?: CommandsUpReader(this).also { cachedCommands = it }
    private var cachedComputers: ComputersUpReader? = null
    internal val computers: ComputersUpReader
        get() = cachedComputers ?: ComputersUpReader(this).also { cachedComputers = it }
    private var cachedConnections: ConnectionsUpReader? = null
    internal val connections: ConnectionsUpReader
        get() = cachedConnections ?: ConnectionsUpReader(this).also { cachedConnections = it }
    private var cachedCore: CoreUpReader? = null
    internal val core: CoreUpReader
        get() = cachedCore ?: CoreUpReader(this).also { cachedCore = it }
    private var cachedDetails: DetailsUpReader? = null
    internal val details: DetailsUpReader
        get() = cachedDetails ?: DetailsUpReader(this).also { cachedDetails = it }
    private var cachedDevices: DevicesUpReader? = null
    internal val devices: DevicesUpReader
        get() = cachedDevices ?: DevicesUpReader(this).also { cachedDevices = it }
    private var cachedDisplay: DisplayUpReader? = null
    internal val display: DisplayUpReader
        get() = cachedDisplay ?: DisplayUpReader(this).also { cachedDisplay = it }
    private var cachedDocuments: DocumentsUpReader? = null
    internal val documents: DocumentsUpReader
        get() = cachedDocuments ?: DocumentsUpReader(this).also { cachedDocuments = it }
    private var cachedFeature: FeatureUpReader? = null
    internal val feature: FeatureUpReader
        get() = cachedFeature ?: FeatureUpReader(this).also { cachedFeature = it }
    private var cachedFeatures: FeaturesUpReader? = null
    internal val features: FeaturesUpReader
        get() = cachedFeatures ?: FeaturesUpReader(this).also { cachedFeatures = it }
    private var cachedFiles: FilesUpReader? = null
    internal val files: FilesUpReader
        get() = cachedFiles ?: FilesUpReader(this).also { cachedFiles = it }
    private var cachedHiring: HiringUpReader? = null
    internal val hiring: HiringUpReader
        get() = cachedHiring ?: HiringUpReader(this).also { cachedHiring = it }
    private var cachedHistory: HistoryUpReader? = null
    internal val history: HistoryUpReader
        get() = cachedHistory ?: HistoryUpReader(this).also { cachedHistory = it }
    private var cachedInstall: InstallUpReader? = null
    internal val install: InstallUpReader
        get() = cachedInstall ?: InstallUpReader(this).also { cachedInstall = it }
    private var cachedJoin: JoinUpReader? = null
    internal val join: JoinUpReader
        get() = cachedJoin ?: JoinUpReader(this).also { cachedJoin = it }
    private var cachedMail: MailUpReader? = null
    internal val mail: MailUpReader
        get() = cachedMail ?: MailUpReader(this).also { cachedMail = it }
    private var cachedMailrules: MailrulesUpReader? = null
    internal val mailrules: MailrulesUpReader
        get() = cachedMailrules ?: MailrulesUpReader(this).also { cachedMailrules = it }
    private var cachedMakeup: MakeupUpReader? = null
    internal val makeup: MakeupUpReader
        get() = cachedMakeup ?: MakeupUpReader(this).also { cachedMakeup = it }
    private var cachedMembers: MembersUpReader? = null
    internal val members: MembersUpReader
        get() = cachedMembers ?: MembersUpReader(this).also { cachedMembers = it }
    private var cachedMerge: MergeUpReader? = null
    internal val merge: MergeUpReader
        get() = cachedMerge ?: MergeUpReader(this).also { cachedMerge = it }
    private var cachedNotes: NotesUpReader? = null
    internal val notes: NotesUpReader
        get() = cachedNotes ?: NotesUpReader(this).also { cachedNotes = it }
    private var cachedNotices: NoticesUpReader? = null
    internal val notices: NoticesUpReader
        get() = cachedNotices ?: NoticesUpReader(this).also { cachedNotices = it }
    private var cachedPanel: PanelUpReader? = null
    internal val panel: PanelUpReader
        get() = cachedPanel ?: PanelUpReader(this).also { cachedPanel = it }
    private var cachedPermissions: PermissionsUpReader? = null
    internal val permissions: PermissionsUpReader
        get() = cachedPermissions ?: PermissionsUpReader(this).also { cachedPermissions = it }
    private var cachedPictures: PicturesUpReader? = null
    internal val pictures: PicturesUpReader
        get() = cachedPictures ?: PicturesUpReader(this).also { cachedPictures = it }
    private var cachedProfile: ProfileUpReader? = null
    internal val profile: ProfileUpReader
        get() = cachedProfile ?: ProfileUpReader(this).also { cachedProfile = it }
    private var cachedPrograms: ProgramsUpReader? = null
    internal val programs: ProgramsUpReader
        get() = cachedPrograms ?: ProgramsUpReader(this).also { cachedPrograms = it }
    private var cachedProject: ProjectUpReader? = null
    internal val project: ProjectUpReader
        get() = cachedProject ?: ProjectUpReader(this).also { cachedProject = it }
    private var cachedQuestion: QuestionUpReader? = null
    internal val question: QuestionUpReader
        get() = cachedQuestion ?: QuestionUpReader(this).also { cachedQuestion = it }
    private var cachedQuotas: QuotasUpReader? = null
    internal val quotas: QuotasUpReader
        get() = cachedQuotas ?: QuotasUpReader(this).also { cachedQuotas = it }
    private var cachedRecovery: RecoveryUpReader? = null
    internal val recovery: RecoveryUpReader
        get() = cachedRecovery ?: RecoveryUpReader(this).also { cachedRecovery = it }
    private var cachedRooms: RoomsUpReader? = null
    internal val rooms: RoomsUpReader
        get() = cachedRooms ?: RoomsUpReader(this).also { cachedRooms = it }
    private var cachedSecrets: SecretsUpReader? = null
    internal val secrets: SecretsUpReader
        get() = cachedSecrets ?: SecretsUpReader(this).also { cachedSecrets = it }
    private var cachedSentences: SentencesUpReader? = null
    internal val sentences: SentencesUpReader
        get() = cachedSentences ?: SentencesUpReader(this).also { cachedSentences = it }
    private var cachedSetup: SetupUpReader? = null
    internal val setup: SetupUpReader
        get() = cachedSetup ?: SetupUpReader(this).also { cachedSetup = it }
    private var cachedShells: ShellsUpReader? = null
    internal val shells: ShellsUpReader
        get() = cachedShells ?: ShellsUpReader(this).also { cachedShells = it }
    private var cachedSigned: SignedUpReader? = null
    internal val signed: SignedUpReader
        get() = cachedSigned ?: SignedUpReader(this).also { cachedSigned = it }
    private var cachedSignins: SigninsUpReader? = null
    internal val signins: SigninsUpReader
        get() = cachedSignins ?: SigninsUpReader(this).also { cachedSignins = it }
    private var cachedStore: StoreUpReader? = null
    internal val store: StoreUpReader
        get() = cachedStore ?: StoreUpReader(this).also { cachedStore = it }
    private var cachedThreads: ThreadsUpReader? = null
    internal val threads: ThreadsUpReader
        get() = cachedThreads ?: ThreadsUpReader(this).also { cachedThreads = it }
    private var cachedVerify: VerifyUpReader? = null
    internal val verify: VerifyUpReader
        get() = cachedVerify ?: VerifyUpReader(this).also { cachedVerify = it }
    private var cachedViews: ViewsUpReader? = null
    internal val views: ViewsUpReader
        get() = cachedViews ?: ViewsUpReader(this).also { cachedViews = it }
    private var cachedWire: WireUpReader? = null
    internal val wire: WireUpReader
        get() = cachedWire ?: WireUpReader(this).also { cachedWire = it }
    private var cachedWords: WordsUpReader? = null
    internal val words: WordsUpReader
        get() = cachedWords ?: WordsUpReader(this).also { cachedWords = it }
    private var cachedWorker: WorkerUpReader? = null
    internal val worker: WorkerUpReader
        get() = cachedWorker ?: WorkerUpReader(this).also { cachedWorker = it }

    fun opening(from: FlatOpening): Opening = bytes.opening(from)
    fun command(from: FlatCommand): Command = core.command(from)
    fun signal(from: FlatSignal): Signal = core.signal(from)
    fun view(from: FlatView): View = core.view(from)
    fun arrived(from: FlatArrived): Arrived = bytes.arrived(from)
}
