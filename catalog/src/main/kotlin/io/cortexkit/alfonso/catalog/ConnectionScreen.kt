package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.connections.Access
import io.cortexkit.alfonso.bridge.connections.ChangeKind
import io.cortexkit.alfonso.bridge.connections.ChangeState
import io.cortexkit.alfonso.bridge.connections.ConnectionPage
import io.cortexkit.alfonso.bridge.connections.Effect
import io.cortexkit.alfonso.bridge.connections.Facts
import io.cortexkit.alfonso.bridge.connections.PartOfPolicies
import io.cortexkit.alfonso.bridge.connections.PartOfSandbox
import io.cortexkit.alfonso.bridge.connections.Policies
import io.cortexkit.alfonso.bridge.connections.Reach
import io.cortexkit.alfonso.bridge.connections.Refused
import io.cortexkit.alfonso.bridge.connections.Removal
import io.cortexkit.alfonso.bridge.connections.RuleEffect
import io.cortexkit.alfonso.bridge.connections.RuleRow
import io.cortexkit.alfonso.bridge.connections.RuleSharing
import io.cortexkit.alfonso.bridge.connections.SettingNow
import io.cortexkit.alfonso.bridge.connections.SettingRow
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.ConnectionsPage
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.OnConnections
import io.cortexkit.alfonso.bridge.features.OpenConnection
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Option
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.bridge.causes.Trouble as Cause
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.words.ConnectionWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

/** One connection: what is wrong with it, what the Fonsos may do with it, the exceptions, and what was done in the person's name. */
@Composable
fun ConnectionScreen(page: ConnectionsPage?, isOnTop: Boolean, means: Means?, does: (OnConnections) -> Unit, goes: (ToConnections) -> Unit, actions: TroubleActions? = null) {
    val one = page?.one
    val title = page?.titleOf(one)
    /** What a small sheet is open for: the setting of an action, or one rule. */
    var setting by rememberSaveable { mutableStateOf<String?>(null) }
    var rule by rememberSaveable { mutableStateOf<String?>(null) }
    Page(
        title?.let { nameOf(it) }, { goes(ToConnections.Back) }, say(R.string.page_back), hasCome = one != null,
        pull = Pull(say(R.string.quotas_refresh), one?.reading == true && one.facts != null) { does(OnConnections.Pull) },
    ) {
        if (page == null || one == null) return@Page
        overOf(one)?.let { return@Page item("over") { Empty(say(it), Sign.Link) } }
        whose(page, one)
        ConnectionWords.standing(one.standing, one.computer)?.let { item("standing") { Trouble(it) { does(OnConnections.Pull) } } }
        one.facts?.let { facts(it, one, does, goes, (page.at as? ConnectionsAt.One)?.openConnection ?: OpenConnection(one.key, null), page.problemExplanation, actions) }
        // What became of a rule for all computers is said once, at the rules or on its draft, and never beside a "Not added".
        if (page.sharing == null || one.change?.kind !is ChangeKind.AddRule) change(one, page.changeExplanation, actions)
        val outcome = page.sharing.takeIf { page.sharingOfDraft == null }
        policies(one, page.faces, does, { setting = it }, { if (outcome != null) sharing(outcome) }) { rule = it }
        one.sandbox?.let { sandbox(it, one) }
        uses(page, one, does, goes)
    }
    val policies = (one?.policies as? PartOfPolicies.Is)?.value
    policies?.settings?.find { it.action != null && it.action == setting }?.let { SettingSheet(it, one!!.canChange, does) { setting = null } }
    policies?.rules?.find { it.id == rule }?.let { RuleSheet(it, page.faces, does) { rule = null } }
    // A page above this one has its own sheets.
    if (page == null || !isOnTop) return
    page.draft?.let { DraftSheet(it, page, means, does, actions) }
    page.ruleSheet?.let { RuleSigningSheet(it, page.cannotSign, means, does) }
    page.oneUse?.let { UseSheet(it, page.faces) { does(OnConnections.CloseUse) } }
}

@Composable
private fun Trouble(words: Sentence, onAgain: () -> Unit) = Wash(null) {
    Paragraph(say(words), tone = Tone.Ink)
    SmallButton(say(ConnectionWords.tryAgain()), onAgain)
}

/** How it is, and what is in its way. */
private fun PageScope.facts(facts: Facts, one: ConnectionPage, does: (OnConnections) -> Unit, goes: (ToConnections) -> Unit, open: OpenConnection, explanation: Cause?, actions: TroubleActions?) {
    val state = listOfNotNull(ConnectionWords.factsState(facts, one.computer), ConnectionWords.startError(facts.startError))
    if (state.isNotEmpty()) item("state") {
        Wash(say(state.first())) {
            for (words in state.drop(1)) Paragraph(say(words), tone = Tone.Ink)
            ConnectionWords.startErrorVariable(facts.startError)?.let { Paragraph(say(it), Letters.Code, Tone.Ink) }
            if (explanation != null) TroubleLines(explanation, actions, inCard = true)
            else ConnectionWords.problem(facts)?.let { Paragraph(say(it), tone = Tone.Ink) }
        }
    }
    facts.needsAccess?.let { needs ->
        item("needs access") {
            val card = needs.card
            // The approval that waits for the person is the way to give it. Without one only the computer can.
            Wash(if (card != null) say(ConnectionWords.waitsForCardLabel()) else say(R.string.conn_needs_more_access)) {
                for (line in ConnectionWords.needsAccessItems(needs)) Paragraph(say(line), tone = Tone.Ink)
                if (card != null) SmallButton(say(ConnectionWords.openCardLabel()), { does(OnConnections.OpenCard(card)) })
                else Paragraph(say(ConnectionWords.signInOn(one.computer)))
            }
        }
    }
    facts.lacksAccess?.let { lacks ->
        val name = facts.title.name?.text
        item("lacks access") {
            Wash(say(ConnectionWords.lacksAccessLabel(null))) {
                Paragraph(say(ConnectionWords.lacksAccessIntro(name)), tone = Tone.Ink)
                for (line in ConnectionWords.lacksAccessItems(lacks)) Paragraph(say(line), tone = Tone.Ink)
                Paragraph(say(ConnectionWords.lacksAccessLines(lacks, name, one.computer).last()))
            }
        }
    }
    val tools = facts.tools
    val asks = facts.askForAccess
    if (tools != null || asks != null) item("access") {
        RowsCard {
            if (tools != null) Row(
                say(R.string.pkg_tools_label), end = End.Arrow, onTap = { goes(ToConnections.Deeper(ConnectionsAt.Tools(open))) }, note = ConnectionWords.toolCounts(tools)?.let { say(it) },
            )
            if (asks != null) {
                val isChanging = one.change?.let { it.kind is ChangeKind.AskForAccess && it.state is ChangeState.Saving } == true
                val press = if (isChanging) Press.UnderWay else if (one.canChange) Press.Yes else Press.Not(ConnectionWords.standing(one.standing, one.computer)?.let { say(it) } ?: say(R.string.conn_saving))
                ActionRow(say(R.string.conn_ask_access_label), Action.Switch(asks, press) { does(OnConnections.AskForAccess(it)) }, ConnectionWords.askForAccessNote(asks)?.let { say(it) })
            }
        }
    }
    ConnectionWords.enabledFor(facts.enabledFor)?.let { note(say(it)) }
}

/** What became of the last change. A saved one says nothing, because the page shows it. */
internal fun PageScope.change(one: ConnectionPage, explanation: Cause?, actions: TroubleActions?) {
    val change = one.change ?: return
    // The sheet of the draft says it while it's open.
    if (change.kind is ChangeKind.AddRule && change.state is ChangeState.Saving) return
    val words = ConnectionWords.change(change, one.computer) ?: return
    item("change") {
        if (change.state is ChangeState.Saving || change.state == ChangeState.Checking) RowsCard { Row(say(words), start = Start.AWheel) }
        else Wash(null) {
            val refusal = (change.state as? ChangeState.Refused)?.refused
            if (explanation == null || refusal !is Refused.Other) Paragraph(say(words), tone = Tone.Ink)
            if (explanation != null) TroubleLines(explanation, actions, inCard = true)
            else refusal?.let(ConnectionWords::refusedOwn)?.let { Paragraph(say(it)) }
        }
    }
}

/** How far the last rule for all computers is on its way. */
private fun PageScope.sharing(sharing: RuleSharing) = item("sharing") {
    val words = say(ConnectionWords.sharing(sharing))
    if (sharing == RuleSharing.Adding || sharing == RuleSharing.Publishing) RowsCard { Row(words, start = Start.AWheel) }
    else Wash(null) { Paragraph(words, tone = Tone.Ink) }
}

/** @param afterRules what stands below the rules. It's there as well while they can't be read. */
private fun PageScope.policies(
    one: ConnectionPage, faces: List<FaceOf>, does: (OnConnections) -> Unit, onSetting: (String) -> Unit, afterRules: PageScope.() -> Unit, onRule: (String) -> Unit,
) {
    val policies = when (val part = one.policies) {
        PartOfPolicies.Reading -> {
            // A computer that doesn't answer will not say it either, and the page says that already.
            if (one.standing == io.cortexkit.alfonso.bridge.connections.Standing.Here) item("policies") { RowsCard { Row(say(R.string.conn_policies_reading), start = Start.AWheel) } }
            return afterRules()
        }
        PartOfPolicies.CantRead -> {
            item("policies") { Trouble(ConnectionWords.policiesPart(part)!!) { does(OnConnections.Pull) } }
            return afterRules()
        }
        is PartOfPolicies.Is -> part.value
    }
    section(say(ConnectionWords.whatFonsosHeading()))
    rowsCard(policies.settings.withIndex().toList(), { "setting ${it.index}" }) { (_, row) -> ASetting(row, one.canChange && WaysOut.areOpen, onSetting) }
    if (policies.mailIsApart) note(say(R.string.conn_mail_apart))
    section(say(ConnectionWords.rulesHeading()))
    rowsCard(policies.rules, { "rule ${it.id}" }) { ARule(it, faces) { onRule(it.id) } }
    for (words in notes(policies)) note(say(words))
    afterRules()
    // The invented computer of the demo shows its rules and takes no new ones.
    if (policies.canAddRule && WaysOut.areOpen) item("add") {
        MainButton(say(ConnectionWords.addRuleLabel()), { does(OnConnections.StartRule) }, if (one.canChange) Press.Yes else Press.UnderWay, ButtonLook.Plain)
    }
}

private fun notes(policies: Policies) = ConnectionWords.policiesNotes(policies.copy(mailIsApart = false))

@Composable
private fun ASetting(row: SettingRow, canChange: Boolean, onTap: (String) -> Unit) {
    val action = row.action
    val isOffered = action != null && row.choices.isNotEmpty() && canChange
    val now = End.Value(say(ConnectionWords.settingNow(row.now)), if ((row.now as? SettingNow.Is)?.effect == Effect.Block) Tone.Brick else Tone.Ink)
    Row(
        say(ConnectionWords.settingName(row.name)), ConnectionWords.settingOrigin(row)?.let { say(it) }, if (row.changing) Start.AWheel else null, if (isOffered) now + End.Down else now,
        if (isOffered) ({ onTap(action) }) else null,
    )
}

@Composable
private fun ARule(rule: RuleRow, faces: List<FaceOf>, onTap: () -> Unit) = Row(
    dotted(listOf(say(ConnectionWords.whoLine(rule.who)), say(ConnectionWords.actionLine(rule.action)))), ConnectionWords.ruleReachLine(rule)?.let { say(it) }, startOf(rule.who, faces),
    End.Value(say(ConnectionWords.ruleEffect(rule.effect)), toneOf(rule.effect)), onTap, note = lines(ConnectionWords.ruleNotes(rule).map { say(it) }), noteTone = Tone.Soft,
)

private fun toneOf(effect: RuleEffect?) = when (effect) {
    RuleEffect.Allow -> Tone.Moss
    RuleEffect.Deny -> Tone.Brick
    null -> Tone.Soft
}

private fun PageScope.sandbox(part: PartOfSandbox, one: ConnectionPage) {
    section(say(ConnectionWords.sandboxHeading(one.computer)))
    ConnectionWords.sandboxPart(part)?.let { return item("sandbox") { RowsCard { Row(say(it), start = if (part == PartOfSandbox.Reading) Start.AWheel else null) } } }
    val sandbox = (part as? PartOfSandbox.Is)?.value ?: return
    item("sandbox") {
        Card {
            Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                Paragraph(say(ConnectionWords.accessTitle(sandbox.access)), Letters.Title, if (sandbox.access is Access.Full) Tone.Amber else Tone.Ink)
                for (words in ConnectionWords.accessDetails(sandbox, one.computer)) Paragraph(say(words))
                for (folder in sandbox.folders) Paragraph(exact(folder.text), Letters.Code)
            }
        }
    }
    item("server") {
        RowsCard {
            Row(say(ConnectionWords.serverState(sandbox.server, one.computer)))
            sandbox.workingFolder?.let { Line(say(ConnectionWords.workingFolderLabel()), exact(it.text)) }
        }
    }
    note(say(ConnectionWords.sandboxChangeNote(one.computer)))
}

private fun PageScope.uses(page: ConnectionsPage, one: ConnectionPage, does: (OnConnections) -> Unit, goes: (ToConnections) -> Unit) {
    section(say(ConnectionWords.doneHeading()))
    val open = (page.at as? ConnectionsAt.One)?.openConnection ?: OpenConnection(one.key, null)
    if (one.uses.isNotEmpty()) item("uses") {
        RowsCard {
            for (use in one.uses) AUse(use, withDay = true) { does(OnConnections.OpenUse(use.id)) }
            Row(say(ConnectionWords.seeAllLabel()), end = End.Arrow, onTap = { goes(ToConnections.Deeper(ConnectionsAt.History(open))) }, tone = Tone.Link)
        }
    }
    // The wheel above the page says already that something is being read.
    for (words in ConnectionWords.usesNotes(one.usesState.copy(reading = one.usesState.reading && one.uses.isEmpty()))) note(say(words))
}

// ---- Small sheets ----

/** What an action may do. "Allow" asks the person who they are, and says so. */
@Composable
private fun SettingSheet(row: SettingRow, canChange: Boolean, does: (OnConnections) -> Unit, onClose: () -> Unit) =
    Sheet(onClose, say(ConnectionWords.settingName(row.name)), ConnectionWords.settingOrigin(row)?.let { say(it) }) {
        val now = (row.now as? SettingNow.Is)?.effect
        // The one with which the sheet was opened. If the setting has become another one by now, the core does nothing.
        val stamp = remember { row.stamp }
        for (choice in row.choices) {
            Option(
                say(ConnectionWords.settingChoiceLabel(choice)), choice.effect == now, {
                    val action = row.action
                    if (action != null && !choice.isSet) does(OnConnections.Set(action, stamp, choice.effect))
                    onClose()
                },
                if (choice.isSet) null else ConnectionWords.settingChoiceNote(choice)?.let { say(it) }, if (canChange) Press.Yes else Press.UnderWay,
            )
        }
        MainButton(say(R.string.cancel), onClose, look = ButtonLook.Plain)
    }

/** One rule whole, with the way to remove it. What removing means is asked on a sheet of its own, by the page of the permissions. */
@Composable
private fun RuleSheet(rule: RuleRow, faces: List<FaceOf>, does: (OnConnections) -> Unit, onClose: () -> Unit) =
    Sheet(onClose, say(ConnectionWords.ruleHeading()), foot = {
        ConnectionWords.removalOffer(rule.removal)?.let {
            MainButton(say(it), {
                onClose()
                does(OnConnections.RemoveRule(rule.id, rule.stamp))
            }, look = ButtonLook.DangerPlain)
        }
        if (rule.removal == Removal.Underway) MainButton(say(R.string.conn_removing), {}, Press.UnderWay, ButtonLook.Plain)
        MainButton(say(R.string.page_close), onClose, look = ButtonLook.Plain)
    }) {
        RowsCard {
            Row(say(ConnectionWords.whoLine(rule.who)), start = startOf(rule.who, faces), over = say(ConnectionWords.whoLabel()))
            Row(say(ConnectionWords.actionLine(rule.action)), over = say(ConnectionWords.whatLabel()))
            Row(reachOf(rule.reach), over = if (rule.reach == Reach.Everything) null else say(ConnectionWords.toLabel()))
            Row(say(ConnectionWords.ruleEffect(rule.effect)), tone = toneOf(rule.effect), over = say(ConnectionWords.ruleHeading()), note = lines(ConnectionWords.ruleNotes(rule).map { say(it) }), noteTone = Tone.Soft)
        }
        rule.stoppedBy?.rule?.let { by -> RowsCard { ARule(by, faces) {} } }
    }
