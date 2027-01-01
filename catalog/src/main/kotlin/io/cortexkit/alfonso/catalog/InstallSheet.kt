package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approval.Pale
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.Drawn
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.NoYes
import io.cortexkit.alfonso.bridge.install.Page as Install
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.bridge.packagewords.InstallSays
import io.cortexkit.alfonso.bridge.packagewords.YesSays
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.Watched
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.isOver
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.Allowed
import io.cortexkit.alfonso.ui.things.say as shared
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

/** What the parts of a review need besides the review itself. */
@Immutable
internal data class OfSheet(
    val sheet: Install, val words: InstallSays, val page: CatalogPage, val pictures: Pictures, val fonsos: List<KnownFonso>, val means: Means?,
    val does: (OnCatalog) -> Unit, val goes: (ToCatalog) -> Unit,
) {
    /**
     * The check that comes right after the yes. This phone signs only what the ticks allow for good. Without that the computer decides whether and how
     * it asks, and the words of the yes say so.
     */
    val check get() = means.takeIf { (sheet.permissions?.ticked ?: 0) > 0 }

    fun nameOf(fonso: String) = fonsos.find { it.id.text == fonso }?.of
}

/**
 * The sheet of one installation, update or approval, over whatever page it was asked for on.
 *
 * It's one sheet with the whole review as long as somebody can still decide, and a smaller one from the yes on. Closing it takes nothing back.
 */
@Composable
fun InstallSheet(page: CatalogPage, pictures: Pictures, fonsos: List<KnownFonso>, means: Means?, does: (OnCatalog) -> Unit, goes: (ToCatalog) -> Unit) {
    val sheet = page.sheet ?: return
    val words = page.words.install ?: return
    val of = remember(sheet, page, pictures, fonsos, means, does, goes) { OfSheet(sheet, words, page, pictures, fonsos, means, does, goes) }
    when (sheet.state) {
        State.Checking, State.Reviewing, State.Signing, is State.Failed -> ReviewSheet(of)
        State.Saving, is State.NoReply, State.NeverArrived, is State.Saved, is State.Refused, is State.NotSent -> OutcomeSheet(of)
    }
    if (sheet.text != null) TextSheet(of)
}

@Composable
private fun ReviewSheet(of: OfSheet) {
    OnlyThisWindow()
    val sheet = of.sheet
    val closes = { of.does(OnCatalog.CloseSheet) }
    val review = sheet.review
    // Another review is another text: it's read from its beginning, on its first tab. The same one stays where it is, whatever is ticked in it, and each
    // tab has a place of its own.
    val first = rememberPage(review?.digest)
    val rest = rememberPage(review?.digest)
    var isOnRest by rememberSaveable(review?.digest) { mutableStateOf(false) }
    val list = if (isOnRest) rest else first
    var goal by remember(review?.digest) { mutableStateOf<Goal?>(null) }
    // Only from here on the list of the tab is there that the tap has opened.
    LaunchedEffect(goal) {
        val piece = goal?.piece ?: return@LaunchedEffect
        rest.beginsAnew()
        rest.showsBelow(piece)
    }
    val toDetails = { piece: Any? ->
        isOnRest = true
        goal = Goal(piece)
    }
    val scope = rememberCoroutineScope()
    var details by rememberSaveable { mutableStateOf<String?>(null) }
    var showsRows by rememberSaveable(sheet.rows?.id?.number) { mutableStateOf(false) }
    val rows = sheet.rows
    // The last one of the rows has to have been in sight before a yes counts, however few they are.
    val watches = if (rows == null || rows.onASheet) null else Watched("$ALLOWS ${rows.id.number}") { if (!rows.wasRead) of.does(OnCatalog.RowsWereRead(rows.id)) }
    // The boxes only stand on the first tab.
    val toFirstBox = {
        isOnRest = false
        goal = null
        scope.launch { first.goTo(placeOfBoxes(of)) }
        Unit
    }
    // What has to be read before the yes stands on the second tab. Whoever comes from the first one reads it from the top.
    val goesOn = {
        if (isOnRest) scope.launch { rest.goOn() } else toDetails(null)
        Unit
    }
    ListSheet(
        closes, shared(of.words.title), state = list, isAboutOne = true, watches = watches,
        above = of.page.words.review?.let { says -> {
            Box(Modifier.padding(top = 6.dp, bottom = 8.dp)) {
                Tabs(says.tabs.map { shared(it) }, if (isOnRest) 1 else 0, {
                    isOnRest = it == 1
                    goal = null
                })
            }
        } },
        foot = { Seen(sheet) { seen -> Column { Foot(of, seen, closes, { showsRows = true }, toFirstBox, goesOn) } } },
    ) { if (isOnRest) details(of) { details = it } else overview(of, toDetails) }
    details?.let { DetailsSheet(of, it) { details = null } }
    if (showsRows && rows?.onASheet == true) RowsSheet(of) { showsRows = false }
}

/** The key of what the ticks allow, before its number. */
internal const val ALLOWS = "allows"

/** A piece of the second tab to which a tap on the first one leads. A new one for each tap, also when it leads to the same piece. */
private class Goal(val piece: Any?)

@Composable
private fun Foot(of: OfSheet, seen: () -> Install, onClose: () -> Unit, onRows: () -> Unit, onBoxes: () -> Unit, goesOn: () -> Unit) {
    val sheet = of.sheet
    of.words.yes?.let { Yes(of, it, seen, onRows, onBoxes, goesOn) }
    of.words.checkAgain?.let { label -> key("again") {
        MainButton(shared(label), { of.does(OnCatalog.CheckAgain) }, look = if (sheet.review == null) ButtonLook.Dark else ButtonLook.Plain)
    } }
    key("cancel") { MainButton(shared(of.words.close), onClose, look = ButtonLook.Plain) }
}

/**
 * The yes. It stands there for every review, and where nobody can say it, it's pale and says why. It names exactly what was on the screen when the
 * finger went down.
 */
@Composable
private fun Yes(of: OfSheet, yes: YesSays, seen: () -> Install, onRows: () -> Unit, onBoxes: () -> Unit, goesOn: () -> Unit) {
    val sheet = of.sheet
    val words = shared(yes.button)
    val opensRows = sheet.rows?.let { it.onASheet && !it.wasRead } == true && sheet.noYes == null
    if (!opensRows) yes.scroll?.let { Note(shared(it)) }
    when {
        // The boxes say it themselves, and a tap leads to them.
        sheet.noYes == NoYes.AllowMoreAccess -> key("to the boxes") { MainButton(words, onBoxes, look = ButtonLook.Quiet, check = of.check) }
        opensRows -> key("rows") { MainButton(words, onRows, look = if (isOver(sheet.yesReadyAt)) ButtonLook.Dark else ButtonLook.Quiet, check = of.check) }
        // In the place of the yes, and another button: a finger that went down on it can't be lifted on the yes.
        sheet.waitsForTheEnd -> key("goes on") { MainButton(say(R.string.text_scroll), goesOn, look = ButtonLook.Quiet) }
        else -> key("yes") { TheYes(of, yes, seen) }
    }
    yes.asksOnceMore?.let { Note(shared(it)) }
    if (opensRows || sheet.waitsForTheEnd || sheet.noYes == NoYes.AllowMoreAccess || sheet.noYes == NoYes.ReadingTicks) {
        yes.whyNot?.let { Note(shared(it)) }
    }
    val notHere = ((sheet.noYes as? NoYes.CannotSign)?.pale as? Pale.NotHere)?.why
    (notHere as? NotHere.VaultWantsAWord)?.let { Note(exact(it.phone)) }
    if (notHere == NotHere.NoScreenLock) {
        MainButton(say(R.string.open_settings), { of.goes(ToCatalog.LockSettings) }, look = ButtonLook.Plain)
    }
}

@Composable
private fun TheYes(of: OfSheet, yes: YesSays, seen: () -> Install) {
    val sheet = of.sheet
    // A button that has only just appeared could come below a finger that wanted something else. Before this moment the core ignores a yes, and so
    // the button doesn't look ready either.
    val isReady = isOver(sheet.yesReadyAt)
    val why = yes.whyNot
    val press = when {
        yes.isVerifying -> Press.UnderWay
        sheet.canSayYes -> Press.Yes
        // What it waits for stands below the ticks.
        sheet.noYes == NoYes.ReadingTicks -> Press.UnderWay
        why != null -> Press.Not(shared(why))
        else -> Press.UnderWay
    }
    MainButton(
        shared(yes.button),
        {
            val drawn = seen()
            drawn.review?.let { of.does(OnCatalog.Yes(Drawn(drawn.version, drawn.choices, it.id, it.digest))) }
        },
        press, if (isReady || press != Press.Yes) ButtonLook.Dark else ButtonLook.Quiet, check = of.check,
    )
}

/** All that the ticks allow for good, when it's more than fits below them. The yes stands at its foot, and waits until the last row was in sight. */
@Composable
private fun RowsSheet(of: OfSheet, onClose: () -> Unit) {
    val rows = of.sheet.rows ?: return
    val ticks = of.words.ticks ?: return
    val yes = of.words.yes ?: return
    val title = ticks.words.title ?: return
    val state = rememberSheet(rows.id)
    val scope = rememberCoroutineScope()
    Sheet(
        onClose, shared(title), state = state, onEnd = { if (!rows.wasRead) of.does(OnCatalog.RowsWereRead(rows.id)) },
        foot = {
            if (rows.wasRead) {
                Seen(of.sheet) { seen -> TheYes(of, yes, seen) }
                yes.asksOnceMore?.let { Note(shared(it)) }
            }
            else {
                yes.scroll?.let { Note(shared(it)) }
                key("goes on") { MainButton(say(R.string.text_scroll), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet) }
            }
            MainButton(shared(of.words.close), onClose, look = ButtonLook.Plain)
        },
    ) {
        (of.sheet.ticksAllow as? TicksAllow.These)?.let { Card { Allowed(it.permissions, ticks.words.permissions) } }
        of.words.news?.let { line -> Column(Modifier.padding(horizontal = 22.dp, vertical = 4.dp)) { Paragraph(shared(line), Letters.Second) } }
    }
}
