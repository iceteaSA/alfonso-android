package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.CallConsent
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.call.CameraTrouble
import io.cortexkit.alfonso.bridge.call.Doing
import io.cortexkit.alfonso.bridge.call.Lens
import io.cortexkit.alfonso.bridge.call.Said
import io.cortexkit.alfonso.bridge.call.Side
import io.cortexkit.alfonso.bridge.call.State as CallState
import io.cortexkit.alfonso.bridge.call.Why as CallWhy
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CallWordsTest {
    private val now = 1_795_000_000_000L
    private val studio = ComputerName("studio", null)
    private val base = CallPage(
        call = CallNumber(1L, 2L), fonso = FonsoId("fonso-juniper"), name = "Juniper", computer = ComputerKey("ck-studio"), card = null, trouble = null,
        state = CallState.Running(since = now - 84_000L), face = Face(null, null), isMuted = false, isOnHold = false,
        camera = CameraPage.NotOffered, said = null, doing = null,
        isConnectingAgain = false, closesByItself = false, canTryAgain = true,
    )

    private fun notice(provider: String, getsUpdates: Boolean) = CallConsent(CallNumber(1L, 2L), base.fonso, provider, getsUpdates)

    @Test
    fun `the notice before a call names its provider, and only one that the computer talks to has the sentence about updates`() {
        val receives = "The provider can also receive the Fonso’s name, instructions, recent chat messages, work summaries, open board items and answers."
        for ((provider, updates) in mapOf("OpenAI" to true, "Google" to false, "Quiet-harbour" to true)) {
            val notice = notice(provider, updates)
            assertEquals("Your voice goes to $provider", Finished.text(CallWords.consentTitle(notice)))
            val paragraphs = listOf(
                "Your phone sends your voice to $provider, the provider you chose on your computer. If you turn on the camera, it sends video too.",
                if (updates) "$receives $provider can receive chat and board updates during the call." else receives,
                "Your computer keeps a temporary copy of the call text. The parts that reach the Fonso stay in the chat.",
            )
            assertEquals(paragraphs, CallWords.consentBody(notice).map { it.joinToString(" ", transform = Finished::text) })
        }
    }

    @Test
    fun `a call page and its notification and bar get their words`() {
        val out = FourthSupport()

        out.show("Title with name", CallWords.title(base))
        out.show("Title without name", CallWords.title(base.copy(name = null)))
        assertEquals("Juniper", Finished.text(CallWords.title(base)))
        out.show("Notice title", CallWords.noticeTitle(base))

        out.showTimed("Duration running", now, { moment -> CallWords.durationLine(base, moment) })
        assertEquals("Voice call · 1:24", Finished.text(CallWords.durationLine(base, now).words))
        out.show("Duration connecting", CallWords.durationLine(base.copy(state = CallState.Connecting), now).words)
        out.show("Duration over", CallWords.durationLine(base.copy(state = CallState.Over(CallWhy.HungUp, true)), now).words)
        assertEquals("Voice call", Finished.text(CallWords.durationLine(base.copy(state = CallState.Connecting), now).words))

        out.show("Bar null", CallWords.bar(null, now)?.words)
        out.showTimed("Bar running", now, { moment -> CallWords.bar(base, moment) })
        assertEquals("Juniper · 1:24", Finished.text(CallWords.bar(base, now)!!.words))
        out.show("Bar connecting", CallWords.bar(base.copy(state = CallState.Connecting), now)?.words)
        out.show("Bar over", CallWords.bar(base.copy(state = CallState.Over(CallWhy.HungUp, true)), now)?.words)
        assertEquals("Juniper · 1:24", Finished.text(CallWords.bar(base, now)!!.words))

        out.show("Notice connecting", CallWords.noticeText(base.copy(state = CallState.Connecting)))
        out.show("Notice running", CallWords.noticeText(base))
        out.show("Notice over", CallWords.noticeText(base.copy(state = CallState.Over(CallWhy.HungUp, true))))
        assertEquals("Voice call", Finished.text(CallWords.noticeText(base)))
        assertEquals("Connecting…", Finished.text(CallWords.noticeText(base.copy(state = CallState.Connecting))))
        out.show("Hang up label", CallWords.hangUpLabel())

        // Status on the running page.
        out.show("Status running idle", CallWords.status(base))
        out.show("Status connecting", CallWords.status(base.copy(state = CallState.Connecting)))
        out.show("Status connecting again", CallWords.status(base.copy(isConnectingAgain = true)))
        out.show("Status on hold", CallWords.status(base.copy(isOnHold = true)))
        out.show("Status doing lookup", CallWords.status(base.copy(doing = Doing.LookingUp)))
        out.show("Status doing passed on", CallWords.status(base.copy(doing = Doing.PassedOn)))
        out.show("Doing lookup direct", CallWords.doing(Doing.LookingUp, "Juniper"))
        out.show("Doing passed on direct", CallWords.doing(Doing.PassedOn, "Juniper"))
        out.show("Doing passed on no name", CallWords.doing(Doing.PassedOn, null))
        assertEquals("Passed to Juniper", Finished.text(CallWords.status(base.copy(doing = Doing.PassedOn))!!))

        // What was said and by whom.
        out.showLine("Said null", CallWords.said(base))
        out.showLine("Said person", CallWords.said(base.copy(said = Said(Side.Person, "Can you check the tide table?"))))
        out.showLine("Said Fon son", CallWords.saidLine(Said(Side.Fonso, "The high tide is at six.")))
        out.show("Speaker label person", CallWords.speakerLabel(base.copy(said = Said(Side.Person, "Hello"))))
        out.show("Speaker label Fon son", CallWords.speakerLabel(base.copy(said = Said(Side.Fonso, "Hi"))))
        assertNull(CallWords.speakerLabel(base))
        assertEquals("You", Finished.text(CallWords.speakerLabel(base.copy(said = Said(Side.Person, "Hi")))!!))
        assertEquals("Juniper", Finished.text(CallWords.speakerLabel(base.copy(said = Said(Side.Fonso, "Hi")))!!))

        // What a call has passed on.
        assertEquals("«The bench needs paint.»", Finished.text(CallWords.passedOn("The bench\nneeds paint. ")!!))
        assertNull(CallWords.passedOn(" \n"))
        out.show("Passed on", CallWords.passedOn("The bench needs paint."))

        // Buttons and mute.
        out.show("Mute false", CallWords.muteButton(false))
        out.show("Mute true", CallWords.muteButton(true))
        assertEquals("Mute", Finished.text(CallWords.muteButton(false)))
        assertEquals("Unmute", Finished.text(CallWords.muteButton(true)))
        out.show("Muted note false", CallWords.mutedNote(false))
        out.show("Muted note true", CallWords.mutedNote(true))

        // Camera.
        val cameras = listOf<CameraPage>(
            CameraPage.NotOffered, CameraPage.Off(null), CameraPage.Off(CameraTrouble.Denied),
            CameraPage.Off(CameraTrouble.Failed), CameraPage.Starting(Lens.Front), CameraPage.On(Lens.Back),
        )
        cameras.forEach { cam ->
            out.show("Camera button $cam", CallWords.cameraButton(cam))
            out.show("Camera note $cam", CallWords.cameraNote(cam))
        }
        CameraTrouble.values().forEach { t -> out.show("CameraTrouble $t", CallWords.cameraTrouble(t)) }
        Lens.values().forEach { lens ->
            out.show("Lens $lens", CallWords.lensName(lens))
            out.show("Turn from $lens", CallWords.turnCamera(lens))
        }

        // Buttons that stand on the call page.
        out.show("Speaker btn", CallWords.speakerLabelButton())
        out.show("Phone label", CallWords.phoneLabel())
        out.show("End label", CallWords.endLabel())
        out.show("Try again label", CallWords.tryAgainLabel())
        out.show("Close label", CallWords.closeLabel())
        out.show("Resume label", CallWords.resumeLabel())
        for (notice in listOf(notice("OpenAI", getsUpdates = true), notice("Google", getsUpdates = false))) {
            out.show("Consent title", CallWords.consentTitle(notice))
            CallWords.consentBody(notice).forEachIndexed { at, all -> all.forEach { out.show("Consent, paragraph ${at + 1}", it) } }
        }
        out.show("Consent, no", CallWords.consentNotNow())
        out.show("Consent, yes", CallWords.consentAgree())

        // Every Why of a call, with both wasRunning, with and without computer and name.
        val whys = listOf<CallWhy>(
            CallWhy.HungUp, CallWhy.ComputerEnded, CallWhy.ComputerForgot, CallWhy.ProviderLost,
            CallWhy.SoundFailed, CallWhy.Silence, CallWhy.OnHoldTooLong, CallWhy.TooLong,
            CallWhy.PermissionOver, CallWhy.Unpaired, CallWhy.SpendLimit(card = "el_1"), CallWhy.SpendLimit(card = null),
            CallWhy.SpendingNotChecked(unsettled = false), CallWhy.SpendingNotChecked(unsettled = true),
            CallWhy.ModelsWithdrawn, CallWhy.ModelsUnchecked, CallWhy.VoiceStaysHome, CallWhy.MicrophoneDenied,
            CallWhy.AndroidRefused, CallWhy.NoConnection, CallWhy.ComputerTooOld, CallWhy.CannotYet,
            CallWhy.NotNow, CallWhy.NotThisMoment, CallWhy.Moving, CallWhy.NotStored, CallWhy.CouldNotStart,
        )
        whys.forEach { why ->
            for (wasRunning in listOf(false, true)) {
                for (name in listOf<String?>("Juniper", null)) {
                    for (computer in listOf<ComputerName?>(studio, null)) {
                        out.show("Why ${why::class.simpleName} running=$wasRunning name=$name comp=${computer?.name}", CallWords.why(why, wasRunning, name, computer))
                        out.show("Why via page", CallWords.why(base.copy(name = name, state = CallState.Over(why, wasRunning))))
                    }
                }
            }
        }
        out.show("Why via page not over", CallWords.why(base))

        assertEquals("Call ended", Finished.text(CallWords.why(CallWhy.HungUp, true)))
        assertEquals("Couldn’t start the call", Finished.text(CallWords.why(CallWhy.CouldNotStart, false)))
        assertEquals(
            "Couldn’t start the call: a spending limit was reached. Approve the card, then call again.",
            Finished.text(CallWords.why(CallWhy.SpendLimit(card = "el_1"), false)),
        )
        assertEquals("Calls are off here: a setting keeps your voice on your devices.", Finished.text(CallWords.why(CallWhy.VoiceStaysHome, false)))
        assertEquals("Juniper can’t take calls right now. Try again in a moment.", Finished.text(CallWords.why(CallWhy.NotThisMoment, false, "Juniper")))
        assertEquals("Update CortexKit on studio", Finished.text(CallWords.why(CallWhy.ComputerTooOld, false, computer = studio)))

        // Varied names, moments and states together.
        for (seed in 1L..40L) {
            val page = base.copy(
                name = if (seed % 2 == 0L) "Grüße 東京" else null,
                isMuted = seed % 3 == 0L,
                isOnHold = seed % 5 == 0L,
                isConnectingAgain = seed % 7 == 0L,
                doing = if (seed % 4 == 0L) Doing.PassedOn else Doing.LookingUp,
                said = Said(if (seed % 2 == 0L) Side.Fonso else Side.Person, "Note for the day $seed"),
            )
            out.show("Varied call status $seed", CallWords.status(page, studio))
            out.showLine("Varied call said $seed", CallWords.said(page))
            out.showTimed("Varied call bar $seed", now, { m -> CallWords.bar(page, m) })
        }

        out.write("calls-story", "call_")
    }
}
