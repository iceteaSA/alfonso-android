package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.question.AgainAction
import io.cortexkit.alfonso.bridge.question.EarlierOutcome
import io.cortexkit.alfonso.bridge.question.Previous
import io.cortexkit.alfonso.bridge.question.ReopenedBy
import io.cortexkit.alfonso.bridge.question.Who
import org.junit.Assert.assertEquals
import org.junit.Test

class AgainWordsTest {
    @Test
    fun `the action and history say who asked`() {
        val fonso = Asker(FonsoId("one"), "Juniper", Face(null, null))
        val previous = Previous(ReopenedBy.Asker, null, null, EarlierOutcome.Dismissed)
        val cases = listOf(
            Who(fonso, false) to "Juniper",
            Who(null, false) to "The Fonso",
            Who(null, true) to "The worker",
            Who(fonso, true) to "Juniper’s worker",
        )
        for ((who, actor) in cases) {
            assertEquals("$actor waits for your new answer then. What is done already stays done.", Finished.text(AgainWords.explains(AgainAction.Open, who)))
            assertEquals("$actor opened this question again", Finished.text(checkNotNull(AgainWords.by(previous, who))))
        }
    }
}
