package io.cortexkit.alfonso.words

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.w3c.dom.Element
import java.io.File
import java.math.BigDecimal
import java.time.ZoneOffset
import java.util.Locale
import javax.xml.parsers.DocumentBuilderFactory

/** The sentences of `strings.xml` and of the small file for `page/`, read by the tests themselves: `Resources` exists only on a phone. */
object Finished : Texts() {
    /** Each form by its key and, for a plural, its quantity. */
    val all = read("alfonso.sentences").let { large ->
        val ofPages = read("alfonso.pageSentences")
        check(large.keys.none(ofPages::containsKey)) { "the app has one table, and a key that is in both files loses one sentence there" }
        large + ofPages
    }
    private val reference = all + read("alfonso.fixtureSentences")

    private fun read(property: String): Map<Pair<String, String?>, String> {
        val document = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(File(checkNotNull(System.getProperty(property))))
        fun elements(of: Element, name: String) = of.getElementsByTagName(name).let { found -> List(found.length) { found.item(it) as Element } }
        val strings = elements(document.documentElement, "string").map { (it.getAttribute("name") to null) to it.textContent }
        val plurals = elements(document.documentElement, "plurals").flatMap { plural ->
            elements(plural, "item").map { (plural.getAttribute("name") to it.getAttribute("quantity")) to it.textContent }
        }
        val every = strings + plurals
        return every.associate { (key, text) ->
            // This system alert keeps the apostrophe used by the same notification on the other phone.
            key to if (key.first == "alert_unsent_to") text.replace("\\'", "'") else unescaped(text)
        }.also {
            check(it.size == every.size) { "a key is there twice" }
        }
    }

    private fun unescaped(text: String): String {
        // The typographic signs are the only ones that we use, and Android takes them as they are.
        assertFalse("it has a sign that means something to Android: $text", Regex("""['"\\]""").containsMatchIn(text))
        return text
    }

    private val keys: Map<Int, String> =
        (R.string::class.java.fields + R.plurals::class.java.fields).associate { it.getInt(null) to it.name }

    override fun string(resource: Int) = reference.getValue(keys.getValue(resource) to null)
    override fun plural(resource: Int, count: Int) = reference.getValue(keys.getValue(resource) to if (count == 1) "one" else "other")
    override fun decimal(number: Double) = decimalIn(Locale.UK, number)
    override fun amount(amount: BigDecimal) = amountIn(Locale.UK, amount)

    fun keyOf(sentence: Sentence) = keys.getValue(sentence.resource)

    /** The text of a sentence that a person may see. */
    fun text(sentence: Sentence): String {
        marksForeignWords(sentence)
        val text = write(sentence)
        // Somebody else's words between quotation marks can say anything.
        assertFalse("${keyOf(sentence)}: $text", FORBIDDEN.containsMatchIn(write(withoutForeignWords(sentence))))
        assertTrue("nothing to read: ${keyOf(sentence)}", text.isNotBlank() || isShared(sentence))
        return text
    }

    /**
     * A sentence of the rules that all Alfonso apps share, in pieces. It has the marks around somebody else's words in its own words, and always
     * has something to read. Their tests see to both, and an example of chance has neither.
     */
    private fun isShared(sentence: Sentence) = sentence.resource == R.string.name_alone && sentence.with.singleOrNull() is Filling.Pieces

    fun text(timed: Timed?) = timed?.let { text(it.words) }
    fun text(heading: Heading?) = heading?.let { listOfNotNull(text(it.title), it.text?.let(::text)).joinToString(" | ") }

    /** Somebody else's own words, which can say anything, are only marked here. */
    fun text(line: Line?) = when (line) {
        null -> null
        is Line.Own -> "[${line.text}]"
        is Line.Ours -> text(line.sentence)
    }

    private fun withoutForeignWords(sentence: Sentence): Sentence = sentence.copy(with = sentence.with.map(::withoutForeignWords))

    private fun withoutForeignWords(filling: Filling): Filling = when (filling) {
        is Filling.Quoted, is Filling.Reported, is Filling.Plain, is Filling.Folder -> Filling.Quoted("…")
        is Filling.Words -> Filling.Words(withoutForeignWords(filling.sentence))
        is Filling.Pieces -> Filling.Pieces(filling.pieces.map(::withoutForeignWords))
        is Filling.Listed -> filling.copy(items = filling.items.map(::withoutForeignWords))
        is Filling.Span -> filling.copy(sentence = withoutForeignWords(filling.sentence))
        is Filling.Relative -> filling.copy(fallback = withoutForeignWords(filling.fallback))
        is Filling.Name, is Filling.Number, is Filling.Decimal, is Filling.Amount, is Filling.Time, is Filling.Language, is Filling.Exact, is Filling.LocalNumber -> filling
    }

    private fun marksForeignWords(sentence: Sentence) {
        val before = if (sentence.count == null) 1 else 2
        sentence.with.forEachIndexed { place, filling -> marksForeignWords(sentence, place + before, filling) }
    }

    private fun marksForeignWords(sentence: Sentence, place: Int, filling: Filling) {
        when (filling) {
            is Filling.Quoted -> {
                val mark = "%$place\$s"
                val forms = reference.filterKeys { it.first == keyOf(sentence) }.values
                assertTrue("${keyOf(sentence)} doesn't mark somebody else's words", forms.all { "“$mark”" in it || "‹$mark›" in it || "«$mark»" in it })
            }
            is Filling.Reported -> assertTrue("${keyOf(sentence)} doesn't show the computer's sentence on its own", sentence.resource == R.string.name_alone)
            // It looks like no words of the app. Those that do bring their marks along as a sentence of their own.
            is Filling.Plain -> assertFalse("${filling.text} isn't plain", filling.text.any(Char::isWhitespace))
            is Filling.Words -> marksForeignWords(filling.sentence)
            is Filling.Pieces -> if (!isShared(sentence)) filling.pieces.forEach { marksForeignWords(sentence, place, it) }
            is Filling.Listed -> filling.items.forEach { marksForeignWords(sentence, place, it) }
            is Filling.Span -> marksForeignWords(filling.sentence)
            is Filling.Relative -> marksForeignWords(filling.fallback)
            is Filling.Name, is Filling.Folder, is Filling.Number, is Filling.Decimal, is Filling.Amount, is Filling.Time, is Filling.Language, is Filling.Exact, is Filling.LocalNumber -> {}
        }
    }

    /**
     * What a person must never read: an id as the examples have them, a path, a brace, a place that nothing was put in, a missing
     * value, and the words that we don't use. A web address isn't a path, and two parts of CortexKit and the quick session have such
     * a word in their names. "A module you installed" is what the permissions call a program that somebody else has made and that isn't
     * a plugin: the approval cards of the computer call it so, too.
     */
    val FORBIDDEN = Regex("""\bid-[0-9a-f]+|(?<!cortexkit\.io)/\w|[{}]|%\d|\bnull\b|\b[Aa]gents?\b(?! Foundational Toolkit| Coordination)|(?<!\b[Qq]uick )\b[Ss]essions?\b|\b[Mm]odules?\b(?! you installed)|\b[Rr]evisions?\b|\bMac\b|iPhone""")
}

/** A clock at which the tests can read what they expect. */
val utc = Clock(ZoneOffset.UTC, Locale.UK) { parts ->
    when (parts) {
        "jmm" -> "HH:mm"
        "EEEjmm" -> "EEE HH:mm"
        "EEEE" -> "EEEE"
        "dMMMM" -> "d MMMM"
        "dMMM" -> "d MMM"
        "dMMMyyyy" -> "d MMM yyyy"
        "dMMMjmm" -> "d MMM, HH:mm"
        "dMMMMyyyyjmmss" -> "d MMMM yyyy, HH:mm:ss"
        else -> error("no pattern for $parts")
    }
}
