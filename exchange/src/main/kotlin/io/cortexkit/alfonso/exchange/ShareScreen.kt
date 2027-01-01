package io.cortexkit.alfonso.exchange

import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.platform.LocalAccessibilityManager
import io.cortexkit.alfonso.bridge.Became
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.SentShare
import io.cortexkit.alfonso.bridge.ShareFacts
import io.cortexkit.alfonso.bridge.ShareTo
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.Came
import io.cortexkit.alfonso.ui.CameOf
import io.cortexkit.alfonso.ui.ComesLater
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.StepSheet
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.fonso
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.RoomWords
import io.cortexkit.alfonso.words.ShareWords
import io.cortexkit.alfonso.words.TapWords
import io.cortexkit.alfonso.words.computerName
import kotlinx.coroutines.delay

/** What the person does in the sheet over another app. */
sealed interface OnShare {
    /** With each letter. The page then lists only who fits. */
    data class Searches(val text: String) : OnShare

    /** @property to one to eight, in the order in which they were chosen. */
    data class Sends(val note: String, val to: List<ShareTo>) : OnShare {
        override fun toString() = "Sends(.., $to)"
    }

    /** Reads again what couldn't be read. */
    data object TriesAgain : OnShare

    /** Alfonso isn't set up yet, and the person wants to do that. */
    data object OpensApp : OnShare

    /** The sheet is over. What wasn't sent is thrown away. */
    data object Closes : OnShare
}

/**
 * The sheet over another app that shares something: what comes along, to whom it goes, and what became of it.
 *
 * It's there before the core has said anything, and before it's known what the other app has given.
 *
 * @param page to whom it can go. Null until the core has said it.
 */
@Composable
fun ShareScreen(share: ShareState, page: ShareFacts?, does: (OnShare) -> Unit) {
    val choosing = rememberSaveable(saver = Choosing.Saver) { Choosing() }
    val tapped = share.target?.let { target -> page?.fonsos?.find { it.fonso == target } }
    if (tapped != null && !choosing.hasBegun) LaunchedEffect(tapped.fonso) { choosing.begins(tapped.target()) }
    if (share.stands == Stands.Over) return
    val sent = page?.sent?.takeIf { it.staged == share.number }
    val closes = { does(OnShare.Closes) }
    if (share.stands == Stands.Sent && sent != null && sent.isWell) ClosesByItself(closes)
    // One and the same sheet from the first frame to the end, so that it shrinks from one step to the next and doesn't go and come.
    val name = say(R.string.share_title)
    val short = instead(share, sent, choosing, does)
    StepSheet(
        closes, name, name.takeIf { short == null }, if (share.stands == Stands.Sent) null else say(R.string.cancel),
        end = when {
            share.stands == Stands.Sent -> ({ Button44(say(R.string.done), closes) })
            short == null -> ({ Send(share, choosing, does) })
            else -> null
        },
        // It isn't on the disk yet. If that fails, somebody has to be here to hear it, because until then nobody else knows of the share.
        isHeld = share.stands == Stands.Storing,
        isUnkept = { share.stands != Stands.Sent && choosing.note.isNotBlank() },
        hasCome = share.stands != Stands.Reading, above = { Above(share, choosing) }, short = short,
    ) { Form(share, page, choosing, does) }
}

/** What stands in the sheet when there's nothing to choose: what became of the share, or why there can't be one. */
private fun instead(share: ShareState, sent: SentShare?, choosing: Choosing, does: (OnShare) -> Unit): (@Composable ColumnScope.() -> Unit)? = when (val stands = share.stands) {
    Stands.Sent -> ({ Afterwards(sent, choosing) })
    Stands.NotSetUp -> ({ Empty(say(R.string.share_set_up), Sign.Computer, button = { SmallButton(say(R.string.share_open_app), { does(OnShare.OpensApp) }) }) })
    Stands.Empty -> ({ Empty(say(R.string.share_empty), Sign.Share) })
    is Stands.TooMany -> if (stands.arePhotos) ({ Empty(say(R.string.share_too_many_photos), Sign.Picture) }) else ({ Empty(say(R.string.share_too_many), Sign.File) })
    Stands.Reading, Stands.Open, Stands.WaitsForFiles, Stands.Storing, Stands.Over -> null
}

/** Everything has gone or goes by itself, so nobody has to stay here for it. */
private val SentShare.isWell get() = to.isNotEmpty() && to.all { (_, became) -> became == Became.Sent || became is Became.Later }

/** Long enough to read it. Whoever needs more time for that has told Android so. */
@Composable
private fun ClosesByItself(closes: () -> Unit) {
    val close by rememberUpdatedState(closes)
    val people = LocalAccessibilityManager.current
    LaunchedEffect(Unit) {
        delay(maxOf(CLOSES_AFTER, people?.calculateRecommendedTimeoutMillis(CLOSES_AFTER, containsText = true, containsControls = true) ?: 0))
        close()
    }
}

private const val CLOSES_AFTER = 3_500L

@Composable
private fun Send(share: ShareState, choosing: Choosing, does: (OnShare) -> Unit) {
    val isTooLong by isTooLong(share, choosing)
    val notRead = share.files.firstNotNullOfOrNull { file -> (file.state as? SharedFile.State.Not)?.why?.words(file.isPhoto) }
    // Each of these reasons stands in the sheet where the thing is that it's about, and in the bar there's no room for them.
    val press = when {
        share.stands == Stands.WaitsForFiles || share.stands == Stands.Storing -> Press.UnderWay
        notRead != null -> Press.Not(say(notRead), isSaidElsewhere = true)
        isTooLong -> Press.Not(say(R.string.share_too_long), isSaidElsewhere = true)
        choosing.chosen.isEmpty() || !share.canSend -> Press.Not(say(R.string.share_choose), isSaidElsewhere = true)
        else -> Press.Yes
    }
    Button44(say(R.string.share_send), { does(OnShare.Sends(choosing.note, choosing.chosen.map(Target::to))) }, press)
}

/** Asked for each letter, and heard only when the answer is another one. */
@Composable
private fun isTooLong(share: ShareState, choosing: Choosing) = remember(share.words, choosing) { derivedStateOf { share.words?.fits(choosing.note) == false } }

/** What has to be seen wherever the list is scrolled to. */
@Composable
private fun Above(share: ShareState, choosing: Choosing) {
    val refused = share.refused?.takeIf { share.stands == Stands.Open }?.let { TapWords.end(it, null, null) }
    if (refused != null) Wash(null, Sign.Warning) { Paragraph(say(refused), tone = Tone.Ink) }
    if (choosing.chosen.size >= ShareSheet.MOST_TARGETS) Note(say(ShareWords.tooMany(ShareSheet.MOST_TARGETS.toLong())))
}

/** What comes along, the note, the search, and to whom. */
private fun PageScope.Form(share: ShareState, page: ShareFacts?, choosing: Choosing, does: (OnShare) -> Unit) {
    val isLocked = share.stands != Stands.Open
    val noRooms = ShareWords.rooms(hasPhotos = share.files.any { it.isPhoto }, hasFiles = share.files.any { !it.isPhoto })
    item("given") { GivenCard(share) { does(OnShare.TriesAgain) } }
    item("note") {
        val isTooLong by isTooLong(share, choosing)
        val label = say(R.string.share_note)
        Field(
            label, choosing.note, { choosing.note = it }, noRooms?.let { say(it) }, if (isTooLong) say(R.string.share_too_long) else null, label, isLong = true,
            press = if (isLocked) Press.UnderWay else Press.Yes, isKept = true, showsLabel = false,
        )
    }
    item("search") {
        SearchField(say(R.string.share_search), choosing.query, {
            choosing.query = it
            does(OnShare.Searches(it))
        })
    }
    if (page == null) return item("later") { ComesLater() }
    val chosen = choosing.chosen
    val isFull = chosen.size >= ShareSheet.MOST_TARGETS
    fun part(heading: Int, listed: List<Target>, others: List<Target>, takes: Boolean) {
        // Whoever was chosen stays in sight, whatever is searched for now. So nothing goes to somebody who can't be seen here.
        val keys = listed.mapTo(HashSet(), Target::key)
        val all = others.filter { it.key !in keys } + listed
        if (all.isEmpty()) return
        section(say(heading))
        for (target in all) item(target.key, "target") {
            val isOn = chosen.any { it.key == target.key }
            val press = when {
                !takes && noRooms != null -> Press.Not(say(noRooms), isSaidElsewhere = true)
                isLocked -> Press.UnderWay
                isFull && !isOn -> Press.Not(say(ShareWords.tooMany(ShareSheet.MOST_TARGETS.toLong())), isSaidElsewhere = true)
                else -> Press.Yes
            }
            TargetRow(target, isOn, press, choosing)
        }
    }
    part(R.string.share_fonsos, page.fonsos.map { it.target() }, chosen.filter { it.to is ShareTo.Fonso }, takes = true)
    part(R.string.share_rooms, page.rooms.map { it.target() }, chosen.filter { it.to is ShareTo.Room }, takes = noRooms == null)
    if (page.fonsos.isEmpty() && page.rooms.isEmpty()) item("nobody") {
        val words = say(ShareWords.nobody(choosing.query))
        if (choosing.query.isBlank()) Empty(words, Sign.People) else Note(words)
    }
}

@Composable
private fun TargetRow(target: Target, isOn: Boolean, press: Press, choosing: Choosing) = TargetCard(target, null, End.Tick(isOn), press) { choosing.turns(target) }

/** @param second in place of the computer. */
@Composable
private fun TargetCard(target: Target, second: Words?, end: End, press: Press = Press.Yes, onTap: (() -> Unit)? = null) = RowsCard {
    if (target.to is ShareTo.Room) {
        Row(say(RoomWords.title(target.name)), second ?: say(ShareWords.room(target.computer)), Start.ATile(OnTile.ASign(Sign.Room)), end, onTap, press)
    } else {
        val computer = target.computer?.let { say(computerName(it)) }
        Row(fonso(target.name, target.face ?: NO_FACE), second ?: computer, end, onTap, press)
    }
}

private val NO_FACE = Face(null, null)

/**
 * What became of it: one target with its face, several with a row each.
 *
 * @param sent null for a moment, until the core has said it.
 */
@Composable
private fun Afterwards(sent: SentShare?, choosing: Choosing) {
    val all = sent?.to ?: return ComesLater()
    // Another version of the app has sent it, and this one can't read to whom.
    if (all.isEmpty()) return CameOf(null, Sign.Share, Came.There, say(R.string.share_was_sent))
    val whereItIs = ShareWords.whereItIs(all)?.let { say(it) }
    for ((to, became) in all) {
        val named = Target(to, null, null, null)
        val target = choosing.chosen.find { it.key == named.key } ?: named
        if (all.size == 1) {
            val why = (became as? Became.Refused)?.why?.let { say(it) }
            val face = if (to is ShareTo.Fonso) (target.face ?: NO_FACE).shown() else null
            CameOf(face, Sign.Room, became.came, say(ShareWords.became(became, target.name)), why, whereItIs)
        } else {
            val words = (became as? Became.Refused)?.why?.let { say(it, ShareWords::notSent) } ?: ShareWords.row(became, target.name)?.let { say(it) }
            TargetCard(target, words, End.HowItCame(became.came))
        }
    }
    if (all.size > 1 && whereItIs != null) Note(whereItIs)
}

private val Became.came get() = when (this) {
    Became.Sending -> Came.UnderWay
    is Became.Later -> Came.Later
    Became.Sent -> Came.There
    is Became.Refused -> Came.Not
    Became.MayHaveArrived, Became.Gone -> Came.Unknown
}
