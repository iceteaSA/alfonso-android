package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.hiring.FormPage
import io.cortexkit.alfonso.bridge.hiring.PersonaRow
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FaceOf as ShownFace
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.R

/** A choice of the form that isn't about the place. The runner has no row on the form: it stands above the models that it can run. */
internal enum class Choice(val title: Int) {
    Persona(R.string.hire_kind), Head(R.string.reports_to_label), Model(R.string.model_label), Computer(R.string.hire_computer),
}

/**
 * The form supplies whether a row is selected and the ID to send back when it is tapped.
 *
 * @param picks what was chosen. The sheet closes with it.
 * @param stays the same for the runner: its models come into the same sheet, so that stays open.
 * @param opensPersona leads to the page with all that the chosen persona is made of. Null while the app doesn't show it.
 */
@Composable
internal fun HiringChoices(
    choice: Choice, page: HiringAt.Form, faces: List<FaceOf>, picks: (OnHiring) -> Unit, stays: (OnHiring) -> Unit, closes: () -> Unit, opensPersona: (() -> Unit)? = null,
) {
    if (choice == Choice.Computer) return ComputerPicker(page.place.computers, picks, closes)
    val form = page.form
    val byFonso = remember(faces) { faces.associate { it.fonso to it.face.shown() } }
    ListSheet(closes, say(choice.title), actions = { close -> RoundButton(Sign.Close, say(R.string.page_close), close) }) {
        when (choice) {
            Choice.Persona -> rowsCard(form.personaLines(), { it.key }) { line ->
                when (line) {
                    is PersonaLine.Proposed -> Row(say(checkNotNull(HiringWords.proposedPersonaTitle(line.title))), start = Start.AChoice(form.persona.isProposed), onTap = { picks(OnHiring.ProposedPersona) })
                    is PersonaLine.One -> Persona(line.row, picks)
                    PersonaLine.MadeOf -> {
                        val opens = opensPersona?.takeIf { form.preview != null }
                        Row(say(R.string.hire_made_of), second = HiringWords.madeOf(form.madeOf)?.let { say(it) }, end = if (opens == null) null else End.Arrow, onTap = opens)
                    }
                }
            }
            Choice.Head -> form.reportsTo?.let { reports ->
                rowsCard(listOf(null) + reports.heads, { it?.let { "head:${it.fonso.text}" } ?: "you" }) { head ->
                    Row(
                        head?.let { say(HiringWords.headChoice(it)) } ?: say(R.string.talk_you),
                        start = Start.AChoice(reports.now == head?.fonso, head?.let { byFonso[it.fonso] ?: ShownFace(null) }),
                        onTap = { picks(OnHiring.ReportsTo(head?.fonso)) },
                    )
                }
            }
            Choice.Model -> models(page, picks, stays)
            Choice.Computer -> Unit
        }
    }
}

private fun PageScope.models(page: HiringAt.Form, picks: (OnHiring) -> Unit, stays: (OnHiring) -> Unit) {
    val form = page.form
    section(say(R.string.hire_runner_label))
    rowsCard(form.runners, { "runner:${it.runner.harness}" }) { row ->
        Row(say(HiringWords.runnerName(row.runner)), start = Start.AChoice(row.isChosen), onTap = { stays(OnHiring.Runner(row.runner.harness)) })
    }
    if (form.models.isNotEmpty()) {
        section(say(R.string.model_label))
        rowsCard(form.models, { "${it.model.provider}/${it.model.model}" }) { row ->
            val model = row.model
            Row(
                say(HiringWords.modelTitle(model)), second = HiringWords.modelNote(model)?.let { say(it) },
                start = Start.AChoice(row.isChosen), onTap = { picks(OnHiring.Model(model.provider, model.model)) },
            )
        }
        HiringWords.runnerNote(form)?.let { note(say(it)) }
        return
    }
    val trouble = page.modelsTrouble
    if (trouble != null) item("models-trouble") { TroubleLines(trouble, actions = null) }
    else (HiringWords.modelsNote(page.models, form.computer) ?: HiringWords.noModels(form))?.let { note(say(it)) }
}

/** What stands in the list of personas. What the chosen one is made of stands right below it. */
private sealed interface PersonaLine {
    val key: String

    data class Proposed(val title: String) : PersonaLine {
        override val key get() = "proposed"
    }
    data class One(val row: PersonaRow) : PersonaLine {
        override val key get() = "persona:${row.persona.id}"
    }
    data object MadeOf : PersonaLine {
        override val key get() = "made of"
    }
}

private fun FormPage.personaLines(): List<PersonaLine> = buildList {
    val madeOf = PersonaLine.MadeOf.takeIf { HiringWords.madeOf(madeOf) != null }
    proposedPersona?.let {
        add(PersonaLine.Proposed(it))
        if (persona.isProposed && madeOf != null) add(madeOf)
    }
    for (row in personas) {
        add(PersonaLine.One(row))
        if (row.isChosen && madeOf != null && madeOf !in this) add(madeOf)
    }
    // A computer that doesn't say its personas has only the usual one, and that has no row.
    if (madeOf != null && madeOf !in this) add(madeOf)
}

@Composable
private fun Persona(row: PersonaRow, picks: (OnHiring) -> Unit) {
    val persona = row.persona
    Row(
        say(HiringWords.personaTitle(persona)), second = HiringWords.personaSummary(persona)?.let { say(it) },
        note = HiringWords.personaFrom(persona.from)?.let { say(it) }, noteTone = Tone.Soft,
        start = Start.AChoice(row.isChosen), onTap = if (persona.canBeChosen) ({ picks(OnHiring.Persona(persona.id)) }) else null,
        press = if (persona.canBeChosen) Press.Yes else Press.Not(say(R.string.hire_why_not_head)),
    )
}
