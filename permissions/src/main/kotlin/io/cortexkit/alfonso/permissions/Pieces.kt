package io.cortexkit.alfonso.permissions

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.LinkedHeading
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.PermissionLines
import io.cortexkit.alfonso.bridge.PermissionWords
import io.cortexkit.alfonso.bridge.StoppedWords
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.permissions.Effect
import io.cortexkit.alfonso.bridge.permissions.Kept
import io.cortexkit.alfonso.bridge.permissions.Mail
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.Offer
import io.cortexkit.alfonso.bridge.permissions.OtherRow
import io.cortexkit.alfonso.bridge.permissions.PermissionIdentity
import io.cortexkit.alfonso.bridge.permissions.PlaceState
import io.cortexkit.alfonso.bridge.permissions.Said
import io.cortexkit.alfonso.bridge.permissions.SignedState
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.Badge
import io.cortexkit.alfonso.ui.BelowInCard
import io.cortexkit.alfonso.ui.Beside
import io.cortexkit.alfonso.ui.BesideMark
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Logo
import io.cortexkit.alfonso.ui.Mark
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Problem
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.filed
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.PermissionWords as OwnWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.bridge.permissions.Row as Permission

/** What modules have said after a revoke. It stays until the person has put it away, because its row is gone. */
internal fun PageScope.said(all: List<Said>, computers: List<Sentence>, reasons: Reasons, does: (OnPermissions) -> Unit) =
    cards(all.zip(computers), { "said ${it.first.id}" }) { (one, computer) -> SaidCard(one, computer, reasons.of(one), reasons.actions, does) }

@Composable
private fun SaidCard(said: Said, computer: Sentence, reason: Trouble?, actions: TroubleActions?, does: (OnPermissions) -> Unit) = Card {
    val subject = own(said.subject.text)
    Beside({ SmallButton(say(R.string.done), { does(OnPermissions.PutAway(said.id)) }, about = subject) }) {
        Paragraph(subject, Letters.Title)
        // The reason says the same in the person's language, and has these words among what can be copied.
        if (reason?.isExact != true) Paragraph(own(said.message.text))
        Paragraph(say(computer), Letters.Meta, Tone.Soft)
    }
    if (reason != null) Box(Modifier.padding(top = 6.dp)) { TroubleLines(reason, actions, inCard = true) }
}

/** What isn't known. It stands below what is known, and never without a computer's name. */
internal fun PageScope.unknown(notes: List<Note>, words: List<PermissionLines>, reasons: Reasons) =
    rowsCard(notes.zip(words).withIndex().toList(), { "unknown ${it.index}" }) { (_, one) -> UnknownLine(one.second, reasons.of(one.first), reasons.actions) }

@Composable
private fun UnknownLine(says: PermissionLines, reason: Trouble?, actions: TroubleActions?) {
    val title = say(says.title)
    val text = says.text?.let { say(it) }
    if (reason == null) return Row(title, text, Start.ASign(Sign.Computer, Tone.Soft))
    Column {
        Row(title, text, Start.ASign(Sign.Computer, Tone.Soft))
        ReasonBelow(reason, actions)
    }
}

/**
 * The permissions, each on a card of its own. One that ends with another one stands on the card of that one, below it.
 *
 * @param words what the core says about each of them.
 * @param headings the words above those.
 * @param leads to another row that this one speaks about.
 */
internal fun PageScope.permissions(
    rows: List<Permission>, words: List<PermissionWords>, headings: List<LinkedHeading>, reasons: Reasons, does: (OnPermissions) -> Unit, leads: (OtherRow) -> Unit,
) = cards(together(rows, words, headings), { "permission ${it.row.key.text}" }) { PermissionCard(it, reasons.only(it), does, leads) }

/** @param reasons those of all permissions on this card. */
@Composable
internal fun PermissionCard(of: Together, reasons: Reasons, does: (OnPermissions) -> Unit, leads: (OtherRow) -> Unit) = Card {
    if (of.below.isEmpty()) return@Card One(Told(of.row, of.wordsOf(of.row)), null, reasons, does, leads)
    // Only the service itself says what it is. A name that looks like it is no sign of it.
    BesideMark(if (of.row.identity == PermissionIdentity.GitHub) Logo.GitHub else null) {
        val above = Told(of.row, of.wordsOf(of.row))
        One(above, null, reasons, does, leads, isAtTop = true)
        BelowInCard(of.heading?.let { say(it) }, of.below.size) { at ->
            val row = of.below[at]
            key(row.key.text) { One(Told(row, of.wordsOf(row)), above, reasons, does, leads) }
        }
    }
}

/** A permission, and what the core says about it. */
@Immutable
private data class Told(val row: Permission, val says: PermissionWords?)

/**
 * One permission or refusal: what it covers, where it counts and for how long, and what can be done with it.
 *
 * @param above the permission that this one ends with and stands below. What is the same for both isn't said twice. How this one stands always is.
 * @param isAtTop others stand below it, so its button is beside its first line.
 */
@Composable
private fun One(told: Told, above: Told?, reasons: Reasons, does: (OnPermissions) -> Unit, leads: (OtherRow) -> Unit, isAtTop: Boolean = false) {
    val (row, says) = told
    val subject = filed(row.read?.subject?.map { it.lines }, row.subject.text) ?: own(row.subject.text)
    val scope = scopeOf(row)
    // Often both are about the same thing, and only how far they go is different.
    val saysScope = above != null && scope != null && row.subject == above.row.subject
    val title = if (saysScope) scope else subject
    // Several of them on one card can be about the same thing, and then the button has to say more than that.
    val about = if (above == null) subject else together(listOfNotNull(title, scope.takeIf { !saysScope }) + says?.mail.orEmpty().map { say(it) })
    val button = says?.button
    val end: @Composable () -> Unit = {
        when (row.offer) {
            Offer.Revoke -> if (button != null) SmallButton(say(button), { does(OnPermissions.Press(row.key)) }, look = ButtonLook.DangerPlain, about = about)
            // It allows more, so it doesn't look like the button that takes something away.
            Offer.AllowAgain -> if (button != null) TextLink(say(button), { does(OnPermissions.Press(row.key)) }, about = about)
            Offer.OnComputer, Offer.Nothing -> Unit
        }
    }
    Beside(end, isAtTop) {
        Covers(told, above, title, scope.takeIf { !saysScope })
        if (says != null) Stands(row, says, above?.says, reasons)
        says?.onComputer?.let { Small(it) }
    }
    // Beside the button there would be little room for them, and they can have links of their own.
    for (place in row.places) reasons.of(row, place)?.let { reason ->
        Column(Modifier.padding(top = 6.dp)) {
            // Not every reason names its computer, and with several of them nobody could tell whose it is.
            OwnWords.says(place, row)?.let { Paragraph(say(it), Letters.Small, Tone.Soft) }
            TroubleLines(reason, reasons.actions, inCard = true)
        }
    }
    if (says == null) return
    for (one in says.stopped) Stopped(one, leads)
    for (one in says.confirms) {
        val waits = one.waits ?: continue
        Beside({ TextLink(say(one.button), { does(OnPermissions.PressConfirm(row.key, one.computer)) }, about = about) }) { Small(waits, Tone.Amber) }
    }
    for ((problem, name) in row.places.filter { it.problem != null }.zip(says.problems)) {
        val from = name.from?.let { say(it) }
        val written = problem.problem?.text ?: continue
        val words = filed(problem.readProblem?.map { it.lines }, written) ?: own(written)
        if (from == null) Problem(words) else Problem(from + words, listOf(Mark(from)))
    }
}

/** The computer's sentence about how far it goes. Null where the rule about mail says it in full. */
@Composable
private fun scopeOf(row: Permission): Words? = when {
    row.line != null -> filed(row.read?.line?.map { it.lines }, row.line?.text)
    row.mail !is Mail.Rule -> filed(row.read?.scope?.map { it.lines }, row.sentence?.text)
    else -> null
}

@Composable
private fun Covers(told: Told, above: Told?, title: Words, scope: Words?) {
    val (row, says) = told
    val mark = says?.mark
    val letters = if (above == null) Letters.Title else Letters.BelowTitle
    if (row.effect == Effect.Allowed && mark != null) InLine {
        Paragraph(title, letters)
        Badge(say(mark), Tone.Amber)
    } else Paragraph(title, letters)
    row.heldBy?.takeIf { it != above?.row?.heldBy }?.let { Paragraph(own(it.text)) }
    if (above == null || row.throughWorker != above.row.throughWorker) says?.worker?.let { Paragraph(say(it)) }
    scope?.let { Paragraph(it) }
    for (one in says?.mail.orEmpty()) Paragraph(say(one))
    says?.methods?.let { Paragraph(say(it)) }
    if (row.effect != Effect.Allowed && mark != null) Small(mark, if (row.effect == Effect.Refused) Tone.Brick else Tone.Amber)
}

/** Where and how long, and what is going on with it there. */
@Composable
private fun Stands(row: Permission, says: PermissionWords, above: PermissionWords?, reasons: Reasons) {
    if (says.reach.isNotEmpty() && says.reach != above?.reach) Paragraph(dotted(says.reach.map { say(it) }), Letters.Meta, Tone.Soft)
    says.left?.let { Small(it) }
    says.doesntCount?.let { Small(it, Tone.Amber) }
    for (one in says.old) Paragraph(say(one), Letters.Small)
    for (one in says.states) {
        val place = row.places.find { it.computer.key == one.computer }
        Small(one.words, place?.let { toneOf(it.state) } ?: Tone.Soft)
    }
    // As below a revoke that has ended: a reason with exact words stands in place of the module's own.
    val messages = row.places.mapNotNull { place -> (place.state as? PlaceState.Pending)?.message?.takeIf { reasons.of(row, place)?.isExact != true } }
    for (message in messages.distinct()) Paragraph(own(message.text), Letters.Small)
    for (one in says.also) Small(one, Tone.Amber)
}

/** What keeps it from counting, with the way to it if it's on the page. */
@Composable
private fun Stopped(by: StoppedWords, leads: (OtherRow) -> Unit) {
    val other = by.leadsTo
    if (other != null) TextLink(say(by.words), { leads(other) }) else Small(by.words, Tone.Amber)
}

@Composable
private fun Small(words: Sentence, tone: Tone = Tone.Soft) = Paragraph(say(words), Letters.Small, tone)

/** Amber while something isn't over or known, brick when it hasn't worked. */
private fun toneOf(state: PlaceState) = when (state) {
    PlaceState.Allowed, is PlaceState.Revoked -> Tone.Soft
    is PlaceState.Revoking, is PlaceState.Pending, PlaceState.NotKnown -> Tone.Amber
    PlaceState.NotReached, is PlaceState.NotRevoked -> Tone.Brick
    is PlaceState.Kept -> when (state.kept) {
        Kept.Here, is Kept.Everywhere -> Tone.Soft
        is Kept.Removing, Kept.Unreadable -> Tone.Amber
        is Kept.Failed -> Tone.Brick
    }
    is PlaceState.Signed -> when (state.state) {
        SignedState.UnderWay, SignedState.Unsure, SignedState.Telling, SignedState.NotKnown -> Tone.Amber
        SignedState.Refused, SignedState.NotReached -> Tone.Brick
    }
}
