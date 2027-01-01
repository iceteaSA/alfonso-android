package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.GoTo
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.PermissionsFacts
import io.cortexkit.alfonso.bridge.PermissionsForm
import io.cortexkit.alfonso.bridge.PermissionsFound
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.PermissionsWords
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.HolderPage
import io.cortexkit.alfonso.bridge.permissions.HolderRow
import io.cortexkit.alfonso.bridge.permissions.Page
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.SettingsPage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Test

/** The list and the holders share one page of the core, and each of them has to show its own form of it. */
class PermissionsPagesTest {
    private val sent = ArrayList<Kind>()
    private val pages = PermissionsPages { sent += it; 0 }

    private val juniper = HolderKey.Fonso(FonsoId("juniper"))
    private val list = Destination.Permissions()
    private val holder = Destination.Permissions(juniper)
    private val other = Destination.Settings(SettingsPage.All)

    private val words = PermissionsWords(null, null, emptyList(), emptyList(), emptyList(), Sentence(Language.English, emptyList()), null)
    private fun page(number: Long, shown: PermissionsShown) = PermissionsPages.Made(number, PermissionsFacts(shown, words, null, null, emptyList(), emptyList(), null, emptyList()))
    private fun all(number: Long) = page(number, PermissionsShown.Holders(Page(emptyList(), false, null, emptyList(), emptyList(), emptyList())))
    private fun one(number: Long) = page(number, PermissionsShown.Holder(HolderPage(HolderRow(juniper, "Juniper", false, 0), emptyList(), null, emptyList(), emptyList(), null, emptyList())))
    private fun found(number: Long, text: String) = page(number, PermissionsShown.Search(PermissionsFound(text, emptyList(), null, emptyList(), emptyList())))

    /** The form that the core is asked for, and on which page. */
    private fun asks(place: Destination.Permissions, page: PermissionsPages.Made?): Pair<Long, PermissionsForm>? {
        sent.clear()
        pages.looks(place, page)
        val input = sent.singleOrNull() as? Kind.OnPage ?: return null
        return input.page to ((input.input as PageInput.Permissions).what as OnPermissions.Look).form
    }

    @Test
    fun `the core opens the list and a holder with one command, so nothing is read again between them`() = assertEquals(needs(list), needs(holder))

    @Test
    fun `the history is the other tab of the list, and nothing is read again on the way back from it`() {
        val history = Destination.History(null)
        assertEquals("nothing moves when one turns into the other", list.name, history.name)
        assertNotEquals("the history of one Fonso is a page of its own", list.name, Destination.History(FonsoId("juniper")).name)
        assertEquals(needs(list), needs(history).filterIsInstance<Needs.OfCore>())
        pages.follows(listOf(list))
        val first = all(1)
        pages.on(list, first)
        pages.follows(listOf(history))
        pages.follows(listOf(list))
        assertSame("it isn't taken for the page of an earlier visit", first, pages.on(list, first))
    }

    @Test
    fun `a holder asks for its form, and the list keeps what stood on it`() {
        pages.follows(listOf(list))
        val first = all(1)
        assertSame(first, pages.on(list, first))
        assertNull("it has its form already", asks(list, first))

        pages.follows(listOf(list, holder))
        assertNull("nothing of the holder is known", pages.on(holder, first))
        assertEquals(1L to PermissionsForm.Holder(juniper), asks(holder, first))
        val its = one(1)
        assertSame(its, pages.on(holder, its))
        assertSame("still seen while the other one slides over it", first, pages.on(list, its))
        assertNull(asks(holder, its))
    }

    @Test
    fun `whoever comes back finds the search, also after another area`() {
        pages.follows(listOf(list))
        pages.on(list, all(1))
        val search = found(1, "printer")
        pages.on(list, search)
        pages.follows(listOf(list, holder))
        pages.on(holder, one(1))
        pages.follows(listOf(list))
        assertEquals(1L to PermissionsForm.Search("printer"), asks(list, one(1)))

        // The core had another page of its own on top, and begins this one anew.
        pages.follows(listOf(list, other))
        pages.follows(listOf(list))
        assertSame("the whole list isn't seen in between", search, pages.on(list, all(2)))
        assertEquals(2L to PermissionsForm.Search("printer"), asks(list, all(2)))
        val again = found(2, "printer")
        assertSame(again, pages.on(list, again))

        val emptied = all(2)
        assertSame("the person has emptied the field", emptied, pages.on(list, emptied))
        assertNull(asks(list, emptied))
    }

    @Test
    fun `nobody sees the page of an earlier visit`() {
        pages.follows(listOf(list))
        val before = all(1)
        pages.on(list, before)
        pages.follows(emptyList())
        assertSame("it's still seen while it moves away", before, pages.on(list, before))

        pages.follows(listOf(list))
        assertNull(pages.on(list, before))
        assertNull("and it's asked for nothing", asks(holder, before))
        val new = all(2)
        assertSame(new, pages.on(list, new))
    }

    /** The core can be faster than the screen. */
    @Test
    fun `a new page that is there before the screen isn't taken for an old one`() {
        pages.follows(listOf(list))
        pages.on(list, all(1))
        pages.follows(emptyList())
        val new = all(2)
        pages.follows(listOf(list))
        assertSame(new, pages.on(list, new))
    }

    @Test
    fun `a rule that another area names leads to its question`() {
        val rule = pageOf(GoTo.Removal(ComputerKey("home"), "plexus", "rule_1"))
        assertEquals(Destination.Removal(ComputerKey("home"), "plexus", "rule_1"), rule)
        val form = PermissionsForm.Removal(ComputerKey("home"), "plexus", "rule_1")
        assertEquals(listOf(Needs.OfCore(Kind.Open(OpenPage.Permissions(form)))), needs(rule!!))
    }

    private fun question(number: Long, asking: Asking?) = PermissionsPages.Made(number, PermissionsFacts(PermissionsShown.Question, words, asking, null, emptyList(), emptyList(), null, emptyList()))

    /** A question that is over closes its sheet, so the last page of the one before would close the next one before it has asked anything. */
    @Test
    fun `a question isn't taken for the one before`() {
        val first = Destination.Removal(ComputerKey("home"), "plexus", "rule_1")
        val second = first.copy(id = "rule_2")
        pages.follows(listOf(other, first))
        assertNull("the core still has another page", pages.question(all(1)))
        val asked = question(2, Asking.Reading)
        assertSame(asked, pages.question(asked))
        val over = question(2, null)
        assertSame(over, pages.question(over))

        for (next in listOf(second, first)) {
            pages.follows(listOf(other))
            assertNull("nobody asks", pages.question(over))
            pages.follows(listOf(other, next))
            assertNull(pages.question(over))
        }
        val new = question(3, Asking.Reading)
        assertSame(new, pages.question(new))
    }

    @Test
    fun `the list below a question keeps what stood on it`() {
        pages.follows(listOf(list))
        val before = all(1)
        pages.on(list, before)
        pages.follows(listOf(list, other, Destination.Removal(ComputerKey("home"), "plexus", "rule_1")))
        val asked = question(2, Asking.Reading)
        assertSame(asked, pages.question(asked))
        assertSame(before, pages.on(list, asked))
        pages.follows(listOf(list))
        val new = all(3)
        assertSame(new, pages.on(list, new))
    }
}
