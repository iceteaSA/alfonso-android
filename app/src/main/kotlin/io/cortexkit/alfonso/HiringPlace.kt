package io.cortexkit.alfonso

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.hiring.HiringBack
import io.cortexkit.alfonso.hiring.HiringProposal
import io.cortexkit.alfonso.hiring.HiringWork
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R

@Composable
internal fun HiringPlace(place: Destination.Hiring, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages, says: AndroidSays) {
    val closes: () -> Unit = { navigator.back() }
    AtFeature(core, open, hiringOf(place), core.pages.hiring) { page, send ->
        val does: (OnHiring) -> Unit = { send(Input.Hiring(it)) }
        val facts = page?.page
        when (val at = facts?.at) {
            is HiringAt.Form -> {
                val (computer, preview) = at.computer to at.form.preview
                val opensPersona = if (computer == null || preview == null) null else ({ navigator.open(Destination.Persona(computer, preview)) })
                val writings = (LocalContext.current.applicationContext as AlfonsoApplication).screens.writings
                val speaks = rememberSpokenFields<Field>(core, writings, navigator, at.form.computer, computer) { field ->
                    if (field == Field.Purpose) WritingField.Feature("hiring", at.purposeForm, "purpose") else null
                }
                HiringWork(
                    at, page.number, facts.hires, facts.faces, does, navigator::showChat, closes, showsResult = isTop, opensPersona,
                    handlesBack = FormBack, opensProgram = { its, program -> navigator.openProgram(ProgramPlace(its, program)) }, speaks = speaks, check = says.means,
                )
            }
            is HiringAt.Proposal -> HiringProposal(at.proposal, closes)
            null -> Page(say(R.string.hire_new_title), closes, say(R.string.page_close), isOver = true, hasCome = false) {}
        }
    }
}

private object FormBack : HiringBack {
    @Composable
    override fun Listens(back: () -> Unit) = BackHandler(onBack = back)
}
