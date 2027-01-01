// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.verify.Entry as EntryOfVerify
import io.cortexkit.alfonso.bridge.verify.Failure as FailureOfVerify
import io.cortexkit.alfonso.bridge.verify.Review as ReviewOfVerify
import io.cortexkit.alfonso.bridge.verify.Section as SectionOfVerify
import io.cortexkit.alfonso.bridge.verify.Sheet as SheetOfVerify

/** Each function puts one value into the buffer and returns its place there. */
internal class VerifyDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inVerifySheet(from: SheetOfVerify): Int {
        val computer = text(from.computer)
        val askedBy = from.askedBy?.let { text(it) } ?: 0
        val asks = inVerifyAsks(from.asks)
        val keyNote = from.keyNote?.let { all.approvalwords.inApprovalwordsHeading(it) } ?: 0
        val approve = inVerifyApprove(from.approve)
        val failure = from.failure?.let { inVerifyFailure(it) } ?: 0
        FlatInVerifySheet.startInVerifySheet(to)
        FlatInVerifySheet.addId(to, from.id.number)
        FlatInVerifySheet.addComputer(to, computer)
        FlatInVerifySheet.addAskedBy(to, askedBy)
        FlatInVerifySheet.addAsks(to, asks)
        FlatInVerifySheet.addScope(to, from.scope.ordinal)
        from.endsAt?.let { present { FlatInVerifySheet.addEndsAt(to, it) } }
        FlatInVerifySheet.addStage(to, from.stage.ordinal)
        FlatInVerifySheet.addKeyNote(to, keyNote)
        FlatInVerifySheet.addApprove(to, approve)
        FlatInVerifySheet.addDecline(to, from.decline.ordinal)
        from.close?.let { present { FlatInVerifySheet.addClose(to, it.ordinal) } }
        FlatInVerifySheet.addBack(to, from.back.ordinal)
        FlatInVerifySheet.addFailure(to, failure)
        FlatInVerifySheet.addWorksFrom(to, from.worksFrom)
        return FlatInVerifySheet.endInVerifySheet(to)
    }

    fun inVerifyAsks(from: AsksOfVerify): Int = when (from) {
        is AsksOfVerify.Text -> {
            val list = places(from.list) { all.approval.inApprovalParagraph(it) }
            FlatInVerifyAsks.startInVerifyAsks(to)
            FlatInVerifyAsks.addVariant(to, FlatInVerifyAsksVariant.Text)
            FlatInVerifyAsks.addList(to, list)
            FlatInVerifyAsks.endInVerifyAsks(to)
        }
        is AsksOfVerify.Words -> {
            val wordsList = places(from.list) { all.cardwords.inCardwordsParagraph(it) }
            FlatInVerifyAsks.startInVerifyAsks(to)
            FlatInVerifyAsks.addVariant(to, FlatInVerifyAsksVariant.Words)
            FlatInVerifyAsks.addWordsList(to, wordsList)
            FlatInVerifyAsks.endInVerifyAsks(to)
        }
        is AsksOfVerify.Review -> {
            val review = inVerifyReview(from.review)
            FlatInVerifyAsks.startInVerifyAsks(to)
            FlatInVerifyAsks.addVariant(to, FlatInVerifyAsksVariant.Review)
            FlatInVerifyAsks.addReview(to, review)
            FlatInVerifyAsks.endInVerifyAsks(to)
        }
        AsksOfVerify.CannotBeShown -> {
            FlatInVerifyAsks.startInVerifyAsks(to)
            FlatInVerifyAsks.addVariant(to, FlatInVerifyAsksVariant.CannotBeShown)
            FlatInVerifyAsks.endInVerifyAsks(to)
        }
    }

    fun inVerifyReview(from: ReviewOfVerify): Int {
        val openedBy = text(from.openedBy)
        val title = text(from.title)
        val sections = places(from.sections) { inVerifySection(it) }
        val checkCode = text(from.checkCode)
        FlatInVerifyReview.startInVerifyReview(to)
        FlatInVerifyReview.addOpenedBy(to, openedBy)
        FlatInVerifyReview.addTitle(to, title)
        FlatInVerifyReview.addSections(to, sections)
        FlatInVerifyReview.addCheckCode(to, checkCode)
        return FlatInVerifyReview.endInVerifyReview(to)
    }

    fun inVerifySection(from: SectionOfVerify): Int {
        val heading = text(from.heading)
        val entries = places(from.entries) { inVerifyEntry(it) }
        FlatInVerifySection.startInVerifySection(to)
        FlatInVerifySection.addHeading(to, heading)
        FlatInVerifySection.addEntries(to, entries)
        return FlatInVerifySection.endInVerifySection(to)
    }

    fun inVerifyEntry(from: EntryOfVerify): Int {
        val label = text(from.label)
        val detail = from.detail?.let { text(it) } ?: 0
        FlatInVerifyEntry.startInVerifyEntry(to)
        FlatInVerifyEntry.addLabel(to, label)
        FlatInVerifyEntry.addDetail(to, detail)
        return FlatInVerifyEntry.endInVerifyEntry(to)
    }

    fun inVerifyApprove(from: ApproveOfVerify): Int = when (from) {
        ApproveOfVerify.Works -> {
            FlatInVerifyApprove.startInVerifyApprove(to)
            FlatInVerifyApprove.addVariant(to, FlatInVerifyApproveVariant.Works)
            FlatInVerifyApprove.endInVerifyApprove(to)
        }
        ApproveOfVerify.Waits -> {
            FlatInVerifyApprove.startInVerifyApprove(to)
            FlatInVerifyApprove.addVariant(to, FlatInVerifyApproveVariant.Waits)
            FlatInVerifyApprove.endInVerifyApprove(to)
        }
        ApproveOfVerify.GettingReady -> {
            FlatInVerifyApprove.startInVerifyApprove(to)
            FlatInVerifyApprove.addVariant(to, FlatInVerifyApproveVariant.GettingReady)
            FlatInVerifyApprove.endInVerifyApprove(to)
        }
        ApproveOfVerify.ReadFirst -> {
            FlatInVerifyApprove.startInVerifyApprove(to)
            FlatInVerifyApprove.addVariant(to, FlatInVerifyApproveVariant.ReadFirst)
            FlatInVerifyApprove.endInVerifyApprove(to)
        }
        is ApproveOfVerify.NotHere -> {
            val why = all.approval.inApprovalNotHere(from.why)
            FlatInVerifyApprove.startInVerifyApprove(to)
            FlatInVerifyApprove.addVariant(to, FlatInVerifyApproveVariant.NotHere)
            FlatInVerifyApprove.addWhy(to, why)
            FlatInVerifyApprove.endInVerifyApprove(to)
        }
        ApproveOfVerify.Not -> {
            FlatInVerifyApprove.startInVerifyApprove(to)
            FlatInVerifyApprove.addVariant(to, FlatInVerifyApproveVariant.Not)
            FlatInVerifyApprove.endInVerifyApprove(to)
        }
    }

    fun inVerifyFailure(from: FailureOfVerify): Int = when (from) {
        FailureOfVerify.NotVerified -> {
            FlatInVerifyFailure.startInVerifyFailure(to)
            FlatInVerifyFailure.addVariant(to, FlatInVerifyFailureVariant.NotVerified)
            FlatInVerifyFailure.endInVerifyFailure(to)
        }
        is FailureOfVerify.CheckNotPossible -> {
            FlatInVerifyFailure.startInVerifyFailure(to)
            FlatInVerifyFailure.addVariant(to, FlatInVerifyFailureVariant.CheckNotPossible)
            FlatInVerifyFailure.addWhy(to, from.why.ordinal)
            FlatInVerifyFailure.endInVerifyFailure(to)
        }
        FailureOfVerify.CouldNotCheckRequest -> {
            FlatInVerifyFailure.startInVerifyFailure(to)
            FlatInVerifyFailure.addVariant(to, FlatInVerifyFailureVariant.CouldNotCheckRequest)
            FlatInVerifyFailure.endInVerifyFailure(to)
        }
        FailureOfVerify.NothingSent -> {
            FlatInVerifyFailure.startInVerifyFailure(to)
            FlatInVerifyFailure.addVariant(to, FlatInVerifyFailureVariant.NothingSent)
            FlatInVerifyFailure.endInVerifyFailure(to)
        }
        FailureOfVerify.NotThroughYet -> {
            FlatInVerifyFailure.startInVerifyFailure(to)
            FlatInVerifyFailure.addVariant(to, FlatInVerifyFailureVariant.NotThroughYet)
            FlatInVerifyFailure.endInVerifyFailure(to)
        }
        FailureOfVerify.BadStatement -> {
            FlatInVerifyFailure.startInVerifyFailure(to)
            FlatInVerifyFailure.addVariant(to, FlatInVerifyFailureVariant.BadStatement)
            FlatInVerifyFailure.endInVerifyFailure(to)
        }
        is FailureOfVerify.Refused -> {
            val text = text(from.text)
            FlatInVerifyFailure.startInVerifyFailure(to)
            FlatInVerifyFailure.addVariant(to, FlatInVerifyFailureVariant.Refused)
            FlatInVerifyFailure.addText(to, text)
            FlatInVerifyFailure.endInVerifyFailure(to)
        }
    }
}
