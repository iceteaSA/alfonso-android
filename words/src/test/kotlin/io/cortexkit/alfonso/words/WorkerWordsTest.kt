package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.worker.Loss
import io.cortexkit.alfonso.bridge.worker.Notice
import io.cortexkit.alfonso.bridge.worker.State
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class WorkerWordsTest {
    @Test
    fun `a stop question names only the kinds of loss that are known`() {
        assertNull(WorkerWords.loss(Loss(0, false)))
        assertEquals("What it hasn’t handed over yet may be lost.", said(WorkerWords.loss(null)))
        assertEquals("This is lost: files that aren’t committed yet.", said(WorkerWords.loss(Loss(0, true))))
        assertEquals("This is lost: 1 commit that is only in its own copy of the project.", said(WorkerWords.loss(Loss(1, false))))
        assertEquals("This is lost: 2 commits that are only in its own copy of the project, and files that aren’t committed yet.", said(WorkerWords.loss(Loss(2, true))))
        assertEquals(listOf("2 commits", "files that aren’t committed yet"), WorkerWords.lossesToMark(Loss(2, true)).map(::said))
    }

    @Test
    fun `the phone says what it knows about a pause or a refusal`() {
        assertEquals("Paused by Juniper", said(WorkerWords.state(State.PausedByFonso, "Juniper")))
        assertEquals("Waits until an account has room", said(WorkerWords.state(State.WaitsForAccount, null)))
        assertEquals("This is one step of a larger plan, and the plan is paused. It goes on when Juniper resumes the plan.",
            said(WorkerWords.notice(Notice.CampaignPaused, "Juniper", null)))
        assertEquals("Studio refused it.", said(WorkerWords.notice(Notice.Refused("future_failure"), null, ComputerName("Studio", null))))
    }

    private fun said(sentence: Sentence?): String = Finished.text(checkNotNull(sentence))
}
