// Made by rust/phone-mirror from Content and View in rust/phone-core/src/kotlin.rs and the list in rust/phone-all/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.BudgetsPage
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.ComputerDevicesPage
import io.cortexkit.alfonso.bridge.features.ConnectionsPage
import io.cortexkit.alfonso.bridge.features.ContextPage
import io.cortexkit.alfonso.bridge.features.FoldersPage
import io.cortexkit.alfonso.bridge.features.HiringPage
import io.cortexkit.alfonso.bridge.features.HistoryPage
import io.cortexkit.alfonso.bridge.features.JourneyPage
import io.cortexkit.alfonso.bridge.features.MakeupPage
import io.cortexkit.alfonso.bridge.features.MakeupPreviewPage
import io.cortexkit.alfonso.bridge.features.MembersPage
import io.cortexkit.alfonso.bridge.features.NoticesPage
import io.cortexkit.alfonso.bridge.features.PanelPage
import io.cortexkit.alfonso.bridge.features.ProfilePage
import io.cortexkit.alfonso.bridge.features.ProgramsPage
import io.cortexkit.alfonso.bridge.features.ProjectPage
import io.cortexkit.alfonso.bridge.features.QuotasPage
import io.cortexkit.alfonso.bridge.features.ReachPage
import io.cortexkit.alfonso.bridge.features.RecoveryPage
import io.cortexkit.alfonso.bridge.features.RestorePage
import io.cortexkit.alfonso.bridge.features.RunPage
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.features.ShellsPage
import io.cortexkit.alfonso.bridge.features.SignInsPage
import io.cortexkit.alfonso.bridge.features.ThreadsPage
import io.cortexkit.alfonso.bridge.features.VerifyPage
import io.cortexkit.alfonso.bridge.features.WorkerPage
import io.cortexkit.alfonso.bridge.mail.MailContent
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/** No page of its own: the few facts that decide which screen there is at all. See [AppFacts]. */
class AppPage internal constructor(
    made: Made,
    val facts: AppFacts,
) : Page(made)

/** The home page. */
class HomePage internal constructor(
    made: Made,
    val rows: Rows<HomeRow>,
    val facts: HomeFacts,
) : Page(made)

/** The bell. */
class BellPage internal constructor(
    made: Made,
    val rows: Rows<NeedsRow>,
    val facts: BellFacts,
) : Page(made)

/**
 * The filter of the dock: what there is to choose, and what is chosen. The home page goes on under it and follows each
 * tap. To be [shown][Kind.Show] while its sheet is open. Then show the page of [HomeFacts.chosen] again, which can be
 * another Fonso by then.
 *
 * Each tap is a [DockCommand.Filter]. Its first batch comes at once and has all rows each time the page is shown.
 */
class FilterPage internal constructor(
    made: Made,
    /**
     * Everything that can be chosen: each kind by itself, and in each the names in their order. A kind without a row
     * has nothing to choose.
     */
    val rows: Rows<FilterRow>,
    /** What stands beside them. */
    val facts: FilterFacts,
) : Page(made)

/**
 * The list of rooms, with the posts that haven't arrived for sure, for whichever room. The posts are always kept up to
 * date. What is new in the list alone comes while it's shown, or with the next news of a post.
 */
class RoomsPage internal constructor(
    made: Made,
    /** The rooms. */
    val rooms: Rows<RoomLine>,
    /** What stands beside them. */
    val facts: RoomListFacts,
    /**
     * The person's posts that haven't arrived for sure. Always all of them, also of rooms that aren't in the list.
     * Those of one room stand in that room, too.
     */
    val posts: RoomsFacts,
) : Page(made)

/**
 * The page of this Fonso. **While the dock moves, say [DockCommand.Passes] for each one that comes into the middle, and
 * nothing else:** its page is this one then, and the core counts how long it stands there. To be [shown][Kind.Show]
 * when it's opened in any other way, for example by a tap on an alert or when a page over it is closed. Then its board
 * is brought up to date at once, and the Fonso is the chosen one, also when the filter hides it.
 *
 * Its first batch comes at once, with the board as the phone has it, and has all rows each time the page is shown. When
 * another page is shown, nothing more comes for this one.
 */
class FonsoPage internal constructor(
    made: Made,
    /** What waits for the person at this Fonso, in the order of the bell. */
    val needs: Rows<NeedsRow>,
    /** The lanes of its board: first those in which something goes on, then those that have time. */
    val lanes: Rows<LaneRow>,
    /** What stands beside them. */
    val facts: FonsoFacts,
) : Page(made)

/**
 * The page of this Fonso's history: its work, its questions and what has happened on its board. The same rules hold as
 * for [View.Fonso]. While it's shown it's read, at once and then once a minute.
 */
class DetailsPage internal constructor(
    made: Made,
    /**
     * The work that the Fonso has given to others: what runs, what waits to start, what is paused, then everything
     * else.
     */
    val work: Rows<WorkLine>,
    /** The open questions, and what else waits for the person at this Fonso, in the order of the bell. */
    val open: Rows<NeedsRow>,
    /** The closed questions, the one that was closed last first. */
    val closed: Rows<ClosedLine>,
    /** What has happened on the board, the last first. */
    val timeline: Rows<EventLine>,
    /** What stands beside them. */
    val facts: DetailsFacts,
) : Page(made)

/** The page of one question. Which one, [Kind.Open] says. */
class QuestionPage internal constructor(
    made: Made,
    val number: Long,
    val page: io.cortexkit.alfonso.bridge.question.Page,
) : Page(made)

/**
 * An earlier version of that document, as a sheet over it. It's never shown by itself: [OnNotes.OpenVersion] opens it,
 * and it goes with the page of the notes.
 */
class VersionPage internal constructor(
    made: Made,
    /** The number of the page of notes that it lies over. */
    val number: Long,
    /** The version. `null` when the sheet is closed. */
    val open: OpenVersion?,
) : Page(made)

/**
 * New devices, removals and the deletion of the account: the section of the bell, the page of one card or of the
 * deletion, and what follows a tapped alert. See [AccountFacts]. It's kept up to date whatever page is shown, because
 * the bell shows a part of it.
 *
 * To be [shown][Kind.Show] for the page after a tapped alert. A card is opened with [Kind.Open].
 */
class AccountPage internal constructor(
    made: Made,
    val facts: AccountFacts,
) : Page(made)

/**
 * No page of its own, and never shown: the commands with "/" in the message field of the open [View.Chat], beside it
 * and with the number of its page. See [CommandsFacts].
 */
class CommandsPage internal constructor(
    made: Made,
    val number: Long,
    val facts: CommandsFacts,
) : Page(made)

/**
 * What may be done without asking, on all computers. In which form, [Kind.Open] says, and then the inputs on the page.
 * When it's only [shown][Kind.Show], it begins with who has something.
 *
 * It's read and kept up to date only while it's shown.
 */
class PermissionsPage internal constructor(
    made: Made,
    val number: Long,
    val facts: PermissionsFacts,
) : Page(made)

/**
 * The sheet that lies over another app from which something is shared: to whom it can go, see [ShareFacts]. It's there
 * without a network, from what the computers have said last.
 *
 * To be [shown][Kind.Show] when the sheet opens and again after each letter of the search. From then on a page is shown
 * again as with every other one, so whoever goes back to a question or an approval opens it anew.
 */
class SharePage internal constructor(
    made: Made,
    val facts: ShareFacts,
) : Page(made)

/** No page of its own, and never shown: the fields for messages that are on the screen, see [FieldsFacts]. */
class FieldsPage internal constructor(
    made: Made,
    val facts: FieldsFacts,
) : Page(made)

/**
 * No page of its own, and never shown: the call with a Fonso that is there, and who can be called, see [CallsFacts]. It
 * comes whatever page is shown, because a call goes on under each of them.
 */
class CallsPage internal constructor(
    made: Made,
    val facts: CallsFacts,
) : Page(made)

/**
 * No page of its own, and never shown: the Fonsos that stand in Android's own share sheet. They come only when they are
 * others than before, at most four, and none as soon as the phone has left its account.
 */
class ShortcutsPage internal constructor(
    made: Made,
    val shortcuts: List<Shortcut>,
) : Page(made)

/**
 * The record of what the app has done, to look at and to share, see [RecordFacts]. It's read each time that it's shown,
 * and doesn't change until then. It's there also while nothing else can be opened.
 */
class RecordPage internal constructor(
    made: Made,
    val facts: RecordFacts,
) : Page(made)

/**
 * What the app keeps on the phone and how much room that takes, see [StorageFacts]. It's counted when the page is shown
 * and after each [Kind.Clear], and each number comes as soon as it's known.
 */
class StoragePage internal constructor(
    made: Made,
    val facts: StorageFacts,
) : Page(made)

/** The newest state of each page. Null until the core has said something about it. */
class Pages internal constructor() {
    private val appNow = MutableStateFlow<AppPage?>(null)

    /** No page of its own: the few facts that decide which screen there is at all. See [AppFacts]. */
    val app: StateFlow<AppPage?> get() = appNow

    private val homeNow = MutableStateFlow<HomePage?>(null)

    /** The home page. */
    val home: StateFlow<HomePage?> get() = homeNow

    private val bellNow = MutableStateFlow<BellPage?>(null)

    /** The bell. */
    val bell: StateFlow<BellPage?> get() = bellNow

    private val filterNow = MutableStateFlow<FilterPage?>(null)

    /**
     * The filter of the dock: what there is to choose, and what is chosen. The home page goes on under it and follows
     * each tap. To be [shown][Kind.Show] while its sheet is open. Then show the page of [HomeFacts.chosen] again, which
     * can be another Fonso by then.
     *
     * Each tap is a [DockCommand.Filter]. Its first batch comes at once and has all rows each time the page is shown.
     */
    val filter: StateFlow<FilterPage?> get() = filterNow

    private val roomsNow = MutableStateFlow<RoomsPage?>(null)

    /**
     * The list of rooms, with the posts that haven't arrived for sure, for whichever room. The posts are always kept up
     * to date. What is new in the list alone comes while it's shown, or with the next news of a post.
     */
    val rooms: StateFlow<RoomsPage?> get() = roomsNow

    private val roomNow = MutableStateFlow<RoomPage?>(null)

    /**
     * One room, in which the person reads and posts. The same rules hold as for [View.Fonso]: its first batch comes at
     * once, with what the phone has, and has all rows each time the page is shown. While it's shown it's watched, and
     * for 15 seconds after.
     */
    val room: StateFlow<RoomPage?> get() = roomNow

    private val fonsoNow = MutableStateFlow<FonsoPage?>(null)

    /**
     * The page of this Fonso. **While the dock moves, say [DockCommand.Passes] for each one that comes into the middle,
     * and nothing else:** its page is this one then, and the core counts how long it stands there. To be
     * [shown][Kind.Show] when it's opened in any other way, for example by a tap on an alert or when a page over it is
     * closed. Then its board is brought up to date at once, and the Fonso is the chosen one, also when the filter hides
     * it.
     *
     * Its first batch comes at once, with the board as the phone has it, and has all rows each time the page is shown.
     * When another page is shown, nothing more comes for this one.
     */
    val fonso: StateFlow<FonsoPage?> get() = fonsoNow

    private val detailsNow = MutableStateFlow<DetailsPage?>(null)

    /**
     * The page of this Fonso's history: its work, its questions and what has happened on its board. The same rules hold
     * as for [View.Fonso]. While it's shown it's read, at once and then once a minute.
     */
    val details: StateFlow<DetailsPage?> get() = detailsNow

    private val questionNow = MutableStateFlow<QuestionPage?>(null)

    /** The page of one question. Which one, [Kind.Open] says. */
    val question: StateFlow<QuestionPage?> get() = questionNow

    private val approvalNow = MutableStateFlow<ApprovalPage?>(null)

    /** The page of one approval. Which one, [Kind.Open] says. */
    val approval: StateFlow<ApprovalPage?> get() = approvalNow

    private val notesNow = MutableStateFlow<NotesPage?>(null)

    /** The notes on a document that is open. Which one, [Kind.Open] says. */
    val notes: StateFlow<NotesPage?> get() = notesNow

    private val versionNow = MutableStateFlow<VersionPage?>(null)

    /**
     * An earlier version of that document, as a sheet over it. It's never shown by itself: [OnNotes.OpenVersion] opens
     * it, and it goes with the page of the notes.
     */
    val version: StateFlow<VersionPage?> get() = versionNow

    private val documentNow = MutableStateFlow<DocumentPage?>(null)

    /**
     * One document: a file, an artifact or a picture. Which one, [Kind.Open] says.
     *
     * **It stays open under its notes:** while [View.Notes] or [View.Version] is shown, it's kept up to date, and
     * whichever of the two is opened first, the other one can be opened beside it. Every other page closes it, and then
     * nothing more is loaded for it.
     */
    val document: StateFlow<DocumentPage?> get() = documentNow

    private val accountNow = MutableStateFlow<AccountPage?>(null)

    /**
     * New devices, removals and the deletion of the account: the section of the bell, the page of one card or of the
     * deletion, and what follows a tapped alert. See [AccountFacts]. It's kept up to date whatever page is shown,
     * because the bell shows a part of it.
     *
     * To be [shown][Kind.Show] for the page after a tapped alert. A card is opened with [Kind.Open].
     */
    val account: StateFlow<AccountPage?> get() = accountNow

    private val chatNow = MutableStateFlow<ChatPage?>(null)

    /**
     * The chat of one Fonso. Whose, [Kind.Open] says, and only that opens one: also after another page was shown in its
     * place. Then its first batch comes at once, with what the phone has.
     *
     * **A page that only covers it doesn't take its place:** a [View.Document] with its notes, a [View.Step] and the
     * [View.Search]. Under them the chat keeps its number and its place, and its batches go on coming, fewer of them.
     * When the page over it is closed, [show][Kind.Show] the chat again, and it goes on without a whole batch.
     */
    val chat: StateFlow<ChatPage?> get() = chatNow

    private val commandsNow = MutableStateFlow<CommandsPage?>(null)

    /**
     * No page of its own, and never shown: the commands with "/" in the message field of the open [View.Chat], beside
     * it and with the number of its page. See [CommandsFacts].
     */
    val commands: StateFlow<CommandsPage?> get() = commandsNow

    private val stepNow = MutableStateFlow<StepPage?>(null)

    /**
     * One step of the work in the open chat, as a sheet over it. Which one, [Kind.Open] says. It stays open under a
     * [View.Document], and is closed when the chat is shown again.
     */
    val step: StateFlow<StepPage?> get() = stepNow

    private val searchNow = MutableStateFlow<SearchPage?>(null)

    /**
     * The search in the open chat. [Kind.Open] opens it. When a hit was tapped, the [View.Chat] lies over it, and
     * [showing][Kind.Show] the search again brings it back with its words and its hits. It's closed when the chat is
     * shown from here, when the person goes back to the newest messages, and when the chat is left.
     */
    val search: StateFlow<SearchPage?> get() = searchNow

    private val permissionsNow = MutableStateFlow<PermissionsPage?>(null)

    /**
     * What may be done without asking, on all computers. In which form, [Kind.Open] says, and then the inputs on the
     * page. When it's only [shown][Kind.Show], it begins with who has something.
     *
     * It's read and kept up to date only while it's shown.
     */
    val permissions: StateFlow<PermissionsPage?> get() = permissionsNow

    private val shareNow = MutableStateFlow<SharePage?>(null)

    /**
     * The sheet that lies over another app from which something is shared: to whom it can go, see [ShareFacts]. It's
     * there without a network, from what the computers have said last.
     *
     * To be [shown][Kind.Show] when the sheet opens and again after each letter of the search. From then on a page is
     * shown again as with every other one, so whoever goes back to a question or an approval opens it anew.
     */
    val share: StateFlow<SharePage?> get() = shareNow

    private val fieldsNow = MutableStateFlow<FieldsPage?>(null)

    /** No page of its own, and never shown: the fields for messages that are on the screen, see [FieldsFacts]. */
    val fields: StateFlow<FieldsPage?> get() = fieldsNow

    private val callsNow = MutableStateFlow<CallsPage?>(null)

    /**
     * No page of its own, and never shown: the call with a Fonso that is there, and who can be called, see
     * [CallsFacts]. It comes whatever page is shown, because a call goes on under each of them.
     */
    val calls: StateFlow<CallsPage?> get() = callsNow

    private val shortcutsNow = MutableStateFlow<ShortcutsPage?>(null)

    /**
     * No page of its own, and never shown: the Fonsos that stand in Android's own share sheet. They come only when they
     * are others than before, at most four, and none as soon as the phone has left its account.
     */
    val shortcuts: StateFlow<ShortcutsPage?> get() = shortcutsNow

    private val recordNow = MutableStateFlow<RecordPage?>(null)

    /**
     * The record of what the app has done, to look at and to share, see [RecordFacts]. It's read each time that it's
     * shown, and doesn't change until then. It's there also while nothing else can be opened.
     */
    val record: StateFlow<RecordPage?> get() = recordNow

    private val storageNow = MutableStateFlow<StoragePage?>(null)

    /**
     * What the app keeps on the phone and how much room that takes, see [StorageFacts]. It's counted when the page is
     * shown and after each [Kind.Clear], and each number comes as soon as it's known.
     */
    val storage: StateFlow<StoragePage?> get() = storageNow

    private val programsNow = MutableStateFlow<FeaturePage<ProgramsPage>?>(null)

    /** The page. */
    val programs: StateFlow<FeaturePage<ProgramsPage>?> get() = programsNow

    private val runNow = MutableStateFlow<FeaturePage<RunPage>?>(null)

    /**
     * The page.
     *
     * What a screen has to know in the frame in which it draws, it finds in the picture itself: whether "What's
     * running" is offered in [Picture.whatsRunning][io.cortexkit.alfonso.bridge.run.Picture.whatsRunning], and what is
     * in sight by the places of its parts.
     */
    val run: StateFlow<FeaturePage<RunPage>?> get() = runNow

    private val budgetsNow = MutableStateFlow<FeaturePage<BudgetsPage>?>(null)

    /** All that the page shows. */
    val budgets: StateFlow<FeaturePage<BudgetsPage>?> get() = budgetsNow

    private val signInsNow = MutableStateFlow<FeaturePage<SignInsPage>?>(null)

    /** All that the page shows. */
    val signIns: StateFlow<FeaturePage<SignInsPage>?> get() = signInsNow

    private val secretsNow = MutableStateFlow<FeaturePage<SecretsPage>?>(null)

    /** All that the page shows. */
    val secrets: StateFlow<FeaturePage<SecretsPage>?> get() = secretsNow

    private val shellsNow = MutableStateFlow<FeaturePage<ShellsPage>?>(null)

    /** The page. */
    val shells: StateFlow<FeaturePage<ShellsPage>?> get() = shellsNow

    private val verifyNow = MutableStateFlow<FeaturePage<VerifyPage>?>(null)

    /** The page. It lies over every other one, and nobody can take a picture of it. */
    val verify: StateFlow<FeaturePage<VerifyPage>?> get() = verifyNow

    private val foldersNow = MutableStateFlow<FeaturePage<FoldersPage>?>(null)

    /** The page "Folder approvals" of one computer. */
    val folders: StateFlow<FeaturePage<FoldersPage>?> get() = foldersNow

    private val historyNow = MutableStateFlow<FeaturePage<HistoryPage>?>(null)

    /** The page. */
    val history: StateFlow<FeaturePage<HistoryPage>?> get() = historyNow

    private val profileNow = MutableStateFlow<FeaturePage<ProfilePage>?>(null)

    /** The page "Personalization". */
    val profile: StateFlow<FeaturePage<ProfilePage>?> get() = profileNow

    private val reachNow = MutableStateFlow<FeaturePage<ReachPage>?>(null)

    /** The page that lies on top, and those under it. */
    val reach: StateFlow<FeaturePage<ReachPage>?> get() = reachNow

    private val hiringNow = MutableStateFlow<FeaturePage<HiringPage>?>(null)

    /** The page that is open. */
    val hiring: StateFlow<FeaturePage<HiringPage>?> get() = hiringNow

    private val setupNow = MutableStateFlow<FeaturePage<SetupPage>?>(null)

    /** The page behind the chat. */
    val setup: StateFlow<FeaturePage<SetupPage>?> get() = setupNow

    private val journeyNow = MutableStateFlow<FeaturePage<JourneyPage>?>(null)

    /** What the tab "Setup" has about a move to another computer. */
    val journey: StateFlow<FeaturePage<JourneyPage>?> get() = journeyNow

    private val automationsNow = MutableStateFlow<FeaturePage<AutomationsPage>?>(null)

    /** The page as it is now. */
    val automations: StateFlow<FeaturePage<AutomationsPage>?> get() = automationsNow

    private val projectNow = MutableStateFlow<FeaturePage<ProjectPage>?>(null)

    /** The page as it is now. */
    val project: StateFlow<FeaturePage<ProjectPage>?> get() = projectNow

    private val makeupNow = MutableStateFlow<FeaturePage<MakeupPage>?>(null)

    /** The page, or only the row of Setup. */
    val makeup: StateFlow<FeaturePage<MakeupPage>?> get() = makeupNow

    private val makeupPreviewNow = MutableStateFlow<FeaturePage<MakeupPreviewPage>?>(null)

    /** The preview, without a draft, save bar or approval sheet. */
    val makeupPreview: StateFlow<FeaturePage<MakeupPreviewPage>?> get() = makeupPreviewNow

    private val contextNow = MutableStateFlow<FeaturePage<ContextPage>?>(null)

    /** The page. */
    val context: StateFlow<FeaturePage<ContextPage>?> get() = contextNow

    private val noticesNow = MutableStateFlow<FeaturePage<NoticesPage>?>(null)

    /** The page. */
    val notices: StateFlow<FeaturePage<NoticesPage>?> get() = noticesNow

    private val quotasNow = MutableStateFlow<FeaturePage<QuotasPage>?>(null)

    /** The page. */
    val quotas: StateFlow<FeaturePage<QuotasPage>?> get() = quotasNow

    private val panelNow = MutableStateFlow<FeaturePage<PanelPage>?>(null)

    /** The panel, as far as it's about the model. */
    val panel: StateFlow<FeaturePage<PanelPage>?> get() = panelNow

    private val catalogNow = MutableStateFlow<FeaturePage<CatalogPage>?>(null)

    /** The page. */
    val catalog: StateFlow<FeaturePage<CatalogPage>?> get() = catalogNow

    private val connectionsNow = MutableStateFlow<FeaturePage<ConnectionsPage>?>(null)

    /** All that the page shows. */
    val connections: StateFlow<FeaturePage<ConnectionsPage>?> get() = connectionsNow

    private val recoveryNow = MutableStateFlow<FeaturePage<RecoveryPage>?>(null)

    /** All that the page shows. */
    val recovery: StateFlow<FeaturePage<RecoveryPage>?> get() = recoveryNow

    private val threadsNow = MutableStateFlow<FeaturePage<ThreadsPage>?>(null)

    /** The conversation and the facts that identify its two Fonsos on the screen. */
    val threads: StateFlow<FeaturePage<ThreadsPage>?> get() = threadsNow

    private val artifactsNow = MutableStateFlow<FeaturePage<io.cortexkit.alfonso.bridge.artifacts.Page>?>(null)

    /** The tab "Artifacts" on the page of a Fonso. */
    val artifacts: StateFlow<FeaturePage<io.cortexkit.alfonso.bridge.artifacts.Page>?> get() = artifactsNow

    private val membersNow = MutableStateFlow<FeaturePage<MembersPage>?>(null)

    /** The page: the sheet "New room", or everything about changing the open room. */
    val members: StateFlow<FeaturePage<MembersPage>?> get() = membersNow

    private val workerNow = MutableStateFlow<FeaturePage<WorkerPage>?>(null)

    /** The controls alongside the open work card. */
    val worker: StateFlow<FeaturePage<WorkerPage>?> get() = workerNow

    private val restoreNow = MutableStateFlow<FeaturePage<RestorePage>?>(null)

    /** The restore card and the result of a tap, for one open computer page. */
    val restore: StateFlow<FeaturePage<RestorePage>?> get() = restoreNow

    private val computerDevicesNow = MutableStateFlow<FeaturePage<ComputerDevicesPage>?>(null)

    /** The Devices section on the paired computer's page. */
    val computerDevices: StateFlow<FeaturePage<ComputerDevicesPage>?> get() = computerDevicesNow

    private val mailNow = MutableStateFlow<FeaturePage<MailContent>?>(null)

    /** The latest row or page of Mail, always with its finished words. */
    val mail: StateFlow<FeaturePage<MailContent>?> get() = mailNow

    private val allComputersNow = MutableStateFlow<FeaturePage<io.cortexkit.alfonso.bridge.computers.Page>?>(null)

    /** The four pages. They share one answer of each computer, so they're told together. */
    val allComputers: StateFlow<FeaturePage<io.cortexkit.alfonso.bridge.computers.Page>?> get() = allComputersNow

    /** Only for the thread that reads from the core. It throws when a step doesn't fit, and then the page stays as it was. */
    internal fun take(core: Int, batch: Batch) {
        when (val content = batch.content) {
            is Content.App -> {
                appNow.value = AppPage(Made(core, batch, null), content.facts)
            }
            is Content.Home -> {
                val last = homeNow.value?.takeIf { it.core == core }
                homeNow.value = HomePage(
                    Made(core, batch, last, content.rows),
                    rowsAfter(last?.rows, content.rows),
                    content.facts,
                )
            }
            is Content.Bell -> {
                val last = bellNow.value?.takeIf { it.core == core }
                bellNow.value = BellPage(
                    Made(core, batch, last, content.rows),
                    rowsAfter(last?.rows, content.rows),
                    content.facts,
                )
            }
            is Content.Filter -> {
                val last = filterNow.value?.takeIf { it.core == core }
                filterNow.value = FilterPage(
                    Made(core, batch, last, content.news.rows),
                    rowsAfter(last?.rows, content.news.rows),
                    content.news.facts,
                )
            }
            is Content.Rooms -> {
                val last = roomsNow.value?.takeIf { it.core == core }
                roomsNow.value = RoomsPage(
                    Made(core, batch, last, content.rooms),
                    rowsAfter(last?.rooms, content.rooms),
                    content.facts,
                    content.posts,
                )
            }
            is Content.RoomLinks -> {
                val last = roomNow.value?.takeIf { it.core == core }
                if (last != null) roomNow.value = roomWithRoomLinks(last, Made(core, batch, null), content)
            }
            is Content.Room -> {
                val last = roomNow.value?.takeIf { it.core == core }
                roomNow.value = roomPageAfter(last, Made(core, batch, null), content)
            }
            is Content.Fonso -> {
                val last = fonsoNow.value?.takeIf { it.core == core }
                fonsoNow.value = FonsoPage(
                    Made(core, batch, last, content.news.needs, content.news.lanes),
                    rowsAfter(last?.needs, content.news.needs),
                    rowsAfter(last?.lanes, content.news.lanes),
                    content.news.facts,
                )
            }
            is Content.Details -> {
                val last = detailsNow.value?.takeIf { it.core == core }
                detailsNow.value = DetailsPage(
                    Made(core, batch, last, content.news.work, content.news.open, content.news.closed, content.news.timeline),
                    rowsAfter(last?.work, content.news.work),
                    rowsAfter(last?.open, content.news.open),
                    rowsAfter(last?.closed, content.news.closed),
                    rowsAfter(last?.timeline, content.news.timeline),
                    content.news.facts,
                )
            }
            is Content.Question -> {
                questionNow.value = QuestionPage(Made(core, batch, null), content.number, content.page)
            }
            is Content.Approval -> {
                val last = approvalNow.value?.takeIf { it.core == core }
                approvalNow.value = approvalPageAfter(last, Made(core, batch, null), content)
            }
            is Content.Notes -> {
                val last = notesNow.value?.takeIf { it.core == core }
                notesNow.value = notesPageAfter(last, Made(core, batch, null), content)
            }
            is Content.Version -> {
                versionNow.value = VersionPage(Made(core, batch, null), content.page.number, content.page.open)
            }
            is Content.Document -> {
                val last = documentNow.value?.takeIf { it.core == core }
                documentNow.value = documentPageAfter(last, Made(core, batch, null), content)
            }
            is Content.Account -> {
                accountNow.value = AccountPage(Made(core, batch, null), content.facts)
            }
            is Content.ChatFaces -> {
                val last = chatNow.value?.takeIf { it.core == core }
                if (last != null) chatNow.value = chatWithChatFaces(last, Made(core, batch, null), content)
            }
            is Content.ChatLinks -> {
                val last = chatNow.value?.takeIf { it.core == core }
                if (last != null) chatNow.value = chatWithChatLinks(last, Made(core, batch, null), content)
            }
            is Content.ChatPictures -> {
                val last = chatNow.value?.takeIf { it.core == core }
                if (last != null) chatNow.value = chatWithChatPictures(last, Made(core, batch, null), content)
            }
            is Content.Chat -> {
                val last = chatNow.value?.takeIf { it.core == core }
                chatNow.value = chatPageAfter(last, Made(core, batch, null), content)
            }
            is Content.Commands -> {
                commandsNow.value = CommandsPage(Made(core, batch, null), content.number, content.facts)
            }
            is Content.Step -> {
                val last = stepNow.value?.takeIf { it.core == core }
                stepNow.value = stepPageAfter(last, Made(core, batch, null), content)
            }
            is Content.Search -> {
                val last = searchNow.value?.takeIf { it.core == core }
                searchNow.value = searchPageAfter(last, Made(core, batch, null), content)
            }
            is Content.Permissions -> {
                permissionsNow.value = PermissionsPage(Made(core, batch, null), content.number, content.facts)
            }
            is Content.Share -> {
                shareNow.value = SharePage(Made(core, batch, null), content.facts)
            }
            is Content.Fields -> {
                fieldsNow.value = FieldsPage(Made(core, batch, null), content.facts)
            }
            is Content.Calls -> {
                callsNow.value = CallsPage(Made(core, batch, null), content.facts)
            }
            is Content.Shortcuts -> {
                shortcutsNow.value = ShortcutsPage(Made(core, batch, null), content.shortcuts)
            }
            is Content.Record -> {
                recordNow.value = RecordPage(Made(core, batch, null), content.facts)
            }
            is Content.Storage -> {
                storageNow.value = StoragePage(Made(core, batch, null), content.facts)
            }
            is Content.Feature -> {}
        }
    }

    /** The page has ended with its core, and no other core can open it again. */
    internal fun leave(view: View) {
        when (view) {
            View.App -> appNow.value = null
            View.Home -> homeNow.value = null
            View.Bell -> bellNow.value = null
            View.Filter -> filterNow.value = null
            View.Rooms -> roomsNow.value = null
            is View.Room -> roomNow.value = null
            is View.Fonso -> fonsoNow.value = null
            is View.Details -> detailsNow.value = null
            View.Question -> questionNow.value = null
            View.Approval -> approvalNow.value = null
            View.Notes -> notesNow.value = null
            View.Version -> versionNow.value = null
            View.Document -> documentNow.value = null
            View.Account -> accountNow.value = null
            View.Chat -> chatNow.value = null
            View.Commands -> commandsNow.value = null
            View.Step -> stepNow.value = null
            View.Search -> searchNow.value = null
            View.Permissions -> permissionsNow.value = null
            is View.Share -> shareNow.value = null
            View.Fields -> fieldsNow.value = null
            View.Calls -> callsNow.value = null
            View.Shortcuts -> shortcutsNow.value = null
            View.Record -> recordNow.value = null
            View.Storage -> storageNow.value = null
            is View.Feature -> {}
        }
    }

    /** The newest page of a feature, whose page was opened by [opening] with [open]. */
    internal fun take(made: Made, opening: Long, open: io.cortexkit.alfonso.bridge.features.Open, page: io.cortexkit.alfonso.bridge.features.Page?) {
        when (open) {
            is io.cortexkit.alfonso.bridge.features.Open.Programs -> programsNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Programs?)?.programsPage)
            is io.cortexkit.alfonso.bridge.features.Open.Run -> runNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Run?)?.runPage)
            io.cortexkit.alfonso.bridge.features.Open.Budgets -> budgetsNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Budgets?)?.budgetsPage)
            is io.cortexkit.alfonso.bridge.features.Open.SignIns -> signInsNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.SignIns?)?.signInsPage)
            is io.cortexkit.alfonso.bridge.features.Open.Secrets -> secretsNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Secrets?)?.secretsPage)
            is io.cortexkit.alfonso.bridge.features.Open.Shells -> shellsNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Shells?)?.shellsPage)
            is io.cortexkit.alfonso.bridge.features.Open.Verify -> verifyNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Verify?)?.verifyPage)
            is io.cortexkit.alfonso.bridge.features.Open.Folders -> foldersNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Folders?)?.foldersPage)
            is io.cortexkit.alfonso.bridge.features.Open.History -> historyNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.History?)?.historyPage)
            is io.cortexkit.alfonso.bridge.features.Open.Profile -> profileNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Profile?)?.profilePage)
            is io.cortexkit.alfonso.bridge.features.Open.Reach -> reachNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Reach?)?.reachPage)
            is io.cortexkit.alfonso.bridge.features.Open.Hiring -> hiringNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Hiring?)?.hiringPage)
            is io.cortexkit.alfonso.bridge.features.Open.Setup -> setupNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Setup?)?.setupPage)
            is io.cortexkit.alfonso.bridge.features.Open.Journey -> journeyNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Journey?)?.journeyPage)
            is io.cortexkit.alfonso.bridge.features.Open.Automations -> automationsNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Automations?)?.automationsPage)
            is io.cortexkit.alfonso.bridge.features.Open.Project -> projectNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Project?)?.projectPage)
            is io.cortexkit.alfonso.bridge.features.Open.Makeup -> makeupNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Makeup?)?.makeupPage)
            is io.cortexkit.alfonso.bridge.features.Open.MakeupPreview -> makeupPreviewNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.MakeupPreview?)?.makeupPreviewPage)
            is io.cortexkit.alfonso.bridge.features.Open.Context -> contextNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Context?)?.contextPage)
            is io.cortexkit.alfonso.bridge.features.Open.Notices -> noticesNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Notices?)?.noticesPage)
            is io.cortexkit.alfonso.bridge.features.Open.Quotas -> quotasNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Quotas?)?.quotasPage)
            is io.cortexkit.alfonso.bridge.features.Open.Panel -> panelNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Panel?)?.panelPage)
            is io.cortexkit.alfonso.bridge.features.Open.Catalog -> catalogNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Catalog?)?.catalogPage)
            is io.cortexkit.alfonso.bridge.features.Open.Connections -> connectionsNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Connections?)?.connectionsPage)
            is io.cortexkit.alfonso.bridge.features.Open.Recovery -> recoveryNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Recovery?)?.recoveryPage)
            is io.cortexkit.alfonso.bridge.features.Open.Threads -> threadsNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Threads?)?.threadsPage)
            is io.cortexkit.alfonso.bridge.features.Open.Artifacts -> artifactsNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Artifacts?)?.page)
            is io.cortexkit.alfonso.bridge.features.Open.Members -> membersNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Members?)?.membersPage)
            is io.cortexkit.alfonso.bridge.features.Open.Worker -> workerNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Worker?)?.workerPage)
            is io.cortexkit.alfonso.bridge.features.Open.Restore -> restoreNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Restore?)?.restorePage)
            is io.cortexkit.alfonso.bridge.features.Open.ComputerDevices -> computerDevicesNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.ComputerDevices?)?.computerDevicesPage)
            is io.cortexkit.alfonso.bridge.features.Open.Mail -> mailNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.Mail?)?.mailPage)
            io.cortexkit.alfonso.bridge.features.Open.AllComputers -> allComputersNow.value = FeaturePage(made, opening, (page as io.cortexkit.alfonso.bridge.features.Page.AllComputers?)?.page)
        }
    }

    /** The page of this feature was left, or another one of it takes its place. */
    internal fun leave(open: io.cortexkit.alfonso.bridge.features.Open) {
        when (open) {
            is io.cortexkit.alfonso.bridge.features.Open.Programs -> programsNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Run -> runNow.value = null
            io.cortexkit.alfonso.bridge.features.Open.Budgets -> budgetsNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.SignIns -> signInsNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Secrets -> secretsNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Shells -> shellsNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Verify -> verifyNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Folders -> foldersNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.History -> historyNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Profile -> profileNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Reach -> reachNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Hiring -> hiringNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Setup -> setupNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Journey -> journeyNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Automations -> automationsNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Project -> projectNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Makeup -> makeupNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.MakeupPreview -> makeupPreviewNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Context -> contextNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Notices -> noticesNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Quotas -> quotasNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Panel -> panelNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Catalog -> catalogNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Connections -> connectionsNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Recovery -> recoveryNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Threads -> threadsNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Artifacts -> artifactsNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Members -> membersNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Worker -> workerNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Restore -> restoreNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.ComputerDevices -> computerDevicesNow.value = null
            is io.cortexkit.alfonso.bridge.features.Open.Mail -> mailNow.value = null
            io.cortexkit.alfonso.bridge.features.Open.AllComputers -> allComputersNow.value = null
        }
    }

    /** The phone has left its account, and nothing of it may be seen any more. */
    internal fun forget() {
        appNow.value = null
        homeNow.value = null
        bellNow.value = null
        filterNow.value = null
        roomsNow.value = null
        roomNow.value = null
        fonsoNow.value = null
        detailsNow.value = null
        questionNow.value = null
        approvalNow.value = null
        notesNow.value = null
        versionNow.value = null
        documentNow.value = null
        accountNow.value = null
        chatNow.value = null
        commandsNow.value = null
        stepNow.value = null
        searchNow.value = null
        permissionsNow.value = null
        shareNow.value = null
        fieldsNow.value = null
        callsNow.value = null
        shortcutsNow.value = null
        recordNow.value = null
        storageNow.value = null
        programsNow.value = null
        runNow.value = null
        budgetsNow.value = null
        signInsNow.value = null
        secretsNow.value = null
        shellsNow.value = null
        verifyNow.value = null
        foldersNow.value = null
        historyNow.value = null
        profileNow.value = null
        reachNow.value = null
        hiringNow.value = null
        setupNow.value = null
        journeyNow.value = null
        automationsNow.value = null
        projectNow.value = null
        makeupNow.value = null
        makeupPreviewNow.value = null
        contextNow.value = null
        noticesNow.value = null
        quotasNow.value = null
        panelNow.value = null
        catalogNow.value = null
        connectionsNow.value = null
        recoveryNow.value = null
        threadsNow.value = null
        artifactsNow.value = null
        membersNow.value = null
        workerNow.value = null
        restoreNow.value = null
        computerDevicesNow.value = null
        mailNow.value = null
        allComputersNow.value = null
    }
}
