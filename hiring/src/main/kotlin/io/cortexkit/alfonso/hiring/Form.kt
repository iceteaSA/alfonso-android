package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.hiring.Field as HireField
import io.cortexkit.alfonso.bridge.hiring.FormPage
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.TextField
import io.cortexkit.alfonso.bridge.hiring.Words as Written
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FaceOf as ShownFace
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.FormLabel
import io.cortexkit.alfonso.ui.FromCore
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.TwoButtons
import io.cortexkit.alfonso.ui.Typed
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.ProgramModelLine
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.R

/**
 * @param number identifies the instance of the form; a restarted core can reuse a field's text revision.
 * @param opensPersona leads to the page with all that the chosen persona is made of. Null while the app doesn't show it.
 */
@Composable
fun HiringForm(
    page: HiringAt.Form, number: Long, faces: List<FaceOf>, does: (OnHiring) -> Unit, back: () -> Unit, closes: () -> Unit,
    refusedName: String? = null, opensPersona: (() -> Unit)? = null,
    opensProgram: (ComputerKey, Program) -> Unit = { _, _ -> },
) {
    val form = page.form
    val why = (form.can as? Allowed.No)?.why
    var picker by rememberSaveable { mutableStateOf<Choice?>(null) }
    Page(
        say(HiringWords.formTitle(form)), back, say(R.string.page_back),
        foot = {
            TwoButtons(
                { Button44(say(R.string.cancel), closes) },
                { Button44(say(HiringWords.hireButton(form)), { does(OnHiring.Hire(form.number)) }, form.press(), ButtonLook.Dark) },
            )
        },
    ) {
        item("place") {
            Paragraph(say(HiringWords.placeSubtitle(form.place)), isCentered = true)
            Paragraph(say(HiringWords.formComputerLine(form)), isCentered = true)
        }
        item("purpose") { HireText(HireField.Purpose, form.purpose, number, why == NotYet.PurposeMissing, does) }
        item("name") {
            HireText(HireField.Name, form.name, number, why == NotYet.NameMissing || why == NotYet.NameTooLong, does,
                why, refusedName == form.name.text.text)
        }
        HiringWords.knownAs(form)?.let { note(say(it)) }
        item("persona-label") { FormLabel(say(R.string.hire_persona)) }
        item("persona") {
            RowsCard {
                val picks = form.personas.isNotEmpty() || form.proposedPersona != null
                Row(
                    say(HiringWords.personaTitle(form.persona)), second = HiringWords.personaFrom(form.persona.from)?.let { say(it) },
                    end = if (picks) End.Arrow else null, onTap = if (picks) ({ picker = Choice.Persona }) else null,
                )
                HiringWords.madeOf(form.madeOf)?.let {
                    val opens = opensPersona?.takeIf { form.preview != null }
                    Row(say(R.string.hire_made_of), second = say(it), end = if (opens == null) null else End.Arrow, onTap = opens)
                }
            }
        }
        for (change in HiringWords.formChanges(form)) note(say(change))
        form.reportsTo?.let { reports ->
            item("reports-label") { FormLabel(say(R.string.reports_to_label)) }
            item("reports") {
                RowsCard {
                    Row(
                        say(checkNotNull(HiringWords.reportsToNow(reports))),
                        start = reports.now?.let { now -> Start.AFace(faces.find { it.fonso == now }?.face.shownOrEmpty()) },
                        end = End.Arrow, onTap = { picker = Choice.Head },
                    )
                }
            }
        }
        item("runtime-label") { FormLabel(say(R.string.hire_runs_on)) }
        val programLine = (form.modelsEmpty as? ModelsWhy.Program)?.takeIf { form.models.isEmpty() && HiringWords.modelsNote(page.models, form.computer) == null }
        item("runtime") {
            RowsCard {
                FormChoice(say(R.string.hire_runner_label), HiringWords.chosenRunner(form)?.let { say(it) }, form.runners.isNotEmpty()) { picker = Choice.Runner }
                if (programLine != null) {
                    // In the model's own place, under the same key on the card, so an install that finishes doesn't move the page.
                    ProgramModelLine(programLine.line, form.computer, opensProgram)
                } else {
                    val model = form.models.firstOrNull { it.isChosen }?.model
                    FormChoice(say(R.string.model_label), HiringWords.chosenModel(form)?.let { say(it) }, form.models.isNotEmpty(), model?.let(HiringWords::modelNote)?.let { say(it) }) { picker = Choice.Model }
                }
            }
        }
        val trouble = page.modelsTrouble
        if (trouble != null) item("models-trouble") { io.cortexkit.alfonso.ui.things.TroubleLines(trouble, actions = null) }
        val noModels = if (programLine != null || trouble != null) null else HiringWords.modelsNote(page.models, form.computer) ?: HiringWords.noModels(form)
        if (noModels != null) note(say(noModels))
        if (why == NotYet.ModelMissing && noModels == null && programLine == null && trouble == null) {
            note(say(HiringWords.cannotYet(why, form.name.most)))
        }
        HiringWords.runnerNote(form)?.let { note(say(it)) }
        item("avatar") {
            FormLabel(say(R.string.hire_avatar_label))
            RowsCard {
                Row(
                    title = null, start = Start.AFace(page.creature.shown()),
                    end = End.Value(say(R.string.hire_another), Tone.Link), onTap = { does(OnHiring.Another) },
                )
            }
        }
        if (why == NotYet.PictureMissing) note(say(HiringWords.cannotYet(why, form.name.most)))
        if (form.folders.isNotEmpty()) {
            item("folders-label") { FormLabel(say(R.string.hire_works_in)) }
            rowsCard(form.folders.distinct(), { "folder:$it" }) { Row(exact(it)) }
            note(say(HiringWords.folderNote(form.place)))
        }
    }
    if (form.hire == null) picker?.let { choice ->
        HiringChoices(choice, form, faces, { what -> picker = null; does(what) }, { picker = null })
    }
}

private fun Face?.shownOrEmpty() = this?.shown() ?: ShownFace(null)

@Composable
private fun FormChoice(
    label: Words, title: Words?, canChoose: Boolean, note: Words? = null, opens: () -> Unit,
) = Row(title ?: label, second = note, over = label.takeIf { title != null }, end = End.Arrow.takeIf { canChoose }, onTap = opens.takeIf { canChoose })

@Composable
private fun FormPage.press(): Press = when (val can = can) {
    Allowed.Yes -> Press.Yes
    is Allowed.No -> when (can.why) {
        NotYet.Checking, NotYet.ProposalMissing -> Press.Unsure(say(HiringWords.cannotYet(can.why, name.most)))
        else -> Press.Not(say(HiringWords.cannotYet(can.why, name.most)))
    }
}

@Composable
private fun HireText(
    field: HireField, text: TextField, number: Long, wrong: Boolean, does: (OnHiring) -> Unit,
    why: NotYet? = NotYet.PurposeMissing, nameTaken: Boolean = false,
) = Field(
    say(HiringWords.field(field)), FromCore(number, text.number, text.text.text),
    { typed, revision -> does(OnHiring.Typed(field, revision, Written(typed))) },
    wrong = when {
        wrong && why != null -> say(HiringWords.cannotYet(why, text.most))
        nameTaken -> say(R.string.hire_why_name_taken)
        else -> null
    },
    isLong = field == HireField.Purpose, typed = if (field == HireField.Name) Typed.Name else Typed.Words,
)
