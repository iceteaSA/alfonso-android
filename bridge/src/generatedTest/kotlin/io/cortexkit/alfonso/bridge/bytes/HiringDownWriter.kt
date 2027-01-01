// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.FonsoId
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
import io.cortexkit.alfonso.bridge.flat.PairOfFonsoIdAndInHiringExists as FlatPairOfFonsoIdAndInHiringExists
import io.cortexkit.alfonso.bridge.hiring.AtWork as AtWorkOfHiring
import io.cortexkit.alfonso.bridge.hiring.Change as ChangeOfHiring
import io.cortexkit.alfonso.bridge.hiring.Ended as EndedOfHiring
import io.cortexkit.alfonso.bridge.hiring.Exists as ExistsOfHiring
import io.cortexkit.alfonso.bridge.hiring.FormPage as FormPageOfHiring
import io.cortexkit.alfonso.bridge.hiring.From as FromOfHiring
import io.cortexkit.alfonso.bridge.hiring.HirePage as HirePageOfHiring
import io.cortexkit.alfonso.bridge.hiring.InWorkspace as InWorkspaceOfHiring
import io.cortexkit.alfonso.bridge.hiring.MadeOf as MadeOfOfHiring
import io.cortexkit.alfonso.bridge.hiring.Model as ModelOfHiring
import io.cortexkit.alfonso.bridge.hiring.ModelRow as ModelRowOfHiring
import io.cortexkit.alfonso.bridge.hiring.Named as NamedOfHiring
import io.cortexkit.alfonso.bridge.hiring.NewProject as NewProjectOfHiring
import io.cortexkit.alfonso.bridge.hiring.NewWorkspace as NewWorkspaceOfHiring
import io.cortexkit.alfonso.bridge.hiring.Offers as OffersOfHiring
import io.cortexkit.alfonso.bridge.hiring.Part as PartOfHiring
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
import io.cortexkit.alfonso.bridge.hiring.Written as WrittenOfHiring

/** Each function puts one value into the buffer and returns its place there. */
internal class HiringDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inHiringProposalPage(from: ProposalPageOfHiring): Int {
        val proposed = inHiringProposed(from.proposed)
        val reason = from.reason?.let { all.words.inWordsWritten(it) } ?: 0
        val ended = from.ended?.let { inHiringEnded(it) } ?: 0
        FlatInHiringProposalPage.startInHiringProposalPage(to)
        FlatInHiringProposalPage.addProposed(to, proposed)
        FlatInHiringProposalPage.addReason(to, reason)
        FlatInHiringProposalPage.addEnded(to, ended)
        FlatInHiringProposalPage.addCanDecline(to, from.canDecline)
        return FlatInHiringProposalPage.endInHiringProposalPage(to)
    }

    fun inHiringProposed(from: ProposedOfHiring): Int = when (from) {
        is ProposedOfHiring.Hire -> {
            val toHire = inHiringToHire(from.toHire)
            FlatInHiringProposed.startInHiringProposed(to)
            FlatInHiringProposed.addVariant(to, FlatInHiringProposedVariant.Hire)
            FlatInHiringProposed.addToHire(to, toHire)
            FlatInHiringProposed.endInHiringProposed(to)
        }
        is ProposedOfHiring.Retire -> {
            val toRetire = inHiringToRetire(from.toRetire)
            FlatInHiringProposed.startInHiringProposed(to)
            FlatInHiringProposed.addVariant(to, FlatInHiringProposedVariant.Retire)
            FlatInHiringProposed.addToRetire(to, toRetire)
            FlatInHiringProposed.endInHiringProposed(to)
        }
    }

    fun inHiringToHire(from: ToHireOfHiring): Int {
        val name = text(from.name)
        val knownAs = from.knownAs?.let { text(it) } ?: 0
        val place = from.place?.let { inHiringNamed(it) } ?: 0
        val reportsTo = from.reportsTo?.let { inHiringNamed(it) } ?: 0
        val startsIn = from.startsIn?.let { text(it) } ?: 0
        val purpose = from.purpose?.let { text(it.text) } ?: 0
        val persona = from.persona?.let { inHiringPersonaShown(it) } ?: 0
        val changes = places(from.changes) { inHiringChange(it) }
        val runner = from.runner?.let { inHiringNamed(it) } ?: 0
        val model = from.model?.let { inHiringNamed(it) } ?: 0
        FlatInHiringToHire.startInHiringToHire(to)
        FlatInHiringToHire.addName(to, name)
        FlatInHiringToHire.addKnownAs(to, knownAs)
        FlatInHiringToHire.addPlace(to, place)
        FlatInHiringToHire.addIsWorkspace(to, from.isWorkspace)
        FlatInHiringToHire.addReportsTo(to, reportsTo)
        FlatInHiringToHire.addStartsIn(to, startsIn)
        FlatInHiringToHire.addPurpose(to, purpose)
        FlatInHiringToHire.addPersona(to, persona)
        FlatInHiringToHire.addChanges(to, changes)
        FlatInHiringToHire.addHidden(to, from.hidden)
        FlatInHiringToHire.addRunner(to, runner)
        FlatInHiringToHire.addModel(to, model)
        (from.canHire as? Allowed.No)?.let { present { FlatInHiringToHire.addCanHire(to, it.why.ordinal) } }
        return FlatInHiringToHire.endInHiringToHire(to)
    }

    fun inHiringNamed(from: NamedOfHiring): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        FlatInHiringNamed.startInHiringNamed(to)
        FlatInHiringNamed.addId(to, id)
        FlatInHiringNamed.addName(to, name)
        return FlatInHiringNamed.endInHiringNamed(to)
    }

    fun inHiringPersonaShown(from: PersonaShownOfHiring): Int = when (from) {
        is PersonaShownOfHiring.Known -> {
            val persona = inHiringNamed(from.persona)
            val version = from.version?.let { text(it) } ?: 0
            FlatInHiringPersonaShown.startInHiringPersonaShown(to)
            FlatInHiringPersonaShown.addVariant(to, FlatInHiringPersonaShownVariant.Known)
            FlatInHiringPersonaShown.addPersona(to, persona)
            FlatInHiringPersonaShown.addVersion(to, version)
            FlatInHiringPersonaShown.endInHiringPersonaShown(to)
        }
        is PersonaShownOfHiring.Written -> {
            val written = inHiringWritten(from.written)
            FlatInHiringPersonaShown.startInHiringPersonaShown(to)
            FlatInHiringPersonaShown.addVariant(to, FlatInHiringPersonaShownVariant.Written)
            FlatInHiringPersonaShown.addWritten(to, written)
            FlatInHiringPersonaShown.endInHiringPersonaShown(to)
        }
    }

    fun inHiringWritten(from: WrittenOfHiring): Int {
        val title = text(from.title)
        val summary = from.summary?.let { text(it.text) } ?: 0
        val basedOn = from.basedOn?.let { text(it) } ?: 0
        val parts = places(from.parts) { inHiringPart(it) }
        val files = numbers(from.files)
        FlatInHiringWritten.startInHiringWritten(to)
        FlatInHiringWritten.addTitle(to, title)
        FlatInHiringWritten.addSummary(to, summary)
        FlatInHiringWritten.addBasedOn(to, basedOn)
        FlatInHiringWritten.addParts(to, parts)
        FlatInHiringWritten.addFiles(to, files)
        return FlatInHiringWritten.endInHiringWritten(to)
    }

    fun inHiringPart(from: PartOfHiring): Int {
        val title = text(from.title)
        FlatInHiringPart.startInHiringPart(to)
        FlatInHiringPart.addKind(to, from.kind.ordinal)
        FlatInHiringPart.addTitle(to, title)
        return FlatInHiringPart.endInHiringPart(to)
    }

    fun inHiringChange(from: ChangeOfHiring): Int {
        val title = text(from.title)
        FlatInHiringChange.startInHiringChange(to)
        FlatInHiringChange.addKind(to, from.kind.ordinal)
        FlatInHiringChange.addTitle(to, title)
        FlatInHiringChange.addOn(to, from.on)
        from.delivery?.let { present { FlatInHiringChange.addDelivery(to, it.ordinal) } }
        return FlatInHiringChange.endInHiringChange(to)
    }

    fun inHiringToRetire(from: ToRetireOfHiring): Int {
        val name = text(from.name)
        val fonso = from.fonso?.let { all.views.asker(it) } ?: 0
        val atWork = inHiringAtWork(from.atWork)
        FlatInHiringToRetire.startInHiringToRetire(to)
        FlatInHiringToRetire.addName(to, name)
        FlatInHiringToRetire.addFonso(to, fonso)
        FlatInHiringToRetire.addAtWork(to, atWork)
        FlatInHiringToRetire.addCanRetire(to, from.canRetire)
        FlatInHiringToRetire.addIsReading(to, from.isReading)
        return FlatInHiringToRetire.endInHiringToRetire(to)
    }

    fun inHiringAtWork(from: AtWorkOfHiring): Int {
        val purpose = from.purpose?.let { text(it.text) } ?: 0
        val place = from.place?.let { text(it) } ?: 0
        val reportsTo = from.reportsTo?.let { text(it) } ?: 0
        FlatInHiringAtWork.startInHiringAtWork(to)
        FlatInHiringAtWork.addPurpose(to, purpose)
        FlatInHiringAtWork.addPlace(to, place)
        FlatInHiringAtWork.addIsWorkspace(to, from.isWorkspace)
        FlatInHiringAtWork.addReportsTo(to, reportsTo)
        from.isBusy?.let { present { FlatInHiringAtWork.addIsBusy(to, it) } }
        return FlatInHiringAtWork.endInHiringAtWork(to)
    }

    fun inHiringEnded(from: EndedOfHiring): Int = when (from) {
        EndedOfHiring.UnderWay -> {
            FlatInHiringEnded.startInHiringEnded(to)
            FlatInHiringEnded.addVariant(to, FlatInHiringEndedVariant.UnderWay)
            FlatInHiringEnded.endInHiringEnded(to)
        }
        is EndedOfHiring.Hired -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInHiringEnded.startInHiringEnded(to)
            FlatInHiringEnded.addVariant(to, FlatInHiringEndedVariant.Hired)
            FlatInHiringEnded.addFonso(to, fonso)
            FlatInHiringEnded.endInHiringEnded(to)
        }
        is EndedOfHiring.Declined -> {
            val reply = from.reply?.let { text(it.text) } ?: 0
            FlatInHiringEnded.startInHiringEnded(to)
            FlatInHiringEnded.addVariant(to, FlatInHiringEndedVariant.Declined)
            FlatInHiringEnded.addReply(to, reply)
            FlatInHiringEnded.endInHiringEnded(to)
        }
        is EndedOfHiring.Stopped -> {
            val code = text(from.code)
            val there = from.there?.let { pairOfFonsoIdAndInHiringExists(it) } ?: 0
            FlatInHiringEnded.startInHiringEnded(to)
            FlatInHiringEnded.addVariant(to, FlatInHiringEndedVariant.Stopped)
            FlatInHiringEnded.addCode(to, code)
            FlatInHiringEnded.addThere(to, there)
            FlatInHiringEnded.endInHiringEnded(to)
        }
        EndedOfHiring.Retired -> {
            FlatInHiringEnded.startInHiringEnded(to)
            FlatInHiringEnded.addVariant(to, FlatInHiringEndedVariant.Retired)
            FlatInHiringEnded.endInHiringEnded(to)
        }
        EndedOfHiring.WasMerged -> {
            FlatInHiringEnded.startInHiringEnded(to)
            FlatInHiringEnded.addVariant(to, FlatInHiringEndedVariant.WasMerged)
            FlatInHiringEnded.endInHiringEnded(to)
        }
        is EndedOfHiring.HasReports -> {
            val names = places(from.names) { text(it) }
            FlatInHiringEnded.startInHiringEnded(to)
            FlatInHiringEnded.addVariant(to, FlatInHiringEndedVariant.HasReports)
            FlatInHiringEnded.addNames(to, names)
            FlatInHiringEnded.endInHiringEnded(to)
        }
        EndedOfHiring.NotRetired -> {
            FlatInHiringEnded.startInHiringEnded(to)
            FlatInHiringEnded.addVariant(to, FlatInHiringEndedVariant.NotRetired)
            FlatInHiringEnded.endInHiringEnded(to)
        }
        EndedOfHiring.Closed -> {
            FlatInHiringEnded.startInHiringEnded(to)
            FlatInHiringEnded.addVariant(to, FlatInHiringEndedVariant.Closed)
            FlatInHiringEnded.endInHiringEnded(to)
        }
    }

    fun inHiringFormPage(from: FormPageOfHiring): Int {
        val place = from.place?.let { inHiringPlace(it) } ?: 0
        val workspace = from.workspace?.let { inHiringInWorkspace(it) } ?: 0
        val computer = from.computer?.let { all.views.computerName(it) } ?: 0
        val purpose = inHiringTextField(from.purpose)
        val name = inHiringTextField(from.name)
        val knownAs = from.knownAs?.let { text(it) } ?: 0
        val persona = inHiringPersonaNow(from.persona)
        val personas = places(from.personas) { inHiringPersonaRow(it) }
        val proposedPersona = from.proposedPersona?.let { text(it) } ?: 0
        val madeOf = from.madeOf?.let { inHiringMadeOf(it) } ?: 0
        val preview = from.preview?.let { inHiringPersonaPreview(it) } ?: 0
        val changes = places(from.changes) { inHiringChange(it) }
        val reportsTo = from.reportsTo?.let { inHiringReportsTo(it) } ?: 0
        val runners = places(from.runners) { inHiringRunnerRow(it) }
        val models = places(from.models) { inHiringModelRow(it) }
        val modelsEmpty = from.modelsEmpty?.let { all.programs.inProgramsModelsWhy(it) } ?: 0
        val model = from.model?.let { text(it) } ?: 0
        val creature = text(from.creature)
        val folders = places(from.folders) { text(it) }
        val hire = from.hire?.let { inHiringHirePage(it) } ?: 0
        FlatInHiringFormPage.startInHiringFormPage(to)
        FlatInHiringFormPage.addNumber(to, from.number)
        FlatInHiringFormPage.addPlace(to, place)
        FlatInHiringFormPage.addWorkspace(to, workspace)
        FlatInHiringFormPage.addComputer(to, computer)
        FlatInHiringFormPage.addPurpose(to, purpose)
        FlatInHiringFormPage.addNeedsPurpose(to, from.needsPurpose)
        FlatInHiringFormPage.addName(to, name)
        FlatInHiringFormPage.addKnownAs(to, knownAs)
        FlatInHiringFormPage.addPersona(to, persona)
        FlatInHiringFormPage.addPersonas(to, personas)
        FlatInHiringFormPage.addProposedPersona(to, proposedPersona)
        FlatInHiringFormPage.addMadeOf(to, madeOf)
        FlatInHiringFormPage.addPreview(to, preview)
        FlatInHiringFormPage.addChanges(to, changes)
        FlatInHiringFormPage.addReportsTo(to, reportsTo)
        FlatInHiringFormPage.addRunners(to, runners)
        FlatInHiringFormPage.addModels(to, models)
        FlatInHiringFormPage.addModelsEmpty(to, modelsEmpty)
        FlatInHiringFormPage.addModel(to, model)
        FlatInHiringFormPage.addCreature(to, creature)
        FlatInHiringFormPage.addHasPicture(to, from.hasPicture)
        FlatInHiringFormPage.addFolders(to, folders)
        FlatInHiringFormPage.addIsProposed(to, from.isProposed)
        (from.can as? Allowed.No)?.let { present { FlatInHiringFormPage.addCan(to, it.why.ordinal) } }
        FlatInHiringFormPage.addHire(to, hire)
        return FlatInHiringFormPage.endInHiringFormPage(to)
    }

    fun inHiringPlace(from: PlaceOfHiring): Int {
        val kind = inHiringPlaceKind(from.kind)
        val name = text(from.name)
        val workspace = inHiringInWorkspace(from.workspace)
        val folders = places(from.folders) { text(it) }
        FlatInHiringPlace.startInHiringPlace(to)
        FlatInHiringPlace.addKind(to, kind)
        FlatInHiringPlace.addName(to, name)
        FlatInHiringPlace.addWorkspace(to, workspace)
        FlatInHiringPlace.addFolders(to, folders)
        FlatInHiringPlace.addHasOwnFolder(to, from.hasOwnFolder)
        return FlatInHiringPlace.endInHiringPlace(to)
    }

    fun inHiringPlaceKind(from: PlaceKindOfHiring): Int = when (from) {
        is PlaceKindOfHiring.Project -> {
            val id = text(from.id)
            val head = from.head?.let { all.views.asker(it) } ?: 0
            FlatInHiringPlaceKind.startInHiringPlaceKind(to)
            FlatInHiringPlaceKind.addVariant(to, FlatInHiringPlaceKindVariant.Project)
            FlatInHiringPlaceKind.addId(to, id)
            FlatInHiringPlaceKind.addHead(to, head)
            FlatInHiringPlaceKind.endInHiringPlaceKind(to)
        }
        is PlaceKindOfHiring.Workspace -> {
            val id = text(from.id)
            val heads = places(from.heads) { all.views.asker(it) }
            FlatInHiringPlaceKind.startInHiringPlaceKind(to)
            FlatInHiringPlaceKind.addVariant(to, FlatInHiringPlaceKindVariant.Workspace)
            FlatInHiringPlaceKind.addId(to, id)
            FlatInHiringPlaceKind.addHeads(to, heads)
            FlatInHiringPlaceKind.endInHiringPlaceKind(to)
        }
        is PlaceKindOfHiring.New -> {
            val project = inHiringNewProject(from.project)
            val workspace = inHiringNewWorkspace(from.workspace)
            FlatInHiringPlaceKind.startInHiringPlaceKind(to)
            FlatInHiringPlaceKind.addVariant(to, FlatInHiringPlaceKindVariant.New)
            FlatInHiringPlaceKind.addProject(to, project)
            FlatInHiringPlaceKind.addWorkspace(to, workspace)
            FlatInHiringPlaceKind.endInHiringPlaceKind(to)
        }
    }

    fun inHiringNewProject(from: NewProjectOfHiring): Int = when (from) {
        is NewProjectOfHiring.Named -> {
            val name = text(from.name)
            FlatInHiringNewProject.startInHiringNewProject(to)
            FlatInHiringNewProject.addVariant(to, FlatInHiringNewProjectVariant.Named)
            FlatInHiringNewProject.addName(to, name)
            FlatInHiringNewProject.endInHiringNewProject(to)
        }
        NewProjectOfHiring.LikeTheFonso -> {
            FlatInHiringNewProject.startInHiringNewProject(to)
            FlatInHiringNewProject.addVariant(to, FlatInHiringNewProjectVariant.LikeTheFonso)
            FlatInHiringNewProject.endInHiringNewProject(to)
        }
    }

    fun inHiringNewWorkspace(from: NewWorkspaceOfHiring): Int = when (from) {
        NewWorkspaceOfHiring.Missing -> {
            FlatInHiringNewWorkspace.startInHiringNewWorkspace(to)
            FlatInHiringNewWorkspace.addVariant(to, FlatInHiringNewWorkspaceVariant.Missing)
            FlatInHiringNewWorkspace.endInHiringNewWorkspace(to)
        }
        is NewWorkspaceOfHiring.There -> {
            val id = text(from.id)
            val name = text(from.name)
            FlatInHiringNewWorkspace.startInHiringNewWorkspace(to)
            FlatInHiringNewWorkspace.addVariant(to, FlatInHiringNewWorkspaceVariant.There)
            FlatInHiringNewWorkspace.addId(to, id)
            FlatInHiringNewWorkspace.addName(to, name)
            FlatInHiringNewWorkspace.endInHiringNewWorkspace(to)
        }
        is NewWorkspaceOfHiring.Named -> {
            val name = text(from.name)
            FlatInHiringNewWorkspace.startInHiringNewWorkspace(to)
            FlatInHiringNewWorkspace.addVariant(to, FlatInHiringNewWorkspaceVariant.Named)
            FlatInHiringNewWorkspace.addName(to, name)
            FlatInHiringNewWorkspace.endInHiringNewWorkspace(to)
        }
    }

    fun inHiringInWorkspace(from: InWorkspaceOfHiring): Int = when (from) {
        InWorkspaceOfHiring.Unknown -> {
            FlatInHiringInWorkspace.startInHiringInWorkspace(to)
            FlatInHiringInWorkspace.addVariant(to, FlatInHiringInWorkspaceVariant.Unknown)
            FlatInHiringInWorkspace.endInHiringInWorkspace(to)
        }
        InWorkspaceOfHiring.Nowhere -> {
            FlatInHiringInWorkspace.startInHiringInWorkspace(to)
            FlatInHiringInWorkspace.addVariant(to, FlatInHiringInWorkspaceVariant.Nowhere)
            FlatInHiringInWorkspace.endInHiringInWorkspace(to)
        }
        is InWorkspaceOfHiring.In -> {
            val id = text(from.id)
            val name = text(from.name)
            FlatInHiringInWorkspace.startInHiringInWorkspace(to)
            FlatInHiringInWorkspace.addVariant(to, FlatInHiringInWorkspaceVariant.In)
            FlatInHiringInWorkspace.addId(to, id)
            FlatInHiringInWorkspace.addName(to, name)
            FlatInHiringInWorkspace.endInHiringInWorkspace(to)
        }
    }

    fun inHiringTextField(from: TextFieldOfHiring): Int {
        val text = text(from.text.text)
        FlatInHiringTextField.startInHiringTextField(to)
        FlatInHiringTextField.addNumber(to, from.number)
        FlatInHiringTextField.addText(to, text)
        FlatInHiringTextField.addMost(to, from.most)
        return FlatInHiringTextField.endInHiringTextField(to)
    }

    fun inHiringPersonaNow(from: PersonaNowOfHiring): Int {
        val title = from.title?.let { text(it) } ?: 0
        val itsFrom = from.from?.let { inHiringFrom(it) } ?: 0
        FlatInHiringPersonaNow.startInHiringPersonaNow(to)
        FlatInHiringPersonaNow.addTitle(to, title)
        FlatInHiringPersonaNow.addFrom(to, itsFrom)
        FlatInHiringPersonaNow.addIsProposed(to, from.isProposed)
        return FlatInHiringPersonaNow.endInHiringPersonaNow(to)
    }

    fun inHiringFrom(from: FromOfHiring): Int = when (from) {
        FromOfHiring.BuiltIn -> {
            FlatInHiringFrom.startInHiringFrom(to)
            FlatInHiringFrom.addVariant(to, FlatInHiringFromVariant.BuiltIn)
            FlatInHiringFrom.endInHiringFrom(to)
        }
        is FromOfHiring.Publisher -> {
            val name = text(from.name)
            FlatInHiringFrom.startInHiringFrom(to)
            FlatInHiringFrom.addVariant(to, FlatInHiringFromVariant.Publisher)
            FlatInHiringFrom.addName(to, name)
            FlatInHiringFrom.endInHiringFrom(to)
        }
    }

    fun inHiringPersonaRow(from: PersonaRowOfHiring): Int {
        val persona = inHiringPersonaChoice(from.persona)
        FlatInHiringPersonaRow.startInHiringPersonaRow(to)
        FlatInHiringPersonaRow.addPersona(to, persona)
        FlatInHiringPersonaRow.addIsChosen(to, from.isChosen)
        return FlatInHiringPersonaRow.endInHiringPersonaRow(to)
    }

    fun inHiringPersonaChoice(from: PersonaChoiceOfHiring): Int {
        val id = text(from.id)
        val title = text(from.title)
        val description = from.description?.let { text(it) } ?: 0
        val itsFrom = from.from?.let { inHiringFrom(it) } ?: 0
        val info = all.wire.personaInfo(from.info)
        FlatInHiringPersonaChoice.startInHiringPersonaChoice(to)
        FlatInHiringPersonaChoice.addId(to, id)
        FlatInHiringPersonaChoice.addTitle(to, title)
        FlatInHiringPersonaChoice.addDescription(to, description)
        FlatInHiringPersonaChoice.addFrom(to, itsFrom)
        FlatInHiringPersonaChoice.addInfo(to, info)
        FlatInHiringPersonaChoice.addCanBeChosen(to, from.canBeChosen)
        FlatInHiringPersonaChoice.addIsDefault(to, from.isDefault)
        return FlatInHiringPersonaChoice.endInHiringPersonaChoice(to)
    }

    fun inHiringMadeOf(from: MadeOfOfHiring): Int {
        FlatInHiringMadeOf.startInHiringMadeOf(to)
        FlatInHiringMadeOf.addCapabilities(to, from.capabilities)
        FlatInHiringMadeOf.addFlows(to, from.flows)
        from.skills?.let { present { FlatInHiringMadeOf.addSkills(to, it) } }
        return FlatInHiringMadeOf.endInHiringMadeOf(to)
    }

    fun inHiringPersonaPreview(from: PersonaPreviewOfHiring): Int {
        val selector = text(from.selector)
        val info = from.info?.let { all.wire.personaInfo(it) } ?: 0
        FlatInHiringPersonaPreview.startInHiringPersonaPreview(to)
        FlatInHiringPersonaPreview.addSelector(to, selector)
        FlatInHiringPersonaPreview.addInfo(to, info)
        return FlatInHiringPersonaPreview.endInHiringPersonaPreview(to)
    }

    fun inHiringReportsTo(from: ReportsToOfHiring): Int {
        val now = from.now?.let { text(it.text) } ?: 0
        val heads = places(from.heads) { all.views.asker(it) }
        FlatInHiringReportsTo.startInHiringReportsTo(to)
        FlatInHiringReportsTo.addNow(to, now)
        FlatInHiringReportsTo.addHeads(to, heads)
        return FlatInHiringReportsTo.endInHiringReportsTo(to)
    }

    fun inHiringRunnerRow(from: RunnerRowOfHiring): Int {
        val runner = inHiringRunner(from.runner)
        FlatInHiringRunnerRow.startInHiringRunnerRow(to)
        FlatInHiringRunnerRow.addRunner(to, runner)
        FlatInHiringRunnerRow.addIsChosen(to, from.isChosen)
        return FlatInHiringRunnerRow.endInHiringRunnerRow(to)
    }

    fun inHiringRunner(from: RunnerOfHiring): Int {
        val harness = text(from.harness)
        val name = text(from.name)
        FlatInHiringRunner.startInHiringRunner(to)
        FlatInHiringRunner.addHarness(to, harness)
        FlatInHiringRunner.addName(to, name)
        return FlatInHiringRunner.endInHiringRunner(to)
    }

    fun inHiringModelRow(from: ModelRowOfHiring): Int {
        val model = inHiringModel(from.model)
        FlatInHiringModelRow.startInHiringModelRow(to)
        FlatInHiringModelRow.addModel(to, model)
        FlatInHiringModelRow.addIsChosen(to, from.isChosen)
        return FlatInHiringModelRow.endInHiringModelRow(to)
    }

    fun inHiringModel(from: ModelOfHiring): Int {
        val provider = text(from.provider)
        val model = text(from.model)
        val name = text(from.name)
        val note = from.note?.let { text(it) } ?: 0
        FlatInHiringModel.startInHiringModel(to)
        FlatInHiringModel.addProvider(to, provider)
        FlatInHiringModel.addModel(to, model)
        FlatInHiringModel.addName(to, name)
        FlatInHiringModel.addNote(to, note)
        FlatInHiringModel.addOnlyByHand(to, from.onlyByHand)
        return FlatInHiringModel.endInHiringModel(to)
    }

    fun inHiringHirePage(from: HirePageOfHiring): Int {
        val name = text(from.name)
        val runner = inHiringNamed(from.runner)
        val model = inHiringNamed(from.model)
        val head = from.head?.let { inHiringNamed(it) } ?: 0
        val steps = from.steps?.let { ordinals(it, evenIfEmpty = true) { it.ordinal } } ?: 0
        val said = from.said?.let { inHiringSaid(it) } ?: 0
        val offers = inHiringOffers(from.offers)
        FlatInHiringHirePage.startInHiringHirePage(to)
        FlatInHiringHirePage.addName(to, name)
        FlatInHiringHirePage.addRunner(to, runner)
        FlatInHiringHirePage.addModel(to, model)
        FlatInHiringHirePage.addHead(to, head)
        FlatInHiringHirePage.addSteps(to, steps)
        FlatInHiringHirePage.addSaid(to, said)
        from.exists?.let { present { FlatInHiringHirePage.addExists(to, it.ordinal) } }
        FlatInHiringHirePage.addWaitsForComputer(to, from.waitsForComputer)
        FlatInHiringHirePage.addOffers(to, offers)
        FlatInHiringHirePage.addRests(to, from.rests)
        return FlatInHiringHirePage.endInHiringHirePage(to)
    }

    fun inHiringSaid(from: SaidOfHiring): Int = when (from) {
        SaidOfHiring.ClosingIsFine -> {
            FlatInHiringSaid.startInHiringSaid(to)
            FlatInHiringSaid.addVariant(to, FlatInHiringSaidVariant.ClosingIsFine)
            FlatInHiringSaid.endInHiringSaid(to)
        }
        is SaidOfHiring.Reason -> {
            val reason = inHiringReason(from.reason)
            FlatInHiringSaid.startInHiringSaid(to)
            FlatInHiringSaid.addVariant(to, FlatInHiringSaidVariant.Reason)
            FlatInHiringSaid.addReason(to, reason)
            FlatInHiringSaid.endInHiringSaid(to)
        }
        SaidOfHiring.Lost -> {
            FlatInHiringSaid.startInHiringSaid(to)
            FlatInHiringSaid.addVariant(to, FlatInHiringSaidVariant.Lost)
            FlatInHiringSaid.endInHiringSaid(to)
        }
        SaidOfHiring.Unreadable -> {
            FlatInHiringSaid.startInHiringSaid(to)
            FlatInHiringSaid.addVariant(to, FlatInHiringSaidVariant.Unreadable)
            FlatInHiringSaid.endInHiringSaid(to)
        }
        is SaidOfHiring.NotStored -> {
            FlatInHiringSaid.startInHiringSaid(to)
            FlatInHiringSaid.addVariant(to, FlatInHiringSaidVariant.NotStored)
            FlatInHiringSaid.addFull(to, from.full)
            FlatInHiringSaid.endInHiringSaid(to)
        }
    }

    fun inHiringReason(from: ReasonOfHiring): Int {
        val code = from.code?.let { text(it) } ?: 0
        FlatInHiringReason.startInHiringReason(to)
        FlatInHiringReason.addCode(to, code)
        FlatInHiringReason.addNameTaken(to, from.nameTaken)
        return FlatInHiringReason.endInHiringReason(to)
    }

    fun inHiringOffers(from: OffersOfHiring): Int {
        val open = from.open?.let { text(it.text) } ?: 0
        FlatInHiringOffers.startInHiringOffers(to)
        FlatInHiringOffers.addTryAgain(to, from.tryAgain)
        FlatInHiringOffers.addBack(to, from.back)
        FlatInHiringOffers.addOpen(to, open)
        return FlatInHiringOffers.endInHiringOffers(to)
    }

    private fun pairOfFonsoIdAndInHiringExists(from: Pair<FonsoId, ExistsOfHiring>): Int {
        val first = text(from.first.text)
        FlatPairOfFonsoIdAndInHiringExists.startPairOfFonsoIdAndInHiringExists(to)
        FlatPairOfFonsoIdAndInHiringExists.addFirst(to, first)
        FlatPairOfFonsoIdAndInHiringExists.addSecond(to, from.second.ordinal)
        return FlatPairOfFonsoIdAndInHiringExists.endPairOfFonsoIdAndInHiringExists(to)
    }
}
