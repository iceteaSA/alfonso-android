// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InVoiceFailure as FlatInVoiceFailure
import io.cortexkit.alfonso.bridge.flat.InVoiceNotBegun as FlatInVoiceNotBegun
import io.cortexkit.alfonso.bridge.flat.InVoiceNotBegunVariant as FlatInVoiceNotBegunVariant
import io.cortexkit.alfonso.bridge.flat.InVoiceOffers as FlatInVoiceOffers
import io.cortexkit.alfonso.bridge.flat.InVoiceStrip as FlatInVoiceStrip
import io.cortexkit.alfonso.bridge.flat.InVoiceStripVariant as FlatInVoiceStripVariant
import io.cortexkit.alfonso.bridge.flat.InVoiceWhy as FlatInVoiceWhy
import io.cortexkit.alfonso.bridge.flat.InVoiceWhyVariant as FlatInVoiceWhyVariant
import io.cortexkit.alfonso.bridge.voice.Failure as FailureOfVoice
import io.cortexkit.alfonso.bridge.voice.NotBegun as NotBegunOfVoice
import io.cortexkit.alfonso.bridge.voice.Offers as OffersOfVoice
import io.cortexkit.alfonso.bridge.voice.Strip as StripOfVoice
import io.cortexkit.alfonso.bridge.voice.Why as WhyOfVoice

/** Each function puts one value into the buffer and returns its place there. */
internal class VoiceDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inVoiceNotBegun(from: NotBegunOfVoice): Int = when (from) {
        is NotBegunOfVoice.Records -> {
            val recording = text(from.recording.text)
            FlatInVoiceNotBegun.startInVoiceNotBegun(to)
            FlatInVoiceNotBegun.addVariant(to, FlatInVoiceNotBegunVariant.Records)
            FlatInVoiceNotBegun.addRecording(to, recording)
            FlatInVoiceNotBegun.endInVoiceNotBegun(to)
        }
        is NotBegunOfVoice.StripStands -> {
            val recording = text(from.recording.text)
            FlatInVoiceNotBegun.startInVoiceNotBegun(to)
            FlatInVoiceNotBegun.addVariant(to, FlatInVoiceNotBegunVariant.StripStands)
            FlatInVoiceNotBegun.addRecording(to, recording)
            FlatInVoiceNotBegun.endInVoiceNotBegun(to)
        }
        NotBegunOfVoice.IdInUse -> {
            FlatInVoiceNotBegun.startInVoiceNotBegun(to)
            FlatInVoiceNotBegun.addVariant(to, FlatInVoiceNotBegunVariant.IdInUse)
            FlatInVoiceNotBegun.endInVoiceNotBegun(to)
        }
    }

    fun inVoiceStrip(from: StripOfVoice): Int = when (from) {
        is StripOfVoice.Recording -> {
            val id = text(from.id.text)
            FlatInVoiceStrip.startInVoiceStrip(to)
            FlatInVoiceStrip.addVariant(to, FlatInVoiceStripVariant.Recording)
            FlatInVoiceStrip.addId(to, id)
            FlatInVoiceStrip.addSince(to, from.since)
            FlatInVoiceStrip.endInVoiceStrip(to)
        }
        is StripOfVoice.Working -> {
            val recording = text(from.recording.text)
            FlatInVoiceStrip.startInVoiceStrip(to)
            FlatInVoiceStrip.addVariant(to, FlatInVoiceStripVariant.Working)
            FlatInVoiceStrip.addRecording(to, recording)
            FlatInVoiceStrip.endInVoiceStrip(to)
        }
        is StripOfVoice.Stopped -> {
            val id = text(from.id.text)
            FlatInVoiceStrip.startInVoiceStrip(to)
            FlatInVoiceStrip.addVariant(to, FlatInVoiceStripVariant.Stopped)
            FlatInVoiceStrip.addId(to, id)
            FlatInVoiceStrip.addWhy(to, from.why.ordinal)
            FlatInVoiceStrip.endInVoiceStrip(to)
        }
        is StripOfVoice.Failed -> {
            val id = text(from.id.text)
            val failure = inVoiceFailure(from.failure)
            FlatInVoiceStrip.startInVoiceStrip(to)
            FlatInVoiceStrip.addVariant(to, FlatInVoiceStripVariant.Failed)
            FlatInVoiceStrip.addId(to, id)
            FlatInVoiceStrip.addFailure(to, failure)
            FlatInVoiceStrip.endInVoiceStrip(to)
        }
    }

    fun inVoiceFailure(from: FailureOfVoice): Int {
        val why = inVoiceWhy(from.why)
        val code = from.code?.let { text(it) } ?: 0
        FlatInVoiceFailure.startInVoiceFailure(to)
        FlatInVoiceFailure.addWhy(to, why)
        FlatInVoiceFailure.addCode(to, code)
        return FlatInVoiceFailure.endInVoiceFailure(to)
    }

    fun inVoiceWhy(from: WhyOfVoice): Int = when (from) {
        WhyOfVoice.NothingSaid -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.NothingSaid)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        is WhyOfVoice.SpendingLimit -> {
            val card = from.card?.let { text(it) } ?: 0
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.SpendingLimit)
            FlatInVoiceWhy.addCard(to, card)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        is WhyOfVoice.SpendingNotChecked -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.SpendingNotChecked)
            FlatInVoiceWhy.addUnsettled(to, from.unsettled)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.ModelListWithdrawn -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.ModelListWithdrawn)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.ModelListUnchecked -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.ModelListUnchecked)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.ModelListMissing -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.ModelListMissing)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.StaysOnDevices -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.StaysOnDevices)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.WordListRefused -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.WordListRefused)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.NoEngine -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.NoEngine)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.NoEngineForThis -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.NoEngineForThis)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        is WhyOfVoice.LanguageNotSupported -> {
            val language = from.language?.let { text(it) } ?: 0
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.LanguageNotSupported)
            FlatInVoiceWhy.addLanguage(to, language)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.NotAnswering -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.NotAnswering)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.NotPaired -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.NotPaired)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.NotOffered -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.NotOffered)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.TakesLong -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.TakesLong)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.TooLarge -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.TooLarge)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.Damaged -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.Damaged)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.FileGone -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.FileGone)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.Ended -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.Ended)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.Unreadable -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.Unreadable)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
        WhyOfVoice.Refused -> {
            FlatInVoiceWhy.startInVoiceWhy(to)
            FlatInVoiceWhy.addVariant(to, FlatInVoiceWhyVariant.Refused)
            FlatInVoiceWhy.endInVoiceWhy(to)
        }
    }

    fun inVoiceOffers(from: OffersOfVoice): Int {
        val card = from.card?.let { text(it) } ?: 0
        FlatInVoiceOffers.startInVoiceOffers(to)
        FlatInVoiceOffers.addTryAgain(to, from.tryAgain)
        FlatInVoiceOffers.addCard(to, card)
        return FlatInVoiceOffers.endInVoiceOffers(to)
    }
}
