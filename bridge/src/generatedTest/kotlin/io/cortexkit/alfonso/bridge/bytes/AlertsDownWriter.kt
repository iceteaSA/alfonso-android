// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.alerts.AlertText as AlertTextOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Asker as AskerOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Fixed as FixedOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Gone as GoneOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Show as ShowOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Target as TargetOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Tells as TellsOfAlerts
import io.cortexkit.alfonso.bridge.flat.InAlertsAlertText as FlatInAlertsAlertText
import io.cortexkit.alfonso.bridge.flat.InAlertsAlertTextVariant as FlatInAlertsAlertTextVariant
import io.cortexkit.alfonso.bridge.flat.InAlertsAsker as FlatInAlertsAsker
import io.cortexkit.alfonso.bridge.flat.InAlertsAskerVariant as FlatInAlertsAskerVariant
import io.cortexkit.alfonso.bridge.flat.InAlertsFixed as FlatInAlertsFixed
import io.cortexkit.alfonso.bridge.flat.InAlertsFixedVariant as FlatInAlertsFixedVariant
import io.cortexkit.alfonso.bridge.flat.InAlertsGone as FlatInAlertsGone
import io.cortexkit.alfonso.bridge.flat.InAlertsShow as FlatInAlertsShow
import io.cortexkit.alfonso.bridge.flat.InAlertsTarget as FlatInAlertsTarget
import io.cortexkit.alfonso.bridge.flat.InAlertsTargetVariant as FlatInAlertsTargetVariant
import io.cortexkit.alfonso.bridge.flat.InAlertsTells as FlatInAlertsTells
import io.cortexkit.alfonso.bridge.flat.InAlertsTellsVariant as FlatInAlertsTellsVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class AlertsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inAlertsGone(from: GoneOfAlerts): Int {
        val tag = text(from.tag)
        val ticket = text(from.ticket.text)
        FlatInAlertsGone.startInAlertsGone(to)
        FlatInAlertsGone.addTag(to, tag)
        FlatInAlertsGone.addTicket(to, ticket)
        return FlatInAlertsGone.endInAlertsGone(to)
    }

    fun inAlertsShow(from: ShowOfAlerts): Int {
        val tag = text(from.tag)
        val title = inAlertsAlertText(from.title)
        val text = inAlertsAlertText(from.text)
        val publicText = inAlertsAlertText(from.publicText)
        val face = from.face?.let { text(it) } ?: 0
        val ticket = from.ticket?.let { text(it.text) } ?: 0
        val target = from.target?.let { inAlertsTarget(it) } ?: 0
        FlatInAlertsShow.startInAlertsShow(to)
        FlatInAlertsShow.addTag(to, tag)
        FlatInAlertsShow.addGroup(to, from.group.ordinal)
        FlatInAlertsShow.addTitle(to, title)
        FlatInAlertsShow.addText(to, text)
        FlatInAlertsShow.addPublicText(to, publicText)
        FlatInAlertsShow.addFace(to, face)
        FlatInAlertsShow.addTicket(to, ticket)
        FlatInAlertsShow.addTarget(to, target)
        from.timeout?.let { present { FlatInAlertsShow.addTimeout(to, it) } }
        FlatInAlertsShow.addQuiet(to, from.quiet)
        return FlatInAlertsShow.endInAlertsShow(to)
    }

    fun inAlertsAlertText(from: AlertTextOfAlerts): Int = when (from) {
        is AlertTextOfAlerts.Fixed -> {
            val fixed = inAlertsFixed(from.fixed)
            FlatInAlertsAlertText.startInAlertsAlertText(to)
            FlatInAlertsAlertText.addVariant(to, FlatInAlertsAlertTextVariant.Fixed)
            FlatInAlertsAlertText.addFixed(to, fixed)
            FlatInAlertsAlertText.endInAlertsAlertText(to)
        }
        is AlertTextOfAlerts.Written -> {
            val text = text(from.text)
            FlatInAlertsAlertText.startInAlertsAlertText(to)
            FlatInAlertsAlertText.addVariant(to, FlatInAlertsAlertTextVariant.Written)
            FlatInAlertsAlertText.addText(to, text)
            FlatInAlertsAlertText.endInAlertsAlertText(to)
        }
        is AlertTextOfAlerts.Read -> {
            val readText = all.causes.inCausesNoticeText(from.text)
            val writtenTitle = text(from.writtenTitle)
            val writtenBody = from.writtenBody?.let { text(it) } ?: 0
            FlatInAlertsAlertText.startInAlertsAlertText(to)
            FlatInAlertsAlertText.addVariant(to, FlatInAlertsAlertTextVariant.Read)
            FlatInAlertsAlertText.addReadText(to, readText)
            FlatInAlertsAlertText.addWrittenTitle(to, writtenTitle)
            FlatInAlertsAlertText.addWrittenBody(to, writtenBody)
            FlatInAlertsAlertText.endInAlertsAlertText(to)
        }
    }

    fun inAlertsFixed(from: FixedOfAlerts): Int = when (from) {
        FixedOfAlerts.App -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.App)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.Security -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Security)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.ComputerAdded -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.ComputerAdded)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.Decision -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Decision)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.Update -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Update)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.Mention -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Mention)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.Notice -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Notice)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.Notices -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Notices)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.Confirmation -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Confirmation)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.Something -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Something)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        is FixedOfAlerts.InRoom -> {
            val name = text(from.name)
            val room = text(from.room)
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.InRoom)
            FlatInAlertsFixed.addName(to, name)
            FlatInAlertsFixed.addRoom(to, room)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        is FixedOfAlerts.AForm -> {
            val title = text(from.title)
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.AForm)
            FlatInAlertsFixed.addTitle(to, title)
            FlatInAlertsFixed.addQuestions(to, from.questions)
            FlatInAlertsFixed.addIsLater(to, from.isLater)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        is FixedOfAlerts.OnQuestion -> {
            val question = text(from.question)
            val excerpt = text(from.excerpt)
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.OnQuestion)
            FlatInAlertsFixed.addQuestion(to, question)
            FlatInAlertsFixed.addExcerpt(to, excerpt)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        is FixedOfAlerts.Repository -> {
            val repositoryName = from.name?.let { text(it) } ?: 0
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Repository)
            FlatInAlertsFixed.addRepositoryName(to, repositoryName)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        FixedOfAlerts.Settings -> {
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Settings)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        is FixedOfAlerts.EscapeBy -> {
            val asker = inAlertsAsker(from.asker)
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.EscapeBy)
            FlatInAlertsFixed.addAsker(to, asker)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        is FixedOfAlerts.Approve -> {
            val subject = from.subject?.let { text(it) } ?: 0
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Approve)
            FlatInAlertsFixed.addKind(to, from.kind.ordinal)
            FlatInAlertsFixed.addSubject(to, subject)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        is FixedOfAlerts.Replied -> {
            val file = text(from.file)
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.Replied)
            FlatInAlertsFixed.addFile(to, file)
            FlatInAlertsFixed.addNotes(to, from.notes)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        is FixedOfAlerts.NoticesFrom -> {
            val names = places(from.names) { text(it) }
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.NoticesFrom)
            FlatInAlertsFixed.addCount(to, from.count)
            FlatInAlertsFixed.addNames(to, names)
            FlatInAlertsFixed.addHasMore(to, from.hasMore)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
        is FixedOfAlerts.UnsentTo -> {
            val unsentToName = from.name?.let { text(it) } ?: 0
            FlatInAlertsFixed.startInAlertsFixed(to)
            FlatInAlertsFixed.addVariant(to, FlatInAlertsFixedVariant.UnsentTo)
            FlatInAlertsFixed.addUnsentToName(to, unsentToName)
            FlatInAlertsFixed.endInAlertsFixed(to)
        }
    }

    fun inAlertsAsker(from: AskerOfAlerts): Int = when (from) {
        is AskerOfAlerts.Worker -> {
            val of = from.of?.let { text(it) } ?: 0
            FlatInAlertsAsker.startInAlertsAsker(to)
            FlatInAlertsAsker.addVariant(to, FlatInAlertsAskerVariant.Worker)
            FlatInAlertsAsker.addOf(to, of)
            FlatInAlertsAsker.endInAlertsAsker(to)
        }
        is AskerOfAlerts.Fonso -> {
            val name = from.name?.let { text(it) } ?: 0
            FlatInAlertsAsker.startInAlertsAsker(to)
            FlatInAlertsAsker.addVariant(to, FlatInAlertsAskerVariant.Fonso)
            FlatInAlertsAsker.addName(to, name)
            FlatInAlertsAsker.endInAlertsAsker(to)
        }
    }

    fun inAlertsTarget(from: TargetOfAlerts): Int = when (from) {
        is TargetOfAlerts.Question -> {
            val computer = text(from.computer.text)
            val id = text(from.id.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Question)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addId(to, id)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Approval -> {
            val computer = text(from.computer.text)
            val id = text(from.id.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Approval)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addId(to, id)
            FlatInAlertsTarget.addRound(to, from.round)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Review -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Review)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addId(to, id)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Room -> {
            val computer = text(from.computer.text)
            val id = text(from.id.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Room)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addId(to, id)
            FlatInAlertsTarget.addPost(to, from.post)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Message -> {
            val computer = text(from.computer.text)
            val fonso = text(from.fonso.text)
            val chat = text(from.chat)
            val call = text(from.call)
            val runner = text(from.runner)
            val harness = text(from.harness)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Message)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addFonso(to, fonso)
            FlatInAlertsTarget.addChat(to, chat)
            FlatInAlertsTarget.addCall(to, call)
            FlatInAlertsTarget.addEventAtMs(to, from.eventAtMs)
            FlatInAlertsTarget.addRunner(to, runner)
            FlatInAlertsTarget.addHarness(to, harness)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Chat -> {
            val fonso = text(from.fonso.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Chat)
            FlatInAlertsTarget.addFonso(to, fonso)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Confirmation -> {
            val computer = text(from.computer.text)
            val reference = text(from.reference)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Confirmation)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addReference(to, reference)
            FlatInAlertsTarget.addExpiresAt(to, from.expiresAt)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Notice -> {
            val computer = text(from.computer.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Notice)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addNoticeId(to, from.id)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        TargetOfAlerts.Notices -> {
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Notices)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        TargetOfAlerts.Bell -> {
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Bell)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        TargetOfAlerts.Account -> {
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Account)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        TargetOfAlerts.Additions -> {
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Additions)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
    }

    fun inAlertsTells(from: TellsOfAlerts): Int = when (from) {
        TellsOfAlerts.Account -> {
            FlatInAlertsTells.startInAlertsTells(to)
            FlatInAlertsTells.addVariant(to, FlatInAlertsTellsVariant.Account)
            FlatInAlertsTells.endInAlertsTells(to)
        }
        is TellsOfAlerts.Review -> {
            val review = text(from.review)
            FlatInAlertsTells.startInAlertsTells(to)
            FlatInAlertsTells.addVariant(to, FlatInAlertsTellsVariant.Review)
            FlatInAlertsTells.addReview(to, review)
            FlatInAlertsTells.endInAlertsTells(to)
        }
        TellsOfAlerts.Additions -> {
            FlatInAlertsTells.startInAlertsTells(to)
            FlatInAlertsTells.addVariant(to, FlatInAlertsTellsVariant.Additions)
            FlatInAlertsTells.endInAlertsTells(to)
        }
    }
}
