// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.AlertSays
import io.cortexkit.alfonso.bridge.Down
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.alerts.Target as TargetOfAlerts
import io.cortexkit.alfonso.bridge.documents.Stored as StoredOfDocuments
import io.cortexkit.alfonso.bridge.flat.AlertSays as FlatAlertSays
import io.cortexkit.alfonso.bridge.flat.Down as FlatDown
import io.cortexkit.alfonso.bridge.flat.InAlertsTarget as FlatInAlertsTarget
import io.cortexkit.alfonso.bridge.flat.InDocumentsStored as FlatInDocumentsStored
import io.cortexkit.alfonso.bridge.flat.View as FlatView

internal class DownReader() {
    private var cachedAddcomputerpage: AddcomputerpageReader? = null
    internal val addcomputerpage: AddcomputerpageReader
        get() = cachedAddcomputerpage ?: AddcomputerpageReader(this).also { cachedAddcomputerpage = it }
    private var cachedAlerts: AlertsReader? = null
    internal val alerts: AlertsReader
        get() = cachedAlerts ?: AlertsReader(this).also { cachedAlerts = it }
    private var cachedApproval: ApprovalReader? = null
    internal val approval: ApprovalReader
        get() = cachedApproval ?: ApprovalReader(this).also { cachedApproval = it }
    private var cachedApprovalstanding: ApprovalstandingReader? = null
    internal val approvalstanding: ApprovalstandingReader
        get() = cachedApprovalstanding ?: ApprovalstandingReader(this).also { cachedApprovalstanding = it }
    private var cachedApprovalwords: ApprovalwordsReader? = null
    internal val approvalwords: ApprovalwordsReader
        get() = cachedApprovalwords ?: ApprovalwordsReader(this).also { cachedApprovalwords = it }
    private var cachedArtifacts: ArtifactsReader? = null
    internal val artifacts: ArtifactsReader
        get() = cachedArtifacts ?: ArtifactsReader(this).also { cachedArtifacts = it }
    private var cachedAutomations: AutomationsReader? = null
    internal val automations: AutomationsReader
        get() = cachedAutomations ?: AutomationsReader(this).also { cachedAutomations = it }
    private var cachedBoard: BoardReader? = null
    internal val board: BoardReader
        get() = cachedBoard ?: BoardReader(this).also { cachedBoard = it }
    private var cachedBudgets: BudgetsReader? = null
    internal val budgets: BudgetsReader
        get() = cachedBudgets ?: BudgetsReader(this).also { cachedBudgets = it }
    private var cachedBytes: BytesReader? = null
    internal val bytes: BytesReader
        get() = cachedBytes ?: BytesReader(this).also { cachedBytes = it }
    private var cachedCall: CallReader? = null
    internal val call: CallReader
        get() = cachedCall ?: CallReader(this).also { cachedCall = it }
    private var cachedCardwords: CardwordsReader? = null
    internal val cardwords: CardwordsReader
        get() = cachedCardwords ?: CardwordsReader(this).also { cachedCardwords = it }
    private var cachedCatalog: CatalogReader? = null
    internal val catalog: CatalogReader
        get() = cachedCatalog ?: CatalogReader(this).also { cachedCatalog = it }
    private var cachedCauses: CausesReader? = null
    internal val causes: CausesReader
        get() = cachedCauses ?: CausesReader(this).also { cachedCauses = it }
    private var cachedChanges: ChangesReader? = null
    internal val changes: ChangesReader
        get() = cachedChanges ?: ChangesReader(this).also { cachedChanges = it }
    private var cachedChat: ChatReader? = null
    internal val chat: ChatReader
        get() = cachedChat ?: ChatReader(this).also { cachedChat = it }
    private var cachedCommands: CommandsReader? = null
    internal val commands: CommandsReader
        get() = cachedCommands ?: CommandsReader(this).also { cachedCommands = it }
    private var cachedComputers: ComputersReader? = null
    internal val computers: ComputersReader
        get() = cachedComputers ?: ComputersReader(this).also { cachedComputers = it }
    private var cachedConnections: ConnectionsReader? = null
    internal val connections: ConnectionsReader
        get() = cachedConnections ?: ConnectionsReader(this).also { cachedConnections = it }
    private var cachedContext: ContextReader? = null
    internal val context: ContextReader
        get() = cachedContext ?: ContextReader(this).also { cachedContext = it }
    private var cachedCore: CoreReader? = null
    internal val core: CoreReader
        get() = cachedCore ?: CoreReader(this).also { cachedCore = it }
    private var cachedDeletion: DeletionReader? = null
    internal val deletion: DeletionReader
        get() = cachedDeletion ?: DeletionReader(this).also { cachedDeletion = it }
    private var cachedDetails: DetailsReader? = null
    internal val details: DetailsReader
        get() = cachedDetails ?: DetailsReader(this).also { cachedDetails = it }
    private var cachedDevices: DevicesReader? = null
    internal val devices: DevicesReader
        get() = cachedDevices ?: DevicesReader(this).also { cachedDevices = it }
    private var cachedDisplay: DisplayReader? = null
    internal val display: DisplayReader
        get() = cachedDisplay ?: DisplayReader(this).also { cachedDisplay = it }
    private var cachedDocuments: DocumentsReader? = null
    internal val documents: DocumentsReader
        get() = cachedDocuments ?: DocumentsReader(this).also { cachedDocuments = it }
    private var cachedFeature: FeatureReader? = null
    internal val feature: FeatureReader
        get() = cachedFeature ?: FeatureReader(this).also { cachedFeature = it }
    private var cachedFeatures: FeaturesReader? = null
    internal val features: FeaturesReader
        get() = cachedFeatures ?: FeaturesReader(this).also { cachedFeatures = it }
    private var cachedFiles: FilesReader? = null
    internal val files: FilesReader
        get() = cachedFiles ?: FilesReader(this).also { cachedFiles = it }
    private var cachedFolders: FoldersReader? = null
    internal val folders: FoldersReader
        get() = cachedFolders ?: FoldersReader(this).also { cachedFolders = it }
    private var cachedHiring: HiringReader? = null
    internal val hiring: HiringReader
        get() = cachedHiring ?: HiringReader(this).also { cachedHiring = it }
    private var cachedHistory: HistoryReader? = null
    internal val history: HistoryReader
        get() = cachedHistory ?: HistoryReader(this).also { cachedHistory = it }
    private var cachedInstall: InstallReader? = null
    internal val install: InstallReader
        get() = cachedInstall ?: InstallReader(this).also { cachedInstall = it }
    private var cachedJoin: JoinReader? = null
    internal val join: JoinReader
        get() = cachedJoin ?: JoinReader(this).also { cachedJoin = it }
    private var cachedJourney: JourneyReader? = null
    internal val journey: JourneyReader
        get() = cachedJourney ?: JourneyReader(this).also { cachedJourney = it }
    private var cachedKeyedit: KeyeditReader? = null
    internal val keyedit: KeyeditReader
        get() = cachedKeyedit ?: KeyeditReader(this).also { cachedKeyedit = it }
    private var cachedMail: MailReader? = null
    internal val mail: MailReader
        get() = cachedMail ?: MailReader(this).also { cachedMail = it }
    private var cachedMailrules: MailrulesReader? = null
    internal val mailrules: MailrulesReader
        get() = cachedMailrules ?: MailrulesReader(this).also { cachedMailrules = it }
    private var cachedMakeup: MakeupReader? = null
    internal val makeup: MakeupReader
        get() = cachedMakeup ?: MakeupReader(this).also { cachedMakeup = it }
    private var cachedMembers: MembersReader? = null
    internal val members: MembersReader
        get() = cachedMembers ?: MembersReader(this).also { cachedMembers = it }
    private var cachedMerge: MergeReader? = null
    internal val merge: MergeReader
        get() = cachedMerge ?: MergeReader(this).also { cachedMerge = it }
    private var cachedNotes: NotesReader? = null
    internal val notes: NotesReader
        get() = cachedNotes ?: NotesReader(this).also { cachedNotes = it }
    private var cachedNotices: NoticesReader? = null
    internal val notices: NoticesReader
        get() = cachedNotices ?: NoticesReader(this).also { cachedNotices = it }
    private var cachedOutbox: OutboxReader? = null
    internal val outbox: OutboxReader
        get() = cachedOutbox ?: OutboxReader(this).also { cachedOutbox = it }
    private var cachedOutboxwords: OutboxwordsReader? = null
    internal val outboxwords: OutboxwordsReader
        get() = cachedOutboxwords ?: OutboxwordsReader(this).also { cachedOutboxwords = it }
    private var cachedPackagewords: PackagewordsReader? = null
    internal val packagewords: PackagewordsReader
        get() = cachedPackagewords ?: PackagewordsReader(this).also { cachedPackagewords = it }
    private var cachedPanel: PanelReader? = null
    internal val panel: PanelReader
        get() = cachedPanel ?: PanelReader(this).also { cachedPanel = it }
    private var cachedPermissions: PermissionsReader? = null
    internal val permissions: PermissionsReader
        get() = cachedPermissions ?: PermissionsReader(this).also { cachedPermissions = it }
    private var cachedProfile: ProfileReader? = null
    internal val profile: ProfileReader
        get() = cachedProfile ?: ProfileReader(this).also { cachedProfile = it }
    private var cachedPrograms: ProgramsReader? = null
    internal val programs: ProgramsReader
        get() = cachedPrograms ?: ProgramsReader(this).also { cachedPrograms = it }
    private var cachedProject: ProjectReader? = null
    internal val project: ProjectReader
        get() = cachedProject ?: ProjectReader(this).also { cachedProject = it }
    private var cachedQuestion: QuestionReader? = null
    internal val question: QuestionReader
        get() = cachedQuestion ?: QuestionReader(this).also { cachedQuestion = it }
    private var cachedQuotas: QuotasReader? = null
    internal val quotas: QuotasReader
        get() = cachedQuotas ?: QuotasReader(this).also { cachedQuotas = it }
    private var cachedReach: ReachReader? = null
    internal val reach: ReachReader
        get() = cachedReach ?: ReachReader(this).also { cachedReach = it }
    private var cachedRecovery: RecoveryReader? = null
    internal val recovery: RecoveryReader
        get() = cachedRecovery ?: RecoveryReader(this).also { cachedRecovery = it }
    private var cachedRemovecomputer: RemovecomputerReader? = null
    internal val removecomputer: RemovecomputerReader
        get() = cachedRemovecomputer ?: RemovecomputerReader(this).also { cachedRemovecomputer = it }
    private var cachedRooms: RoomsReader? = null
    internal val rooms: RoomsReader
        get() = cachedRooms ?: RoomsReader(this).also { cachedRooms = it }
    private var cachedRun: RunReader? = null
    internal val run: RunReader
        get() = cachedRun ?: RunReader(this).also { cachedRun = it }
    private var cachedSecrets: SecretsReader? = null
    internal val secrets: SecretsReader
        get() = cachedSecrets ?: SecretsReader(this).also { cachedSecrets = it }
    private var cachedSentences: SentencesReader? = null
    internal val sentences: SentencesReader
        get() = cachedSentences ?: SentencesReader(this).also { cachedSentences = it }
    private var cachedSetup: SetupReader? = null
    internal val setup: SetupReader
        get() = cachedSetup ?: SetupReader(this).also { cachedSetup = it }
    private var cachedShells: ShellsReader? = null
    internal val shells: ShellsReader
        get() = cachedShells ?: ShellsReader(this).also { cachedShells = it }
    private var cachedSigned: SignedReader? = null
    internal val signed: SignedReader
        get() = cachedSigned ?: SignedReader(this).also { cachedSigned = it }
    private var cachedSignins: SigninsReader? = null
    internal val signins: SigninsReader
        get() = cachedSignins ?: SigninsReader(this).also { cachedSignins = it }
    private var cachedStd: StdReader? = null
    internal val std: StdReader
        get() = cachedStd ?: StdReader(this).also { cachedStd = it }
    private var cachedStore: StoreReader? = null
    internal val store: StoreReader
        get() = cachedStore ?: StoreReader(this).also { cachedStore = it }
    private var cachedThreads: ThreadsReader? = null
    internal val threads: ThreadsReader
        get() = cachedThreads ?: ThreadsReader(this).also { cachedThreads = it }
    private var cachedTicklist: TicklistReader? = null
    internal val ticklist: TicklistReader
        get() = cachedTicklist ?: TicklistReader(this).also { cachedTicklist = it }
    private var cachedVerify: VerifyReader? = null
    internal val verify: VerifyReader
        get() = cachedVerify ?: VerifyReader(this).also { cachedVerify = it }
    private var cachedViews: ViewsReader? = null
    internal val views: ViewsReader
        get() = cachedViews ?: ViewsReader(this).also { cachedViews = it }
    private var cachedVoice: VoiceReader? = null
    internal val voice: VoiceReader
        get() = cachedVoice ?: VoiceReader(this).also { cachedVoice = it }
    private var cachedWire: WireReader? = null
    internal val wire: WireReader
        get() = cachedWire ?: WireReader(this).also { cachedWire = it }
    private var cachedWords: WordsReader? = null
    internal val words: WordsReader
        get() = cachedWords ?: WordsReader(this).also { cachedWords = it }
    private var cachedWorker: WorkerReader? = null
    internal val worker: WorkerReader
        get() = cachedWorker ?: WorkerReader(this).also { cachedWorker = it }

    fun down(from: FlatDown, last: Down? = null): Down = bytes.down(from, last)
    fun alertSays(from: FlatAlertSays): AlertSays = bytes.alertSays(from)
    fun inAlertsTarget(from: FlatInAlertsTarget): TargetOfAlerts = alerts.inAlertsTarget(from)
    fun view(from: FlatView): View = core.view(from)
    fun inDocumentsStored(from: FlatInDocumentsStored): StoredOfDocuments = documents.inDocumentsStored(from)
}
