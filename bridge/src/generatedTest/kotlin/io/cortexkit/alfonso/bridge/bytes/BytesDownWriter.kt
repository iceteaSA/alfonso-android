// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.AlertSays
import io.cortexkit.alfonso.bridge.ApprovalCard
import io.cortexkit.alfonso.bridge.ApprovalCardLine
import io.cortexkit.alfonso.bridge.ApprovalSentenceSlot
import io.cortexkit.alfonso.bridge.CanAdd
import io.cortexkit.alfonso.bridge.CardCell
import io.cortexkit.alfonso.bridge.CardRow
import io.cortexkit.alfonso.bridge.CardWording
import io.cortexkit.alfonso.bridge.Does
import io.cortexkit.alfonso.bridge.Down
import io.cortexkit.alfonso.bridge.LastKind
import io.cortexkit.alfonso.bridge.LineColors
import io.cortexkit.alfonso.bridge.OfFeature
import io.cortexkit.alfonso.bridge.WaitingOn
import io.cortexkit.alfonso.bridge.flat.AlertSays as FlatAlertSays
import io.cortexkit.alfonso.bridge.flat.ApprovalCard as FlatApprovalCard
import io.cortexkit.alfonso.bridge.flat.ApprovalCardLine as FlatApprovalCardLine
import io.cortexkit.alfonso.bridge.flat.ApprovalSentenceSlot as FlatApprovalSentenceSlot
import io.cortexkit.alfonso.bridge.flat.CanAdd as FlatCanAdd
import io.cortexkit.alfonso.bridge.flat.CanAddVariant as FlatCanAddVariant
import io.cortexkit.alfonso.bridge.flat.CardCell as FlatCardCell
import io.cortexkit.alfonso.bridge.flat.CardRow as FlatCardRow
import io.cortexkit.alfonso.bridge.flat.CardWording as FlatCardWording
import io.cortexkit.alfonso.bridge.flat.CardWordingVariant as FlatCardWordingVariant
import io.cortexkit.alfonso.bridge.flat.Does as FlatDoes
import io.cortexkit.alfonso.bridge.flat.DoesVariant as FlatDoesVariant
import io.cortexkit.alfonso.bridge.flat.Down as FlatDown
import io.cortexkit.alfonso.bridge.flat.LastKind as FlatLastKind
import io.cortexkit.alfonso.bridge.flat.LastKindVariant as FlatLastKindVariant
import io.cortexkit.alfonso.bridge.flat.LineColors as FlatLineColors
import io.cortexkit.alfonso.bridge.flat.OfFeature as FlatOfFeature
import io.cortexkit.alfonso.bridge.flat.OfFeatureVariant as FlatOfFeatureVariant
import io.cortexkit.alfonso.bridge.flat.WaitingOn as FlatWaitingOn
import io.cortexkit.alfonso.bridge.flat.WaitingOnVariant as FlatWaitingOnVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class BytesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun down(from: Down): Int {
        val next = all.core.next(from.next)
        val feature = from.feature?.let { ofFeature(it) } ?: 0
        FlatDown.startDown(to)
        FlatDown.addNext(to, next)
        FlatDown.addAhead(to, from.ahead)
        FlatDown.addFeature(to, feature)
        return FlatDown.endDown(to)
    }

    fun approvalCard(from: ApprovalCard): Int {
        val language = text(from.language)
        val lines = places(from.lines) { approvalCardLine(it) }
        FlatApprovalCard.startApprovalCard(to)
        FlatApprovalCard.addLanguage(to, language)
        FlatApprovalCard.addLines(to, lines)
        return FlatApprovalCard.endApprovalCard(to)
    }

    fun approvalCardLine(from: ApprovalCardLine): Int {
        val path = text(from.path)
        val wording = cardWording(from.wording)
        FlatApprovalCardLine.startApprovalCardLine(to)
        FlatApprovalCardLine.addPath(to, path)
        FlatApprovalCardLine.addWording(to, wording)
        return FlatApprovalCardLine.endApprovalCardLine(to)
    }

    fun cardWording(from: CardWording): Int = when (from) {
        is CardWording.Ours -> {
            val paragraphs = places(from.paragraphs) { all.causes.inCausesParagraph(it) }
            FlatCardWording.startCardWording(to)
            FlatCardWording.addVariant(to, FlatCardWordingVariant.Ours)
            FlatCardWording.addParagraphs(to, paragraphs)
            FlatCardWording.endCardWording(to)
        }
        CardWording.AsWritten -> {
            FlatCardWording.startCardWording(to)
            FlatCardWording.addVariant(to, FlatCardWordingVariant.AsWritten)
            FlatCardWording.endCardWording(to)
        }
    }

    fun canAdd(from: CanAdd): Int = when (from) {
        is CanAdd.More -> {
            FlatCanAdd.startCanAdd(to)
            FlatCanAdd.addVariant(to, FlatCanAddVariant.More)
            FlatCanAdd.addCount(to, from.count)
            FlatCanAdd.endCanAdd(to)
        }
        is CanAdd.No -> {
            val why = all.question.inQuestionNoPhoto(from.why)
            FlatCanAdd.startCanAdd(to)
            FlatCanAdd.addVariant(to, FlatCanAddVariant.No)
            FlatCanAdd.addWhy(to, why)
            FlatCanAdd.endCanAdd(to)
        }
    }

    fun approvalSentenceSlot(from: ApprovalSentenceSlot): Int {
        val sentence = from.sentence?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatApprovalSentenceSlot.startApprovalSentenceSlot(to)
        FlatApprovalSentenceSlot.addSentence(to, sentence)
        return FlatApprovalSentenceSlot.endApprovalSentenceSlot(to)
    }

    fun lineColors(from: LineColors): Int {
        val styles = places(from.styles) { all.words.inWordsStyled(it) }
        FlatLineColors.startLineColors(to)
        FlatLineColors.addStyles(to, styles)
        return FlatLineColors.endLineColors(to)
    }

    fun cardRow(from: CardRow): Int {
        val cells = places(from.cells) { cardCell(it) }
        FlatCardRow.startCardRow(to)
        FlatCardRow.addCells(to, cells)
        return FlatCardRow.endCardRow(to)
    }

    fun cardCell(from: CardCell): Int {
        val pieces = places(from.pieces) { all.display.inDisplayPiece(it) }
        FlatCardCell.startCardCell(to)
        FlatCardCell.addPieces(to, pieces)
        return FlatCardCell.endCardCell(to)
    }

    fun ofFeature(from: OfFeature): Int = when (from) {
        is OfFeature.Page -> {
            val page = all.features.inFeaturesPage(from.page)
            FlatOfFeature.startOfFeature(to)
            FlatOfFeature.addVariant(to, FlatOfFeatureVariant.Page)
            from.follows?.let { present { FlatOfFeature.addFollows(to, it) } }
            FlatOfFeature.addPage(to, page)
            FlatOfFeature.endOfFeature(to)
        }
        is OfFeature.Opens -> {
            val open = all.features.inFeaturesOpen(from.open)
            FlatOfFeature.startOfFeature(to)
            FlatOfFeature.addVariant(to, FlatOfFeatureVariant.Opens)
            FlatOfFeature.addOpen(to, open)
            FlatOfFeature.endOfFeature(to)
        }
    }

    fun waitingOn(from: WaitingOn): Int = when (from) {
        WaitingOn.NotPaired -> {
            FlatWaitingOn.startWaitingOn(to)
            FlatWaitingOn.addVariant(to, FlatWaitingOnVariant.NotPaired)
            FlatWaitingOn.endWaitingOn(to)
        }
        is WaitingOn.Computer -> {
            val at = all.secrets.inSecretsAt(from.at)
            FlatWaitingOn.startWaitingOn(to)
            FlatWaitingOn.addVariant(to, FlatWaitingOnVariant.Computer)
            FlatWaitingOn.addAt(to, at)
            FlatWaitingOn.endWaitingOn(to)
        }
    }

    fun lastKind(from: LastKind): Int = when (from) {
        LastKind.NoKind -> {
            FlatLastKind.startLastKind(to)
            FlatLastKind.addVariant(to, FlatLastKindVariant.NoKind)
            FlatLastKind.endLastKind(to)
        }
        is LastKind.Is -> {
            val kind = all.project.inProjectKind(from.kind)
            FlatLastKind.startLastKind(to)
            FlatLastKind.addVariant(to, FlatLastKindVariant.Is)
            FlatLastKind.addKind(to, kind)
            FlatLastKind.endLastKind(to)
        }
    }

    fun alertSays(from: AlertSays): Int {
        val does = does(from.does)
        val tells = from.tells?.let { all.alerts.inAlertsTells(it) } ?: 0
        FlatAlertSays.startAlertSays(to)
        FlatAlertSays.addDoes(to, does)
        FlatAlertSays.addReceipt(to, from.receipt)
        FlatAlertSays.addTells(to, tells)
        return FlatAlertSays.endAlertSays(to)
    }

    fun does(from: Does): Int = when (from) {
        is Does.Show -> {
            val show = all.alerts.inAlertsShow(from.show)
            FlatDoes.startDoes(to)
            FlatDoes.addVariant(to, FlatDoesVariant.Show)
            FlatDoes.addShow(to, show)
            FlatDoes.endDoes(to)
        }
        is Does.Remove -> {
            val tag = text(from.tag)
            FlatDoes.startDoes(to)
            FlatDoes.addVariant(to, FlatDoesVariant.Remove)
            FlatDoes.addTag(to, tag)
            FlatDoes.endDoes(to)
        }
        Does.Nothing -> {
            FlatDoes.startDoes(to)
            FlatDoes.addVariant(to, FlatDoesVariant.Nothing)
            FlatDoes.endDoes(to)
        }
    }
}
