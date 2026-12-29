package io.cortexkit.alfonso.permissions

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.permissions.Effect
import io.cortexkit.alfonso.bridge.permissions.Kept
import io.cortexkit.alfonso.bridge.permissions.Mail
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.Offer
import io.cortexkit.alfonso.bridge.permissions.OtherRow
import io.cortexkit.alfonso.bridge.permissions.Place
import io.cortexkit.alfonso.bridge.permissions.PlaceState
import io.cortexkit.alfonso.bridge.permissions.Said
import io.cortexkit.alfonso.bridge.permissions.SignedState
import io.cortexkit.alfonso.bridge.permissions.StoppedBy
import io.cortexkit.alfonso.bridge.permissions.TheirWords
import io.cortexkit.alfonso.ui.Badge
import io.cortexkit.alfonso.ui.Beside
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Mark
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Problem
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.things.filed
import io.cortexkit.alfonso.words.PermissionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.bridge.permissions.Row as Permission

/** What modules have said after a revoke. It stays until the person has put it away, because its row is gone. */
internal fun PageScope.said(all: List<Said>, does: (OnPermissions) -> Unit) = cards(all, { "said ${it.id}" }) { SaidCard(it, does) }

@Composable
private fun SaidCard(said: Said, does: (OnPermissions) -> Unit) = Card {
    val subject = own(said.subject.text)
    Beside({ SmallButton(say(R.string.done), { does(OnPermissions.PutAway(said.id)) }, about = subject) }) {
        Paragraph(subject, Letters.Title)
        Paragraph(own(said.message.text))
        Paragraph(say(PermissionWords.computer(said.computer)), Letters.Meta, Tone.Soft)
    }
}

/** What isn't known. It stands below what is known, and never without a computer's name. */
internal fun PageScope.unknown(notes: List<Note>) = rowsCard(notes.withIndex().toList(), { "unknown ${it.index}" }) { (_, note) -> UnknownLine(note) }

@Composable
private fun UnknownLine(note: Note) {
    val clock = clock()
    val title = timed { now -> PermissionWords.note(note, now, clock).let { Timed(it.title, it.changesAt) } } ?: return
    val text = timed { now -> PermissionWords.note(note, now, clock).let { heading -> heading.text?.let { Timed(it, heading.changesAt) } } }
    Row(title, text, Start.ASign(Sign.Computer, Tone.Soft))
}

/**
 * The permissions, each on a card of its own.
 *
 * @param fonso the name of the holder, if it's a Fonso.
 * @param leads to another row that this one speaks about.
 */
internal fun PageScope.permissions(rows: List<Permission>, fonso: String?, does: (OnPermissions) -> Unit, leads: (OtherRow) -> Unit) =
    cards(rows, { "permission ${it.key.text}" }) { PermissionCard(it, fonso, does, leads) }

/** One permission or refusal: what it covers, where it counts and for how long, and what can be done with it. */
@Composable
internal fun PermissionCard(row: Permission, fonso: String?, does: (OnPermissions) -> Unit, leads: (OtherRow) -> Unit) = Card {
    val subject = filed(row.read?.subject?.map { it.lines }, row.subject.text) ?: own(row.subject.text)
    val words = PermissionWords.offer(row.offer)
    val end: @Composable () -> Unit = {
        when (row.offer) {
            Offer.Revoke -> if (words != null) SmallButton(say(words), { does(OnPermissions.Press(row.key)) }, look = ButtonLook.DangerPlain, about = subject)
            // It allows more, so it doesn't look like the button that takes something away.
            Offer.AllowAgain -> if (words != null) TextLink(say(words), { does(OnPermissions.Press(row.key)) }, about = subject)
            Offer.OnComputer, Offer.Nothing -> Unit
        }
    }
    Beside(end) {
        Covers(row, subject, fonso)
        Stands(row, fonso)
        if (row.offer == Offer.OnComputer && words != null) Small(words)
    }
    Stopped(row.places, row, leads)
    for (place in row.places) if (place.canConfirm) {
        val waits = PermissionWords.waiting(place) ?: continue
        Beside({ TextLink(say(R.string.perm_confirm), { does(OnPermissions.PressConfirm(row.key, place.computer.key)) }, about = subject) }) { Small(waits, Tone.Amber) }
    }
    for (place in row.places) place.problem?.let { problem ->
        val from = PermissionWords.says(place, row)?.let { say(it) }
        val words = filed(place.readProblem?.map { it.lines }, problem.text) ?: own(problem.text)
        if (from == null) Problem(words) else Problem(from + words, listOf(Mark(from)))
    }
}

@Composable
private fun Covers(row: Permission, subject: Words, fonso: String?) {
    val mark = PermissionWords.mark(row)
    if (row.effect == Effect.Allowed && mark != null) InLine {
        Paragraph(subject, Letters.Title)
        Badge(say(mark), Tone.Amber)
    } else Paragraph(subject, Letters.Title)
    row.heldBy?.let { Paragraph(own(it.text)) }
    PermissionWords.worker(row, fonso)?.let { Paragraph(say(it)) }
    val line = if (row.line != null) filed(row.read?.line?.map { it.lines }, row.line?.text)
        else if (row.mail !is Mail.Rule) filed(row.read?.scope?.map { it.lines }, row.sentence?.text) else null
    line?.let { Paragraph(it) }
    Says(null, null, row.mail, isAsked = false)
    PermissionWords.methods(row)?.let { Paragraph(say(it)) }
    if (row.effect != Effect.Allowed && mark != null) Small(mark, if (row.effect == Effect.Refused) Tone.Brick else Tone.Amber)
}

/**
 * What it is in full. For a rule about mail that's the account and the addresses, because the computer's own sentence can say less.
 *
 * @param isAsked it stands in a question, and not in a row of the page.
 */
@Composable
internal fun Says(line: TheirWords?, sentence: TheirWords?, mail: Mail?, isAsked: Boolean) {
    val words = line ?: sentence.takeIf { mail !is Mail.Rule }
    if (words != null) Paragraph(own(words.text))
    if (mail == null) return
    for (one in PermissionWords.mail(mail, isAsked)) Paragraph(say(one))
    // With its id the person can find it on the computer.
    if (mail is Mail.Unreadable) Paragraph(exact(mail.id), Letters.Code, Tone.Soft)
}

/** Where and how long, and what is going on with it there. */
@Composable
private fun Stands(row: Permission, fonso: String?) {
    val clock = clock()
    timed { now -> PermissionWords.whereAndHowLong(row, now, clock) }?.let { Paragraph(it, Letters.Meta, Tone.Soft) }
    PermissionWords.left(row, fonso)?.let { Small(it) }
    PermissionWords.counts(row)?.let { Small(it, Tone.Amber) }
    for (place in row.places) timed { now -> PermissionWords.seen(place, row, now, clock) }?.let { Paragraph(it, Letters.Small) }
    for ((place, words) in PermissionWords.states(row)) {
        Small(words, toneOf(place.state))
        PermissionWords.removal(place, row.effect).forEach { Small(it) }
    }
    for (message in row.places.mapNotNull { (it.state as? PlaceState.Pending)?.message }.distinct()) Paragraph(own(message.text), Letters.Small)
    for (place in row.places) {
        // Once it's confirmed, the line above says how far that is, and nothing waits for the person any more.
        if (!place.canConfirm && place.state !is PlaceState.Signed) PermissionWords.waiting(place)?.let { Small(it, Tone.Amber) }
    }
    PermissionWords.stillCounts(row)?.let { Small(it, Tone.Amber) }
    for (other in row.elsewhere) Small(PermissionWords.elsewhere(other, row.effect, isAsked = false), Tone.Amber)
}

/** What keeps it from counting, with the way to it if it's on the page. The same thing on all of its computers is said once. */
@Composable
private fun Stopped(places: List<Place>, row: Permission, leads: (OtherRow) -> Unit) {
    val isSame = places.distinctBy { it.stoppedBy }.size == 1
    for (place in if (isSame) places.take(1) else places) {
        val words = (if (isSame) PermissionWords.stoppedBy(place) else PermissionWords.stoppedBy(place, row)) ?: continue
        when (val by = place.stoppedBy) {
            is StoppedBy.Refusal -> TextLink(say(words), { leads(by.otherRow) })
            StoppedBy.Another, null -> Small(words, Tone.Amber)
        }
    }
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
