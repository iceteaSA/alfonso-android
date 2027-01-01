// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.Asker as FlatAsker
import io.cortexkit.alfonso.bridge.flat.ComputerName as FlatComputerName
import io.cortexkit.alfonso.bridge.flat.InHiringAtWork as FlatInHiringAtWork
import io.cortexkit.alfonso.bridge.flat.InHiringChange as FlatInHiringChange
import io.cortexkit.alfonso.bridge.flat.InHiringEnded as FlatInHiringEnded
import io.cortexkit.alfonso.bridge.flat.InHiringEndedVariant as FlatInHiringEndedVariant
import io.cortexkit.alfonso.bridge.flat.InHiringFormPage as FlatInHiringFormPage
import io.cortexkit.alfonso.bridge.flat.InHiringFrom as FlatInHiringFrom
import io.cortexkit.alfonso.bridge.flat.InHiringFromVariant as FlatInHiringFromVariant
import io.cortexkit.alfonso.bridge.flat.InHiringHirePage as FlatInHiringHirePage
import io.cortexkit.alfonso.bridge.flat.InHiringInWorkspace as FlatInHiringInWorkspace
import io.cortexkit.alfonso.bridge.flat.InHiringInWorkspaceVariant as FlatInHiringInWorkspaceVariant
import io.cortexkit.alfonso.bridge.flat.InHiringMadeOf as FlatInHiringMadeOf
import io.cortexkit.alfonso.bridge.flat.InHiringModel as FlatInHiringModel
import io.cortexkit.alfonso.bridge.flat.InHiringModelRow as FlatInHiringModelRow
import io.cortexkit.alfonso.bridge.flat.InHiringNamed as FlatInHiringNamed
import io.cortexkit.alfonso.bridge.flat.InHiringNewProject as FlatInHiringNewProject
import io.cortexkit.alfonso.bridge.flat.InHiringNewProjectVariant as FlatInHiringNewProjectVariant
import io.cortexkit.alfonso.bridge.flat.InHiringNewWorkspace as FlatInHiringNewWorkspace
import io.cortexkit.alfonso.bridge.flat.InHiringNewWorkspaceVariant as FlatInHiringNewWorkspaceVariant
import io.cortexkit.alfonso.bridge.flat.InHiringOffers as FlatInHiringOffers
import io.cortexkit.alfonso.bridge.flat.InHiringPart as FlatInHiringPart
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaChoice as FlatInHiringPersonaChoice
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaNow as FlatInHiringPersonaNow
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaPreview as FlatInHiringPersonaPreview
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaRow as FlatInHiringPersonaRow
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaShown as FlatInHiringPersonaShown
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaShownVariant as FlatInHiringPersonaShownVariant
import io.cortexkit.alfonso.bridge.flat.InHiringPlace as FlatInHiringPlace
import io.cortexkit.alfonso.bridge.flat.InHiringPlaceKind as FlatInHiringPlaceKind
import io.cortexkit.alfonso.bridge.flat.InHiringPlaceKindVariant as FlatInHiringPlaceKindVariant
import io.cortexkit.alfonso.bridge.flat.InHiringProposalPage as FlatInHiringProposalPage
import io.cortexkit.alfonso.bridge.flat.InHiringProposed as FlatInHiringProposed
import io.cortexkit.alfonso.bridge.flat.InHiringProposedVariant as FlatInHiringProposedVariant
import io.cortexkit.alfonso.bridge.flat.InHiringReason as FlatInHiringReason
import io.cortexkit.alfonso.bridge.flat.InHiringReportsTo as FlatInHiringReportsTo
import io.cortexkit.alfonso.bridge.flat.InHiringRunner as FlatInHiringRunner
import io.cortexkit.alfonso.bridge.flat.InHiringRunnerRow as FlatInHiringRunnerRow
import io.cortexkit.alfonso.bridge.flat.InHiringSaid as FlatInHiringSaid
import io.cortexkit.alfonso.bridge.flat.InHiringSaidVariant as FlatInHiringSaidVariant
import io.cortexkit.alfonso.bridge.flat.InHiringTextField as FlatInHiringTextField
import io.cortexkit.alfonso.bridge.flat.InHiringToHire as FlatInHiringToHire
import io.cortexkit.alfonso.bridge.flat.InHiringToRetire as FlatInHiringToRetire
import io.cortexkit.alfonso.bridge.flat.InHiringWritten as FlatInHiringWritten
import io.cortexkit.alfonso.bridge.flat.InProgramsModelsWhy as FlatInProgramsModelsWhy
import io.cortexkit.alfonso.bridge.flat.InWordsWritten as FlatInWordsWritten
import io.cortexkit.alfonso.bridge.flat.PairOfFonsoIdAndInHiringExists as FlatPairOfFonsoIdAndInHiringExists
import io.cortexkit.alfonso.bridge.flat.PersonaInfo as FlatPersonaInfo
import io.cortexkit.alfonso.bridge.hiring.AtWork as AtWorkOfHiring
import io.cortexkit.alfonso.bridge.hiring.CannotHire as CannotHireOfHiring
import io.cortexkit.alfonso.bridge.hiring.Change as ChangeOfHiring
import io.cortexkit.alfonso.bridge.hiring.Delivery as DeliveryOfHiring
import io.cortexkit.alfonso.bridge.hiring.Ended as EndedOfHiring
import io.cortexkit.alfonso.bridge.hiring.Exists as ExistsOfHiring
import io.cortexkit.alfonso.bridge.hiring.FormPage as FormPageOfHiring
import io.cortexkit.alfonso.bridge.hiring.From as FromOfHiring
import io.cortexkit.alfonso.bridge.hiring.HirePage as HirePageOfHiring
import io.cortexkit.alfonso.bridge.hiring.InWorkspace as InWorkspaceOfHiring
import io.cortexkit.alfonso.bridge.hiring.MadeOf as MadeOfOfHiring
import io.cortexkit.alfonso.bridge.hiring.Mark as MarkOfHiring
import io.cortexkit.alfonso.bridge.hiring.Model as ModelOfHiring
import io.cortexkit.alfonso.bridge.hiring.ModelRow as ModelRowOfHiring
import io.cortexkit.alfonso.bridge.hiring.Named as NamedOfHiring
import io.cortexkit.alfonso.bridge.hiring.NewProject as NewProjectOfHiring
import io.cortexkit.alfonso.bridge.hiring.NewWorkspace as NewWorkspaceOfHiring
import io.cortexkit.alfonso.bridge.hiring.NotYet as NotYetOfHiring
import io.cortexkit.alfonso.bridge.hiring.Offers as OffersOfHiring
import io.cortexkit.alfonso.bridge.hiring.Part as PartOfHiring
import io.cortexkit.alfonso.bridge.hiring.PartKind as PartKindOfHiring
import io.cortexkit.alfonso.bridge.hiring.PersonaChoice as PersonaChoiceOfHiring
import io.cortexkit.alfonso.bridge.hiring.PersonaNow as PersonaNowOfHiring
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview as PersonaPreviewOfHiring
import io.cortexkit.alfonso.bridge.hiring.PersonaRow as PersonaRowOfHiring
import io.cortexkit.alfonso.bridge.hiring.PersonaShown as PersonaShownOfHiring
import io.cortexkit.alfonso.bridge.hiring.Place as PlaceOfHiring
import io.cortexkit.alfonso.bridge.hiring.PlaceKind as PlaceKindOfHiring
import io.cortexkit.alfonso.bridge.hiring.ProposalPage as ProposalPageOfHiring
import io.cortexkit.alfonso.bridge.hiring.Proposed as ProposedOfHiring
import io.cortexkit.alfonso.bridge.hiring.Reason as ReasonOfHiring
import io.cortexkit.alfonso.bridge.hiring.ReportsTo as ReportsToOfHiring
import io.cortexkit.alfonso.bridge.hiring.Runner as RunnerOfHiring
import io.cortexkit.alfonso.bridge.hiring.RunnerRow as RunnerRowOfHiring
import io.cortexkit.alfonso.bridge.hiring.Said as SaidOfHiring
import io.cortexkit.alfonso.bridge.hiring.TextField as TextFieldOfHiring
import io.cortexkit.alfonso.bridge.hiring.ToHire as ToHireOfHiring
import io.cortexkit.alfonso.bridge.hiring.ToRetire as ToRetireOfHiring
import io.cortexkit.alfonso.bridge.hiring.Words as WordsOfHiring
import io.cortexkit.alfonso.bridge.hiring.Written as WrittenOfHiring

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class HiringReader(private val all: DownReader) {
    private val inHiringEndedStoppedThere = FlatPairOfFonsoIdAndInHiringExists()
    private val inHiringFormPageChanges = FlatInHiringChange()
    private val inHiringFormPageComputer = FlatComputerName()
    private val inHiringFormPageHire = FlatInHiringHirePage()
    private val inHiringFormPageMadeOf = FlatInHiringMadeOf()
    private val inHiringFormPageModels = FlatInHiringModelRow()
    private val inHiringFormPageModelsEmpty = FlatInProgramsModelsWhy()
    private val inHiringFormPageName = FlatInHiringTextField()
    private val inHiringFormPagePersona = FlatInHiringPersonaNow()
    private val inHiringFormPagePersonas = FlatInHiringPersonaRow()
    private val inHiringFormPagePlace = FlatInHiringPlace()
    private val inHiringFormPagePreview = FlatInHiringPersonaPreview()
    private val inHiringFormPagePurpose = FlatInHiringTextField()
    private val inHiringFormPageReportsTo = FlatInHiringReportsTo()
    private val inHiringFormPageRunners = FlatInHiringRunnerRow()
    private val inHiringFormPageWorkspace = FlatInHiringInWorkspace()
    private val inHiringHirePageHead = FlatInHiringNamed()
    private val inHiringHirePageModel = FlatInHiringNamed()
    private val inHiringHirePageOffers = FlatInHiringOffers()
    private val inHiringHirePageRunner = FlatInHiringNamed()
    private val inHiringHirePageSaid = FlatInHiringSaid()
    private val inHiringModelRowModel = FlatInHiringModel()
    private val inHiringPersonaChoiceFrom = FlatInHiringFrom()
    private val inHiringPersonaChoiceInfo = FlatPersonaInfo()
    private val inHiringPersonaNowFrom = FlatInHiringFrom()
    private val inHiringPersonaPreviewInfo = FlatPersonaInfo()
    private val inHiringPersonaRowPersona = FlatInHiringPersonaChoice()
    private val inHiringPersonaShownKnownPersona = FlatInHiringNamed()
    private val inHiringPersonaShownWrittenWritten = FlatInHiringWritten()
    private val inHiringPlaceKind = FlatInHiringPlaceKind()
    private val inHiringPlaceKindNewProject = FlatInHiringNewProject()
    private val inHiringPlaceKindNewWorkspace = FlatInHiringNewWorkspace()
    private val inHiringPlaceKindProjectHead = FlatAsker()
    private val inHiringPlaceKindWorkspaceHeads = FlatAsker()
    private val inHiringPlaceWorkspace = FlatInHiringInWorkspace()
    private val inHiringProposalPageEnded = FlatInHiringEnded()
    private val inHiringProposalPageProposed = FlatInHiringProposed()
    private val inHiringProposalPageReason = FlatInWordsWritten()
    private val inHiringProposedHireToHire = FlatInHiringToHire()
    private val inHiringProposedRetireToRetire = FlatInHiringToRetire()
    private val inHiringReportsToHeads = FlatAsker()
    private val inHiringRunnerRowRunner = FlatInHiringRunner()
    private val inHiringSaidReasonReason = FlatInHiringReason()
    private val inHiringToHireChanges = FlatInHiringChange()
    private val inHiringToHireModel = FlatInHiringNamed()
    private val inHiringToHirePersona = FlatInHiringPersonaShown()
    private val inHiringToHirePlace = FlatInHiringNamed()
    private val inHiringToHireReportsTo = FlatInHiringNamed()
    private val inHiringToHireRunner = FlatInHiringNamed()
    private val inHiringToRetireAtWork = FlatInHiringAtWork()
    private val inHiringToRetireFonso = FlatAsker()
    private val inHiringWrittenParts = FlatInHiringPart()

    fun inHiringProposalPage(from: FlatInHiringProposalPage): ProposalPageOfHiring = ProposalPageOfHiring(
        proposed = inHiringProposed(from.proposed(inHiringProposalPageProposed)),
        reason = from.reason(inHiringProposalPageReason)?.let { all.words.inWordsWritten(it) },
        ended = from.ended(inHiringProposalPageEnded)?.let { inHiringEnded(it) },
        canDecline = from.canDecline(),
    )

    fun inHiringProposed(from: FlatInHiringProposed): ProposedOfHiring = when (val variant = from.variant()) {
        FlatInHiringProposedVariant.Hire -> ProposedOfHiring.Hire(toHire = inHiringToHire(from.toHire(inHiringProposedHireToHire)))
        FlatInHiringProposedVariant.Retire -> ProposedOfHiring.Retire(
            toRetire = inHiringToRetire(from.toRetire(inHiringProposedRetireToRetire)),
        )
        else -> throw BadBytes("ProposedOfHiring $variant")
    }

    fun inHiringToHire(from: FlatInHiringToHire): ToHireOfHiring = ToHireOfHiring(
        name = from.name(),
        knownAs = from.knownAs(),
        place = from.place(inHiringToHirePlace)?.let { inHiringNamed(it) },
        isWorkspace = from.isWorkspace(),
        reportsTo = from.reportsTo(inHiringToHireReportsTo)?.let { inHiringNamed(it) },
        startsIn = from.startsIn(),
        purpose = from.purpose()?.let { WordsOfHiring(it) },
        persona = from.persona(inHiringToHirePersona)?.let { inHiringPersonaShown(it) },
        changes = list(from.changesLength()) { inHiringChange(from.changes(inHiringToHireChanges, it)) },
        hidden = from.hidden(),
        runner = from.runner(inHiringToHireRunner)?.let { inHiringNamed(it) },
        model = from.model(inHiringToHireModel)?.let { inHiringNamed(it) },
        canHire = (if (from.hasCanHire()) inHiringCannotHire(from.canHire()) else null)?.let { Allowed.No(it) } ?: Allowed.Yes,
    )

    fun inHiringNamed(from: FlatInHiringNamed): NamedOfHiring = NamedOfHiring(
        id = from.id(),
        name = from.name(),
    )

    fun inHiringPersonaShown(from: FlatInHiringPersonaShown): PersonaShownOfHiring = when (val variant = from.variant()) {
        FlatInHiringPersonaShownVariant.Known -> PersonaShownOfHiring.Known(
            persona = inHiringNamed(from.persona(inHiringPersonaShownKnownPersona)),
            version = from.version(),
        )
        FlatInHiringPersonaShownVariant.Written -> PersonaShownOfHiring.Written(
            written = inHiringWritten(from.written(inHiringPersonaShownWrittenWritten)),
        )
        else -> throw BadBytes("PersonaShownOfHiring $variant")
    }

    fun inHiringWritten(from: FlatInHiringWritten): WrittenOfHiring = WrittenOfHiring(
        title = from.title(),
        summary = from.summary()?.let { WordsOfHiring(it) },
        basedOn = from.basedOn(),
        parts = list(from.partsLength()) { inHiringPart(from.parts(inHiringWrittenParts, it)) },
        files = list(from.filesLength()) { from.files(it) },
    )

    fun inHiringPart(from: FlatInHiringPart): PartOfHiring = PartOfHiring(
        kind = inHiringPartKind(from.kind()),
        title = from.title(),
    )

    fun inHiringPartKind(number: Int): PartKindOfHiring = PartKindOfHiring.entries[number]

    fun inHiringChange(from: FlatInHiringChange): ChangeOfHiring = ChangeOfHiring(
        kind = inHiringPartKind(from.kind()),
        title = from.title(),
        on = from.on(),
        delivery = if (from.hasDelivery()) inHiringDelivery(from.delivery()) else null,
    )

    fun inHiringDelivery(number: Int): DeliveryOfHiring = DeliveryOfHiring.entries[number]

    fun inHiringCannotHire(number: Int): CannotHireOfHiring = CannotHireOfHiring.entries[number]

    fun inHiringToRetire(from: FlatInHiringToRetire): ToRetireOfHiring = ToRetireOfHiring(
        name = from.name(),
        fonso = from.fonso(inHiringToRetireFonso)?.let { all.views.asker(it) },
        atWork = inHiringAtWork(from.atWork(inHiringToRetireAtWork)),
        canRetire = from.canRetire(),
        isReading = from.isReading(),
    )

    fun inHiringAtWork(from: FlatInHiringAtWork): AtWorkOfHiring = AtWorkOfHiring(
        purpose = from.purpose()?.let { WordsOfHiring(it) },
        place = from.place(),
        isWorkspace = from.isWorkspace(),
        reportsTo = from.reportsTo(),
        isBusy = if (from.hasIsBusy()) from.isBusy() else null,
    )

    fun inHiringEnded(from: FlatInHiringEnded): EndedOfHiring = when (val variant = from.variant()) {
        FlatInHiringEndedVariant.UnderWay -> EndedOfHiring.UnderWay
        FlatInHiringEndedVariant.Hired -> EndedOfHiring.Hired(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInHiringEndedVariant.Declined -> EndedOfHiring.Declined(reply = from.reply()?.let { WordsOfHiring(it) })
        FlatInHiringEndedVariant.Stopped -> EndedOfHiring.Stopped(
            code = from.code(),
            there = from.there(inHiringEndedStoppedThere)?.let { pairOfFonsoIdAndInHiringExists(it) },
        )
        FlatInHiringEndedVariant.Retired -> EndedOfHiring.Retired
        FlatInHiringEndedVariant.WasMerged -> EndedOfHiring.WasMerged
        FlatInHiringEndedVariant.HasReports -> EndedOfHiring.HasReports(names = list(from.namesLength()) { from.names(it) })
        FlatInHiringEndedVariant.NotRetired -> EndedOfHiring.NotRetired
        FlatInHiringEndedVariant.Closed -> EndedOfHiring.Closed
        else -> throw BadBytes("EndedOfHiring $variant")
    }

    fun inHiringExists(number: Int): ExistsOfHiring = ExistsOfHiring.entries[number]

    fun inHiringFormPage(from: FlatInHiringFormPage): FormPageOfHiring = FormPageOfHiring(
        number = from.number(),
        place = from.place(inHiringFormPagePlace)?.let { inHiringPlace(it) },
        workspace = from.workspace(inHiringFormPageWorkspace)?.let { inHiringInWorkspace(it) },
        computer = from.computer(inHiringFormPageComputer)?.let { all.views.computerName(it) },
        purpose = inHiringTextField(from.purpose(inHiringFormPagePurpose)),
        needsPurpose = from.needsPurpose(),
        name = inHiringTextField(from.name(inHiringFormPageName)),
        knownAs = from.knownAs(),
        persona = inHiringPersonaNow(from.persona(inHiringFormPagePersona)),
        personas = list(from.personasLength()) { inHiringPersonaRow(from.personas(inHiringFormPagePersonas, it)) },
        proposedPersona = from.proposedPersona(),
        madeOf = from.madeOf(inHiringFormPageMadeOf)?.let { inHiringMadeOf(it) },
        preview = from.preview(inHiringFormPagePreview)?.let { inHiringPersonaPreview(it) },
        changes = list(from.changesLength()) { inHiringChange(from.changes(inHiringFormPageChanges, it)) },
        reportsTo = from.reportsTo(inHiringFormPageReportsTo)?.let { inHiringReportsTo(it) },
        runners = list(from.runnersLength()) { inHiringRunnerRow(from.runners(inHiringFormPageRunners, it)) },
        models = list(from.modelsLength()) { inHiringModelRow(from.models(inHiringFormPageModels, it)) },
        modelsEmpty = from.modelsEmpty(inHiringFormPageModelsEmpty)?.let { all.programs.inProgramsModelsWhy(it) },
        model = from.model(),
        creature = from.creature(),
        hasPicture = from.hasPicture(),
        folders = list(from.foldersLength()) { from.folders(it) },
        isProposed = from.isProposed(),
        can = (if (from.hasCan()) inHiringNotYet(from.can()) else null)?.let { Allowed.No(it) } ?: Allowed.Yes,
        hire = from.hire(inHiringFormPageHire)?.let { inHiringHirePage(it) },
    )

    fun inHiringPlace(from: FlatInHiringPlace): PlaceOfHiring = PlaceOfHiring(
        kind = inHiringPlaceKind(from.kind(inHiringPlaceKind)),
        name = from.name(),
        workspace = inHiringInWorkspace(from.workspace(inHiringPlaceWorkspace)),
        folders = list(from.foldersLength()) { from.folders(it) },
        hasOwnFolder = from.hasOwnFolder(),
    )

    fun inHiringPlaceKind(from: FlatInHiringPlaceKind): PlaceKindOfHiring = when (val variant = from.variant()) {
        FlatInHiringPlaceKindVariant.Project -> PlaceKindOfHiring.Project(
            id = from.id(),
            head = from.head(inHiringPlaceKindProjectHead)?.let { all.views.asker(it) },
        )
        FlatInHiringPlaceKindVariant.Workspace -> PlaceKindOfHiring.Workspace(
            id = from.id(),
            heads = list(from.headsLength()) { all.views.asker(from.heads(inHiringPlaceKindWorkspaceHeads, it)) },
        )
        FlatInHiringPlaceKindVariant.New -> PlaceKindOfHiring.New(
            project = inHiringNewProject(from.project(inHiringPlaceKindNewProject)),
            workspace = inHiringNewWorkspace(from.workspace(inHiringPlaceKindNewWorkspace)),
        )
        else -> throw BadBytes("PlaceKindOfHiring $variant")
    }

    fun inHiringNewProject(from: FlatInHiringNewProject): NewProjectOfHiring = when (val variant = from.variant()) {
        FlatInHiringNewProjectVariant.Named -> NewProjectOfHiring.Named(name = from.name())
        FlatInHiringNewProjectVariant.LikeTheFonso -> NewProjectOfHiring.LikeTheFonso
        else -> throw BadBytes("NewProjectOfHiring $variant")
    }

    fun inHiringNewWorkspace(from: FlatInHiringNewWorkspace): NewWorkspaceOfHiring = when (val variant = from.variant()) {
        FlatInHiringNewWorkspaceVariant.Missing -> NewWorkspaceOfHiring.Missing
        FlatInHiringNewWorkspaceVariant.There -> NewWorkspaceOfHiring.There(id = from.id(), name = from.name())
        FlatInHiringNewWorkspaceVariant.Named -> NewWorkspaceOfHiring.Named(name = from.name())
        else -> throw BadBytes("NewWorkspaceOfHiring $variant")
    }

    fun inHiringInWorkspace(from: FlatInHiringInWorkspace): InWorkspaceOfHiring = when (val variant = from.variant()) {
        FlatInHiringInWorkspaceVariant.Unknown -> InWorkspaceOfHiring.Unknown
        FlatInHiringInWorkspaceVariant.Nowhere -> InWorkspaceOfHiring.Nowhere
        FlatInHiringInWorkspaceVariant.In -> InWorkspaceOfHiring.In(id = from.id(), name = from.name())
        else -> throw BadBytes("InWorkspaceOfHiring $variant")
    }

    fun inHiringTextField(from: FlatInHiringTextField): TextFieldOfHiring = TextFieldOfHiring(
        number = from.number(),
        text = WordsOfHiring(from.text()),
        most = from.most(),
    )

    fun inHiringPersonaNow(from: FlatInHiringPersonaNow): PersonaNowOfHiring = PersonaNowOfHiring(
        title = from.title(),
        from = from.from(inHiringPersonaNowFrom)?.let { inHiringFrom(it) },
        isProposed = from.isProposed(),
    )

    fun inHiringFrom(from: FlatInHiringFrom): FromOfHiring = when (val variant = from.variant()) {
        FlatInHiringFromVariant.BuiltIn -> FromOfHiring.BuiltIn
        FlatInHiringFromVariant.Publisher -> FromOfHiring.Publisher(name = from.name())
        else -> throw BadBytes("FromOfHiring $variant")
    }

    fun inHiringPersonaRow(from: FlatInHiringPersonaRow): PersonaRowOfHiring = PersonaRowOfHiring(
        persona = inHiringPersonaChoice(from.persona(inHiringPersonaRowPersona)),
        isChosen = from.isChosen(),
    )

    fun inHiringPersonaChoice(from: FlatInHiringPersonaChoice): PersonaChoiceOfHiring = PersonaChoiceOfHiring(
        id = from.id(),
        title = from.title(),
        description = from.description(),
        from = from.from(inHiringPersonaChoiceFrom)?.let { inHiringFrom(it) },
        info = all.wire.personaInfo(from.info(inHiringPersonaChoiceInfo)),
        canBeChosen = from.canBeChosen(),
        isDefault = from.isDefault(),
    )

    fun inHiringMadeOf(from: FlatInHiringMadeOf): MadeOfOfHiring = MadeOfOfHiring(
        capabilities = from.capabilities(),
        flows = from.flows(),
        skills = if (from.hasSkills()) from.skills() else null,
    )

    fun inHiringPersonaPreview(from: FlatInHiringPersonaPreview): PersonaPreviewOfHiring = PersonaPreviewOfHiring(
        selector = from.selector(),
        info = from.info(inHiringPersonaPreviewInfo)?.let { all.wire.personaInfo(it) },
    )

    fun inHiringReportsTo(from: FlatInHiringReportsTo): ReportsToOfHiring = ReportsToOfHiring(
        now = from.now()?.let { FonsoId(it) },
        heads = list(from.headsLength()) { all.views.asker(from.heads(inHiringReportsToHeads, it)) },
    )

    fun inHiringRunnerRow(from: FlatInHiringRunnerRow): RunnerRowOfHiring = RunnerRowOfHiring(
        runner = inHiringRunner(from.runner(inHiringRunnerRowRunner)),
        isChosen = from.isChosen(),
    )

    fun inHiringRunner(from: FlatInHiringRunner): RunnerOfHiring = RunnerOfHiring(
        harness = from.harness(),
        name = from.name(),
    )

    fun inHiringModelRow(from: FlatInHiringModelRow): ModelRowOfHiring = ModelRowOfHiring(
        model = inHiringModel(from.model(inHiringModelRowModel)),
        isChosen = from.isChosen(),
    )

    fun inHiringModel(from: FlatInHiringModel): ModelOfHiring = ModelOfHiring(
        provider = from.provider(),
        model = from.model(),
        name = from.name(),
        note = from.note(),
        onlyByHand = from.onlyByHand(),
    )

    fun inHiringNotYet(number: Int): NotYetOfHiring = NotYetOfHiring.entries[number]

    fun inHiringHirePage(from: FlatInHiringHirePage): HirePageOfHiring = HirePageOfHiring(
        name = from.name(),
        runner = inHiringNamed(from.runner(inHiringHirePageRunner)),
        model = inHiringNamed(from.model(inHiringHirePageModel)),
        head = from.head(inHiringHirePageHead)?.let { inHiringNamed(it) },
        steps = if (from.stepsVector() == null) null else list(from.stepsLength()) { inHiringMark(from.steps(it)) },
        said = from.said(inHiringHirePageSaid)?.let { inHiringSaid(it) },
        exists = if (from.hasExists()) inHiringExists(from.exists()) else null,
        waitsForComputer = from.waitsForComputer(),
        offers = inHiringOffers(from.offers(inHiringHirePageOffers)),
        rests = from.rests(),
    )

    fun inHiringMark(number: Int): MarkOfHiring = MarkOfHiring.entries[number]

    fun inHiringSaid(from: FlatInHiringSaid): SaidOfHiring = when (val variant = from.variant()) {
        FlatInHiringSaidVariant.ClosingIsFine -> SaidOfHiring.ClosingIsFine
        FlatInHiringSaidVariant.Reason -> SaidOfHiring.Reason(reason = inHiringReason(from.reason(inHiringSaidReasonReason)))
        FlatInHiringSaidVariant.Lost -> SaidOfHiring.Lost
        FlatInHiringSaidVariant.Unreadable -> SaidOfHiring.Unreadable
        FlatInHiringSaidVariant.NotStored -> SaidOfHiring.NotStored(full = from.full())
        else -> throw BadBytes("SaidOfHiring $variant")
    }

    fun inHiringReason(from: FlatInHiringReason): ReasonOfHiring = ReasonOfHiring(
        code = from.code(),
        nameTaken = from.nameTaken(),
    )

    fun inHiringOffers(from: FlatInHiringOffers): OffersOfHiring = OffersOfHiring(
        tryAgain = from.tryAgain(),
        back = from.back(),
        open = from.open()?.let { FonsoId(it) },
    )

    private fun pairOfFonsoIdAndInHiringExists(from: FlatPairOfFonsoIdAndInHiringExists) = Pair(FonsoId(from.first()), inHiringExists(from.second()))
}
