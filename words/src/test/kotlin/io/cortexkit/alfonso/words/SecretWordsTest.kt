package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.approvals.legacy.ApprovalWords

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.approval.Place
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.MemberComputer
import io.cortexkit.alfonso.bridge.secrets.At
import io.cortexkit.alfonso.bridge.secrets.Holder
import io.cortexkit.alfonso.bridge.secrets.Lasts
import io.cortexkit.alfonso.bridge.secrets.ReportedComputer
import io.cortexkit.alfonso.bridge.secrets.ReportedBy
import io.cortexkit.alfonso.bridge.secrets.ReportedScope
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

    @Test
    fun `a report says who reports it, and how far it reaches`() {
        fun by(name: String?, mark: String?, paired: ComputerKey? = null) = ReportedBy(ReportedComputer(MemberComputer("fed-computer:3333cccc3333cccc3333cccc3333cccc", paired, name), mark), emptyList())
        fun said(by: ReportedBy) = Finished.text(words.reportedBy(by))
        assertEquals("Reported by Laptop", said(by("Laptop", null)))
        assertEquals("A computer that isn’t paired here", Finished.text(words.notPaired(by("Laptop", null))!!))
        assertEquals(null, words.notPaired(by("Laptop", null, ComputerKey("k"))))
        // Two called the same, and one called nothing, are told apart by the end of the fingerprint.
        assertEquals("Reported by Laptop · 3333cccc", said(by("Laptop", "3333cccc")))
        assertEquals("Reported by Unnamed computer · 3333cccc", said(by(null, "3333cccc")))

        fun details(scope: ReportedScope, holder: Holder) = Finished.text(words.details(scope, holder, 0).words)
        val fonso = Holder.Fonso(FonsoId("cedar"), false)
        val flow = Holder.Automation("deploy", 2)
        assertEquals("Sign-in · For an hour · Ends in 43 min", details(ReportedScope(Lasts.Hour, 43 * MINUTE + 1, emptyList(), true, null, null), fonso))
        assertEquals("Version 2 · GET only", details(ReportedScope(Lasts.Version, null, listOf("GET"), false, null, null), flow))
        assertEquals("Version 2 · GET only · studio-install", details(ReportedScope(Lasts.Version, null, listOf("GET"), false, null, "studio-install"), flow))
        // The version tells two of them apart, however long they last.
        assertEquals("Version 2 · Until revoked", details(ReportedScope(Lasts.UntilRevoked, null, emptyList(), false, null, null), flow))
    }
}
