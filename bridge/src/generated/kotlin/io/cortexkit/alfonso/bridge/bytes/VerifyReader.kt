// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InApprovalNotHere as FlatInApprovalNotHere
import io.cortexkit.alfonso.bridge.flat.InApprovalParagraph as FlatInApprovalParagraph
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHeading as FlatInApprovalwordsHeading
import io.cortexkit.alfonso.bridge.flat.InCardwordsParagraph as FlatInCardwordsParagraph
import io.cortexkit.alfonso.bridge.flat.InVerifyApprove as FlatInVerifyApprove
import io.cortexkit.alfonso.bridge.flat.InVerifyApproveVariant as FlatInVerifyApproveVariant
import io.cortexkit.alfonso.bridge.flat.InVerifyAsks as FlatInVerifyAsks
import io.cortexkit.alfonso.bridge.flat.InVerifyAsksVariant as FlatInVerifyAsksVariant
import io.cortexkit.alfonso.bridge.flat.InVerifyEntry as FlatInVerifyEntry
import io.cortexkit.alfonso.bridge.flat.InVerifyFailure as FlatInVerifyFailure
import io.cortexkit.alfonso.bridge.flat.InVerifyFailureVariant as FlatInVerifyFailureVariant
import io.cortexkit.alfonso.bridge.flat.InVerifyReview as FlatInVerifyReview
import io.cortexkit.alfonso.bridge.flat.InVerifySection as FlatInVerifySection
import io.cortexkit.alfonso.bridge.flat.InVerifySheet as FlatInVerifySheet
import io.cortexkit.alfonso.bridge.verify.Approve as ApproveOfVerify
import io.cortexkit.alfonso.bridge.verify.Asks as AsksOfVerify
import io.cortexkit.alfonso.bridge.verify.Back as BackOfVerify
import io.cortexkit.alfonso.bridge.verify.Close as CloseOfVerify
import io.cortexkit.alfonso.bridge.verify.Decline as DeclineOfVerify
import io.cortexkit.alfonso.bridge.verify.Entry as EntryOfVerify
import io.cortexkit.alfonso.bridge.verify.Failure as FailureOfVerify
import io.cortexkit.alfonso.bridge.verify.Review as ReviewOfVerify
import io.cortexkit.alfonso.bridge.verify.Said as SaidOfVerify
import io.cortexkit.alfonso.bridge.verify.Scope as ScopeOfVerify
import io.cortexkit.alfonso.bridge.verify.Section as SectionOfVerify
import io.cortexkit.alfonso.bridge.verify.Sheet as SheetOfVerify
import io.cortexkit.alfonso.bridge.verify.SheetId as SheetIdOfVerify
import io.cortexkit.alfonso.bridge.verify.Stage as StageOfVerify

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class VerifyReader(private val all: DownReader) {
    private val inVerifyApproveNotHereWhy = FlatInApprovalNotHere()
    private val inVerifyAsksReviewReview = FlatInVerifyReview()
    private val inVerifyAsksTextList = FlatInApprovalParagraph()
    private val inVerifyAsksWordsWordsList = FlatInCardwordsParagraph()
    private val inVerifyReviewSections = FlatInVerifySection()
    private val inVerifySectionEntries = FlatInVerifyEntry()
    private val inVerifySheetApprove = FlatInVerifyApprove()
    private val inVerifySheetAsks = FlatInVerifyAsks()
    private val inVerifySheetFailure = FlatInVerifyFailure()
    private val inVerifySheetKeyNote = FlatInApprovalwordsHeading()

    fun inVerifySheet(from: FlatInVerifySheet, last: SheetOfVerify? = null): SheetOfVerify = SheetOfVerify(
        id = SheetIdOfVerify(from.id()),
        computer = from.computer(),
        askedBy = from.askedBy(),
        asks = inVerifyAsks(from.asks(inVerifySheetAsks), last?.asks),
        scope = inVerifyScope(from.scope()),
        endsAt = if (from.hasEndsAt()) from.endsAt() else null,
        stage = inVerifyStage(from.stage()),
        keyNote = from.keyNote(inVerifySheetKeyNote)?.let { all.approvalwords.inApprovalwordsHeading(it) },
        approve = inVerifyApprove(from.approve(inVerifySheetApprove)),
        decline = inVerifyDecline(from.decline()),
        close = if (from.hasClose()) inVerifyClose(from.close()) else null,
        back = inVerifyBack(from.back()),
        failure = from.failure(inVerifySheetFailure)?.let { inVerifyFailure(it) },
        worksFrom = from.worksFrom(),
    )

    fun inVerifyAsks(from: FlatInVerifyAsks, last: AsksOfVerify? = null): AsksOfVerify = when (val variant = from.variant()) {
        FlatInVerifyAsksVariant.Text -> AsksOfVerify.Text(
            list = if (from.listSame()) before((last as? AsksOfVerify.Text)).list else list(from.listLength()) { all.approval.inApprovalParagraph(from.list(inVerifyAsksTextList, it)) },
        )
        FlatInVerifyAsksVariant.Words -> AsksOfVerify.Words(
            list = if (from.wordsListSame()) before((last as? AsksOfVerify.Words)).list else list(from.wordsListLength()) { all.cardwords.inCardwordsParagraph(from.wordsList(inVerifyAsksWordsWordsList, it)) },
        )
        FlatInVerifyAsksVariant.Review -> AsksOfVerify.Review(
            review = if (from.reviewSame()) before((last as? AsksOfVerify.Review)).review else inVerifyReview(from.review(inVerifyAsksReviewReview)),
        )
        FlatInVerifyAsksVariant.CannotBeShown -> AsksOfVerify.CannotBeShown
        else -> throw BadBytes("AsksOfVerify $variant")
    }

    fun inVerifyReview(from: FlatInVerifyReview): ReviewOfVerify = ReviewOfVerify(
        openedBy = from.openedBy(),
        title = from.title(),
        sections = list(from.sectionsLength()) { inVerifySection(from.sections(inVerifyReviewSections, it)) },
        checkCode = from.checkCode(),
    )

    fun inVerifySection(from: FlatInVerifySection): SectionOfVerify = SectionOfVerify(
        heading = from.heading(),
        entries = list(from.entriesLength()) { inVerifyEntry(from.entries(inVerifySectionEntries, it)) },
    )

    fun inVerifyEntry(from: FlatInVerifyEntry): EntryOfVerify = EntryOfVerify(
        label = from.label(),
        detail = from.detail(),
    )

    fun inVerifyScope(number: Int): ScopeOfVerify = ScopeOfVerify.entries[number]

    fun inVerifyStage(number: Int): StageOfVerify = StageOfVerify.entries[number]

    fun inVerifyApprove(from: FlatInVerifyApprove): ApproveOfVerify = when (val variant = from.variant()) {
        FlatInVerifyApproveVariant.Works -> ApproveOfVerify.Works
        FlatInVerifyApproveVariant.Waits -> ApproveOfVerify.Waits
        FlatInVerifyApproveVariant.GettingReady -> ApproveOfVerify.GettingReady
        FlatInVerifyApproveVariant.ReadFirst -> ApproveOfVerify.ReadFirst
        FlatInVerifyApproveVariant.NotHere -> ApproveOfVerify.NotHere(
            why = all.approval.inApprovalNotHere(from.why(inVerifyApproveNotHereWhy)),
        )
        FlatInVerifyApproveVariant.Not -> ApproveOfVerify.Not
        else -> throw BadBytes("ApproveOfVerify $variant")
    }

    fun inVerifyDecline(number: Int): DeclineOfVerify = DeclineOfVerify.entries[number]

    fun inVerifyClose(number: Int): CloseOfVerify = CloseOfVerify.entries[number]

    fun inVerifyBack(number: Int): BackOfVerify = BackOfVerify.entries[number]

    fun inVerifyFailure(from: FlatInVerifyFailure): FailureOfVerify = when (val variant = from.variant()) {
        FlatInVerifyFailureVariant.NotVerified -> FailureOfVerify.NotVerified
        FlatInVerifyFailureVariant.CheckNotPossible -> FailureOfVerify.CheckNotPossible(why = all.approval.inApprovalNoCheck(from.why()))
        FlatInVerifyFailureVariant.CouldNotCheckRequest -> FailureOfVerify.CouldNotCheckRequest
        FlatInVerifyFailureVariant.NothingSent -> FailureOfVerify.NothingSent
        FlatInVerifyFailureVariant.NotThroughYet -> FailureOfVerify.NotThroughYet
        FlatInVerifyFailureVariant.BadStatement -> FailureOfVerify.BadStatement
        FlatInVerifyFailureVariant.Refused -> FailureOfVerify.Refused(text = from.text())
        else -> throw BadBytes("FailureOfVerify $variant")
    }

    fun inVerifySaid(number: Int): SaidOfVerify = SaidOfVerify.entries[number]
}
