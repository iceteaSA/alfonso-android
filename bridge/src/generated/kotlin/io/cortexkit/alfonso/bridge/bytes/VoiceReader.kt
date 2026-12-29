// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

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
import io.cortexkit.alfonso.bridge.voice.RecordingId as RecordingIdOfVoice
import io.cortexkit.alfonso.bridge.voice.Stopped as StoppedOfVoice
import io.cortexkit.alfonso.bridge.voice.Strip as StripOfVoice
import io.cortexkit.alfonso.bridge.voice.Why as WhyOfVoice

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class VoiceReader(private val all: DownReader) {
    private val inVoiceFailureWhy = FlatInVoiceWhy()
    private val inVoiceStripFailedFailure = FlatInVoiceFailure()

    fun inVoiceNotBegun(from: FlatInVoiceNotBegun): NotBegunOfVoice = when (val variant = from.variant()) {
        FlatInVoiceNotBegunVariant.Records -> NotBegunOfVoice.Records(recording = RecordingIdOfVoice(from.recording()))
        FlatInVoiceNotBegunVariant.StripStands -> NotBegunOfVoice.StripStands(recording = RecordingIdOfVoice(from.recording()))
        FlatInVoiceNotBegunVariant.IdInUse -> NotBegunOfVoice.IdInUse
        else -> throw BadBytes("NotBegunOfVoice $variant")
    }

    fun inVoiceStrip(from: FlatInVoiceStrip): StripOfVoice = when (val variant = from.variant()) {
        FlatInVoiceStripVariant.Recording -> StripOfVoice.Recording(id = RecordingIdOfVoice(from.id()), since = from.since())
        FlatInVoiceStripVariant.Working -> StripOfVoice.Working(recording = RecordingIdOfVoice(from.recording()))
        FlatInVoiceStripVariant.Stopped -> StripOfVoice.Stopped(id = RecordingIdOfVoice(from.id()), why = inVoiceStopped(from.why()))
        FlatInVoiceStripVariant.Failed -> StripOfVoice.Failed(
            id = RecordingIdOfVoice(from.id()),
            failure = inVoiceFailure(from.failure(inVoiceStripFailedFailure)),
        )
        else -> throw BadBytes("StripOfVoice $variant")
    }

    fun inVoiceStopped(number: Int): StoppedOfVoice = StoppedOfVoice.entries[number]

    fun inVoiceFailure(from: FlatInVoiceFailure): FailureOfVoice = FailureOfVoice(
        why = inVoiceWhy(from.why(inVoiceFailureWhy)),
        code = from.code(),
    )

    fun inVoiceWhy(from: FlatInVoiceWhy): WhyOfVoice = when (val variant = from.variant()) {
        FlatInVoiceWhyVariant.NothingSaid -> WhyOfVoice.NothingSaid
        FlatInVoiceWhyVariant.SpendingLimit -> WhyOfVoice.SpendingLimit(card = from.card())
        FlatInVoiceWhyVariant.SpendingNotChecked -> WhyOfVoice.SpendingNotChecked(unsettled = from.unsettled())
        FlatInVoiceWhyVariant.ModelListWithdrawn -> WhyOfVoice.ModelListWithdrawn
        FlatInVoiceWhyVariant.ModelListUnchecked -> WhyOfVoice.ModelListUnchecked
        FlatInVoiceWhyVariant.ModelListMissing -> WhyOfVoice.ModelListMissing
        FlatInVoiceWhyVariant.StaysOnDevices -> WhyOfVoice.StaysOnDevices
        FlatInVoiceWhyVariant.WordListRefused -> WhyOfVoice.WordListRefused
        FlatInVoiceWhyVariant.NoEngine -> WhyOfVoice.NoEngine
        FlatInVoiceWhyVariant.NoEngineForThis -> WhyOfVoice.NoEngineForThis
        FlatInVoiceWhyVariant.LanguageNotSupported -> WhyOfVoice.LanguageNotSupported(language = from.language())
        FlatInVoiceWhyVariant.NotAnswering -> WhyOfVoice.NotAnswering
        FlatInVoiceWhyVariant.NotPaired -> WhyOfVoice.NotPaired
        FlatInVoiceWhyVariant.NotOffered -> WhyOfVoice.NotOffered
        FlatInVoiceWhyVariant.TakesLong -> WhyOfVoice.TakesLong
        FlatInVoiceWhyVariant.TooLarge -> WhyOfVoice.TooLarge
        FlatInVoiceWhyVariant.Damaged -> WhyOfVoice.Damaged
        FlatInVoiceWhyVariant.FileGone -> WhyOfVoice.FileGone
        FlatInVoiceWhyVariant.Ended -> WhyOfVoice.Ended
        FlatInVoiceWhyVariant.Unreadable -> WhyOfVoice.Unreadable
        FlatInVoiceWhyVariant.Refused -> WhyOfVoice.Refused
        else -> throw BadBytes("WhyOfVoice $variant")
    }

    fun inVoiceOffers(from: FlatInVoiceOffers): OffersOfVoice = OffersOfVoice(
        tryAgain = from.tryAgain(),
        card = from.card(),
    )
}
