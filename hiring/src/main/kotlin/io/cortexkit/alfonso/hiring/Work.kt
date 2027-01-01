package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.HireOf
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.RegisterWords
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.ui.DiscardChanges
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.Means

/** The result lies over the same form so closing a refusal doesn't reset its fields or scroll. */
@Composable
fun HiringWork(
    page: HiringAt.Form, number: Long, hires: List<HireOf>, faces: List<FaceOf>, does: (OnHiring) -> Unit, openChat: (FonsoId) -> Unit,
    closes: () -> Unit, showsResult: Boolean, opensPersona: (() -> Unit)? = null,
    handlesBack: HiringBack? = null,
    opensProgram: (ComputerKey, Program) -> Unit = { _, _ -> },
    speaks: SpokenFields<Field>? = null,
    check: Means? = null,
) {
    val form = page.form
    // Typing alone needn't produce a new page. A new field number means the form sent a replacement for the text.
    var firstName by rememberSaveable { mutableStateOf(form.name.text.text) }
    var name by rememberSaveable { mutableStateOf(form.name.text.text) }
    var nameNumber by rememberSaveable { mutableLongStateOf(form.name.number) }
    if (nameNumber != form.name.number) {
        // Another place brings another name with it. As long as the person hasn't written one, there's nothing of theirs to lose.
        if (name == firstName) firstName = form.name.text.text
        name = form.name.text.text
        nameNumber = form.name.number
    }
    val firstPurpose = remember(number) { form.purpose.text.text }
    var purpose by remember(number, form.purpose.number) { mutableStateOf(form.purpose.text.text) }
    // Keep the discard warning through an activity recreation without saving a second copy of the purpose.
    var changedPurpose by rememberSaveable { mutableStateOf(false) }
    val hadChangedPurpose = remember(number) { changedPurpose }
    SideEffect { changedPurpose = hadChangedPurpose || purpose != firstPurpose }
    val persona = arrayListOf(form.persona.isProposed.toString(), form.personas.firstOrNull { it.isChosen }?.persona?.id)
    val head = arrayListOf(form.reportsTo?.now?.text)
    val runner = form.runners.firstOrNull { it.isChosen }?.runner?.harness
    val model = form.models.firstOrNull { it.isChosen }?.model
    val runtime = arrayListOf(runner, model?.provider, model?.model ?: form.model)
    // Compare a choice only after a tap. Fresh replies from the computer can fill in choices by themselves.
    var firstPersona by rememberSaveable { mutableStateOf<List<String?>?>(null) }
    var firstHead by rememberSaveable { mutableStateOf<List<String?>?>(null) }
    var firstRunner by rememberSaveable { mutableStateOf<String?>(null) }
    var firstModel by rememberSaveable { mutableStateOf<List<String?>?>(null) }
    var anotherCreature by rememberSaveable { mutableStateOf(false) }
    var asksToLeave by rememberSaveable { mutableStateOf(false) }
    var refusedName by rememberSaveable { mutableStateOf<String?>(null) }
    var openHire by rememberSaveable { mutableStateOf<String?>(null) }
    val leaves = {
        val changed = name != firstName || changedPurpose || purpose != firstPurpose || anotherCreature ||
            firstPersona?.let { it != persona } == true || firstHead?.let { it != head } == true ||
            firstRunner?.let { it != runner } == true || firstModel?.let { it[0] == runner && it != runtime } == true
        val register = page.place.register
        if (form.hire == null && register !is RegisterWords.Making && register !is RegisterWords.TryAgain && changed) asksToLeave = true else closes()
    }
    if (showsResult && form.hire == null) handlesBack?.Listens(leaves)
    HiringForm(page, number, hires, faces, { what ->
        when (what) {
            is OnHiring.Typed -> when (what.field) {
                Field.Name -> {
                    name = what.text.text
                    if (name != refusedName) refusedName = null
                }
                Field.Purpose -> purpose = what.text.text
            }
            is OnHiring.Persona, OnHiring.ProposedPersona -> if (firstPersona == null) firstPersona = persona
            is OnHiring.ReportsTo -> if (firstHead == null) firstHead = head
            is OnHiring.Runner -> if (firstRunner == null) firstRunner = runner
            is OnHiring.Model -> if (firstModel == null || firstModel?.first() != runner) firstModel = runtime
            OnHiring.Another -> anotherCreature = true
            // A tap on the chosen one changes nothing.
            is OnHiring.Kind -> if (page.looks?.kinds?.any { it.kind == what.kind && !it.isChosen } == true) anotherCreature = true
            else -> Unit
        }
        does(what)
    }, leaves, refusedName, opensPersona, opensProgram, opensHire = { openHire = it }, speaks = speaks, check = check)
    val result = form.hire
    val projectMade = (page.place.register as? RegisterWords.Made)?.let { say(it.sentence) }
    if (showsResult && result != null) HiringResult(result, form.computer, does, openChat, closes, projectMade) {
        if (HiringWords.nameWasTaken(result)) refusedName = form.name.text.text
        does(OnHiring.Back)
    }
    openHire?.takeIf { showsResult && result == null }?.let { key -> HireFromBefore(key, hires, does, openChat) { openHire = null } }
    if (showsResult && asksToLeave && result == null) DiscardChanges({ asksToLeave = false }) {
        asksToLeave = false
        closes()
    }
}

/** The page of a hire that came from another form, over this one. */
@Composable
private fun HireFromBefore(key: String, hires: List<HireOf>, does: (OnHiring) -> Unit, openChat: (FonsoId) -> Unit, closes: () -> Unit) {
    val now = hires.find { it.key == key }
    var last by remember(key) { mutableStateOf(now) }
    if (now != null) last = now
    // Once its end was seen, the phone forgets the hire, but the sheet still says how it has ended. It can't be sent again then.
    val hire = now ?: last?.let { it.copy(page = it.page.copy(offers = it.page.offers.copy(tryAgain = false))) } ?: return
    HiringResult(hire.page, hire.on, { what ->
        when (what) {
            OnHiring.TryAgain -> does(OnHiring.TryAgainOf(key))
            OnHiring.Seen -> does(OnHiring.SeenOf(key))
            else -> Unit
        }
    }, openChat, closes)
}

/** Lets the app route Android Back through the same check as the form's own button. */
fun interface HiringBack {
    @Composable
    fun Listens(back: () -> Unit)
}
