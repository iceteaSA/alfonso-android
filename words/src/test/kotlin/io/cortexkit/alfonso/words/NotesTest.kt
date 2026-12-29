package io.cortexkit.alfonso.words

import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Test
import org.w3c.dom.Comment
import org.w3c.dom.Document
import org.w3c.dom.Element
import org.w3c.dom.Node
import org.w3c.dom.NodeList

/**
 * Whether somebody who has never seen the app could translate `strings.xml`: each place says what the app puts in, a short label says what
 * it is, and each sentence belongs to one area. How these are written stands at the top of the file.
 */
class NotesTest {
    @Test
    fun `a translator learns everything from the sentences and their notes`() {
        for (file in listOf("alfonso.sentences", "alfonso.pageSentences")) {
            val document = factory.newDocumentBuilder().parse(File(System.getProperty(file)!!))
            assertEquals("", missing(document).joinToString("\n"))
        }
    }

    @Test
    fun `each thing that can be missing is found`() {
        val good = """<!-- [home] The first page. --><!-- Button. --><string name="a">Open</string>
            <string name="b">Waiting a while for <x:g id="computer" example="Studio">%1${'$'}s</x:g></string>
            <string name="c" translatable="false"><x:g id="first" example="a">%1${'$'}s</x:g> · <x:g id="second" example="b">%2${'$'}s</x:g></string>"""
        assertEquals(emptyList<String>(), of(good))
        assertEquals(listOf("a: is in no area"), of("""<!-- Button. --><string name="a">Open</string>"""))
        assertEquals(listOf("a: is there twice"), of("$good<!-- [other] Another page. --><!-- Button. --><string name=\"a\">Open</string>"))
        assertEquals(listOf("d: a short label without a note"), of("""$good<string name="d">Open it now</string>"""))
        assertEquals(listOf("d: a short label without a note"), of("""$good<!-- Not for translators: a hint. --><string name="d">Open</string>"""))
        assertEquals(listOf("d: a short label without a note"), of("""$good<plurals name="d"><item quantity="one">One file</item><item quantity="other">Many files</item></plurals>"""))
        assertEquals(listOf("d: only places and signs, so it isn't for translators, or a note says which signs a language has of its own"), of("""$good<string name="d">“<x:g id="name" example="a">%1${'$'}s</x:g>”</string>"""))
        assertEquals(listOf("d: %1${'$'}s has no name"), of("""$good<string name="d">Waiting a while for %1${'$'}s</string>"""))
        assertEquals(listOf("d: %1${'$'}s has no name"), of("""$good<string name="d">Waiting a while for <x:g example="a">%1${'$'}s</x:g></string>"""))
        assertEquals(listOf("d: %1${'$'}s has no example"), of("""$good<string name="d">Waiting a while for <x:g id="name">%1${'$'}s</x:g></string>"""))
        assertEquals(
            listOf("d: two things are called computer"),
            of("""$good<string name="d">It moves from <x:g id="computer" example="Studio">%1${'$'}s</x:g> to <x:g id="computer" example="Attic">%2${'$'}s</x:g></string>"""),
        )
    }

    private fun of(sentences: String): List<String> =
        missing(factory.newDocumentBuilder().parse("""<resources xmlns:x="$XLIFF">$sentences</resources>""".byteInputStream()))

    private fun missing(document: Document): List<String> {
        val found = mutableListOf<String>()
        val seen = HashSet<String>()
        var area: String? = null
        var note = false
        for (node in document.documentElement.childNodes.all()) {
            if (node is Comment) {
                val text = node.data.trim()
                val start = AREA.find(text)
                if (start != null) area = start.groupValues[1] else if (!text.startsWith("Not for translators:")) note = true
            }
            if (node !is Element) continue
            val key = node.getAttribute("name")
            val hasNote = note
            note = false
            if (!seen.add(key)) found += "$key: is there twice"
            // It says which language the file is in, and nobody reads it.
            if (key == "app_language") continue
            if (area == null) found += "$key: is in no area"
            val forms = if (node.tagName == "plurals") node.childNodes.all().filterIsInstance<Element>() else listOf(node)
            found += forms.flatMap(::places).distinct().map { "$key: $it" }
            if (hasNote || node.getAttribute("translatable") == "false") continue
            val words = forms.maxOf { form -> WORD.findAll(PLACE.replace(form.textContent, " ")).count() }
            if (words == 0) found += "$key: only places and signs, so it isn't for translators, or a note says which signs a language has of its own"
            else if (words <= SHORT) found += "$key: a short label without a note"
        }
        return found
    }

    private fun places(form: Element): List<String> {
        val found = mutableListOf<String>()
        val examples = HashMap<String, String>()
        for (node in form.childNodes.all()) {
            val isPlace = node is Element && node.namespaceURI == XLIFF && node.localName == "g"
            for (place in PLACE.findAll(node.textContent)) {
                val name = if (isPlace) (node as Element).getAttribute("id") else ""
                val example = if (isPlace) (node as Element).getAttribute("example") else ""
                if (!NAME.matches(name)) found += "${place.value} has no name"
                else if (example.isBlank()) found += "${place.value} has no example"
                else if (examples.put(name, example).let { it != null && it != example }) found += "two things are called $name"
            }
        }
        return found
    }

    private fun NodeList.all(): List<Node> = List(length, ::item)

    private companion object {
        const val XLIFF = "urn:oasis:names:tc:xliff:document:1.2"

        /** A label with more words mostly says what it is by itself. */
        const val SHORT = 3
        val AREA = Regex("""^\[([a-z][a-z-]*)] \S""")
        val PLACE = Regex("""%\d+\$[sd]""")
        val NAME = Regex("[a-z]+(_[a-z]+)*")
        val WORD = Regex("""[\p{L}\p{N}][\p{L}\p{N}’'-]*""")
        val factory: DocumentBuilderFactory = DocumentBuilderFactory.newInstance().apply { isNamespaceAware = true }
    }
}
