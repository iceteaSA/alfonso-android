package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.AccessBox
import io.cortexkit.alfonso.bridge.install.ChoiceKind
import io.cortexkit.alfonso.bridge.install.Choices
import io.cortexkit.alfonso.bridge.install.Content
import io.cortexkit.alfonso.bridge.install.Files
import io.cortexkit.alfonso.bridge.install.Flow
import io.cortexkit.alfonso.bridge.install.From
import io.cortexkit.alfonso.bridge.install.Line
import io.cortexkit.alfonso.bridge.install.NoYes
import io.cortexkit.alfonso.bridge.install.Package
import io.cortexkit.alfonso.bridge.install.PackageKind
import io.cortexkit.alfonso.bridge.install.Plugin
import io.cortexkit.alfonso.bridge.install.PluginRow
import io.cortexkit.alfonso.bridge.install.Prose
import io.cortexkit.alfonso.bridge.install.Review
import io.cortexkit.alfonso.bridge.install.Section
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.bridge.install.Status
import io.cortexkit.alfonso.bridge.install.UsedBy
import io.cortexkit.alfonso.bridge.install.What
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CardMark
import io.cortexkit.alfonso.ui.ChipOf
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.FonsoChips
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MayRow
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PackageHead
import io.cortexkit.alfonso.ui.PackageSign
import io.cortexkit.alfonso.ui.PackageWords
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Publisher
import io.cortexkit.alfonso.ui.Revealed
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TickLine
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.Allowed
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.OutsideApprovalWords
import io.cortexkit.alfonso.words.InstallWords
import io.cortexkit.alfonso.words.R

/**
 * Everything that a computer has found out about an installation, from top to bottom: what the person has to know first, what they have to tick,
 * each package with what it may do, what it needs, what there is to choose, and who uses it.
 *
 * What changes the decision stands here unfolded. Only the author's longer account of a flow and its program are behind a row of their own.
 */
internal fun PageScope.review(of: OfSheet, onDetails: (String) -> Unit) {
    val sheet = of.sheet
    val review = sheet.review
    item("head") { Head(of) }
    // Right below the head: a tap on the yes leads here, see `PLACE_OF_BOXES`.
    for (box in sheet.access) item("box ${box.`package`}") { MoreAccess(box) { of.does(OnCatalog.TickAccess(sheet.version, box.`package`, it)) } }
    // The part after this one says that the review has changed, together with what is different.
    sheet.line?.takeUnless { it == Line.ReviewChanged && sheet.changed != null }?.let { line -> item("line") { Wash(null) { Paragraph(say(InstallWords.line(line, of.computer)), tone = Tone.Ink) } } }
    if (sheet.changed != null) item("changed") { Changed(of) }
    when (val state = sheet.state) {
        State.Checking -> item("checking") { RowsCard { for (words in InstallWords.state(state)) Row(say(words), start = Start.AWheel) } }
        is State.Failed -> item("failed") {
            Wash(null) { for (words in InstallWords.failureLines(state.failure, of.computer)) Paragraph(say(words), tone = Tone.Ink) }
        }
        else -> Unit
    }
    if (review == null) return
    first(of, review)
    packages(of, review, onDetails)
    for ((at, section) in review.sections.withIndex()) (section.content as? Content.Text)?.let { text(at, section, it) }
    needs(review)
    for (choices in review.choices) choices(of, choices)
    ticksAllow(of)
    review.update?.let { users(of, it.usedBy) }
    item("end") {
        val words = timed(isSteady = true) { InstallWords.expires(sheet.end, it) } ?: InstallWords.endNote(sheet.end)?.let { say(it) }
        if (words != null) Note(words)
    }
}

internal fun Prose.shown(): List<Revealed> = paragraphs.map { it.shown() }

@Composable
internal fun Head(of: OfSheet, withSummary: Boolean = true) {
    val asked = of.sheet.asked
    val subject = of.sheet.review?.subject
    val its = of.sheet.review?.packages?.find { it.name == subject?.name }
    PackageHead(
        of.sign(asked.kind, asked.name), subject?.let { say(InstallWords.subjectTitleLine(it)) } ?: own(asked.title ?: asked.name), its?.let { publisherOf(it) }, exact(asked.name),
        summary = if (withSummary) subject?.summary?.shown().orEmpty() else emptyList(),
    )
}

/** The picture of a package is only there when the catalog has brought it for the page below. */
private fun OfSheet.sign(kind: PackageKind, name: String): PackageSign {
    val row = page.list.rows.find { it.id.name == name } ?: page.`package`?.its?.row?.takeIf { it.id.name == name }
    return PackageSign(signOf(kind), pictures.of(row?.picture))
}

@Composable
private fun publisherOf(its: Package): Publisher =
    publisher(InstallWords.publisherLine(its.from, its.version, (its.status as? Status.Updated)?.from), (its.from as? From.Publisher)?.isCertified == true)

/** One box for each automation that could do more. It's empty in every new review, and the yes waits for it. */
@Composable
private fun MoreAccess(box: AccessBox, onTick: (Boolean) -> Unit) = Wash(null) {
    Paragraph(say(InstallWords.accessTitle(box)), Letters.Title)
    for (more in box.more) {
        Paragraph(say(InstallWords.moreLine(more)), tone = Tone.Ink)
        InstallWords.moreName(more)?.let { Paragraph(exact(it), Letters.Code, Tone.Soft) }
    }
    TickLine(say(InstallWords.accessAllow(box)), box.ticked, onTick)
}

/** What is different from the review that was there before. That one is gone, and with it every yes to it. */
@Composable
private fun Changed(of: OfSheet) = Wash(say(R.string.pkg_review_changed)) {
    for ((name, aspects) in InstallWords.differenceLines(of.sheet.changed?.packages.orEmpty())) {
        Paragraph(say(name), Letters.Second, Tone.Ink)
        for (aspect in aspects) Paragraph(say(aspect), Letters.Small)
    }
}

/** What stands above the packages, because nobody should decide before they have read it. */
private fun PageScope.first(of: OfSheet, review: Review) {
    InstallWords.proposalNote(review) { id -> of.fonsoName(id) }?.let { note(say(it)) }
    if (review.proposal != null) note(say(InstallWords.partOfRequestLabel()))
    if (of.sheet.asked.what == What.Add && of.sheet.asked.kind == PackageKind.Persona) note(say(R.string.pkg_persona_note))
    val notChecked = InstallWords.notCheckedLines(review.notChecked, of.page.computers.nameOf(of.sheet.computer.id))
    if (notChecked.isNotEmpty()) item("not checked") { Wash(say(notChecked.first())) { for (words in notChecked.drop(1)) Paragraph(say(words), tone = Tone.Ink) } }
    if (of.sheet.noYes.isAboutFlaws) {
        item("flaws") { Wash(null) { for (words in InstallWords.flaws(review.flaws)) Paragraph(say(words), tone = Tone.Ink) } }
    }
    val outside = review.packages.filter { InstallWords.fromIsOutside(it.from) != null && it.status != Status.Removed && it.status != Status.Present }
    if (outside.isNotEmpty()) item("outside") {
        Wash(null) {
            Paragraph(say(R.string.pkg_outside_publisher), tone = Tone.Ink)
            if (review.packages.size > 1) for (one in outside) Paragraph(exact(one.name), Letters.Code, Tone.Soft)
        }
    }
    for ((name, warnings) in warnings(review)) item("warnings $name") {
        Wash(if (review.packages.size > 1) own(name) else null) { for (one in warnings) for (words in one.shown()) Paragraph(words, Letters.Second) }
    }
}

private val NoYes?.isAboutFlaws get() = this is NoYes.UpdateTheApp || this is NoYes.NotClear || this is NoYes.Hidden

private fun warnings(review: Review): List<Pair<String, List<Prose>>> = review.sections.flatMap { section ->
    when (val content = section.content) {
        is Content.Text -> emptyList()
        is Content.Flows -> content.flows.map { it.`package` to it.warnings }
        is Content.Plugins -> content.plugins.map { it.`package` to it.warnings }
    }
}.filter { it.second.isNotEmpty() }

internal fun OfSheet.fonsoName(id: String): String? = page.`package`?.its?.users?.fonsos?.find { it.id.text == id }?.name

// ---- The packages ----

private fun PageScope.packages(of: OfSheet, review: Review, onDetails: (String) -> Unit) {
    val flows = review.sections.flatMap { (it.content as? Content.Flows)?.flows.orEmpty() }.associateBy { it.`package` }
    val plugins = review.sections.flatMap { (it.content as? Content.Plugins)?.plugins.orEmpty() }.associateBy { it.`package` }
    val files = review.update?.files.orEmpty().associateBy { it.`package` }
    // With only one that brings others along nobody has to read which one it is.
    val hasSeveralParents = review.packages.flatMapTo(HashSet()) { it.parents }.minus(review.subject.name).size > 1
    var isBelowParent = false
    for (one in review.packages) {
        val flow = flows[one.name]
        val plugin = plugins[one.name]
        val isSubject = one.name == review.subject.name
        val comesAlong = !isSubject && one.parents.any { it != review.subject.name }
        if (comesAlong && !isBelowParent && !hasSeveralParents) note(say(InstallWords.includedWithParentLabel()))
        isBelowParent = comesAlong
        val hasOwn = flow != null || plugin != null || files[one.name] != null || one.skills.isNotEmpty() || one.needsApprovalHere
        if (!isSubject || hasOwn) item("package ${one.name}", "package") { APackage(of, one, isSubject, flow, plugin, files[one.name], hasSeveralParents && comesAlong, onDetails) }
        if (plugin != null) actions(plugin)
    }
}

@Composable
private fun APackage(of: OfSheet, one: Package, isSubject: Boolean, flow: Flow?, plugin: Plugin?, files: Files?, namesParents: Boolean, onDetails: (String) -> Unit) = RowsCard {
    val title = flow?.title?.let { InstallWords.prose(it).firstOrNull() }
    if (!isSubject) Inside {
        PackageWords(
            // Without a title its exact name stands there, and nobody has to read that twice.
            of.sign(one.kind, one.name), title?.let { say(it) } ?: exact(one.name), publisherOf(one), if (title == null) null else exact(one.name),
            (flow?.purpose ?: one.summary).shown(), CardMark(say(InstallWords.status(one.status, one.needsApprovalHere)), toneOf(one.status, one.needsApprovalHere)),
        )
    } else if (one.needsApprovalHere) Row(say(InstallWords.status(one.status, true)), start = Start.ASign(Sign.Shield, Tone.Amber))
    if (namesParents) MayRow(say(InstallWords.includedWithParentLabel()), one.parents.map(::exact))
    if (flow != null) OfFlow(flow, isSubject, one)
    if (plugin != null) OfPlugin(plugin)
    if (one.skills.isNotEmpty()) MayRow(say(R.string.pkg_aspect_skills), one.skills.map(::own), Sign.Book)
    if (flow != null) Row(say(InstallWords.detailsLabel()), end = End.Arrow, onTap = { onDetails(one.name) })
    if (files != null) {
        val cannot = InstallWords.filesComparable(files)
        if (cannot == null) Row(say(InstallWords.compareLabel()), end = End.Arrow, onTap = { of.does(OnCatalog.OpenFiles(of.sheet.version, one.name)) })
        else Row(say(InstallWords.compareLabel()), say(cannot))
    }
    if (flow != null) Row(say(InstallWords.sourceLabel()), end = End.Arrow, onTap = { of.does(OnCatalog.OpenSource(of.sheet.version, one.name)) })
    (one.from as? From.GitHub)?.let { MayRow(say(R.string.pkg_checksum), listOf(exact(it.content))) }
}

private fun toneOf(status: Status, needsApproval: Boolean) = when (status) {
    Status.Added, is Status.Updated -> Tone.Moss
    Status.Present -> Tone.Amber
    Status.Removed -> Tone.Brick
    is Status.Other -> Tone.Amber
}.let { if (needsApproval) Tone.Amber else it }

/** What a flow may do. What an update changes stands there once, as before and now, and not a second time among the others. */
@Composable
private fun OfFlow(flow: Flow, isSubject: Boolean, its: Package) {
    val rows = flow.update?.rows.orEmpty()
    val isTold = rows.mapNotNullTo(HashSet()) { it.after }
    if (isSubject && flow.purpose != its.summary && flow.purpose.paragraphs.isNotEmpty()) Told(flow.purpose)
    val reads = flow.canRead.filter { it !in isTold }
    val changes = flow.canChange.filter { it !in isTold }
    // What was taken away stands among the rows, and "Nothing" would say it a second time.
    val hasLost = rows.any { it.after == null }
    val told = @Composable { for (row in rows) MayRow(InstallWords.flowRowLabel(row)?.let { say(it) } ?: say(InstallWords.changed(row.change)), InstallWords.flowRowValues(row).map { say(it) }, signOf(row.label)) }
    if (reads.isNotEmpty() || flow.canRead.isEmpty() && !hasLost) MayRow(say(InstallWords.canReadLabel()), InstallWords.accessLines(reads).map { say(it) }, Sign.Eye)
    if (reads.isEmpty()) told()
    if (changes.isNotEmpty() || flow.canChange.isEmpty() && !hasLost) MayRow(say(InstallWords.canChangeLabel()), InstallWords.accessLines(changes).map { say(it) }, Sign.Pen)
    if (reads.isNotEmpty()) told()
    for ((name, value) in flow.more) if (name.isNotBlank() || value.isNotBlank()) MayRow(own(name), listOf(own(value)), signOf(name))
    val update = flow.update ?: return
    update.changes?.let { MayRow(say(R.string.cat_changes_heading), InstallWords.prose(it).map { line -> say(line) }) }
    val access = update.access
    // New access of the flow stands at the top of the review, with a box to tick. That there is none needs no words.
    when {
        access == null -> Row(say(R.string.pkg_access_unknown), start = Start.ASign(Sign.Warning, Tone.Amber))
        access.erasesValues -> Row(say(R.string.pkg_access_erases), start = Start.ASign(Sign.Warning, Tone.Amber))
    }
}

/** Only a decoration: a word that isn't here has no sign. */
private fun signOf(label: String): Sign? = when (label) {
    "Can read" -> Sign.Eye
    "Can change" -> Sign.Pen
    "Notifies" -> Sign.Bell
    "Runs" -> Sign.Clock
    else -> null
}

/** A plugin: the service that it reaches, the sign-in, and what it asks for there. */
@Composable
private fun OfPlugin(plugin: Plugin) {
    val service = plugin.service
    if (service == null) Row(say(R.string.pkg_no_connection))
    else Row(own(service.name), exact(service.address), over = say(R.string.pkg_service_label), note = say(InstallWords.pluginTools(service.tools)), noteTone = Tone.Soft)
    for (need in plugin.needs) MayRow(say(R.string.pkg_signin_label), listOf(say(InstallWords.needLine(need, service?.name))), Sign.Key)
    InstallWords.pluginUpdateNote(plugin)?.let { Row(say(it), start = Start.ASign(if (plugin.update?.keepsAccess == true) Sign.Good else Sign.Warning, if (plugin.update?.keepsAccess == true) Tone.Moss else Tone.Amber)) }
}

/** What a plugin asks for at the person's account, and what an update does to its actions, each as rows of their own. */
private fun PageScope.actions(plugin: Plugin) {
    if (plugin.scopes.isNotEmpty()) {
        section(say(InstallWords.scopesLabel(plugin.update != null)))
        rowsCard(plugin.scopes, { "scope ${plugin.`package`} ${it.scope.scope}" }) {
            Row(say(InstallWords.scopeText(it.scope)), exact(it.scope.scope), end = InstallWords.scopeMark(it)?.let { mark -> End.Value(say(mark)) })
        }
        if (plugin.update == null) note(say(R.string.pkg_scopes_note))
    }
    val rows = plugin.update?.rows.orEmpty()
    if (rows.isEmpty()) return
    section(say(R.string.pkg_actions_changed))
    for ((at, row) in rows.withIndex()) item("change ${plugin.`package`} $at", "change") {
        RowsCard {
            Row(say(InstallWords.pluginRowTitle(row)), end = End.Value(say(InstallWords.pluginRowMark(row))))
            val before = InstallWords.pluginRowBefore(row)
            val after = InstallWords.pluginRowAfter(row)
            if (before.isNotEmpty()) MayRow(say(InstallWords.beforeLabel()), before.map { say(it) })
            if (after.isNotEmpty()) MayRow(say(InstallWords.afterLabel()), after.map { say(it) })
            (row as? PluginRow.Action)?.also?.let { InstallWords.alsoChanged(it) }?.ifEmpty { null }?.let { also -> MayRow(say(R.string.pkg_change_changed), also.map { say(it) }) }
        }
    }
}

private fun PageScope.text(at: Int, section: Section, text: Content.Text) {
    section(say(InstallWords.sectionLabel(section)))
    item("text $at") {
        Card {
            Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                for ((name, version) in text.packages) Paragraph(say(InstallWords.packageVersionLine(name, version)), Letters.Small)
                for (words in text.text.shown()) Paragraph(words, Letters.Second)
            }
        }
    }
}

private fun PageScope.needs(review: Review) {
    if (review.signIns.isEmpty()) return
    // The provider is only an id, and the plugin that needs it knows what the service is called.
    val services = review.sections.flatMap { (it.content as? Content.Plugins)?.plugins.orEmpty() }.flatMap { one -> one.needs.map { it to one.service?.name } }.toMap()
    section(say(InstallWords.connectHeading()))
    rowsCard(review.signIns, { "need ${it.need.provider} ${it.need.address}" }) {
        Row(say(InstallWords.needLine(it.need, services[it.need])), exact(it.neededBy.joinToString("\n") { one -> "${one.`package`} ${one.version}" }), Start.ASign(Sign.Key))
    }
    note(say(InstallWords.approveBeforeNote(inlineSignInsEmpty = true)))
}

// ---- What there is to choose, and what that allows ----

private fun PageScope.choices(of: OfSheet, choices: Choices) {
    val sheet = of.sheet
    val choosing = sheet.choosing.find { it.list == choices.key }
    section(say(InstallWords.choiceHeading(choices)))
    if (choices.packages.size > 1) for (one in InstallWords.choicePackages(choices)) note(say(one))
    for (words in InstallWords.choiceNote(choices)) note(say(words))
    val canChoose = !sheet.choicesAreFixed && sheet.state == State.Reviewing
    rowsCard(choices.options, { "choice ${choices.key} ${it.id}" }) { one ->
        val isOn = one.id in choosing?.chosen.orEmpty()
        val face = if (choices.kind == ChoiceKind.Fonsos) (of.page.faces.faceOf(one.id) ?: Face(null, null)).let { Start.AFace(it.shown()) } else null
        val onlyHere = choosing?.let { InstallWords.onlyHere(it, one.id, of.computer) }?.let { say(it) }
        Row(
            say(InstallWords.choiceText(one)), InstallWords.choiceId(one)?.let { say(it) }, face, End.Check(isOn),
            if (canChoose) ({ of.does(OnCatalog.Choose(sheet.version, choices.key, one.id, !isOn)) }) else null, note = onlyHere, noteTone = Tone.Soft,
        )
    }
    note(say(InstallWords.choiceLimit(choices)))
}

/** The sentences for the ticks are made of what is signed, and nobody can say yes before the last one was in sight. */
private fun PageScope.ticksAllow(of: OfSheet) {
    val sheet = of.sheet
    val ticks = sheet.ticksAllow ?: return
    section(say(R.string.install_you_allow))
    val key = sheet.rows?.let { "$ALLOWS ${it.id.number}" } ?: ALLOWS
    item(key) {
        when (ticks) {
            // More than fits here stands on a sheet of its own, which the yes opens.
            is TicksAllow.These -> Card { if (sheet.rows?.onASheet == true) Paragraph(say(InstallWords.permissionsCount(sheet.permissions) ?: return@Card), Letters.Body) else Allowed(ticks.permissions) }
            TicksAllow.Reading -> RowsCard { Row(say(R.string.ticks_reading), start = Start.AWheel) }
            TicksAllow.NotRead -> Card {
                Paragraph(say(R.string.ticks_not_read), Letters.Body)
                SmallButton(say(R.string.try_again), { of.does(OnCatalog.ReadTicksAgain) })
            }
            is TicksAllow.CannotBeSigned -> Card { Fact(Sign.Warning, say(OutsideApprovalWords.onlyNo(ticks.why)), Tone.Ink) }
        }
    }
    InstallWords.permissionsTooMany(sheet.permissions)?.let { note(say(it)) }
    if (sheet.noYes == NoYes.TooLarge) InstallWords.permissionsSize(sheet.permissions)?.let { note(say(it)) }
}

// ---- Who uses it ----

private fun PageScope.users(of: OfSheet, usedBy: UsedBy?) {
    if (usedBy == null) return note(say(InstallWords.usedByTotal(null)))
    if (usedBy.users.isEmpty()) return
    section(say(InstallWords.usedByHeading(usedBy)))
    // What becomes of a use when the package goes is the same for nearly all of them. One that differs has a row, because nobody finds it in a chip.
    val usual = usedBy.users.groupingBy { it.detach }.eachCount().maxBy { it.value }.key
    val others = usedBy.users.filter { it.detach != usual }
    if (others.isNotEmpty()) rowsCard(others, { "use ${it.fonso} ${it.`package`}" }) {
        val chip = of.chip(it.fonso)
        Row(chip.of, exact(it.`package`), End.Value(say(InstallWords.detach(it.detach))))
    }
    item("users") { Chips(of, usedBy) }
    InstallWords.usedByCutNote(usedBy, of.computer)?.let { note(say(it)) }
}

@Composable
private fun Chips(of: OfSheet, usedBy: UsedBy) {
    var areAllShown by rememberSaveable { mutableStateOf(false) }
    val all = usedBy.users.map { it.fonso }.distinct()
    val shown = if (areAllShown) all else all.take(CHIPS_AT_FIRST)
    FonsoChips(shown.map { of.chip(it) }, null, if (shown.size < all.size) say(InstallWords.showAll(usedBy)) else null) { areAllShown = true }
}

private fun OfSheet.chip(id: String) = nameOf(id)?.let { ChipOf(id, it) } ?: chipOf(id, fonsoName(id), page.faces.faceOf(id))

@Composable
internal fun Inside(content: @Composable () -> Unit) = Box(Modifier.padding(horizontal = 16.dp, vertical = 13.dp)) { content() }

/** An author's own words as a row of a card. */
@Composable
internal fun Told(prose: Prose) = Inside { Column(verticalArrangement = Arrangement.spacedBy(5.dp)) { for (words in prose.shown()) Paragraph(words, Letters.Second) } }
