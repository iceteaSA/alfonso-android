package io.cortexkit.alfonso.flows

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.Filter
import io.cortexkit.alfonso.bridge.automations.Head
import io.cortexkit.alfonso.bridge.automations.Line
import io.cortexkit.alfonso.bridge.automations.LineKey
import io.cortexkit.alfonso.bridge.automations.Links
import io.cortexkit.alfonso.bridge.automations.More
import io.cortexkit.alfonso.bridge.automations.Note
import io.cortexkit.alfonso.bridge.automations.ParamKind
import io.cortexkit.alfonso.bridge.automations.RemovedOn
import io.cortexkit.alfonso.bridge.automations.Shows
import io.cortexkit.alfonso.bridge.automations.TemplatePage
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.OnAutomations
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.CutParagraph
import io.cortexkit.alfonso.ui.Dotted
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Facts
import io.cortexkit.alfonso.ui.Found
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NamedFact
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignedNote
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.fonsoName
import io.cortexkit.alfonso.ui.Empty as NothingThere

/**
 * What needs the person and what runs. With words typed it's what was found.
 *
 * @param view what the person looks at. [page] can be some letters of the search behind it.
 * @param looks they look at something else in this same list.
 * @param opens a page behind the card of a computer that was brought back.
 */
@Composable
internal fun FlowsScreen(view: View.All, page: AutomationsPage?, names: Names, state: PageState, actions: TroubleActions?, looks: (View) -> Unit, opens: (OpenReview) -> Unit, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) {
    var isChoosing by rememberSaveable { mutableStateOf(false) }
    Page(say(R.string.flows_title), { goes(ToFlows.Back) }, say(R.string.page_back), state = state) {
        item("search") {
            // The button says that something is hidden, and for whoever can't see its dot also what is shown.
            val shown = names.words.filter(view.filter.fonsos.map { id -> page?.fonsos.orEmpty().find { it.id == id }?.name }, page?.workspaces.orEmpty().filter { it.id in view.filter.workspaces }.map { it.name })
            SearchField(say(R.string.flows_search), view.search, { looks(view.copy(search = it)) }, page?.longestSearch?.toInt() ?: Int.MAX_VALUE) {
                RoundButton(Sign.Filter, say(R.string.home_filter), { isChoosing = true }, dot = shown?.let { Dotted(say(it)) })
            }
        }
        if (page == null) return@Page
        reviews(page, actions, does, opens)
        above(page, names)
        lines(page, names, does, goes)
        (page.facts.head as? Head.All)?.links?.let { links(it, view.filter, goes) }
    }
    if (isChoosing) FlowFilter(view.filter, page, { looks(view.copy(filter = it)) }) { isChoosing = false }
}

/** Where the page leads, below everything else. */
private fun PageScope.links(links: Links, filter: Filter, goes: (ToFlows) -> Unit) = item("links") {
    val leads = { to: View -> { goes(ToFlows.Deeper(to)) } }
    RowsCard {
        links.paused?.let { Row(say(it.label), end = End.Value(own(it.count.toString())) + End.Arrow, onTap = leads(View.Paused(filter))) }
        links.removed?.let { Row(say(it), end = End.Arrow, onTap = leads(View.Removed)) }
        Row(say(links.canSetUp), end = End.Arrow, onTap = leads(View.Templates("")))
    }
}

/** Which Fonsos and which workspaces are shown. Each tap counts at once, and the page behind follows. */
@Composable
private fun FlowFilter(filter: Filter, page: AutomationsPage?, chooses: (Filter) -> Unit, onClose: () -> Unit) =
    ListSheet(onClose, say(R.string.home_filter), { close -> RoundButton(Sign.Close, say(R.string.page_close), close) }) {
        fun <T> List<T>.with(one: T): List<T> = if (one in this) this - one else this + one
        if (filter != noFilter) item("clear") { Box(Modifier.padding(horizontal = 22.dp)) { TextLink(say(R.string.filter_clear_all), { chooses(noFilter) }) } }
        section(say(R.string.share_fonsos))
        rowsCard(page?.fonsos.orEmpty(), { "fonso ${it.id.text}" }) {
            Row(say(fonsoName(it.name)), start = Start.AFace(it.face.shown(), FaceSize.Small), end = End.Check(it.id in filter.fonsos), onTap = { chooses(filter.copy(fonsos = filter.fonsos.with(it.id))) })
        }
        val workspaces = page?.workspaces.orEmpty()
        if (workspaces.isNotEmpty()) section(say(R.string.folders_workspaces))
        rowsCard(workspaces, { "workspace ${it.id}" }) {
            Row(own(it.name), end = End.Check(it.id in filter.workspaces), onTap = { chooses(filter.copy(workspaces = filter.workspaces.with(it.id))) })
        }
    }

/** Everything of one kind. */
@Composable
internal fun KindScreen(page: AutomationsPage?, names: Names, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) {
    val kind = (page?.facts?.head as? Head.Kind)?.kindHead
    Page(kind?.let { own(it.title.text) } ?: say(R.string.flows_title), { goes(ToFlows.Back) }, say(R.string.page_back), hasCome = page != null) {
        if (page == null) return@Page
        kind?.does.shown()?.let { does ->
            item("does") {
                Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) {
                    if (kind?.isWhole == true) CutParagraph(own(does), say(R.string.flow_more), about = null) else Paragraph(own(does), Letters.Second)
                }
            }
        }
        above(page, names)
        lines(page, names, does, goes)
    }
}

/** What somebody has paused. */
@Composable
internal fun PausedScreen(page: AutomationsPage?, names: Names, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) =
    Page((page?.facts?.head as? Head.Paused)?.let { say(it.title) }, { goes(ToFlows.Back) }, say(R.string.page_back), hasCome = page != null) {
        if (page == null) return@Page
        above(page, names)
        lines(page, names, does, goes)
    }

/** What Fonsos can set up. */
@Composable
internal fun TemplatesScreen(view: View.Templates, page: AutomationsPage?, names: Names, looks: (View) -> Unit, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) =
    Page((page?.facts?.head as? Head.Templates)?.let { say(it.title) }, { goes(ToFlows.Back) }, say(R.string.page_back)) {
        item("search templates") { SearchField(say(R.string.flows_search), view.search, { looks(View.Templates(it)) }, page?.longestSearch?.toInt() ?: Int.MAX_VALUE) }
        if (page == null) return@Page
        above(page, names)
        lines(page, names, does, goes)
    }

/** Something of which copies can be made: what it asks for, who may do it, and its newest copies. Nobody makes one here, because only a Fonso does. */
@Composable
internal fun TemplateScreen(page: AutomationsPage?, names: Names, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) {
    val template = (page?.facts?.head as? Head.Template)?.templatePage
    Page(template?.let { own(it.card.title.text) } ?: say(R.string.flow_template), { goes(ToFlows.Back) }, say(R.string.page_back), hasCome = page != null) {
        if (page == null) return@Page
        if (template != null) {
            template.card.does.shown()?.let { does -> item("does") { Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) { Paragraph(own(does), Letters.Second) } } }
            above(page, names)
            asksFor(template, names)
            section(say(R.string.template_newest))
        } else above(page, names)
        lines(page, names, does, goes)
        template?.kind?.let { kind ->
            item("copies") { RowsCard { Row(say(names.words.made(template.card)), end = End.Arrow, onTap = { goes(ToFlows.Deeper(View.Kind(kind, noFilter))) }) } }
        }
    }
}

private fun PageScope.asksFor(template: TemplatePage, names: Names) {
    val words = names.words
    if (template.asksFor.isNotEmpty()) {
        section(say(R.string.template_asks_for))
        rowsCard(template.asksFor.withIndex().toList(), { "asks ${it.index}" }) { (_, asks) ->
            val kind = words.asksFor(asks)
            val label = say(kind.label)
            val second = if (asks.kind is ParamKind.Choice) label + own(kind.things.joinToString(" · ")) else label
            Row(own(asks.title.text), second, note = words.optional(asks)?.let { say(it) }, noteTone = Tone.Soft)
        }
    }
    val card = template.card
    note(say(words.makers(card.makers)))
    if (card.version != null || card.computer != null) item("template facts") {
        Facts(
            listOfNotNull(
                card.version?.let { NamedFact(say(R.string.flow_version_label), own(it.toString())) }, card.computer?.let { NamedFact(say(R.string.flow_computer), named(it)) },
            ),
        )
    }
}

/** What was uninstalled, for each computer by itself. */
@Composable
internal fun RemovedScreen(page: AutomationsPage?, names: Names, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) =
    Page((page?.facts?.head as? Head.Removed)?.let { say(it.title) }, { goes(ToFlows.Back) }, say(R.string.page_back), hasCome = page != null) {
        if (page == null) return@Page
        above(page, names)
        lines(page, names, does, goes)
    }

/** What has to be known about all of the lines. It stands above them, because below three hundred of them nobody would find it. */
private fun PageScope.above(page: AutomationsPage, names: Names) {
    page.facts.checkedAt?.let { at ->
        item("checked") { timed(isSteady = true) { now -> names.words.checked(at, now) }?.let { SignedNote(Sign.Clock, it) } }
    }
    page.facts.notes.forEachIndexed { at, note ->
        item("computer note $at") {
            val title = timed { now -> names.words.note(note, now).let { Timed(it.title, it.changesAt) } } ?: return@item
            val text = timed { now -> names.words.note(note, now).let { heading -> heading.text?.let { Timed(it, heading.changesAt) } } }
            SignedNote(signOf(note), if (text == null) title else together(listOf(Found(title), Found(own("\n")), Found(text))).words)
        }
    }
}

private fun signOf(note: Note): Sign = when (note) {
    is Note.NotYetRead -> Sign.Clock
    is Note.Silent -> Sign.Away
    is Note.NotAllowed, is Note.NotOffered -> Sign.Lock
    is Note.Unreadable, is Note.NoTemplates, is Note.TemplatesUnreadable -> Sign.Warning
}

/** The lines in their order. Those between two headings are the rows of one card, and each of them is laid out only when it's seen. */
private fun PageScope.lines(page: AutomationsPage, names: Names, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) {
    /** The computer whose removed ones are being listed. What is said about all of them stands below the last one. */
    var on: RemovedOn? = null
    val rows = ArrayList<Line>()
    val filter = (page.view as? View.All)?.filter ?: noFilter
    fun ends() {
        rowsCard(rows.toList(), ::keyOf) { line ->
            when (val shows = line.shows) {
                is Shows.Kind -> KindRow(shows.kindCard) { goes(ToFlows.Deeper(View.Kind(shows.kindCard.id, filter))) }
                is Shows.Automation -> FlowRow(shows.card, shows.beside, names) { does(OnAutomations.OpenSheet(shows.card.key)) }
                is Shows.Heading, is Shows.Template, is Shows.Removed -> Unit
            }
        }
        rows.clear()
    }
    for (line in page.lines) when (val shows = line.shows) {
        is Shows.Kind, is Shows.Automation -> rows += line
        is Shows.Heading -> {
            ends()
            item(keyOf(line), "section") { Section(say(shows.sentence)) }
        }
        is Shows.Template -> item(keyOf(line), "template") { OneTemplate(shows.templateCard, shows.marks, names) { goes(ToFlows.Deeper(View.Template(shows.templateCard.key))) } }
        is Shows.Removed -> {
            ends()
            on?.let { removedEnd(it, names, does) }
            on = shows.removedOn
            item(keyOf(line), "computer") { Heading(named(shows.removedOn.computer), shows.removedOn.total?.let { own(it.toString()) }) }
        }
    }
    ends()
    on?.let { removedEnd(it, names, does) }
    page.facts.empty?.let { empty ->
        item("empty") {
            val words = if (empty is Empty.NothingYet) say(empty.sentence) else names.words.empty(empty, page.view)?.let { say(it) } ?: return@item
            if (empty == Empty.Reading) Waiting(words) else NothingThere(words, if (empty == Empty.NoHits) Sign.Search else Sign.Flow)
        }
    }
}

/** The name of a computer over what is listed of it, as it is and not in capitals, and how many that is. */
@Composable
private fun Heading(name: Words, count: Words?) = FlowRow(
    Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 6.dp, bottom = 8.dp).semantics(mergeDescendants = true) { heading() }, Arrangement.SpaceBetween,
) {
    Paragraph(name, Letters.Title)
    if (count != null) Box(Modifier.align(Alignment.CenterVertically)) { Paragraph(count, Letters.Meta, Tone.Soft) }
}

private fun PageScope.removedEnd(on: RemovedOn, names: Names, does: (OnAutomations) -> Unit) {
    names.words.removed(on)?.let { note(say(it)) }
    val more = names.words.more(on.more) ?: return
    val asks = { does(OnAutomations.MoreRemoved(on.computer.key)) }
    item("more ${on.computer.key.text}") {
        when (on.more) {
            More.NotRead -> RowsCard { ActionRow(say(more), Action.Button(say(R.string.try_again), onPress = asks)) }
            else -> MainButton(say(more), asks, if (on.more == More.OnItsWay) Press.UnderWay else Press.Yes, ButtonLook.Plain)
        }
    }
}

/** Everything that tells one line from the others, as a text, because Android keeps the keys of a list. */
private fun keyOf(line: Line): String = when (val key = line.key) {
    is LineKey.Heading -> "heading ${key.heading.name}"
    is LineKey.Kind -> "kind ${key.text}"
    is LineKey.KindInNeed -> "kind in need ${key.need.name} ${key.id}"
    is LineKey.Automation -> "flow ${key.automation.computer.text} ${key.automation.id}"
    is LineKey.AutomationInNeed -> "flow in need ${key.automation.computer.text} ${key.automation.id}"
    is LineKey.Template -> "template ${key.text}"
    is LineKey.Computer -> "computer ${key.computer.text}"
}
