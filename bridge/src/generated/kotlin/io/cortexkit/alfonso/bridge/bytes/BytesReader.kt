// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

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
import io.cortexkit.alfonso.bridge.flat.InAlertsShow as FlatInAlertsShow
import io.cortexkit.alfonso.bridge.flat.InAlertsTells as FlatInAlertsTells
import io.cortexkit.alfonso.bridge.flat.InCausesParagraph as FlatInCausesParagraph
import io.cortexkit.alfonso.bridge.flat.InDisplayPiece as FlatInDisplayPiece
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpen as FlatInFeaturesOpen
import io.cortexkit.alfonso.bridge.flat.InFeaturesPage as FlatInFeaturesPage
import io.cortexkit.alfonso.bridge.flat.InProjectKind as FlatInProjectKind
import io.cortexkit.alfonso.bridge.flat.InQuestionNoPhoto as FlatInQuestionNoPhoto
import io.cortexkit.alfonso.bridge.flat.InSecretsAt as FlatInSecretsAt
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.InWordsStyled as FlatInWordsStyled
import io.cortexkit.alfonso.bridge.flat.LastKind as FlatLastKind
import io.cortexkit.alfonso.bridge.flat.LastKindVariant as FlatLastKindVariant
import io.cortexkit.alfonso.bridge.flat.LineColors as FlatLineColors
import io.cortexkit.alfonso.bridge.flat.Next as FlatNext
import io.cortexkit.alfonso.bridge.flat.OfFeature as FlatOfFeature
import io.cortexkit.alfonso.bridge.flat.OfFeatureVariant as FlatOfFeatureVariant
import io.cortexkit.alfonso.bridge.flat.WaitingOn as FlatWaitingOn
import io.cortexkit.alfonso.bridge.flat.WaitingOnVariant as FlatWaitingOnVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class BytesReader(private val all: DownReader) {
    private val alertSaysDoes = FlatDoes()
    private val alertSaysTells = FlatInAlertsTells()
    private val approvalCardLineWording = FlatCardWording()
    private val approvalCardLines = FlatApprovalCardLine()
    private val approvalSentenceSlotSentence = FlatInSentencesSentence()
    private val canAddNoWhy = FlatInQuestionNoPhoto()
    private val cardCellPieces = FlatInDisplayPiece()
    private val cardRowCells = FlatCardCell()
    private val cardWordingOursParagraphs = FlatInCausesParagraph()
    private val doesShowShow = FlatInAlertsShow()
    private val downFeature = FlatOfFeature()
    private val downNext = FlatNext()
    private val lastKindIsKind = FlatInProjectKind()
    private val lineColorsStyles = FlatInWordsStyled()
    private val ofFeatureOpensOpen = FlatInFeaturesOpen()
    private val ofFeaturePagePage = FlatInFeaturesPage()
    private val waitingOnComputerAt = FlatInSecretsAt()

    fun down(from: FlatDown, last: Down? = null): Down = Down(
        next = all.core.next(from.next(downNext)),
        ahead = from.ahead(),
        feature = from.feature(downFeature)?.let { ofFeature(it, last?.feature) },
    )

    fun approvalCard(from: FlatApprovalCard): ApprovalCard = ApprovalCard(
        language = from.language(),
        lines = list(from.linesLength()) { approvalCardLine(from.lines(approvalCardLines, it)) },
    )

    fun approvalCardLine(from: FlatApprovalCardLine): ApprovalCardLine = ApprovalCardLine(
        path = from.path(),
        wording = cardWording(from.wording(approvalCardLineWording)),
    )

    fun cardWording(from: FlatCardWording): CardWording = when (val variant = from.variant()) {
        FlatCardWordingVariant.Ours -> CardWording.Ours(
            paragraphs = list(from.paragraphsLength()) { all.causes.inCausesParagraph(from.paragraphs(cardWordingOursParagraphs, it)) },
        )
        FlatCardWordingVariant.AsWritten -> CardWording.AsWritten
        else -> throw BadBytes("CardWording $variant")
    }

    fun canAdd(from: FlatCanAdd): CanAdd = when (val variant = from.variant()) {
        FlatCanAddVariant.More -> CanAdd.More(count = from.count())
        FlatCanAddVariant.No -> CanAdd.No(why = all.question.inQuestionNoPhoto(from.why(canAddNoWhy)))
        else -> throw BadBytes("CanAdd $variant")
    }

    fun approvalSentenceSlot(from: FlatApprovalSentenceSlot): ApprovalSentenceSlot = ApprovalSentenceSlot(
        sentence = from.sentence(approvalSentenceSlotSentence)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun lineColors(from: FlatLineColors): LineColors = LineColors(
        styles = list(from.stylesLength()) { all.words.inWordsStyled(from.styles(lineColorsStyles, it)) },
    )

    fun cardRow(from: FlatCardRow): CardRow = CardRow(
        cells = list(from.cellsLength()) { cardCell(from.cells(cardRowCells, it)) },
    )

    fun cardCell(from: FlatCardCell): CardCell = CardCell(
        pieces = list(from.piecesLength()) { all.display.inDisplayPiece(from.pieces(cardCellPieces, it)) },
    )

    fun ofFeature(from: FlatOfFeature, last: OfFeature? = null): OfFeature = when (val variant = from.variant()) {
        FlatOfFeatureVariant.Page -> OfFeature.Page(
            follows = if (from.hasFollows()) from.follows() else null,
            page = all.features.inFeaturesPage(from.page(ofFeaturePagePage), (last as? OfFeature.Page)?.page),
        )
        FlatOfFeatureVariant.Opens -> OfFeature.Opens(open = all.features.inFeaturesOpen(from.open(ofFeatureOpensOpen)))
        else -> throw BadBytes("OfFeature $variant")
    }

    fun waitingOn(from: FlatWaitingOn): WaitingOn = when (val variant = from.variant()) {
        FlatWaitingOnVariant.NotPaired -> WaitingOn.NotPaired
        FlatWaitingOnVariant.Computer -> WaitingOn.Computer(at = all.secrets.inSecretsAt(from.at(waitingOnComputerAt)))
        else -> throw BadBytes("WaitingOn $variant")
    }

    fun lastKind(from: FlatLastKind): LastKind = when (val variant = from.variant()) {
        FlatLastKindVariant.NoKind -> LastKind.NoKind
        FlatLastKindVariant.Is -> LastKind.Is(kind = all.project.inProjectKind(from.kind(lastKindIsKind)))
        else -> throw BadBytes("LastKind $variant")
    }

    fun alertSays(from: FlatAlertSays): AlertSays = AlertSays(
        does = does(from.does(alertSaysDoes)),
        receipt = from.receipt(),
        tells = from.tells(alertSaysTells)?.let { all.alerts.inAlertsTells(it) },
    )

    fun does(from: FlatDoes): Does = when (val variant = from.variant()) {
        FlatDoesVariant.Show -> Does.Show(show = all.alerts.inAlertsShow(from.show(doesShowShow)))
        FlatDoesVariant.Remove -> Does.Remove(tag = from.tag())
        FlatDoesVariant.Nothing -> Does.Nothing
        else -> throw BadBytes("Does $variant")
    }
}
