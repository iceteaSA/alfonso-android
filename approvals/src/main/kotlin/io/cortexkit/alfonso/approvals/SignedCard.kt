package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.SaysItself
import io.cortexkit.alfonso.bridge.approval.Signed
import io.cortexkit.alfonso.bridge.approval.State
import io.cortexkit.alfonso.bridge.signed.Destination
import io.cortexkit.alfonso.bridge.signed.Facts
import io.cortexkit.alfonso.bridge.signed.Holder
import io.cortexkit.alfonso.bridge.signed.Install
import io.cortexkit.alfonso.bridge.signed.InstallRequest
import io.cortexkit.alfonso.bridge.signed.InstallWants
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.signed.Named
import io.cortexkit.alfonso.bridge.signed.Permission
import io.cortexkit.alfonso.bridge.signed.Request
import io.cortexkit.alfonso.bridge.signed.SecretUse
import io.cortexkit.alfonso.bridge.signed.SubjectKind
import io.cortexkit.alfonso.bridge.signed.Use
import io.cortexkit.alfonso.bridge.signed.VaultAccess
import io.cortexkit.alfonso.bridge.signed.VaultChange
import io.cortexkit.alfonso.bridge.signed.Wants
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.filed
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.then
import io.cortexkit.alfonso.bridge.approvalwords.DestinationWords
import io.cortexkit.alfonso.bridge.approvalwords.InstallRequestWords
import io.cortexkit.alfonso.bridge.approvalwords.InstallWords
import io.cortexkit.alfonso.bridge.approvalwords.RequestWords
import io.cortexkit.alfonso.bridge.approvalwords.Shown
import io.cortexkit.alfonso.bridge.approvalwords.SignedPermission
import io.cortexkit.alfonso.bridge.approvalwords.SignedWords as SharedSigned
import io.cortexkit.alfonso.bridge.approvalwords.VaultWords
import io.cortexkit.alfonso.words.applicationSentence

/**
 * The page of a card whose yes is a signature. **Nothing on it comes from the card's own words,** because nobody has signed them: the sentences are
 * made of what is signed. Only what an automation says about itself stands here as well, apart from all else and under a heading of its own.
 */
internal fun PageScope.signed(page: Page, signed: Signed, isExact: Boolean, turnsExact: () -> Unit, faces: (String) -> Face?, taps: Taps, end: String, shown: Shown, expanded: List<String>, unfolds: (String) -> Unit) {
    val facts = signed.facts
    val words = shown.signed
    item("question") { Question(page, facts, shown) }
    when (facts) {
        is Facts.SecretUse -> requests(signed, facts.secretUse, taps, words?.requests)
        is Facts.Permission -> permission("permission", facts.permission, signed, isAlone = true, words?.permissions?.singleOrNull())
        is Facts.Permissions -> facts.permissions.forEachIndexed { at, one -> permission("permission $at", one, signed, isAlone = false, words?.permissions?.getOrNull(at)) }
        is Facts.Install -> install(page, signed, facts.install, words)
        is Facts.VaultAccess -> item("access") { Access(facts.vaultAccess, words?.vault) }
        is Facts.RecoveryTransfer -> words?.transfer?.let { transfer ->
            // Both names and both ids come from the giving computer’s statement, not the phone’s address book.
            item("transfer") {
                RowsCard {
                    Row(say(transfer.title))
                    for (row in transfer.rows) row.line?.let { Line(say(row.title), say(it), tone = Tone.Ink) }
                }
            }
        }
        is Facts.Settings -> settings(signed, facts.settings, isExact, turnsExact, faces, words?.settings)
        null -> Unit
    }
    if (facts != null) lengths(page, signed, taps, words)
    endsHere(end)
    signed.saysItself?.let { saysItself(it, words?.install, expanded, unfolds) }
}

@Composable
private fun Question(page: Page, facts: Facts?, shown: Shown) = Wash(null) {
    val words = shown.signed
    if (facts == null) Box(Modifier.fillMaxWidth().padding(vertical = 6.dp), Alignment.Center) { SignOf(Sign.Devices, 30.dp, Tone.Amber) }
    words?.question?.title?.let { title ->
        Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(say(title), Letters.Large, isCentered = facts == null) }
    }
    words?.askerNote?.let { Paragraph(say(it), tone = Tone.Amber) }
    words?.question?.line?.let { Paragraph(say(it)) }
    Times(page, shown)
}

// ---- What a Fonso wants to use ----

/** A password passed to a program needs its own warning, not just the usual title for a saved item. */
internal fun Signed.programCanBeShown(words: SharedSigned?): Boolean {
    val requests = (facts as? Facts.SecretUse)?.secretUse?.requests ?: return true
    if (requests.none { it.says?.wants is Wants.Program }) return true
    val run = requests.singleOrNull()?.says?.wants as? Wants.Program ?: return false
    val labels = words?.requests?.singleOrNull() ?: return false
    return labels.program != null && words.question.line != null && labels.undoable != null &&
        (run.purpose.isBlank() || labels.why != null) && (run.expects.isBlank() || labels.expects != null) &&
        yes?.choice?.lasts == Lasts.Once
}

private fun PageScope.requests(signed: Signed, use: SecretUse, taps: Taps, words: List<RequestWords>?) {
    val program = use.requests.singleOrNull()?.says?.wants as? Wants.Program
    val labels = words?.singleOrNull()
    if (program != null && labels?.program != null) {
        item("program") { ProgramDetails(program, labels) }
        return
    }
    item("requests") {
        RowsCard { use.requests.forEachIndexed { at, one -> ARequest(signed, one, at, taps, words?.getOrNull(at)) } }
    }
    use.requests.forEachIndexed { at, one ->
        val sudo = one.says?.wants as? Wants.Sudo ?: return@forEachIndexed
        val requestWords = words?.getOrNull(at)
        if (sudo.purpose.isNotBlank()) item("why $at") { InTheirWords(requestWords?.why?.let { say(it) }, own(sudo.purpose)) }
        if (sudo.expects.isNotBlank()) item("expects $at") { InTheirWords(requestWords?.expects?.let { say(it) }, own(sudo.expects)) }
    }
}

/** Values are the signed facts. One paragraph per argument keeps quoting, empty arguments and reading order intact. */
@Composable
private fun ProgramDetails(run: Wants.Program, words: RequestWords) {
    val labels = words.program ?: return
    Card {
        Paragraph(say(labels.path), Letters.Small)
        Paragraph(exact(run.path), Letters.Code)
        run.file?.let { file ->
            Box(Modifier.padding(top = 14.dp)) { Paragraph(say(labels.file), Letters.Small) }
            Paragraph(exact(file), Letters.Code)
        }
        Box(Modifier.padding(top = 14.dp)) { Paragraph(say(labels.arguments), Letters.Small) }
        for (argument in run.argumentLines) {
            Box(Modifier.padding(top = 4.dp)) { Paragraph(exact(argument), Letters.Code) }
        }
        Box(Modifier.padding(top = 14.dp)) { Paragraph(say(labels.folder), Letters.Small) }
        Paragraph(exact(run.folder), Letters.Code)
        Box(Modifier.padding(top = 14.dp)) { Paragraph(say(labels.computer), Letters.Small) }
        Paragraph(say(labels.computerName), Letters.Body)
    }
    Card {
        words.why?.let {
            Paragraph(say(it), Letters.Small)
            Box(Modifier.padding(top = 4.dp)) { Paragraph(own(run.purpose), Letters.Voice) }
        }
        words.expects?.let {
            Box(Modifier.padding(top = 14.dp)) { Paragraph(say(it), Letters.Small) }
            Box(Modifier.padding(top = 4.dp)) { Paragraph(own(run.expects), Letters.Voice) }
        }
        words.undoable?.let { Box(Modifier.padding(top = 14.dp)) { Paragraph(say(it)) } }
    }
}

@Composable
private fun ARequest(signed: Signed, request: Request, at: Int, taps: Taps, words: RequestWords?) {
    val switch = signed.things.getOrNull(at)
    val says = request.says
    val note = words?.switch?.let { say(it) }
    val title = when (val wants = says?.wants) {
        is Wants.Secret -> own(wants.name)
        is Wants.Sudo -> own(wants.name)
        is Wants.Program -> say(R.string.no_unreadable)
        is Wants.Ssh -> exact("${wants.user}@${wants.host}:${wants.port}")
        null -> words?.unreadable?.let { say(it) } ?: say(R.string.no_unreadable)
    }
    val start = Start.ASign(Sign.Key, Tone.Amber)
    val id = switch?.id
    Column {
        if (id != null && switch.canChange) ActionRow(title, Action.Switch(switch.isOn) { taps.switch(id, it) }, start = start, note = note)
        else Row(title, start = start, note = note)
        if (says != null) Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) { WhatFor(says, words) }
    }
}

@Composable
private fun WhatFor(use: Use, words: RequestWords?) {
    when (val wants = use.wants) {
        is Wants.Program -> Unit // A complete, single request has its own layout above.
        is Wants.Secret -> {
            GoesTo(wants.goesTo, words?.destination)
            words?.signsIn?.let { Fact(Sign.Tick, say(it)) }
        }
        is Wants.Sudo -> {
            CodeBox(wants.command, isWhole = true)
            Box(Modifier.padding(top = 6.dp)) { Fact(Sign.Folder, exact(wants.folder)) }
            words?.undoable?.let { Fact(Sign.Undo, say(it)) }
        }
        is Wants.Ssh -> {
            CodeBox(wants.command, isWhole = true)
            Box(Modifier.padding(top = 6.dp)) { Fact(Sign.Folder, exact(wants.folder)) }
            Fact(Sign.Key, exact(wants.fingerprint))
        }
    }
    words?.askedFrom?.let { Fact(Sign.Computer, say(it)) }
}

/** Every place whole, with its port: it's a part of what is allowed. */
@Composable
private fun GoesTo(destination: Destination, words: DestinationWords?) {
    val things = when (destination) {
        is Destination.Key -> destination.rules.map { it.text }
        is Destination.Login -> destination.origins
        is Destination.Sudo -> destination.users
    }
    val only = things.singleOrNull()
    val title = words?.title?.let { say(it) } ?: return
    Fact(Sign.Globe, if (only == null) title else title + exact(only))
    if (only == null) for (place in things) Box(Modifier.padding(start = 27.dp)) { Paragraph(exact(place), Letters.Second, Tone.Ink) }
    words.keyPlace?.let { Fact(Sign.Lock, say(it)) }
}

// ---- How long ----

/** The key of the piece that says what it means when something lasts until it's revoked. */
internal const val FAR = "far"

private fun PageScope.lengths(page: Page, signed: Signed, taps: Taps, shared: SharedSigned?) {
    val chosen = signed.lengths.find { it.id == signed.length }
    val several = signed.lengths.size > 1
    if (several) {
        section(shared?.lengthsTitle?.let { say(it.applicationSentence()) } ?: say(R.string.how_long))
        item("lengths") {
            // Two that last equally long differ in whom they cover, and then it stands on them.
            val words = signed.lengths.mapIndexed { at, _ ->
                shared?.lengths?.getOrNull(at)?.sentence?.let { say(it) } ?: say(R.string.how_long)
            }
            Chips(words, setOfNotNull(signed.lengths.indexOf(chosen).takeIf { it >= 0 }), { at -> if (page.state is State.Open) taps.length(signed.lengths[at].id) })
        }
    }
    if (chosen == null) return
    item("reaches") {
        Column(Modifier.padding(start = 20.dp, end = 20.dp, top = if (several) 8.dp else 0.dp, bottom = 12.dp)) {
            if (!several) shared?.lengths?.singleOrNull()?.sentence?.let { Fact(Sign.Clock, say(it)) }
            shared?.covers.orEmpty().forEach { Fact(Sign.People, say(it)) }
            shared?.reach?.let { Fact(Sign.Computer, say(it)) }
        }
    }
    shared?.lastsLong?.let { far -> item(FAR) { Wash(say(far.title)) { far.line?.let { Paragraph(say(it), tone = Tone.Ink) } } } }
}

// ---- Permissions ----

private fun PageScope.permission(key: String, permission: Permission, signed: Signed, isAlone: Boolean, words: SignedPermission?) {
    // Each line is a row of its own for the list, because a permission can have dozens and only those that are seen should be made.
    val lines = buildList<@Composable () -> Unit> {
        for ((at, row) in permission.rows.withIndex()) {
            val said = words?.rows?.getOrNull(at)
            add { Holds(row.holder, said?.holder) }
            // A secret has no other name than its id: that's what the person called it.
            val name = row.subject.name
            val isItsName = row.subject.kind == SubjectKind.Secret && name.name == null
            add {
                val value = if (isItsName) exact(name.id) else name.name?.let(::own) ?: said?.unnamed?.let { say(it) }
                said?.subject?.let { if (value == null) Row(say(it)) else Line(say(it), value) }
            }
            // Nobody signs the name of a package, so its exact id always stands here.
            val id = if (row.subject.kind == SubjectKind.Package) name.id else name.apart
            if (!isItsName && id != null && id != name.name) add { Exactly(id) }
            row.resource?.let { what ->
                add { said?.resource?.let { Line(say(it), if (what.label == what.key) exact(what.key) else own(what.label)) } }
                // The label is the guard's word, and the key is what counts.
                if (what.label != what.key) add { Exactly(what.key) }
            }
            for ((which, ability) in row.abilities.withIndex()) add {
                // The English name is what is signed. Where nobody has translated exactly that, it stands here itself.
                val name = said?.abilities?.getOrNull(which)?.sentence?.let { say(it) } ?: filed(null, ability.label) ?: own(ability.label)
                said?.effects?.getOrNull(which)?.let { Line(say(it), name) }
            }
            said?.methods?.let { add { Inside { Fact(Sign.Filter, say(it)) } } }
            row.subject.destination?.let { add { Inside { GoesTo(it, said?.destination) } } }
            said?.signsIn?.let { add { Inside { Fact(Sign.Tick, say(it)) } } }
        }
        if (words != null) add { Inside { Reaches(words) } }
    }
    rowsCard(lines.withIndex().toList(), { "$key ${it.index}" }) { it.value() }
}

/** Where it counts and how long. With a choice of how long, each choice says it for itself below the card. */
@Composable
private fun Reaches(words: SignedPermission) {
    words.computers?.let { Fact(Sign.Computer, say(it)) }
    words.lasts?.let { Fact(Sign.Clock, say(it)) }
    words.replaces?.let { Fact(Sign.Undo, say(it)) }
}

@Composable
private fun Inside(content: @Composable () -> Unit) = Column(Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) { content() }

@Composable
private fun Exactly(id: String) = Box(Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) { Paragraph(exact(id), Letters.Code, Tone.Soft) }

@Composable
private fun Holds(holder: Holder, words: io.cortexkit.alfonso.bridge.sentences.Sentence?) {
    val id = when (holder) {
        is Holder.Fonso -> holder.name.apart
        is Holder.Project -> holder.named.apart
        is Holder.Package -> holder.named.id
        is Holder.Automation -> holder.automation.installId
        Holder.Computer -> null
    }
    val sign = when (holder) {
        is Holder.Fonso -> Sign.Person
        is Holder.Project -> Sign.Folder
        is Holder.Package -> Sign.Box
        is Holder.Automation -> Sign.Flow
        Holder.Computer -> Sign.Computer
    }
    Row(words?.let { say(it) }, id?.let(::exact), Start.ASign(sign))
}

private val Named.apart get() = id.takeIf { needsId || name == null }

// ---- An automation ----

private fun PageScope.install(page: Page, signed: Signed, install: Install, words: SharedSigned?) {
    val show = words?.install
    item("install") {
        Card {
            show?.runsOn?.let { Fact(Sign.Computer, say(it)) }
            show?.version?.let { Fact(Sign.Flow, say(it)) }
        }
    }
    if (install.permissions.isEmpty() && install.requests.isEmpty()) return
    section(show?.allows?.let { say(it.applicationSentence()) } ?: say(R.string.install_you_allow))
    install.permissions.forEachIndexed { at, one -> permission("install permission $at", one.permission, signed, isAlone = false, words?.permissions?.getOrNull(at)) }
    install.requests.forEachIndexed { at, one -> item("install request $at") { Wanted(one, show?.requests?.getOrNull(at)) } }
}

@Composable
private fun Wanted(request: InstallRequest, words: InstallRequestWords?) = RowsCard {
    val name = when (val wants = request.wants) {
        is InstallWants.Connection -> wants.name
        is InstallWants.SavedKey -> wants.name
        is InstallWants.Secret -> wants.name
    }
    Row(own(name), words?.subject?.let { say(it) }, Start.ASign(if (request.wants is InstallWants.Connection) Sign.Plug else Sign.Key, Tone.Amber))
    Inside {
        (request.wants as? InstallWants.Connection)?.provider?.let { Fact(Sign.Link, own(it)) }
        GoesTo(request.goesTo, words?.destination)
        words?.methods?.let { Fact(Sign.Filter, say(it)) }
        words?.lasts?.let { Fact(Sign.Clock, say(it)) }
    }
}

/** It's no reason for a yes, so it stands last, and nothing of it looks like what is signed. */
private fun PageScope.saysItself(itself: SaysItself, words: InstallWords?, expanded: List<String>, unfolds: (String) -> Unit) {
    section(words?.saysItself?.let { say(it.applicationSentence()) } ?: say(R.string.install_says_itself))
    val title = itself.title?.takeIf { it.isSeen }
    val facts = itself.facts.filter { it.value.isSeen }
    if (title != null || facts.isNotEmpty() || itself.warnings.isNotEmpty()) item("itself") {
        RowsCard {
            if (title != null) Row(title.cardWords())
            for (warning in itself.warnings) Row(warning.cardWords(), tone = Tone.Amber)
            for (fact in facts) Line(fact.label.cardWords(), fact.value.cardWords(::wordsOf))
        }
    }
    for ((key, text) in listOf("explanation" to itself.explanation, "changes" to itself.changes, "preview" to itself.preview)) {
        labeled("itself $key", text, null)
    }
    itself.comparison?.let { comparison(it, words?.comparison) }
    capabilities(itself.capabilities, words?.capabilities)
    itself.dryRun?.let { trial(it, words?.trial) }
    itself.source?.let { source(it, words?.source, expanded, unfolds) }
}

// ---- Access to the vault ----

@Composable
private fun Access(access: VaultAccess, words: VaultWords?) = Card {
    when (val change = access.change) {
        is VaultChange.TakesIn -> {
            for (grant in words?.grants.orEmpty()) Fact(Sign.Key, say(grant), Tone.Ink)
            words?.askedName?.let { Fact(Sign.Plug, say(it)) }
            // The label is the plugin's own word, so it stands there as its word.
            change.label?.takeIf { it.isNotBlank() }?.let { Fact(Sign.Quote, own(it)) }
        }
        is VaultChange.Gives -> words?.grants?.singleOrNull()?.let { Fact(Sign.Key, say(it), Tone.Ink) }
    }
    words?.lasts?.let { Fact(Sign.Clock, say(it)) }
}
