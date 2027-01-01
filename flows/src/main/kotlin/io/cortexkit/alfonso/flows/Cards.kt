package io.cortexkit.alfonso.flows

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.ComputerName as PairedName
import io.cortexkit.alfonso.bridge.automations.AtEnd
import io.cortexkit.alfonso.bridge.automations.Below
import io.cortexkit.alfonso.bridge.automations.Beside
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.ComputerName
import io.cortexkit.alfonso.bridge.automations.KindCard
import io.cortexkit.alfonso.bridge.automations.Mark
import io.cortexkit.alfonso.bridge.automations.Marks
import io.cortexkit.alfonso.bridge.automations.Name
import io.cortexkit.alfonso.bridge.automations.Need
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.Tapped
import io.cortexkit.alfonso.bridge.automations.TemplateCard
import io.cortexkit.alfonso.bridge.automations.TheirWords
import io.cortexkit.alfonso.ui.CardLine
import io.cortexkit.alfonso.ui.CardMark
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Found
import io.cortexkit.alfonso.ui.Marked
import io.cortexkit.alfonso.ui.Picture
import io.cortexkit.alfonso.ui.ShortRow
import io.cortexkit.alfonso.ui.Standing as HowItStands
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.ThingCard
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.troubleBrief
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.Ages
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.computerName

/** Several flows of one kind, in one row. The face of a Fonso would say something wrong about the others, so they have the sign of the kind. */
@Composable
internal fun KindRow(card: KindCard, onTap: () -> Unit) {
    val need = card.need
    val below = card.below
    // Its author's words can be long, and stand whole on the next page. Ours are "5 of 24 failed" or a time, and nobody may miss the end of these.
    val whole = (below as? Below.Ours)?.let { Marked(say(it.sentence), if (need == null) Tone.Soft else toneOf(need)) }
    ShortRow(
        own(card.title.text), Picture.OfThing(card.icon), onTap, below = (below as? Below.Theirs)?.let { own(it.theirWords.text) }, why = whole,
        end = card.count?.let { own(it.toString()) }, needs = need?.let { say(R.string.flow_needs_you) },
    )
}

/** One flow. Whatever is cut here stands whole on its sheet. */
@Composable
internal fun FlowRow(card: Card, beside: Beside, names: Names, onTap: () -> Unit) {
    val words = names.words
    val need = beside.need
    val explanation = names.rowExplanations[card.key]?.let { troubleBrief(it) }
    // Of one that has moved, the computer says itself why it's off.
    val reason = explanation ?: (card.standing as? Standing.AfterMove)?.says.shown()?.let(::own)
    val why = need?.let { timed { now -> words.need(card, it, now) } }?.let {
        // Only what says when it failed is a whole sentence.
        if (reason == null) it else if (need == Need.RunFailed) together(listOf(it, reason)) else dotted(listOf(it, reason))
    }
    val standing = card.standing
    val hold = card.hold?.let { hold -> timed { now -> words.hold(hold, card.key.computer, now).let { Timed(it.title, it.changesAt) } } }
    ShortRow(
        nameOf(card.name, names), card.fonso?.let { Picture.OfFonso(names.face(it)) } ?: Picture.OfThing(card.icon), onTap,
        // The computer comes first, because the end of this line can be cut.
        below = listOfNotNull(card.computer?.let { named(it) }, beside.below.shown()?.let(::own)).takeIf { it.isNotEmpty() }?.let(::dotted),
        why = why?.let { Marked(it, toneOf(checkNotNull(need))) },
        more = listOfNotNull(
            names.held[card.key]?.let { Marked(say(it.label), Tone.Soft) }, if (standing == Standing.Removed) explanation?.let { Marked(it, Tone.Soft) } else null,
            // That it's paused is said by where it stands. Who has done it isn't.
            if ((standing as? Standing.Paused)?.by != null || standing is Standing.TurnedOff || standing is Standing.Other) Marked(say(words.standing(card)), Tone.Soft) else null,
            if (need == null) hold?.let { Marked(it, Tone.Amber) } else null,
            card.tapped?.let {
                val refused = names.changeExplanations[card.key]?.let { troubleBrief(it.trouble) }
                Marked(refused ?: say(words.tapped(it, card.key.computer)), if (it is Tapped.UnderWay) Tone.Soft else Tone.Amber)
            },
        ),
        end = when (val end = beside.end) {
            is AtEnd.Ran -> timed { now -> Ages.spelled(end.at, now) }
            is AtEnd.Says -> say(end.sentence)
            null -> null
        },
        needs = need?.let { say(R.string.flow_needs_you) },
    )
}

/** What only waits for the person isn't wrong. */
private fun toneOf(need: Need): Tone = when (need) {
    Need.Approval, Need.UpdateApproval, Need.Key -> Tone.Amber
    Need.RunFailed, Need.Decision, Need.StoppedByComputer, Need.StoppedByMove -> Tone.Brick
}

/**
 * One flow on the page of a restore review.
 *
 * @param offSince how it stands, in place of how it stood before.
 */
@Composable
internal fun OneFlow(card: Card, names: Names, offSince: Words, onTap: () -> Unit) {
    val words = names.words
    val reaches = card.reaches as? Reaches.Fonso
    val says = card.words.map { own(it.text) }.ifEmpty { listOfNotNull(card.does.shown()?.let(::own)) }
    ThingCard(
        Found(nameOf(card.name, names)), onTap, if (reaches == null) Start.AnIcon(card.icon) else Start.AFace(names.face(reaches.fonso), FaceSize.Small),
        words = if (says.isEmpty()) null else Found(says.reduce { all, next -> all.below(next) }), marks = listOfNotNull(words.installedBy(card)?.let { CardMark(say(it)) }),
        standing = HowItStands(Stands.Idle, offSince),
        lines = listOfNotNull(
            card.computer?.let { CardLine(named(it)) }, card.update?.let { CardLine(say(words.update(it)), Tone.Amber) },
            card.tapped?.let {
                val why = names.changeExplanations[card.key]?.let { troubleBrief(it.trouble) }
                CardLine(why ?: say(words.tapped(it, card.key.computer)), if (it is Tapped.UnderWay) Tone.Soft else Tone.Amber)
            },
        ),
    )
}

@Composable
internal fun OneTemplate(card: TemplateCard, marks: Marks, names: Names, onTap: () -> Unit) {
    val words = names.words
    ThingCard(
        Found(own(card.title.text), marks.name.places()), onTap, Start.AnIcon(card.icon), end = say(words.made(card)), words = card.does?.let { Found(own(it.text), marks.does.places()) },
        lines = listOfNotNull(CardLine(say(words.makers(card.makers))), card.computer?.let { CardLine(named(it)) }),
    )
}

/** A name as it's written now. */
@Composable
internal fun nameOf(name: Name, names: Names): Words = timed { now -> names.words.name(name, now) } ?: own("")

private fun List<Mark>.places(): List<IntRange> = map { it.from.toInt()..<it.to.toInt() }

/** The dot beside the words. They say the same. */
internal fun standsOf(standing: Standing): Stands = when (standing) {
    Standing.Running -> Stands.Well
    Standing.Waiting, Standing.WaitsAfterMove, Standing.WaitsForKey, Standing.WaitsForApproval -> Stands.Waits
    Standing.LastRunFailed, Standing.NeedsReconciling -> Stands.Wrong
    is Standing.Paused, is Standing.AfterMove, is Standing.TurnedOff -> Stands.Idle
    Standing.Removed, is Standing.NotInstalled, is Standing.Other -> Stands.Off
}

@Composable
internal fun named(computer: ComputerName): Words = say(computerName(PairedName(computer.name, computer.mark)))

/** Somebody's words, or nothing when there are none. */
internal fun TheirWords?.shown(): String? = this?.text?.takeIf { it.isNotBlank() }
