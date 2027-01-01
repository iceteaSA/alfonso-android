package io.cortexkit.alfonso.ui

import org.junit.Assert.assertEquals
import org.junit.Test

/** An email address that stands alone. How a long one looks, the pictures of Mail show. */
class AddressTest {
    @Test
    fun `a long one loses its middle and keeps both ends`() {
        assertEquals("abc…ij", withoutMiddle("abcdefghij", 5))
        assertEquals("ab…ij", withoutMiddle("abcdefghij", 4))
    }

    @Test
    fun `it can break behind its signs, and nobody hears them`() {
        val address = address(own("bo@example.org"))
        assertEquals("bo@\u200Bexample.\u200Borg", address.shown)
        assertEquals("bo@example.org", address.said)
    }
}
