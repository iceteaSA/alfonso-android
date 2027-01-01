// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.alerts.AlertText as AlertTextOfAlerts
import io.cortexkit.alfonso.bridge.alerts.ApprovalKind as ApprovalKindOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Asker as AskerOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Fixed as FixedOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Gone as GoneOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Group as GroupOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Show as ShowOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Target as TargetOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Tells as TellsOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Ticket as TicketOfAlerts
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
import io.cortexkit.alfonso.bridge.flat.InCausesNoticeText as FlatInCausesNoticeText

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class AlertsReader(private val all: DownReader) {
    private val inAlertsAlertTextFixedFixed = FlatInAlertsFixed()
    private val inAlertsAlertTextReadReadText = FlatInCausesNoticeText()
    private val inAlertsFixedEscapeByAsker = FlatInAlertsAsker()
    private val inAlertsShowPublicText = FlatInAlertsAlertText()
    private val inAlertsShowTarget = FlatInAlertsTarget()
    private val inAlertsShowText = FlatInAlertsAlertText()
    private val inAlertsShowTitle = FlatInAlertsAlertText()

    fun inAlertsGone(from: FlatInAlertsGone): GoneOfAlerts = GoneOfAlerts(
        tag = from.tag(),
        ticket = TicketOfAlerts(from.ticket()),
    )

    fun inAlertsShow(from: FlatInAlertsShow): ShowOfAlerts = ShowOfAlerts(
        tag = from.tag(),
        group = inAlertsGroup(from.group()),
        title = inAlertsAlertText(from.title(inAlertsShowTitle)),
        text = inAlertsAlertText(from.text(inAlertsShowText)),
        publicText = inAlertsAlertText(from.publicText(inAlertsShowPublicText)),
        face = from.face(),
        ticket = from.ticket()?.let { TicketOfAlerts(it) },
        target = from.target(inAlertsShowTarget)?.let { inAlertsTarget(it) },
        timeout = if (from.hasTimeout()) from.timeout() else null,
        quiet = from.quiet(),
    )

    fun inAlertsGroup(number: Int): GroupOfAlerts = GroupOfAlerts.entries[number]

    fun inAlertsAlertText(from: FlatInAlertsAlertText): AlertTextOfAlerts = when (val variant = from.variant()) {
        FlatInAlertsAlertTextVariant.Fixed -> AlertTextOfAlerts.Fixed(fixed = inAlertsFixed(from.fixed(inAlertsAlertTextFixedFixed)))
        FlatInAlertsAlertTextVariant.Written -> AlertTextOfAlerts.Written(text = from.text())
        FlatInAlertsAlertTextVariant.Read -> AlertTextOfAlerts.Read(
            text = all.causes.inCausesNoticeText(from.readText(inAlertsAlertTextReadReadText)),
            writtenTitle = from.writtenTitle(),
            writtenBody = from.writtenBody(),
        )
        else -> throw BadBytes("AlertTextOfAlerts $variant")
    }

    fun inAlertsFixed(from: FlatInAlertsFixed): FixedOfAlerts = when (val variant = from.variant()) {
        FlatInAlertsFixedVariant.App -> FixedOfAlerts.App
        FlatInAlertsFixedVariant.Security -> FixedOfAlerts.Security
        FlatInAlertsFixedVariant.ComputerAdded -> FixedOfAlerts.ComputerAdded
        FlatInAlertsFixedVariant.Decision -> FixedOfAlerts.Decision
        FlatInAlertsFixedVariant.Update -> FixedOfAlerts.Update
        FlatInAlertsFixedVariant.Mention -> FixedOfAlerts.Mention
        FlatInAlertsFixedVariant.Notice -> FixedOfAlerts.Notice
        FlatInAlertsFixedVariant.Notices -> FixedOfAlerts.Notices
        FlatInAlertsFixedVariant.Confirmation -> FixedOfAlerts.Confirmation
        FlatInAlertsFixedVariant.Something -> FixedOfAlerts.Something
        FlatInAlertsFixedVariant.InRoom -> FixedOfAlerts.InRoom(name = from.name(), room = from.room())
        FlatInAlertsFixedVariant.AForm -> FixedOfAlerts.AForm(
            title = from.title(),
            questions = from.questions(),
            isLater = from.isLater(),
        )
        FlatInAlertsFixedVariant.OnQuestion -> FixedOfAlerts.OnQuestion(question = from.question(), excerpt = from.excerpt())
        FlatInAlertsFixedVariant.Repository -> FixedOfAlerts.Repository(name = from.repositoryName())
        FlatInAlertsFixedVariant.Settings -> FixedOfAlerts.Settings
        FlatInAlertsFixedVariant.EscapeBy -> FixedOfAlerts.EscapeBy(asker = inAlertsAsker(from.asker(inAlertsFixedEscapeByAsker)))
        FlatInAlertsFixedVariant.Approve -> FixedOfAlerts.Approve(kind = inAlertsApprovalKind(from.kind()), subject = from.subject())
        FlatInAlertsFixedVariant.Replied -> FixedOfAlerts.Replied(file = from.file(), notes = from.notes())
        FlatInAlertsFixedVariant.NoticesFrom -> FixedOfAlerts.NoticesFrom(
            count = from.count(),
            names = list(from.namesLength()) { from.names(it) },
            hasMore = from.hasMore(),
        )
        FlatInAlertsFixedVariant.UnsentTo -> FixedOfAlerts.UnsentTo(name = from.unsentToName())
        else -> throw BadBytes("FixedOfAlerts $variant")
    }

    fun inAlertsAsker(from: FlatInAlertsAsker): AskerOfAlerts = when (val variant = from.variant()) {
        FlatInAlertsAskerVariant.Worker -> AskerOfAlerts.Worker(of = from.of())
        FlatInAlertsAskerVariant.Fonso -> AskerOfAlerts.Fonso(name = from.name())
        else -> throw BadBytes("AskerOfAlerts $variant")
    }

    fun inAlertsApprovalKind(number: Int): ApprovalKindOfAlerts = ApprovalKindOfAlerts.entries[number]

    fun inAlertsTarget(from: FlatInAlertsTarget): TargetOfAlerts = when (val variant = from.variant()) {
        FlatInAlertsTargetVariant.Question -> TargetOfAlerts.Question(computer = ComputerKey(from.computer()), id = QuestionId(from.id()))
        FlatInAlertsTargetVariant.Approval -> TargetOfAlerts.Approval(
            computer = ComputerKey(from.computer()),
            id = ApprovalId(from.id()),
            round = from.round(),
        )
        FlatInAlertsTargetVariant.Review -> TargetOfAlerts.Review(computer = ComputerKey(from.computer()), id = from.id())
        FlatInAlertsTargetVariant.Room -> TargetOfAlerts.Room(
            computer = ComputerKey(from.computer()),
            id = RoomId(from.id()),
            post = from.post(),
        )
        FlatInAlertsTargetVariant.Message -> TargetOfAlerts.Message(
            computer = ComputerKey(from.computer()),
            fonso = FonsoId(from.fonso()),
            chat = from.chat(),
            call = from.call(),
            eventAtMs = from.eventAtMs(),
            runner = from.runner(),
            harness = from.harness(),
        )
        FlatInAlertsTargetVariant.Chat -> TargetOfAlerts.Chat(fonso = FonsoId(from.fonso()))
        FlatInAlertsTargetVariant.Confirmation -> TargetOfAlerts.Confirmation(
            computer = ComputerKey(from.computer()),
            reference = from.reference(),
            expiresAt = from.expiresAt(),
        )
        FlatInAlertsTargetVariant.Notice -> TargetOfAlerts.Notice(computer = ComputerKey(from.computer()), id = from.noticeId())
        FlatInAlertsTargetVariant.Notices -> TargetOfAlerts.Notices
        FlatInAlertsTargetVariant.Bell -> TargetOfAlerts.Bell
        FlatInAlertsTargetVariant.Account -> TargetOfAlerts.Account
        FlatInAlertsTargetVariant.Additions -> TargetOfAlerts.Additions
        else -> throw BadBytes("TargetOfAlerts $variant")
    }

    fun inAlertsTells(from: FlatInAlertsTells): TellsOfAlerts = when (val variant = from.variant()) {
        FlatInAlertsTellsVariant.Account -> TellsOfAlerts.Account
        FlatInAlertsTellsVariant.Review -> TellsOfAlerts.Review(review = from.review())
        FlatInAlertsTellsVariant.Additions -> TellsOfAlerts.Additions
        else -> throw BadBytes("TellsOfAlerts $variant")
    }
}
