package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.TypedSecret
import io.cortexkit.alfonso.bridge.approval.Allow
import io.cortexkit.alfonso.bridge.approval.ChangedBy
import io.cortexkit.alfonso.bridge.approval.FieldState
import io.cortexkit.alfonso.bridge.approval.Fonso
import io.cortexkit.alfonso.bridge.approval.Line
import io.cortexkit.alfonso.bridge.approval.OpenedText
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.Place
import io.cortexkit.alfonso.bridge.approval.RowsId
import io.cortexkit.alfonso.bridge.approval.State
import io.cortexkit.alfonso.bridge.approval.Tap
import io.cortexkit.alfonso.bridge.approval.TextId
import io.cortexkit.alfonso.bridge.approval.TextIs
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.approval.Version
import io.cortexkit.alfonso.bridge.approval.Who
import io.cortexkit.alfonso.bridge.approvalwords.Shown
import io.cortexkit.alfonso.bridge.approvalwords.VaultHoldWords
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.ui.Asking
import io.cortexkit.alfonso.ui.Failed
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NoScreenshots
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.SecretEditor
import io.cortexkit.alfonso.ui.SecretField
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Watched
import io.cortexkit.alfonso.ui.endOf
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.rememberPieces
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.namedFonso
import kotlinx.coroutines.launch

/** Where an approval leads, and what it wants from Android. Everything else goes to the core, as [OnApproval]. */
sealed interface ToApproval {
    data object Close : ToApproval
    data object Computer : ToApproval

    /** The card that has taken the place of this one, on the same computer. */
    data class Newer(val id: String) : ToApproval

    /** What is allowed, and where it can be taken back. */
    data object Permissions : ToApproval

    /** Android's page on which a screen lock is set up. */
    data object LockSettings : ToApproval

    /** A command that the person has to run on a computer. */
    data class Copy(val text: String) : ToApproval
}

/**
 * One approval, whatever it's about and however it stands.
 *
 * It decides nothing. What can be tapped, and why something can't, the core says with the page. The two things that only a screen can know go
 * back to it: that the end of a text was really in sight, and the page that the person saw when they put the finger down.
 *
 * @param text what has to be read before a yes, as `ApprovalPage.text` has it. It's on the screen for exactly as long as it's there.
 * @param face the Fonso's that asks, or for whose worker it is.
 * @param means with what this phone checks the person. Null as long as nobody knows it.
 * @param faces the face of a Fonso by its id, for lists of Fonsos to tick. Null for one that this phone doesn't know.
 */
@Composable
fun ApprovalScreen(
    page: Page, text: OpenedText?, face: Face, means: Means?, faces: (String) -> Face?, does: (OnApproval) -> Unit, goes: (ToApproval) -> Unit,
    words: Shown,
    computerRefusesPhone: Boolean = false,
    vaultHold: VaultHoldWords? = null,
) {
    OnlyThisWindow()
    // From the moment on in which such a text could come, and not only when it's there: Android draws its picture for the list of apps at any time.
    if (page.text != null || page.what?.field != null) NoScreenshots()
    Seen(page) { seen ->
        val now by rememberUpdatedState(does)
        val taps = remember(seen) { Taps(seen) { now(it) } }
        CompositionLocalProvider(LocalApprovalCard provides words.card) {
            Approval(page, words, text, face, means, faces, taps, goes, computerRefusesPhone, vaultHold)
        }
    }
}

/**
 * What the person presses, with the version of the page that they saw. A page can come anew between the finger's going down and coming up, and the
 * core throws away what names an old one.
 */
@Stable
internal class Taps(private val seen: () -> Page, private val does: (OnApproval) -> Unit) {
    fun option(id: String) = seen().let { does(OnApproval.Tap(Tap(it.version, it.choices, id))) }

    fun chooseFolder(id: String) = does(OnApproval.ChooseFolder(seen().version, id))

    fun fieldChanged(version: Version, bytes: Int) = does(OnApproval.FieldChanged(version, bytes.toLong()))

    fun answer(id: String, version: Version?, editor: SecretEditor?) {
        val page = seen()
        val offer = page.options.firstOrNull { it.id == id } ?: return
        val tap = Tap(page.version, page.choices, id)
        val field = page.what?.field
        if (field == null || !offer.allows || offer.takesTwoTaps && !offer.isArmed) {
            does(OnApproval.Tap(tap))
        } else if (editor != null && field.version == version && !editor.isEmpty) {
            editor.withBytes { bytes ->
                // Send the latest size before the value in case the field's edit observer hasn't reported it yet.
                fieldChanged(field.version, bytes.size)
                does(OnApproval.Send(tap, TypedSecret(Bytes(bytes))))
            }
        }
    }
    fun pick(section: String, thing: String, on: Boolean) = does(OnApproval.Pick(seen().version, section, thing, on))
    fun switch(thing: String, on: Boolean) = does(OnApproval.Switch(seen().version, thing, on))
    fun length(id: String) = does(OnApproval.Length(seen().version, id))
    fun worktrees(on: Boolean) = does(OnApproval.Worktrees(seen().version, on))
    fun lookAgain() = does(OnApproval.LookAgain)
    fun textWasRead(text: TextId) = does(OnApproval.TextWasRead(text))
    fun rowsWereRead(rows: RowsId) = does(OnApproval.RowsWereRead(rows))

    /** It names what the button said: how long, and which requests. */
    fun allow() {
        val page = seen()
        val yes = page.signed?.yes ?: return
        does(OnApproval.Allow(Allow(page.version, yes.choice.id, yes.things)))
    }
}

/** The computer that has the card. Its name is this phone's own. */
internal val Page.computer: ComputerName
    get() = ComputerName(
        when (val place = place) {
            is Place.On -> place.computer
            is Place.EveryComputer -> place.askedOn
        },
        null,
    )

@Composable
private fun Approval(
    page: Page, words: Shown, text: OpenedText?, face: Face, means: Means?, faces: (String) -> Face?, taps: Taps, goes: (ToApproval) -> Unit,
    computerRefusesPhone: Boolean, vaultHold: VaultHoldWords?,
) {
    // A newer settings request or a different language needs another look from the top.
    val language = LocalResources.current.getString(R.string.app_language) to words.head.title.language
    val state = rememberPage(page.id to language)
    val scope = rememberCoroutineScope()
    var sheet by rememberSaveable(page.id, language) { mutableStateOf<String?>(null) }
    var isExact by rememberSaveable(page.id) { mutableStateOf(false) }
    var expanded by rememberSaveable(page.id) { mutableStateOf<List<String>>(emptyList()) }
    val lines = text?.let { rememberLines(it, state) }
    val hasCard = page.what != null
    val field = page.what?.field
    val editor = remember(page.id, field?.version) { field?.let { SecretEditor() } }
    val end = endOfAsked(page)
    val foot = Foot(page, taps, goes, !state.waitsFor(end), { scope.launch { state.goOn() } }, { sheet = it }, { taps.answer(it, field?.version, editor) }, words, means, computerRefusesPhone, vaultHold)
    io.cortexkit.alfonso.ui.Page(
        title = null, onBack = { goes(ToApproval.Close) }, back = say(R.string.page_close), asks = asking(page, words, face, faces),
        foot = if (hasCard && foot.hasFoot) ({ foot.Answers() }) else null,
        last = if (hasCard && foot.noes.isNotEmpty()) ({ foot.Noes(); words.media?.onlyThisOne?.let { ApprovalNote(it) } }) else null,
        state = state,
        watches = watched(page, lines, taps) + Watched(end) {},
        hasCome = hasCard || page.state != State.Looking,
        editorAtEnd = editor != null,
    ) {
        if (!hasCard) item("instead") { Instead(page, words, taps, goes) }
        else approval(page, text, lines, isExact, { isExact = !isExact }, faces, foot, taps, end, words, expanded) { account ->
            expanded = if (account in expanded) expanded - account else expanded + account
        }
        if (field != null && editor != null) item("sealed field") {
            key(editor) {
                val fieldWords = words.field
                val wrong = if (field.state == FieldState.TooLong) fieldWords?.note?.let { say(it) } ?: say(R.string.approval_field_too_long) else null
                val note = fieldWords?.sealed?.let { say(it) }
                // After Android recreates the screen, tell the approval page that the new, unsaved editor is empty.
                LaunchedEffect(editor) { if (field.state != FieldState.Empty && editor.isEmpty) taps.fieldChanged(field.version, 0) }
                SecretField(field.label.cardWords(), { taps.fieldChanged(field.version, it.size) }, note, wrong,
                    if (page.state is State.Open) Press.Yes else Press.UnderWay, editor = editor, hint = fieldWords?.hint?.let { say(it) } ?: say(R.string.approval_type_here))
                if (wrong == null) fieldWords?.note?.let { ApprovalNote(it) }
                if (field.cleared && page.line == Line.NotSent) SealedNotSent()
            }
        }
    }
    ShowsWhatLasts(page, state)
    val open = sheet?.let { id -> page.options.find { it.id == id } }
    if (open?.signs?.rows?.onASheet == true && page.state is State.Open) AllowedSheet(page, open, foot, taps, words) { sheet = null }
}

/**
 * Names the end of everything that a yes allows. When something else is asked under the same card, that wasn't read yet, so it's another end. What the
 * person types or picks changes nothing about what is asked.
 */
@Composable
private fun endOfAsked(page: Page): String {
    val ends = remember(page.id) { intArrayOf(0) }
    val authors = page.signed?.changes?.map { it.changedBy?.withoutNames() }
    return remember(page.id, page.what?.copy(field = null), page.signed?.facts, authors) { "end of what is asked ${ends[0]++}" }
}

/**
 * The authors as the computer has named them, by their ids. What they are called is this phone's own knowledge and can come while the card is open. The
 * request is still the same one then, so nobody has to read to its end again.
 */
private fun ChangedBy.withoutNames() = copy(authors = authors.map { author ->
    when (val who = author.who) {
        is Who.Fonso -> author.copy(who = Who.Fonso(who.fonso.withoutName()))
        is Who.Worker -> author.copy(who = who.copy(of = who.of.withoutName()))
        is Who.Program, is Who.QuickSession, Who.NotNamed -> author
    }
})

private fun Fonso.withoutName() = copy(name = null, needsId = false)

/** Somebody chooses that it lasts until they revoke it. What that means stands below, and they have to see it before they press. */
@Composable
private fun ShowsWhatLasts(page: Page, state: PageState) {
    val chosen = page.signed?.length
    var before by remember(page.id) { mutableStateOf(chosen) }
    LaunchedEffect(chosen) {
        if (chosen != before && page.signed?.yes?.choice?.lasts == Lasts.UntilRevoked) state.showsBelow(FAR)
        before = chosen
    }
}

@Composable
private fun rememberLines(text: OpenedText, state: PageState) = rememberPieces(remember(text) { text.paragraphs.map { it.shown() } }, state)

/** What has to be seen to its end: a text, and the rows that ticks allow for good. What the page already says was read isn't watched any more. */
private fun watched(page: Page, lines: List<io.cortexkit.alfonso.ui.Revealed>?, taps: Taps): List<Watched> = buildList {
    val here = page.text?.`is` as? TextIs.Here
    if (here != null && !here.wasRead && lines != null) add(Watched(endOf(textKey(here.text), lines)) { taps.textWasRead(here.text) })
    val rows = page.rowsHere()
    if (rows.isNotEmpty() && page.ticksAllow is TicksAllow.These) add(Watched(ticksKey(page)) { rows.filterNot { it.wasRead }.forEach { taps.rowsWereRead(it.id) } })
}

/** The rows on the page itself. Too many for it stand on a sheet of their own, see [AllowedSheet]. */
private fun Page.rowsHere() = options.mapNotNull { it.signs?.rows }.filter { !it.onASheet }.distinctBy { it.id }

/**
 * Names the rows that the ticks allow. The core gives them a new number when a tick changes them, so the new rows count as not read yet.
 */
internal fun ticksKey(page: Page): Any = "ticks allow ${page.rowsHere().joinToString { "${it.id.number}" }}"

/** Another opening is another text, although it nearly always says the same. */
internal fun textKey(text: TextId) = "text ${text.number}"

@Composable
private fun asking(page: Page, words: Shown, face: Face, faces: (String) -> Face?): Asking {
    val fonso = page.who?.fonso()
    val head = words.head
    val more = listOfNotNull(head.askedOn, head.work).map { say(it) }
    val pictured = head.title.namedFonso()?.let(faces) ?: face.takeIf { fonso != null }
    return Asking(say(head.title), say(head.place), pictured?.shown(), fonso?.apart, if (more.isEmpty()) null else dotted(more))
}

/** The Fonso itself, or the one that a worker works for. */
internal fun Who.fonso(): Fonso? = when (this) {
    is Who.Fonso -> fonso
    is Who.Worker -> of
    is Who.Program, is Who.QuickSession, Who.NotNamed -> null
}

/** Its id, where its name is only the word of the computer that has sent the card, or belongs to another one as well. */
internal val Fonso.apart get() = id.takeIf { needsId || name == null }

/** What stands in place of a card that isn't there: it can't be read, or it's gone. */
@Composable
private fun Instead(page: Page, words: Shown, taps: Taps, goes: (ToApproval) -> Unit) {
    val title = words.state?.let { state -> say(state.title).let { title -> state.spoken?.let { title.saidAs(say(it)) } ?: title } }
        ?: say(R.string.approval_elsewhere)
    val canLookAgain = page.state == State.Away || page.state == State.NotKnown
    Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) {
        Failed(title, words.state?.line?.let { say(it) }) {
            if (canLookAgain) MainButton(words.tryAgain?.let { say(it) } ?: say(R.string.try_again), taps::lookAgain)
            else MainButton(say(R.string.page_close), { goes(ToApproval.Close) }, look = io.cortexkit.alfonso.ui.ButtonLook.Plain)
        }
    }
}
