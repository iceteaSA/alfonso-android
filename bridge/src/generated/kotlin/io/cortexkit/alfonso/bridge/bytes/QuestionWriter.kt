// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.question.Attachment as AttachmentOfQuestion
import io.cortexkit.alfonso.bridge.question.AttachmentKind as AttachmentKindOfQuestion
import io.cortexkit.alfonso.bridge.question.AttachmentNews as AttachmentNewsOfQuestion
import io.cortexkit.alfonso.bridge.question.Field as FieldOfQuestion
import io.cortexkit.alfonso.bridge.question.Opens as OpensOfQuestion
import io.cortexkit.alfonso.bridge.question.QuestionText as QuestionTextOfQuestion

/** Each function puts one value into the buffer and returns its place there. */
internal class QuestionWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inQuestionAttachment(from: AttachmentOfQuestion): Int {
        val title = from.title?.let { text(it) } ?: 0
        val kind = inQuestionAttachmentKind(from.kind)
        val mime = from.mime?.let { text(it) } ?: 0
        val pixels = from.pixels?.let { pairOfU32AndU32(it) } ?: 0
        val opens = from.opens?.let { inQuestionOpens(it) } ?: 0
        val reviewNews = from.reviewNews?.let { inQuestionAttachmentNews(it) } ?: 0
        FlatInQuestionAttachment.startInQuestionAttachment(to)
        FlatInQuestionAttachment.addTitle(to, title)
        FlatInQuestionAttachment.addKind(to, kind)
        FlatInQuestionAttachment.addMime(to, mime)
        from.bytes?.let { present { FlatInQuestionAttachment.addBytes(to, it) } }
        FlatInQuestionAttachment.addPixels(to, pixels)
        FlatInQuestionAttachment.addOpens(to, opens)
        FlatInQuestionAttachment.addReviewNews(to, reviewNews)
        return FlatInQuestionAttachment.endInQuestionAttachment(to)
    }

    fun inQuestionAttachmentKind(from: AttachmentKindOfQuestion): Int = when (from) {
        AttachmentKindOfQuestion.File -> {
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.File)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
        AttachmentKindOfQuestion.Artifact -> {
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.Artifact)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
        AttachmentKindOfQuestion.Link -> {
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.Link)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
        is AttachmentKindOfQuestion.Other -> {
            val word = text(from.word)
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.Other)
            FlatInQuestionAttachmentKind.addWord(to, word)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
    }

    fun inQuestionOpens(from: OpensOfQuestion): Int = when (from) {
        is OpensOfQuestion.Artifact -> {
            val text = text(from.text)
            FlatInQuestionOpens.startInQuestionOpens(to)
            FlatInQuestionOpens.addVariant(to, FlatInQuestionOpensVariant.Artifact)
            FlatInQuestionOpens.addText(to, text)
            FlatInQuestionOpens.endInQuestionOpens(to)
        }
        is OpensOfQuestion.Inline -> {
            FlatInQuestionOpens.startInQuestionOpens(to)
            FlatInQuestionOpens.addVariant(to, FlatInQuestionOpensVariant.Inline)
            FlatInQuestionOpens.addNumber(to, from.number)
            FlatInQuestionOpens.endInQuestionOpens(to)
        }
        is OpensOfQuestion.Web -> {
            val text = text(from.text)
            FlatInQuestionOpens.startInQuestionOpens(to)
            FlatInQuestionOpens.addVariant(to, FlatInQuestionOpensVariant.Web)
            FlatInQuestionOpens.addText(to, text)
            FlatInQuestionOpens.endInQuestionOpens(to)
        }
    }

    fun inQuestionAttachmentNews(from: AttachmentNewsOfQuestion): Int {
        val sentence = all.sentences.inSentencesSentence(from.sentence)
        val opens = text(from.opens)
        FlatInQuestionAttachmentNews.startInQuestionAttachmentNews(to)
        FlatInQuestionAttachmentNews.addSentence(to, sentence)
        FlatInQuestionAttachmentNews.addOpens(to, opens)
        return FlatInQuestionAttachmentNews.endInQuestionAttachmentNews(to)
    }

    fun inQuestionField(from: FieldOfQuestion): Int = when (from) {
        FieldOfQuestion.Words -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Words)
            FlatInQuestionField.endInQuestionField(to)
        }
        is FieldOfQuestion.Question -> {
            val question = text(from.question)
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Question)
            FlatInQuestionField.addQuestion(to, question)
            FlatInQuestionField.endInQuestionField(to)
        }
        is FieldOfQuestion.Own -> {
            val question = text(from.question)
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Own)
            FlatInQuestionField.addQuestion(to, question)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.Reply -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Reply)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.Back -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Back)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.Note -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Note)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.AgainNote -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.AgainNote)
            FlatInQuestionField.endInQuestionField(to)
        }
    }

    fun inQuestionQuestionText(from: QuestionTextOfQuestion): Int = when (from) {
        QuestionTextOfQuestion.Question -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Question)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
        QuestionTextOfQuestion.Context -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Context)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
        QuestionTextOfQuestion.Why -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Why)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
        QuestionTextOfQuestion.Scope -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Scope)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
        is QuestionTextOfQuestion.Thread -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Thread)
            FlatInQuestionQuestionText.addIndex(to, from.index)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
    }

    private fun pairOfU32AndU32(from: Pair<Long, Long>): Int {
        FlatPairOfU32AndU32.startPairOfU32AndU32(to)
        FlatPairOfU32AndU32.addFirst(to, from.first)
        FlatPairOfU32AndU32.addSecond(to, from.second)
        return FlatPairOfU32AndU32.endPairOfU32AndU32(to)
    }
}
