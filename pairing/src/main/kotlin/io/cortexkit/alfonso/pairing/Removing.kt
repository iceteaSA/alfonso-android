package io.cortexkit.alfonso.pairing

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnRemoval
import io.cortexkit.alfonso.bridge.RemovalOffer
import io.cortexkit.alfonso.bridge.WouldBeLost
import io.cortexkit.alfonso.bridge.devices.Dismissal
import io.cortexkit.alfonso.bridge.devices.DisplayedActions
import io.cortexkit.alfonso.bridge.devices.EffectiveAction
import io.cortexkit.alfonso.bridge.devices.LossFactsStatus
import io.cortexkit.alfonso.bridge.devices.OtherConnection
import io.cortexkit.alfonso.bridge.devices.RemovalSheet
import io.cortexkit.alfonso.bridge.removecomputer.Card
import io.cortexkit.alfonso.bridge.removecomputer.KeyNames
import io.cortexkit.alfonso.ui.BelowInCard
import io.cortexkit.alfonso.ui.Beside
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.LinedInWash
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.ManyLines
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OneLine
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.PointsCard
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberOneTap
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.OnEachVisit
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.AppWords
import io.cortexkit.alfonso.words.RemovalWords
import io.cortexkit.alfonso.bridge.removecomputer.Press as Does
import io.cortexkit.alfonso.ui.Card as OnCard

/**
 * Removing a lost computer from the account, over whatever is open: the question, what came of it, and what is left to do then. The core has written
 * each of its sentences and says what can be pressed. Here is only how it looks.
 *
 * What goes back to the core names the page that was seen when the finger came down. When the page has become another one until the finger is lifted,
 * the core takes nothing of it, so nobody removes something with a press that began on another question.
 *
 * @param lost what only this phone has for the computer, see [io.cortexkit.alfonso.bridge.RemovalFacts.lost].
 * @param fonsos what the person calls a Fonso. Null for one that this phone doesn't know.
 * @param opensKeys closes the sheet with what it gets, and then opens the page of the sign-ins and keys. Null when there's no such page, because this
 *   phone has no computer any more.
 */
@Composable
fun RemovingSheet(sheet: RemovalSheet, lost: WouldBeLost, fonsos: (FonsoId) -> String?, does: (OnRemoval) -> Unit, opensKeys: ((OnRemoval) -> Unit)?) {
    val page = sheet.rendered.page
    val tap = rememberOneTap(sheet.actions)
    val sends = { what: OnRemoval -> tap.takes { does(what) } }
    val isBusy = sheet.dismissal == Dismissal.Busy
    Sheet(
        { sends(OnRemoval.Dismiss(sheet.actions.sheet)) }, say(page.title), page.text?.let { say(it) }, isHeld = isBusy,
        // The end is another page than the question, and is read from its beginning.
        state = rememberSheet(sheet.actions.sheet to page.title),
        foot = {
            Seen(sheet.actions) { seen ->
                Column { Foot(sheet, seen, sends, opensKeys?.let { opens -> { closes -> tap.takes { opens(closes) } } }) }
            }
        },
    ) {
        Seen(sheet.actions) { seen ->
            Column {
                for (card in page.cards) when (card) {
                    is Card.List -> PointsCard(say(card.title), card.points.map { say(it) })
                    is Card.Lost -> Lost(card, sheet.lossFacts, lost, fonsos)
                    is Card.Others -> Others(card, sheet.rendered.others, isBusy) { sends(OnRemoval.OtherConnection(seen(), it.handle)) }
                    is Card.Keys -> Wash(say(card.title)) {
                        Paragraph(say(card.text), tone = Tone.Ink)
                        card.names?.let { Names(it) }
                    }
                }
            }
        }
    }
}

@Composable
private fun Foot(sheet: RemovalSheet, seen: () -> DisplayedActions, sends: (OnRemoval) -> Unit, opensKeys: ((OnRemoval) -> Unit)?) {
    val page = sheet.rendered.page
    val isBusy = sheet.dismissal == Dismissal.Busy
    // They stand with the buttons, because they have to be read before one is pressed. One that comes while the sheet is open is said by itself.
    Column(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) {
        for (line in page.lines) Wash(null) { Paragraph(say(line), tone = Tone.Ink) }
    }
    val button = page.button
    if (button != null) MainButton(
        say(button.label),
        {
            when (sheet.primary) {
                EffectiveAction.Remove -> sends(OnRemoval.Remove(seen()))
                EffectiveAction.TryAgain -> sends(OnRemoval.TryAgain(seen()))
                EffectiveAction.None, EffectiveAction.Disabled -> Unit
            }
        },
        when (sheet.primary) {
            EffectiveAction.Remove, EffectiveAction.TryAgain -> Press.Yes
            // A wheel would promise that it goes on by itself, and it doesn't as long as the phone can't read its own storage. The card above says so.
            else -> if (button.works && sheet.lossFacts == LossFactsStatus.Unreadable) Press.Not(say(RemovalWords.lostUnread()), isSaidElsewhere = true) else Press.UnderWay
        },
        if (button.press == Does.Remove) ButtonLook.Danger else ButtonLook.Dark,
    )
    val keys = page.cards.firstNotNullOfOrNull { it as? Card.Keys }
    val names = keys?.names
    if (names != null) MainButton(say(names.open), { sends(OnRemoval.OpenTheList(seen())) }, if (sheet.openChecklist) Press.Yes else Press.UnderWay)
    else if (keys != null && opensKeys != null) MainButton(say(keys.open), { opensKeys(OnRemoval.Done(seen())) }, if (isBusy) Press.UnderWay else Press.Yes)
    val isAlone = button == null && names == null && (keys == null || opensKeys == null)
    if (!isBusy || isAlone) MainButton(
        say(page.close),
        // Only the page after a removal has the card about the keys, and the core has a tap of its own for the end of that one.
        { sends(if (keys == null) OnRemoval.Dismiss(seen().sheet) else OnRemoval.Done(seen())) },
        if (isBusy) Press.UnderWay else Press.Yes, if (isAlone) ButtonLook.Dark else ButtonLook.Plain,
    )
}

/** What exists nowhere but on this phone, as before a computer is removed only from the phone. What is still on its way isn't lost, so it stands below. */
@Composable
private fun Lost(card: Card.Lost, status: LossFactsStatus, lost: WouldBeLost, fonsos: (FonsoId) -> String?) {
    if (status == LossFactsStatus.Unreadable) return Wash(say(card.sentence)) { Paragraph(say(RemovalWords.lostUnread()), tone = Tone.Ink) }
    val all = AppWords.lost(lost, fonsos)
    if (all.isNotEmpty()) Wash(say(card.sentence)) { ManyLines { for (one in all) OneLine(say(one)) } }
    AppWords.onTheWay(lost, fonsos)?.let { Note(say(it)) }
}

/** What else in the account could belong to the lost computer. Nobody knows what each of them is, so only its own facts stand there. */
@Composable
private fun Others(card: Card.Others, others: List<OtherConnection>, isBusy: Boolean, removes: (OtherConnection) -> Unit) {
    if (others.isEmpty()) return
    OnCard {
        Box(Modifier.semantics { heading() }) { Paragraph(say(card.title), Letters.Title) }
        Box(Modifier.padding(top = 5.dp, bottom = 4.dp)) { Paragraph(say(card.text)) }
        BelowInCard(null, others.size) { at ->
            val one = others[at]
            key(one.handle) {
                val name = say(RemovalWords.name(one))
                Beside({ SmallButton(say(card.remove), { removes(one) }, if (isBusy) Press.Not() else Press.Yes, ButtonLook.DangerPlain, about = name) }) {
                    Paragraph(name, Letters.Title)
                    timed { now -> RemovalWords.seen(one, now) }?.let { Paragraph(it, Letters.Small) }
                }
            }
        }
    }
}

/** The first of the keys that the computer had, how many more there are, and that there can be others. */
@Composable
private fun Names(names: KeyNames) {
    val more = names.more
    val count = names.rows.size
    LinedInWash(count + (if (more == null) 0 else 1) + 1) { at ->
        val row = names.rows.getOrNull(at)
        if (row != null) {
            Paragraph(own(row.name), Letters.Title)
            row.kind?.let { Paragraph(say(it), Letters.Small) }
        } else if (more != null && at == count) Paragraph(say(more), Letters.Title)
        else Paragraph(say(names.incomplete), Letters.Small)
    }
}

/**
 * Removing a computer from the account that this phone has never been paired with.
 *
 * @property offers those of the core. A computer without one gets no line, and nothing says why.
 * @property isInFront no page and no question of the app lies over this one.
 * @property sees somebody has the page of such a computer in front of them.
 * @property opens the number of the offer that was tapped.
 */
data class UnpairedRemoval(val offers: List<RemovalOffer>, val isInFront: Boolean, val sees: () -> Unit, val opens: (Long) -> Unit)

/** The quiet line on a page about one such computer, for a person who doesn't have it any more. Null without an offer: then the page has no room for it. */
internal fun UnpairedRemoval?.lineFor(computer: ComputerKey): (@Composable () -> Unit)? {
    val offer = this?.offers?.find { it.computer == computer } ?: return null
    return { RemovesUnpaired(offer, opens) }
}

/**
 * Whether the line always stays in sight, at the foot of the page. With large letters it would take the room of what the page is for, and hide its main
 * button. Then it stands at the end of what is scrolled.
 */
@Composable
internal fun isLineAtFoot() = LocalDensity.current.fontScale <= 1.3f

@Composable
private fun RemovesUnpaired(offer: RemovalOffer, opens: (Long) -> Unit) {
    val tap = rememberOneTap(offer)
    Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Paragraph(say(offer.text), Letters.Small, isCentered = true)
        TextLink(say(offer.label), { tap.takes { opens(offer.open) } }, isCentered = true)
    }
}

/** To be called by a page about one such computer, whether or not it has the line. */
@Composable
internal fun SeesUnpaired(computer: ComputerKey, removal: UnpairedRemoval?) {
    if (removal != null) OnEachVisit(removal.isInFront, computer, removal.sees)
}
