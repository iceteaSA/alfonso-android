package io.cortexkit.alfonso.asks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.hiring.CannotHire
import io.cortexkit.alfonso.bridge.hiring.Ended
import io.cortexkit.alfonso.bridge.hiring.PersonaShown
import io.cortexkit.alfonso.bridge.hiring.Proposed
import io.cortexkit.alfonso.bridge.hiring.ToHire
import io.cortexkit.alfonso.bridge.hiring.ToRetire
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.Problem
import io.cortexkit.alfonso.bridge.question.QuestionText
import io.cortexkit.alfonso.bridge.question.What
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.HoldButton
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.LineInCard
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Name
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.TwoButtons
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.fonso
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.QuestionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.computerName
import io.cortexkit.alfonso.written.WordsLook
import io.cortexkit.alfonso.ui.Field as FieldPart

/** A proposal to hire a Fonso or to retire one. It stands in the place of the question's own words, because a yes needs all of it in front of the person. */
internal fun PageScope.proposes(on: OnQuestionPage) {
    val page = on.page
    val proposal = page.proposal ?: return
    val head = page.who?.fonso?.name
    item("proposal") {
        Wash(null) {
            Paragraph(say(HiringWords.title(proposal.proposed, head)), Letters.Large)
            page.about?.let { Marks(page, it) }
        }
    }
    HiringWords.ended(proposal, page.computer)?.let { heading ->
        item("ended") {
            // TalkBack says it by itself, because it comes while the person waits for it.
            RowsCard { Row(say(heading.title), heading.text?.let { say(it) }, proposal.ended?.let(::signOf)) }
        }
    }
    when (val proposed = proposal.proposed) {
        is Proposed.Hire -> hire(on, proposed.toHire, head)
        is Proposed.Retire -> retire(proposed.toRetire)
    }
    proposal.reason?.takeIf { it.blocks.isNotEmpty() }?.let { reason ->
        // It's the same text as the reason of a question, so its long blocks open like those.
        // They aren't one thing for TalkBack with the words above them: a list or a table in them has pieces of its own.
        item("reason") {
            Card {
                Paragraph(say(HiringWords.reason(head)), Letters.Small)
                Spoken(reason, WordsLook.Body, on, QuestionText.Why)
            }
        }
    }
    val declined = (proposal.ended as? Ended.Declined)?.reply?.text?.takeIf { it.isNotBlank() }
    if (declined != null) item("reply") { Card { Fact(page.recipient?.let { say(HiringWords.reason(it.name)) } ?: say(R.string.own_words_reply)) { Paragraph(own(declined), Letters.Body) } } }
    page.about?.let { attachments(on, it, proposal.filesInCards()) }
    // Another Fonso says yes or no to one that went to it.
    if (page.answering is Answering.Proposal && page.recipient == null) decides(on, proposal.proposed, proposal.canDecline)
    comesOf(on, What.Answer)
}

private fun signOf(ended: Ended): Start = when (ended) {
    Ended.UnderWay -> Start.AWheel
    is Ended.Hired, Ended.Retired -> Start.ASign(Sign.Good, Tone.Moss)
    is Ended.Stopped, is Ended.HasReports, Ended.NotRetired -> Start.ASign(Sign.Warning, Tone.Brick)
    is Ended.Declined, Ended.WasMerged, Ended.Closed -> Start.ASign(Sign.Bad, Tone.Soft)
}

/** The files of a persona stand with the persona, so they don't stand among the attachments again. */
private fun io.cortexkit.alfonso.bridge.hiring.ProposalPage.filesInCards(): Set<Int> =
    (((proposed as? Proposed.Hire)?.toHire?.persona as? PersonaShown.Written)?.written?.files.orEmpty()).map { it.toInt() }.toSet()

// ---- The facts ----

/** What something is, in small letters, and below it what it says. TalkBack reads both together. */
@Composable
private fun Fact(name: Words, content: @Composable () -> Unit) = Column(Modifier.semantics(mergeDescendants = true) {}) {
    Paragraph(name, Letters.Small)
    content()
}

private fun PageScope.hire(on: OnQuestionPage, hire: ToHire, head: String?) {
    val page = on.page
    item("facts") {
        Card {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Fact(say(R.string.hire_name)) {
                    Paragraph(own(hire.name), Letters.Title)
                    HiringWords.knownAs(hire)?.let { Paragraph(say(it), Letters.Small) }
                }
                val place = HiringWords.place(hire)
                val reports = HiringWords.reportsTo(hire.reportsTo?.name)
                if (place != null || reports != null) Fact(say(R.string.hire_in)) {
                    if (place != null) Paragraph(say(place), Letters.Title)
                    if (reports != null) Paragraph(say(reports), Letters.Small)
                }
                page.computer?.let { Fact(say(R.string.hire_computer)) { Paragraph(say(computerName(it)), Letters.Title) } }
                hire.startsIn?.takeIf { it.isNotBlank() }?.let { Fact(say(R.string.hire_starts_in)) { Paragraph(exact(it), Letters.Body) } }
                hire.purpose?.text?.takeIf { it.isNotBlank() }?.let { Fact(say(R.string.hire_in_charge)) { Paragraph(own(it), Letters.Body) } }
            }
        }
    }
    item("persona") { Persona(on, hire, head) }
    val runner = HiringWords.runner(hire)
    val model = HiringWords.model(hire)
    if (runner != null || model != null) item("runs on") {
        Card {
            Fact(say(R.string.hire_runs_on)) {
                (runner ?: model)?.let { Paragraph(say(it), Letters.Title) }
                if (runner != null && model != null) Paragraph(say(model), Letters.Small)
            }
        }
    }
}

@Composable
private fun Persona(on: OnQuestionPage, hire: ToHire, head: String?) = Card {
    val persona = hire.persona
    val attachments = on.page.about?.attachments.orEmpty()
    val files = (persona as? PersonaShown.Written)?.written?.files.orEmpty().mapNotNull { attachments.getOrNull(it.toInt()) }
    if (persona != null) {
        Fact(say(R.string.hire_persona)) {
            val words = say(HiringWords.persona(persona, hire, head))
            when (persona) {
                is PersonaShown.Known -> Paragraph(words, Letters.Title)
                is PersonaShown.Written -> {
                    val written = persona.written
                    Paragraph(own(written.title), Letters.Title)
                    Paragraph(words, Letters.Small)
                    written.summary?.text?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it), tone = Tone.Ink) }
                    HiringWords.basedOn(written)?.let { Paragraph(say(it), Letters.Small) }
                    HiringWords.brings(written.parts)?.let { Paragraph(say(it), Letters.Small) }
                    for (part in written.parts) Paragraph(own(part.title), Letters.Small)
                }
            }
        }
        for (file in files) {
            val why = QuestionWords.cantOpen(file)
            LineInCard(say(QuestionWords.attachment(file)), signOf(file), if (why == null) ({ on.goes(ToQuestion.Opens(on.page.question, file)) }) else null, why?.let { say(it) })
            ReviewLine(file, on)
        }
        if (files.isEmpty()) Spacer(Modifier.height(12.dp))
    }
    Fact(say(R.string.hire_made_of)) {
        HiringWords.changed(hire)?.let { Paragraph(say(it), Letters.Title) }
        for (change in hire.changes) Paragraph(say(HiringWords.change(change)), Letters.Small)
        HiringWords.changes(hire)?.let { Paragraph(say(it), if (hire.hidden > 0) Letters.Small else Letters.Title, if (hire.hidden > 0) Tone.Amber else Tone.Ink) }
    }
}

private fun PageScope.retire(retire: ToRetire) = item("facts") {
    Card {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Fact(say(R.string.fonso)) {
                val fonso = retire.fonso
                if (fonso == null) Paragraph(own(retire.name), Letters.Title) else Name(fonso(fonso.name ?: retire.name, fonso.face), FaceSize.Small)
            }
            retire.atWork.purpose?.text?.takeIf { it.isNotBlank() }?.let { Fact(say(R.string.hire_in_charge)) { Paragraph(own(it), Letters.Body) } }
            val place = HiringWords.place(retire)
            val reports = HiringWords.reportsTo(retire.atWork.reportsTo)
            if (place != null || reports != null) Fact(say(R.string.hire_in)) {
                if (place != null) Paragraph(say(place), Letters.Title)
                if (reports != null) Paragraph(say(reports), Letters.Small)
            }
        }
    }
}

// ---- The answer ----

private fun PageScope.decides(on: OnQuestionPage, proposed: Proposed, canDecline: Boolean) {
    val page = on.page
    val yes = HiringWords.yes(proposed)
    val decline = @Composable { SmallNo(on) }
    when (proposed) {
        is Proposed.Hire -> {
            val cannot = HiringWords.cannot(proposed.toHire, page.computer)
            val can = proposed.toHire.canHire
            // A moment later there's a yes or a real reason. The button waits for that in its place and says so itself.
            val isReading = (can as? Allowed.No)?.why == CannotHire.StillReading
            if (cannot != null && !isReading) item("cannot") { Note(say(cannot)) }
            val canHire = can == Allowed.Yes || isReading
            item("yes") {
                Column {
                    if (canHire) MainButton(say(yes), { on.does(OnQuestion.Approve(page.number)) }, if (isReading && cannot != null) Press.Not(say(cannot)) else pressOf(What.Answer, page))
                    val change = @Composable { Button44(say(R.string.hire_change_first), { on.goes(ToQuestion.ChangeFirst(page.question)) }, if (page.sending == null) Press.Yes else pressOf(What.Answer, page)) }
                    if (canHire && canDecline) TwoButtons(change, decline)
                    else if (canHire) TwoButtons(change) {}
                    else if (canDecline) MainNo(on)
                }
            }
        }
        is Proposed.Retire -> {
            val retire = proposed.toRetire
            val isReading = !retire.canRetire && retire.isReading
            if (!isReading) item("cannot") { Note(say(HiringWords.retiring(retire))) }
            item("yes") {
                Column {
                    if (retire.canRetire || isReading) {
                        HoldButton(say(yes), { on.does(OnQuestion.Approve(page.number)) }, if (isReading) Press.Not(say(HiringWords.retiring(retire))) else pressOf(What.Answer, page))
                    }
                    if (canDecline) MainNo(on)
                }
            }
        }
    }
}

@Composable
private fun SmallNo(on: OnQuestionPage) = Button44(say(R.string.hire_decline), { on.opens(OnTop.No) }, if (on.page.sending == null) Press.Yes else Press.UnderWay)

@Composable
private fun MainNo(on: OnQuestionPage) = MainButton(say(R.string.hire_decline), { on.opens(OnTop.No) }, if (on.page.sending == null) Press.Yes else Press.UnderWay, ButtonLook.Plain)

/** The no to a proposal, with its reason. */
@Composable
internal fun NoSheet(page: Page, opening: Long, does: (OnQuestion) -> Unit, close: () -> Unit) {
    val answering = page.answering as? Answering.Proposal ?: return
    val tooLong = if (answering.replyIsTooLong) say(QuestionWords.problem(Problem.TooLong(answering.replyLimit), page.computer)) else null
    Sheet(
        close, say(R.string.act_decline),
        foot = {
            MainButton(say(R.string.act_decline), { does(OnQuestion.Decline(page.number)); close() }, if (tooLong != null) Press.Not(tooLong) else pressOf(What.Answer, page), ButtonLook.Danger)
            MainButton(say(R.string.hire_back), close, look = ButtonLook.Plain)
        },
    ) {
        FieldPart(say(HiringWords.tellWhy(page.who?.fonso?.name)), answering.reply.shown(opening), { text, number -> does(OnQuestion.Typed(Field.Reply, number, text)) }, wrong = tooLong, isLong = true)
    }
}
