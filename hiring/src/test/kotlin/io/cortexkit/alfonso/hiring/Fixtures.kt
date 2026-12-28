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
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.PlacesPage
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.AlsoOn
import io.cortexkit.alfonso.bridge.hiring.FormPage
import io.cortexkit.alfonso.bridge.hiring.From
import io.cortexkit.alfonso.bridge.hiring.MadeOf
import io.cortexkit.alfonso.bridge.hiring.Model
import io.cortexkit.alfonso.bridge.hiring.ModelRow
import io.cortexkit.alfonso.bridge.hiring.PersonaChoice
import io.cortexkit.alfonso.bridge.hiring.PersonaNow
import io.cortexkit.alfonso.bridge.hiring.PersonaRow
import io.cortexkit.alfonso.bridge.hiring.Place
import io.cortexkit.alfonso.bridge.hiring.PlaceKind
import io.cortexkit.alfonso.bridge.hiring.PlaceRow
import io.cortexkit.alfonso.bridge.hiring.Runner
import io.cortexkit.alfonso.bridge.hiring.RunnerRow
import io.cortexkit.alfonso.bridge.hiring.TextField
import io.cortexkit.alfonso.bridge.hiring.Words

internal val studio = ComputerKey("studio")
internal val studioName = ComputerName("studio", null)
internal val face = Face("sample", null)
internal val juniper = Asker(FonsoId("juniper"), "Juniper", face)
internal val project = Place(PlaceKind.Project("harbour-walk", juniper), "Harbour walk", listOf("/Users/mila/harbour-walk"))
internal val workspace = Place(PlaceKind.Workspace("harbour", listOf(juniper)), "Harbour", listOf("/Users/mila/harbour"))
internal val places = PlacesPage(
    listOf(
        PlaceRow(project, studio, studioName, true, emptyList()),
        PlaceRow(Place(PlaceKind.Project("garden", Asker(FonsoId("moss"), "Moss", face)), "Garden", emptyList()),
            ComputerKey("home-pc"), ComputerName("home-pc", null), true, emptyList()),
        PlaceRow(workspace, studio, studioName, true, listOf(AlsoOn("attic", true))),
        PlaceRow(Place(PlaceKind.Workspace("home", emptyList()), "Home", emptyList()), studio, studioName, false, emptyList()),
    ),
    listOf(ComputerOfPlaces(studio, studioName, ReadNow.Yes, false)),
)

internal val form = HiringAt.Form(
    FormPage(
        number = 71, place = project, computer = studioName,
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
    face, ReadNow.Yes, null, studio, SavedForm(Bytes(byteArrayOf(1, 2, 3))),
)
