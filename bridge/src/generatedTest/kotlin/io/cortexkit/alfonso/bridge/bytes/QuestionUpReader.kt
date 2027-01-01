// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InQuestionAttachment as FlatInQuestionAttachment
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachmentKind as FlatInQuestionAttachmentKind
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachmentKindVariant as FlatInQuestionAttachmentKindVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachmentNews as FlatInQuestionAttachmentNews
import io.cortexkit.alfonso.bridge.flat.InQuestionField as FlatInQuestionField
import io.cortexkit.alfonso.bridge.flat.InQuestionFieldVariant as FlatInQuestionFieldVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionOpens as FlatInQuestionOpens
import io.cortexkit.alfonso.bridge.flat.InQuestionOpensVariant as FlatInQuestionOpensVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionQuestionText as FlatInQuestionQuestionText
import io.cortexkit.alfonso.bridge.flat.InQuestionQuestionTextVariant as FlatInQuestionQuestionTextVariant
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.question.AgainAction as AgainActionOfQuestion
import io.cortexkit.alfonso.bridge.question.Attachment as AttachmentOfQuestion
import io.cortexkit.alfonso.bridge.question.AttachmentKind as AttachmentKindOfQuestion
import io.cortexkit.alfonso.bridge.question.AttachmentNews as AttachmentNewsOfQuestion
import io.cortexkit.alfonso.bridge.question.DecimalMark as DecimalMarkOfQuestion
import io.cortexkit.alfonso.bridge.question.Field as FieldOfQuestion
import io.cortexkit.alfonso.bridge.question.Opens as OpensOfQuestion
import io.cortexkit.alfonso.bridge.question.PhotosOf as PhotosOfOfQuestion
import io.cortexkit.alfonso.bridge.question.QuestionText as QuestionTextOfQuestion

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class QuestionUpReader(private val all: UpReader) {
    private val inQuestionAttachmentKind = FlatInQuestionAttachmentKind()
    private val inQuestionAttachmentNewsSentence = FlatInSentencesSentence()
    private val inQuestionAttachmentOpens = FlatInQuestionOpens()
    private val inQuestionAttachmentPixels = FlatPairOfU32AndU32()
    private val inQuestionAttachmentReviewNews = FlatInQuestionAttachmentNews()

    fun inQuestionAttachment(from: FlatInQuestionAttachment): AttachmentOfQuestion = AttachmentOfQuestion(
        title = from.title(),
        kind = inQuestionAttachmentKind(from.kind(inQuestionAttachmentKind)),
        mime = from.mime(),
        bytes = if (from.hasBytes()) from.bytes() else null,
        pixels = from.pixels(inQuestionAttachmentPixels)?.let { pairOfU32AndU32(it) },
        opens = from.opens(inQuestionAttachmentOpens)?.let { inQuestionOpens(it) },
        reviewNews = from.reviewNews(inQuestionAttachmentReviewNews)?.let { inQuestionAttachmentNews(it) },
    )

    fun inQuestionAttachmentKind(from: FlatInQuestionAttachmentKind): AttachmentKindOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionAttachmentKindVariant.File -> AttachmentKindOfQuestion.File
        FlatInQuestionAttachmentKindVariant.Artifact -> AttachmentKindOfQuestion.Artifact
        FlatInQuestionAttachmentKindVariant.Link -> AttachmentKindOfQuestion.Link
        FlatInQuestionAttachmentKindVariant.Other -> AttachmentKindOfQuestion.Other(word = from.word())
        else -> throw BadBytes("AttachmentKindOfQuestion $variant")
    }

    fun inQuestionOpens(from: FlatInQuestionOpens): OpensOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionOpensVariant.Artifact -> OpensOfQuestion.Artifact(text = from.text())
        FlatInQuestionOpensVariant.Inline -> OpensOfQuestion.Inline(number = from.number())
        FlatInQuestionOpensVariant.Web -> OpensOfQuestion.Web(text = from.text())
        else -> throw BadBytes("OpensOfQuestion $variant")
    }

    fun inQuestionAttachmentNews(from: FlatInQuestionAttachmentNews): AttachmentNewsOfQuestion = AttachmentNewsOfQuestion(
        sentence = all.sentences.inSentencesSentence(from.sentence(inQuestionAttachmentNewsSentence)),
        opens = from.opens(),
    )

    fun inQuestionAgainAction(number: Int): AgainActionOfQuestion = AgainActionOfQuestion.entries[number]

    fun inQuestionField(from: FlatInQuestionField): FieldOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionFieldVariant.Words -> FieldOfQuestion.Words
        FlatInQuestionFieldVariant.Question -> FieldOfQuestion.Question(question = from.question())
        FlatInQuestionFieldVariant.Own -> FieldOfQuestion.Own(question = from.question())
        FlatInQuestionFieldVariant.Reply -> FieldOfQuestion.Reply
        FlatInQuestionFieldVariant.Back -> FieldOfQuestion.Back
        FlatInQuestionFieldVariant.Note -> FieldOfQuestion.Note
        FlatInQuestionFieldVariant.AgainNote -> FieldOfQuestion.AgainNote
        else -> throw BadBytes("FieldOfQuestion $variant")
    }

    fun inQuestionQuestionText(from: FlatInQuestionQuestionText): QuestionTextOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionQuestionTextVariant.Question -> QuestionTextOfQuestion.Question
        FlatInQuestionQuestionTextVariant.Context -> QuestionTextOfQuestion.Context
        FlatInQuestionQuestionTextVariant.Why -> QuestionTextOfQuestion.Why
        FlatInQuestionQuestionTextVariant.Scope -> QuestionTextOfQuestion.Scope
        FlatInQuestionQuestionTextVariant.Thread -> QuestionTextOfQuestion.Thread(index = from.index())
        else -> throw BadBytes("QuestionTextOfQuestion $variant")
    }

    fun inQuestionDecimalMark(number: Int): DecimalMarkOfQuestion = DecimalMarkOfQuestion.entries[number]

    fun inQuestionPhotosOf(number: Int): PhotosOfOfQuestion = PhotosOfOfQuestion.entries[number]

    private fun pairOfU32AndU32(from: FlatPairOfU32AndU32) = Pair(from.first(), from.second())
}
