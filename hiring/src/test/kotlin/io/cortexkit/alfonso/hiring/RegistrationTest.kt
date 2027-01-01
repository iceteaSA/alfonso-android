@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextReplacement
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.PickerRow
import io.cortexkit.alfonso.bridge.features.PickerSection
import io.cortexkit.alfonso.bridge.features.Picks
import io.cortexkit.alfonso.bridge.features.PlaceToMake
import io.cortexkit.alfonso.bridge.features.RegisterWords
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.bridge.hiring.InWorkspace
import io.cortexkit.alfonso.bridge.hiring.NewProject
import io.cortexkit.alfonso.bridge.hiring.NewWorkspace
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.Place
import io.cortexkit.alfonso.bridge.hiring.PlaceKind
import io.cortexkit.alfonso.bridge.hiring.Reason
import io.cortexkit.alfonso.bridge.hiring.Said
import io.cortexkit.alfonso.bridge.hiring.Words
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

/** The core supplies sentences in the phone's language, including the names interpolated in the shared wording. */
@Composable
private fun line(english: String, turkish: String): Sentence {
    val isTurkish = LocalConfiguration.current.locales[0].language == "tr"
    return Sentence(if (isTurkish) Language.Turkish else Language.English, listOf(Piece.Words(if (isTurkish) turkish else english)))
}

private val home = InWorkspace.In("home", "Home")
private val noProject = Place(PlaceKind.New(NewProject.LikeTheFonso, NewWorkspace.There("home", "Home")), "", home, emptyList(), true)
private val garden = PlaceToMake.Project("Garden")

@Composable
private fun draft(): HiringAt.Form {
    val page = form.at(noProject)
    return page.copy(
        form = page.form.copy(name = page.form.name.copy(text = Words("Juniper")), purpose = page.form.purpose.copy(text = Words("")), computer = ComputerName("Studio", null)),
        place = page.place.copy(newProject = line("No project", "Projesiz"), computers = page.place.computers + attic),
    )
}

@Composable
private fun draftWithOwnProjectNote(name: String): HiringAt.Form {
    val page = draft()
    val explains = if (name.isBlank()) line(
        "It gets a project of its own, with the same name.",
        "Yeni Fonso için aynı adda ayrı bir proje oluşturulacak.",
    ) else line(
        "$name gets a project of its own, with the same name.",
        "$name için aynı adda ayrı bir proje oluşturulacak.",
    )
    return page.copy(
        form = page.form.copy(name = page.form.name.copy(text = Words(name))),
        place = page.place.copy(projectNote = explains),
    )
}

@Composable
private fun draftInNewWorkspace(name: String): HiringAt.Form {
    val page = draft()
    val picked = noProject.copy(kind = PlaceKind.New(NewProject.LikeTheFonso, NewWorkspace.Named(name)), workspace = InWorkspace.Unknown)
    return page.at(picked, page.place.computers).let { it.copy(place = it.place.copy(newWorkspace = line("$name (new)", "$name (yeni)"))) }
}

@Composable
private fun newProjectRows(): PickerSection = PickerSection(null, listOf(
    PickerRow(line("No project", "Projesiz"), null, false, true, Picks.Make(PlaceToMake.LikeTheFonso), null),
    PickerRow(line("New project…", "Yeni proje…"), null, false, false, Picks.Name, null),
))

@Composable
private fun createRow(): PickerSection = PickerSection(null, listOf(
    PickerRow(line("Create project “Garden”", "“Garden” projesini oluştur"),
        line("No folder: for work that isn’t code or files", "Klasörsüz: kod veya dosya içermeyen işler için"), true, false, Picks.Make(garden), null),
))

@Composable
private fun Registers(page: HiringAt.Form, does: (OnHiring) -> Unit = {}) =
    HiringForm(page, 19, emptyList(), emptyList(), does, {}, check = Means.Fingerprint)

class RegistrationTest : ScreenTest() {
    private fun captures(label: String, displays: List<Display> = Display.all, content: @Composable () -> Unit) {
        looks("138-$label", displays, content = content)
        looksInLanguage("138-$label", "tr", listOf(Display.Large), content)
    }

    @Test
    fun picturesOfMakingPlaces() {
        captures("register-form") { Registers(draftWithOwnProjectNote("Juniper")) }
        captures("register-picker-project") {
            val picker = projects().let { old ->
                val listed = old.sections.map { section -> section.copy(rows = section.rows.map { it.copy(isChosen = false) }) }
                old.copy(hint = line("Pick a project, or type a new one’s name", "Bir proje seçin veya yenisinin adını yazın"), sections = listOf(newProjectRows()) + listed)
            }
            Registers(draft().copy(picker = picker))
        }
        captures("register-picker-search") {
            val matches = projects("Garden").sections.takeLast(1).map { it.copy(rows = it.rows.take(1)) }
            Registers(draft().copy(picker = projects("Garden", sections = matches + createRow())))
        }
        looks("138-register-picker-create", listOf(Display.Keyboard, Display.KeyboardLarge)) {
            Registers(draft().copy(picker = projects("Garden", sections = listOf(createRow()))))
        }
        captures("register-picker-workspace") {
            val new = PickerRow(line("New workspace…", "Yeni çalışma alanı…"), null, false, false, Picks.Name, null)
            val picker = workspaces().let { old ->
                val listed = old.sections.map { section -> section.copy(rows = section.rows.map { it.copy(isChosen = it.picks == Picks.Workspace("home")) }) }
                old.copy(sections = listOf(PickerSection(null, listOf(new))) + listed)
            }
            Registers(draft().copy(picker = picker))
        }
        captures("register-picker-workspace-search", Display.all + listOf(Display.KeyboardLarge)) {
            val new = PickerRow(
                line("Create workspace “Holiday flats”", "“Holiday flats” çalışma alanını oluştur"),
                line("Next, make its first project", "Sonra ilk projesini oluşturun"), true, false,
                Picks.Make(PlaceToMake.Workspace("Holiday flats")), null,
            )
            val picker = workspaces("Holiday flats").copy(sections = listOf(PickerSection(null, listOf(new))))
            Registers(draft().copy(picker = picker))
        }
        captures("register-workspace-missing") {
            val page = draft()
            Registers(page.copy(form = page.form.copy(can = Allowed.No(NotYet.WorkspaceMissing)), place = page.place.copy(workspace = null)))
        }
        captures("register-named") {
            val page = draftInNewWorkspace("Holiday flats")
            val where = checkNotNull(page.form.place)
            val named = page.at(where.copy(kind = PlaceKind.New(NewProject.Named("Garden"), NewWorkspace.Named("Holiday flats"))), page.place.computers)
            Registers(named.copy(place = named.place.copy(newProject = line("Garden (new)", "Garden (yeni)"))))
        }
    }

    @Test
    fun picturesOfRegistryEnds() {
        captures("register-making") {
            val page = draft()
            Registers(page.copy(place = page.place.copy(canChange = false, register = RegisterWords.Making(line("Making the project…", "Proje oluşturuluyor…")))))
        }
        captures("register-making-both") {
            val page = draftInNewWorkspace("Holiday flats")
            Registers(page.copy(place = page.place.copy(canChange = false, register = RegisterWords.Making(line("Making the workspace and the project…", "Çalışma alanı ve proje oluşturuluyor…")))))
        }
        captures("register-unknown") {
            val page = draft()
            Registers(page.copy(place = page.place.copy(canChange = false, register = RegisterWords.TryAgain(line(
                "It isn’t known whether the project was made. Try again: it won’t be made twice.",
                "Projenin oluşturulup oluşturulmadığı henüz bilinmiyor. Yeniden deneyin; proje ikinci kez oluşturulmaz.",
            )))))
        }
        captures("register-project-taken") {
            val page = draft()
            Registers(page.copy(place = page.place.copy(register = RegisterWords.AtProject(line(
                "A project called “Juniper” is already there. Give the Fonso another name, or pick a project.",
                "“Juniper” adlı bir proje zaten var. Fonsoya başka bir ad verin veya bir proje seçin.",
            )))))
        }
        captures("register-workspace-taken") {
            val page = draftInNewWorkspace("Home")
            Registers(page.copy(place = page.place.copy(register = RegisterWords.AtWorkspace(line(
                "There’s already a workspace called “Home”. Pick it, or choose another name.",
                "“Home” adlı bir çalışma alanı zaten var. Onu seçin veya başka bir ad kullanın.",
            )))))
        }
        captures("register-characters") {
            val page = draft()
            Registers(page.copy(place = page.place.copy(register = RegisterWords.AtProject(line("This name has characters that can’t be used.", "Bu adda kullanılamayan karakterler var.")))))
        }
        captures("register-not-verified") {
            val page = draft()
            Registers(page.copy(place = page.place.copy(register = RegisterWords.NotVerified(line("You weren’t verified. Nothing was made.", "Kimliğiniz doğrulanamadı. Hiçbir şey oluşturulmadı.")))))
        }
        captures("register-not-sent") {
            val page = draft()
            Registers(page.copy(place = page.place.copy(register = RegisterWords.NotSent)))
        }
        captures("register-refused") {
            val page = draft()
            Registers(page.copy(place = page.place.copy(register = RegisterWords.Refused("store_error", null))))
        }
        captures("register-hire-refused") {
            val page = pending.copy(name = "Juniper", said = Said.Reason(Reason("store_error", false)), rests = true)
            HiringResult(page, studioName, {}, {}, {}, projectMade = say(line(
                "The project “Garden” is there now, but nobody has been hired yet.", "“Garden” projesi oluşturuldu, ancak henüz kimse işe alınmadı.",
            )))
        }
    }

    @Test
    fun newProjectMovesFocusButDoesNotMakeAnything() {
        val heard = mutableListOf<OnHiring>()
        screen({ Registers(draft().copy(picker = projects(sections = listOf(newProjectRows())))) { heard += it } }) {
            onNodeWithText("New project…").performClick()
            onNode(hasSetTextAction() and isFocused()).performTextReplacement("Garden")
            waitForIdle()
            assertEquals(listOf(OnHiring.Search("Garden")), heard)
        }
    }

    @Test
    fun theNoteAboutItsProjectChangesWithTheFonsoName() {
        var name by mutableStateOf("")
        screen({
            Registers(draftWithOwnProjectNote(name)) { what ->
                if (what is OnHiring.Typed && what.field == Field.Name) name = what.text.text
            }
        }) {
            onNodeWithText("It gets a project of its own, with the same name.").assertExists()
            onNodeWithText("It gets a private folder of its own on Studio.").assertDoesNotExist()
            val nameField = onNode(hasSetTextAction() and hasContentDescription("Name"))
            nameField.performTextReplacement("Mira")
            waitForIdle()
            onNodeWithText("Mira gets a project of its own, with the same name.").assertExists()
            nameField.performTextReplacement("Juniper")
            waitForIdle()
            onNodeWithText("Juniper gets a project of its own, with the same name.").assertExists()
            onNodeWithText("Mira gets a project of its own, with the same name.").assertDoesNotExist()
        }
    }

    @Test
    fun choosingTheCreateRowOnlyReturnsTheDraftToTheForm() {
        val heard = mutableListOf<OnHiring>()
        screen({ Registers(draft().copy(picker = projects("Garden", sections = listOf(createRow())))) { heard += it } }) {
            onNodeWithText("Create project “Garden”").performClick()
            assertEquals(listOf(OnHiring.Make(garden), OnHiring.Look(null)), heard)
        }
    }

    @Test
    fun onlyTryAgainCanSendWhileTheFirstAnswerIsUnknown() {
        val heard = mutableListOf<OnHiring>()
        screen({
            val page = draft()
            Registers(page.copy(place = page.place.copy(canChange = false, register = RegisterWords.TryAgain(words("The answer was lost."))))) { heard += it }
        }) {
            onNodeWithText("Another look").assertIsNotEnabled()
            onNodeWithText("Try again").performClick()
            assertEquals(listOf(OnHiring.TryAgain), heard)
        }
    }
}
