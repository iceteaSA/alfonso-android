// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.AlertSays
import io.cortexkit.alfonso.bridge.Down
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.alerts.Target as TargetOfAlerts
import io.cortexkit.alfonso.bridge.documents.Stored as StoredOfDocuments

internal class DownWriter(private val to: FlatBufferBuilder) {
    private var cachedAddcomputerpage: AddcomputerpageDownWriter? = null
    internal val addcomputerpage: AddcomputerpageDownWriter
        get() = cachedAddcomputerpage ?: AddcomputerpageDownWriter(this, to).also { cachedAddcomputerpage = it }
    private var cachedAlerts: AlertsDownWriter? = null
    internal val alerts: AlertsDownWriter
        get() = cachedAlerts ?: AlertsDownWriter(this, to).also { cachedAlerts = it }
    private var cachedApproval: ApprovalDownWriter? = null
    internal val approval: ApprovalDownWriter
        get() = cachedApproval ?: ApprovalDownWriter(this, to).also { cachedApproval = it }
    private var cachedApprovalwords: ApprovalwordsDownWriter? = null
    internal val approvalwords: ApprovalwordsDownWriter
        get() = cachedApprovalwords ?: ApprovalwordsDownWriter(this, to).also { cachedApprovalwords = it }
    private var cachedArtifacts: ArtifactsDownWriter? = null
    internal val artifacts: ArtifactsDownWriter
        get() = cachedArtifacts ?: ArtifactsDownWriter(this, to).also { cachedArtifacts = it }
    private var cachedAutomations: AutomationsDownWriter? = null
    internal val automations: AutomationsDownWriter
        get() = cachedAutomations ?: AutomationsDownWriter(this, to).also { cachedAutomations = it }
    private var cachedBoard: BoardDownWriter? = null
    internal val board: BoardDownWriter
        get() = cachedBoard ?: BoardDownWriter(this, to).also { cachedBoard = it }
    private var cachedBudgets: BudgetsDownWriter? = null
    internal val budgets: BudgetsDownWriter
        get() = cachedBudgets ?: BudgetsDownWriter(this, to).also { cachedBudgets = it }
    private var cachedBytes: BytesDownWriter? = null
    internal val bytes: BytesDownWriter
        get() = cachedBytes ?: BytesDownWriter(this, to).also { cachedBytes = it }
    private var cachedCall: CallDownWriter? = null
    internal val call: CallDownWriter
        get() = cachedCall ?: CallDownWriter(this, to).also { cachedCall = it }
    private var cachedCardwords: CardwordsDownWriter? = null
    internal val cardwords: CardwordsDownWriter
        get() = cachedCardwords ?: CardwordsDownWriter(this, to).also { cachedCardwords = it }
    private var cachedCatalog: CatalogDownWriter? = null
    internal val catalog: CatalogDownWriter
        get() = cachedCatalog ?: CatalogDownWriter(this, to).also { cachedCatalog = it }
    private var cachedCauses: CausesDownWriter? = null
    internal val causes: CausesDownWriter
        get() = cachedCauses ?: CausesDownWriter(this, to).also { cachedCauses = it }
    private var cachedChanges: ChangesDownWriter? = null
    internal val changes: ChangesDownWriter
        get() = cachedChanges ?: ChangesDownWriter(this, to).also { cachedChanges = it }
    private var cachedChat: ChatDownWriter? = null
    internal val chat: ChatDownWriter
        get() = cachedChat ?: ChatDownWriter(this, to).also { cachedChat = it }
    private var cachedCommands: CommandsDownWriter? = null
    internal val commands: CommandsDownWriter
        get() = cachedCommands ?: CommandsDownWriter(this, to).also { cachedCommands = it }
    private var cachedComputers: ComputersDownWriter? = null
    internal val computers: ComputersDownWriter
        get() = cachedComputers ?: ComputersDownWriter(this, to).also { cachedComputers = it }
    private var cachedConnections: ConnectionsDownWriter? = null
    internal val connections: ConnectionsDownWriter
        get() = cachedConnections ?: ConnectionsDownWriter(this, to).also { cachedConnections = it }
    private var cachedContext: ContextDownWriter? = null
    internal val context: ContextDownWriter
        get() = cachedContext ?: ContextDownWriter(this, to).also { cachedContext = it }
    private var cachedCore: CoreDownWriter? = null
    internal val core: CoreDownWriter
        get() = cachedCore ?: CoreDownWriter(this, to).also { cachedCore = it }
    private var cachedDeletion: DeletionDownWriter? = null
    internal val deletion: DeletionDownWriter
        get() = cachedDeletion ?: DeletionDownWriter(this, to).also { cachedDeletion = it }
    private var cachedDetails: DetailsDownWriter? = null
    internal val details: DetailsDownWriter
        get() = cachedDetails ?: DetailsDownWriter(this, to).also { cachedDetails = it }
    private var cachedDevices: DevicesDownWriter? = null
    internal val devices: DevicesDownWriter
        get() = cachedDevices ?: DevicesDownWriter(this, to).also { cachedDevices = it }
    private var cachedDisplay: DisplayDownWriter? = null
    internal val display: DisplayDownWriter
        get() = cachedDisplay ?: DisplayDownWriter(this, to).also { cachedDisplay = it }
    private var cachedDocuments: DocumentsDownWriter? = null
    internal val documents: DocumentsDownWriter
        get() = cachedDocuments ?: DocumentsDownWriter(this, to).also { cachedDocuments = it }
    private var cachedFeature: FeatureDownWriter? = null
    internal val feature: FeatureDownWriter
        get() = cachedFeature ?: FeatureDownWriter(this, to).also { cachedFeature = it }
    private var cachedFeatures: FeaturesDownWriter? = null
    internal val features: FeaturesDownWriter
        get() = cachedFeatures ?: FeaturesDownWriter(this, to).also { cachedFeatures = it }
    private var cachedFiles: FilesDownWriter? = null
    internal val files: FilesDownWriter
        get() = cachedFiles ?: FilesDownWriter(this, to).also { cachedFiles = it }
    private var cachedFolders: FoldersDownWriter? = null
    internal val folders: FoldersDownWriter
        get() = cachedFolders ?: FoldersDownWriter(this, to).also { cachedFolders = it }
    private var cachedHiring: HiringDownWriter? = null
    internal val hiring: HiringDownWriter
        get() = cachedHiring ?: HiringDownWriter(this, to).also { cachedHiring = it }
    private var cachedHistory: HistoryDownWriter? = null
    internal val history: HistoryDownWriter
        get() = cachedHistory ?: HistoryDownWriter(this, to).also { cachedHistory = it }
    private var cachedInstall: InstallDownWriter? = null
    internal val install: InstallDownWriter
        get() = cachedInstall ?: InstallDownWriter(this, to).also { cachedInstall = it }
    private var cachedJoin: JoinDownWriter? = null
    internal val join: JoinDownWriter
        get() = cachedJoin ?: JoinDownWriter(this, to).also { cachedJoin = it }
    private var cachedJourney: JourneyDownWriter? = null
    internal val journey: JourneyDownWriter
        get() = cachedJourney ?: JourneyDownWriter(this, to).also { cachedJourney = it }
    private var cachedKeyedit: KeyeditDownWriter? = null
    internal val keyedit: KeyeditDownWriter
        get() = cachedKeyedit ?: KeyeditDownWriter(this, to).also { cachedKeyedit = it }
    private var cachedMail: MailDownWriter? = null
    internal val mail: MailDownWriter
        get() = cachedMail ?: MailDownWriter(this, to).also { cachedMail = it }
    private var cachedMailrules: MailrulesDownWriter? = null
    internal val mailrules: MailrulesDownWriter
        get() = cachedMailrules ?: MailrulesDownWriter(this, to).also { cachedMailrules = it }
    private var cachedMakeup: MakeupDownWriter? = null
    internal val makeup: MakeupDownWriter
        get() = cachedMakeup ?: MakeupDownWriter(this, to).also { cachedMakeup = it }
    private var cachedMembers: MembersDownWriter? = null
    internal val members: MembersDownWriter
        get() = cachedMembers ?: MembersDownWriter(this, to).also { cachedMembers = it }
    private var cachedMerge: MergeDownWriter? = null
    internal val merge: MergeDownWriter
        get() = cachedMerge ?: MergeDownWriter(this, to).also { cachedMerge = it }
    private var cachedNotes: NotesDownWriter? = null
    internal val notes: NotesDownWriter
        get() = cachedNotes ?: NotesDownWriter(this, to).also { cachedNotes = it }
    private var cachedNotices: NoticesDownWriter? = null
    internal val notices: NoticesDownWriter
        get() = cachedNotices ?: NoticesDownWriter(this, to).also { cachedNotices = it }
    private var cachedOutbox: OutboxDownWriter? = null
    internal val outbox: OutboxDownWriter
        get() = cachedOutbox ?: OutboxDownWriter(this, to).also { cachedOutbox = it }
    private var cachedOutboxwords: OutboxwordsDownWriter? = null
    internal val outboxwords: OutboxwordsDownWriter
        get() = cachedOutboxwords ?: OutboxwordsDownWriter(this, to).also { cachedOutboxwords = it }
    private var cachedPackagewords: PackagewordsDownWriter? = null
    internal val packagewords: PackagewordsDownWriter
        get() = cachedPackagewords ?: PackagewordsDownWriter(this, to).also { cachedPackagewords = it }
    private var cachedPanel: PanelDownWriter? = null
    internal val panel: PanelDownWriter
        get() = cachedPanel ?: PanelDownWriter(this, to).also { cachedPanel = it }
    private var cachedPermissions: PermissionsDownWriter? = null
    internal val permissions: PermissionsDownWriter
        get() = cachedPermissions ?: PermissionsDownWriter(this, to).also { cachedPermissions = it }
    private var cachedProfile: ProfileDownWriter? = null
    internal val profile: ProfileDownWriter
        get() = cachedProfile ?: ProfileDownWriter(this, to).also { cachedProfile = it }
    private var cachedPrograms: ProgramsDownWriter? = null
    internal val programs: ProgramsDownWriter
        get() = cachedPrograms ?: ProgramsDownWriter(this, to).also { cachedPrograms = it }
    private var cachedProject: ProjectDownWriter? = null
    internal val project: ProjectDownWriter
        get() = cachedProject ?: ProjectDownWriter(this, to).also { cachedProject = it }
    private var cachedQuestion: QuestionDownWriter? = null
    internal val question: QuestionDownWriter
        get() = cachedQuestion ?: QuestionDownWriter(this, to).also { cachedQuestion = it }
    private var cachedQuotas: QuotasDownWriter? = null
    internal val quotas: QuotasDownWriter
        get() = cachedQuotas ?: QuotasDownWriter(this, to).also { cachedQuotas = it }
    private var cachedReach: ReachDownWriter? = null
    internal val reach: ReachDownWriter
        get() = cachedReach ?: ReachDownWriter(this, to).also { cachedReach = it }
    private var cachedRecovery: RecoveryDownWriter? = null
    internal val recovery: RecoveryDownWriter
        get() = cachedRecovery ?: RecoveryDownWriter(this, to).also { cachedRecovery = it }
    private var cachedRemovecomputer: RemovecomputerDownWriter? = null
    internal val removecomputer: RemovecomputerDownWriter
        get() = cachedRemovecomputer ?: RemovecomputerDownWriter(this, to).also { cachedRemovecomputer = it }
    private var cachedRooms: RoomsDownWriter? = null
    internal val rooms: RoomsDownWriter
        get() = cachedRooms ?: RoomsDownWriter(this, to).also { cachedRooms = it }
    private var cachedRun: RunDownWriter? = null
    internal val run: RunDownWriter
        get() = cachedRun ?: RunDownWriter(this, to).also { cachedRun = it }
    private var cachedSecrets: SecretsDownWriter? = null
    internal val secrets: SecretsDownWriter
        get() = cachedSecrets ?: SecretsDownWriter(this, to).also { cachedSecrets = it }
    private var cachedSentences: SentencesDownWriter? = null
    internal val sentences: SentencesDownWriter
        get() = cachedSentences ?: SentencesDownWriter(this, to).also { cachedSentences = it }
    private var cachedSetup: SetupDownWriter? = null
    internal val setup: SetupDownWriter
        get() = cachedSetup ?: SetupDownWriter(this, to).also { cachedSetup = it }
    private var cachedShells: ShellsDownWriter? = null
    internal val shells: ShellsDownWriter
        get() = cachedShells ?: ShellsDownWriter(this, to).also { cachedShells = it }
    private var cachedSigned: SignedDownWriter? = null
    internal val signed: SignedDownWriter
        get() = cachedSigned ?: SignedDownWriter(this, to).also { cachedSigned = it }
    private var cachedSignins: SigninsDownWriter? = null
    internal val signins: SigninsDownWriter
        get() = cachedSignins ?: SigninsDownWriter(this, to).also { cachedSignins = it }
    private var cachedStd: StdDownWriter? = null
    internal val std: StdDownWriter
        get() = cachedStd ?: StdDownWriter(this, to).also { cachedStd = it }
    private var cachedStore: StoreDownWriter? = null
    internal val store: StoreDownWriter
        get() = cachedStore ?: StoreDownWriter(this, to).also { cachedStore = it }
    private var cachedThreads: ThreadsDownWriter? = null
    internal val threads: ThreadsDownWriter
        get() = cachedThreads ?: ThreadsDownWriter(this, to).also { cachedThreads = it }
    private var cachedVerify: VerifyDownWriter? = null
    internal val verify: VerifyDownWriter
        get() = cachedVerify ?: VerifyDownWriter(this, to).also { cachedVerify = it }
    private var cachedViews: ViewsDownWriter? = null
    internal val views: ViewsDownWriter
        get() = cachedViews ?: ViewsDownWriter(this, to).also { cachedViews = it }
    private var cachedVoice: VoiceDownWriter? = null
    internal val voice: VoiceDownWriter
        get() = cachedVoice ?: VoiceDownWriter(this, to).also { cachedVoice = it }
    private var cachedWire: WireDownWriter? = null
    internal val wire: WireDownWriter
        get() = cachedWire ?: WireDownWriter(this, to).also { cachedWire = it }
    private var cachedWords: WordsDownWriter? = null
    internal val words: WordsDownWriter
        get() = cachedWords ?: WordsDownWriter(this, to).also { cachedWords = it }
    private var cachedWorker: WorkerDownWriter? = null
    internal val worker: WorkerDownWriter
        get() = cachedWorker ?: WorkerDownWriter(this, to).also { cachedWorker = it }

    fun down(from: Down): Int = bytes.down(from)
    fun alertSays(from: AlertSays): Int = bytes.alertSays(from)
    fun inAlertsTarget(from: TargetOfAlerts): Int = alerts.inAlertsTarget(from)
    fun view(from: View): Int = core.view(from)
    fun inDocumentsStored(from: StoredOfDocuments): Int = documents.inDocumentsStored(from)
}
