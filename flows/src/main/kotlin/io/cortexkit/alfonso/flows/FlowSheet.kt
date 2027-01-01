package io.cortexkit.alfonso.flows

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.automations.Action as Does
import io.cortexkit.alfonso.bridge.automations.Began
import io.cortexkit.alfonso.bridge.automations.ComputerName
import io.cortexkit.alfonso.bridge.automations.Details
import io.cortexkit.alfonso.bridge.automations.Full
import io.cortexkit.alfonso.bridge.automations.Install
import io.cortexkit.alfonso.bridge.automations.InstallState
import io.cortexkit.alfonso.bridge.automations.KeyNeeded
import io.cortexkit.alfonso.bridge.automations.LastRuns
import io.cortexkit.alfonso.bridge.automations.Outcome
import io.cortexkit.alfonso.bridge.automations.Question
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.Run
import io.cortexkit.alfonso.bridge.automations.Sheet as OneFlowInFull
import io.cortexkit.alfonso.bridge.automations.Tapped
import io.cortexkit.alfonso.bridge.causes.Quoted
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.HeldAutomation
import io.cortexkit.alfonso.bridge.features.OnAutomations
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.CutParagraph
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Facts
import io.cortexkit.alfonso.ui.Found
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NamedFact
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Revealed
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.TwoButtons
import io.cortexkit.alfonso.ui.ValueLine
import io.cortexkit.alfonso.ui.Standing
import io.cortexkit.alfonso.ui.StandingLine
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.rememberPieces
import io.cortexkit.alfonso.ui.revealed
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleCopyDetails
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.say as sayCause
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.TroubleWords

/** What of one flow is looked at. Both other places lie in the same sheet, and "back" leads to the first one. */
private enum class At { Sheet, Runs, Details }

/**
 * One flow, over whatever list it was opened from: what it's for, what holds it up, how its last runs went, and what can be done with it. Everything
 * else about it stands behind "Details". When it's about to be removed, the question takes the place of all this, and "Cancel" brings it back as it was.
 *
 * @param leads to the review that this one waits for.
 */
@Composable
internal fun FlowSheet(sheet: OneFlowInFull, page: AutomationsPage, names: Names, actions: TroubleActions?, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit, leads: (HeldAutomation) -> Unit) {
    val card = sheet.card
    var at by rememberSaveable(card.key) { mutableStateOf(At.Sheet) }
    var isUnfolded by rememberSaveable(card.key) { mutableStateOf(false) }
    val states = At.entries.map { rememberPage(card.key to it) }
    sheet.asking?.let { return Asks(it, names, does) }
    val full = (sheet.details as? Details.Here)?.full
    // While the details are read anew after the computer was away, there's nothing to show on the other places.
    val place = if (full == null && at == At.Runs) At.Sheet else at
    val closes = { does(OnAutomations.CloseSheet) }
    val back = { at = At.Sheet }
    val title = when (place) {
        At.Sheet -> nameOf(card.name, names)
        At.Runs -> say(R.string.flow_all_runs)
        At.Details -> say(R.string.details)
    }
    val explanations = remember(page.runExplanations) { page.runExplanations.associate { it.id to it.trouble } }
    val changes = rememberText(full?.changes.shown())
    val explanation = rememberText(full?.explanation.shown())
    // Split into its lines only once somebody wants to see it: it can have thousands.
    val manifest = rememberText(full?.manifest.shown().takeIf { isUnfolded })
    val state = states[place.ordinal]
    val pieces = manifest?.let { rememberPieces(it, state) }
    ListSheet(
        closes, title, { RoundButton(Sign.Close, say(R.string.page_close), closes) }, state, isAboutOne = place == At.Sheet,
        start = if (place == At.Sheet) null else ({ RoundButton(Sign.Back, say(R.string.page_back), back) }), onBack = if (place == At.Sheet) null else back,
    ) {
        when (place) {
            At.Sheet -> theFlow(sheet, page, names, actions, does, goes, leads) { at = it }
            At.Runs -> if (full != null) runs(full, names, explanations)
            At.Details -> details(sheet, full, names, changes, explanation, pieces) { isUnfolded = !isUnfolded }
        }
    }
}

private fun PageScope.theFlow(
    sheet: OneFlowInFull, page: AutomationsPage, names: Names, actions: TroubleActions?, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit, leads: (HeldAutomation) -> Unit, looks: (At) -> Unit,
) {
    val words = names.words
    val card = sheet.card
    item("head") { Head(sheet, names, page.standingExplanation, actions) }
    card.hold?.let { hold ->
        item("hold") {
            val title = timed { now -> words.hold(hold, card.key.computer, now).let { Timed(it.title, it.changesAt) } }
            val text = timed { now -> words.hold(hold, card.key.computer, now).let { heading -> heading.text?.let { Timed(it, heading.changesAt) } } }
            Wash(title) { if (text != null) Paragraph(text, tone = Tone.Ink) }
        }
    }
    if (sheet.keys.isNotEmpty()) item("keys") {
        Wash(say(R.string.flow_key_needed), Sign.Key) { for (key in sheet.keys) OneKey(key, names) { goes(ToFlows.AddKey(card.key.computer, key)) } }
    }
    card.update?.let(words::updateInShort)?.let { note(say(it)) }
    item("facts") { FactsOf(sheet, names) }
    val stands = words.details(sheet)
    val runs = sheet.runs
    if (runs != null) {
        item("runs") { Section(sayCause(runs.heading)) }
        when (val says = runs.says) {
            is LastRuns.Never -> item("never") { Note(sayCause(says.sentence)) }
            is LastRuns.Ran -> item("last runs") {
                RowsCard {
                    ValueLine(sayCause(says.label), null, sayCause(says.result), if (says.hasFailed) Tone.Brick else Tone.Ink)
                    says.lastFailure?.let { at -> timed { now -> words.lastFailure(at, now) }?.let { ValueLine(say(R.string.flow_last_failure), null, it) } }
                    Row(say(R.string.flow_all_runs), end = End.Arrow, onTap = { looks(At.Runs) })
                }
            }
        }
    } else if (stands != null) {
        val cause = page.detailsExplanation
        if (sheet.details == Details.NotRead) item("details") {
            if (cause == null) RowsCard { ActionRow(say(stands), Action.Button(say(R.string.try_again)) { does(OnAutomations.ReadAgain) }) }
            else Wash(null) {
                TroubleLines(cause, actions, inCard = true)
                SmallButton(say(R.string.try_again), { does(OnAutomations.ReadAgain) })
            }
        }
        else if (sheet.details == Details.Reading) item("details") { RowsCard { Row(say(stands), start = Start.AWheel) } }
        else note(say(stands))
    }
    item("buttons") { Column { Buttons(sheet, names, actions, does, goes, leads) } }
    page.standingExplanation?.takeIf { it.details != null }?.let { cause ->
        item("copy details") {
            Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 10.dp)) { TroubleCopyDetails(cause, actions) }
        }
    }
    item("to details") { Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 10.dp)) { TextLink(say(R.string.details), { looks(At.Details) }, tone = Tone.Soft) } }
}

/** What only somebody wants to know who looks into it: ids, versions, and the words of its author. */
private fun PageScope.details(sheet: OneFlowInFull, full: Full?, names: Names, changes: List<Revealed>?, explanation: List<Revealed>?, manifest: List<Revealed>?, unfolds: () -> Unit) {
    val words = names.words
    val card = sheet.card
    item("id") { Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 10.dp)) { Paragraph(exact(card.key.id), Letters.Code, Tone.Soft) } }
    item("more facts") {
        val from = timed { now -> words.cameFrom(sheet, now) }
        val stops = List(2) { at -> timed { now -> words.stops(sheet, now).getOrNull(at) } }.filterNotNull()
        val facts = listOfNotNull(
            from?.let { NamedFact(say(R.string.flow_came_from), it) }, if (stops.isEmpty()) null else NamedFact(say(R.string.flow_stops), below(stops)),
            card.version?.let { NamedFact(say(R.string.flow_current_version), own(it.toString())) },
        )
        if (facts.isNotEmpty()) Facts(facts)
    }
    card.update?.let { note(say(words.update(it))) }
    words.keptBy(sheet)?.let { note(say(it)) }
    if (changes != null) {
        section(say(R.string.flow_what_changed))
        textCard("changes", changes, Letters.Second)
    }
    if (explanation != null) {
        section(say(R.string.flow_what_it_does))
        textCard("explanation", explanation, Letters.Second)
    }
    if (full == null) return
    installs(full, sheet.computer, names)
    words.unreadable(full)?.let { note(say(it)) }
    if (full.manifest.shown() != null) item("manifest") { RowsCard { Row(say(R.string.flow_manifest), end = End.Down, onTap = unfolds) } }
    if (manifest != null) textCard("manifest text", manifest)
}

/** The lines of a long text, split once. */
@Composable
private fun rememberText(text: String?) = remember(text) { text?.let(::revealed) }

@Composable
private fun Head(sheet: OneFlowInFull, names: Names, cause: Trouble?, actions: TroubleActions?) = Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp), Arrangement.spacedBy(8.dp)) {
    val card = sheet.card
    val isHeld = card.key in names.held
    val standing = if (isHeld) say(off) else timed { now -> names.words.inShort(card, now) } ?: return@Column
    StandingLine(Standing(if (isHeld) Stands.Idle else standsOf(card.standing), standing))
    if (cause != null) TroubleLines(cause.copy(details = null), actions, inCard = true)
    else names.words.moved(sheet)?.let { Paragraph(say(it)) }
    names.words.whyDecision(card)?.let { Paragraph(say(it)) }
    card.does.shown()?.let { CutParagraph(own(it), say(R.string.flow_more), about = card.key.toString()) }
    // What somebody has written into this copy is what they will be reminded of.
    for (its in card.words) Paragraph(own(its.text), Letters.Second, Tone.Ink)
}

@Composable
private fun ColumnScope.OneKey(key: KeyNeeded, names: Names, adds: () -> Unit) {
    val name = say(names.words.key(key))
    Paragraph(name, Letters.Title)
    Paragraph(exact(key.connection.text), Letters.Code)
    timed { now -> names.words.keyUntil(key, now) }?.let { Paragraph(it, tone = Tone.Ink) }
    timed { now -> names.words.addKey(key, now) }?.let { SmallButton(it, adds, about = name) }
}

@Composable
private fun FactsOf(sheet: OneFlowInFull, names: Names) = RowsCard {
    val words = names.words
    val card = sheet.card
    val reaches = card.reaches
    ValueLine(say(words.reachesLabel(reaches)), (reaches as? Reaches.Fonso)?.let { names.face(it.fonso) }, say(words.reaches(reaches)))
    (timed { now -> words.fires(sheet.fires, now) } ?: sheet.fires.line.shown()?.let(::own))?.let { ValueLine(say(R.string.flow_when), null, it) }
    words.setUpBy(sheet)?.let { by -> ValueLine(say(R.string.flow_set_up_by), by.fonso?.let(names::face), say(by.name)) }
    // With one computer there's nothing to say about it.
    card.computer?.let { ValueLine(say(R.string.flow_computer), null, named(it)) }
}

private fun below(all: List<Words>): Words = together(all.flatMapIndexed { at, one -> if (at == 0) listOf(Found(one)) else listOf(Found(own("\n")), Found(one)) }).words

private fun PageScope.runs(full: Full, names: Names, explanations: Map<String, Trouble>) {
    rowsCard(full.runs, { "run ${it.id}" }) { run ->
        val began = names.words.began(run.began)?.let { if (run.began is Began.Event) exact((run.began as Began.Event).theirWords.text) else say(it) }
        val cause = explanations[run.id]
        val error = run.error.shown()?.let { if (cause == null) own(it) else say(TroubleWords.quote(Quoted(it, null))) }
        Row(
            cause?.let { sayCause(it.says) } ?: say(names.words.outcome(run)), began, end = timed { now -> names.words.age(run, now) }?.let { End.Value(it, Tone.Faint) }, tone = toneOf(run),
            note = error, noteTone = Tone.Brick, secondLetters = if (run.began is Began.Event) Letters.Code else Letters.Small,
        )
    }
}

private fun toneOf(run: Run): Tone = when (run.outcome) {
    Outcome.Succeeded -> Tone.Moss
    Outcome.Failed, Outcome.NeedsReconciling -> Tone.Brick
    Outcome.Cancelled, Outcome.Pending, is Outcome.Other -> Tone.Soft
    null -> Tone.Ink
}

private fun PageScope.installs(full: Full, on: ComputerName, names: Names) {
    if (full.installs.isEmpty()) return
    section(say(R.string.flow_installs))
    rowsCard(full.installs.withIndex().toList(), { "install ${it.index}" }) { (_, install) ->
        Row(
            say(names.words.install(install, on)), names.words.asked(install)?.let { say(it) }, end = timed { now -> names.words.age(install, now) }?.let { End.Value(it, Tone.Faint) },
            tone = toneOf(install),
        )
    }
}

private fun toneOf(install: Install): Tone = when (install.state) {
    InstallState.Approved, InstallState.Pending -> Tone.Ink
    InstallState.Declined, InstallState.Rejected, is InstallState.NotInstalled -> Tone.Brick
    InstallState.Expired, InstallState.Stale, is InstallState.Other -> Tone.Soft
}

/** What can be done, and what became of the last tap. While something is under way only that stands there, because nothing else can be done with this flow. */
@Composable
private fun ColumnScope.Buttons(sheet: OneFlowInFull, names: Names, actions: TroubleActions?, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit, leads: (HeldAutomation) -> Unit) {
    val card = sheet.card
    val tapped = card.tapped
    val presses = { what: Does -> does(OnAutomations.Press(card.key, what)) }
    if (tapped is Tapped.UnderWay) return OneButton(say(names.words.tapped(tapped, card.key.computer)), tapped.action, Press.UnderWay) {}
    if (tapped != null) Wash(null, Sign.Warning) {
        val refusal = names.changeExplanations[card.key]
        if (refusal == null) Paragraph(say(names.words.tapped(tapped, card.key.computer)), tone = Tone.Ink)
        else {
            TroubleLines(refusal.trouble, actions, inCard = true)
            refusal.approval?.let { id ->
                TextLink(say(R.string.voice_open_card), { goes(ToFlows.Approval(card.key.computer, id)) })
            }
        }
    }
    val held = names.held[card.key]
    val offered = listOfNotNull(Does.Pause.takeIf { card.offer.pause }, Does.Resume.takeIf { card.offer.resume || held != null }, Does.Uninstall.takeIf { card.offer.uninstall })
    if (held != null) HeldHere(held, actions) { leads(held) }
    val buttons = offered.filter { it != Does.Resume || held == null }
    val button = { one: Does -> @Composable { ActionButton(say(names.words.action(one)), one) { presses(one) } } }
    when (buttons.size) {
        0 -> Unit
        1 -> OneButton(say(names.words.action(buttons[0])), buttons[0], Press.Yes) { presses(buttons[0]) }
        // Today no computer offers all three at once. If one does, none of them is left out.
        2 -> TwoButtons(button(buttons[0]), button(buttons[1]))
        else -> for (one in buttons) OneButton(say(names.words.action(one)), one, Press.Yes) { presses(one) }
    }
    buttons.firstNotNullOfOrNull(names.words::note)?.let { Column(Modifier.padding(start = 24.dp, end = 24.dp, bottom = 12.dp)) { Paragraph(say(it), Letters.Small, isCentered = true) } }
}

private fun lookOf(action: Does) = when (action) {
    Does.Pause -> ButtonLook.Plain
    Does.Resume -> ButtonLook.Dark
    Does.Uninstall -> ButtonLook.DangerPlain
}

@Composable
private fun OneButton(words: Words, action: Does, press: Press, onPress: () -> Unit) = MainButton(words, onPress, press, lookOf(action))

/** Beside another one. */
@Composable
private fun ActionButton(words: Words, action: Does, onPress: () -> Unit) = Button44(words, onPress, look = lookOf(action))

@Composable
private fun Asks(question: Question, names: Names, does: (OnAutomations) -> Unit) {
    val dismisses = { does(OnAutomations.Dismiss) }
    val title = timed { now -> names.words.question(question, now).let { Timed(it.title, it.changesAt) } } ?: return
    val text = timed { now -> names.words.question(question, now).let { heading -> heading.text?.let { Timed(it, heading.changesAt) } } }
    Sheet(
        dismisses, title, text,
        foot = {
            MainButton(say(names.words.removes), { does(OnAutomations.Confirm(question.id)) }, look = ButtonLook.Danger)
            MainButton(say(R.string.cancel), dismisses, look = ButtonLook.Plain)
        },
    )
}
