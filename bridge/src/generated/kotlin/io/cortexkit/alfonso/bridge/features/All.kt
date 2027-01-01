// Made by rust/phone-mirror from rust/phone-all/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.mail.MailContent
import io.cortexkit.alfonso.bridge.mail.OnMail
import io.cortexkit.alfonso.bridge.members.Did
import io.cortexkit.alfonso.bridge.notices.Does
import io.cortexkit.alfonso.bridge.panel.OnPanel
import io.cortexkit.alfonso.bridge.threads.OnThread

/** What the person does on the page of a feature. */
sealed interface Input {
    /** Of `pages.programs`. */
    data class Programs(val onPrograms: OnPrograms) : Input

    /** Of `pages.run`. */
    data class Run(val onRun: OnRun) : Input

    /** Of `pages.budgets`. */
    data class Budgets(val onBudgets: OnBudgets) : Input

    /** Of `pages.signIns`. */
    data class SignIns(val onSignIns: OnSignIns) : Input

    /** Of `pages.secrets`. */
    data class Secrets(val onSecrets: OnSecrets) : Input

    /** Of `pages.shells`. */
    data class Shells(val onShells: OnShells) : Input

    /** Of `pages.verify`. */
    data class Verify(val onVerify: OnVerify) : Input

    /** Of `pages.folders`. */
    data class Folders(val onFolders: OnFolders) : Input

    /** Of `pages.history`. */
    data class History(val onHistory: OnHistory) : Input

    /** Of `pages.profile`. */
    data class Profile(val onProfile: OnProfile) : Input

    /** Of `pages.reach`. */
    data class Reach(val onReach: OnReach) : Input

    /** Of `pages.hiring`. */
    data class Hiring(val onHiring: OnHiring) : Input

    /** Of `pages.setup`. */
    data class Setup(val onSetup: OnSetup) : Input

    /** Of `pages.journey`. */
    data class Journey(val onJourney: OnJourney) : Input

    /** Of `pages.automations`. */
    data class Automations(val onAutomations: OnAutomations) : Input

    /** Of `pages.project`. */
    data class Project(val onProject: OnProject) : Input

    /** Of `pages.makeup`. */
    data class Makeup(val onMakeup: OnMakeup) : Input

    /** Of `pages.makeupPreview`. */
    data class MakeupPreview(val onMakeupPreview: OnMakeupPreview) : Input

    /** Of `pages.context`. */
    data class Context(val onContext: OnContext) : Input

    /** Of `pages.notices`. */
    data class Notices(val does: Does) : Input

    /** Of `pages.quotas`. */
    data class Quotas(val onQuotas: OnQuotas) : Input

    /** Of `pages.panel`. */
    data class Panel(val onPanel: OnPanel) : Input

    /** Of `pages.catalog`. */
    data class Catalog(val onCatalog: OnCatalog) : Input

    /** Of `pages.connections`. */
    data class Connections(val onConnections: OnConnections) : Input

    /** Of `pages.recovery`. */
    data class Recovery(val onRecovery: OnRecovery) : Input

    /** Of `pages.threads`. */
    data class Threads(val onThread: OnThread) : Input

    /** Of `pages.artifacts`. */
    data class Artifacts(val onArtifacts: OnArtifacts) : Input

    /** Of `pages.members`. */
    data class Members(val did: Did) : Input

    /** Of `pages.worker`. */
    data class Worker(val onWorker: OnWorker) : Input

    /** Of `pages.restore`. */
    data class Restore(val onRestore: OnRestore) : Input

    /** Of `pages.computerDevices`. */
    data class ComputerDevices(val onComputerDevices: OnComputerDevices) : Input

    /** Of `pages.mail`. */
    data class Mail(val onMail: OnMail) : Input

    /** Of `pages.allComputers`. */
    data class AllComputers(val onAllComputers: OnAllComputers) : Input
}

/** Opens the page of a feature: a page that the core carries without knowing it. */
sealed interface Open {
    /** Of `pages.programs`. */
    data class Programs(val openPrograms: OpenPrograms) : Open

    /** Of `pages.run`. */
    data class Run(val openRun: OpenRun) : Open

    /** Of `pages.budgets`. */
    data object Budgets : Open

    /** Of `pages.signIns`. */
    data class SignIns(val signInsAt: SignInsAt) : Open

    /** Of `pages.secrets`. */
    data class Secrets(val openSecrets: OpenSecrets) : Open

    /** Of `pages.shells`. */
    data class Shells(val openShells: OpenShells) : Open

    /** Of `pages.verify`. */
    data class Verify(val openVerify: OpenVerify) : Open

    /** Of `pages.folders`. */
    data class Folders(val computer: ComputerKey) : Open

    /** Of `pages.history`. */
    data class History(val openHistory: OpenHistory) : Open

    /** Of `pages.profile`. */
    data class Profile(val openProfile: OpenProfile) : Open

    /** Of `pages.reach`. */
    data class Reach(val openReach: OpenReach) : Open

    /** Of `pages.hiring`. */
    data class Hiring(val openHiring: OpenHiring) : Open

    /** Of `pages.setup`. */
    data class Setup(val openSetup: OpenSetup) : Open

    /** Of `pages.journey`. */
    data class Journey(val openJourney: OpenJourney) : Open

    /** Of `pages.automations`. */
    data class Automations(val view: View) : Open

    /** Of `pages.project`. */
    data class Project(val openProject: OpenProject) : Open

    /** Of `pages.makeup`. */
    data class Makeup(val openMakeup: OpenMakeup) : Open

    /** Of `pages.makeupPreview`. */
    data class MakeupPreview(val openMakeupPreview: OpenMakeupPreview) : Open

    /** Of `pages.context`. */
    data class Context(val openContext: OpenContext) : Open

    /** Of `pages.notices`. */
    data class Notices(val openNotices: OpenNotices) : Open

    /** Of `pages.quotas`. */
    data class Quotas(val openQuotas: OpenQuotas) : Open

    /** Of `pages.panel`. */
    data class Panel(val openPanel: OpenPanel) : Open

    /** Of `pages.catalog`. */
    data class Catalog(val openCatalog: OpenCatalog) : Open

    /** Of `pages.connections`. */
    data class Connections(val connectionsAt: ConnectionsAt) : Open

    /** Of `pages.recovery`. */
    data class Recovery(val openRecovery: OpenRecovery) : Open

    /** Of `pages.threads`. */
    data class Threads(val openThread: OpenThread) : Open

    /** Of `pages.artifacts`. */
    data class Artifacts(val openArtifacts: OpenArtifacts) : Open

    /** Of `pages.members`. */
    data class Members(val open: io.cortexkit.alfonso.bridge.members.Open) : Open

    /** Of `pages.worker`. */
    data class Worker(val openWorker: OpenWorker) : Open

    /** Of `pages.restore`. */
    data class Restore(val openRestore: OpenRestore) : Open

    /** Of `pages.computerDevices`. */
    data class ComputerDevices(val openComputerDevices: OpenComputerDevices) : Open

    /** Of `pages.mail`. */
    data class Mail(val openMail: OpenMail) : Open

    /** Of `pages.allComputers`. */
    data object AllComputers : Open
}

/** The page of a feature, always whole. */
internal sealed interface Page {
    /** Of `pages.programs`. */
    data class Programs(val programsPage: ProgramsPage) : Page

    /** Of `pages.run`. */
    data class Run(val runPage: RunPage) : Page

    /** Of `pages.budgets`. */
    data class Budgets(val budgetsPage: BudgetsPage) : Page

    /** Of `pages.signIns`. */
    data class SignIns(val signInsPage: SignInsPage) : Page

    /** Of `pages.secrets`. */
    data class Secrets(val secretsPage: SecretsPage) : Page

    /** Of `pages.shells`. */
    data class Shells(val shellsPage: ShellsPage) : Page

    /** Of `pages.verify`. */
    data class Verify(val verifyPage: VerifyPage) : Page

    /** Of `pages.folders`. */
    data class Folders(val foldersPage: FoldersPage) : Page

    /** Of `pages.history`. */
    data class History(val historyPage: HistoryPage) : Page

    /** Of `pages.profile`. */
    data class Profile(val profilePage: ProfilePage) : Page

    /** Of `pages.reach`. */
    data class Reach(val reachPage: ReachPage) : Page

    /** Of `pages.hiring`. */
    data class Hiring(val hiringPage: HiringPage) : Page

    /** Of `pages.setup`. */
    data class Setup(val setupPage: SetupPage) : Page

    /** Of `pages.journey`. */
    data class Journey(val journeyPage: JourneyPage) : Page

    /** Of `pages.automations`. */
    data class Automations(val automationsPage: AutomationsPage) : Page

    /** Of `pages.project`. */
    data class Project(val projectPage: ProjectPage) : Page

    /** Of `pages.makeup`. */
    data class Makeup(val makeupPage: MakeupPage) : Page

    /** Of `pages.makeupPreview`. */
    data class MakeupPreview(val makeupPreviewPage: MakeupPreviewPage) : Page

    /** Of `pages.context`. */
    data class Context(val contextPage: ContextPage) : Page

    /** Of `pages.notices`. */
    data class Notices(val noticesPage: NoticesPage) : Page

    /** Of `pages.quotas`. */
    data class Quotas(val quotasPage: QuotasPage) : Page

    /** Of `pages.panel`. */
    data class Panel(val panelPage: PanelPage) : Page

    /** Of `pages.catalog`. */
    data class Catalog(val catalogPage: CatalogPage) : Page

    /** Of `pages.connections`. */
    data class Connections(val connectionsPage: ConnectionsPage) : Page

    /** Of `pages.recovery`. */
    data class Recovery(val recoveryPage: RecoveryPage) : Page

    /** Of `pages.threads`. */
    data class Threads(val threadsPage: ThreadsPage) : Page

    /** Of `pages.artifacts`. */
    data class Artifacts(val page: io.cortexkit.alfonso.bridge.artifacts.Page) : Page

    /** Of `pages.members`. */
    data class Members(val membersPage: MembersPage) : Page

    /** Of `pages.worker`. */
    data class Worker(val workerPage: WorkerPage) : Page

    /** Of `pages.restore`. */
    data class Restore(val restorePage: RestorePage) : Page

    /** Of `pages.computerDevices`. */
    data class ComputerDevices(val computerDevicesPage: ComputerDevicesPage) : Page

    /** Of `pages.mail`. */
    data class Mail(val mailPage: MailContent) : Page

    /** Of `pages.allComputers`. */
    data class AllComputers(val page: io.cortexkit.alfonso.bridge.computers.Page) : Page
}
