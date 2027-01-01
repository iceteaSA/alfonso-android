package io.cortexkit.alfonso.asks

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.question.AgainAction
import io.cortexkit.alfonso.bridge.question.ClosedActions
import io.cortexkit.alfonso.bridge.question.EarlierOutcome
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.RecordedWhole
import io.cortexkit.alfonso.bridge.question.TextField
import io.cortexkit.alfonso.bridge.question.What
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Field as Editor
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.AgainWords
import io.cortexkit.alfonso.words.R

/** The last card on an ended question, with the note replacing only the row that was pressed. */
internal fun PageScope.closedActions(on: OnQuestionPage) {
    when (val actions = on.page.closedActions) {
        is ClosedActions.Blocked -> {
            item("cannot reopen") {
                Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) {
                    Paragraph(say(AgainWords.blocked(actions.reason)), tone = Tone.Soft)
                }
            }
            return
        }
        is ClosedActions.Offered -> item("closed actions") {
            RowsCard {
                if (actions.open) AgainRow(on, actions, AgainAction.Open, Sign.Undo)
                if (actions.park) AgainRow(on, actions, AgainAction.Park, Sign.Bookmark)
            }
        }
        null -> Unit
    }
    comesOf(on, What.OpenAgain, What.ParkAgain)
}

@Composable
private fun AgainRow(on: OnQuestionPage, actions: ClosedActions.Offered, action: AgainAction, sign: Sign) {
    val title = say(AgainWords.action(action))
    val explanation = say(AgainWords.explains(action, on.page.who))
    val press = if (actions.ready) Press.Yes else Press.Not()
    val note = actions.note?.takeIf { actions.editing == action }
    if (note == null) {
        Row(title, explanation, Start.ASign(sign, Tone.Ink), onTap = { on.does(OnQuestion.Again(on.page.number, action, false)) }, press = press)
    } else Column(Modifier.padding(top = 12.dp, bottom = 8.dp)) {
        AgainNote(on, note)
        Column(Modifier.padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Paragraph(explanation, Letters.Small, Tone.Soft)
            FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                SmallButton(say(R.string.cancel), { on.does(OnQuestion.CancelAgain(on.page.number)) }, if (note.locked) Press.Not() else Press.Yes)
                SmallButton(title, { on.does(OnQuestion.Again(on.page.number, action, true)) }, if (actions.noteFits) press else Press.Not(), ButtonLook.Dark)
            }
        }
    }
}

@Composable
private fun AgainNote(on: OnQuestionPage, note: TextField) {
    val hint = say(R.string.again_note)
    Editor(
        hint, note.shown(on.opening), { text, number -> on.does(OnQuestion.Typed(Field.AgainNote, number, text)) },
        hint = hint, isLong = true, press = if (note.locked) Press.Not() else Press.Yes, isLabelSeen = false,
    )
}

/** The previous outcome belongs above the answers of the new opening, not among those answers. */
internal fun PageScope.previousOutcome(page: Page) {
    val previous = page.previous ?: return
    item("previous outcome") {
        Column(
            Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth()
                .background(colors.chosen, RoundedCornerShape(16.dp)).padding(horizontal = 14.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            val who = AgainWords.by(previous, page.who)?.let { say(it) }
            val at = timed { now -> AgainWords.age(previous, now) }
            val header = listOfNotNull(who, at)
            if (header.isNotEmpty()) androidx.compose.foundation.layout.Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                SignOf(Sign.Undo, size = 17.dp, tone = Tone.Soft)
                Paragraph(dotted(header), Letters.Small, Tone.Soft)
            }
            previous.note?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it), Letters.Small, Tone.Ink) }
            AgainWords.earlier(previous.outcome)?.let { Paragraph(say(it), Letters.Small, Tone.Soft) }
            val answer = when (val outcome = previous.outcome) {
                is EarlierOutcome.Answered -> outcome.answer
                is EarlierOutcome.Defaulted -> outcome.answer
                EarlierOutcome.Dismissed, EarlierOutcome.Unknown -> null
            }
            when (answer) {
                is RecordedWhole.Words -> Paragraph(own(answer.text), Letters.Body, Tone.Ink)
                is RecordedWhole.Rounds -> for (round in answer.rounds) for (item in round.items) Recorded(item)
                null -> Unit
            }
        }
    }
}
