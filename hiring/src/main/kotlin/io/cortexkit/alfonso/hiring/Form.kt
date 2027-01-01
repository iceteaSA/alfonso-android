package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.LocalSaveableStateRegistry
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.HireOf
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.Picker
import io.cortexkit.alfonso.bridge.features.RegisterWords
import io.cortexkit.alfonso.bridge.hiring.Field as HireField
import io.cortexkit.alfonso.bridge.hiring.FormPage
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.PlaceKind
import io.cortexkit.alfonso.bridge.hiring.Words as Written
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.FromCore
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NameCard
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.ProgramModelLine
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.TapWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R

/**
 * @param number identifies the instance of the form; a restarted core can reuse a field's text revision.
 * @param hires those from before whose end nobody has seen. Each has a row that opens its page.
 * @param opensPersona leads to the page with all that the chosen persona is made of. Null while the app doesn't show it.
 */
@Composable
fun HiringForm(
    page: HiringAt.Form, number: Long, hires: List<HireOf>, faces: List<FaceOf>, does: (OnHiring) -> Unit, closes: () -> Unit,
    refusedName: String? = null, opensPersona: (() -> Unit)? = null,
    opensProgram: (ComputerKey, Program) -> Unit = { _, _ -> }, opensHire: (String) -> Unit = {},
    speaks: SpokenFields<HireField>? = null,
    check: Means? = null,
) {
    val form = page.form
    val why = (form.can as? Allowed.No)?.why
    val register = page.place.register
    val makes = form.place?.kind is PlaceKind.New
    val waiting = register is RegisterWords.Making || register is RegisterWords.TryAgain
    val edits = if (waiting) Press.Not() else Press.Yes
    val registerNote = when (register) {
        is RegisterWords.TryAgain -> say(register.sentence)
        is RegisterWords.NotVerified -> say(register.sentence)
        else -> null
    }
    val projectNote = page.place.projectNote?.let { say(it) }
    var choice by rememberSaveable { mutableStateOf<Choice?>(null) }
    Page(
        say(R.string.hire_new_title), closes, say(R.string.page_close), isOver = true,
        foot = {
            when (register) {
                is RegisterWords.Making -> MainButton(say(register.sentence), {}, Press.UnderWay)
                is RegisterWords.TryAgain -> MainButton(say(R.string.try_again), { does(OnHiring.TryAgain) }, check = check)
                else -> {
                    val invalid = (register as? RegisterWords.AtProject)?.takeIf { why == NotYet.ProjectName }
                    MainButton(
                        say(HiringWords.hireButton(form)), { does(OnHiring.Hire(form.number)) },
                        invalid?.let { Press.Not(say(it.sentence), isSaidElsewhere = true) } ?: form.press(),
                        check = check.takeIf { makes },
                    )
                }
            }
        },
    ) {
        if (hires.isNotEmpty()) item("hires") {
            RowsCard { for (hire in hires) Row(say(HiringWords.hireRowNote(hire)), end = End.Arrow, onTap = { opensHire(hire.key) }) }
        }
        item("who") {
            NameCard(
                page.creature.shown(), form.creature, say(R.string.hire_change_look), { does(OnHiring.Looks(true)) },
                say(HiringWords.field(HireField.Name)), FromCore(number, form.name.number, form.name.text.text),
                { typed, revision -> does(OnHiring.Typed(HireField.Name, revision, Written(typed))) },
                say(R.string.hire_another_look), { does(OnHiring.Another) },
                wrong = when {
                    why == NotYet.NameMissing || why == NotYet.NameTooLong -> say(HiringWords.cannotYet(why, form.name.most))
                    refusedName == form.name.text.text -> say(R.string.hire_why_name_taken)
                    else -> null
                },
                press = edits,
            )
        }
        HiringWords.knownAs(form)?.let { note(say(it)) }
        if (why == NotYet.PictureMissing) note(say(HiringWords.cannotYet(why, form.name.most)))
        item("place") { PlaceCard(page, does) { choice = Choice.Computer } }
        registerNote?.let { note(it) }
        when (register) {
            is RegisterWords.Refused -> register.trouble?.let { trouble ->
                item("register-trouble") { TroubleLines(trouble, actions = null) }
            } ?: note(say(HiringWords.registerRefused(register.code, form)))
            RegisterWords.NotSent -> TapWords.end(io.cortexkit.alfonso.bridge.End.NotSent, form.computer, null)?.let { note(say(it)) }
            else -> Unit
        }
        if (projectNote != null) note(projectNote) else HiringWords.worksIn(form)?.let { note(say(it)) }
        item("purpose") {
            // Only the form snapshot may restore this text: it also holds the ids of the recordings already in it.
            key(number) {
                CompositionLocalProvider(LocalSaveableStateRegistry provides null) {
                    Field(
                        say(HiringWords.field(HireField.Purpose)), FromCore(number, form.purpose.number, form.purpose.text.text),
                        { typed, revision -> does(OnHiring.Typed(HireField.Purpose, revision, Written(typed))) },
                        wrong = if (why == NotYet.PurposeMissing || why == NotYet.PurposeTooLong) say(HiringWords.cannotYet(why, form.purpose.most)) else null,
                        isLong = true,
                        press = edits,
                        speaks = if (waiting) null else speaks?.into(HireField.Purpose),
                    )
                }
            }
        }
        val programLine = (form.modelsEmpty as? ModelsWhy.Program)?.takeIf { form.models.isEmpty() && HiringWords.modelsNote(page.models, form.computer) == null }
        item("what") {
            RowsCard {
                val picksPersona = !waiting && form.place != null && (form.personas.isNotEmpty() || form.proposedPersona != null || form.madeOf != null)
                ChoiceLine(say(R.string.hire_kind), say(HiringWords.personaTitle(form.persona)), if (picksPersona) ({ choice = Choice.Persona }) else null)
                val computer = page.computer
                if (programLine != null && computer != null) {
                    // In the model's own place, under the same key on the card, so an install that finishes doesn't move the page.
                    ProgramModelLine(programLine.line, form.computer, opensProgram)
                } else {
                    ChoiceLine(
                        say(R.string.model_label), HiringWords.chosenModel(form)?.let { say(it) } ?: own("–"),
                        // Also without a model: another runner can have some.
                        if (!waiting && form.runners.isNotEmpty()) ({ choice = Choice.Model }) else null,
                    )
                }
                HiringWords.reportsToNow(form)?.let { now ->
                    ChoiceLine(say(R.string.reports_to_label), say(now), if (form.reportsTo != null) ({ choice = Choice.Head }) else null)
                }
            }
        }
        for (change in HiringWords.formChanges(form)) note(say(change))
        val trouble = page.modelsTrouble
        if (trouble != null) item("models-trouble") { TroubleLines(trouble, actions = null) }
        val noModels = if (form.place == null || programLine != null || trouble != null) null else HiringWords.modelsNote(page.models, form.computer) ?: HiringWords.noModels(form)
        if (noModels != null) note(say(noModels))
    }
    if (form.hire != null || waiting) return
    page.picker?.let { PlacePicker(it, faces, does) }
    page.looks?.let { Looks(it, form.creature, does) }
    choice?.let {
        HiringChoices(it, page, faces, picks = { what -> choice = null; does(what) }, stays = does, closes = { choice = null }, opensPersona)
    }
}

/** Where it will work. The three rows lead to a list each, but not in a proposal, where they're facts. */
@Composable
private fun PlaceCard(page: HiringAt.Form, does: (OnHiring) -> Unit, picksComputer: () -> Unit) = RowsCard {
    val (form, place) = page.form to page.place
    fun opens(picker: Picker): (() -> Unit)? = if (place.canChange) ({ does(OnHiring.Look(picker)) }) else null
    ChoiceLine(
        say(R.string.hire_project_label), place.newProject?.let { say(it) } ?: say(HiringWords.projectNow(form)),
        opens(Picker.Project), isMissing = form.place == null, wrong = (place.register as? RegisterWords.AtProject)?.let { say(it.sentence) },
    )
    val workspace = place.newWorkspace?.let { say(it) } ?: HiringWords.workspaceNow(place.workspace)?.let { say(it) }
    workspace?.let {
        ChoiceLine(say(R.string.hire_workspace_label), it, opens(Picker.Workspace), isMissing = place.workspace == null && place.newWorkspace == null,
            wrong = (place.register as? RegisterWords.AtWorkspace)?.let { problem -> say(problem.sentence) })
    }
    if (place.showsComputer) {
        val hasOthers = place.canChange && place.computers.any { !it.isChosen }
        ChoiceLine(say(R.string.hire_computer), say(HiringWords.computerName(form.computer)), if (hasOthers) picksComputer else null)
    }
}

/** What it is, and what is chosen at the end. [isMissing] for words that only ask for a choice. */
@Composable
private fun ChoiceLine(label: Words, value: Words, onTap: (() -> Unit)?, isMissing: Boolean = false, wrong: Words? = null) {
    val chosen = End.Value(value, if (isMissing) Tone.Link else Tone.Ink)
    Row(label, tone = Tone.Soft, end = if (onTap == null) chosen else chosen + End.Arrow, onTap = onTap,
        note = wrong, noteTone = Tone.Brick, isFromTop = wrong != null)
}

@Composable
private fun FormPage.press(): Press = when (val can = can) {
    Allowed.Yes -> Press.Yes
    is Allowed.No -> {
        val words = say(HiringWords.cannotYet(can.why, if (can.why == NotYet.PurposeTooLong) purpose.most else name.most))
        when (can.why) {
            NotYet.Checking, NotYet.ProposalMissing -> Press.Unsure(words)
            NotYet.PurposeTooLong -> Press.Not(words, isSaidElsewhere = true)
            else -> Press.Not(words)
        }
    }
}
