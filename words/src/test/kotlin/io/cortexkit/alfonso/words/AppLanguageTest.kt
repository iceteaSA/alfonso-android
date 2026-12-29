package io.cortexkit.alfonso.words

import java.io.File
import java.io.InputStream
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Test
import org.w3c.dom.Element

/**
 * Whether each language has what the English has. A page with a gap would speak two languages, and nobody would notice before a person does.
 *
 * A language that only test builds have may lack a sentence. Otherwise nobody could add one without translating it into all of them.
 */
class AppLanguageTest {
    @Test
    fun `every language has every sentence, and says which language it is`() {
        val words = File(System.getProperty("alfonso.sentences")!!).parentFile.parentFile.parentFile.parentFile
        // The app and page/ have a file each, and the finished app has both in one table.
        fun places(vararg names: String) = names.map { File(words, "$it/res") }
        val forPeople = places("main", "page")
        val forTests = places("debug", "pageDebug")
        val english = table(forPeople.map { File(it, "values") })
        assertEquals("en", english.language)
        val found = listOf(forPeople, forTests).map { place -> place.flatMap { languages(it).toList() }.groupBy({ it.first }, { it.second }) }
        assertEquals("a language is for people or for tests", emptySet<String>(), found[0].keys intersect found[1].keys)
        val gaps = found.flatMapIndexed { at, languages -> languages.flatMap { (language, folders) -> gaps(language, english, table(folders), mayLack = at == 1) } }
        assertEquals("", gaps.joinToString("\n"))
    }

    @Test
    fun `each gap is found`() {
        val english = of("en", """<string name="open">Open</string><string name="sign" translatable="false">·</string>$FILES""")
        fun gaps(language: String, sentences: String, says: String = language, mayLack: Boolean = false) =
            gaps(language, english, of(says, sentences), mayLack).map { it.removePrefix("$language: ") }
        val files = FILES.replace("files", "Dateien").replace("name=\"Dateien\"", "name=\"files\"")

        assertEquals(emptyList<String>(), gaps("de", """<string name="open">Öffnen</string>$files"""))
        assertEquals(listOf("open is missing"), gaps("de", files))
        assertEquals(emptyList<String>(), gaps("de", files, mayLack = true))
        assertEquals(listOf("the English has no close"), gaps("de", """<string name="open">Öffnen</string><string name="close">Zu</string>$files"""))
        assertEquals(listOf("the English has no sign"), gaps("de", """<string name="open">Öffnen</string><string name="sign">·</string>$files"""))
        assertEquals(listOf("open is there twice"), gaps("de", """<string name="open">Öffnen</string><string name="open">Auf</string>$files"""))
        assertEquals(listOf("open is empty"), gaps("de", """<string name="open"> </string>$files"""))
        assertEquals(listOf("files has the forms [one, other] and not [one, many, other]"), gaps("fr", """<string name="open">Ouvrir</string>$files"""))
        assertEquals(listOf("files has the forms [one, other] and not [other]"), gaps("zh-Hans", """<string name="open">打开</string>$files"""))
        assertEquals(listOf("files has the forms [] and not [one, other]"), gaps("de", """<string name="open">Öffnen</string><string name="files">Dateien</string>"""))
        assertEquals(listOf("it says of itself that it is en"), gaps("de", """<string name="open">Öffnen</string>$files""", says = "en"))
        assertEquals(listOf("nobody has said which forms a count has in xx"), gaps("xx", """<string name="open">Öffnen</string>$files"""))
    }

    /** @property forms of a sentence with a count those that it has, and of another one null. */
    private class Said(val key: String, val forms: Set<String>?, val isTranslated: Boolean, val isEmpty: Boolean)

    private class Table(val sentences: List<Said>, val language: String?)

    private fun gaps(language: String, english: Table, its: Table, mayLack: Boolean): List<String> {
        val forms = FORMS[language] ?: return listOf("$language: nobody has said which forms a count has in $language")
        val wanted = english.sentences.filter { it.isTranslated }.associateBy { it.key }
        val has = its.sentences.associateBy { it.key }
        return buildList {
            if (its.language != language) add("it says of itself that it is ${its.language}")
            if (!mayLack) for (key in wanted.keys - has.keys) add("$key is missing")
            for (key in has.keys - wanted.keys) add("the English has no $key")
            for ((key, all) in its.sentences.groupBy { it.key }) if (all.size > 1) add("$key is there twice")
            for ((key, said) in has) {
                val of = wanted[key] ?: continue
                if (said.isEmpty) add("$key is empty")
                val needed = if (of.forms == null) null else forms
                if (said.forms != needed) add("$key has the forms ${said.forms.orEmpty()} and not ${needed.orEmpty()}")
            }
        }.map { "$language: $it" }
    }

    /** The folders of a place that are for a language, with its name: "de", or "zh-Hans". Others are for the night or a version of Android. */
    private fun languages(place: File): Map<String, File> = place.listFiles().orEmpty().mapNotNull { folder ->
        val name = Regex("values-(b\\+[A-Za-z0-9+]+|(?!car$)[a-z]{2,3}(?:-r[A-Z]{2})?)").matchEntire(folder.name)?.groupValues?.get(1) ?: return@mapNotNull null
        name.removePrefix("b+").replace('+', '-').replace("-r", "-") to folder
    }.toMap()

    private fun table(folders: List<File>) = read(folders.flatMap { it.listFiles { file -> file.extension == "xml" }.orEmpty().map(File::inputStream) })

    private fun of(language: String, sentences: String) = read(listOf("""<resources><string name="app_language">$language</string>$sentences</resources>""".byteInputStream()))

    private fun read(files: List<InputStream>): Table {
        val found = files.flatMap { file ->
            val document = file.use { DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(it) }
            listOf("string", "plurals").flatMap { tag -> document.getElementsByTagName(tag).let { all -> (0 until all.length).map { all.item(it) as Element } } }
        }
        val (marks, sentences) = found.partition { it.getAttribute("name") == "app_language" }
        return Table(sentences.map(::said), marks.singleOrNull()?.textContent)
    }

    private fun said(element: Element): Said {
        val items = element.getElementsByTagName("item").let { all -> (0 until all.length).map { all.item(it) as Element } }
        val forms = if (element.tagName == "plurals") items.map { it.getAttribute("quantity") }.toSortedSet(compareBy(ORDER::indexOf)) else null
        val texts = if (forms == null) listOf(element) else items
        return Said(element.getAttribute("name"), forms, element.getAttribute("translatable") != "false", texts.any { it.textContent.isBlank() })
    }

    private companion object {
        const val FILES = """<plurals name="files"><item quantity="one">1 file</item><item quantity="other">2 files</item></plurals>"""

        /** The forms that a whole number can need, as Unicode has them for each language. scripts/app-texts.py has the same ones. */
        val FORMS = mapOf(
            "tr" to setOf("one", "other"), "de" to setOf("one", "other"), "es" to setOf("one", "many", "other"), "fr" to setOf("one", "many", "other"),
            "zh-Hans" to setOf("other"),
        )
        val ORDER = listOf("one", "many", "other")
    }
}
