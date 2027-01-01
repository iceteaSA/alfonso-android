package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.computers.ComputerParts
import io.cortexkit.alfonso.bridge.computers.EndWord
import io.cortexkit.alfonso.bridge.computers.NewPart
import io.cortexkit.alfonso.bridge.computers.Opened
import io.cortexkit.alfonso.bridge.computers.PartLine
import io.cortexkit.alfonso.bridge.computers.Pulls
import io.cortexkit.alfonso.bridge.computers.Served
import io.cortexkit.alfonso.bridge.computers.UpdatesOf
import io.cortexkit.alfonso.bridge.computers.UpdatesPage
import io.cortexkit.alfonso.bridge.computers.VersionNotes
import io.cortexkit.alfonso.bridge.features.OnAllComputers
import io.cortexkit.alfonso.ui.ComesLater
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Marked
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.spokenIn
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.PhoneWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.applicationSentence
import io.cortexkit.alfonso.words.quotedAlone
import io.cortexkit.alfonso.written.OpensWhat
import io.cortexkit.alfonso.written.WordsLook
import io.cortexkit.alfonso.written.WrittenWords
import kotlinx.coroutines.flow.collectLatest

// Which version of each part of CortexKit runs on which computer, and which updates there are. The core says all of it, with finished sentences.

/** At the end of a computer's row. */
internal val EndWord.tone get() = if (needsAttention) Tone.Amber else Tone.Soft

/**
 * Null when no computer can be asked, and then the page can't be pulled.
 *
 * @param steady what the page shows, see [steady]. A page that can be pulled is built in another way, so a finger on it would lose its hold in between.
 * @param now what the core says. The refresh indicator needn't wait for the finger.
 */
@Composable
internal fun pullOf(steady: Pulls?, now: Pulls?, does: (OnAllComputers) -> Unit): Pull? =
    if (steady == null || steady == Pulls.Not) null else Pull(say(R.string.quotas_refresh), now == Pulls.UnderWay) { does(OnAllComputers.Refresh) }

/**
 * Answers of the computers come at any moment. While a finger is on the page, or the page still moves after it, this stays what it was: nobody should press
 * another row than the one that they saw.
 *
 * @param state of a page that `tellsTouch`.
 * @param isInFront false while the page moves away. It doesn't change any more then.
 */
@Composable
internal fun <T> steady(state: PageState, new: T, isInFront: Boolean = true): T {
    val kept = remember { Kept(new) }
    // Between the finger and the fling that it has begun, nothing moves for a moment.
    var rested by remember { mutableStateOf(true) }
    LaunchedEffect(state) {
        snapshotFlow { state.isTouched || !state.isAtRest }.collectLatest {
            if (!it) withFrameNanos {}
            rested = !it
        }
    }
    if (isInFront && rested && !state.isTouched && state.isAtRest) kept.its = new
    return kept.its
}

private class Kept<T>(var its: T)

/** The row on the page of a computer that leads to its parts. */
@Composable
internal fun VersionRow(parts: ComputerParts, opens: () -> Unit) = RowsCard {
    val below = parts.below
    val words = below?.let { say(it.words) }
    val end = parts.version?.let { End.Value(own(it)) + End.Arrow } ?: End.Arrow
    Row(
        own(parts.name), words.takeIf { below?.needsAttention == false }, Start.ASign(Sign.Box), end, opens,
        note = words.takeIf { below?.needsAttention == true }, noteTone = Tone.Amber,
    )
}

/**
 * The parts of CortexKit on one computer.
 *
 * @param parts null while the core has said nothing of this computer.
 */
@Composable
fun PartsScreen(parts: ComputerParts?, pulls: Pulls, does: (OnAllComputers) -> Unit, back: () -> Unit) {
    val state = rememberPage(parts?.computer?.text)
    val (its, steadyPulls) = steady(state, parts to pulls)
    Page(
        its?.let { own(it.name) }, back, say(R.string.page_back), state = state, hasCome = its != null, tellsTouch = true,
        pull = pullOf(steadyPulls, pulls, does),
    ) {
        if (its == null) return@Page
        item("where") {
            RowsCard { Row(own(its.name), say(its.on), end = its.version?.let { End.Value(own(it)) }, note = its.stands?.let { say(it) }, noteTone = Tone.Soft) }
        }
        for (group in its.groups) {
            section(say(group.heading.applicationSentence()))
            rowsCard(group.rows, { "part ${it.part}" }) { OnePart(it) }
        }
        if (its.isAwaited) item("comes") { ComesLater() }
    }
}

@Composable
private fun OnePart(part: PartLine) {
    val isSpecial = part.isOlder || part.wrong.isNotEmpty() || part.served != null
    val wrong = part.wrong.map { Marked(say(it), Tone.Amber) }
    Row(
        own(part.name), part.newestOn?.let { say(it) }, end = part.version?.let { End.Value(say(it), if (isSpecial) Tone.Ink else Tone.Soft) },
        more = wrong + listOfNotNull(part.served?.let { it.asMarked() }),
    )
}

/** What a computer has written, in English: on a line of its own and between quotation marks, so that nobody takes it for the app's own words. */
@Composable
private fun Served.asMarked() = Marked(say(quotedAlone(text)).spokenIn("en"), Tone.Soft)

/**
 * The updates of all computers: how many each one has, and what they bring, once for all.
 *
 * @param page null while the core has said nothing.
 * @param computers for how long one that isn't there has been away.
 * @param isInFront no other page lies over this one.
 */
@Composable
fun UpdatesScreen(page: UpdatesPage?, computers: List<PairedRow>, pulls: Pulls, isInFront: Boolean, does: (OnAllComputers) -> Unit, back: () -> Unit) {
    val state = rememberPage()
    val (its, steadyPulls) = steady(state, page to pulls, isInFront)
    val rows = its?.computers.orEmpty().mapNotNull { one -> computers.find { it.key == one.computer }?.let { one to it } }
    val pieces = remember(its?.new) { its?.new.orEmpty().flatMap(::piecesOf) }
    KeepsTheOpenedRow(state, pieces, above = rows.size + 2)
    Page(
        its?.let { say(it.title) }, back, say(R.string.page_back), state = state, hasCome = its != null, tellsTouch = true,
        pull = pullOf(steadyPulls, pulls, does),
    ) {
        if (its == null) return@Page
        section(say(its.yourComputers.applicationSentence()))
        rowsCard(rows, { (one, _) -> "computer ${one.computer.text}" }) { (one, row) -> OneOfYours(one, row) }
        if (pieces.isEmpty()) return@Page
        section(say(its.whatsNew.applicationSentence()))
        rowsCard(pieces, { it.key }, hasLine = { it is OfNew.Head }) { piece ->
            when (piece) {
                is OfNew.Head -> Head(piece.part) { does(OnAllComputers.Unfold(piece.part.part, isOpen = piece.part.opened == null)) }
                is OfNew.Comes -> ComesLater()
                is OfNew.Version -> OneVersion(piece.notes)
                is OfNew.Foot -> Foot(piece.opened)
            }
        }
    }
}

@Composable
private fun OneOfYours(one: UpdatesOf, row: PairedRow) {
    val below = one.below
    Row(
        say(row.named().name), if (below != null) say(below) else if (one.isAway) timed { now -> PhoneWords.computer(row, now) } else null,
        Start.ADot(row.reach.stands()), one.end?.let { End.Value(say(it)) }, more = listOfNotNull(one.served?.asMarked()),
    )
}

/** A piece of the card with what is new. Only those that are seen are made, because the notes of many versions are a long text. */
private sealed interface OfNew {
    val key: String

    data class Head(val part: NewPart) : OfNew {
        override val key get() = "new ${part.part}"
    }
    data class Comes(val part: String) : OfNew {
        override val key get() = "comes $part"
    }

    /** @property at its place among the versions. It tells two apart if a computer should send the same version twice. */
    data class Version(val part: String, val at: Int, val notes: VersionNotes) : OfNew {
        override val key get() = "version $at $part"
    }
    data class Foot(val part: String, val opened: Opened) : OfNew {
        override val key get() = "foot $part"
    }
}

private fun piecesOf(part: NewPart): List<OfNew> = buildList {
    add(OfNew.Head(part))
    val opened = part.opened ?: return@buildList
    if (opened.isAwaited) add(OfNew.Comes(part.part))
    opened.notes.forEachIndexed { at, notes -> add(OfNew.Version(part.part, at, notes)) }
    if (opened.older != null || opened.comesWith != null || opened.others != null) add(OfNew.Foot(part.part, opened))
}

@Composable
private fun Head(part: NewPart, unfolds: () -> Unit) {
    val versions = End.Value(say(part.versions))
    val second = part.comesWith?.let { say(it) }
    if (part.opens) Row(own(part.name), second, end = versions + End.Unfolds(part.opened != null), onTap = unfolds)
    else Row(own(part.name), second, end = versions)
}

@Composable
private fun OneVersion(notes: VersionNotes) = Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp), Arrangement.spacedBy(2.dp)) {
    Paragraph(own(notes.version), Letters.RowName)
    WrittenWords(notes.words, WordsLook.Soft, LeadsNowhere) {}
}

/** Another computer has written these words, and nobody has looked at where its links lead. The core has taken them out already. */
private val LeadsNowhere = OpensWhat { false }

@Composable
private fun Foot(opened: Opened) = Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp), Arrangement.spacedBy(4.dp)) {
    for (one in listOfNotNull(opened.older, opened.comesWith, opened.others)) Paragraph(say(one), Letters.Small)
}

/**
 * Only one row is open at a time, so a tap on a row closes the one that was open. When that one stands further up, everything below it would move up, and the
 * tapped row with it, away from the finger. So the page is moved as far as needed for the tapped row to stay where it is.
 *
 * @param above how many pieces of the page stand above these.
 */
@Composable
private fun KeepsTheOpenedRow(state: PageState, pieces: List<OfNew>, above: Int) {
    val before = remember { Kept(pieces to above) }
    val (old, oldAbove) = before.its
    if (old !== pieces || oldAbove != above) {
        val opened = pieces.indexOfFirst { it is OfNew.Head && it.part.opened != null }
        val closed = old.indexOfFirst { it is OfNew.Head && it.part.opened != null }
        val its = pieces.getOrNull(opened)?.key
        val was = old.indexOfFirst { it.key == its }
        if (its != null && closed in 0..<was && old[closed].key != its) {
            // It's read before the new pieces are measured.
            val at = state.inSight(was + oldAbove..was + oldAbove)?.second
            if (at != null) SideEffect { state.holds(opened + above, at) }
        }
        SideEffect { before.its = pieces to above }
    }
}

/** A row that comes above all others is seen at once when the page stands at its beginning. Otherwise everything that is seen stays where it is. */
@Composable
internal fun ShowsWhatComesAbove(state: PageState, isThere: Boolean) {
    val before = remember { Kept(isThere) }
    if (isThere && !before.its && state.isAtStart) SideEffect { state.beginsAnew() }
    SideEffect { before.its = isThere }
}

/** What one of the pages shows of this computer. */
internal fun List<ComputerParts>.of(computer: ComputerKey?) = find { it.computer == computer }
