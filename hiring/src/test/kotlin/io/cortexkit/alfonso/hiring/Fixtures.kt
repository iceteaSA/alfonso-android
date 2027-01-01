package io.cortexkit.alfonso.hiring

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.PersonaSource
import io.cortexkit.alfonso.bridge.SavedForm
import io.cortexkit.alfonso.bridge.features.ComputerOfPlaces
import io.cortexkit.alfonso.bridge.features.ComputerToPick
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.LookRow
import io.cortexkit.alfonso.bridge.features.LooksPage
import io.cortexkit.alfonso.bridge.features.Picker
import io.cortexkit.alfonso.bridge.features.PickerPage
import io.cortexkit.alfonso.bridge.features.PickerRow
import io.cortexkit.alfonso.bridge.features.PickerSection
import io.cortexkit.alfonso.bridge.features.Picks
import io.cortexkit.alfonso.bridge.features.PlaceRows
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.FormPage
import io.cortexkit.alfonso.bridge.hiring.From
import io.cortexkit.alfonso.bridge.hiring.InWorkspace
import io.cortexkit.alfonso.bridge.hiring.MadeOf
import io.cortexkit.alfonso.bridge.hiring.Model
import io.cortexkit.alfonso.bridge.hiring.ModelRow
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.PersonaChoice
import io.cortexkit.alfonso.bridge.hiring.PersonaNow
import io.cortexkit.alfonso.bridge.hiring.PersonaRow
import io.cortexkit.alfonso.bridge.hiring.Place
import io.cortexkit.alfonso.bridge.hiring.PlaceKind
import io.cortexkit.alfonso.bridge.hiring.ReportsTo
import io.cortexkit.alfonso.bridge.hiring.Runner
import io.cortexkit.alfonso.bridge.hiring.RunnerRow
import io.cortexkit.alfonso.bridge.hiring.TextField
import io.cortexkit.alfonso.bridge.hiring.Words
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence

internal val studio = ComputerKey("studio")
internal val studioName = ComputerName("studio", null)
internal val face = Face("sample", null)
internal val juniper = Asker(FonsoId("juniper"), "Juniper", face)
private val harbour = InWorkspace.In("harbour", "Harbour")
internal val project = Place(PlaceKind.Project("harbour-walk", juniper), "Harbour walk", harbour, listOf("~/harbour-walk"), hasOwnFolder = false)
internal val withoutHead = Place(PlaceKind.Project("lighthouse", null), "Lighthouse", InWorkspace.Nowhere, emptyList(), hasOwnFolder = true)
internal val workspace = Place(PlaceKind.Workspace("harbour", listOf(juniper)), "Harbour", harbour, listOf("~/harbour"), hasOwnFolder = false)

internal val attic = ComputerToPick(ComputerKey("attic"), ComputerName("attic", null), false)
private val here = ComputerToPick(studio, studioName, true)

/** The form with this place on it. */
internal fun HiringAt.Form.at(where: Place, computers: List<ComputerToPick> = listOf(here)) = copy(
    form = form.copy(
        place = where, workspace = where.workspace, folders = where.folders, needsPurpose = (where.kind as? PlaceKind.Project)?.head != null,
        reportsTo = (where.kind as? PlaceKind.Workspace)?.let { ReportsTo(null, it.heads) },
    ),
    place = place.copy(workspace = where.workspace, computers = computers),
)

/** The form as the plus opens it. Nothing is picked, so no computer can be asked for its models. */
internal val HiringAt.Form.withoutPlace get() = copy(
    form = form.copy(
        place = null, workspace = null, computer = null, folders = emptyList(), needsPurpose = false, can = Allowed.No(NotYet.PlaceMissing), personas = emptyList(),
        persona = PersonaNow(null, null, false), madeOf = null, runners = emptyList(), models = emptyList(), model = null,
        name = form.name.copy(text = Words("")), purpose = form.purpose.copy(text = Words("")),
    ),
    place = PlaceRows(canChange = true, workspace = null, showsComputer = false, computers = emptyList(), newProject = null, newWorkspace = null, register = null, projectNote = null), computer = null,
)

/** Words of the app that the core puts together. */
internal fun words(text: String) = Sentence(Language.English, listOf(Piece.Words(text)))

private fun projectRow(id: String, title: String, detail: String?, head: FonsoId? = null, isChosen: Boolean = false, showsDetail: Boolean = false) =
    PickerRow(words(title), detail?.let(::words), showsDetail, isChosen, Picks.Project(id), head)

private const val JOINS = "Has a head: the new Fonso joins under Juniper"
private const val BECOMES = "No head yet: the new Fonso becomes its head"
private val read = listOf(ComputerOfPlaces(studio, studioName, ReadNow.Yes, false))

internal fun projects(typed: String = "", computers: List<ComputerOfPlaces> = read, sections: List<PickerSection>? = null, line: String? = null) = PickerPage(
    Picker.Project, typed, words("Pick a project"), line?.let(::words),
    sections ?: listOf(
        PickerSection(words("Harbour"), listOf(
            projectRow("boats", "Boats", JOINS, juniper.fonso),
            projectRow("harbour-walk", "Harbour walk", JOINS, juniper.fonso, isChosen = true),
        )),
        PickerSection(words("Other projects"), listOf(
            projectRow("garden", "Garden", BECOMES),
            projectRow("letters-1", "Letters", "In Home, no head yet: the new Fonso becomes its head", showsDetail = true),
            projectRow("letters-2", "Letters", "In no workspace, no head yet: the new Fonso becomes its head", showsDetail = true),
            projectRow("lighthouse", "Lighthouse", BECOMES),
        )),
    ),
    computers,
)

internal val searched = projects("har", sections = listOf(PickerSection(words("Projects"), listOf(
    projectRow("harbour-walk", "Harbour walk", JOINS, juniper.fonso, isChosen = true, showsDetail = true),
    projectRow("lighthouse", "Repairs at the harbour", BECOMES, showsDetail = true),
))))

internal fun workspaces(typed: String = "") = PickerPage(
    Picker.Workspace, typed, words("Pick a workspace"), null,
    listOf(
        PickerSection(null, listOf(
            PickerRow(words("Harbour"), words("2 projects"), true, true, Picks.Workspace("harbour"), null),
            PickerRow(words("Home"), words("1 project"), true, false, Picks.Workspace("home"), null),
            PickerRow(words("No workspace"), words("3 projects"), true, false, Picks.Workspace(null), null),
        )),
        PickerSection(null, listOf(
            PickerRow(words("Head of Harbour"), words("Leads every project in Harbour, reports to you"), true, false, Picks.WorkspaceHead("harbour"), null),
        )),
    ).filter { typed.isEmpty() },
    read,
)

internal fun computer(name: String, read: ReadNow, cannotHire: Boolean = false) = ComputerOfPlaces(ComputerKey(name), ComputerName(name, null), read, cannotHire)

/** What the library offers, in its order. */
internal val kinds = listOf("wild", "wild-plus", "sprouts", "pixel-critters", "knitted-toys", "small-robots", "drawn-heads", "folded-paper").map { "creature.$it" }

/** The page on which the look is picked, over the form. Like the core, it knows each kind of one genome by another name. */
internal fun HiringAt.Form.picksLook(chosen: String = "creature.knitted-toys", genome: String = "one", all: List<String> = kinds, face: Face = this.creature) = copy(
    form = form.copy(creature = "$genome $chosen"),
    looks = LooksPage(face, all.map { LookRow(it, "$genome $it", face, it == chosen) }),
)

internal val form = HiringAt.Form(
    purposeForm = "sample-form",
    form = FormPage(
        number = 71, place = project, workspace = project.workspace, computer = studioName,
        purpose = TextField(3, Words("Letters about the walk: reads each new one, answers the visitor, and brings changes for the handout to Juniper."), 500),
        needsPurpose = true, name = TextField(5, Words("Harbour-letters"), 24), knownAs = null,
        persona = PersonaNow("SWE head", From.BuiltIn, false),
        personas = listOf(PersonaRow(PersonaChoice("swe-head", "SWE head", null, From.BuiltIn, PersonaInfo("SWE head", PersonaSource.BuiltIn), true, true), true)),
        proposedPersona = null, madeOf = MadeOf(24, 3, 2), preview = null, changes = emptyList(), reportsTo = null,
        runners = listOf(RunnerRow(Runner("broca", "Model Runner"), true)),
        models = listOf(ModelRow(Model("anthropic", "opus", "Claude Opus 5.6", "Anthropic · Claude subscription", false), true)), modelsEmpty = null,
        model = "Claude Opus 5.6", creature = "creature-fingerprint", hasPicture = true, folders = project.folders,
        isProposed = false, can = Allowed.Yes, hire = null,
    ),
    place = PlaceRows(canChange = true, workspace = project.workspace, showsComputer = true, computers = listOf(here), newProject = null, newWorkspace = null, register = null, projectNote = null), picker = null,
    creature = face, looks = null, models = ReadNow.Yes, modelsTrouble = null, computer = studio, saved = SavedForm(Bytes(byteArrayOf(1, 2, 3))),
)
