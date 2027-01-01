package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.alerts.ApprovalKind
import io.cortexkit.alfonso.bridge.alerts.Asker
import io.cortexkit.alfonso.bridge.alerts.Fixed
import org.junit.Assert.assertEquals
import org.junit.Test

class AlertWordsTest {
    @Test
    fun `fixed alerts use whole resource sentences and keep their English wording`() {
        fun text(one: Fixed) = fixedAlert(one,
            { id, with -> Finished.write(Sentence(id, null, with.map { Filling.Exact(it) })) },
            { id, count, with -> Finished.write(Sentence(id, count, with.map { Filling.Exact(it) })) },
        )
        val words = listOf(
            Fixed.App to "Alfonso", Fixed.Security to "A security action is waiting for review", Fixed.Decision to "A decision needs you",
            Fixed.ComputerAdded to "A computer was added to your account",
            Fixed.Update to "An ask has an update", Fixed.Mention to "You were mentioned in a room", Fixed.Notice to "You have a new notice",
            Fixed.Notices to "You have new notices", Fixed.Confirmation to "A confirmation is waiting", Fixed.Something to "Something new in Alfonso",
            Fixed.InRoom("Mila", "Harbour") to "Mila in Harbour", Fixed.OnQuestion("Where?", "In the shop") to "On “Where?”: In the shop",
            Fixed.AForm("Papers", 1, false) to "Papers · 1 question", Fixed.AForm("Papers", 3, false) to "Papers · 3 questions",
            Fixed.AForm("Papers", 1, true) to "Papers · 1 new question", Fixed.AForm("Papers", 3, true) to "Papers · 3 new questions",
            Fixed.Repository(null) to "Approve a repository", Fixed.Repository("Mila") to "Approve a repository for Mila",
            Fixed.Settings to "Approve a settings change",
            Fixed.EscapeBy(Asker.Worker("Mila")) to "A worker of Mila asks to run a command outside its sandbox",
            Fixed.EscapeBy(Asker.Worker(null)) to "A worker asks to run a command outside its sandbox",
            Fixed.EscapeBy(Asker.Fonso("Mila")) to "Mila asks to run a command outside its sandbox",
            Fixed.EscapeBy(Asker.Fonso(null)) to "A Fonso asks to run a command outside its sandbox",
            Fixed.Approve(ApprovalKind.Secret, "A sign-in") to "Approve secret use\nA sign-in",
            Fixed.Approve(ApprovalKind.Automation, null) to "Approve an automation install",
            Fixed.Approve(ApprovalKind.View, null) to "Approve a view",
            Fixed.Approve(ApprovalKind.OnThisPhone, null) to "Approve on this phone",
            Fixed.Approve(ApprovalKind.Other, null) to "Approval needed",
            Fixed.Replied("plan.md", 1) to "Replied to your note on plan.md", Fixed.Replied("plan.md", 2) to "Replied to 2 notes on plan.md",
            Fixed.UnsentTo("Mila") to "Your message to Mila couldn’t be sent", Fixed.UnsentTo(null) to "Your message to Alfonso couldn’t be sent",
        )
        for ((fixed, expected) in words) assertEquals(expected, text(fixed))
        val names = listOf("Juniper", "Cedar")
        val forms = listOf("." to emptyList(), " from Juniper." to names.take(1), " from Juniper and Cedar." to names, " from Juniper, Cedar and others." to names)
        for ((at, form) in forms.withIndex()) {
            val (from, senders) = form
            assertEquals("1 notice$from", text(Fixed.NoticesFrom(1, senders, at == 3)))
            assertEquals("2 notices$from", text(Fixed.NoticesFrom(2, senders, at == 3)))
        }
    }
}
