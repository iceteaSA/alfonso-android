package io.cortexkit.alfonso.words

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/** `strings.xml` and `from-the-iphone.json` say the same, in both directions. */
class ListTest {
    private class Entry(val key: String, val quantity: String?, val file: String?, val iphone: String?, val same: Boolean, val why: String?)

    private val list: List<Entry> = File(System.getProperty("alfonso.list")!!).readLines().filter { it.trimStart().startsWith("{") }.map { line ->
        val values = VALUE.findAll(line).associate { it.groupValues[1] to it.groupValues[2] }
        fun text(name: String) = values[name]?.takeIf { it != "null" }?.removeSurrounding("\"")?.replace("\\\"", "\"")?.replace("\\\\", "\\")
        Entry(text("key")!!, text("quantity"), text("file"), text("iphone"), values.getValue("same").toBooleanStrict(), text("why"))
    }

    @Test
    fun `every sentence is in the list, and everything in the list is a sentence`() {
        assertTrue("the list is empty", list.size > 500)
        assertEquals(Finished.all.keys, list.map { it.key to it.quantity }.toSet())
        assertEquals("one is there twice", list.size, list.distinctBy { it.key to it.quantity }.size)
    }

    @Test
    fun `same is said where both are the same, and everywhere else there is a reason`() {
        for (entry in list) {
            val ours = Finished.all.getValue(entry.key to entry.quantity)
            assertEquals("${entry.key}: a sentence of the iPhone is in one of its files", entry.file == null, entry.iphone == null)
            assertEquals(entry.key, entry.iphone != null && places(ours, OUR_PLACE) == places(entry.iphone, ITS_PLACE), entry.same)
            assertEquals("${entry.key}: a reason is there where they differ", entry.same, entry.why == null)
        }
    }

    /**
     * These areas have their sentences from the core, in every language. What is left of them here is said by Android alone or by other pages, too. A
     * second copy would soon say something else.
     */
    @Test
    fun `an area with the sentences of the core has no copy of them`() {
        val left = LEFT.trim().split(Regex("\\s+")).toSortedSet()
        fun its(keys: Collection<String>) = keys.filter { key -> AREAS.any(key::startsWith) }.toSortedSet()
        assertEquals("strings.xml", left, its(Finished.all.keys.map { it.first }))
        assertEquals("the list", left, its(list.map { it.key }))
        val words = File(System.getProperty("alfonso.sentences")!!).parentFile.parentFile.parentFile.parentFile
        val languages = File(words, "debug/res").listFiles().orEmpty().filter { it.name.startsWith("values-") }
        assertTrue("no other language was found", languages.size > 3)
        for (language in languages) {
            val keys = NAME.findAll(File(language, "strings.xml").readText()).map { it.groupValues[1] }.toList()
            assertEquals(language.name, emptySet<String>(), its(keys) - left)
        }
    }

    @Test
    fun `no sentence has a word that we don't use`() {
        for ((key, text) in Finished.all) {
            assertFalse("$key: $text", Finished.FORBIDDEN.containsMatchIn(OUR_PLACE.replace(text, "…")))
            assertEquals("$key begins or ends with a space", text.trim(), text)
        }
    }

    /**
     * The sentence with its places numbered in the order in which they come, because each side has names of its own for them. The iPhone
     * has both forms of the apostrophe, and we have only the typographic one, so that isn't a difference.
     */
    private fun places(text: String, place: Regex): String {
        val seen = ArrayList<String>()
        return place.replace(text.replace('\'', '’')) {
            val name = it.groupValues[1]
            if (name !in seen) seen += name
            "<${seen.indexOf(name)}>"
        }
    }

    private companion object {
        val AREAS = listOf("perm_", "history_", "folders_")
        val NAME = Regex("""<(?:string|plurals) name="(\w+)"""")
        const val LEFT = """
            perm_unknown_fonso perm_flows perm_checked_now perm_checked_minutes perm_checked_hours perm_checked_days perm_not_since
            perm_reading perm_stopped_by_other perm_revoke perm_revoking perm_revoked perm_not_known perm_not_verified perm_changed
            perm_not_revoked perm_state_on perm_state_replaced perm_state_other perm_note_not_yet perm_ask_must_ask
            perm_ask_must_ask_with_workers perm_ask_must_ask_unknown perm_ask_must_ask_with_workers_unknown perm_ask_must_ask_worker
            perm_ask_must_ask_worker_unknown perm_ask_must_ask_something perm_ask_cant_sign perm_ask_changed perm_ask_no_answer
            perm_all_computers perm_only_on folders_title folders_workspaces folders_projects folders_checking history_over
            history_more history_allowed_now history_title history_all_fonsos history_answer history_show_all history_delete_ask
            perm_sheet_confirm perm_sheet_confirm_many perm_sheet_on perm_sheet_on_and_more
            perm_sheet_whole_confirm perm_sheet_some perm_sheet_again_yes perm_sheet_not_signed perm_says perm_here_not_accepted
            perm_scroll_revoke perm_choose_again perm_sheet_none
        """
        val VALUE = Regex(""""(\w+)": ("(?:[^"\\]|\\.)*"|null|true|false)""")
        val OUR_PLACE = Regex("""%(\d+)\$[sd]""")
        val ITS_PLACE = Regex("""\{(\w+)\}""")
    }
}
