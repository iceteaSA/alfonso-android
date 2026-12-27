package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.words.Misled
import io.cortexkit.alfonso.bridge.words.Target
import org.junit.Assert.assertEquals
import org.junit.Test

/** What the door in `app/` lets through to `Exchange.follow`, without an Android phone. */
class LinksInTextsTest {
    private val displayAddress = "https://tickets.elsewhere.example/login?next=%2Fferry"
    private val target = Target.Web(
        "https://tickets.elsewhere.example/original?ticket=1",
        Misled("ferry.harbour.example", "tickets.elsewhere.example", displayAddress),
    )

    @Test
    fun `a misleading link opens nothing before Open, and Open opens its original address`() {
        val opened = ArrayList<String>()
        val door = LinksInTexts { opened += it }

        door.open(target)
        assertEquals("nothing opens on the tap itself", emptyList<String>(), opened)
        assertEquals(target, door.asked.value)
        door.open(target)
        assertEquals("even more taps of the same link don't open it", emptyList<String>(), opened)

        door.openAnyway()
        assertEquals(listOf("https://tickets.elsewhere.example/original?ticket=1"), opened)
        assertEquals("never the address for reading", false, opened.contains(displayAddress))
        assertEquals(null, door.asked.value)

        door.openAnyway()
        assertEquals("a second press after it closed opens nothing more", 1, opened.size)
    }

    @Test
    fun `Cancel opens nothing`() {
        val opened = ArrayList<String>()
        val door = LinksInTexts { opened += it }
        repeat(2) {
            door.open(target)
            door.cancel()
            assertEquals(emptyList<String>(), opened)
            assertEquals(null, door.asked.value)
        }
    }

    @Test
    fun `the question about a link is still there after the phone was turned`() {
        val opened = ArrayList<String>()
        val door = LinksInTexts { opened += it }
        door.open(target)

        door.leaves(isChangingConfigurations = true)

        assertEquals(target, door.asked.value)
        assertEquals(emptyList<String>(), opened)
        door.leaves(isChangingConfigurations = false)
        assertEquals(null, door.asked.value)
        assertEquals(emptyList<String>(), opened)
    }

    @Test
    fun `a link whose words match where it leads opens without a question`() {
        val opened = ArrayList<String>()
        val door = LinksInTexts { opened += it }
        door.open(Target.Web("https://ferry.harbour.example/times", null))
        assertEquals(listOf("https://ferry.harbour.example/times"), opened)
        assertEquals(null, door.asked.value)
    }
}
