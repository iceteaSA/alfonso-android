package io.cortexkit.alfonso.ui

import org.junit.Assert.assertEquals
import org.junit.Test

class SpeaksIntoTest {
    @Test
    fun `the cursor stands behind the words that came at its place`() {
        val old = "Hi 👋 there"
        assertEquals(18, behindWhatCame(old, 5, "Hi 👋 good morning there"))
        assertEquals("also when they are the same as those behind them", 11, behindWhatCame(old, 5, "Hi 👋 there there"))
        assertEquals("at the end", 24, behindWhatCame(old, old.length, "Hi 👋 there good morning"))
    }

    @Test
    fun `in another text it stands at the end`() {
        assertEquals(3, behindWhatCame("Tuesday", 3, "Fri"))
        assertEquals(0, behindWhatCame("Tuesday", 3, ""))
        assertEquals(12, behindWhatCame("Tuesday", 3, "Tomorrow, no"))
    }
}
