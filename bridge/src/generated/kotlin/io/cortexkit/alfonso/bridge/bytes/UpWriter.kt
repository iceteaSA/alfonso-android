// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Arrived
import io.cortexkit.alfonso.bridge.Command
import io.cortexkit.alfonso.bridge.Opening
import io.cortexkit.alfonso.bridge.Signal
import io.cortexkit.alfonso.bridge.View

internal class UpWriter(private val to: FlatBufferBuilder) {
    private var cachedApproval: ApprovalWriter? = null
    internal val approval: ApprovalWriter
        get() = cachedApproval ?: ApprovalWriter(this, to).also { cachedApproval = it }
    private var cachedAutomations: AutomationsWriter? = null
    internal val automations: AutomationsWriter
        get() = cachedAutomations ?: AutomationsWriter(this, to).also { cachedAutomations = it }
    private var cachedBytes: BytesWriter? = null
    internal val bytes: BytesWriter
        get() = cachedBytes ?: BytesWriter(this, to).also { cachedBytes = it }
    private var cachedCatalog: CatalogWriter? = null
    internal val catalog: CatalogWriter
        get() = cachedCatalog ?: CatalogWriter(this, to).also { cachedCatalog = it }
    private var cachedChanges: ChangesWriter? = null
    internal val changes: ChangesWriter
        get() = cachedChanges ?: ChangesWriter(this, to).also { cachedChanges = it }
    private var cachedChat: ChatWriter? = null
    internal val chat: ChatWriter
        get() = cachedChat ?: ChatWriter(this, to).also { cachedChat = it }
    private var cachedCommands: CommandsWriter? = null
    internal val commands: CommandsWriter
        get() = cachedCommands ?: CommandsWriter(this, to).also { cachedCommands = it }
    private var cachedComputers: ComputersWriter? = null
    internal val computers: ComputersWriter
        get() = cachedComputers ?: ComputersWriter(this, to).also { cachedComputers = it }
    private var cachedConnections: ConnectionsWriter? = null
    internal val connections: ConnectionsWriter
        get() = cachedConnections ?: ConnectionsWriter(this, to).also { cachedConnections = it }
    private var cachedCore: CoreWriter? = null
    internal val core: CoreWriter
        get() = cachedCore ?: CoreWriter(this, to).also { cachedCore = it }
    private var cachedDetails: DetailsWriter? = null
    internal val details: DetailsWriter
        get() = cachedDetails ?: DetailsWriter(this, to).also { cachedDetails = it }
    private var cachedDevices: DevicesWriter? = null
    internal val devices: DevicesWriter
        get() = cachedDevices ?: DevicesWriter(this, to).also { cachedDevices = it }
    private var cachedDisplay: DisplayWriter? = null
    internal val display: DisplayWriter
        get() = cachedDisplay ?: DisplayWriter(this, to).also { cachedDisplay = it }
    private var cachedDocuments: DocumentsWriter? = null
    internal val documents: DocumentsWriter
        get() = cachedDocuments ?: DocumentsWriter(this, to).also { cachedDocuments = it }
    private var cachedFeature: FeatureWriter? = null
    internal val feature: FeatureWriter
        get() = cachedFeature ?: FeatureWriter(this, to).also { cachedFeature = it }
    private var cachedFeatures: FeaturesWriter? = null
    internal val features: FeaturesWriter
        get() = cachedFeatures ?: FeaturesWriter(this, to).also { cachedFeatures = it }
    private var cachedFiles: FilesWriter? = null
    internal val files: FilesWriter
        get() = cachedFiles ?: FilesWriter(this, to).also { cachedFiles = it }
    private var cachedHiring: HiringWriter? = null
    internal val hiring: HiringWriter
        get() = cachedHiring ?: HiringWriter(this, to).also { cachedHiring = it }
    private var cachedInstall: InstallWriter? = null
    internal val install: InstallWriter
        get() = cachedInstall ?: InstallWriter(this, to).also { cachedInstall = it }
    private var cachedJoin: JoinWriter? = null
    internal val join: JoinWriter
        get() = cachedJoin ?: JoinWriter(this, to).also { cachedJoin = it }
    private var cachedMail: MailWriter? = null
    internal val mail: MailWriter
        get() = cachedMail ?: MailWriter(this, to).also { cachedMail = it }
    private var cachedMakeup: MakeupWriter? = null
    internal val makeup: MakeupWriter
        get() = cachedMakeup ?: MakeupWriter(this, to).also { cachedMakeup = it }
    private var cachedMembers: MembersWriter? = null
    internal val members: MembersWriter
        get() = cachedMembers ?: MembersWriter(this, to).also { cachedMembers = it }
    private var cachedMerge: MergeWriter? = null
    internal val merge: MergeWriter
        get() = cachedMerge ?: MergeWriter(this, to).also { cachedMerge = it }
    private var cachedNotes: NotesWriter? = null
    internal val notes: NotesWriter
        get() = cachedNotes ?: NotesWriter(this, to).also { cachedNotes = it }
    private var cachedNotices: NoticesWriter? = null
    internal val notices: NoticesWriter
        get() = cachedNotices ?: NoticesWriter(this, to).also { cachedNotices = it }
    private var cachedPanel: PanelWriter? = null
    internal val panel: PanelWriter
        get() = cachedPanel ?: PanelWriter(this, to).also { cachedPanel = it }
    private var cachedPermissions: PermissionsWriter? = null
    internal val permissions: PermissionsWriter
        get() = cachedPermissions ?: PermissionsWriter(this, to).also { cachedPermissions = it }
    private var cachedPictures: PicturesWriter? = null
    internal val pictures: PicturesWriter
        get() = cachedPictures ?: PicturesWriter(this, to).also { cachedPictures = it }
    private var cachedProfile: ProfileWriter? = null
    internal val profile: ProfileWriter
        get() = cachedProfile ?: ProfileWriter(this, to).also { cachedProfile = it }
    private var cachedPrograms: ProgramsWriter? = null
    internal val programs: ProgramsWriter
        get() = cachedPrograms ?: ProgramsWriter(this, to).also { cachedPrograms = it }
    private var cachedProject: ProjectWriter? = null
    internal val project: ProjectWriter
        get() = cachedProject ?: ProjectWriter(this, to).also { cachedProject = it }
    private var cachedQuestion: QuestionWriter? = null
    internal val question: QuestionWriter
        get() = cachedQuestion ?: QuestionWriter(this, to).also { cachedQuestion = it }
    private var cachedQuotas: QuotasWriter? = null
    internal val quotas: QuotasWriter
        get() = cachedQuotas ?: QuotasWriter(this, to).also { cachedQuotas = it }
    private var cachedRooms: RoomsWriter? = null
    internal val rooms: RoomsWriter
        get() = cachedRooms ?: RoomsWriter(this, to).also { cachedRooms = it }
    private var cachedSecrets: SecretsWriter? = null
    internal val secrets: SecretsWriter
        get() = cachedSecrets ?: SecretsWriter(this, to).also { cachedSecrets = it }
    private var cachedSentences: SentencesWriter? = null
    internal val sentences: SentencesWriter
        get() = cachedSentences ?: SentencesWriter(this, to).also { cachedSentences = it }
    private var cachedSetup: SetupWriter? = null
    internal val setup: SetupWriter
        get() = cachedSetup ?: SetupWriter(this, to).also { cachedSetup = it }
    private var cachedSigned: SignedWriter? = null
    internal val signed: SignedWriter
        get() = cachedSigned ?: SignedWriter(this, to).also { cachedSigned = it }
    private var cachedSignins: SigninsWriter? = null
    internal val signins: SigninsWriter
        get() = cachedSignins ?: SigninsWriter(this, to).also { cachedSignins = it }
    private var cachedStore: StoreWriter? = null
    internal val store: StoreWriter
        get() = cachedStore ?: StoreWriter(this, to).also { cachedStore = it }
    private var cachedThreads: ThreadsWriter? = null
    internal val threads: ThreadsWriter
        get() = cachedThreads ?: ThreadsWriter(this, to).also { cachedThreads = it }
    private var cachedViews: ViewsWriter? = null
    internal val views: ViewsWriter
        get() = cachedViews ?: ViewsWriter(this, to).also { cachedViews = it }
    private var cachedWire: WireWriter? = null
    internal val wire: WireWriter
        get() = cachedWire ?: WireWriter(this, to).also { cachedWire = it }
    private var cachedWords: WordsWriter? = null
    internal val words: WordsWriter
        get() = cachedWords ?: WordsWriter(this, to).also { cachedWords = it }
    private var cachedWorker: WorkerWriter? = null
    internal val worker: WorkerWriter
        get() = cachedWorker ?: WorkerWriter(this, to).also { cachedWorker = it }

    fun opening(from: Opening): Int = bytes.opening(from)
    fun command(from: Command): Int = core.command(from)
    fun signal(from: Signal): Int = core.signal(from)
    fun view(from: View): Int = core.view(from)
    fun arrived(from: Arrived): Int = bytes.arrived(from)
}
