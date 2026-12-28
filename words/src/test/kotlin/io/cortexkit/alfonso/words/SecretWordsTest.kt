package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.approvals.legacy.ApprovalWords

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.approval.Place
import io.cortexkit.alfonso.bridge.secrets.At
import io.cortexkit.alfonso.bridge.secrets.Saving
import io.cortexkit.alfonso.bridge.secrets.SecretKind
import io.cortexkit.alfonso.bridge.secrets.Why
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class SecretWordsTest {
    private val words = SecretWords({ null }, { null })
    private val studio = At(ComputerKey("k"), "studio")

    @Test
    fun `the sealed field names the service when it can be read`() {
        assertEquals("Sealed on this phone. Only Agent Foundational Toolkit on studio can open it.", Finished.text(ApprovalWords.sealedFor("Agent\nFoundational Toolkit", Place.On("studio"))))
        assertEquals("Sealed on this phone. Only studio can open it.", Finished.text(ApprovalWords.sealedFor(null, Place.On("studio"))))
        assertEquals("Sealed on this phone. Only studio can open it.", Finished.text(ApprovalWords.sealedFor("\u202e", Place.On("studio"))))
    }

    private fun said(saving: Saving, kind: SecretKind?) = Finished.text(words.saving(saving, studio, kind))!!

    /** The computer types both of them somewhere, so whoever saves one has typed no key. */
    @Test
    fun `a login and a password for sudo are never called a key`() {
        val refused = Saving.Editing(Why.Refused)
        assertEquals("The vault didn’t accept one of these fields. | The secret was cleared from this screen, so type it again.", said(refused, SecretKind.Login))
        assertEquals("studio didn’t answer. Try again. | Try again sends the same sealed secret. Start over to change anything; you’ll type it again.", said(Saving.Waits(Why.NoAnswer), SecretKind.Sudo))
        for (why in listOf(Why.NoAnswer, Why.NotReached, Why.Refused, Why.NoKeyToSeal, Why.NotWritten, Why.NameTaken, Why.TooLong)) {
            for (kind in listOf(SecretKind.Login, SecretKind.Sudo)) for (saving in listOf(Saving.Editing(why), Saving.Waits(why))) {
                val text = said(saving, kind)
                assertFalse("$kind, $saving: $text", Regex("\\bkeys?\\b").containsMatchIn(text))
            }
        }
        // A service's own page passes no kind, and what it asks for is a key.
        for (kind in listOf(SecretKind.Key, null)) assertEquals("The key was cleared from this screen, so type it again.", said(refused, kind).substringAfter(" | "))
    }
}
