package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.makeup.PluginNote
import io.cortexkit.alfonso.bridge.makeup.PluginRow
import io.cortexkit.alfonso.bridge.programs.Bar
import io.cortexkit.alfonso.bridge.programs.FailedWhy
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.bridge.quotas.Age
import io.cortexkit.alfonso.bridge.quotas.WhyNoReading
import io.cortexkit.alfonso.bridge.secrets.At
import io.cortexkit.alfonso.bridge.secrets.Saving
import io.cortexkit.alfonso.bridge.secrets.SecretKind
import io.cortexkit.alfonso.bridge.secrets.Why
import io.cortexkit.alfonso.bridge.signins.ChangeKind
import io.cortexkit.alfonso.bridge.signins.ChangeState
import io.cortexkit.alfonso.bridge.signins.Changing
import io.cortexkit.alfonso.bridge.signins.NotDone
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test

/** Sentences that the core's newer facts bring, checked against the wording approved for both phones. */
class ProgramKeyMoveWordsTest {
    private val studio = ComputerName("Studio", null)

    @Test
    fun `a program that isn't ready names itself and its button`() {
        val words = ProgramWords(studio)
        fun line(says: Says, kind: InstallKind = InstallKind.Install, button: OpenWith? = null) = Line(ComputerKey("studio"), Program.OpenCode, says, kind, button, null, null)

        val missing = line(Says.Missing, button = OpenWith.Install)
        assertEquals("Needs OpenCode 2, which isn’t on Studio.", Finished.text(words.line(missing)))
        assertEquals("Install…", Finished.text(words.open(missing.button!!)))

        val found = line(Says.Found, InstallKind.SetUp("1.2.3"), OpenWith.SetUp)
        assertEquals("Needs OpenCode 2, and yours on Studio isn’t set up for CortexKit yet.", Finished.text(words.line(found)))
        assertEquals("Set up…", Finished.text(words.open(found.button!!)))

        val installing = line(Says.Installing(Bar.Starting))
        assertEquals("Installing OpenCode 2…", Finished.text(words.line(installing)))
        assertNull(installing.button)

        val broken = line(Says.Broken("0.9", io.cortexkit.alfonso.bridge.programs.TheirWords("exit status 1")), button = OpenWith.Install)
        assertEquals("Needs OpenCode 2, and the copy on Studio doesn’t work.", Finished.text(words.line(broken)))
        assertEquals("Install…", Finished.text(words.open(broken.button!!)))

        val failed = line(Says.Failed(FailedWhy.Download), button = OpenWith.TryAgain)
        assertEquals("OpenCode 2 couldn’t be installed", Finished.text(words.line(failed)))
        assertEquals("Try again…", Finished.text(words.open(failed.button!!)))

        val switchedOff = line(Says.SwitchedOff(null))
        assertNull(switchedOff.button)
        assertEquals("OpenCode 2 is switched off on Studio", Finished.text(SetupWords.noModels(ModelsWhy.Program(switchedOff), "OpenCode 2", studio)))

        assertEquals("OpenCode 2 is still starting. Its models show in a few minutes.", Finished.text(SetupWords.noModels(ModelsWhy.Pending, "OpenCode 2", studio)))
        assertEquals("No sign-in or key on Studio works with OpenCode 2. Add one there, or sign in again.", Finished.text(SetupWords.noModels(ModelsWhy.NoLoginFits, "OpenCode 2", studio)))
        assertEquals("The model settings on Studio leave no model for OpenCode 2. Change them there.", Finished.text(SetupWords.noModels(ModelsWhy.SwitchedOff, "OpenCode 2", studio)))
        assertEquals(
            "AI Model Routing on Studio isn’t allowed to see some of the saved keys. Allow it on that computer, in the settings of AI Model Routing.",
            Finished.text(SetupWords.noModels(ModelsWhy.KeysWithheld, "OpenCode 2", studio)),
        )
    }

    @Test
    fun `a shared plugin that can't be revoked everywhere says so below its row`() {
        val words = MakeupWords("Juniper", studio)
        fun plugin(note: PluginNote) = words.plugin(PluginRow("@x/drive", "Drive", true, true, true, false, false, null, note))

        assertEquals(listOf("Studio can’t revoke this on all computers. Revoke it on each computer instead."), plugin(PluginNote.CannotRevokeAll).map { Finished.text(it)!! })
        assertEquals(listOf("Studio couldn’t tell which permission was meant, so nothing was revoked."), plugin(PluginNote.UnclearRevokeTarget).map { Finished.text(it)!! })
    }

    @Test
    fun `a quota's own reason stands without broken or sign in again`() {
        val words = QuotaWords({ studio }, utc)
        val age = Age.NoReading(WhyNoReading.Says("Two keys are stored for this provider. Keep one of them."))
        assertEquals("Two keys are stored for this provider. Keep one of them.", Finished.text(words.whyNot(age)!!))
        val line = Finished.text(words.age(age, 0)!!.words)
        assertEquals("No reading · Two keys are stored for this provider. Keep one of them.", line)
        assertFalse(line.contains("sign-in is broken"))
        assertFalse(line.contains("Sign in again"))
    }

    @Test
    fun `media choice uses the approved sentence with the computer unnamed`() {
        assertEquals("Voice and media can’t use this key until you allow it on the computer.", Finished.text(say(R.string.secret_service_media_choice)))
    }

    @Test
    fun `sync switched off says the vault's sentence or today's one, without try again`() {
        val signIn = SignInWords(utc)
        val disabled = Changing(ChangeKind.Delete, ChangeState.NotDone(NotDone.SyncDisabled("Turn on secret sharing first.")))
        assertEquals("Turn on secret sharing first.", Finished.text(signIn.change(disabled, "Key", null)))
        val noMessage = Changing(ChangeKind.Delete, ChangeState.NotDone(NotDone.SyncDisabled(null)))
        assertEquals("The vault refused this.", Finished.text(signIn.change(noMessage, "Key", null)))

        val words = SecretWords({ ComputerName("Studio", null) }, { null })
        val saving = Saving.Editing(Why.SyncDisabled("Turn on secret sharing first."))
        val heading = words.saving(saving, At(ComputerKey("k"), "studio"), SecretKind.Key)!!
        assertEquals("Turn on secret sharing first.", Finished.text(heading.title))
        assertFalse(heading.text?.let { Finished.text(it) }.orEmpty().contains("Try again"))

        // Even a saved state that offered to wait never offers "Try again" for a switched-off sync.
        val waits = words.saving(Saving.Waits(Why.SyncDisabled(null)), At(ComputerKey("k"), "studio"), SecretKind.Key)!!
        assertNull(waits.text)
    }
}
