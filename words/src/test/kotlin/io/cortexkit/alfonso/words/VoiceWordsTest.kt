package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.voice.Failure
import io.cortexkit.alfonso.bridge.voice.NotBegun
import io.cortexkit.alfonso.bridge.voice.Offers
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.bridge.voice.Stopped
import io.cortexkit.alfonso.bridge.voice.Strip
import io.cortexkit.alfonso.bridge.voice.Why
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class VoiceWordsTest {
    private val id = RecordingId("rec-1")
    private val now = 1_795_000_000_000L
    private val studio = ComputerName("studio", null)

    @Test
    fun `an unsupported speech language uses its local name or the unnamed fallback`() {
        fun failure(tag: String?) = Failure(Why.LanguageNotSupported(tag), null)
        assertEquals("The speech model doesn’t know Turkish.", Finished.text(VoiceWords.failure(failure("tr-TR"))))
        assertEquals("The speech model doesn’t know this language.", Finished.text(VoiceWords.failure(failure("zz"))))
        assertEquals("The speech model doesn’t know this language.", Finished.text(VoiceWords.failureSpoken(failure(null))))
        assertEquals("turc", languageName("tr-TR", Locale.FRENCH))
        assertNull(languageName("?", Locale.UK))
    }

    @Test
    fun `every strip and failure gets its words and every plural is said`() {
        val out = FourthSupport()

        val base = FourthPages(5).firstFieldWithStrip()
        val recording = Strip.Recording(id, now - 14_000L)

        // Buttons and labels.
        out.show("Button", VoiceWords.buttonLabel())
        assertEquals("Dictate text in this field", out.show("Dictation button", VoiceWords.dictateLabel()))
        out.show("Release to cancel", VoiceWords.releaseToCancel())
        out.show("Microphone off", VoiceWords.micOff())
        out.show("Settings", VoiceWords.settingsLabel())
        out.show("OK", VoiceWords.okLabel())
        out.show("Hold during call", VoiceWords.holdInCall())
        out.show("Microphone busy", VoiceWords.holdMicBusy())
        out.show("No space", VoiceWords.holdNoSpace())
        assertEquals("Voice messages don’t work during a phone call.", Finished.text(VoiceWords.holdInCall()))

        // Why nothing began.
        out.show("NotBegun Records", VoiceWords.notBegun(NotBegun.Records(RecordingId("other"))))
        out.show("NotBegun StripStands", VoiceWords.notBegun(NotBegun.StripStands(id)))
        out.show("NotBegun IdInUse", VoiceWords.notBegun(NotBegun.IdInUse))
        assertEquals("Finish the last recording first.", Finished.text(VoiceWords.notBegun(NotBegun.StripStands(id))))
        assertEquals("The recording couldn’t start. Try again.", Finished.text(VoiceWords.notBegun(NotBegun.IdInUse)))

        // The strip itself, and through a field.
        val strips = listOf<Strip>(
            recording,
            Strip.Working(id),
            Strip.Stopped(id, Stopped.CutOff),
            Strip.Stopped(id, Stopped.AppEnded),
            Strip.Failed(id, Failure(Why.NothingSaid, null)),
            Strip.Failed(id, Failure(Why.Refused, "routing_not_ready")),
        )
        strips.forEach { strip ->
            out.show("Strip text $strip", VoiceWords.stripText(strip, studio))
            out.showTimed("Strip spoken $strip", now, { moment -> VoiceWords.stripSpoken(strip, moment, studio) })
            out.showTimed("Strip time $strip", now, { moment -> VoiceWords.time(strip, moment) })
            out.show("Secondary $strip", VoiceWords.secondaryButton(strip))
            out.show("Primary null offers $strip", VoiceWords.primaryButton(strip, null))
            out.show("Secondary via field", VoiceWords.secondaryButton(base.copy(strip = strip)))
            out.show("Primary via field", VoiceWords.primaryButton(base.copy(strip = strip, offers = Offers(true, null))))
            out.show("Open card via field", VoiceWords.openCard(base.copy(strip = strip, offers = Offers(false, "card-1"))))
            out.show("Open card overload", VoiceWords.openCard(strip, Offers(false, "card-2")))
        }
        assertNull(VoiceWords.stripText(recording))
        assertNull(VoiceWords.time(Strip.Working(id), now))
        assertNull(VoiceWords.secondaryButton(null))

        val recordingTimed = VoiceWords.time(recording, now)!!
        assertEquals("0:14", Finished.text(recordingTimed.words))
        val spokenTimed = VoiceWords.stripSpoken(recording, now, studio)!!
        assertEquals("Recording, 0:14", Finished.text(spokenTimed.words))
        assertEquals("Turning it into text…", Finished.text(VoiceWords.stripText(Strip.Working(id))!!))
        assertEquals("Cancel", Finished.text(VoiceWords.primaryButton(Strip.Working(id), null)!!))
        assertEquals("Use it", Finished.text(VoiceWords.primaryButton(Strip.Stopped(id, Stopped.AppEnded), null)!!))
        assertEquals("Try again", Finished.text(VoiceWords.primaryButton(Strip.Failed(id, Failure(Why.TooLarge, null)), null)!!))
        assertNull(VoiceWords.primaryButton(Strip.Failed(id, Failure(Why.FileGone, null)), Offers(false, null)))
        assertNull(VoiceWords.openCard(base.copy(strip = recording, offers = Offers(true, "card-3"))))
        assertNull(VoiceWords.openCard(Strip.Working(id), Offers(true, "card-4")))

        // Every Why of voice.
        val whys = listOf<Why>(
            Why.NothingSaid,
            Why.SpendingLimit("approval-1"),
            Why.SpendingLimit(null),
            Why.SpendingNotChecked(unsettled = false),
            Why.SpendingNotChecked(unsettled = true),
            Why.ModelListWithdrawn,
            Why.ModelListUnchecked,
            Why.ModelListMissing,
            Why.StaysOnDevices,
            Why.WordListRefused,
            Why.NoEngine,
            Why.NoEngineForThis,
            Why.LanguageNotSupported("tr"),
            Why.LanguageNotSupported(null),
            Why.NotAnswering,
            Why.NotPaired,
            Why.NotOffered,
            Why.TakesLong,
            Why.TooLarge,
            Why.Damaged,
            Why.FileGone,
            Why.Ended,
            Why.Unreadable,
            Why.Refused,
        )
        whys.forEach { why ->
            for (computer in listOf<ComputerName?>(studio, null)) {
                out.show("Failure strip $why comp=${computer?.name}", VoiceWords.failure(Failure(why, "code_never_shown"), computer))
                out.show("Failure spoken $why comp=${computer?.name}", VoiceWords.failureSpoken(Failure(why, null), computer))
            }
        }
        assertEquals("Spending limit reached.", Finished.text(VoiceWords.failure(Failure(Why.SpendingLimit(null), null))))
        assertEquals("Your voice stays on your devices, and studio has no engine of its own for this.", Finished.text(VoiceWords.failureSpoken(Failure(Why.StaysOnDevices, null), ComputerName("studio", null))))

        // Voice messages that are not text yet, on the screen before leaving the app.
        listOf(0L, 1L, 2L).forEach { n -> out.show("Lost recordings $n", AppWords.lostRecordings(n)) }
        assertNull(AppWords.lostRecordings(0))
        assertEquals("1 voice message that isn’t text yet", Finished.text(AppWords.lostRecordings(1)!!))
        assertEquals("2 voice messages that aren’t text yet", Finished.text(AppWords.lostRecordings(2)!!))

        out.write("voice-story", "voice_", "leave_recordings")
    }

    @Test
    fun `a voice routing refusal gives the same retry explanation on screen and in TalkBack`() {
        val strip = Strip.Failed(id, Failure(Why.Refused, "routing_not_ready"))
        val explanation = "Your computer isn’t ready yet. Try again in a moment."
        assertEquals(explanation, Finished.text(VoiceWords.stripText(strip)!!))
        assertEquals(explanation, Finished.text(VoiceWords.stripSpoken(strip, now)!!.words))
        assertEquals("Try again", Finished.text(VoiceWords.primaryButton(strip, Offers(true, null))!!))
    }
}
